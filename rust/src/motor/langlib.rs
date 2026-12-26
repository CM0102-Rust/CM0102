use super::*;

/// Returns the current game language (`G_LANGLIB_LANGUAGE`).
/// Original: `langlib_get_language` (0x66f4d0, Langlib.cpp, cdecl).
pub(crate) unsafe extern "C" fn langlib_get_language() -> i32 {
    covered!("rx04_1 get language");
    read_i32(G_LANGLIB_LANGUAGE)
}

pub(crate) unsafe extern "C" fn compare_langlib_get_language() -> i32 {
    let a = original_fn::<unsafe extern "C" fn() -> i32>(IDX_LANGLIB_GET_LANGUAGE)();
    let b = langlib_get_language();
    SCOREBOARD.record(a == b, || format!("langlib_get_language: original {} rust {}", a, b));
    a
}

/// Compares the strings two pointers point to, as strcmp (-1, 0 or 1): the order of the language table (qsort and
/// bsearch by the key).
/// Original: `langlib_compare_string_ptrs` (0x682060, Langlib.cpp, cdecl).
pub(crate) unsafe extern "C" fn langlib_compare_string_ptrs(a: *const usize, b: *const usize) -> i32 {
    covered!("rx04_1 compare keys");
    let (x, y) = (*a, *b);
    let mut i = 0;
    loop {
        let (c, d) = (read_u8(x + i), read_u8(y + i));
        if c != d {
            return if c < d { -1 } else { 1 };
        }
        if c == 0 {
            return 0;
        }
        i += 1;
    }
}

/// Finds the translation of an English text in the current language and copies it into `entry` (a table entry whose
/// three strings are replaced, and its 10 piece numbers); `index`, when not null, gets the entry's position in the
/// table. Returns 1 when found, else 0.
///
/// The text's key: without braces and spaces, "\n" a line break and '\"' a quote. With the whole language in memory
/// (`G_LANGLIB_LOAD_IN_MEMORY` 1, what the game sets up) a binary search of the table by key (`crt_bsearch` with
/// `langlib_compare_string_ptrs`). Otherwise language.ldb is read text by text: the key read, without spaces and with
/// "\n" a line break, compared with the text's; on a match the argument format, the other languages' blocks skipped,
/// the current language's translation and piece numbers; else the rest of the record skipped. Without the file, the
/// error box of line 0xda6 and "Unable to open database file" as the last error.
/// Defects of the original: the file search keeps the braces and the '\"' of the keys it reads, so texts with them
/// are never found that way, and it does not swap the piece numbers of a big-endian file (`langlib_change_language`
/// does); the game only uses the table (`langlib_setup` is always called with 1).
/// Original: `langlib_lookup_translation` (0x66fbb0, Langlib.cpp, cdecl).
pub(crate) unsafe extern "C" fn langlib_lookup_translation(entry: usize, text: usize, index: usize) -> u32 {
    let mut key = [0u8; 0x800];
    let k = key.as_mut_ptr() as usize;
    langlib_normalise_key(text, k);
    if read_u32(G_LANGLIB_LOAD_IN_MEMORY) == 1 {
        langlib_lookup_in_table(entry, k, index)
    } else {
        langlib_lookup_in_file(entry, k)
    }
}

/// Side by side: the original into the caller's entry, the copy into an entry of its own (empty strings at first,
/// deleted afterwards); the result, the position and the entry's strings and numbers must be equal. Only the table
/// search: the file search reads language.ldb once per text, the copy too.
pub(crate) unsafe extern "C" fn compare_langlib_lookup_translation(entry: usize, text: usize, index: usize) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, usize) -> u32>(IDX_LANGLIB_LOOKUP_TRANSLATION);
    if read_u32(G_LANGLIB_LOAD_IN_MEMORY) != 1 {
        return o(entry, text, index);
    }
    let mut mine = [0usize; LANGLIB_ENTRY_SIZE / 4];
    let m = mine.as_mut_ptr() as usize;
    let mut my_index = u32::MAX;
    let b = langlib_lookup_translation(m, text, if index != 0 { &mut my_index as *mut u32 as usize } else { 0 });
    let a = o(entry, text, index);
    let their_index = if index != 0 { read_u32(index) } else { u32::MAX };
    let (ea, eb) = (langlib_entry_contents(entry), langlib_entry_contents(m));
    let same = a == b && (a == 0 || (their_index == my_index && ea == eb));
    SCOREBOARD.record(same, || format!("langlib_lookup_translation({:?}): original {} at {} {:?} rust {} at {} {:?}",
        String::from_utf8_lossy(&c_string_bytes(text)), a, their_index, ea, b, my_index, eb));
    for slot in [LANGLIB_ENTRY_KEY, LANGLIB_ENTRY_ARG_FORMAT, LANGLIB_ENTRY_TRANSLATION] {
        if read_usize(m + slot) != 0 {
            exe::crt_operator_delete(read_usize(m + slot));
        }
    }
    a
}

/// Overwrites a Norwegian player type word with its form 1, 2 or 3 (such as the definite form), when it is one of the
/// words of `LANGLIB_NORWEGIAN_PLAYER_TYPES`.
/// Original: `langlib_inflect_norwegian_player_type` (0x6820a0, Langlib.cpp, cdecl).
pub(crate) unsafe extern "C" fn langlib_inflect_norwegian_player_type(text: usize, form: u32) {
    covered!("rx04_5 norwegian player type");
    langlib_inflect_player_type(LANGLIB_NORWEGIAN_PLAYER_TYPES, text, form as u8);
}

/// Overwrites a German player type word with its case form 1, 2 or 3, when it is one of the words of
/// `LANGLIB_GERMAN_PLAYER_TYPES`.
/// Original: `langlib_inflect_german_player_type` (0x682150, Langlib.cpp, cdecl).
pub(crate) unsafe extern "C" fn langlib_inflect_german_player_type(text: usize, form: u32) {
    covered!("rx04_5 german player type");
    langlib_inflect_player_type(LANGLIB_GERMAN_PLAYER_TYPES, text, form as u8);
}

pub(crate) unsafe extern "C" fn compare_langlib_inflect_norwegian_player_type(text: usize, form: u32) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32)>(IDX_LANGLIB_INFLECT_NORWEGIAN_PLAYER_TYPE);
    compare_inflect(o, langlib_inflect_norwegian_player_type, "langlib_inflect_norwegian_player_type", text, form);
}

pub(crate) unsafe extern "C" fn compare_langlib_inflect_german_player_type(text: usize, form: u32) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32)>(IDX_LANGLIB_INFLECT_GERMAN_PLAYER_TYPE);
    compare_inflect(o, langlib_inflect_german_player_type, "langlib_inflect_german_player_type", text, form);
}

/// Applies a grammar mark to a text fragment for the game language (`G_LANGLIB_LANGUAGE`) and returns the result in
/// `G_LANGLIB_GRAMMAR_OUT`: the prefix, the text and the suffix, joined.
///
/// The output is emptied first; a null text returns `STR_EMPTY`. The first gender byte (read signed) serves the mark
/// before, the second the mark after; 100 (`GRAMMAR_GENDER_NONE`) means none, and a byte a table does not cover gives
/// " ". In French, German, Italian, Portuguese and Spanish a mark the rules do not know is erased in the caller's
/// string; the other languages leave it.
/// - English (0): "upper" puts the first letter in upper case; "s"/"S" after add "'" (after a final s) or "'s"; "an"/"An"
///   before give "an "/"An " before a vowel and "a "/"A " otherwise.
/// - French (2): "upper"/"lower"; the article or preposition of the mark before ("le", "de la", "au", "en"...) by gender
///   (0 and 2 masculine, 1 feminine, 3 plural, 4 and 5 elided), "d'"/"l'" before a vowel, "équipe de" by the second
///   gender, "match de" (not before a friendly), the ground ("au Stade", "aux Lilas"); the verb after ("a", "est
///   qualifié"...) by number and gender; then, in the joined text, the first "de le " becomes "du " (or "à le " "au ").
/// - German (3): "upper"/"Upper"/"lower"; the player type in case 1..3 ("pos1".."pos3"); the article, preposition or
///   verb before ("der", "im", "zum", "ein"...) by gender (0 masculine, 1 feminine, 2 neuter, 3 and 4 plural); after,
///   a competition word ("europäischen Wettbewerb") replacing the text, the verb by number, the possessive "s" with
///   gender 100.
/// - Italian (4) and Spanish (5): "upper"/"lower"; the article or preposition before ("della", "nella", "del", "al"...)
///   and the participle or verb after ("eliminata", "promossa", "ha sido eliminado", "deja"...) by gender and number
///   (Italian 0..8, Spanish 0..5; "del" with 100 gives nothing); Spanish tests a second list of verbs after the first.
/// - Danish (6), Norwegian (8) and Swedish (10): "upper"/"lower" ("FIFA", "UEFA", "CONCACAF" kept); the possessive "s"/"S"
///   goes before a club suffix (" B", " Under 21"...) or at the end, and nothing after s, x, z (Danish also c at the
///   end); Danish "e" adds "e"; Swedish "en"/"a" are added; Norwegian "En"/"en" give "En "/"Et " by gender, "ens" after
///   a cup; Swedish and Norwegian "the 1".."the 3" give the player type's definite form.
/// - Dutch (7): only "s"/"S" after: "s", or nothing after a final s.
/// - Portuguese (9): "upper"/"lower"; the article or preposition of the mark before ("no", "o", "do", "ao", "pelo",
///   "um", "deste"...) and the participle of the mark after ("promovido", "eliminado"...) by gender (0 masculine, 1
///   feminine, 2 and 3 plural, 4 without article; "do" with 100 gives nothing).
/// - A language without rules (1, or none loaded): the text as it is.
/// A possessive of an empty text (English, German, Danish, Dutch, Norwegian, Swedish) returns null (`langlib_append`
/// then writes nothing; the original faults).
///
/// Defects of the original: the null check comes after the text is copied, so a null text faults before it; the
/// Portuguese "deste" table is one gender late ("desta " for a masculine, "deste " only for the feminine plural and 4);
/// the Danish, Norwegian and
/// Swedish possessive compares a club suffix longer than the text with the memory before the caller's text (a match
/// there works on stack bytes never written), which the copy takes as no match.
/// Original: `langlib_apply_grammar_modifier` (0x6701f0, Langlib.cpp, cdecl).
pub(crate) unsafe extern "C" fn langlib_apply_grammar_modifier(text: usize, before: usize, after: usize, gender: u32, after_gender: u32) -> usize {
    let language = read_i32(G_LANGLIB_LANGUAGE);
    grammar_modifier_into(G_LANGLIB_GRAMMAR_OUT, language, text, before, after, (gender as u8 as i8, after_gender as u8 as i8))
}

/// Side by side: the copy first, on copies of the two marks (the rules may erase them) and into a buffer of its own;
/// then the original on the caller's. The answer (output, `STR_EMPTY` or null), the text written and the marks left
/// must be equal. A null text runs the original only.
pub(crate) unsafe extern "C" fn compare_langlib_apply_grammar_modifier(text: usize, before: usize, after: usize, gender: u32, after_gender: u32) -> usize {
    let o = original_fn::<GrammarModifierFn>(IDX_LANGLIB_APPLY_GRAMMAR_MODIFIER);
    if text == 0 {
        return o(text, before, after, gender, after_gender);
    }
    let language = read_i32(G_LANGLIB_LANGUAGE);
    let input = grammar_string(text);
    let (mut mine_before, mut mine_after) = (grammar_string(before), grammar_string(after));
    let (marks_before, marks_after) = (mine_before.clone(), mine_after.clone());
    mine_before.push(0);
    mine_after.push(0);
    // the longest prefix and suffix, or a German competition word in place of the text, are under 0x100 bytes
    let mut mine = vec![0u8; input.len() + 0x100];
    let r = grammar_modifier_into(mine.as_mut_ptr() as usize, language, text, mine_before.as_mut_ptr() as usize,
        mine_after.as_mut_ptr() as usize, (gender as u8 as i8, after_gender as u8 as i8));
    let ro = o(text, before, after, gender, after_gender);
    let kind = |v: usize, own: usize| if v == 0 { 0 } else if v == STR_EMPTY { 1 } else if v == own { 2 } else { 3 };
    let (ta, tb) = (grammar_string(G_LANGLIB_GRAMMAR_OUT), grammar_string(mine.as_ptr() as usize));
    let (ba, bb) = (grammar_string(before), grammar_string(mine_before.as_ptr() as usize));
    let (aa, ab) = (grammar_string(after), grammar_string(mine_after.as_ptr() as usize));
    let same = kind(ro, G_LANGLIB_GRAMMAR_OUT) == kind(r, mine.as_ptr() as usize) && ta == tb && ba == bb && aa == ab;
    SCOREBOARD.record(same, || format!("langlib_apply_grammar_modifier(language {}, {:?}, {:?}, {:?}, {}, {}): original {:#x} {:?} marks {:?} {:?}; rust {:#x} {:?} marks {:?} {:?}",
        language, String::from_utf8_lossy(&input), String::from_utf8_lossy(&marks_before), String::from_utf8_lossy(&marks_after),
        gender as u8 as i8, after_gender as u8 as i8, ro, String::from_utf8_lossy(&ta), String::from_utf8_lossy(&ba),
        String::from_utf8_lossy(&aa), r, String::from_utf8_lossy(&tb), String::from_utf8_lossy(&bb), String::from_utf8_lossy(&ab)));
    ro
}

/// Loads a language from language.ldb into the table, with progress messages when `progress` is set. Returns 1, or
/// 0 on an error.
///
/// Before `langlib_setup` (language -1): the error box of line 0x1ce, "Setup not yet called", 0. Otherwise the old
/// table is destroyed and the language set to -1 while the file is read. The file: a marker (a big-endian file
/// has its dwords swapped), the version (1 or 2, else the box of line 0x1ef, "File is not a database file", 0), the
/// number of texts, the number of languages and their ids; the ids are the available languages
/// (`G_LANGLIB_AVAILABLE`), except 0 and 1 in a version 2 file, and the requested one's position is kept
/// (`G_LANGLIB_FILE_LANGUAGE_INDEX`). Not found: "Requested language not found in database", and the first
/// available language is loaded instead (0 when there is none). Found: it becomes the game language; English (0) or
/// a library that reads the file at each lookup stop here (1). Otherwise a table of one entry per text
/// (`LANGLIB_ENTRY` each, built by the C runtime's array helper; without memory the box of line 0x235, "Unable to
/// allocate memory for language", language -1, 0) is filled record by record: the English key (without its braces,
/// then without spaces and with "\n" as a line break), the argument format, the requested language's translation and
/// 10 piece numbers (the other languages' blocks are skipped). With `progress`, `ScreenManager::
/// send_network_status_message` with "Changing Language" before the first text and after each 250th and the last.
/// The table is sorted by key (`langlib_compare_string_ptrs`). Without the file: the box of line 0x1df, "Unable to
/// open database file", 0.
/// Original: `langlib_change_language` (0x66eb40, Langlib.cpp, cdecl).
pub(crate) unsafe extern "C" fn langlib_change_language(language: i32, progress: u32) -> u32 {
    if read_i32(G_LANGLIB_LANGUAGE) == -1 {
        langlib_fail(0x1ce, LANGLIB_SETUP_NOT_CALLED);
        return 0;
    }
    let mut message = [0u8; 0xc8];
    let msg = message.as_mut_ptr() as usize;
    if progress != 0 {
        let sprintf: unsafe extern "C" fn(usize, usize, ...) -> usize = core::mem::transmute(FN_LANGLIB_SPRINTF);
        sprintf(msg, LANGLIB_CHANGING_LANGUAGE);
    }
    langlib_free_table();
    write_i32(G_LANGLIB_LANGUAGE, -1);
    let file = exe::crt_fopen(G_LANGLIB_DATABASE_PATH, LANGLIB_READ_MODE);
    if file == 0 {
        langlib_fail(0x1df, LANGLIB_UNABLE_TO_OPEN);
        return 0;
    }
    let swap = exe::utils_read_file_format_marker(file) == LANGLIB_SWAPPED_MARKER;
    let mut version = 0u32;
    langlib_read_word(file, swap, &mut version as *mut u32 as usize);
    if version != 1 && version != 2 {
        langlib_fail(0x1ef, LANGLIB_NOT_A_DATABASE);
        exe::crt_fclose(file);
        return 0;
    }
    exe::crt_fread(G_LANGLIB_ENTRY_COUNT, 4, 1, file);
    exe::crt_fread(G_LANGLIB_FILE_LANGUAGE_COUNT, 4, 1, file);
    if swap {
        write_u32(G_LANGLIB_ENTRY_COUNT, read_u32(G_LANGLIB_ENTRY_COUNT).swap_bytes());
        write_u32(G_LANGLIB_FILE_LANGUAGE_COUNT, read_u32(G_LANGLIB_FILE_LANGUAGE_COUNT).swap_bytes());
    }
    write_i32(G_LANGLIB_FILE_LANGUAGE_INDEX, -1);
    write_u32(G_LANGLIB_AVAILABLE_COUNT, 0);
    let mut i = 0;
    while i < read_i32(G_LANGLIB_FILE_LANGUAGE_COUNT) {
        let mut id = 0i32;
        langlib_read_word(file, swap, &mut id as *mut i32 as usize);
        let count = read_u32(G_LANGLIB_AVAILABLE_COUNT) as usize;
        write_i32(G_LANGLIB_AVAILABLE + 4 * count, id);
        if !(version == 2 && (id == 0 || id == 1)) {
            if id == language {
                write_i32(G_LANGLIB_FILE_LANGUAGE_INDEX, i);
            }
            write_u32(G_LANGLIB_AVAILABLE_COUNT, count as u32 + 1);
        }
        i += 1;
    }
    if read_i32(G_LANGLIB_FILE_LANGUAGE_INDEX) == -1 {
        covered!("rx04_3 language not in the file");
        copy_c_string(G_LANGLIB_LAST_ERROR, LANGLIB_LANGUAGE_NOT_FOUND);
        exe::crt_fclose(file);
        if read_u32(G_LANGLIB_AVAILABLE_COUNT) == 0 {
            return 0;
        }
        let first = read_i32(G_LANGLIB_AVAILABLE);
        write_i32(G_LANGLIB_LANGUAGE, first);
        return langlib_change_language(first, progress);
    }
    write_i32(G_LANGLIB_LANGUAGE, language);
    if read_u32(G_LANGLIB_LOAD_IN_MEMORY) != 1 || language == 0 {
        covered!("rx04_3 language without a table");
        exe::crt_fclose(file);
        return 1;
    }
    covered!("rx04_3 language table");
    if !langlib_new_table() {
        langlib_fail(0x235, LANGLIB_NO_MEMORY);
        langlib_free_table();
        write_i32(G_LANGLIB_LANGUAGE, -1);
        exe::crt_fclose(file);
        return 0;
    }
    let count = read_u32(G_LANGLIB_ENTRY_COUNT);
    if progress != 0 {
        exe::screenmanager_send_network_status_message(G_SCREEN_MANAGER, msg, 0, count, -1);
    }
    let mut k = 0i32;
    while k < read_i32(G_LANGLIB_ENTRY_COUNT) {
        langlib_read_entry(file, read_usize(G_LANGLIB_TABLE) + k as usize * LANGLIB_ENTRY_SIZE, swap);
        let count = read_i32(G_LANGLIB_ENTRY_COUNT);
        if progress != 0 && (k % 250 == 0 || k == count - 1) {
            exe::screenmanager_send_network_status_message(G_SCREEN_MANAGER, msg, k + 1, count as u32, -1);
        }
        k += 1;
    }
    exe::crt_qsort(read_usize(G_LANGLIB_TABLE), read_u32(G_LANGLIB_ENTRY_COUNT), LANGLIB_ENTRY_SIZE as u32, LANGLIB_KEY_ORDER);
    exe::crt_fclose(file);
    1
}

/// Side by side, one after the other: the copy loads first, then the language as it was is restored and the
/// original loads (destroying the copy's table); the result and the whole state (`langlib_state_digest`) must be
/// equal.
pub(crate) unsafe extern "C" fn compare_langlib_change_language(language: i32, progress: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(i32, u32) -> u32>(IDX_LANGLIB_CHANGE_LANGUAGE);
    let before = read_i32(G_LANGLIB_LANGUAGE);
    let b = langlib_change_language(language, progress);
    let (db, lb) = (langlib_state_digest(), read_i32(G_LANGLIB_LANGUAGE));
    write_i32(G_LANGLIB_LANGUAGE, before);
    let a = o(language, progress);
    let (da, la) = (langlib_state_digest(), read_i32(G_LANGLIB_LANGUAGE));
    SCOREBOARD.record(a == b && da == db, || format!("langlib_change_language({}, {}): original {} language {} state {:#x} rust {} language {} state {:#x}",
        language, progress, a, la, da, b, lb, db));
    a
}

/// Sets up the language library: the path of language.ldb and whether the whole language is loaded into memory
/// (`load_in_memory` 1, what the game passes), then the language the keyboard layout suggests
/// (`langlib_language_of_keyboard`) is set and loaded without progress messages. Returns the load's result.
/// Original: `langlib_setup` (0x66e790, Langlib.cpp, cdecl).
pub(crate) unsafe extern "C" fn langlib_setup(path: usize, load_in_memory: u32) -> u32 {
    covered!("rx04_3 setup");
    write_u32(G_LANGLIB_LOAD_IN_MEMORY, load_in_memory);
    copy_c_string(G_LANGLIB_DATABASE_PATH, path);
    let keyboard: unsafe extern "system" fn(u32) -> usize = core::mem::transmute(read_usize(IAT_GET_KEYBOARD_LAYOUT));
    let language = langlib_language_of_keyboard(keyboard(0) as u32 & 0xffff);
    write_i32(G_LANGLIB_LANGUAGE, language);
    langlib_change_language(language, 0)
}

/// Side by side, one after the other, as `compare_langlib_change_language`: the copy, the language restored, the
/// original; the result and the state must be equal.
pub(crate) unsafe extern "C" fn compare_langlib_setup(path: usize, load_in_memory: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize, u32) -> u32>(IDX_LANGLIB_SETUP);
    let before = read_i32(G_LANGLIB_LANGUAGE);
    let b = langlib_setup(path, load_in_memory);
    let db = langlib_state_digest();
    write_i32(G_LANGLIB_LANGUAGE, before);
    let a = o(path, load_in_memory);
    let of_the = langlib_state_digest();
    SCOREBOARD.record(a == b && of_the == db, || format!("langlib_setup: original {} state {:#x} rust {} state {:#x}", a, of_the, b, db));
    a
}

/// Shuts the language library down: the table destroyed and the language set to -1. Returns what the table's
/// `operator delete` left in eax, 0 without a table (the caller passes it on).
/// Original: `langlib_shutdown` (0x66e9c0, Langlib.cpp, cdecl).
pub(crate) unsafe extern "C" fn langlib_shutdown() -> u32 {
    covered!("rx04_3 shutdown");
    let r = langlib_free_table();
    write_i32(G_LANGLIB_LANGUAGE, -1);
    r
}

/// The copy shuts down (it cannot run after the original: the table would be gone), which must leave no table and
/// language -1; then the original runs on what is left. Returns the copy's result.
pub(crate) unsafe extern "C" fn compare_langlib_shutdown() -> u32 {
    let o = original_fn::<unsafe extern "C" fn() -> u32>(IDX_LANGLIB_SHUTDOWN);
    let r = langlib_shutdown();
    let (table, language) = (read_usize(G_LANGLIB_TABLE), read_i32(G_LANGLIB_LANGUAGE));
    SCOREBOARD.record(table == 0 && language == -1, || format!("langlib_shutdown: table {:#x} language {}", table, language));
    o();
    r
}

/// Whether language.ldb has the language `id` (`G_LANGLIB_AVAILABLE`): 1 or 0. Before `langlib_setup` (language -1)
/// the error box of line 0x1a6, "Setup not yet called" and 0.
/// Original: `langlib_is_language_available` (0x66ea50, Langlib.cpp, cdecl).
pub(crate) unsafe extern "C" fn langlib_is_language_available(id: i32) -> u32 {
    if read_i32(G_LANGLIB_LANGUAGE) == -1 {
        langlib_fail(0x1a6, LANGLIB_SETUP_NOT_CALLED);
        return 0;
    }
    covered!("rx04_4 language available");
    let n = read_i32(G_LANGLIB_AVAILABLE_COUNT);
    (0..n.max(0) as usize).any(|k| read_i32(G_LANGLIB_AVAILABLE + 4 * k) == id) as u32
}

/// Side by side (it only reads), except before the setup (the error box): then only the original.
pub(crate) unsafe extern "C" fn compare_langlib_is_language_available(id: i32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(i32) -> u32>(IDX_LANGLIB_IS_LANGUAGE_AVAILABLE);
    if read_i32(G_LANGLIB_LANGUAGE) == -1 {
        return o(id);
    }
    let a = o(id);
    let b = langlib_is_language_available(id);
    SCOREBOARD.record(a == b, || format!("langlib_is_language_available({}): original {} rust {}", id, a, b));
    a
}

/// Builds an empty language table entry: its three strings null (the 10 piece numbers are left as they are).
/// Returns the entry.
/// Original: `LANGLIB_ENTRY::LANGLIB_ENTRY` (0x66f4c0, Langlib.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn langlib_entry_new(this: usize) -> usize {
    covered!("rx04_4 entry built");
    for slot in [LANGLIB_ENTRY_KEY, LANGLIB_ENTRY_ARG_FORMAT, LANGLIB_ENTRY_TRANSLATION] {
        write_usize(this + slot, 0);
    }
    this
}

/// Side by side: the copy on an entry of its own filled with 0xcd, the original on the caller's; the three strings
/// must both be null and the rest of the copy's entry untouched.
pub(crate) unsafe extern "thiscall" fn compare_langlib_entry_new(this: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_LANGLIB_ENTRY_NEW);
    let mut mine = [0xcdu8; LANGLIB_ENTRY_SIZE];
    let m = mine.as_mut_ptr() as usize;
    let b = langlib_entry_new(m);
    let a = o(this);
    let ok = a == this && b == m && (0..12).all(|k| read_u8(this + k) == mine[k]) && mine[12..].iter().all(|&v| v == 0xcd);
    SCOREBOARD.record(ok, || format!("LANGLIB_ENTRY::LANGLIB_ENTRY: original {:x?} rust {:x?}", (0..12).map(|k| read_u8(this + k)).collect::<Vec<_>>(),
        mine));
    a
}

/// Destroys a language table entry: deletes its key, its argument format and its translation (the ones not null),
/// in that order.
/// Original: `LANGLIB_ENTRY::~LANGLIB_ENTRY` (0x66ea10, Langlib.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn langlib_entry_drop(this: usize) {
    covered!("rx04_4 entry destroyed");
    for slot in [LANGLIB_ENTRY_KEY, LANGLIB_ENTRY_ARG_FORMAT, LANGLIB_ENTRY_TRANSLATION] {
        let p = read_usize(this + slot);
        if p != 0 {
            exe::crt_operator_delete(p);
        }
    }
}

/// A destructor cannot run twice on the same strings: the copy destroys an entry of its own holding copies of the
/// three strings, then the original destroys the caller's (nothing to compare: what they do is free).
pub(crate) unsafe extern "thiscall" fn compare_langlib_entry_drop(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_LANGLIB_ENTRY_DROP);
    let mut mine = [0usize; LANGLIB_ENTRY_SIZE / 4];
    let m = mine.as_mut_ptr() as usize;
    for slot in [LANGLIB_ENTRY_KEY, LANGLIB_ENTRY_ARG_FORMAT, LANGLIB_ENTRY_TRANSLATION] {
        if read_usize(this + slot) != 0 {
            langlib_replace_string(m + slot, read_usize(this + slot));
        }
    }
    langlib_entry_drop(m);
    o(this);
}

/// Replaces the string at `slot` by a copy of `src`, as the library does: the old one deleted first, then the new one
/// (`operator new` of its length + 1) stored and filled.
pub(crate) unsafe fn langlib_replace_string(slot: usize, src: usize) {
    let old = read_usize(slot);
    if old != 0 {
        exe::crt_operator_delete(old);
    }
    let p = exe::crt_operator_new(c_string_len(src) as u32 + 1);
    write_usize(slot, p);
    copy_c_string(p, src);
}

/// The error box of Langlib.cpp `row` and the message kept as the last error.
pub(crate) unsafe fn langlib_fail(row: u32, message: usize) {
    show_error_box(LANGLIB_CPP, row);
    copy_c_string(G_LANGLIB_LAST_ERROR, message);
}

/// The key of a text as the table keeps it: without the braces and the spaces, the "\n" escape as a line break and
/// the '\"' escape as a quote (other backslashes stay).
pub(crate) unsafe fn langlib_normalise_key(text: usize, key: usize) {
    let (mut i, mut n) = (0, 0);
    while read_u8(text + i) != 0 {
        let c = read_u8(text + i);
        match c {
            b'{' | b'}' | b' ' => {}
            b'\\' if read_u8(text + i + 1) == b'n' => {
                write_u8(key + n, b'\n');
                n += 1;
                i += 1;
            }
            b'\\' if read_u8(text + i + 1) == b'"' => {
                write_u8(key + n, b'"');
                n += 1;
                i += 1;
            }
            _ => {
                write_u8(key + n, c);
                n += 1;
            }
        }
        i += 1;
    }
    // the original then trims trailing spaces, which the loop above never keeps
    write_u8(key + n, 0);
}

/// The binary search of the table: the key goes in a search entry of its own (its second string, which is what the
/// search compares through), found entries are copied.
pub(crate) unsafe fn langlib_lookup_in_table(entry: usize, key: usize, index: usize) -> u32 {
    covered!("rx04_1 lookup in table");
    let copy = exe::crt_operator_new(c_string_len(key) as u32 + 1);
    copy_c_string(copy, key);
    let table = read_usize(G_LANGLIB_TABLE);
    let found = exe::crt_bsearch(&copy as *const usize as usize, table, read_u32(G_LANGLIB_ENTRY_COUNT), LANGLIB_ENTRY_SIZE as u32,
        LANGLIB_KEY_ORDER);
    let mut r = 0;
    if found != 0 {
        covered!("rx04_1 lookup found");
        langlib_copy_entry(entry, found);
        if index != 0 {
            write_u32(index, ((found - table) / LANGLIB_ENTRY_SIZE) as u32);
        }
        r = 1;
    }
    exe::crt_operator_delete(copy);
    r
}

/// The search in language.ldb, record by record (see `langlib_lookup_translation`).
pub(crate) unsafe fn langlib_lookup_in_file(entry: usize, key: usize) -> u32 {
    covered!("rx04_1 lookup in file");
    let file = exe::crt_fopen(G_LANGLIB_DATABASE_PATH, LANGLIB_READ_MODE);
    if file == 0 {
        langlib_fail(0xda6, LANGLIB_UNABLE_TO_OPEN);
        return 0;
    }
    // past the header: the version, the two counts and the language ids
    exe::crt_fseek(file, read_i32(G_LANGLIB_FILE_LANGUAGE_COUNT) * 4 + 0xc, 0);
    let mut found = 0;
    let mut i = 0;
    while i < read_i32(G_LANGLIB_ENTRY_COUNT) && found == 0 {
        langlib_read_line(file, LANGLIB_RECORD_TEXT);
        langlib_replace_string(entry + LANGLIB_ENTRY_KEY, G_LANGLIB_LINE);
        let mut read_key = [0u8; 0x800];
        let r = read_key.as_mut_ptr() as usize;
        let s = read_usize(entry + LANGLIB_ENTRY_KEY);
        let (mut j, mut n) = (0, 0);
        while read_u8(s + j) != 0 {
            let c = read_u8(s + j);
            if c != b' ' {
                if c == b'\\' && read_u8(s + j + 1) == b'n' {
                    write_u8(r + n, b'\n');
                    j += 1;
                } else {
                    write_u8(r + n, c);
                }
                n += 1;
            }
            j += 1;
        }
        write_u8(r + n, 0);
        if c_string_bytes_eq(r, key) {
            langlib_read_line(file, LANGLIB_RECORD_ARG_FORMAT);
            langlib_replace_string(entry + LANGLIB_ENTRY_ARG_FORMAT, G_LANGLIB_LINE);
            let mut l = 1;
            while l < read_i32(G_LANGLIB_FILE_LANGUAGE_INDEX) {
                langlib_skip_language(file);
                l += 1;
            }
            langlib_read_line(file, LANGLIB_RECORD_TEXT);
            langlib_replace_string(entry + LANGLIB_ENTRY_TRANSLATION, G_LANGLIB_LINE);
            for k in 0..10 {
                exe::crt_fread(entry + LANGLIB_ENTRY_ORDER + 4 * k, 4, 1, file);
            }
            let mut l = read_i32(G_LANGLIB_FILE_LANGUAGE_INDEX) + 1;
            while l < read_i32(G_LANGLIB_FILE_LANGUAGE_COUNT) {
                langlib_skip_language(file);
                l += 1;
            }
            found = 1;
        } else {
            // the rest of the record: the argument format and the other languages' blocks
            let n = read_i32(G_LANGLIB_FILE_LANGUAGE_COUNT);
            exe::crt_fseek(file, n.wrapping_mul(0x828).wrapping_sub(0x80a), 1);
        }
        i += 1;
    }
    exe::crt_fclose(file);
    found
}

/// The three strings and the 10 numbers of an entry, for the comparers.
pub(crate) unsafe fn langlib_entry_contents(e: usize) -> (Vec<Vec<u8>>, Vec<u32>) {
    let s = [LANGLIB_ENTRY_KEY, LANGLIB_ENTRY_ARG_FORMAT, LANGLIB_ENTRY_TRANSLATION].iter()
        .map(|&o| { let p = read_usize(e + o); if p == 0 { Vec::new() } else { c_string_bytes(p) } }).collect();
    (s, (0..10).map(|k| read_u32(e + LANGLIB_ENTRY_ORDER + 4 * k)).collect())
}

/// Finds `text` among the base forms of a player type table and overwrites it with its form `form` (1 to 3); any
/// other form, or a word not in the table, leaves the text as it is.
pub(crate) unsafe fn langlib_inflect_player_type(table: usize, text: usize, form: u8) {
    let mut row = table;
    while read_u8(read_usize(row)) != 0 {
        if c_string_bytes_eq(read_usize(row), text) {
            if (1..=3).contains(&form) {
                copy_c_string(text, read_usize(row + 4 * form as usize));
            }
            return;
        }
        row += LANGLIB_PLAYER_TYPE_ROW;
    }
}

/// Side by side: the copy on a copy of the text (0x100 bytes, more than the longest form), the original on the
/// caller's; the texts must be equal.
pub(crate) unsafe fn compare_inflect(o: unsafe extern "C" fn(usize, u32), copy: unsafe extern "C" fn(usize, u32), what: &str, text: usize, form: u32) {
    let mut mine = [0u8; 0x100];
    let before = c_string_bytes(text);
    mine[..before.len().min(0xff)].copy_from_slice(&before[..before.len().min(0xff)]);
    copy(mine.as_mut_ptr() as usize, form);
    o(text, form);
    let (ta, tb) = (c_string_bytes(text), c_string_bytes(mine.as_ptr() as usize));
    SCOREBOARD.record(ta == tb, || format!("{}({:?}, {}): original {:?} rust {:?}", what, String::from_utf8_lossy(&before), form as u8,
        String::from_utf8_lossy(&ta), String::from_utf8_lossy(&tb)));
}

/// A C string of any length, without its terminator.
pub(crate) unsafe fn grammar_string(s: usize) -> Vec<u8> {
    core::slice::from_raw_parts(s as *const u8, c_string_len(s)).to_vec()
}

/// The grammar modifier writing to `out`: the prefix, the text and the suffix the rules of the language give, joined
/// (and, in French, contracted). Returns `out`, `STR_EMPTY` for a null text, or 0 when a possessive is asked of an
/// empty text (English, German, Danish, Dutch, Norwegian, Swedish).
pub(crate) unsafe fn grammar_modifier_into(out: usize, language: i32, text: usize, before: usize, after: usize, genders: (i8, i8)) -> usize {
    write_u8(out, 0);
    if text == 0 {
        return STR_EMPTY;
    }
    let mut body = grammar_string(text);
    let (mut prefix, mut suffix) = (Vec::new(), Vec::new());
    let done = match language {
        0 => grammar_english(before, after, &mut body, &mut prefix, &mut suffix),
        2 => {
            grammar_french(before, after, genders, &mut body, &mut prefix, &mut suffix);
            true
        }
        3 => grammar_german(before, after, genders, &mut body, &mut prefix, &mut suffix),
        4 => {
            grammar_italian(before, after, genders, &mut body, &mut prefix, &mut suffix);
            true
        }
        5 => {
            grammar_spanish(before, after, genders, &mut body, &mut prefix, &mut suffix);
            true
        }
        6 => grammar_danish(before, after, &mut body, &mut suffix),
        7 => grammar_dutch(after, &body, &mut suffix),
        8 => grammar_norwegian(before, after, genders, &mut body, &mut prefix),
        9 => {
            grammar_portuguese(before, after, genders, &mut body, &mut prefix, &mut suffix);
            true
        }
        10 => grammar_swedish(before, after, &mut body, &mut suffix),
        _ => {
            covered!("r7_01_1 language without rules");
            true
        }
    };
    if !done {
        return 0;
    }
    let mut joined = [prefix, body, suffix].concat();
    if language == 2 {
        grammar_french_contraction(&mut joined);
    }
    let mut at = out;
    for &c in joined.iter() {
        write_u8(at, c);
        at += 1;
    }
    write_u8(at, 0);
    out
}

/// Reads one dword of language.ldb, byte-swapped when the file is big-endian.
pub(crate) unsafe fn langlib_read_word(file: usize, swap: bool, to: usize) {
    exe::crt_fread(to, 4, 1, file);
    if swap {
        write_u32(to, read_u32(to).swap_bytes());
    }
}

/// Destroys the language table (each entry's strings, then the array) and clears `G_LANGLIB_TABLE`. Returns what
/// `operator delete` leaves in eax, or 0 without a table (`langlib_shutdown` returns it).
pub(crate) unsafe fn langlib_free_table() -> u32 {
    let table = read_usize(G_LANGLIB_TABLE);
    if table == 0 {
        return 0;
    }
    exe::crt_vector_destructor_iterator(table, LANGLIB_ENTRY_SIZE as u32, read_u32(table - 4), LANGLIB_ENTRY_DROP);
    let delete: unsafe extern "C" fn(usize) -> u32 = core::mem::transmute(FN_CRT_OPERATOR_DELETE);
    let r = delete(table - 4);
    write_usize(G_LANGLIB_TABLE, 0);
    r
}

/// A new table of `G_LANGLIB_ENTRY_COUNT` empty entries (the count in the dword before it) in `G_LANGLIB_TABLE`;
/// false without memory (the table then 0).
pub(crate) unsafe fn langlib_new_table() -> bool {
    let n = read_u32(G_LANGLIB_ENTRY_COUNT);
    let block = exe::crt_operator_new(n.wrapping_mul(LANGLIB_ENTRY_SIZE as u32).wrapping_add(4));
    let table = if block != 0 {
        write_u32(block, n);
        exe::crt_vector_constructor_iterator(block + 4, LANGLIB_ENTRY_SIZE as u32, n, LANGLIB_ENTRY_NEW, LANGLIB_ENTRY_DROP);
        block + 4
    } else {
        0
    };
    write_usize(G_LANGLIB_TABLE, table);
    table != 0
}

/// Reads one text record into a table entry: the key (its braces taken out), the argument format, the requested
/// language's translation and piece numbers (the others skipped), then the key without spaces and with "\n" as a
/// line break.
pub(crate) unsafe fn langlib_read_entry(file: usize, e: usize, swap: bool) {
    langlib_read_line(file, LANGLIB_RECORD_TEXT);
    langlib_replace_string(e + LANGLIB_ENTRY_KEY, G_LANGLIB_LINE);
    langlib_read_line(file, LANGLIB_RECORD_ARG_FORMAT);
    langlib_replace_string(e + LANGLIB_ENTRY_ARG_FORMAT, G_LANGLIB_LINE);
    let key = read_usize(e + LANGLIB_ENTRY_KEY);
    let (mut r, mut w) = (0, 0);
    while read_u8(key + r) != 0 {
        let c = read_u8(key + r);
        if c != b'{' && c != b'}' {
            write_u8(key + w, c);
            w += 1;
        }
        r += 1;
    }
    write_u8(key + w, 0);
    let mut l = 1;
    while l < read_i32(G_LANGLIB_FILE_LANGUAGE_INDEX) {
        langlib_skip_language(file);
        l += 1;
    }
    langlib_read_line(file, LANGLIB_RECORD_TEXT);
    langlib_replace_string(e + LANGLIB_ENTRY_TRANSLATION, G_LANGLIB_LINE);
    for k in 0..10 {
        langlib_read_word(file, swap, e + LANGLIB_ENTRY_ORDER + 4 * k);
    }
    let mut l = read_i32(G_LANGLIB_FILE_LANGUAGE_INDEX) + 1;
    while l < read_i32(G_LANGLIB_FILE_LANGUAGE_COUNT) {
        langlib_skip_language(file);
        l += 1;
    }
    let (mut j, mut n) = (0, 0);
    while read_u8(key + j) != 0 {
        let c = read_u8(key + j);
        if c != b' ' {
            if c == b'\\' && read_u8(key + j + 1) == b'n' {
                write_u8(G_LANGLIB_LINE + n, b'\n');
                j += 1;
            } else {
                write_u8(G_LANGLIB_LINE + n, c);
            }
            n += 1;
        }
        j += 1;
    }
    write_u8(G_LANGLIB_LINE + n, 0);
    langlib_replace_string(e + LANGLIB_ENTRY_KEY, G_LANGLIB_LINE);
}

/// The library's state after a load, as one number: the language, its position, the available languages, the
/// counts, the last error and every table entry (strings and numbers, in order).
pub(crate) unsafe fn langlib_state_digest() -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    let mut eat = |bytes: &[u8]| {
        for &b in bytes {
            h = (h ^ b as u64).wrapping_mul(0x100000001b3);
        }
        h = (h ^ 0xff).wrapping_mul(0x100000001b3);
    };
    for g in [G_LANGLIB_LANGUAGE, G_LANGLIB_FILE_LANGUAGE_INDEX, G_LANGLIB_AVAILABLE_COUNT, G_LANGLIB_ENTRY_COUNT, G_LANGLIB_FILE_LANGUAGE_COUNT,
        G_LANGLIB_LOAD_IN_MEMORY] {
        eat(&read_u32(g).to_le_bytes());
    }
    for k in 0..(read_u32(G_LANGLIB_AVAILABLE_COUNT) as usize).min(16) {
        eat(&read_u32(G_LANGLIB_AVAILABLE + 4 * k).to_le_bytes());
    }
    eat(&c_string_bytes(G_LANGLIB_LAST_ERROR));
    eat(&c_string_bytes(G_LANGLIB_DATABASE_PATH));
    let table = read_usize(G_LANGLIB_TABLE);
    if table != 0 {
        for k in 0..read_u32(G_LANGLIB_ENTRY_COUNT) as usize {
            let (s, n) = langlib_entry_contents(table + k * LANGLIB_ENTRY_SIZE);
            for t in &s {
                eat(t);
            }
            for v in n {
                eat(&v.to_le_bytes());
            }
        }
    }
    h
}

/// The game language a Windows keyboard layout suggests (its primary language and, for English, Spanish and
/// Portuguese, the sublanguage): US English 1, other English 0, French 2, German 3, Italian 4, Spanish 5 (Mexican 18),
/// Danish 6, Dutch 7, Norwegian 8, Portuguese 9 (Brazilian 17), Swedish 10, Japanese 11, Korean 12, Polish 13,
/// Russian 14; any other 0.
pub(crate) fn langlib_language_of_keyboard(layout: u32) -> i32 {
    let sub = layout & 0xfc00;
    match layout & 0x3ff {
        0x06 => 6,
        0x07 => 3,
        0x09 => (sub == 0x400) as i32,
        0x0a => if sub == 0x800 { 18 } else { 5 },
        0x0c => 2,
        0x10 => 4,
        0x11 => 11,
        0x12 => 12,
        0x13 => 7,
        0x14 => 8,
        0x15 => 13,
        0x16 => if sub == 0x400 { 17 } else { 9 },
        0x19 => 14,
        0x1d => 10,
        _ => 0,
    }
}

/// Reads `n` bytes of language.ldb into the scratch line.
pub(crate) unsafe fn langlib_read_line(file: usize, n: u32) {
    exe::crt_fread(G_LANGLIB_LINE, 1, n, file);
}

/// Skips the record of one other language: its translation and its 10 piece numbers.
pub(crate) unsafe fn langlib_skip_language(file: usize) {
    langlib_read_line(file, LANGLIB_RECORD_TEXT);
    exe::crt_fread(G_LANGLIB_LINE, 4, 10, file);
}

/// Copies a table entry: its three strings (each replaced in `entry`) and its 10 piece numbers.
pub(crate) unsafe fn langlib_copy_entry(entry: usize, from: usize) {
    for slot in [LANGLIB_ENTRY_KEY, LANGLIB_ENTRY_ARG_FORMAT, LANGLIB_ENTRY_TRANSLATION] {
        langlib_replace_string(entry + slot, read_usize(from + slot));
    }
    for k in 0..10 {
        write_u32(entry + LANGLIB_ENTRY_ORDER + 4 * k, read_u32(from + LANGLIB_ENTRY_ORDER + 4 * k));
    }
}

/// Whether two C strings are equal (strcmp == 0).
pub(crate) unsafe fn c_string_bytes_eq(a: usize, b: usize) -> bool {
    let mut i = 0;
    loop {
        let c = read_u8(a + i);
        if c != read_u8(b + i) {
            return false;
        }
        if c == 0 {
            return true;
        }
        i += 1;
    }
}

/// The English rules: "upper" puts the first letter in upper case; the mark after "s" or "S" adds the possessive
/// ("'" after a final "s" or "S", otherwise "'s"); the mark before "an" or "An" gives the article by the first letter
/// ("an " or "An " before a vowel, otherwise "a " or "A "). Returns false (the caller returns null) for a possessive
/// of an empty text.
pub(crate) unsafe fn grammar_english(before: usize, after: usize, text: &mut Vec<u8>, prefix: &mut Vec<u8>, suffix: &mut Vec<u8>) -> bool {
    if c_string_bytes_eq(before, GRAMMAR_MARK_UPPER) {
        grammar_upper_first(text);
    }
    if c_string_bytes_eq(after, GRAMMAR_MARK_S) || c_string_bytes_eq(after, ENGLISH_MARK_S_UPPER) {
        let Some(&last) = text.last() else {
            covered!("r7_01_1 english possessive of nothing");
            return false;
        };
        covered!("r7_01_1 english possessive");
        // the original writes them with sprintf, as formats without "%"
        *suffix = grammar_string(if last == b'S' || last == b's' { ENGLISH_APOSTROPHE } else { ENGLISH_APOSTROPHE_S });
    }
    let vowel = matches!(text.first(), Some(b'A' | b'E' | b'I' | b'O' | b'U' | b'a' | b'e' | b'i' | b'o' | b'u'));
    if c_string_bytes_eq(before, ENGLISH_MARK_AN) {
        covered!("r7_01_1 english article");
        *prefix = grammar_string(if vowel { ENGLISH_AN } else { ENGLISH_A });
    } else if c_string_bytes_eq(before, ENGLISH_MARK_AN_UPPER) {
        covered!("r7_01_1 english article");
        *prefix = grammar_string(if vowel { ENGLISH_AN_UPPER } else { ENGLISH_A_UPPER });
    }
    true
}

/// The Portuguese rules. Before the text: "upper" puts the first letter in upper case, "lower" the whole text in lower
/// case, and the marks of `PORTUGUESE_BEFORE` the article or preposition by the first gender byte (0 masculine, 1
/// feminine, 2 masculine plural, 3 feminine plural, 4 without article); any other mark that is not empty is erased in
/// the caller's string. After the text: "s" adds nothing, the marks of `PORTUGUESE_AFTER` the participle by the second
/// gender byte, and any other mark that is not empty is erased.
pub(crate) unsafe fn grammar_portuguese(before: usize, after: usize, genders: (i8, i8), text: &mut [u8], prefix: &mut Vec<u8>, suffix: &mut Vec<u8>) {
    if c_string_bytes_eq(before, GRAMMAR_MARK_UPPER) {
        covered!("r7_01_1 portuguese upper");
        grammar_upper_first(text);
    } else if c_string_bytes_eq(before, GRAMMAR_MARK_LOWER) {
        covered!("r7_01_1 portuguese lower");
        grammar_lower_all(text);
    } else if let Some(rule) = grammar_rule(&PORTUGUESE_BEFORE, before) {
        covered!("r7_01_1 portuguese article");
        *prefix = if genders.0 == GRAMMAR_GENDER_NONE && rule.marks.contains(&PORTUGUESE_OF[0]) {
            Vec::new()
        } else {
            grammar_form(rule.forms, genders.0)
        };
    } else if read_u8(before) != 0 {
        covered!("r7_01_1 portuguese unknown mark before");
        write_u8(before, 0);
    }
    if c_string_bytes_eq(after, GRAMMAR_MARK_S) {
        suffix.clear();
    } else if let Some(rule) = grammar_rule(&PORTUGUESE_AFTER, after) {
        covered!("r7_01_1 portuguese participle");
        *suffix = grammar_form(rule.forms, genders.1);
    } else if read_u8(after) != 0 {
        covered!("r7_01_1 portuguese unknown mark after");
        write_u8(after, 0);
    }
}

/// The French rules (the tables have six forms by gender byte: 0 and 2 masculine, 1 feminine, 3 plural, 4 and 5 the
/// elided forms). Before the text: "upper" puts the first letter in upper case, "lower" the whole text in lower case;
/// "La position"/"la position" give "L'"/"l'" before a lower-case vowel (a e i o u) and "Le "/"le " otherwise; "de
/// month" puts the first letter in lower case and gives "d'" before a vowel, "de " otherwise; the marks of
/// `FRENCH_BEFORE` take the article by the first gender byte ("de la" with gender 0 gives "d'" before a vowel,
/// A E I O U Y in either case), those of `FRENCH_BEFORE_BY_SECOND` by the second; "match de" gives "match " before a
/// text starting with "Amical"/"amical" and "match de " otherwise; "STAD"/"à Stadium" give "au " before "Stade",
/// "Stadium" or "Parc", turn a leading "les "/"Les "/"le "/"Le " into "aux "/"Aux "/"au "/"Au ", and give "à "
/// otherwise; any other mark that is not empty is erased in the caller's string. After the text: "s" adds nothing,
/// the marks of `FRENCH_AFTER` the verb by the second gender byte, and any other mark that is not empty is erased.
pub(crate) unsafe fn grammar_french(before: usize, after: usize, genders: (i8, i8), text: &mut Vec<u8>, prefix: &mut Vec<u8>, suffix: &mut Vec<u8>) {
    if c_string_bytes_eq(before, GRAMMAR_MARK_UPPER) {
        covered!("r7_01_1 french upper");
        grammar_upper_first(text);
    } else if c_string_bytes_eq(before, GRAMMAR_MARK_LOWER) {
        covered!("r7_01_1 french lower");
        grammar_lower_all(text);
    } else if c_string_bytes_eq(before, FRENCH_MARK_LA_POSITION_UPPER) || c_string_bytes_eq(before, FRENCH_MARK_LA_POSITION) {
        covered!("r7_01_1 french position");
        let vowel = matches!(text.first(), Some(b'a' | b'e' | b'i' | b'o' | b'u'));
        let upper = c_string_bytes_eq(before, FRENCH_MARK_LA_POSITION_UPPER);
        *prefix = grammar_string(match (upper, vowel) {
            (true, true) => FRENCH_L_UPPER,
            (true, false) => FRENCH_LE_UPPER,
            (false, true) => FRENCH_L,
            (false, false) => FRENCH_LE,
        });
    } else if c_string_bytes_eq(before, FRENCH_MARK_DE_MONTH) {
        covered!("r7_01_1 french month");
        if let Some(c) = text.first_mut() {
            *c = exe::at_9465fc(*c as i8 as i32) as u8;
        }
        let vowel = matches!(text.first(), Some(b'a' | b'e' | b'i' | b'o' | b'u'));
        *prefix = grammar_string(if vowel { FRENCH_D } else { FRENCH_DE });
    } else if let Some(rule) = grammar_rule(&FRENCH_BEFORE, before) {
        covered!("r7_01_1 french article");
        let vowel = matches!(text.first(), Some(b'A' | b'E' | b'I' | b'O' | b'U' | b'Y' | b'a' | b'e' | b'i' | b'o' | b'u' | b'y'));
        *prefix = if genders.0 == 0 && vowel && rule.marks.contains(&FRENCH_MARK_DE_LA) {
            grammar_string(FRENCH_D)
        } else {
            grammar_form(rule.forms, genders.0)
        };
    } else if let Some(rule) = grammar_rule(&FRENCH_BEFORE_BY_SECOND, before) {
        covered!("r7_01_1 french team");
        *prefix = grammar_form(rule.forms, genders.1);
    } else if c_string_bytes_eq(before, FRENCH_MARK_MATCH) {
        covered!("r7_01_1 french match");
        let friendly = FRENCH_FRIENDLY.iter().any(|&s| french_starts_with(text, s));
        *prefix = grammar_string(if friendly { FRENCH_MATCH } else { FRENCH_MATCH_DE });
    } else if FRENCH_MARKS_STADIUM.iter().any(|&m| c_string_bytes_eq(before, m)) {
        if FRENCH_GROUNDS.iter().any(|&s| french_starts_with(text, s)) {
            covered!("r7_01_1 french ground");
            *prefix = grammar_string(FRENCH_AU);
        } else if let Some(&(article, format)) = FRENCH_GROUND_ARTICLES.iter().find(|&&(a, _)| french_starts_with(text, a)) {
            covered!("r7_01_1 french ground with article");
            // the original sprintfs the format into the output, which the tail then keeps instead of the text
            let mut joined = grammar_string(format);
            joined.truncate(joined.len() - 2); // the "%s"
            joined.extend_from_slice(&text[c_string_len(article)..]);
            *text = joined;
        } else {
            covered!("r7_01_1 french ground");
            *prefix = grammar_string(FRENCH_A);
        }
    } else if read_u8(before) != 0 {
        covered!("r7_01_1 french unknown mark before");
        write_u8(before, 0);
    }
    if c_string_bytes_eq(after, GRAMMAR_MARK_S) {
        suffix.clear();
    } else if let Some(rule) = grammar_rule(&FRENCH_AFTER, after) {
        covered!("r7_01_1 french verb");
        *suffix = grammar_form(rule.forms, genders.1);
    } else if read_u8(after) != 0 {
        covered!("r7_01_1 french unknown mark after");
        write_u8(after, 0);
    }
}

/// The French contraction on the joined output (0x67099b, after the common tail, French only): the first "de le "
/// (or, without one, the first "de Le ") becomes "du "; without either, the first "à le " (or "à Le ") becomes
/// "au ". Only one is contracted per call.
pub(crate) unsafe fn grammar_french_contraction(out: &mut Vec<u8>) {
    let (at, cut) = if let Some(at) = french_find(out, FRENCH_DE_LE[0]).or_else(|| french_find(out, FRENCH_DE_LE[1])) {
        (at, 3)
    } else if let Some(at) = french_find(out, FRENCH_A_LE[0]).or_else(|| french_find(out, FRENCH_A_LE[1])) {
        out[at] = b'a';
        (at, 2)
    } else {
        return;
    };
    covered!("r7_01_1 french contraction");
    out[at + 1] = b'u';
    out.drain(at + 2..at + 2 + cut);
}

/// The Italian rules. Before the text: "upper" puts the first letter in upper case, "lower" the whole text in lower
/// case, and the marks of `ITALIAN_BEFORE` ("la", "della", "nella", "alla", "una", "Qualificata"...) the article,
/// preposition or participle by the first gender byte (0..8; anything else gives " "); any other mark that is not
/// empty is erased in the caller's string. After the text: "s" adds nothing, "partita (ban)" gives " partita" for a
/// second gender byte up to 1 and " partite" above, the marks of `ITALIAN_AFTER` ("eliminata", "promossa",
/// "giorno"...) the participle or noun by the second gender byte (0..8; anything else gives " "), and any other mark
/// that is not empty is erased.
pub(crate) unsafe fn grammar_italian(before: usize, after: usize, genders: (i8, i8), text: &mut [u8], prefix: &mut Vec<u8>, suffix: &mut Vec<u8>) {
    if c_string_bytes_eq(before, GRAMMAR_MARK_UPPER) {
        covered!("r7_01_1 italian upper");
        grammar_upper_first(text);
    } else if c_string_bytes_eq(before, GRAMMAR_MARK_LOWER) {
        covered!("r7_01_1 italian lower");
        grammar_lower_all(text);
    } else if let Some(rule) = grammar_rule(&ITALIAN_BEFORE, before) {
        covered!("r7_01_1 italian article");
        *prefix = grammar_form(rule.forms, genders.0);
    } else if read_u8(before) != 0 {
        covered!("r7_01_1 italian unknown mark before");
        write_u8(before, 0);
    }
    if c_string_bytes_eq(after, GRAMMAR_MARK_S) {
        suffix.clear();
    } else if c_string_bytes_eq(after, ITALIAN_MARK_MATCH_BAN) {
        covered!("r7_01_1 italian match ban");
        *suffix = grammar_string(if genders.1 <= 1 { ITALIAN_MATCH } else { ITALIAN_MATCHES });
    } else if let Some(rule) = grammar_rule(&ITALIAN_AFTER, after) {
        covered!("r7_01_1 italian participle");
        *suffix = grammar_form(rule.forms, genders.1);
    } else if read_u8(after) != 0 {
        covered!("r7_01_1 italian unknown mark after");
        write_u8(after, 0);
    }
}

/// The Spanish rules. Before the text: "upper" puts the first letter in upper case, "lower" the whole text in lower
/// case, and the marks of `SPANISH_BEFORE` ("el", "El", "del", "DEL", "al", "un", "Un") the article or preposition by
/// the first gender byte (0..5; anything else gives " ", and "del"/"de la" with `GRAMMAR_GENDER_NONE` gives nothing);
/// any other mark that is not empty is erased in the caller's string. After the text, two lists in turn, by the
/// second gender byte: the first ("s", which adds nothing, the verbs of `SPANISH_AFTER_FIRST_VERBS` and the
/// participles of `SPANISH_AFTER_FIRST_RULES`), then the second (`SPANISH_AFTER_SECOND_*`), which overwrites; a mark
/// that is not empty and in neither list is erased.
pub(crate) unsafe fn grammar_spanish(before: usize, after: usize, genders: (i8, i8), text: &mut [u8], prefix: &mut Vec<u8>, suffix: &mut Vec<u8>) {
    if c_string_bytes_eq(before, GRAMMAR_MARK_UPPER) {
        covered!("r7_01_1 spanish upper");
        grammar_upper_first(text);
    } else if c_string_bytes_eq(before, GRAMMAR_MARK_LOWER) {
        covered!("r7_01_1 spanish lower");
        grammar_lower_all(text);
    } else if let Some(rule) = grammar_rule(&SPANISH_BEFORE, before) {
        covered!("r7_01_1 spanish article");
        *prefix = if genders.0 == GRAMMAR_GENDER_NONE && rule.marks.contains(&SPANISH_OF[0]) {
            Vec::new()
        } else {
            grammar_form(rule.forms, genders.0)
        };
    } else if read_u8(before) != 0 {
        covered!("r7_01_1 spanish unknown mark before");
        write_u8(before, 0);
    }
    let mut known = true;
    if c_string_bytes_eq(after, GRAMMAR_MARK_S) {
        suffix.clear();
    } else if let Some(verb) = spanish_verb(&SPANISH_AFTER_FIRST_VERBS, after) {
        covered!("r7_01_1 spanish verb");
        *suffix = spanish_verb_form(verb, genders.1);
    } else if let Some(rule) = grammar_rule(&SPANISH_AFTER_FIRST_RULES, after) {
        covered!("r7_01_1 spanish participle");
        *suffix = grammar_form(rule.forms, genders.1);
    } else {
        known = false;
    }
    if let Some(verb) = spanish_verb(&SPANISH_AFTER_SECOND_VERBS, after) {
        covered!("r7_01_1 spanish second verb");
        *suffix = spanish_verb_form(verb, genders.1);
    } else if let Some(rule) = grammar_rule(&SPANISH_AFTER_SECOND_RULES, after) {
        covered!("r7_01_1 spanish second participle");
        *suffix = grammar_form(rule.forms, genders.1);
    } else if !known && read_u8(after) != 0 {
        covered!("r7_01_1 spanish unknown mark after");
        write_u8(after, 0);
    }
}

/// The German rules. Before the text, in this order: "upper" and "Upper" put the first letter in upper case, "lower"
/// the whole text in lower case, "upper_pos1".."upper_pos3" replace a player type word by its case form 1..3 and put
/// the first letter in upper case, "pos1".."pos3" only replace it; then the marks of `GERMAN_BEFORE` give the article,
/// preposition or verb by the first gender byte ("Ein" with 4 gives nothing and puts the first letter in upper case);
/// any other mark that is not empty is erased in the caller's string. After the text, a first chain: the marks of
/// `GERMAN_SCOPES` replace the text by a competition word (gender byte 0..9, otherwise nothing), the marks of
/// `GERMAN_AFTER` give the verb or ending by the second gender byte, and "s" with `GRAMMAR_GENDER_NONE` the possessive
/// ("" after a final "s" or "S", otherwise "s"); then a second chain whatever the first one did: the marks of
/// `GERMAN_AFTER_LAST` overwrite the suffix, and a mark that is not empty and that neither chain knows is erased.
/// Returns false (the caller returns null) for a possessive of an empty text.
pub(crate) unsafe fn grammar_german(before: usize, after: usize, genders: (i8, i8), text: &mut Vec<u8>, prefix: &mut Vec<u8>, suffix: &mut Vec<u8>) -> bool {
    if c_string_bytes_eq(before, GRAMMAR_MARK_UPPER) || c_string_bytes_eq(before, GERMAN_MARK_UPPER) {
        covered!("r7_01_1 german upper");
        grammar_upper_first(text);
    } else if c_string_bytes_eq(before, GRAMMAR_MARK_LOWER) {
        covered!("r7_01_1 german lower");
        grammar_lower_all(text);
    } else if let Some(k) = GERMAN_MARK_UPPER_POS.iter().position(|&m| c_string_bytes_eq(before, m)) {
        covered!("r7_01_1 german player type");
        german_player_type(text, k as u32 + 1);
        grammar_upper_first(text);
    } else if let Some(k) = GERMAN_MARK_POS.iter().position(|&m| c_string_bytes_eq(before, m)) {
        covered!("r7_01_1 german player type");
        german_player_type(text, k as u32 + 1);
    } else if let Some(rule) = german_rule(&GERMAN_BEFORE, before) {
        covered!("r7_01_1 german article");
        *prefix = grammar_form(&rule.forms, genders.0);
        if rule.mark == GERMAN_MARK_EIN && genders.0 == 4 {
            grammar_upper_first(text);
        }
    } else if read_u8(before) != 0 {
        covered!("r7_01_1 german unknown mark before");
        write_u8(before, 0);
    }
    let mut known = true;
    if let Some(scope) = GERMAN_SCOPES.iter().find(|r| c_string_bytes_eq(after, r.mark)) {
        covered!("r7_01_1 german competition word");
        if (0..=9).contains(&genders.1) {
            *text = grammar_string(scope.names[genders.1 as usize]);
        }
    } else if let Some(rule) = german_rule(&GERMAN_AFTER, after) {
        if rule.mark == GRAMMAR_MARK_S && genders.1 == GRAMMAR_GENDER_NONE {
            let Some(&last) = text.last() else {
                covered!("r7_01_1 german possessive of nothing");
                return false;
            };
            covered!("r7_01_1 german possessive");
            *suffix = grammar_string(if last == b'S' || last == b's' { STR_EMPTY } else { GRAMMAR_MARK_S });
        } else {
            covered!("r7_01_1 german verb");
            *suffix = grammar_form(&rule.forms, genders.1);
        }
    } else {
        known = false;
    }
    if let Some(rule) = german_rule(&GERMAN_AFTER_LAST, after) {
        covered!("r7_01_1 german second verb");
        *suffix = grammar_form(&rule.forms, genders.1);
    } else if !known && read_u8(after) != 0 {
        covered!("r7_01_1 german unknown mark after");
        write_u8(after, 0);
    }
    true
}

/// The Dutch rules: only the mark after "s" or "S" counts (the mark before is ignored, not erased): the possessive
/// adds "s", or nothing after a final "s" or "S". Returns false (the caller returns null) for a possessive of an empty
/// text.
pub(crate) unsafe fn grammar_dutch(after: usize, text: &[u8], suffix: &mut Vec<u8>) -> bool {
    if !c_string_bytes_eq(after, GRAMMAR_MARK_S) && !c_string_bytes_eq(after, ENGLISH_MARK_S_UPPER) {
        return true;
    }
    let Some(&last) = text.last() else {
        covered!("r7_01_1 dutch possessive of nothing");
        return false;
    };
    covered!("r7_01_1 dutch possessive");
    // the original writes it with sprintf, as a format without "%"
    *suffix = if last == b'S' || last == b's' { Vec::new() } else { grammar_string(GRAMMAR_MARK_S) };
    true
}

/// The Danish rules. Before the text: "upper" puts the first letter in upper case and "lower" the whole text in lower
/// case (except "FIFA", "UEFA" and "CONCACAF", which go on to the rules after the text), and then the mark after is
/// not read; other marks are ignored, not erased. After the text: "e" adds "e"; "s" or "S" give the possessive
/// (`scandinavian_possessive` with `DANISH_CLUB_SUFFIXES`; at the end nothing is added after "c" either). The gender
/// bytes are not used. Returns false (the caller returns null) for a possessive of an empty text.
pub(crate) unsafe fn grammar_danish(before: usize, after: usize, text: &mut Vec<u8>, suffix: &mut Vec<u8>) -> bool {
    if c_string_bytes_eq(before, GRAMMAR_MARK_UPPER) {
        covered!("r7_01_1 danish upper");
        grammar_upper_first(text);
        return true;
    }
    if c_string_bytes_eq(before, GRAMMAR_MARK_LOWER) && scandinavian_lower(text) {
        covered!("r7_01_1 danish lower");
        return true;
    }
    if c_string_bytes_eq(after, DANISH_MARK_E) {
        covered!("r7_01_1 danish e");
        *suffix = grammar_string(DANISH_MARK_E);
    } else if c_string_bytes_eq(after, GRAMMAR_MARK_S) || c_string_bytes_eq(after, ENGLISH_MARK_S_UPPER) {
        return scandinavian_possessive(DANISH_CLUB_SUFFIXES, DANISH_POSSESSIVE_FINAL_KEPT, after, text);
    }
    true
}

/// The Swedish rules. Before the text: "upper" puts the first letter in upper case; "lower" the whole text in lower
/// case (except "FIFA", "UEFA" and "CONCACAF", which go on to the rules after the text); "upper_the 1"/"upper_the 2"
/// replace a player type word (`SWEDISH_PLAYER_TYPES`) by its form 1 or 2 and put the first letter in upper case;
/// "the 1"/"the 2" the same without the upper case. Any of these ends the rules. Otherwise, after the text: "en" and
/// "a" are added as they are, and "s"/"S" give the possessive (`scandinavian_possessive`). Other marks are ignored and
/// left as they are; the gender bytes are not used. Returns false (the caller returns null) for the possessive of an
/// empty text.
pub(crate) unsafe fn grammar_swedish(before: usize, after: usize, text: &mut Vec<u8>, suffix: &mut Vec<u8>) -> bool {
    if c_string_bytes_eq(before, GRAMMAR_MARK_UPPER) {
        covered!("r7_01_1 swedish upper");
        grammar_upper_first(text);
        return true;
    }
    if c_string_bytes_eq(before, GRAMMAR_MARK_LOWER) && scandinavian_lower(text) {
        covered!("r7_01_1 swedish lower");
        return true;
    }
    for form in 1..=2 {
        if c_string_bytes_eq(before, GRAMMAR_MARK_UPPER_THE[form - 1]) {
            covered!("r7_01_1 swedish player type upper");
            grammar_player_type_form(SWEDISH_PLAYER_TYPES, SWEDISH_PLAYER_TYPE_ROW, form, text);
            grammar_upper_first(text);
            return true;
        }
        if c_string_bytes_eq(before, GRAMMAR_MARK_THE[form - 1]) {
            covered!("r7_01_1 swedish player type");
            grammar_player_type_form(SWEDISH_PLAYER_TYPES, SWEDISH_PLAYER_TYPE_ROW, form, text);
            return true;
        }
    }
    if let Some(&mark) = SWEDISH_SUFFIX_MARKS.iter().find(|&&m| c_string_bytes_eq(after, m)) {
        covered!("r7_01_1 swedish suffix");
        *suffix = grammar_string(mark);
    } else if c_string_bytes_eq(after, GRAMMAR_MARK_S) || c_string_bytes_eq(after, ENGLISH_MARK_S_UPPER) {
        return scandinavian_possessive(SWEDISH_CLUB_SUFFIXES, GRAMMAR_POSSESSIVE_SIBILANTS, after, text);
    }
    true
}

/// The Norwegian rules. Before the text: "upper" puts the first letter in upper case; "lower" the whole text in lower
/// case (except "FIFA", "UEFA" and "CONCACAF", which go on to the next marks); "En"/"en" give the article "En "/"en "
/// when the first gender byte is 0 and "Et "/"et " for any other byte, and "En_lower"/"en_lower" the same with the
/// whole text in lower case; "upper_the 1".."upper_the 3" replace a player type word (`LANGLIB_NORWEGIAN_PLAYER_TYPES`)
/// by its form 1 to 3 and put the first letter in upper case; "the 1".."the 3" the same without the upper case. Any of
/// these ends the rules. Otherwise, after the text: "ens" adds "ens" to a text longer than 4 that ends in " Cup" or
/// " cup", and "s"/"S" give the possessive (`scandinavian_possessive`). Other marks are ignored and left as they are.
/// Returns false (the caller returns null) for the possessive of an empty text.
pub(crate) unsafe fn grammar_norwegian(before: usize, after: usize, genders: (i8, i8), text: &mut Vec<u8>, prefix: &mut Vec<u8>) -> bool {
    if c_string_bytes_eq(before, GRAMMAR_MARK_UPPER) {
        covered!("r7_01_1 norwegian upper");
        grammar_upper_first(text);
        return true;
    }
    if c_string_bytes_eq(before, GRAMMAR_MARK_LOWER) && scandinavian_lower(text) {
        covered!("r7_01_1 norwegian lower");
        return true;
    }
    if let Some(article) = NORWEGIAN_ARTICLES.iter().find(|a| c_string_bytes_eq(before, a.mark)) {
        covered!("r7_01_1 norwegian article");
        *prefix = grammar_string(article.forms[(genders.0 != 0) as usize]);
        if article.lower {
            grammar_lower_all(text);
        }
        return true;
    }
    for form in 1..=3 {
        if c_string_bytes_eq(before, GRAMMAR_MARK_UPPER_THE[form - 1]) {
            covered!("r7_01_1 norwegian player type upper");
            grammar_player_type_form(LANGLIB_NORWEGIAN_PLAYER_TYPES, NORWEGIAN_PLAYER_TYPE_ROW, form, text);
            grammar_upper_first(text);
            return true;
        }
    }
    for form in 1..=3 {
        if c_string_bytes_eq(before, GRAMMAR_MARK_THE[form - 1]) {
            covered!("r7_01_1 norwegian player type");
            grammar_player_type_form(LANGLIB_NORWEGIAN_PLAYER_TYPES, NORWEGIAN_PLAYER_TYPE_ROW, form, text);
            return true;
        }
    }
    if c_string_bytes_eq(after, NORWEGIAN_MARK_ENS) {
        if text.len() > 4 && NORWEGIAN_CUP_ENDINGS.iter().any(|&e| text.ends_with(&grammar_string(e))) {
            covered!("r7_01_1 norwegian cup genitive");
            text.extend_from_slice(NORWEGIAN_ENS);
        }
    } else if c_string_bytes_eq(after, GRAMMAR_MARK_S) || c_string_bytes_eq(after, ENGLISH_MARK_S_UPPER) {
        return scandinavian_possessive(NORWEGIAN_CLUB_SUFFIXES, GRAMMAR_POSSESSIVE_SIBILANTS, after, text);
    }
    true
}

/// The first rule of `rules` that `mark` selects.
pub(crate) unsafe fn grammar_rule(rules: &'static [GrammarRule], mark: usize) -> Option<&'static GrammarRule> {
    rules.iter().find(|r| r.marks.iter().any(|&m| c_string_bytes_eq(mark, m)))
}

/// The form for a gender byte: `forms` are indexed by it, anything past them (or negative) gives " ".
pub(crate) unsafe fn grammar_form(forms: &[usize], gender: i8) -> Vec<u8> {
    match usize::try_from(gender).ok().and_then(|g| forms.get(g)) {
        Some(&form) => grammar_string(form),
        None => grammar_string(GRAMMAR_SPACE),
    }
}

/// The first letter of the text in upper case.
pub(crate) unsafe fn grammar_upper_first(text: &mut [u8]) {
    if let Some(c) = text.first_mut() {
        *c = exe::at_9471cd(*c as i8 as i32) as u8;
    }
}

/// The whole text in lower case.
pub(crate) unsafe fn grammar_lower_all(text: &mut [u8]) {
    text.iter_mut().for_each(|c| *c = exe::at_9465fc(*c as i8 as i32) as u8);
}

/// The Spanish verb whose mark is `mark`.
pub(crate) unsafe fn spanish_verb(verbs: &'static [SpanishVerb], mark: usize) -> Option<&'static SpanishVerb> {
    verbs.iter().find(|v| c_string_bytes_eq(mark, v.mark))
}

/// The form of a Spanish verb for a gender byte: 3 and 4 the plural, 0, 1, 2 and 5 the singular, anything else " ".
pub(crate) unsafe fn spanish_verb_form(verb: &SpanishVerb, gender: i8) -> Vec<u8> {
    grammar_string(match gender {
        3 | 4 => verb.plural,
        0..=5 => verb.singular,
        _ => GRAMMAR_SPACE,
    })
}

/// The first German rule of `rules` that `mark` selects.
pub(crate) unsafe fn german_rule(rules: &'static [GermanRule], mark: usize) -> Option<&'static GermanRule> {
    rules.iter().find(|r| c_string_bytes_eq(mark, r.mark))
}

/// Replaces a player type word of the text by its case form 1, 2 or 3 (`langlib_inflect_german_player_type`, on a
/// copy with room for the longer form, as the original's 0x800 buffer).
pub(crate) unsafe fn german_player_type(text: &mut Vec<u8>, form: u32) {
    let mut buffer = text.clone();
    buffer.resize(text.len() + GERMAN_PLAYER_TYPE_ROOM, 0);
    langlib_inflect_german_player_type(buffer.as_mut_ptr() as usize, form);
    *text = grammar_string(buffer.as_ptr() as usize);
}

/// Whether `text` starts with the exe string at `s` (the original's `strstr(text, s) == text`).
pub(crate) unsafe fn french_starts_with(text: &[u8], s: usize) -> bool {
    text.starts_with(&grammar_string(s))
}

/// The first place of the exe string at `s` in `out` (the original's strstr).
pub(crate) unsafe fn french_find(out: &[u8], s: usize) -> Option<usize> {
    let needle = grammar_string(s);
    out.windows(needle.len()).position(|w| w == needle.as_slice())
}

/// Replaces the text by its form `form` when it is one of the base forms of a player type table (rows of `row` bytes,
/// ended by an empty base form); any other text stays as it is. In place, this is what
/// `langlib_inflect_norwegian_player_type` (0x6820a0) does with the Norwegian table.
pub(crate) unsafe fn grammar_player_type_form(table: usize, row: usize, form: usize, text: &mut Vec<u8>) {
    let mut at = table;
    while read_u8(read_usize(at)) != 0 {
        if grammar_string(read_usize(at)) == *text {
            *text = grammar_string(read_usize(at + 4 * form));
            return;
        }
        at += row;
    }
}

/// "lower" in Danish, Swedish and Norwegian: the whole text in lower case and true, or false (and the text as it is)
/// for "FIFA", "UEFA" and "CONCACAF".
pub(crate) unsafe fn scandinavian_lower(text: &mut [u8]) -> bool {
    if GRAMMAR_LOWER_EXCEPTIONS.iter().any(|&s| grammar_string(s) == text) {
        covered!("r7_01_1 scandinavian lower kept");
        return false;
    }
    grammar_lower_all(text);
    true
}

/// The possessive of the marks "s" and "S" after the text in Danish, Swedish and Norwegian. The first suffix of the
/// list `suffixes` that the text ends with (and is longer than) takes the mark before it ("Malmö B" + "s" gives
/// "Malmös B"); with none, the mark goes at the end. Nothing is added when the letter before the suffix is s, x or z
/// (either case), or when the last letter is one of `final_kept` (the same letters; in Danish also "c"). Returns false
/// (the caller returns null) for an empty text.
///
/// Defect of the original: it compares the suffix with the caller's text at `length - suffix length` also when the
/// text is shorter than the suffix, reading before the text; a match there leaves a pointer into the uninitialized
/// stack. The copy treats a text shorter than the suffix as no match.
pub(crate) unsafe fn scandinavian_possessive(suffixes: usize, final_kept: &[u8], after: usize, text: &mut Vec<u8>) -> bool {
    let (mut cut, mut kept) = (text.len(), final_kept);
    let mut at = suffixes;
    while !c_string_bytes_eq(read_usize(at), GRAMMAR_LIST_END) {
        let suffix = grammar_string(read_usize(at));
        if text.len() > suffix.len() && text.ends_with(&suffix) {
            covered!("r7_01_1 scandinavian possessive before a suffix");
            (cut, kept) = (text.len() - suffix.len(), GRAMMAR_POSSESSIVE_SIBILANTS);
            break;
        }
        at += 4;
    }
    let Some(&last) = text[..cut].last() else {
        covered!("r7_01_1 scandinavian possessive of nothing");
        return false;
    };
    if !kept.contains(&last) {
        covered!("r7_01_1 scandinavian possessive");
        let mark = grammar_string(after);
        text.splice(cut..cut, mark);
    }
    true
}

/// The current game language (Langlib.cpp, i32): -1 before `langlib_setup` and after `langlib_shutdown`, 0 English
/// (no table), otherwise the language id of language.ldb (2 French, 3 German, 4 Italian, 9 Portuguese...).
pub(crate) const G_LANGLIB_LANGUAGE: usize = 0x9eb2dc;

/// `langlib_setup`'s flag (u32): 1 loads the whole language into the table, 0 makes every lookup read the file.
pub(crate) const G_LANGLIB_LOAD_IN_MEMORY: usize = 0xb647b0;

/// The ids of the languages language.ldb has (i32 each), `G_LANGLIB_AVAILABLE_COUNT` of them.
pub(crate) const G_LANGLIB_AVAILABLE: usize = 0xb64764;

/// The number of languages in language.ldb (i32), English included.
pub(crate) const G_LANGLIB_FILE_LANGUAGE_COUNT: usize = 0xb6616c;

/// The position of the current language in language.ldb's list (i32, -1 none): its block in each text record.
pub(crate) const G_LANGLIB_FILE_LANGUAGE_INDEX: usize = 0xb65868;

/// The path of language.ldb (`langlib_setup`).
pub(crate) const G_LANGLIB_DATABASE_PATH: usize = 0xb6586c;

/// The library's last error message.
pub(crate) const G_LANGLIB_LAST_ERROR: usize = 0xb65004;

/// The table of the loaded language: `G_LANGLIB_ENTRY_COUNT` entries of `LANGLIB_ENTRY_SIZE` bytes, sorted by key,
/// with the count in the dword before it (a C++ array).
pub(crate) const G_LANGLIB_TABLE: usize = 0xb679f0;

/// "E:\dev\CM3\cm3 00-01\si\code\Langlib.cpp" (the error boxes).
pub(crate) const LANGLIB_CPP: usize = 0x9ed840;

/// "rb".
pub(crate) const LANGLIB_READ_MODE: usize = 0x98f928;

/// "Unable to open database file".
pub(crate) const LANGLIB_UNABLE_TO_OPEN: usize = 0x9ed8dc;

pub(crate) const LANGLIB_ENTRY_KEY: usize = 0;

pub(crate) const LANGLIB_ENTRY_ARG_FORMAT: usize = 4;

pub(crate) const LANGLIB_ENTRY_TRANSLATION: usize = 8;

pub(crate) const LANGLIB_ENTRY_ORDER: usize = 0xc;

/// The size of a text and of a translation in a language.ldb record.
pub(crate) const LANGLIB_RECORD_TEXT: u32 = 0x800;

/// The size of the argument format in a language.ldb record.
pub(crate) const LANGLIB_RECORD_ARG_FORMAT: u32 = 0x1e;

/// `langlib_compare_string_ptrs` (0x682060), the order of the language table, given to the C runtime by address.
pub(crate) const LANGLIB_KEY_ORDER: usize = 0x682060;

/// The German player type words, as `LANGLIB_NORWEGIAN_PLAYER_TYPES`.
pub(crate) const LANGLIB_GERMAN_PLAYER_TYPES: usize = 0x9eb7ac;

/// The size of one row of a player type table.
pub(crate) const LANGLIB_PLAYER_TYPE_ROW: usize = 0x10;

/// The grammar modifier's output (0x800 bytes): zeroed on entry, returned by every call that ends normally.
pub(crate) const G_LANGLIB_GRAMMAR_OUT: usize = 0xb64804;

/// The marks shared by the languages (strings of the exe, compared with strcmp).
pub(crate) const GRAMMAR_MARK_UPPER: usize = 0x9f15ec; // "upper"

pub(crate) const GRAMMAR_MARK_LOWER: usize = 0x9f15c0; // "lower"

pub(crate) const GRAMMAR_MARK_S: usize = 0x99c368; // "s"

/// " ": the article or ending of a gender the rules do not know.
pub(crate) const GRAMMAR_SPACE: usize = 0x9f1308;

/// The English marks and their texts.
pub(crate) const ENGLISH_MARK_S_UPPER: usize = 0x9f15e8; // "S"

pub(crate) const ENGLISH_MARK_AN: usize = 0x9f15dc; // "an"

pub(crate) const ENGLISH_MARK_AN_UPPER: usize = 0x9f15d0; // "An"

pub(crate) const ENGLISH_APOSTROPHE: usize = 0x9f15e0; // "'"

pub(crate) const ENGLISH_APOSTROPHE_S: usize = 0x9f15e4; // "'s"

pub(crate) const ENGLISH_AN: usize = 0x9f15d8; // "an "

pub(crate) const ENGLISH_A: usize = 0x9f15d4; // "a "

pub(crate) const ENGLISH_AN_UPPER: usize = 0x9f15cc; // "An "

pub(crate) const ENGLISH_A_UPPER: usize = 0x9f15c8; // "A "

/// The Portuguese marks before the text: the article or preposition goes before it. A gender byte out of 0..4 gives
/// " ", except for "do"/"di" with `GRAMMAR_GENDER_NONE`, which gives nothing (`PORTUGUESE_OF`).
pub(crate) const PORTUGUESE_BEFORE: [GrammarRule; 12] = [
    // "no": "no ", "na ", "nos ", "nas ", "em "
    GrammarRule { marks: &[0x9eee10], forms: &[0x9eee08, 0x9eee04, 0x9eedfc, 0x9eedf4, 0x9eee0c] },
    // "No": "No ", "Na ", "Nos ", "Nas ", "Em "
    GrammarRule { marks: &[0x98e8cc], forms: &[0x9eedec, 0x9eede8, 0x9eede0, 0x9eedd8, 0x9eedf0] },
    // "o", "a": "o ", "a ", "os ", "as ", ""
    GrammarRule { marks: &[0x9eedd4, 0x99c35c], forms: &[0x9eecc4, 0x9f15d4, 0x9eecc0, 0x9eecbc, STR_EMPTY] },
    // "O": "O ", "A ", "Os ", "As ", ""
    GrammarRule { marks: &[0x9eedd0], forms: &[0x9eedcc, 0x9f15c8, 0x9eedc8, 0x9eedc4, STR_EMPTY] },
    // "do", "di": "do ", "da ", "dos ", "das ", "de "
    GrammarRule { marks: &PORTUGUESE_OF, forms: &[0x9eecd0, 0x9f0e58, 0x9eecc8, 0x9f07b0, 0x9f14c0] },
    // "Do": "Do ", "Da ", "Dos ", "Das ", "De "
    GrammarRule { marks: &[0x9eedb8], forms: &[0x9eedb0, 0x9eedac, 0x9eeda4, 0x9f07cc, 0x9eedb4] },
    // "DO": "DO ", "DA ", "DOS ", "DAS ", "DE "
    GrammarRule { marks: &[0x9eeda0], forms: &[0x9eed98, 0x9eed94, 0x9eed8c, 0x9eed84, 0x9eed9c] },
    // "ao": "ao ", "à ", "aos ", "às ", "a "
    GrammarRule { marks: &[0x9eed80], forms: &[0x9eed7c, 0x9f1360, 0x9eed74, 0x9eed70, 0x9f15d4] },
    // "pelo": "pelo ", "pela ", "pelos ", "pelas ", "por "
    GrammarRule { marks: &[0x9eed68], forms: &[0x9eed58, 0x9eed50, 0x9eed48, 0x9eed40, 0x9eed60] },
    // "um": "um ", "uma ", "umos ", "umas ", ""
    GrammarRule { marks: &[0x9eed3c], forms: &[0x9eed38, 0x9eed30, 0x9eed28, 0x9eed20, STR_EMPTY] },
    // "Um", "Uma": "Um ", "Uma ", "Umos ", "Umas ", ""
    GrammarRule { marks: &[0x9eed1c, 0x9eed18], forms: &[0x9eecec, 0x9eece4, 0x9eecdc, 0x9eecd4, STR_EMPTY] },
    // "deste": "desta ", "destes ", "destas ", "deste ", "deste " (the original's table is one gender late)
    GrammarRule { marks: &[0x9eed10], forms: &[0x9eed00, 0x9eecf8, 0x9eecf0, 0x9eed08, 0x9eed08] },
];

/// The Portuguese marks after the text: the participle goes after it, agreeing with the gender (4 as 0); a gender
/// byte out of 0..4 gives " ".
pub(crate) const PORTUGUESE_AFTER: [GrammarRule; 8] = [
    // "promovido": " promovido", " promovida", " promovidos", " promovidas"
    GrammarRule { marks: &[0x9eecb0], forms: &[0x9eeca4, 0x9eec98, 0x9eec8c, 0x9eec80, 0x9eeca4] },
    // "relegado": " relegado", " relegada", " relegados", " relegadas"
    GrammarRule { marks: &[0x9eec74], forms: &[0x9eec68, 0x9eec5c, 0x9eec50, 0x9eec44, 0x9eec68] },
    // "foi promovido": " foi promovido", " foi promovida", " foram promovidos", " foram promovidas"
    GrammarRule { marks: &[0x9eec34], forms: &[0x9eec24, 0x9eec14, 0x9eec00, 0x9eebec, 0x9eec24] },
    // "despromovido": " despromovido", " despromovida", " despromovidos", " despromovidas"
    GrammarRule { marks: &[0x9eebdc], forms: &[0x9eebcc, 0x9eebbc, 0x9eebac, 0x9eeb9c, 0x9eebcc] },
    // "eliminado": " eliminado", " eliminada", " eliminados", " eliminadas"
    GrammarRule { marks: &[0x9eeb90], forms: &[0x9eeb84, 0x9eeb78, 0x9eeb6c, 0x9eeb60, 0x9eeb84] },
    // "foi despromovido": " foi despromovido", " foi despromovida", " foram despromovidos", " foram despromovidas"
    GrammarRule { marks: &[0x9eeb4c], forms: &[0x9eeb38, 0x9eeb24, 0x9eeb0c, 0x9eeaf4, 0x9eeb38] },
    // "foi premiado": " foi premiado", " foi premiada", " foram premiados", " foram premiadas"
    GrammarRule { marks: &[0x9eeae4], forms: &[0x9eead4, 0x9eeac4, 0x9eeab0, 0x9eea9c, 0x9eead4] },
    // "está qualificado": " está qualificado", " está qualificada", " estão qualificados", " estão qualificadas"
    GrammarRule { marks: &[0x9eea88], forms: &[0x9eea74, 0x9eea60, 0x9eea4c, 0x9eea38, 0x9eea74] },
];

/// The French marks before the text with a rule of their own.
pub(crate) const FRENCH_MARK_LA_POSITION_UPPER: usize = 0x9f14f0; // "La position"

pub(crate) const FRENCH_MARK_LA_POSITION: usize = 0x9f14dc; // "la position"

pub(crate) const FRENCH_MARK_DE_MONTH: usize = 0x9f14c8; // "de month"

pub(crate) const FRENCH_MARK_MATCH: usize = 0x9f149c; // "match de"

pub(crate) const FRENCH_MARKS_STADIUM: [usize; 2] = [0x9f1470, 0x9f1464]; // "STAD", "à Stadium"

/// The French texts of those rules.
pub(crate) const FRENCH_L_UPPER: usize = 0x9f14ec; // "L'"

pub(crate) const FRENCH_LE_UPPER: usize = 0x9f14e8; // "Le "

pub(crate) const FRENCH_L: usize = 0x9f14d8; // "l'"

pub(crate) const FRENCH_LE: usize = 0x9f14d4; // "le "

pub(crate) const FRENCH_D: usize = 0x9f14c4; // "d'"

pub(crate) const FRENCH_DE: usize = 0x9f14c0; // "de "

pub(crate) const FRENCH_MATCH_DE: usize = 0x9f1480; // "match de "

pub(crate) const FRENCH_MATCH: usize = 0x9f1478; // "match "

pub(crate) const FRENCH_AU: usize = 0x9f1424; // "au "

pub(crate) const FRENCH_A: usize = 0x9f1360; // "à "

/// "Amical", "amical": a text starting with one of them takes "match " (a friendly), not "match de ".
pub(crate) const FRENCH_FRIENDLY: [usize; 2] = [0x9f1494, 0x9f148c];

/// "Stade", "Stadium", "Parc": a ground whose name starts with one of them takes "au ".
pub(crate) const FRENCH_GROUNDS: [usize; 3] = [0x9f1348, 0x9f1340, 0x9f1338];

/// A ground whose name starts with an article: the article and the format that replaces it ("les " -> "aux %s",
/// "Les " -> "Aux %s", "le " -> "au %s", "Le " -> "Au %s"), written over the whole text.
pub(crate) const FRENCH_GROUND_ARTICLES: [(usize, usize); 4] = [(0x9f1330, 0x9f1328), (0x9f14a8, 0x9f1320), (0x9f14d4, 0x9f1318), (0x9f14e8, 0x9f1310)];

/// The contraction after the tail: "de le ", "de Le " become "du "; "à le ", "à Le " become "au ".
pub(crate) const FRENCH_DE_LE: [usize; 2] = [0x9f157c, 0x9f1574]; // "de le ", "de Le "

pub(crate) const FRENCH_A_LE: [usize; 2] = [0x9f156c, 0x9f1564]; // "à le ", "à Le "

/// The French marks before the text whose article agrees with the first gender byte; out of 0..5 gives " ".
pub(crate) const FRENCH_BEFORE: [GrammarRule; 9] = [
    // "la", "le": "", "la ", "le ", "les ", "l'", "l'"
    GrammarRule { marks: &[0x9f14bc, 0x9f14b8], forms: &[STR_EMPTY, 0x9f130c, 0x9f14d4, 0x9f1330, 0x9f14d8, 0x9f14d8] },
    // "La": "", "La ", "Le ", "Les ", "L'", "L'"
    GrammarRule { marks: &[0x9f14b4], forms: &[STR_EMPTY, 0x9f14b0, 0x9f14e8, 0x9f14a8, 0x9f14ec, 0x9f14ec] },
    // "de la": "de " ("d'" before a vowel, see `grammar_french`), "de la ", "du ", "des ", "de l'", "de l'"
    GrammarRule { marks: &[FRENCH_MARK_DE_LA], forms: &[0x9f14c0, 0x9f1454, 0x9f136c, 0x9f1364, 0x9f144c, 0x9f144c] },
    // "à la", "au": "à ", "à la ", "au ", "aux ", "à l'", "à l'"
    GrammarRule { marks: &[0x9f1444, 0x9f1440], forms: &[0x9f1360, 0x9f1358, 0x9f1424, 0x9f141c, 0x9f1350, 0x9f1350] },
    // "de nation", "denation": "de ", "de ", "du ", "des ", "d'", "d'"
    GrammarRule { marks: &[0x9f1434, 0x9f1428], forms: &[0x9f14c0, 0x9f14c0, 0x9f136c, 0x9f1364, 0x9f14c4, 0x9f14c4] },
    // "en": "en ", "en ", "au ", "aux ", "en ", "en " (the original's masculine falls through "au " into "aux ", 0x6723e9)
    GrammarRule { marks: &[0x9f1558], forms: &[0x9f1548, 0x9f1548, 0x9f1424, 0x9f141c, 0x9f1548, 0x9f1548] },
    // "en Nation", "en nation": "à ", "en ", "au ", "aux ", "en ", "en " (the same fall-through)
    GrammarRule { marks: &[0x9f1410, 0x9f1404], forms: &[0x9f1360, 0x9f1548, 0x9f1424, 0x9f141c, 0x9f1548, 0x9f1548] },
    // "FIXla": "en ", "la ", "le ", "les ", "l'", "l'"
    GrammarRule { marks: &[0x9f13fc], forms: &[0x9f1548, 0x9f130c, 0x9f14d4, 0x9f1330, 0x9f14d8, 0x9f14d8] },
    // "FIXen": "en ", "en ", "au ", "dans les ", "à l'", "à l'"
    GrammarRule { marks: &[0x9f13f4], forms: &[0x9f1548, 0x9f1548, 0x9f1424, 0x9f13e8, 0x9f1350, 0x9f1350] },
];

/// The French marks before the text whose form agrees with the SECOND gender byte (the team of a nation); out of 0..5
/// gives " ". Gender 0 tests the first letter for the elision, but the original then copies "équipe de " over it.
pub(crate) const FRENCH_BEFORE_BY_SECOND: [GrammarRule; 2] = [
    // "équipe de": "équipe de ", "équipe de ", "équipe du ", "équipe des ", "équipe d'", "équipe d'"
    GrammarRule { marks: &[0x9f13dc], forms: &[0x9f13c4, 0x9f13c4, 0x9f13b8, 0x9f13ac, 0x9f13d0, 0x9f13d0] },
    // "Equipe de": "Equipe de ", "Equipe de ", "Equipe du ", "Equipe des ", "Equipe d'", "Equipe d'"
    GrammarRule { marks: &[0x9f13a0], forms: &[0x9f1388, 0x9f1388, 0x9f137c, 0x9f1370, 0x9f1394, 0x9f1394] },
];

/// The French marks after the text: the verb or participle agrees with the second gender byte; out of 0..5 gives " ".
pub(crate) const FRENCH_AFTER: [GrammarRule; 32] = [
    // "est qualifié": " s'est qualifié", " s'est qualifiée", " s'est qualifié", " se sont qualifiés", " s'est qualifiée", " s'est qualifié"
    GrammarRule { marks: &[0x9f12f8], forms: &[0x9f12e8, 0x9f12d4, 0x9f12e8, 0x9f12c0, 0x9f12d4, 0x9f12e8] },
    // "a gagné": " a gagné", " ont gagné"
    GrammarRule { marks: &[0x9f12b8], forms: &french_verb(0x9f12ac, 0x9f12a0) },
    // "a": " a", " ont"
    GrammarRule { marks: &[0x99c35c], forms: &french_verb(0x9f129c, 0x9f1294) },
    // "veut": " veut", " veulent"
    GrammarRule { marks: &[0x9f128c], forms: &french_verb(0x9f1284, 0x9f1278) },
    // "y est parvenu": " y est parvenu", " y est parvenue", " y est parvenu", " y sont parvenus", " y est parvenu", " y est parvenu"
    GrammarRule { marks: &[0x9f1268], forms: &[0x9f1258, 0x9f1248, 0x9f1258, 0x9f1234, 0x9f1258, 0x9f1258] },
    // "revient": " revient", " reviennent"
    GrammarRule { marks: &[0x9f122c], forms: &french_verb(0x9f1220, 0x9f1214) },
    // "est": " est", " sont"
    GrammarRule { marks: &[0x9f1210], forms: &french_verb(0x9f1208, 0x9f1200) },
    // "va": " va", " vont"
    GrammarRule { marks: &[0x9f11fc], forms: &french_verb(0x9f11f8, 0x9f11f0) },
    // "avait": " avait", " avaient"
    GrammarRule { marks: &[0x9f11e8], forms: &french_verb(0x9f11e0, 0x9f11d4) },
    // "a perdu": " a perdu", " ont perdu"
    GrammarRule { marks: &[0x9f11cc], forms: &french_verb(0x9f11c0, 0x9f11b4) },
    // "l'emportera": " l'emportera", " l'emporteront"
    GrammarRule { marks: &[0x9f11a8], forms: &french_verb(0x9f1198, 0x9f1188) },
    // "a décidé": " a décidé", " ont décidé"
    GrammarRule { marks: &[0x9f117c], forms: &french_verb(0x9f1170, 0x9f1164) },
    // "décide": " décide", " décident"
    GrammarRule { marks: &[0x9f115c], forms: &french_verb(0x9f1154, 0x9f1148) },
    // "annonce": " annonce", " annoncent"
    GrammarRule { marks: &[0x9f1140], forms: &french_verb(0x9f1134, 0x9f1128) },
    // "donne": " donne", " donnent"
    GrammarRule { marks: &[0x9f1120], forms: &french_verb(0x9f1118, 0x9f110c) },
    // "souhaiterait": " souhaiterait", " souhaiteraient"
    GrammarRule { marks: &[0x9f10fc], forms: &french_verb(0x9f10ec, 0x9f10dc) },
    // "a proposé": " a proposé", " ont proposé"
    GrammarRule { marks: &[0x9f10d0], forms: &french_verb(0x9f10c4, 0x9f10b4) },
    // "a invité": " a invité", " ont invité"
    GrammarRule { marks: &[0x9f10a8], forms: &french_verb(0x9f109c, 0x9f1090) },
    // "bénéficie": " bénéficie", " bénéficient"
    GrammarRule { marks: &[0x9f1084], forms: &french_verb(0x9f1078, 0x9f1068) },
    // "jouera": " jouera", " joueront"
    GrammarRule { marks: &[0x9f1060], forms: &french_verb(0x9f1058, 0x9f104c) },
    // "est relégué": " est relégué", " est reléguée", " est relégué", " sont relégués", " est reléguée", " est relégué"
    GrammarRule { marks: &[0x9f1040], forms: &[0x9f1030, 0x9f1020, 0x9f1030, 0x9f1010, 0x9f1020, 0x9f1030] },
    // "remporte": " remporte", " remportent"
    GrammarRule { marks: &[0x9f1004], forms: &french_verb(0x9f0ff8, 0x9f0fec) },
    // "peut": " peut", " peuvent"
    GrammarRule { marks: &[0x9f0fe4], forms: &french_verb(0x9f0fdc, 0x9f0fd0) },
    // "termine": " termine", " terminent"
    GrammarRule { marks: &[0x9f0fc8], forms: &french_verb(0x9f0fbc, 0x9f0fb0) },
    // "évite": " évite", " évitent"
    GrammarRule { marks: &[0x9f0fa8], forms: &french_verb(0x9f0fa0, 0x9f0f94) },
    // "n'a": " n'a", " n'ont"
    GrammarRule { marks: &[0x9f0f90], forms: &french_verb(0x9f0f88, 0x9f0f80) },
    // "est indisponible": " est indisponible", " sont indisponibles"
    GrammarRule { marks: &[0x9f0f6c], forms: &french_verb(0x9f0f58, 0x9f0f44) },
    // "essaie": " essaie", " essaient"
    GrammarRule { marks: &[0x9f0f3c], forms: &french_verb(0x9f0f34, 0x9f0f28) },
    // "part": " part", " partent"
    GrammarRule { marks: &[0x9f0f20], forms: &french_verb(0x9f0f18, 0x9f0f0c) },
    // "attendu": " attendu", " attendus"
    GrammarRule { marks: &[0x9f0f04], forms: &french_verb(0x9f0ef8, 0x9f0eec) },
    // "se qualifie": " se qualifie", " se qualifient"
    GrammarRule { marks: &[0x9f0ee0], forms: &french_verb(0x9f0ed0, 0x9f0ec0) },
    // "s'assure": " s'assure", " s'assurent"
    GrammarRule { marks: &[0x9f0eb4], forms: &french_verb(0x9f0ea8, 0x9f0e9c) },
];

/// "partita (ban)": the Italian mark after with no range check, " partita" for a gender byte up to 1 (negative
/// included) and " partite" above.
pub(crate) const ITALIAN_MARK_MATCH_BAN: usize = 0x9f09b4; // "partita (ban)"

pub(crate) const ITALIAN_MATCH: usize = 0x9f09d0; // " partita"

pub(crate) const ITALIAN_MATCHES: usize = 0x9f09c4; // " partite"

/// "del" and "de la": the Spanish rule where `GRAMMAR_GENDER_NONE` gives no preposition (the original's index table at
/// 0x681374 sends 6..99 to " " and 100 to "").
pub(crate) const SPANISH_OF: [usize; 2] = [0x9eea28, 0x9f145c];

/// The Italian marks before the text: the article or preposition (or, for "Qualificata", the participle) for the
/// first gender byte, 0..8.
pub(crate) const ITALIAN_BEFORE: [GrammarRule; 11] = [
    // "la": "", "il ", "lo ", "la ", "l'", "i ", "gli ", "le ", "l'"
    GrammarRule { marks: &[0x9f14bc], forms: &[STR_EMPTY, 0x9f0e98, 0x9f0e94, 0x9f130c, 0x9f14d8, 0x9f0e90, 0x9f0e88, 0x9f14d4, 0x9f14d8] },
    // "La": "", "Il ", "Lo ", "La ", "L'", "I ", "Gli ", "Le ", "L'"
    GrammarRule { marks: &[0x9f14b4], forms: &[STR_EMPTY, 0x9f0e84, 0x9f0e80, 0x9f14b0, 0x9f14ec, 0x9f0e7c, 0x9f0e74, 0x9f14e8, 0x9f14ec] },
    // "della", "dellla": "di ", "del ", "dello ", "della ", "dell'", "dei ", "degli ", "delle ", "dell'"
    GrammarRule { marks: &[0x9f0e6c, 0x9f0e64], forms: &[0x9f0cbc, 0x9f0cb4, 0x9f0cac, 0x9f0ca4, 0x9f0c84, 0x9f0c9c, 0x9f0c94, 0x9f0c8c, 0x9f0c84] },
    // "dalla": "da ", "dal ", "dallo ", "dalla ", "dall'", "dai ", "dagli ", "dalle ", "dall'"
    GrammarRule { marks: &[0x9f0e5c], forms: &[0x9f0e58, 0x9f0e50, 0x9f0e48, 0x9f0e40, 0x9f0e20, 0x9f0e38, 0x9f0e30, 0x9f0e28, 0x9f0e20] },
    // "nella": "in ", "nel ", "nello ", "nella ", "nell'", "nei ", "negli ", "nelle ", "nell'"
    GrammarRule { marks: &[0x9f0e18], forms: &[0x9f0e14, 0x9f0e0c, 0x9f0e04, 0x9f0dfc, 0x9f0ddc, 0x9f0df4, 0x9f0dec, 0x9f0de4, 0x9f0ddc] },
    // "sulla": "su ", "sul ", "sullo ", "sulla ", "sull'", "sui ", "sugli ", "sulle ", "sull'"
    GrammarRule { marks: &[0x9f0dd4], forms: &[0x9f0dd0, 0x9f0dc8, 0x9f0dc0, 0x9f0db8, 0x9f0d98, 0x9f0db0, 0x9f0da8, 0x9f0da0, 0x9f0d98] },
    // "alla", "a": "a ", "al ", "allo ", "alla ", "all'", "ai ", "agli ", "alle ", "all'"
    GrammarRule { marks: &[0x9f0d90, 0x99c35c], forms: &[0x9f15d4, 0x9f0cec, 0x9f0ce4, 0x9f0cdc, 0x9f0cc0, 0x9f0cd8, 0x9f0cd0, 0x9f0cc8, 0x9f0cc0] },
    // "Alla": "A ", "Al ", "Allo ", "Alla ", "All'", "Ai ", "Agli ", "Alle ", "All'"
    GrammarRule { marks: &[0x9f0d88], forms: &[0x9f15c8, 0x9f0d84, 0x9f0d7c, 0x9f0d74, 0x9f0d58, 0x9f0d70, 0x9f0d68, 0x9f0d60, 0x9f0d58] },
    // "Qualificata": "Qualificato", "Qualificato", "Qualificato", "Qualificata", "Qualificata", "Qualificati", "Qualificati", "Qualificate", "Qualificato"
    GrammarRule { marks: &[0x9f0d4c], forms: &[0x9f0d40, 0x9f0d40, 0x9f0d40, 0x9f0d4c, 0x9f0d4c, 0x9f0d34, 0x9f0d34, 0x9f0d28, 0x9f0d40] },
    // "una": "un ", "un ", "uno ", "una ", "un'", "", "", "", ""
    GrammarRule { marks: &[0x9f0d24], forms: &[0x9f0d20, 0x9f0d20, 0x9f0d18, 0x9f0d10, 0x9f0d0c, STR_EMPTY, STR_EMPTY, STR_EMPTY, STR_EMPTY] },
    // "Una": "Un ", "Un ", "Uno ", "Una ", "Un'", "", "", "", ""
    GrammarRule { marks: &[0x9f0d08], forms: &[0x9f0d04, 0x9f0d04, 0x9f0cfc, 0x9f0cf4, 0x9f0cf0, STR_EMPTY, STR_EMPTY, STR_EMPTY, STR_EMPTY] },
];

/// The Italian marks after the text: the participle (or "giorno"/"giorni", "partita"/"partite") for the second
/// gender byte, 0..8.
pub(crate) const ITALIAN_AFTER: [GrammarRule; 16] = [
    // "eliminata": " eliminato", " eliminato", " eliminato", " eliminata", " eliminata", " eliminati", " eliminati", " eliminate", " eliminato"
    GrammarRule { marks: &[0x9f0c78], forms: &[0x9f0c6c, 0x9f0c6c, 0x9f0c6c, 0x9f0c60, 0x9f0c60, 0x9f0c54, 0x9f0c54, 0x9f0c48, 0x9f0c6c] },
    // "Eliminata": " Eliminato", " Eliminato", " Eliminato", " Eliminata", " Eliminata", " Eliminati", " Eliminati", " Eliminate", " Eliminato"
    GrammarRule { marks: &[0x9f0c3c], forms: &[0x9f0c30, 0x9f0c30, 0x9f0c30, 0x9f0c24, 0x9f0c24, 0x9f0c18, 0x9f0c18, 0x9f0c0c, 0x9f0c30] },
    // "qualificata": " qualificato", " qualificato", " qualificato", " qualificata", " qualificata", " qualificati", " qualificati", " qualificate", " qualificato"
    GrammarRule { marks: &[0x9f0c00], forms: &[0x9f0bf0, 0x9f0bf0, 0x9f0bf0, 0x9f0be0, 0x9f0be0, 0x9f0bd0, 0x9f0bd0, 0x9f0bc0, 0x9f0bf0] },
    // "Qualificata": " Qualificato", " Qualificato", " Qualificato", " Qualificata", " Qualificata", " Qualificati", " Qualificati", " Qualificate", " Qualificato"
    GrammarRule { marks: &[0x9f0d4c], forms: &[0x9f0bb0, 0x9f0bb0, 0x9f0bb0, 0x9f0ba0, 0x9f0ba0, 0x9f0b90, 0x9f0b90, 0x9f0b80, 0x9f0bb0] },
    // "retrocessa": " retrocesso", " retrocesso", " retrocesso", " retrocessa", " retrocessa", " retrocessi", " retrocessi", " retrocesse", " retrocesso"
    GrammarRule { marks: &[0x9f0b74], forms: &[0x9f0b68, 0x9f0b68, 0x9f0b68, 0x9f0b5c, 0x9f0b5c, 0x9f0b50, 0x9f0b50, 0x9f0b44, 0x9f0b68] },
    // "si è qualificata": " si è qualificato", " si è qualificato", " si è qualificato", " si è qualificata", " si è qualificata", " si sono qualificati", " si sono qualificati", " si sono qualificate", " si è qualificata"
    GrammarRule { marks: &[0x9f0b30], forms: &[0x9f0b1c, 0x9f0b1c, 0x9f0b1c, 0x9f0b08, 0x9f0b08, 0x9f0af0, 0x9f0af0, 0x9f0ad8, 0x9f0b08] },
    // "costretta": " costretto", " costretto", " costretto", " costretta", " costretta", " costretti", " costretti", " costrette", " costretto"
    GrammarRule { marks: &[0x9f0acc], forms: &[0x9f0ac0, 0x9f0ac0, 0x9f0ac0, 0x9f0ab4, 0x9f0ab4, 0x9f0aa8, 0x9f0aa8, 0x9f0a9c, 0x9f0ac0] },
    // "è retrocessa": " è retrocesso", " è retrocesso", " è retrocesso", " è retrocessa", " è retrocessa", " sono retrocessi", " sono retrocessi", " sono retrocesse", " è retrocesso"
    GrammarRule { marks: &[0x9f0a8c], forms: &[0x9f0a7c, 0x9f0a7c, 0x9f0a7c, 0x9f0a6c, 0x9f0a6c, 0x9f0a58, 0x9f0a58, 0x9f0a44, 0x9f0a7c] },
    // "viene eliminata": " viene eliminato", " viene eliminato", " viene eliminato", " viene eliminata", " viene eliminata", " vengono eliminati", " vengono eliminati", " vengono eliminate", " viene eliminato"
    GrammarRule { marks: &[0x9f0a34], forms: &[0x9f0a20, 0x9f0a20, 0x9f0a20, 0x9f0a0c, 0x9f0a0c, 0x9f09f8, 0x9f09f8, 0x9f09e4, 0x9f0a20] },
    // "partita": " partita", " partita", " partita", " partita", " partite", " partite", " partite", " partite", " partita"
    GrammarRule { marks: &[0x9f09dc], forms: &[0x9f09d0, 0x9f09d0, 0x9f09d0, 0x9f09d0, 0x9f09c4, 0x9f09c4, 0x9f09c4, 0x9f09c4, 0x9f09d0] },
    // "Invitata": " Invitato", " Invitato", " Invitato", " Invitata", " Invitata", " Invitati", " Invitati", " Invitate", " Invitato"
    GrammarRule { marks: &[0x9f09a8], forms: &[0x9f099c, 0x9f099c, 0x9f099c, 0x9f0990, 0x9f0990, 0x9f0984, 0x9f0984, 0x9f0978, 0x9f099c] },
    // "promossa": " promosso", " promosso", " promosso", " promossa", " promossa", " promossi", " promossi", " promosse", " promosso"
    GrammarRule { marks: &[0x9f096c], forms: &[0x9f0960, 0x9f0960, 0x9f0960, 0x9f0954, 0x9f0954, 0x9f0948, 0x9f0948, 0x9f093c, 0x9f0960] },
    // "è stata invitata": " è stato invitato", " è stato invitato", " è stato invitato", " è stata invitata", " è stata invitata", " sono stati invitati", " sono stati invitati", " sono state invitate", " è stato invitato"
    GrammarRule { marks: &[0x9f0928], forms: &[0x9f0914, 0x9f0914, 0x9f0914, 0x9f0900, 0x9f0900, 0x9f08e8, 0x9f08e8, 0x9f08d0, 0x9f0914] },
    // "è stata scelta": " è stato scelto", " è stato scelto", " è stato scelto", " è stata scelta", " è stata scelta", " sono stati scelti", " sono stati scelti", " sono state scelte", " è stato scelto"
    GrammarRule { marks: &[0x9f08c0], forms: &[0x9f08b0, 0x9f08b0, 0x9f08b0, 0x9f08a0, 0x9f08a0, 0x9f088c, 0x9f088c, 0x9f0878, 0x9f08b0] },
    // "contratta": " contratto", " contratto", " contratto", " contratta", " contratta", " contratti", " contratti", " contratte", " contratto"
    GrammarRule { marks: &[0x9f086c], forms: &[0x9f0860, 0x9f0860, 0x9f0860, 0x9f0854, 0x9f0854, 0x9f0848, 0x9f0848, 0x9f083c, 0x9f0860] },
    // "giorno": " giorno", " giorno", " giorno", " giorno", " giorno", " giorni", " giorni", " giorni", " giorno"
    GrammarRule { marks: &[0x9f0834], forms: &[0x9f082c, 0x9f082c, 0x9f082c, 0x9f082c, 0x9f082c, 0x9f0824, 0x9f0824, 0x9f0824, 0x9f082c] },
];

/// The Spanish marks before the text: the article or preposition for the first gender byte, 0..5.
pub(crate) const SPANISH_BEFORE: [GrammarRule; 7] = [
    // "El", "{El": "", "El ", "La ", "Los ", "Las ", ""
    GrammarRule { marks: &[0x9eea34, 0x9eea30], forms: &[STR_EMPTY, 0x9ee998, 0x9f14b0, 0x9ee990, 0x9ee988, STR_EMPTY] },
    // "el", "la": "", "el ", "la ", "los ", "las ", ""
    GrammarRule { marks: &[0x9eea2c, 0x9f14bc], forms: &[STR_EMPTY, 0x9ee9ac, 0x9f130c, 0x9ee9a4, 0x9ee99c, STR_EMPTY] },
    // "del", "de la": "de ", "del ", "de la ", "de los ", "de las ", "de "
    GrammarRule { marks: &[0x9eea28, 0x9f145c], forms: &[0x9f14c0, 0x9f0cb4, 0x9f1454, 0x9ee9b8, 0x9ee9b0, 0x9f14c0] },
    // "DEL": "DE ", "DEL ", "DE LA ", "DE LOS ", "DE LAS ", "DE "
    GrammarRule { marks: &[0x9eea24], forms: &[0x9eed9c, 0x9eea1c, 0x9eea14, 0x9eea0c, 0x9eea04, 0x9eed9c] },
    // "al": "a ", "al ", "a la ", "a los ", "a las ", "a "
    GrammarRule { marks: &[0x9eea00], forms: &[0x9f15d4, 0x9f0cec, 0x9ee9f8, 0x9ee9f0, 0x9ee9e8, 0x9f15d4] },
    // "un": "un ", "un ", "una ", "unos ", "unas ", "un "
    GrammarRule { marks: &[0x9ee9e4], forms: &[0x9f0d20, 0x9f0d20, 0x9f0d10, 0x9ee9dc, 0x9ee9d4, 0x9f0d20] },
    // "Un": "Un ", "Un ", "Una ", "Unos ", "Unas ", "Un "
    GrammarRule { marks: &[0x9ee9d0], forms: &[0x9f0d04, 0x9f0d04, 0x9f0cf4, 0x9ee9c8, 0x9ee9c0, 0x9f0d04] },
];

/// The participles of the first Spanish list after the text, for the second gender byte, 0..5 (and the quirks:
/// "no sel le" gives " no se las" for 4).
pub(crate) const SPANISH_AFTER_FIRST_RULES: [GrammarRule; 9] = [
    // "ha sido derrotado": " ha sido derrotado", " ha sido derrotado", " ha sido derrotada", " han sido derrotados", " han sido derrotadas", " ha sido derrotada"
    GrammarRule { marks: &[0x9ee568], forms: &[0x9ee554, 0x9ee554, 0x9ee540, 0x9ee528, 0x9ee510, 0x9ee540] },
    // "está", "esta": " está", " está", " está", " están", " están", " está"
    GrammarRule { marks: &[0x9ee454, 0x9ee44c], forms: &[0x9edbe4, 0x9edbe4, 0x9edbe4, 0x9edbdc, 0x9edbdc, 0x9edbe4] },
    // "clasificado": " clasificado", " clasificado", " clasificada", " clasificados", " clasificadas", " clasificada"
    GrammarRule { marks: &[0x9ee390], forms: &[0x9ee380, 0x9ee380, 0x9ee370, 0x9ee360, 0x9ee350, 0x9ee370] },
    // "ha sido eliminado": " ha sido eliminado", " ha sido eliminado", " ha sido eliminada", " han sido eliminados", " han sido eliminadas", " ha sido eliminada"
    GrammarRule { marks: &[0x9ee2f4], forms: &[0x9ee2e0, 0x9ee2e0, 0x9ee2cc, 0x9ee2b4, 0x9ee29c, 0x9ee2cc] },
    // "eliminado": " eliminado", " eliminado", " eliminada", " eliminados", " eliminadas", " eliminada"
    GrammarRule { marks: &[0x9eeb90], forms: &[0x9eeb84, 0x9eeb84, 0x9eeb78, 0x9eeb6c, 0x9eeb60, 0x9eeb78] },
    // "descendido": " descendido", " descendido", " descendida", " descendidos", " descendidas", " descendida"
    GrammarRule { marks: &[0x9ee234], forms: &[0x9ee228, 0x9ee228, 0x9ee21c, 0x9ee20c, 0x9ee1fc, 0x9ee21c] },
    // "premiado": " premiado", " premiado", " premiada", " premiados", " premiadas", " premiada"
    GrammarRule { marks: &[0x9ee1f0], forms: &[0x9ee100, 0x9ee100, 0x9ee0f4, 0x9ee0e8, 0x9ee0dc, 0x9ee0f4] },
    // "se ve obligado": " se ve obligado", " se ve obligado", " se ve obligada", " se ve obligados", " se ve obligadas", " se ve obligado"
    GrammarRule { marks: &[0x9edf50], forms: &[0x9edf40, 0x9edf40, 0x9edf30, 0x9edf1c, 0x9edf08, 0x9edf40] },
    // "no sel le": " no sel le", " no sel le", " no sel la", " no sel les", " no se las", " no sel la"
    GrammarRule { marks: &[0x9eddf0], forms: &[0x9edde4, 0x9edde4, 0x9eddd8, 0x9eddcc, 0x9eddc0, 0x9eddd8] },
];

/// The verbs of the first Spanish list after the text (the plural of "parecía" is " no parecía" in the original).
pub(crate) const SPANISH_AFTER_FIRST_VERBS: [SpanishVerb; 97] = [
    // "se ha clasificado": " se ha clasificado", " se han clasificado"
    SpanishVerb { mark: 0x9ee974, singular: 0x9ee960, plural: 0x9ee94c },
    // "se clasifica": " se clasifica", " se clasifican"
    SpanishVerb { mark: 0x9ee93c, singular: 0x9ee92c, plural: 0x9ee91c },
    // "deja": " deja", " dejan"
    SpanishVerb { mark: 0x9ee914, singular: 0x9ee90c, plural: 0x9ee904 },
    // "dejaba": " dejaba", " dejaban"
    SpanishVerb { mark: 0x9ee8fc, singular: 0x9ee8f4, plural: 0x9ee8e8 },
    // "entra": " entra", " entran"
    SpanishVerb { mark: 0x9ee8e0, singular: 0x9ee8d8, plural: 0x9ee8d0 },
    // "acaba": " acaba", " acaban"
    SpanishVerb { mark: 0x9ee8c8, singular: 0x9ee780, plural: 0x9ee778 },
    // "es": " es", " son"
    SpanishVerb { mark: 0x9efd1c, singular: 0x9ee8c4, plural: 0x9ee8bc },
    // "no se ha": " no se ha", " no se han"
    SpanishVerb { mark: 0x9ee8b0, singular: 0x9ee8a4, plural: 0x9ee898 },
    // "no se le": " no se le", " no se les"
    SpanishVerb { mark: 0x9ee88c, singular: 0x9ee880, plural: 0x9ee874 },
    // "no logra": " no logra", " no logran"
    SpanishVerb { mark: 0x9ee868, singular: 0x9ee85c, plural: 0x9ee850 },
    // "desmiente": " desmiente", " desmienten"
    SpanishVerb { mark: 0x9ee844, singular: 0x9ee838, plural: 0x9ee82c },
    // "recibirá": " recibirá", " recibirán"
    SpanishVerb { mark: 0x9ee820, singular: 0x9ee814, plural: 0x9ee808 },
    // "perdió": " perdió", " perdieron"
    SpanishVerb { mark: 0x9ee800, singular: 0x9ee7f8, plural: 0x9ee7ec },
    // "podría": " podría", " podrían"
    SpanishVerb { mark: 0x9ee7e4, singular: 0x9ee7dc, plural: 0x9ee7d0 },
    // "evita": " evita", " evitan"
    SpanishVerb { mark: 0x9ee7c8, singular: 0x9ee7c0, plural: 0x9ee7b8 },
    // "no ha": " no ha", " no han"
    SpanishVerb { mark: 0x9ee7b0, singular: 0x9ee7a8, plural: 0x9ee7a0 },
    // "queda": " queda", " quedan"
    SpanishVerb { mark: 0x9ee798, singular: 0x9ee790, plural: 0x9ee788 },
    // "no asciende": " no asciende", " no ascienden"
    SpanishVerb { mark: 0x9ee76c, singular: 0x9ee75c, plural: 0x9ee74c },
    // "no estaba": " no estaba", " no estaban"
    SpanishVerb { mark: 0x9ee740, singular: 0x9ee734, plural: 0x9ee728 },
    // "no está": " no está", " no están"
    SpanishVerb { mark: 0x9ee720, singular: 0x9ee714, plural: 0x9ee708 },
    // "ofrece": " ofrece", " ofrecen"
    SpanishVerb { mark: 0x9ee700, singular: 0x9ee6f8, plural: 0x9ee6ec },
    // "te ofrece": " te ofrece", " te ofrecen"
    SpanishVerb { mark: 0x9ee6e0, singular: 0x9ee6d4, plural: 0x9ee6c8 },
    // "consiguió": " consiguió", " consiguieron"
    SpanishVerb { mark: 0x9ee6bc, singular: 0x9ee6b0, plural: 0x9ee6a0 },
    // "intenta": " intenta", " intentan"
    SpanishVerb { mark: 0x9ee698, singular: 0x9ee68c, plural: 0x9ee680 },
    // "empieza": " empieza", " empiezan"
    SpanishVerb { mark: 0x9ee678, singular: 0x9ee66c, plural: 0x9ee660 },
    // "pasa": " pasa", " pasan"
    SpanishVerb { mark: 0x9ee658, singular: 0x9ee650, plural: 0x9ee648 },
    // "consigue": " consigue", " consiguen"
    SpanishVerb { mark: 0x9ee63c, singular: 0x9edcfc, plural: 0x9edcf0 },
    // "logra": " logra", " logran"
    SpanishVerb { mark: 0x9ee634, singular: 0x9ee62c, plural: 0x9ee624 },
    // "avanza": " avanza", " avanzan"
    SpanishVerb { mark: 0x9ee61c, singular: 0x9ee614, plural: 0x9ee608 },
    // "ha vencido": " ha vencido", " han vencido"
    SpanishVerb { mark: 0x9ee5fc, singular: 0x9ee5f0, plural: 0x9ee5e0 },
    // "ha ganado": " ha ganado", " han ganado"
    SpanishVerb { mark: 0x9ee5d4, singular: 0x9ee5c8, plural: 0x9ee5bc },
    // "vence": " vence", " vencen"
    SpanishVerb { mark: 0x9ee5b4, singular: 0x9ee5ac, plural: 0x9ee5a4 },
    // "ha perdido": " ha perdido", " han perdido"
    SpanishVerb { mark: 0x9ee598, singular: 0x9ee58c, plural: 0x9ee57c },
    // "ha caído": " ha caído", " han caído"
    SpanishVerb { mark: 0x9ee504, singular: 0x9ee4f8, plural: 0x9ee4ec },
    // "ha": " ha", " han"
    SpanishVerb { mark: 0x9ee4e8, singular: 0x9ee4e4, plural: 0x9ee4dc },
    // "no quiere": " no quiere", " no quieren"
    SpanishVerb { mark: 0x9ee4d0, singular: 0x9ee4c4, plural: 0x9ee4b8 },
    // "rechaza": " rechaza", " rechazan"
    SpanishVerb { mark: 0x9ee4b0, singular: 0x9ee4a4, plural: 0x9ee498 },
    // "tratará": " tratará", " tratarán"
    SpanishVerb { mark: 0x9ee490, singular: 0x9ee484, plural: 0x9ee478 },
    // "quiere": " quiere", " quieren"
    SpanishVerb { mark: 0x9ee470, singular: 0x9ee468, plural: 0x9ee45c },
    // "cobra": " cobra", " cobran"
    SpanishVerb { mark: 0x9ee444, singular: 0x9ee43c, plural: 0x9ee434 },
    // "contrata": " contrata", " contratan"
    SpanishVerb { mark: 0x9ee428, singular: 0x9ee41c, plural: 0x9ee410 },
    // "ficha": " ficha", " fichan"
    SpanishVerb { mark: 0x9ee408, singular: 0x9ee400, plural: 0x9ee3f8 },
    // "no puede": " no puede", " no pueden"
    SpanishVerb { mark: 0x9ee3ec, singular: 0x9ee3e0, plural: 0x9ee3d4 },
    // "tiene": " tiene", " tienen"
    SpanishVerb { mark: 0x9ee3cc, singular: 0x9ee3c4, plural: 0x9ee3bc },
    // "acepta": " acepta", " aceptan"
    SpanishVerb { mark: 0x9ee3b4, singular: 0x9ee140, plural: 0x9ee134 },
    // "se ha": " se ha", " se han"
    SpanishVerb { mark: 0x9ee3ac, singular: 0x9ee3a4, plural: 0x9ee39c },
    // "desciende": " desciende", " descienden"
    SpanishVerb { mark: 0x9ee344, singular: 0x9ee338, plural: 0x9ee32c },
    // "asciende": " asciende", " ascienden"
    SpanishVerb { mark: 0x9ee320, singular: 0x9ee314, plural: 0x9ee308 },
    // "gana": " gana", " ganan"
    SpanishVerb { mark: 0x9ee294, singular: 0x9ee28c, plural: 0x9ee284 },
    // "logrará": " logrará", " lograrán"
    SpanishVerb { mark: 0x9ee27c, singular: 0x9ee270, plural: 0x9ee264 },
    // "intentará": " intentará", " intentarán"
    SpanishVerb { mark: 0x9ee258, singular: 0x9ee24c, plural: 0x9ee240 },
    // "debe": " debe", " deben"
    SpanishVerb { mark: 0x9ee1e8, singular: 0x9ee1e0, plural: 0x9ee1d8 },
    // "puede": " puede", " pueden"
    SpanishVerb { mark: 0x9ee1d0, singular: 0x9ee1c8, plural: 0x9ee1c0 },
    // "no tiene": " no tiene", " no tienen"
    SpanishVerb { mark: 0x9ee1b4, singular: 0x9ee1a8, plural: 0x9ee19c },
    // "pierde": " pierde", " pierden"
    SpanishVerb { mark: 0x9ee194, singular: 0x9ee18c, plural: 0x9ee180 },
    // "recibe": " recibe", " reciben"
    SpanishVerb { mark: 0x9ee178, singular: 0x9ee170, plural: 0x9ee164 },
    // "jugará": " jugará", " jugarán"
    SpanishVerb { mark: 0x9ee15c, singular: 0x9ee154, plural: 0x9ee148 },
    // "no permite": " no permite", " no permiten"
    SpanishVerb { mark: 0x9ee128, singular: 0x9ee11c, plural: 0x9ee10c },
    // "empezará": " empezará", " empezarán"
    SpanishVerb { mark: 0x9ee0d0, singular: 0x9ee0c4, plural: 0x9ee0b8 },
    // "vuelve": " vuelve", " vuelven"
    SpanishVerb { mark: 0x9ee0b0, singular: 0x9ee0a8, plural: 0x9ee09c },
    // "sacó": " sacó", " sacaron"
    SpanishVerb { mark: 0x9ee094, singular: 0x9ee08c, plural: 0x9ee080 },
    // "saca": " saca", " sacan"
    SpanishVerb { mark: 0x9ee078, singular: 0x9ee070, plural: 0x9ee068 },
    // "comienza": " comienza", " comienzan"
    SpanishVerb { mark: 0x9ee05c, singular: 0x9ee050, plural: 0x9ee044 },
    // "puso": " puso", " pusieron"
    SpanishVerb { mark: 0x9ee03c, singular: 0x9ee034, plural: 0x9ee028 },
    // "pone": " pone", " ponen"
    SpanishVerb { mark: 0x9ee020, singular: 0x9ee018, plural: 0x9ee010 },
    // "empezó": " empezó", " empezaron"
    SpanishVerb { mark: 0x9ee008, singular: 0x9ee000, plural: 0x9edff4 },
    // "parece": " parece", " parecen"
    SpanishVerb { mark: 0x9edfec, singular: 0x9edfe4, plural: 0x9edfd8 },
    // "juega": " juega", " juegan"
    SpanishVerb { mark: 0x9edfd0, singular: 0x9edfc8, plural: 0x9edfc0 },
    // "dejó": " dejó", " dejaron"
    SpanishVerb { mark: 0x9edfb8, singular: 0x9edfb0, plural: 0x9edfa4 },
    // "intentaba": " intentaba", " intentaban"
    SpanishVerb { mark: 0x9edf98, singular: 0x9edf8c, plural: 0x9edf80 },
    // "parecía": " parecía", " no parecía"
    SpanishVerb { mark: 0x9edf78, singular: 0x9edf6c, plural: 0x9edf60 },
    // "hace": " hace", " hacen"
    SpanishVerb { mark: 0x9edf00, singular: 0x9edef8, plural: 0x9edef0 },
    // "hizo": " hizo", " hicieron"
    SpanishVerb { mark: 0x9edee8, singular: 0x9edee0, plural: 0x9eded4 },
    // "va": " va", " van"
    SpanishVerb { mark: 0x9f11fc, singular: 0x9f11f8, plural: 0x9edecc },
    // "iba": " iba", " iban"
    SpanishVerb { mark: 0x9edec8, singular: 0x9edec0, plural: 0x9edeb8 },
    // "introdujo": " introdujo", " introdujeron"
    SpanishVerb { mark: 0x9edeac, singular: 0x9edea0, plural: 0x9ede90 },
    // "realizó": " realizó", " realizaron"
    SpanishVerb { mark: 0x9ede88, singular: 0x9ede7c, plural: 0x9ede70 },
    // "intentó": " intentó", " intentaron"
    SpanishVerb { mark: 0x9ede68, singular: 0x9ede5c, plural: 0x9ede50 },
    // "estaba": " estaba", " estaban"
    SpanishVerb { mark: 0x9ede48, singular: 0x9ede40, plural: 0x9ede34 },
    // "quería": " quería", " querían"
    SpanishVerb { mark: 0x9ede2c, singular: 0x9ede24, plural: 0x9ede18 },
    // "marcó": " marcó", " marcaron"
    SpanishVerb { mark: 0x9ede10, singular: 0x9ede08, plural: 0x9eddfc },
    // "ganó": " ganó", " ganaron"
    SpanishVerb { mark: 0x9eddb8, singular: 0x9eddb0, plural: 0x9edda4 },
    // "logró": " logró", " lograron"
    SpanishVerb { mark: 0x9edd9c, singular: 0x9edd94, plural: 0x9edd88 },
    // "lo ha": " lo ha", " lo han"
    SpanishVerb { mark: 0x9edd80, singular: 0x9edd78, plural: 0x9edd70 },
    // "pudo": " pudo", " pudieron"
    SpanishVerb { mark: 0x9edd68, singular: 0x9edd60, plural: 0x9edd54 },
    // "empató": " empató", " empataron"
    SpanishVerb { mark: 0x9edd4c, singular: 0x9edd44, plural: 0x9edd38 },
    // "marca": " marca", " marcan"
    SpanishVerb { mark: 0x9edd30, singular: 0x9edd28, plural: 0x9edd20 },
    // "tenía": " tenía", " tenían"
    SpanishVerb { mark: 0x9edd18, singular: 0x9edd10, plural: 0x9edd08 },
    // "ganaba": " ganaba", " ganaban"
    SpanishVerb { mark: 0x9edce8, singular: 0x9edce0, plural: 0x9edcd4 },
    // "adopta": " adopta", " adoptan"
    SpanishVerb { mark: 0x9edccc, singular: 0x9edcc4, plural: 0x9edcb8 },
    // "adoptó": " adoptó", " adoptaron"
    SpanishVerb { mark: 0x9edcb0, singular: 0x9edca8, plural: 0x9edc9c },
    // "cambia": " cambia", " cambian"
    SpanishVerb { mark: 0x9edc94, singular: 0x9edc8c, plural: 0x9edc80 },
    // "cambió": " cambió", " cambiaron"
    SpanishVerb { mark: 0x9edc78, singular: 0x9edc70, plural: 0x9edc64 },
    // "se mete": " se mete", " se meten"
    SpanishVerb { mark: 0x9edc5c, singular: 0x9edc50, plural: 0x9edc44 },
    // "se metía": " se metía", " se metían"
    SpanishVerb { mark: 0x9edc38, singular: 0x9edc2c, plural: 0x9edc20 },
    // "volvió": " volvió", " volvieron"
    SpanishVerb { mark: 0x9edc18, singular: 0x9edc10, plural: 0x9edc04 },
    // "tenga": " tenga", " tengan"
    SpanishVerb { mark: 0x9edbfc, singular: 0x9edbf4, plural: 0x9edbec },
];

/// The participles of the second Spanish list after the text, tested after the first, for the second gender byte.
pub(crate) const SPANISH_AFTER_SECOND_RULES: [GrammarRule; 1] = [
    // "derrotado": " derrotado", " derrotado", " derrotada", " derrotados", " derrotadas", " derrotado"
    GrammarRule { marks: &[0x9eda4c], forms: &[0x9eda40, 0x9eda40, 0x9eda34, 0x9eda28, 0x9eda1c, 0x9eda40] },
];

/// The verbs of the second Spanish list after the text (from 0x9ed9cc up), tested after the first list.
pub(crate) const SPANISH_AFTER_SECOND_VERBS: [SpanishVerb; 20] = [
    // "no perdiera": " no perdiera", " no perdieran"
    SpanishVerb { mark: 0x9edbd0, singular: 0x9edbc0, plural: 0x9edbb0 },
    // "comenzó": " comenzó", " comenzaron"
    SpanishVerb { mark: 0x9edba8, singular: 0x9edb9c, plural: 0x9edb90 },
    // "ganará": " ganará", " ganarán"
    SpanishVerb { mark: 0x9edb88, singular: 0x9edb80, plural: 0x9edb74 },
    // "reclama": " reclama", " reclaman"
    SpanishVerb { mark: 0x9edb6c, singular: 0x9edb60, plural: 0x9edb54 },
    // "pide": " pide", " piden"
    SpanishVerb { mark: 0x9edb4c, singular: 0x9edb44, plural: 0x9edb3c },
    // "empata": " empata", " empatan"
    SpanishVerb { mark: 0x9edb34, singular: 0x9edb2c, plural: 0x9edb20 },
    // "realiza": " realiza", " realizan"
    SpanishVerb { mark: 0x9edb18, singular: 0x9edb0c, plural: 0x9edb00 },
    // "empiece": " empiece", " empiecen"
    SpanishVerb { mark: 0x9edaf8, singular: 0x9edaec, plural: 0x9edae0 },
    // "derrotase": " derrotase", " derrotasen"
    SpanishVerb { mark: 0x9edad4, singular: 0x9edac8, plural: 0x9edabc },
    // "pueda": " pueda", " puedan"
    SpanishVerb { mark: 0x9edab4, singular: 0x9edaac, plural: 0x9edaa4 },
    // "seguirá": " seguirá", " seguirán"
    SpanishVerb { mark: 0x9eda9c, singular: 0x9eda90, plural: 0x9eda84 },
    // "sea": " sea", " sean"
    SpanishVerb { mark: 0x9eda80, singular: 0x9eda78, plural: 0x9eda70 },
    // "sigue": " sigue", " siguen"
    SpanishVerb { mark: 0x9eda68, singular: 0x9eda60, plural: 0x9eda58 },
    // "frena": " frena", " frenan"
    SpanishVerb { mark: 0x9eda14, singular: 0x9eda0c, plural: 0x9eda04 },
    // "lidera": " lidera", " lideran"
    SpanishVerb { mark: 0x9ed9fc, singular: 0x9ed9f4, plural: 0x9ed9e8 },
    // "seguía": " seguía", " seguían"
    SpanishVerb { mark: 0x9ed9e0, singular: 0x9ed9d8, plural: 0x9ed9cc },
    // "aguantaba": " aguantaba", " aguantaban"
    SpanishVerb { mark: 0x9ed9c0, singular: 0x9ed9b4, plural: 0x9ed9a8 },
    // "suele": " suele", " suelen"
    SpanishVerb { mark: 0x9ed9a0, singular: 0x9ed998, plural: 0x9ed990 },
    // "no le permitiese": " no le permitiese", " no le permitiesen"
    SpanishVerb { mark: 0x9ed97c, singular: 0x9ed968, plural: 0x9ed954 },
    // "no le aumentase": " no le aumentase", " no le aumentasen"
    SpanishVerb { mark: 0x9ed944, singular: 0x9ed930, plural: 0x9ed91c },
];

/// The German marks the code tests before the tables (strings of the exe).
pub(crate) const GERMAN_MARK_UPPER: usize = 0x9f081c; // "Upper"

pub(crate) const GERMAN_MARK_UPPER_POS: [usize; 3] = [0x9f0810, 0x9f0804, 0x9f07f8]; // "upper_pos1", "upper_pos2", "upper_pos3"

pub(crate) const GERMAN_MARK_POS: [usize; 3] = [0x9f07f0, 0x9f07e8, 0x9f07e0]; // "pos1", "pos2", "pos3"

/// "Ein": its form 4 (no article) also puts the first letter in upper case.
pub(crate) const GERMAN_MARK_EIN: usize = 0x9f05ac;

/// The room a player type word may grow by (the longest form is 37 bytes).
pub(crate) const GERMAN_PLAYER_TYPE_ROOM: usize = 0x40;

/// The German marks before the text, in the order the original tests them (after "upper", "Upper", "lower",
/// "upper_pos1".."upper_pos3" and "pos1".."pos3"): the article, preposition or verb goes before it, by the first gender
/// byte. "versuchte der" and "versuchte" are tested twice; the second test never matches.
pub(crate) const GERMAN_BEFORE: [GermanRule; 86] = [
    GermanRule::gender(0x9f07dc, [STR_EMPTY, 0x9f07d4, 0x9f07c4, 0x9f07cc, 0x9f07c4]), // "Der": "", "Der ", "Die ", "Das ", "Die "
    GermanRule::gender(0x9f07c0, [STR_EMPTY, 0x9f07b8, 0x9f07a8, 0x9f07b0, 0x9f07a8]), // "der": "", "der ", "die ", "das ", "die "
    GermanRule::gender(0x9f07a4, [STR_EMPTY, 0x9f0578, 0x9f07a8, 0x9f07b0, 0x9f07a8]), // "den": "", "den ", "die ", "das ", "die "
    GermanRule::gender(0x9f07a0, [STR_EMPTY, 0x9f0578, 0x9f07a8, 0x9f07b0, 0x9f07a8]), // "die": "", "den ", "die ", "das ", "die "
    GermanRule::gender(0x9f079c, [STR_EMPTY, 0x9f0794, 0x9f07c4, 0x9f07cc, 0x9f07c4]), // "Den": "", "Den ", "Die ", "Das ", "Die "
    GermanRule::gender(0x9f078c, [0x9f0e14, 0x9f0734, 0x9f0784, 0x9f0734, 0x9f077c]), // "in der": "in ", "im ", "in der ", "im ", "in den "
    GermanRule::gender(0x9f0774, [0x9f076c, 0x9f076c, 0x9f0760, 0x9f076c, 0x9f0754]), // "bei der": "beim ", "beim ", "bei der ", "beim ", "bei den "
    GermanRule::gender(0x9f0750, [STR_EMPTY, 0x9f0748, 0x9f07b8, 0x9f0748, 0x9f0578]), // "dem": "", "dem ", "der ", "dem ", "den "
    GermanRule::gender(0x9f0744, [0x9f073c, 0x9f1364, 0x9f07b8, 0x9f1364, 0x9f07b8]), // "des": "von ", "des ", "der ", "des ", "der "
    GermanRule::gender(0x9f0738, [0x9f0734, 0x9f0734, 0x9f0784, 0x9f0734, 0x9f077c]), // "im": "im ", "im ", "in der ", "im ", "in den "
    GermanRule::gender(0x9f0730, [0x9f073c, 0x9efe70, 0x9efe78, 0x9efe70, 0x9f065c]), // "von": "von ", "vom ", "von der ", "vom ", "von den "
    GermanRule::gender(0x9f072c, [0x9f073c, 0x9efe70, 0x9efe78, 0x9efe70, 0x9f065c]), // "vom": "von ", "vom ", "von der ", "vom ", "von den "
    GermanRule::gender(0x9f0728, [0x9f0720, 0x9f070c, 0x9f0714, 0x9f070c, 0x9f0700]), // "Von": "Von ", "Vom ", "Von der ", "Vom ", "Von den "
    GermanRule::gender(0x9f06fc, [0x9f06f8, 0x9f06e8, 0x9f06f0, 0x9f06e8, 0x9f06e0]), // "zu": "zu ", "zum ", "in die ", "zum ", "zu den "
    GermanRule::gender(0x9f06dc, [0x9f0e14, 0x9f06d4, 0x9f0784, 0x9f06d4, 0x9f06c8]), // "in": "in ", "in dem ", "in der ", "in dem ", "auf den "
    GermanRule::gender(0x9f06c4, [0x9f06bc, 0x9f076c, 0x9f0760, 0x9f076c, 0x9f0754]), // "bei": "bei ", "beim ", "bei der ", "beim ", "bei den "
    GermanRule::gender(0x9f06b8, [0x9f06b0, 0x9f0698, 0x9f06a4, 0x9f0698, 0x9f068c]), // "mit": "mit ", "mit dem ", "mit der ", "mit dem ", "mit den "
    GermanRule::gender(0x9f0688, [0x9f0680, 0x9f0668, 0x9f0674, 0x9f0668, 0x9f065c]), // "aus": "aus ", "aus dem ", "aus der ", "aus dem ", "von den "
    GermanRule::gender(0x9f064c, [0x9f0e14, 0x9f063c, 0x9f062c, 0x9f063c, 0x9f062c]), // "des kommenden": "in ", "des kommenden ", "der kommenden ", "des kommenden ", "der kommenden "
    GermanRule::gender(0x9f0624, [0x9f061c, 0x9f061c, 0x9f0614, 0x9f061c, 0x9f0614]), // "seine": "seine ", "seine ", "ihre ", "seine ", "ihre "
    GermanRule::gender(0x9f0610, [0x9f0e14, 0x9f077c, 0x9f06f0, 0x9f05c4, 0x9f06e0]), // "in2": "in ", "in den ", "in die ", "ins ", "zu den "
    GermanRule::gender(0x9f060c, [STR_EMPTY, 0x9f0604, 0x9f07d4, 0x9f0604, 0x9f0794]), // "Dem": "", "Dem ", "Der ", "Dem ", "Den "
    GermanRule::gender(0x9f0600, [0x9f15d8, 0x9f05f4, 0x9f05f8, 0x9f05f4, 0x9f05ec]), // "am": "an ", "am ", "an der ", "am ", "an den "
    GermanRule::gender(0x9f15dc, [0x9f15d8, 0x9f05ec, 0x9f05dc, 0x9f05e4, 0x9f05dc]), // "an": "an ", "an den ", "an die ", "ans ", "an die "
    GermanRule::gender(0x9f05d4, [0x9f05cc, 0x9f077c, 0x9f06f0, 0x9f05c4, 0x9f06f0]), // "nach": "nach ", "in den ", "in die ", "ins ", "in die "
    GermanRule::gender(0x9f05c0, [0x9f05b8, 0x9f05b8, 0x9f05b0, 0x9f05b8, STR_EMPTY]), // "ein": "ein ", "ein ", "eine ", "ein ", ""
    GermanRule::gender(0x9f05ac, [0x9f05a4, 0x9f05a4, 0x9f059c, 0x9f05a4, STR_EMPTY]), // "Ein": "Ein ", "Ein ", "Eine ", "Ein ", ""
    GermanRule::gender(0x9f0588, [0x9f0580, 0x9f0578, 0x9f07a8, 0x9f0578, 0x9f07a8]), // "das": "daß ", "den ", "die ", "den ", "die "
    GermanRule::gender(0x9f0574, [0x9f056c, 0x9f0794, 0x9f07c4, 0x9f0794, 0x9f07c4]), // "Das": "Daß ", "Den ", "Die ", "Den ", "Die "
    GermanRule::gender(0x9f0568, [0x9f0734, 0x9f0734, 0x9f0784, 0x9f0734, 0x9f077c]), // "im2": "im ", "im ", "in der ", "im ", "in den "
    GermanRule::gender(0x9f0564, [0x9f06f8, 0x9f06e8, 0x9f055c, 0x9f06e8, 0x9f06e0]), // "zum": "zu ", "zum ", "zur ", "zum ", "zu den "
    GermanRule::gender(0x9f0554, [0x9f0550, 0x9f0544, 0x9f0548, 0x9f0544, 0x9f053c]), // "In der": "In ", "Im ", "In der ", "Im ", "In den "
    GermanRule::gender(0x9f052c, [0x9f15d8, 0x9f0508, 0x9f0518, 0x9f0508, 0x9f04f4]), // "am kommenden": "an ", "am kommenden ", "an der kommenden ", "am kommenden ", "an den kommenden "
    GermanRule::gender(0x9f04e4, [STR_EMPTY, 0x9f04d4, 0x9f04c4, 0x9f04d4, 0x9f04b4]), // "das kommende": "", "das kommende ", "die kommende ", "das kommende ", "die kommenden "
    GermanRule::gender(0x9f04ac, [0x9f04a4, 0x9f04a4, 0x9f04a4, 0x9f04a4, 0x9f049c]), // "Hält": "Hält ", "Hält ", "Hält ", "Hält ", "Halten "
    GermanRule::gender(0x9f0494, [0x9f048c, 0x9f0480, 0x9f0468, 0x9f0474, 0x9f045c]), // "hat der": "hat ", "hat der ", "hat das ", "hat die ", "haben die "
    GermanRule::gender(0x9f044c, [0x9f0440, 0x9f0430, 0x9f0410, 0x9f0420, 0x9f0400]), // "versucht der": "versucht ", "versucht der ", "versucht das ", "versucht die ", "versuchen die "
    GermanRule::number(0x9f03f4, 0x9f03dc, 0x9f03e8), // "erreicht": "erreicht ", "erreichen "
    GermanRule::number(0x9f03d0, 0x9f03b8, 0x9f03c4), // "erreichte": "erreichte ", "erreichten "
    GermanRule::gender(0x9f03a8, [0x9f039c, 0x9f038c, 0x9f036c, 0x9f037c, 0x9f036c]), // "versuchte der": "versuchte", "versuchte der ", "versuchte die ", "versuchte das ", "versuchte die "
    GermanRule::number(0x9f0364, 0x9f0354, 0x9f035c), // "hatte": "hatte ", "hatten "
    GermanRule::gender(0x9f0350, [0x9f0e14, 0x9f0734, 0x9f0784, 0x9f0734, 0x9f0754]), // "in3": "in ", "im ", "in der ", "im ", "bei den "
    GermanRule::gender(0x9f034c, [0x9f0550, 0x9f0544, 0x9f0548, 0x9f0544, 0x9f0340]), // "In3": "In ", "Im ", "In der ", "Im ", "Bei den "
    GermanRule::gender(0x9f0338, [0x9f05a4, 0x9f0330, 0x9f059c, 0x9f05a4, STR_EMPTY]), // "Ein2": "Ein ", "Einen ", "Eine ", "Ein ", ""
    GermanRule::gender(0x9f0328, [0x9f05b8, 0x9f0320, 0x9f05b0, 0x9f05b8, STR_EMPTY]), // "ein2": "ein ", "einen ", "eine ", "ein ", ""
    GermanRule::gender(0x9f0318, [STR_EMPTY, 0x9f0310, 0x9f0308, 0x9f0310, STR_EMPTY]), // "ein3": "", "einem ", "einer ", "einem ", ""
    GermanRule::gender(0x9f0300, [STR_EMPTY, 0x9f0310, 0x9f0308, STR_EMPTY, STR_EMPTY]), // "einem": "", "einem ", "einer ", "", ""
    GermanRule::number(0x9f02f8, 0x9f02e8, 0x9f02f0), // "kann": "kann ", "können "
    GermanRule::number(0x9f02dc, 0x9f02c4, 0x9f02d0), // "befindet": "befindet ", "befinden "
    GermanRule::number(0x9f02bc, 0x9f02a4, 0x9f02b0), // "erringt": "erringt ", "erringen "
    GermanRule::number(0x9f029c, 0x9f0288, 0x9f0290), // "sollte": " sollte", " sollten"
    GermanRule::number(0x9f027c, 0x9f0264, 0x9f0270), // "erkämpft": "erkämpft ", "erkämpfen "
    GermanRule::number(0x9f0258, 0x9f0240, 0x9f024c), // "erkämpfte": "erkämpfte ", "erkämpften "
    GermanRule::number(0x9f0238, 0x9f0220, 0x9f022c), // "gleicht": "gleicht ", "gleichen "
    GermanRule::number(0x9f0218, 0x9f0204, 0x9f020c), // "glich": "glich ", "glichen "
    GermanRule::number(0x9f01fc, 0x9f01e8, 0x9f01f0), // "führte": "führte ", "führten "
    GermanRule::number(0x9f01e0, 0x9f01c8, 0x9f01d4), // "erzielt": "erzielt ", "erzielen "
    GermanRule::number(0x9f01bc, 0x9f01a4, 0x9f01b0), // "erzielte": "erzielte ", "erzielten "
    GermanRule::number(0x9f019c, 0x9f018c, 0x9f0194), // "nahm": "nahm ", "nahmen "
    GermanRule::number(0x9f0180, 0x9f0168, 0x9f0174), // "wechselte": "wechselte ", " wechselten"
    GermanRule::number(0x9f0160, 0x9f0148, 0x9f0154), // "brachte": "brachte ", "brachten "
    GermanRule::number(0x9f013c, 0x9f0440, 0x9f0130), // "versucht": "versucht ", "versuchen "
    GermanRule::number(0x9f039c, 0x9efe94, 0x9f0124), // "versuchte": "versuchte ", "versuchten "
    GermanRule::number(0x9f011c, 0x9f010c, 0x9f0114), // "baut": "baut ", "bauen "
    GermanRule::number(0x9f0104, 0x9f00f4, 0x9f00fc), // "baute": "baute ", "bauten "
    GermanRule::number(0x9f00f0, 0x9f00e0, 0x9f00e8), // "war": "war ", "waren "
    GermanRule::number(0x9f00d8, 0x9f00c4, 0x9f00cc), // "gewann": "gewann ", "gewannen "
    GermanRule::number(0x9f00bc, 0x9f00a8, 0x9f00b0), // "trifft": "trifft ", "treffen "
    GermanRule::number(0x9f00a0, 0x9f0090, 0x9f0098), // "traf": "traf ", "trafen "
    GermanRule::number(0x9f0088, 0x9f0070, 0x9f007c), // "spielte": "spielte ", "spielten "
    GermanRule::number(0x9f0068, 0x9f0054, 0x9f005c), // "greift": "greift ", "greifen "
    GermanRule::number(0x9f004c, 0x9f0038, 0x9f0040), // "griff": "griff ", "griffen "
    GermanRule::number(0x9f0030, 0x9f0020, 0x9f0028), // "ändert": "ändert ", "ändern "
    GermanRule::number(0x9f0018, 0x9f0000, 0x9f000c), // "änderte": "änderte ", "änderten "
    GermanRule::number(0x9efff8, 0x9effe8, 0x9efff0), // "zeigt": "zeigt ", "zeigen "
    GermanRule::number(0x9effe0, 0x9effcc, 0x9effd4), // "zeigte": "zeigte ", "zeigten "
    GermanRule::number(0x9effc0, 0x9effa8, 0x9effb4), // "verpasste": "verpasste ", "verpassten "
    GermanRule::number(0x9effa0, 0x9eff88, 0x9eff94), // "beginnt": "beginnt ", "beginnen "
    GermanRule::number(0x9eff7c, 0x9eff60, 0x9eff6c), // "unternimmt": "unternimmt ", "unternehmen "
    GermanRule::number(0x9eff54, 0x9eff38, 0x9eff44), // "unternahm": "unternahm ", "unternahmen "
    GermanRule::number(0x9eff30, 0x9eff1c, 0x9eff24), // "stand": "stand ", "standen "
    GermanRule::number(0x9eff14, 0x9eff00, 0x9eff08), // "bleibt": "bleibt ", "bleiben "
    GermanRule::number(0x9efef8, 0x9efef0, 0x9eff08), // "blieb": "blieb ", "bleiben "
    GermanRule::number(0x9efee4, 0x9efec8, 0x9efed4), // "widersteht": "widersteht ", "widerstehen "
    GermanRule::number(0x9efebc, 0x9efea0, 0x9efeac), // "widerstand": "widerstand ", "widerstanden "
    GermanRule::gender(0x9f03a8, [0x9efe94, 0x9f038c, 0x9f036c, 0x9f037c, 0x9efe84]), // "versuchte der": "versuchte ", "versuchte der ", "versuchte die ", "versuchte das ", "versuchten die "
];

/// The German marks after the text, tested after `GERMAN_SCOPES`: the verb or ending goes after it, by the second gender
/// byte. "s" with `GRAMMAR_GENDER_NONE` is the possessive. A mark tested twice ("hatte"...) matches the first time only.
pub(crate) const GERMAN_AFTER: [GermanRule; 102] = [
    GermanRule::number(0x9f03f4, 0x9efa68, 0x9efa74), // "erreicht": " erreicht", " erreichen"
    GermanRule::number(0x9efa60, 0x9efa50, 0x9efa58), // "setzt": " setzt", " setzen"
    GermanRule::number(0x9efa4c, 0x9efa3c, 0x9efa44), // "ist": " ist", " sind"
    GermanRule::number(0x9efa38, 0x9efa28, 0x9efa30), // "hat": " hat", " haben"
    GermanRule::number(0x9efa20, 0x9ef6fc, 0x9efa18), // "wird": " wird", " werden"
    GermanRule::number(0x9efa10, 0x9efa00, 0x9efa08), // "wurde": " wurde", " wurden"
    GermanRule::number(0x9ef9f8, 0x9ef9e0, 0x9ef9ec), // "gewinnt": " gewinnt", " gewinnen"
    GermanRule::number(0x9ef9d8, 0x9ef9c4, 0x9ef9cc), // "steigt": " steigt", " steigen"
    GermanRule::number(0x9ef9b8, 0x9eefb4, 0x9eefc0), // "verliert": " verliert", " verlieren"
    GermanRule::number(0x9ef9ac, 0x9eefb4, 0x9eefc0), // "verlieren": " verliert", " verlieren"
    GermanRule::number(0x9ef9a0, 0x9ef988, 0x9ef994), // "vermeidet": " vermeidet", " vermeiden"
    GermanRule::number(0x9ef980, 0x9ef96c, 0x9ef974), // "erhält": " erhält", " erhalten"
    GermanRule::number(0x9ef964, 0x9ef954, 0x9ef95c), // "nimmt": " nimmt", " nehmen"
    GermanRule::number(0x9ef948, 0x9ef930, 0x9ef93c), // "verpasst": " verpasst", " verpassen"
    GermanRule::gender(0x99c368, [0x99c368, 0x99c368, STR_EMPTY, 0x99c368, STR_EMPTY]), // "s": "s", "s", "", "s", ""
    GermanRule::gender(0x9ef920, [0x9ef910, 0x9ef910, 0x9ef900, 0x9ef910, 0x9ef900]), // "qualifiziert": " qualifiziert", " qualifiziert", " qualifizieren", " qualifiziert", " qualifizieren"
    GermanRule::gender(0x9ef8f8, [0x9ef8f0, 0x9ef8f0, 0x9ef13c, 0x9ef8f0, 0x9ef13c]), // "steht": " steht", " steht", " stehen", " steht", " stehen"
    GermanRule::gender(0x9ef8e4, [0x9ef8d8, 0x9ef8d8, 0x9ef8cc, 0x9ef8d8, 0x9ef8cc]), // "schließt": " schließt", " schließt", " schließen", " schließt", " schließen"
    GermanRule::gender(0x9ef8c4, [0x9ef8bc, 0x9ef8bc, 0x9ef8b0, 0x9ef8bc, 0x9ef8b0]), // "stellt": " stellt", " stellt", " stellen", " stellt", " stellen"
    GermanRule::gender(0x9ef8a4, [0x9ef898, 0x9ef898, 0x9ef888, 0x9ef898, 0x9ef888]), // "hat seinen": " hat seinen", " hat seinen", " haben ihren", " hat seinen", " haben ihren"
    GermanRule::gender(0x9ef878, [0x9ef868, 0x9ef868, 0x9ef858, 0x9ef868, 0x9ef858]), // "widerspricht": " widerspricht", " widerspricht", " widersprechen", " widerspricht", " widersprechen"
    GermanRule::gender(0x9ef84c, [0x9ef840, 0x9ef840, 0x9ef834, 0x9ef840, 0x9ef834]), // "bestreitet": " bestreitet", " bestreitet", " bestreiten", " bestreitet", " bestreiten"
    GermanRule::gender(0x9ef828, [0x9ef81c, 0x9ef81c, 0x9ef80c, 0x9ef81c, 0x9ef80c]), // "informiert": " informiert", " informiert", " informieren", " informiert", " informieren"
    GermanRule::gender(0x9ef804, [0x9ef7fc, 0x9ef7fc, 0x9ef7f4, 0x9ef7fc, 0x9ef7f4]), // "gibt": " gibt", " gibt", " geben", " gibt", " geben"
    GermanRule::gender(0x9ef7ec, [0x9ef7e4, 0x9ef7e4, 0x9ef7dc, 0x9ef7e4, 0x9ef7dc]), // "darf": " darf", " darf", " dürfen", " darf", " dürfen"
    GermanRule::gender(0x9ef7d8, [0x9ef7d0, 0x9ef7d0, 0x9ef7c8, 0x9ef7d0, 0x9ef7c8]), // "muß": " muß", " muß", " müssen", " muß", " müssen"
    GermanRule::gender(0x9ef7c0, [0x9ef7b8, 0x9ef7b8, 0x9ef7b0, 0x9ef7b8, 0x9ef7b0]), // "bietet": " bietet", " bietet", " bieten", " bietet", " bieten"
    GermanRule::gender(0x9ef7a8, [0x9ef7a0, 0x9ef7a0, 0x9ef798, 0x9ef7a0, 0x9ef798]), // "lehnt": " lehnt", " lehnt", " lehnen", " lehnt", " lehnen"
    GermanRule::gender(0x9ef790, [0x9ef784, 0x9ef784, 0x9ef180, 0x9ef784, 0x9ef180]), // "fordert": " fordert", " fordert", " fordern", " fordert", " fordern"
    GermanRule::gender(0x9ef77c, [0x9ef774, 0x9ef774, 0x9ef76c, 0x9ef774, 0x9ef76c]), // "lädt": " lädt", " lädt", " laden", " lädt", " laden"
    GermanRule::gender(0x9ef768, [0x9ef768, 0x9ef768, 0x9ef768, 0x9ef768, 0x9ef768]), // "er": "er", "er", "er", "er", "er"
    GermanRule::gender(0x9ef760, [0x9ef758, 0x9ef758, 0x9ef758, 0x9ef758, 0x9ef74c]), // "steckt": " steckt", " steckt", " steckt", " steckt", " stecken"
    GermanRule::gender(0x9ef740, [0x9ef734, 0x9ef734, 0x9ef734, 0x9ef734, 0x9ef728]), // "benötigt": " benötigt", " benötigt", " benötigt", " benötigt", " benötigen"
    GermanRule::gender(0x9ef720, [0x9ef718, 0x9ef718, 0x9ef718, 0x9ef718, 0x9ef710]), // "will": " will", " will", " will", " will", " wollen"
    GermanRule::gender(0x9ef704, [0x9ef6fc, 0x9ef6f0, 0x9ef6d8, 0x9ef6e4, 0x9ef6cc]), // "wird der": " wird", " wird der", " wird das", " wird die", " wirden die"
    GermanRule::gender(0x9ef6c4, [0x9ef6bc, 0x9ef6bc, 0x9ef6bc, 0x9ef6bc, 0x9ef6b0]), // "spannt": " spannt", " spannt", " spannt", " spannt", " spannen"
    GermanRule::gender(0x9ef6a8, [0x9ef6a0, 0x9ef6a0, 0x9ef6a0, 0x9ef6a0, 0x9ef694]), // "stoppt": " stoppt", " stoppt", " stoppt", " stoppt", " stoppen"
    GermanRule::gender(0x9ef68c, [0x9ef684, 0x9ef684, 0x9ef684, 0x9ef684, 0x9ef32c]), // "bringt": " bringt", " bringt", " bringt", " bringt", " bringen"
    GermanRule::gender(0x9ef67c, [0x9ef674, 0x9ef674, 0x9ef674, 0x9ef674, 0x9ef66c]), // "hält": " hält", " hält", " hält", " hält", " halten"
    GermanRule::gender(0x9ef664, [0x9ef65c, 0x9ef65c, 0x9ef65c, 0x9ef65c, 0x9ef654]), // "gilt": " gilt", " gilt", " gilt", " gilt", " gelten"
    GermanRule::gender(0x9ef648, [0x9ef63c, 0x9ef63c, 0x9ef63c, 0x9ef63c, 0x9ef62c]), // "marschiert": " marschiert", " marschiert", " marschiert", " marschiert", " marschieren"
    GermanRule::gender(0x9ef624, [0x9ef61c, 0x9ef61c, 0x9ef61c, 0x9ef61c, 0x9ef204]), // "führt": " führt", " führt", " führt", " führt", " führen"
    GermanRule::gender(0x9ef614, [0x9ef60c, 0x9ef60c, 0x9ef60c, 0x9ef60c, 0x9ef604]), // "macht": " macht", " macht", " macht", " macht", " machen"
    GermanRule::gender(0x9ef5f8, [0x9ef5e8, 0x9ef5e8, 0x9ef5e8, 0x9ef5e8, 0x9ef5d8]), // "will seinem": " will seinem", " will seinem", " will seinem", " will seinem", " wollen ihrem"
    GermanRule::gender(0x9ef5d0, [0x9ef5c8, 0x9ef5c8, 0x9ef5c8, 0x9ef5c8, 0x9ef5c0]), // "würde": " würde", " würde", " würde", " würde", " würden"
    GermanRule::gender(0x9ef5b4, [0x9ef5a8, 0x9ef5a8, 0x9ef5a8, 0x9ef5a8, 0x9ef59c]), // "verlangt": " verlangt", " verlangt", " verlangt", " verlangt", " verlangen"
    GermanRule::gender(0x9ef58c, [0x9ef57c, 0x9ef57c, 0x9ef57c, 0x9ef57c, 0x9ef56c]), // "verpflichtet": " verpflichtet", " verpflichtet", " verpflichtet", " verpflichtet", " verpflichten"
    GermanRule::gender(0x9ef560, [0x9ef554, 0x9ef554, 0x9ef554, 0x9ef554, 0x9ef344]), // "wechselt": " wechselt", " wechselt", " wechselt", " wechselt", " wechseln"
    GermanRule::gender(0x9ef548, [0x9ef53c, 0x9ef53c, 0x9ef53c, 0x9ef53c, 0x9ef530]), // "besiegelt": " besiegelt", " besiegelt", " besiegelt", " besiegelt", " besiegeln"
    GermanRule::gender(0x9ef528, [0x9ef520, 0x9ef520, 0x9ef520, 0x9ef520, 0x9ef518]), // "holt": " holt", " holt", " holt", " holt", " holen"
    GermanRule::gender(0x9ef510, [0x9ef504, 0x9ef504, 0x9ef504, 0x9ef504, 0x9ef4f8]), // "sichert": " sichert", " sichert", " sichert", " sichert", " sichern"
    GermanRule::gender(0x9ef4f0, [0x9ef4e8, 0x9ef4e8, 0x9ef4e8, 0x9ef4e8, 0x9ef1e4]), // "spielt": " spielt", " spielt", " spielt", " spielt", " spielen"
    GermanRule::gender(0x9ef4e0, [0x9ef4d8, 0x9ef4d8, 0x9ef4d8, 0x9ef4d8, 0x9ef4d0]), // "legt": " legt", " legt", " legt", " legt", " legen"
    GermanRule::gender(0x9ef4c4, [0x9ef4b8, 0x9ef4b8, 0x9ef4b8, 0x9ef4b8, 0x9ef4ac]), // "hat sein": " hat sein", " hat sein", " hat sein", " hat sein", " haben ihr"
    GermanRule::gender(0x9ef4a4, [0x9ef49c, 0x9ef49c, 0x9ef49c, 0x9ef49c, 0x9ef494]), // "geht": " geht", " geht", " geht", " geht", " gehen"
    GermanRule::gender(0x9ef48c, [0x9ef484, 0x9ef484, 0x9ef484, 0x9ef484, 0x9ef47c]), // "bittet": " bittet", " bittet", " bittet", " bittet", " bitten"
    GermanRule::gender(0x9ef474, [0x9ef46c, 0x9ef46c, 0x9ef46c, 0x9ef46c, 0x9ef460]), // "bricht": " bricht", " bricht", " bricht", " bricht", " brichen"
    GermanRule::gender(0x9ef458, [0x9ef450, 0x9ef450, 0x9ef450, 0x9ef450, 0x9ef444]), // "möchte": " möchte", " möchte", " möchte", " möchte", " möchten"
    GermanRule::gender(0x9ef43c, [0x9ef434, 0x9ef434, 0x9ef434, 0x9ef434, 0x9ef42c]), // "zieht": " zieht", " zieht", " zieht", " zieht", " ziehen"
    GermanRule::gender(0x9ef424, [0x9ef41c, 0x9ef41c, 0x9ef41c, 0x9ef41c, 0x9ef414]), // "siegt": " siegt", " siegt", " siegt", " siegt", " siegen"
    GermanRule::gender(0x9ef408, [0x9ef3fc, 0x9ef3fc, 0x9ef3fc, 0x9ef3fc, 0x9ef3f0]), // "dabei ist": " dabei ist", " dabei ist", " dabei ist", " dabei ist", " dabei sind"
    GermanRule::gender(0x9ef3d8, [0x9ef3bc, 0x9ef3bc, 0x9ef3bc, 0x9ef3bc, 0x9ef3a0]), // "unmittelbar davor steht": " unmittelbar davor steht", " unmittelbar davor steht", " unmittelbar davor steht", " unmittelbar davor steht", " unmittelbar davor stehen"
    GermanRule::gender(0x9ef38c, [0x9ef378, 0x9ef378, 0x9ef378, 0x9ef378, 0x9ef360]), // "das Zeug dazu hat": " das Zeug dazu hat", " das Zeug dazu hat", " das Zeug dazu hat", " das Zeug dazu hat", " das Zeug dazu haben"
    GermanRule::number(0x9f019c, 0x9ef350, 0x9ef358), // "nahm": " nahm", " nahmen"
    GermanRule::number(0x9ef560, 0x9ef554, 0x9ef344), // "wechselt": " wechselt", " wechseln"
    GermanRule::number(0x9f0180, 0x9ef338, 0x9f0174), // "wechselte": " wechselte", " wechselten"
    GermanRule::number(0x9ef68c, 0x9ef684, 0x9ef32c), // "bringt": " bringt", " bringen"
    GermanRule::number(0x9f0160, 0x9ef314, 0x9ef320), // "brachte": " brachte", " brachten"
    GermanRule::number(0x9f013c, 0x9ef2fc, 0x9ef308), // "versucht": " versucht", " versuchen"
    GermanRule::number(0x9f039c, 0x9ef2e4, 0x9ef2f0), // "versuchte": " versuchte", " versuchten"
    GermanRule::number(0x9f011c, 0x9ef2d4, 0x9ef2dc), // "baut": " baut", " bauen"
    GermanRule::number(0x9f0104, 0x9ef2c4, 0x9ef2cc), // "baute": " baute", " bauten"
    GermanRule::number(0x9f00f0, 0x9ef2b4, 0x9ef2bc), // "war": " war", " waren"
    GermanRule::number(0x9f0364, 0x9ef240, 0x9ef2ac), // "hatte": " hatte", " hatten"
    GermanRule::number(0x9f00d8, 0x9ef298, 0x9ef2a0), // "gewann": " gewann", " gewannen"
    GermanRule::number(0x9f0238, 0x9ef280, 0x9ef28c), // "gleicht": " gleicht", " gleichen"
    GermanRule::number(0x9f0218, 0x9ef26c, 0x9ef274), // "glich": " glich", " glichen"
    GermanRule::number(0x9f00bc, 0x9ef258, 0x9ef260), // "trifft": " trifft", " triffen"
    GermanRule::number(0x9f00a0, 0x9ef248, 0x9ef250), // "traf": " traf", " trafen"
    GermanRule::number(0x9f0364, 0x9ef240, 0x9ef2ac), // "hatte": " hatte", " hatten"
    GermanRule::number(0x9ef238, 0x9ef224, 0x9ef22c), // "schlug": " schlug", " schlugen"
    GermanRule::number(0x9f03d0, 0x9ef20c, 0x9ef218), // "erreichte": " erreichte", " erreichten"
    GermanRule::number(0x9ef624, 0x9ef61c, 0x9ef204), // "führt": " führt", " führen"
    GermanRule::number(0x9f01fc, 0x9ef1f0, 0x9ef1f8), // "führte": " führte", " führten"
    GermanRule::number(0x9ef4f0, 0x9ef4e8, 0x9ef1e4), // "spielt": " spielt", " spielen"
    GermanRule::number(0x9f0088, 0x9ef1cc, 0x9ef1d8), // "spielte": " spielte", " spielten"
    GermanRule::number(0x9effe0, 0x9ef1b8, 0x9ef1c0), // "zeigte": " zeigte", " zeigten"
    GermanRule::number(0x9efff8, 0x9ef1a8, 0x9ef1b0), // "zeigt": " zeigt", " zeigen"
    GermanRule::number(0x9ef1a0, 0x9ef18c, 0x9ef194), // "wollte": " wollte", " wollten"
    GermanRule::number(0x9ef790, 0x9ef784, 0x9ef180), // "fordert": " fordert", " fordern"
    GermanRule::number(0x9ef174, 0x9ef15c, 0x9ef168), // "forderte": " forderte", " forderten"
    GermanRule::number(0x9effa0, 0x9ef144, 0x9ef150), // "beginnt": " beginnt", " beginnen"
    GermanRule::number(0x9ef8f8, 0x9ef8f0, 0x9ef13c), // "steht": " steht", " stehen"
    GermanRule::number(0x9eff30, 0x9ef128, 0x9ef130), // "stand": " stand", " standen"
    GermanRule::number(0x9ef110, 0x9ef0d4, 0x9ef0f0), // "schlug zurück und glich": " schlug zurück und glich", " schlugen zurück und glichen"
    GermanRule::number(0x9ef0ac, 0x9ef058, 0x9ef080), // "nahm sich ein wenig zurück und spielte": " nahm sich ein wenig zurück und spielte", " nahmen sich ein wenig zurück und spielten"
    GermanRule::number(0x9eff7c, 0x9ef03c, 0x9ef048), // "unternimmt": " unternimmt", " unternehmen"
    GermanRule::number(0x9eff54, 0x9ef030, 0x9ef030), // "unternahm": " unternahm", " unternahm"
    GermanRule::gender(0x9ef024, [0x9ef018, 0x9ef00c, 0x9ef024, 0x9ef018, 0x9ef024]), // ", welche": ", welches", ", welchen", ", welche", ", welches", ", welche"
    GermanRule::number(0x9f02f8, 0x9eeffc, 0x9ef004), // "kann": " kann", " können"
    GermanRule::number(0x9f02dc, 0x9eefe4, 0x9eeff0), // "befindet": " befindet", " befinden"
    GermanRule::number(0x9f02bc, 0x9eefcc, 0x9eefd8), // "erringt": " erringt", " erringen"
];

/// The German marks after the text tested in a second chain, whatever the first one did: a mark in both (the past
/// tenses: "nahm", "trifft"...) takes the form of this one ("trifft" plural " treffen", not " triffen").
pub(crate) const GERMAN_AFTER_LAST: [GermanRule; 36] = [
    GermanRule::number(0x9f029c, 0x9eefa0, 0x9eefa8), // "sollte": "  sollt", "  sollte"
    GermanRule::number(0x9f027c, 0x9eef88, 0x9eef94), // "erkämpft": "erkä mpft", " erkämpfen"
    GermanRule::number(0x9f0258, 0x9eef70, 0x9eef7c), // "erkämpfte": "erkä mpfte", " erkämpften"
    GermanRule::number(0x9f0238, 0x9ef280, 0x9ef28c), // "gleicht": " gleicht", " gleichen"
    GermanRule::number(0x9f0218, 0x9ef26c, 0x9ef274), // "glich": " glich", " glichen"
    GermanRule::number(0x9f01fc, 0x9eef68, 0x9ef1f8), // "führte": "fü hrte", " führten"
    GermanRule::number(0x9f01e0, 0x9eef50, 0x9eef5c), // "erzielt": " erzielt", " erzielen"
    GermanRule::number(0x9f01bc, 0x9eef38, 0x9eef44), // "erzielte": " erzielte", " erzielten"
    GermanRule::number(0x9f019c, 0x9ef350, 0x9ef358), // "nahm": " nahm", " nahmen"
    GermanRule::number(0x9f0180, 0x9ef338, 0x9eef2c), // "wechselte": " wechselte", "  wechselte"
    GermanRule::number(0x9f013c, 0x9ef2fc, 0x9ef308), // "versucht": " versucht", " versuchen"
    GermanRule::number(0x9f0160, 0x9ef314, 0x9ef320), // "brachte": " brachte", " brachten"
    GermanRule::number(0x9f039c, 0x9ef2e4, 0x9ef2f0), // "versuchte": " versuchte", " versuchten"
    GermanRule::number(0x9f011c, 0x9ef2d4, 0x9ef2dc), // "baut": " baut", " bauen"
    GermanRule::number(0x9f0104, 0x9ef2c4, 0x9ef2cc), // "baute": " baute", " bauten"
    GermanRule::number(0x9f00f0, 0x9ef2b4, 0x9ef2bc), // "war": " war", " waren"
    GermanRule::number(0x9f00d8, 0x9ef298, 0x9ef2a0), // "gewann": " gewann", " gewannen"
    GermanRule::number(0x9f00bc, 0x9ef258, 0x9eef20), // "trifft": " trifft", " treffen"
    GermanRule::number(0x9f00a0, 0x9ef248, 0x9ef250), // "traf": " traf", " trafen"
    GermanRule::number(0x9f0088, 0x9ef1cc, 0x9ef1d8), // "spielte": " spielte", " spielten"
    GermanRule::number(0x9f0068, 0x9eef0c, 0x9eef14), // "greift": " greift", " greifen"
    GermanRule::number(0x9f004c, 0x9eeef8, 0x9eef00), // "griff": " griff", " griffen"
    GermanRule::number(0x9f0030, 0x9eeee8, 0x9eeef0), // "ändert": "ä ndert", "ä ndern"
    GermanRule::number(0x9f0018, 0x9eeed0, 0x9eeedc), // "änderte": "ä nderte", "ä nderten"
    GermanRule::number(0x9efff8, 0x9ef1a8, 0x9ef1b0), // "zeigt": " zeigt", " zeigen"
    GermanRule::number(0x9effe0, 0x9ef1b8, 0x9ef1c0), // "zeigte": " zeigte", " zeigten"
    GermanRule::number(0x9effc0, 0x9eeeb8, 0x9eeec4), // "verpasste": " verpasste", " verpassten"
    GermanRule::number(0x9effa0, 0x9ef144, 0x9ef150), // "beginnt": " beginnt", " beginnen"
    GermanRule::number(0x9eff7c, 0x9ef03c, 0x9ef048), // "unternimmt": " unternimmt", " unternehmen"
    GermanRule::number(0x9eff54, 0x9ef030, 0x9eeea8), // "unternahm": " unternahm", " unternahmen"
    GermanRule::number(0x9eff30, 0x9ef128, 0x9ef130), // "stand": " stand", " standen"
    GermanRule::number(0x9eff14, 0x9eee94, 0x9eee9c), // "bleibt": " bleibt", " bleiben"
    GermanRule::number(0x9efef8, 0x9eee8c, 0x9eee9c), // "blieb": " blieb", " bleiben"
    GermanRule::number(0x9efee4, 0x9eee70, 0x9eee7c), // "widersteht": " widersteht", " widerstehen"
    GermanRule::number(0x9efebc, 0x9eee54, 0x9eee60), // "widerstand": " widerstand", " widerstanden"
    GermanRule::gender(0x9f03a8, [0x9ef2e4, 0x9eee44, 0x9eee34, 0x9eee24, 0x9eee14]), // "versuchte der": " versuchte", " versuchte der", " versuchte die", " versuchte das", " versuchten die"
];

/// The Danish mark after that adds an "e".
pub(crate) const DANISH_MARK_E: usize = 0x99c360; // "e"

/// The Danish club suffixes the possessive goes before (" 'B'", " U21 Tropp", " Under 21"...), ended by "*" (the
/// same strings as the Norwegian list, in a table of their own).
pub(crate) const DANISH_CLUB_SUFFIXES: usize = 0x9eb310;

/// The last letters after which the Danish possessive at the end of the text adds nothing: the sibilants and "c".
pub(crate) const DANISH_POSSESSIVE_FINAL_KEPT: &[u8] = b"CSXZcsxz";

/// "upper_the 1", "upper_the 2", "upper_the 3": the player type form 1, 2 or 3, with the first letter in upper case.
pub(crate) const GRAMMAR_MARK_UPPER_THE: [usize; 3] = [0x9f15a0, 0x9f1594, 0x9f1520];

/// "the 1", "the 2", "the 3": the player type form 1, 2 or 3.
pub(crate) const GRAMMAR_MARK_THE: [usize; 3] = [0x9f158c, 0x9f155c, 0x9f1518];

/// "FIFA", "UEFA", "CONCACAF": the texts "lower" leaves as they are in Swedish and Norwegian (the rules after the text
/// apply instead).
pub(crate) const GRAMMAR_LOWER_EXCEPTIONS: [usize; 3] = [0x9f15b8, 0x99c8fc, 0x9f15ac];

/// "*": the end of a club suffix list.
pub(crate) const GRAMMAR_LIST_END: usize = 0x989ad8;

/// The letters after which the possessive adds nothing (the index tables of the jumps at 0x670ddb, 0x670e28,
/// 0x67186e and 0x6718bb: "S", "X", "Z", "s", "x", "z").
pub(crate) const GRAMMAR_POSSESSIVE_SIBILANTS: &[u8] = b"SXZsxz";

/// The size of one row of `SWEDISH_PLAYER_TYPES`.
pub(crate) const SWEDISH_PLAYER_TYPE_ROW: usize = 0xc;

/// The Swedish club suffixes the possessive goes before (" B", " U-21 trupp", " Under 21"...), ended by "*".
pub(crate) const SWEDISH_CLUB_SUFFIXES: usize = 0x9eb2e0;

/// The Swedish marks after the text that are copied as the suffix: "en" and "a".
pub(crate) const SWEDISH_SUFFIX_MARKS: [usize; 2] = [0x9f1558, 0x99c35c];

/// The size of one row of `LANGLIB_NORWEGIAN_PLAYER_TYPES` (the base form, forms 1, 2 and 3).
pub(crate) const NORWEGIAN_PLAYER_TYPE_ROW: usize = 0x10;

/// The Norwegian club suffixes the possessive goes before (" 'B'", " U21 Tropp", " Under 21"...), ended by "*".
pub(crate) const NORWEGIAN_CLUB_SUFFIXES: usize = 0x9eb2f8;

/// "ens": the Norwegian mark after the text that gives the genitive of a cup.
pub(crate) const NORWEGIAN_MARK_ENS: usize = 0x9f1514;

/// " Cup", " cup": the endings that take "ens".
pub(crate) const NORWEGIAN_CUP_ENDINGS: [usize; 2] = [0x9f150c, 0x9f1504];

/// What "ens" appends (the original's format "%sens", 0x9f14fc).
pub(crate) const NORWEGIAN_ENS: &[u8] = b"ens";

pub(crate) const NORWEGIAN_ARTICLES: [NorwegianArticle; 4] = [
    // "En": "En ", "Et "
    NorwegianArticle { mark: 0x9f1554, forms: [0x9f1550, 0x9f154c], lower: false },
    // "en": "en ", "et "
    NorwegianArticle { mark: 0x9f1558, forms: [0x9f1548, 0x9f1544], lower: false },
    // "En_lower": "En ", "Et "
    NorwegianArticle { mark: 0x9f1538, forms: [0x9f1550, 0x9f154c], lower: true },
    // "en_lower": "en ", "et "
    NorwegianArticle { mark: 0x9f152c, forms: [0x9f1548, 0x9f1544], lower: true },
];

/// The original's signature (cdecl): the text, the mark before, the mark after and the two gender bytes (in dwords).
pub(crate) type GrammarModifierFn = unsafe extern "C" fn(usize, usize, usize, u32, u32) -> usize;

/// "Setup not yet called".
pub(crate) const LANGLIB_SETUP_NOT_CALLED: usize = 0x9ed828;

/// "File is not a database file".
pub(crate) const LANGLIB_NOT_A_DATABASE: usize = 0x9ed8c0;

/// "Requested language not found in database".
pub(crate) const LANGLIB_LANGUAGE_NOT_FOUND: usize = 0x9ed894;

/// "Unable to allocate memory for language".
pub(crate) const LANGLIB_NO_MEMORY: usize = 0x9ed86c;

/// "Changing Language" (the progress message).
pub(crate) const LANGLIB_CHANGING_LANGUAGE: usize = 0x9ed8fc;

/// The mark language.ldb starts with when it was written big-endian (`utils_read_file_format_marker`).
pub(crate) const LANGLIB_SWAPPED_MARKER: u32 = 0xf1fffff1;

/// The import slot of GetKeyboardLayout (user32).
pub(crate) const IAT_GET_KEYBOARD_LAYOUT: usize = 0x9671d8;

/// `LANGLIB_ENTRY::LANGLIB_ENTRY` and `LANGLIB_ENTRY::~LANGLIB_ENTRY`, given to the C runtime's array helpers.
pub(crate) const LANGLIB_ENTRY_NEW: usize = 0x66f4c0;

pub(crate) const LANGLIB_ENTRY_DROP: usize = 0x66ea10;

/// The number of texts in language.ldb (u32), one table entry each.
pub(crate) const G_LANGLIB_ENTRY_COUNT: usize = 0xb647b4;

pub(crate) const G_LANGLIB_AVAILABLE_COUNT: usize = 0xb66170;

/// One text of the language table (0x34 bytes): the English key (no spaces, braces or "\n" escapes), the argument
/// format (the vsprintf format that splits the arguments into pieces, "~" between them), the translation (the pieces
/// are the 0x08 bytes) and the piece number of each 0x08, in order (10 i32).
pub(crate) const LANGLIB_ENTRY_SIZE: usize = 0x34;

/// The Norwegian player type words: rows of four strings (the base form, then forms 1, 2 and 3), ended by a row whose
/// base form is empty.
pub(crate) const LANGLIB_NORWEGIAN_PLAYER_TYPES: usize = 0x9eb328;

/// One rule of a language with forms by gender byte: the marks that select it and the text for each gender byte, the
/// gender byte being the index; a gender byte past the end, or negative, gives " ".
pub(crate) struct GrammarRule {
    pub(crate) marks: &'static [usize],
    pub(crate) forms: &'static [usize],
}

/// "do" and "di": the rule where `GRAMMAR_GENDER_NONE` gives no preposition.
pub(crate) const PORTUGUESE_OF: [usize; 2] = [0x9eedc0, 0x9eedbc];

pub(crate) const FRENCH_MARK_DE_LA: usize = 0x9f145c; // "de la"

/// A Spanish verb after the text: the mark, the singular (gender bytes 0, 1, 2 and 5) and the plural (3 and 4);
/// any other gender byte gives " ".
pub(crate) struct SpanishVerb {
    pub(crate) mark: usize,
    pub(crate) singular: usize,
    pub(crate) plural: usize,
}

/// One German rule: the mark and the text for each gender byte, 0 masculine, 1 feminine, 2 neuter, 3 plural and 4
/// (the other plural, or no article); the original reads the byte signed, and anything out of 0..4 gives " ".
pub(crate) struct GermanRule {
    pub(crate) mark: usize,
    pub(crate) forms: [usize; 5],
}

impl GermanRule {
    /// A rule chosen by a switch on the gender byte (`movsx; cmp eax, 4; ja`): one text per value.
    pub(crate) const fn gender(mark: usize, forms: [usize; 5]) -> GermanRule {
        GermanRule { mark, forms }
    }
    /// A verb chosen by number (`test; jl; cmp 3; jle; cmp 4; jne`): the singular for 0..3, the plural for 4.
    pub(crate) const fn number(mark: usize, singular: usize, plural: usize) -> GermanRule {
        GermanRule { mark, forms: [singular, singular, singular, singular, plural] }
    }
}

/// The German marks after the text that replace it by a competition word (tested first after the text).
pub(crate) const GERMAN_SCOPES: [GermanScope; 5] = [
    // "default scope": "nationale", "internationale", "europäische", "asiatische", "afrikanische", "nordamerikanische", "südamerikanische", "ozeanische", "Liga", "Pokal"
    GermanScope { mark: 0x9f058c, names: [0x9efe64, 0x9efe54, 0x9efe48, 0x9efe3c, 0x9efe2c, 0x9efe18, 0x9efe04, 0x9efdf8, 0x9efdf0, 0x9efde8] },
    // "e": "nationale Spiele", "internationale Spiele", "europäische Spiele", "asiatische Spiele", "afrikanische Spiele", "nordamerikanische Spiele", "südamerikanische Spiele", "ozeanische Spiele", "Ligaspiele", "Pokalspiele"
    GermanScope { mark: 0x99c360, names: [0x9efdd4, 0x9efdbc, 0x9efda8, 0x9efd94, 0x9efd80, 0x9efd64, 0x9efd4c, 0x9efd38, 0x9efd2c, 0x9efd20] },
    // "es": "nationales Spiel", "internationales Spiel", "europäisches Spiel", "asiatisches Spiel", "afrikanisches Spiel", "nordamerikanisches Spiel", "südamerikanisches Spiel", "ozeanisches Spiel", "Ligaspiel", "Pokalspiel"
    GermanScope { mark: 0x9efd1c, names: [0x9efd08, 0x9efcf0, 0x9efcdc, 0x9efcc8, 0x9efcb4, 0x9efc98, 0x9efc80, 0x9efc6c, 0x9efc60, 0x9efc54] },
    // "en": "nationalen Wettbewerb", "internationalen Wettbewerb", "europäischen Wettbewerb", "asiatischen Wettbewerb", "afrikanischen Wettbewerb", "nordamerikanischen Wettbewerb", "südamerikanischen Wettbewerb", "ozeanischen Wettbewerb", "Ligawettbewerb", "Pokalwettbewerb"
    GermanScope { mark: 0x9f1558, names: [0x9efc3c, 0x9efc20, 0x9efc08, 0x9efbf0, 0x9efbd4, 0x9efbb4, 0x9efb94, 0x9efb7c, 0x9efb6c, 0x9efb5c] },
    // "en2": "nationalen Spielen", "internationalen Spielen", "europäischen Spielen", "asiatischen Spielen", "afrikanischen Spielen", "nordamerikanischen Spielen", "südamerikanischen Spielen", "ozeanischen Spielen", "Ligaspielen", "Pokalspielen"
    GermanScope { mark: 0x9efb58, names: [0x9efb44, 0x9efb2c, 0x9efb14, 0x9efb00, 0x9efae8, 0x9efacc, 0x9efab0, 0x9efa9c, 0x9efa90, 0x9efa80] },
];

/// The Swedish player type words: rows of three strings (the base form, form 1, form 2), ended by a row whose base form
/// is empty.
pub(crate) const SWEDISH_PLAYER_TYPES: usize = 0x9eb5bc;

/// One Norwegian article mark before the text: the article for the first gender byte 0 and for any other byte, and
/// whether the text goes to lower case.
pub(crate) struct NorwegianArticle {
    pub(crate) mark: usize,
    pub(crate) forms: [usize; 2],
    pub(crate) lower: bool,
}

/// The gender byte that means "none" (the English second pass of `langlib_sprintf`, the competition names).
pub(crate) const GRAMMAR_GENDER_NONE: i8 = 100;

/// A mark after that replaces the whole text by a competition word, by the gender byte 0..9 (national, international,
/// European, Asian, African, North American, South American, Oceanian, league, cup); out of 0..9 the text stays.
pub(crate) struct GermanScope {
    pub(crate) mark: usize,
    pub(crate) names: [usize; 10],
}

/// Writes a message like sprintf, translated into the game language. Returns the output after the format's leading
/// spaces.
///
/// The leading spaces of the format go to the output as they are. With a game language other than English
/// (`G_LANGLIB_LANGUAGE` not -1 nor 0) and a non-empty translation of the rest (`langlib_lookup_translation`), the
/// translation is written (`langlib_write_translation`); otherwise the English text (`langlib_write_english`). The
/// entry the lookup filled is freed.
///
/// The caller's arguments are, in order, one gender byte (in a dword) for each "{" and "[" of the English text, then
/// the vsprintf arguments. In the English text "<...>" is a note for the translators: from "<" to the first "%" and
/// from the next space to ">" are left out (so "<the %s >" keeps "%s"), "{}" and "[]" are left out, and any other
/// "{mark}" stays to be applied to the word it touches.
/// Original: `langlib_sprintf` (0x66f4e0, Langlib.cpp, cdecl, variadic).
pub(crate) unsafe extern "C" fn langlib_sprintf(out: usize, format: usize, args: LanglibArgs) -> usize {
    let argp = core::ptr::addr_of!(args) as usize;
    let mut n = 0;
    while read_u8(format + n) == b' ' {
        write_u8(out + n, b' ');
        n += 1;
    }
    let (text, dest) = (format + n, out + n);
    // the entry the lookup fills: key, argument format, translation, the 10 piece numbers
    let mut entry = [0usize; LANGLIB_ENTRY_SIZE / 4];
    let e = entry.as_mut_ptr() as usize;
    let language = read_i32(G_LANGLIB_LANGUAGE);
    if language != -1 && language != 0 && langlib_lookup_translation(e, text, 0) != 0
        && read_u8(read_usize(e + LANGLIB_ENTRY_TRANSLATION)) != 0 {
        covered!("rx04_2 translated");
        langlib_write_translation(dest, text, argp, e);
    } else {
        covered!("rx04_2 english");
        langlib_write_english(dest, text, argp);
    }
    for slot in [LANGLIB_ENTRY_KEY, LANGLIB_ENTRY_ARG_FORMAT, LANGLIB_ENTRY_TRANSLATION] {
        if read_usize(e + slot) != 0 {
            exe::crt_operator_delete(read_usize(e + slot));
        }
    }
    dest
}

/// Side by side: the copy first, into a buffer of its own (an argument may be the caller's output buffer), then the
/// original into the caller's; the texts, the returned position (from the start of each buffer) and the line, pieces
/// and marks each leaves must be equal.
pub(crate) unsafe extern "C" fn compare_langlib_sprintf(out: usize, format: usize, args: LanglibArgs) -> usize {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, LanglibArgs) -> usize>(IDX_LANGLIB_SPRINTF);
    let mut mine = vec![0u8; 0x2000];
    let m = mine.as_mut_ptr() as usize;
    let b = langlib_sprintf(m, format, args) - m;
    let state_rust = crate::comparison::MemorySnapshot::read(&LANGLIB_SPRINTF_STATE);
    let r = o(out, format, args);
    let a = r - out;
    let state_original = crate::comparison::MemorySnapshot::read(&LANGLIB_SPRINTF_STATE);
    let (ta, tb) = (langlib_text_of(out), langlib_text_of(m));
    SCOREBOARD.record(a == b && ta == tb && state_original == state_rust, || format!("langlib_sprintf({:?}, language {}): original {:?} rust {:?}{}",
        String::from_utf8_lossy(&langlib_text_of(format)), read_i32(G_LANGLIB_LANGUAGE), String::from_utf8_lossy(&ta), String::from_utf8_lossy(&tb),
        if state_original == state_rust { "" } else { " (line, pieces or marks differ)" }));
    r
}

/// The translation: the gender pairs from the caller's first arguments (`langlib_read_genders`), the argument
/// pieces (`langlib_split_pieces`), then the translated template (`langlib_expand_template`).
pub(crate) unsafe fn langlib_write_translation(dest: usize, text: usize, argp: usize, e: usize) {
    let mark_only = read_u32(G_LANGLIB_MARK_ONLY) != 0;
    // two gender bytes per argument piece, 0xff 0xff for "none"
    let mut genders = [0xffu8; 0x14];
    let g = genders.as_mut_ptr() as usize;
    let rest = langlib_read_genders(text, argp, mark_only, g);
    langlib_split_pieces(read_usize(e + LANGLIB_ENTRY_ARG_FORMAT), rest, mark_only);
    langlib_expand_template(dest, read_usize(e + LANGLIB_ENTRY_TRANSLATION), e + LANGLIB_ENTRY_ORDER, g);
}

/// The English text: the format cleaned into `G_LANGLIB_LINE` (`langlib_clean_format`: the translators' notes, "{}"
/// and "[]" out, one argument skipped per "{" or "["), then vsprintf into the output with the arguments after the
/// genders. With `mark_only` nothing is written. When the result has a "{" or "[" (in the format or in an argument)
/// and is under 0x3e8 bytes, the marks are applied (`langlib_apply_marks`).
pub(crate) unsafe fn langlib_write_english(dest: usize, text: usize, argp: usize) {
    let mark_only = read_u32(G_LANGLIB_MARK_ONLY) != 0;
    let args = langlib_clean_format(text, if mark_only { 0 } else { argp }, mark_only);
    if mark_only {
        return;
    }
    crt_vsprintf(dest, G_LANGLIB_LINE, args);
    if exe::crt_strstr(dest, LANGLIB_OPEN_BRACE) == 0 && exe::crt_strstr(dest, LANGLIB_OPEN_BRACKET) == 0 {
        return;
    }
    if c_string_len(dest) >= 0x3e8 {
        return;
    }
    covered!("rx04_2 english with marks");
    langlib_apply_marks(dest);
}

/// The C string at `a` (up to 0x2000 bytes), for the comparers.
pub(crate) unsafe fn langlib_text_of(a: usize) -> Vec<u8> {
    let n = (0..0x2000).find(|&k| read_u8(a + k) == 0).unwrap_or(0x2000);
    core::slice::from_raw_parts(a as *const u8, n).to_vec()
}

/// The C runtime's vsprintf.
pub(crate) unsafe fn crt_vsprintf(out: usize, format: usize, args: usize) -> i32 {
    let f: unsafe extern "C" fn(usize, usize, usize) -> i32 = core::mem::transmute(FN_CRT_VSPRINTF);
    f(out, format, args)
}

/// The gender bytes of the English text's marks: each "<" opens the next pair; each "{" or "[" takes the next
/// argument's low byte (0 with `mark_only`, which reads no argument) into the first byte of the current pair, or into
/// the second byte of the previous pair when it comes right after a ">" (and a "<" was seen). Returns where the
/// vsprintf arguments start.
pub(crate) unsafe fn langlib_read_genders(text: usize, argp: usize, mark_only: bool, genders: usize) -> usize {
    let (mut pair, mut opens, mut p) = (0usize, 0, argp);
    let mut j = 0;
    while read_u8(text + j) != 0 {
        let c = read_u8(text + j);
        if c == b'<' {
            opens += 1;
            pair += 2;
        } else if c == b'{' || c == b'[' {
            let slot = if j > 0 && read_u8(text + j - 1) == b'>' && opens > 0 { pair - 1 } else { pair };
            let v = if mark_only {
                0
            } else {
                p += 4;
                read_u8(p - 4)
            };
            write_u8(genders + slot, v);
        }
        j += 1;
    }
    p
}

/// The argument pieces: vsprintf of the entry's argument format into `G_LANGLIB_LINE` (with `mark_only`, ten " ~"
/// instead), then the line cut at each "~", the pieces' starts in `G_LANGLIB_PIECES`.
pub(crate) unsafe fn langlib_split_pieces(arg_format: usize, args: usize, mark_only: bool) {
    if mark_only {
        for k in 0..10 {
            write_u8(G_LANGLIB_LINE + 2 * k, b' ');
            write_u8(G_LANGLIB_LINE + 2 * k + 1, b'~');
        }
        write_u8(G_LANGLIB_LINE + 20, 0);
    } else {
        crt_vsprintf(G_LANGLIB_LINE, arg_format, args);
    }
    write_usize(G_LANGLIB_PIECES, G_LANGLIB_LINE);
    if read_u8(G_LANGLIB_LINE) == 0 {
        return;
    }
    let (mut p, mut slot) = (G_LANGLIB_LINE, G_LANGLIB_PIECES + 4);
    loop {
        if read_u8(p) == b'~' {
            write_u8(p, 0);
            write_usize(slot, p + 1);
            slot += 4;
        }
        p += 1;
        if read_u8(p) == 0 {
            break;
        }
    }
}

/// Writes the translated template: each 0x08 is the piece its number (the entry's next number) names. A piece whose
/// gender pair is 0xff 0xff goes as it is; otherwise through `langlib_apply_grammar_modifier` with the mark before
/// it ("{upper}" before the 0x08, kept until the next space, `G_LANGLIB_MODIFIER_BEFORE`), the mark right after it
/// ("\b{s}", `G_LANGLIB_MODIFIER_AFTER`) and its two gender bytes. "%%" becomes "%".
/// Repaired: a mark without its "}" (`langlib_copy_mark`; "{{lower}}" is one mark); a number that is no piece (the Portuguese "Players on loan to other ... clubs cannot be recalled" of the
/// 9,841-text language.ldb has -1), with which the original closes the game: the piece of the mark's own place.
pub(crate) unsafe fn langlib_expand_template(dest: usize, t: usize, order: usize, genders: usize) {
    write_u8(G_LANGLIB_MODIFIER_BEFORE, 0);
    let mut len = 0;
    if read_u8(t) != 0 {
        let numbers = order;
        let (mut order, mut prev, mut i) = (order, b' ', 0usize);
        loop {
            if read_u8(t + i) == b' ' {
                write_u8(G_LANGLIB_MODIFIER_BEFORE, 0);
            }
            let first = i;
            while read_u8(t + i) == b'{' {
                i = langlib_copy_mark(t, i + 1, G_LANGLIB_MODIFIER_BEFORE) + 1;
            }
            if i > first && read_u8(t + i) == b'}' {
                i += 1; // the second brace of "{{lower}}"
            }
            if read_u8(t + i) == 8 {
                let mut k = read_i32(order) as isize;
                if !(0..10).contains(&k) {
                    let place = ((order - numbers) / 4).min(9) as isize;
                    fixed!("0x66f6ed", "the mark {} of a translation asks for the piece {}: the piece of its place", place, k);
                    k = place;
                }
                let (g0, g1) = (read_u8((genders as isize + 2 * k) as usize), read_u8((genders as isize + 2 * k + 1) as usize));
                let piece = read_usize((G_LANGLIB_PIECES as isize + 4 * k) as usize);
                let s = if g0 == 0xff && g1 == 0xff {
                    piece
                } else {
                    covered!("rx04_2 piece through the grammar");
                    write_u8(G_LANGLIB_MODIFIER_AFTER, 0);
                    if read_u8(t + i + 1) == b'{' {
                        i = langlib_copy_mark(t, i + 2, G_LANGLIB_MODIFIER_AFTER);
                    }
                    exe::langlib_apply_grammar_modifier(piece, G_LANGLIB_MODIFIER_BEFORE as *const u8, G_LANGLIB_MODIFIER_AFTER as *const u8,
                        g0 as u32, g1 as u32)
                };
                len = langlib_append(dest, len, s);
                order += 4;
                i += 1;
                if read_u8(t + i) == b' ' {
                    write_u8(G_LANGLIB_MODIFIER_BEFORE, 0);
                }
            }
            let c = read_u8(t + i);
            if c == 0 {
                break;
            }
            if c == b'%' && prev == b'%' {
                prev = b' ';
            } else {
                prev = c;
                write_u8(dest + len, c);
                len += 1;
            }
            i += 1;
            if read_u8(t + i) == 0 {
                break;
            }
        }
    }
    write_u8(dest + len, 0);
}

/// The format of an English text without the translators' notes and the empty marks (see `langlib_sprintf`), into
/// `G_LANGLIB_LINE`; every "{" or "[" skips one argument. Returns where the vsprintf arguments start.
pub(crate) unsafe fn langlib_clean_format(text: usize, mut args: usize, mark_only: bool) -> usize {
    let mut n = 0;
    let mut in_note = false;
    let mut j = 0usize;
    // a "{"/"[" consumes a gender argument; true when it or its closing partner is dropped
    let open_or_close_dropped = |j: usize, c: u8, args: &mut usize| -> bool {
        if c == b'{' || c == b'[' {
            if !mark_only {
                *args += 4;
            }
            let d = read_u8(text + j + 1);
            if d == b'}' || d == b']' {
                return true;
            }
        }
        if c == b'}' || c == b']' {
            if j == 0 {
                return true;
            }
            let d = read_u8(text + j - 1);
            if d == b'{' || d == b'[' {
                return true;
            }
        }
        false
    };
    if read_u8(text) != 0 {
        loop {
            'next: {
                let mut c = read_u8(text + j);
                if open_or_close_dropped(j, c, &mut args) {
                    break 'next;
                }
                if c == b'<' {
                    while c != 0 {
                        c = read_u8(text + j + 1);
                        j += 1;
                        if c == b'%' {
                            break;
                        }
                    }
                    in_note = true;
                }
                c = read_u8(text + j);
                if c == b' ' && in_note {
                    while c != 0 {
                        c = read_u8(text + j + 1);
                        j += 1;
                        if c == b'>' {
                            break;
                        }
                    }
                    c = read_u8(text + j + 1);
                    in_note = false;
                    j += 1;
                    if open_or_close_dropped(j, c, &mut args) {
                        break 'next;
                    }
                }
                write_u8(G_LANGLIB_LINE + n, c);
                n += 1;
                if read_u8(text + j) == 0 {
                    write_u8(G_LANGLIB_LINE + n, 0);
                    return args;
                }
            }
            j += 1;
            if read_u8(text + j) == 0 {
                break;
            }
        }
    }
    write_u8(G_LANGLIB_LINE + n, 0);
    args
}

/// Applies the marks of an English result through `langlib_apply_grammar_modifier` (genders 0x64 0x64, "none"),
/// rewriting the output from a copy of it. A mark touching the word before it ("word{s}") takes that word back from
/// the output, from two characters before its start (the character and the space before it, which the grammar
/// needs to contract articles), with the mark as the "after" mark. A mark at the start or after a space or line break
/// ("{upper}word", maybe "{upper}word{s}") takes the word after it, up to a space or mark, with the first mark as the
/// "before" mark and a following one as the "after" mark.
/// Repaired: a "[" or "{" with no "}" before the next one is a character ("Spartak [EST]", a folder "CM0102 [v13]"). The
/// original copies such a mark past the end of the text, over its own return address.
pub(crate) unsafe fn langlib_apply_marks(dest: usize) {
    let mut f = LanglibMarksFrame { after: [0; 0x64], word: [0; 0x64], before: [0; 0x64], text: [0; 0x3e8] };
    let (after, word, before, l) = (f.after.as_mut_ptr() as usize, f.word.as_mut_ptr() as usize, f.before.as_mut_ptr() as usize,
        f.text.as_mut_ptr() as usize);
    copy_c_string(l, dest);
    let closed = |mut k: usize| loop {
        k += 1;
        match read_u8(l + k) {
            b'}' => break true,
            b'{' | b'[' | 0 => break false,
            _ => {}
        }
    };
    let (mut i, mut out) = (0usize, 0usize);
    while read_u8(l + i) != 0 {
        let c = read_u8(l + i);
        if (c != b'{' && c != b'[') || !closed(i) {
            write_u8(dest + out, c);
            out += 1;
            i += 1;
            continue;
        }
        write_u8(before, 0);
        write_u8(after, 0);
        let p = if i != 0 { read_u8(l + i - 1) } else { b' ' };
        if p != b' ' && p != b'\n' {
            covered!("rx04_2 mark after a word");
            let mark = l + i;
            let mut k = i + 1;
            i = langlib_copy_closed_mark(l, k, after) + 1;
            while k != 0 && out != 0 {
                let a = read_u8(l + k);
                if a == b' ' || a == b'\n' {
                    break;
                }
                k -= 1;
                out -= 1;
            }
            // the word from l[k - 1] up to the mark (l[-1] is the last byte of `before`)
            let mut n = 0;
            for q in l + k - 1..mark {
                write_u8(word + n, read_u8(q));
                n += 1;
            }
            write_u8(word + n, 0);
        } else {
            covered!("rx04_2 mark before a word");
            i = langlib_copy_closed_mark(l, i + 1, before) + 1;
            let mut n = 0;
            let mut a = read_u8(l + i);
            while a != 0 && a != b' ' && a != b'{' && a != b'[' {
                i += 1;
                write_u8(word + n, a);
                n += 1;
                a = read_u8(l + i);
            }
            write_u8(word + n, 0);
            if (a == b'{' || a == b'[') && closed(i) {
                i = langlib_copy_closed_mark(l, i + 1, after) + 1;
            }
        }
        let s = exe::langlib_apply_grammar_modifier(word, before as *const u8, after as *const u8, LANGLIB_NO_GENDER, LANGLIB_NO_GENDER);
        out = langlib_append(dest, out, s);
    }
    write_u8(dest + out, 0);
}

/// Copies the C string at `s` to `dest + len`; returns the new length.
pub(crate) unsafe fn langlib_append(dest: usize, mut len: usize, s: usize) -> usize {
    if s == 0 {
        return len; // the grammar's answer to a text it rejects (the possessive of an empty name): the original faults here
    }
    let mut q = s;
    while read_u8(q) != 0 {
        write_u8(dest + len, read_u8(q));
        len += 1;
        q += 1;
    }
    len
}

/// Copies the mark that starts at `t + i` (its first character) into `to` up to the "}", and terminates it; returns the
/// position of the "}". A brace never closed is no mark (ten translations of language.ldb have one: the original scans
/// past the end of the text, or swallows what is between it and the next mark): nothing, and the brace's own position.
pub(crate) unsafe fn langlib_copy_mark(t: usize, mut i: usize, to: usize) -> usize {
    let mut c = 0;
    let mut e = i;
    while !matches!(read_u8(t + e), b'}' | b'{' | 0) {
        e += 1;
    }
    if read_u8(t + e) != b'}' {
        write_u8(to, 0);
        return i - 1;
    }
    let mut al = read_u8(t + i);
    while al != b'}' && al != 0 {
        write_u8(to + c, al);
        al = read_u8(t + i + 1);
        c += 1;
        i += 1;
    }
    write_u8(to + c, 0);
    i
}

/// Copies the mark that starts at `t + i` into `to` up to its "}" (no stop at the end of the text, as in the
/// original) and terminates it; returns the position of the "}".
pub(crate) unsafe fn langlib_copy_closed_mark(t: usize, mut i: usize, to: usize) -> usize {
    let mut c = 0;
    let mut al = read_u8(t + i);
    while al != b'}' {
        write_u8(to + c, al);
        al = read_u8(t + i + 1);
        c += 1;
        i += 1;
    }
    write_u8(to + c, 0);
    i
}

/// The arguments of `langlib_sprintf` after the format (cdecl, variadic: every argument one dword). Passed by value,
/// the record is the caller's argument area itself (as `GuiTextAreaArgs`), so its address is the original's va_list.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct LanglibArgs {
    pub(crate) words: [u32; LANGLIB_ARG_WORDS],
}

/// The C runtime's vsprintf (cdecl): the output, the format and the argument list.
pub(crate) const FN_CRT_VSPRINTF: usize = 0x9470ce;

/// "{" and "[" (the marks the second pass looks for in an English text).
pub(crate) const LANGLIB_OPEN_BRACE: usize = 0x9ed914;

pub(crate) const LANGLIB_OPEN_BRACKET: usize = 0x9ed910;

/// The gender byte of the grammar marks of an English text ("none").
pub(crate) const LANGLIB_NO_GENDER: u32 = 0x64;

/// The locals of the marks pass, in the original's stack order (a mark at the start of the text reads the byte
/// before the text, the last of `before`).
#[repr(C)]
pub(crate) struct LanglibMarksFrame {
    pub(crate) after: [u8; 0x64],
    pub(crate) word: [u8; 0x64],
    pub(crate) before: [u8; 0x64],
    pub(crate) text: [u8; 0x3e8],
}

/// The globals `langlib_sprintf` writes besides the output: the line and its pieces, the two marks.
pub(crate) const LANGLIB_SPRINTF_STATE: [(usize, usize); 4] = [(G_LANGLIB_PIECES, 0x28), (G_LANGLIB_LINE, 0x828), (G_LANGLIB_MODIFIER_BEFORE, 0x828),
    (G_LANGLIB_MODIFIER_AFTER, 0x100)];

/// The most argument dwords a caller passes `langlib_sprintf` after the format (0x748782 and others: add esp, 0x68,
/// so 26 dwords with the output and the format).
pub(crate) const LANGLIB_ARG_WORDS: usize = 24;
