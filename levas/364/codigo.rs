// rx04_1: the language library's state (Langlib.cpp) and the lookup of a translation.

/// The current game language (Langlib.cpp, i32): -1 before `langlib_setup` and after `langlib_shutdown`, 0 English
/// (no table), otherwise the language id of language.ldb (2 French, 3 German, 4 Italian, 9 Portuguese...).
pub(crate) const G_LANGLIB_LANGUAGE: usize = 0x9eb2dc;
/// `langlib_setup`'s flag (u32): 1 loads the whole language into the table, 0 makes every lookup read the file.
pub(crate) const G_LANGLIB_LOAD_IN_MEMORY: usize = 0xb647b0;
/// The number of texts in language.ldb (u32), one table entry each.
pub(crate) const G_LANGLIB_ENTRY_COUNT: usize = 0xb647b4;
/// The ids of the languages language.ldb has (i32 each), `G_LANGLIB_AVAILABLE_COUNT` of them.
pub(crate) const G_LANGLIB_AVAILABLE: usize = 0xb64764;
pub(crate) const G_LANGLIB_AVAILABLE_COUNT: usize = 0xb66170;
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
/// Debug flag (u32): when set, `langlib_sprintf` puts "~" marks instead of the arguments [inference: never set].
pub(crate) const G_LANGLIB_MARK_ONLY: usize = 0xb679f4;
/// The scratch line (0x828 bytes): a record read from language.ldb, the argument pieces of `langlib_sprintf`.
pub(crate) const G_LANGLIB_LINE: usize = 0xb6619c;
/// The 10 pointers to the argument pieces in `G_LANGLIB_LINE` (split at the "~").
pub(crate) const G_LANGLIB_PIECES: usize = 0xb66174;
/// The grammar mark before an argument ("{upper}"), kept until the next space.
pub(crate) const G_LANGLIB_MODIFIER_BEFORE: usize = 0xb669c4;
/// The grammar mark after an argument ("\b{s}").
pub(crate) const G_LANGLIB_MODIFIER_AFTER: usize = 0xb671ec;
/// "E:\dev\CM3\cm3 00-01\si\code\Langlib.cpp" (the error boxes).
pub(crate) const LANGLIB_CPP: usize = 0x9ed840;
/// "rb".
pub(crate) const LANGLIB_READ_MODE: usize = 0x98f928;
/// "Unable to open database file".
pub(crate) const LANGLIB_UNABLE_TO_OPEN: usize = 0x9ed8dc;

/// One text of the language table (0x34 bytes): the English key (no spaces, braces or "\n" escapes), the argument
/// format (the vsprintf format that splits the arguments into pieces, "~" between them), the translation (the pieces
/// are the 0x08 bytes) and the piece number of each 0x08, in order (10 i32).
pub(crate) const LANGLIB_ENTRY_SIZE: usize = 0x34;
pub(crate) const LANGLIB_ENTRY_KEY: usize = 0;
pub(crate) const LANGLIB_ENTRY_ARG_FORMAT: usize = 4;
pub(crate) const LANGLIB_ENTRY_TRANSLATION: usize = 8;
pub(crate) const LANGLIB_ENTRY_ORDER: usize = 0xc;
/// The size of a text and of a translation in a language.ldb record.
pub(crate) const LANGLIB_RECORD_TEXT: u32 = 0x800;
/// The size of the argument format in a language.ldb record.
pub(crate) const LANGLIB_RECORD_ARG_FORMAT: u32 = 0x1e;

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

/// Reads `n` bytes of language.ldb into the scratch line.
pub(crate) unsafe fn langlib_read_line(file: usize, n: u32) {
    exe::crt_fread(G_LANGLIB_LINE, 1, n, file);
}

/// Skips the record of one other language: its translation and its 10 piece numbers.
pub(crate) unsafe fn langlib_skip_language(file: usize) {
    langlib_read_line(file, LANGLIB_RECORD_TEXT);
    exe::crt_fread(G_LANGLIB_LINE, 4, 10, file);
}

/// The error box of Langlib.cpp `row` and the message kept as the last error.
pub(crate) unsafe fn langlib_fail(row: u32, message: usize) {
    show_error_box(LANGLIB_CPP, row);
    copy_c_string(G_LANGLIB_LAST_ERROR, message);
}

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

compare_order!(compare_langlib_compare_string_ptrs, langlib_compare_string_ptrs, IDX_LANGLIB_COMPARE_STRING_PTRS);

/// The key of a text as the table keeps it: without the braces and the spaces, the "\n" escape as a line break and
/// the '\"' escape as a quote (other backslashes stay).
unsafe fn langlib_normalise_key(text: usize, key: usize) {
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

/// The binary search of the table: the key goes in a search entry of its own (its second string, which is what the
/// search compares through), found entries are copied.
unsafe fn langlib_lookup_in_table(entry: usize, key: usize, index: usize) -> u32 {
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

/// Copies a table entry: its three strings (each replaced in `entry`) and its 10 piece numbers.
pub(crate) unsafe fn langlib_copy_entry(entry: usize, from: usize) {
    for slot in [LANGLIB_ENTRY_KEY, LANGLIB_ENTRY_ARG_FORMAT, LANGLIB_ENTRY_TRANSLATION] {
        langlib_replace_string(entry + slot, read_usize(from + slot));
    }
    for k in 0..10 {
        write_u32(entry + LANGLIB_ENTRY_ORDER + 4 * k, read_u32(from + LANGLIB_ENTRY_ORDER + 4 * k));
    }
}

/// The search in language.ldb, record by record (see `langlib_lookup_translation`).
unsafe fn langlib_lookup_in_file(entry: usize, key: usize) -> u32 {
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

/// The three strings and the 10 numbers of an entry, for the comparers.
pub(crate) unsafe fn langlib_entry_contents(e: usize) -> (Vec<Vec<u8>>, Vec<u32>) {
    let s = [LANGLIB_ENTRY_KEY, LANGLIB_ENTRY_ARG_FORMAT, LANGLIB_ENTRY_TRANSLATION].iter()
        .map(|&o| { let p = read_usize(e + o); if p == 0 { Vec::new() } else { c_string_bytes(p) } }).collect();
    (s, (0..10).map(|k| read_u32(e + LANGLIB_ENTRY_ORDER + 4 * k)).collect())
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

/// `langlib_compare_string_ptrs` (0x682060), the order of the language table, given to the C runtime by address.
pub(crate) const LANGLIB_KEY_ORDER: usize = 0x682060;

// rx04_5: the Norwegian and German forms of the player type words (Langlib.cpp, used by the grammar modifier).

/// The Norwegian player type words: rows of four strings (the base form, then forms 1, 2 and 3), ended by a row whose
/// base form is empty.
pub(crate) const LANGLIB_NORWEGIAN_PLAYER_TYPES: usize = 0x9eb328;
/// The German player type words, as `LANGLIB_NORWEGIAN_PLAYER_TYPES`.
pub(crate) const LANGLIB_GERMAN_PLAYER_TYPES: usize = 0x9eb7ac;
/// The size of one row of a player type table.
const LANGLIB_PLAYER_TYPE_ROW: usize = 0x10;

/// Finds `text` among the base forms of a player type table and overwrites it with its form `form` (1 to 3); any
/// other form, or a word not in the table, leaves the text as it is.
unsafe fn langlib_inflect_player_type(table: usize, text: usize, form: u8) {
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

/// Side by side: the copy on a copy of the text (0x100 bytes, more than the longest form), the original on the
/// caller's; the texts must be equal.
unsafe fn compare_inflect(o: unsafe extern "C" fn(usize, u32), copy: unsafe extern "C" fn(usize, u32), what: &str, text: usize, form: u32) {
    let mut mine = [0u8; 0x100];
    let before = c_string_bytes(text);
    mine[..before.len().min(0xff)].copy_from_slice(&before[..before.len().min(0xff)]);
    copy(mine.as_mut_ptr() as usize, form);
    o(text, form);
    let (ta, tb) = (c_string_bytes(text), c_string_bytes(mine.as_ptr() as usize));
    SCOREBOARD.record(ta == tb, || format!("{}({:?}, {}): original {:?} rust {:?}", what, String::from_utf8_lossy(&before), form as u8,
        String::from_utf8_lossy(&ta), String::from_utf8_lossy(&tb)));
}

pub(crate) unsafe extern "C" fn compare_langlib_inflect_norwegian_player_type(text: usize, form: u32) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32)>(IDX_LANGLIB_INFLECT_NORWEGIAN_PLAYER_TYPE);
    compare_inflect(o, langlib_inflect_norwegian_player_type, "langlib_inflect_norwegian_player_type", text, form);
}

pub(crate) unsafe extern "C" fn compare_langlib_inflect_german_player_type(text: usize, form: u32) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32)>(IDX_LANGLIB_INFLECT_GERMAN_PLAYER_TYPE);
    compare_inflect(o, langlib_inflect_german_player_type, "langlib_inflect_german_player_type", text, form);
}

// r7_01_1: the grammar modifier (Langlib.cpp): the entry, the rules of the ten languages (English, French, German,
// Italian, Spanish, Danish, Dutch, Norwegian, Portuguese, Swedish) and the languages without rules.

/// The grammar modifier's output (0x800 bytes): zeroed on entry, returned by every call that ends normally.
pub(crate) const G_LANGLIB_GRAMMAR_OUT: usize = 0xb64804;

/// The gender byte that means "none" (the English second pass of `langlib_sprintf`, the competition names).
const GRAMMAR_GENDER_NONE: i8 = 100;

/// The marks shared by the languages (strings of the exe, compared with strcmp).
const GRAMMAR_MARK_UPPER: usize = 0x9f15ec; // "upper"
const GRAMMAR_MARK_LOWER: usize = 0x9f15c0; // "lower"
const GRAMMAR_MARK_S: usize = 0x99c368; // "s"
/// " ": the article or ending of a gender the rules do not know.
const GRAMMAR_SPACE: usize = 0x9f1308;

/// The English marks and their texts.
const ENGLISH_MARK_S_UPPER: usize = 0x9f15e8; // "S"
const ENGLISH_MARK_AN: usize = 0x9f15dc; // "an"
const ENGLISH_MARK_AN_UPPER: usize = 0x9f15d0; // "An"
const ENGLISH_APOSTROPHE: usize = 0x9f15e0; // "'"
const ENGLISH_APOSTROPHE_S: usize = 0x9f15e4; // "'s"
const ENGLISH_AN: usize = 0x9f15d8; // "an "
const ENGLISH_A: usize = 0x9f15d4; // "a "
const ENGLISH_AN_UPPER: usize = 0x9f15cc; // "An "
const ENGLISH_A_UPPER: usize = 0x9f15c8; // "A "

/// One rule of a language with forms by gender byte: the marks that select it and the text for each gender byte, the
/// gender byte being the index; a gender byte past the end, or negative, gives " ".
struct GrammarRule {
    marks: &'static [usize],
    forms: &'static [usize],
}

/// The first rule of `rules` that `mark` selects.
unsafe fn grammar_rule(rules: &'static [GrammarRule], mark: usize) -> Option<&'static GrammarRule> {
    rules.iter().find(|r| r.marks.iter().any(|&m| c_string_bytes_eq(mark, m)))
}

/// The form for a gender byte: `forms` are indexed by it, anything past them (or negative) gives " ".
unsafe fn grammar_form(forms: &[usize], gender: i8) -> Vec<u8> {
    match usize::try_from(gender).ok().and_then(|g| forms.get(g)) {
        Some(&form) => grammar_string(form),
        None => grammar_string(GRAMMAR_SPACE),
    }
}

/// A C string of any length, without its terminator.
unsafe fn grammar_string(s: usize) -> Vec<u8> {
    core::slice::from_raw_parts(s as *const u8, c_string_len(s)).to_vec()
}

/// The first letter of the text in upper case.
unsafe fn grammar_upper_first(text: &mut [u8]) {
    if let Some(c) = text.first_mut() {
        *c = exe::at_9471cd(*c as i8 as i32) as u8;
    }
}

/// The whole text in lower case.
unsafe fn grammar_lower_all(text: &mut [u8]) {
    text.iter_mut().for_each(|c| *c = exe::at_9465fc(*c as i8 as i32) as u8);
}

// ---- Portuguese

/// The Portuguese marks before the text: the article or preposition goes before it. A gender byte out of 0..4 gives
/// " ", except for "do"/"di" with `GRAMMAR_GENDER_NONE`, which gives nothing (`PORTUGUESE_OF`).
const PORTUGUESE_BEFORE: [GrammarRule; 12] = [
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

/// "do" and "di": the rule where `GRAMMAR_GENDER_NONE` gives no preposition.
const PORTUGUESE_OF: [usize; 2] = [0x9eedc0, 0x9eedbc];

/// The Portuguese marks after the text: the participle goes after it, agreeing with the gender (4 as 0); a gender
/// byte out of 0..4 gives " ".
const PORTUGUESE_AFTER: [GrammarRule; 8] = [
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

// ---- French

/// The six forms of a verb that only agrees in number: the plural for gender 3, the singular otherwise.
const fn french_verb(singular: usize, plural: usize) -> [usize; 6] {
    [singular, singular, singular, plural, singular, singular]
}

/// The French marks before the text with a rule of their own.
const FRENCH_MARK_LA_POSITION_UPPER: usize = 0x9f14f0; // "La position"
const FRENCH_MARK_LA_POSITION: usize = 0x9f14dc; // "la position"
const FRENCH_MARK_DE_MONTH: usize = 0x9f14c8; // "de month"
const FRENCH_MARK_DE_LA: usize = 0x9f145c; // "de la"
const FRENCH_MARK_MATCH: usize = 0x9f149c; // "match de"
const FRENCH_MARKS_STADIUM: [usize; 2] = [0x9f1470, 0x9f1464]; // "STAD", "à Stadium"

/// The French texts of those rules.
const FRENCH_L_UPPER: usize = 0x9f14ec; // "L'"
const FRENCH_LE_UPPER: usize = 0x9f14e8; // "Le "
const FRENCH_L: usize = 0x9f14d8; // "l'"
const FRENCH_LE: usize = 0x9f14d4; // "le "
const FRENCH_D: usize = 0x9f14c4; // "d'"
const FRENCH_DE: usize = 0x9f14c0; // "de "
const FRENCH_MATCH_DE: usize = 0x9f1480; // "match de "
const FRENCH_MATCH: usize = 0x9f1478; // "match "
const FRENCH_AU: usize = 0x9f1424; // "au "
const FRENCH_A: usize = 0x9f1360; // "à "

/// "Amical", "amical": a text starting with one of them takes "match " (a friendly), not "match de ".
const FRENCH_FRIENDLY: [usize; 2] = [0x9f1494, 0x9f148c];
/// "Stade", "Stadium", "Parc": a ground whose name starts with one of them takes "au ".
const FRENCH_GROUNDS: [usize; 3] = [0x9f1348, 0x9f1340, 0x9f1338];
/// A ground whose name starts with an article: the article and the format that replaces it ("les " -> "aux %s",
/// "Les " -> "Aux %s", "le " -> "au %s", "Le " -> "Au %s"), written over the whole text.
const FRENCH_GROUND_ARTICLES: [(usize, usize); 4] = [(0x9f1330, 0x9f1328), (0x9f14a8, 0x9f1320), (0x9f14d4, 0x9f1318), (0x9f14e8, 0x9f1310)];

/// The contraction after the tail: "de le ", "de Le " become "du "; "à le ", "à Le " become "au ".
const FRENCH_DE_LE: [usize; 2] = [0x9f157c, 0x9f1574]; // "de le ", "de Le "
const FRENCH_A_LE: [usize; 2] = [0x9f156c, 0x9f1564]; // "à le ", "à Le "

/// The French marks before the text whose article agrees with the first gender byte; out of 0..5 gives " ".
const FRENCH_BEFORE: [GrammarRule; 9] = [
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
    // "en": "en ", "en ", "aux ", "aux ", "en ", "en " (the masculine falls through "au " into "aux ")
    GrammarRule { marks: &[0x9f1558], forms: &[0x9f1548, 0x9f1548, 0x9f141c, 0x9f141c, 0x9f1548, 0x9f1548] },
    // "en Nation", "en nation": "à ", "en ", "aux ", "aux ", "en ", "en " (the same fall-through)
    GrammarRule { marks: &[0x9f1410, 0x9f1404], forms: &[0x9f1360, 0x9f1548, 0x9f141c, 0x9f141c, 0x9f1548, 0x9f1548] },
    // "FIXla": "en ", "la ", "le ", "les ", "l'", "l'"
    GrammarRule { marks: &[0x9f13fc], forms: &[0x9f1548, 0x9f130c, 0x9f14d4, 0x9f1330, 0x9f14d8, 0x9f14d8] },
    // "FIXen": "en ", "en ", "au ", "dans les ", "à l'", "à l'"
    GrammarRule { marks: &[0x9f13f4], forms: &[0x9f1548, 0x9f1548, 0x9f1424, 0x9f13e8, 0x9f1350, 0x9f1350] },
];

/// The French marks before the text whose form agrees with the SECOND gender byte (the team of a nation); out of 0..5
/// gives " ". Gender 0 tests the first letter for the elision, but the original then copies "équipe de " over it.
const FRENCH_BEFORE_BY_SECOND: [GrammarRule; 2] = [
    // "équipe de": "équipe de ", "équipe de ", "équipe du ", "équipe des ", "équipe d'", "équipe d'"
    GrammarRule { marks: &[0x9f13dc], forms: &[0x9f13c4, 0x9f13c4, 0x9f13b8, 0x9f13ac, 0x9f13d0, 0x9f13d0] },
    // "Equipe de": "Equipe de ", "Equipe de ", "Equipe du ", "Equipe des ", "Equipe d'", "Equipe d'"
    GrammarRule { marks: &[0x9f13a0], forms: &[0x9f1388, 0x9f1388, 0x9f137c, 0x9f1370, 0x9f1394, 0x9f1394] },
];

/// The French marks after the text: the verb or participle agrees with the second gender byte; out of 0..5 gives " ".
const FRENCH_AFTER: [GrammarRule; 32] = [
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

// ---- Italian and Spanish

/// "partita (ban)": the Italian mark after with no range check, " partita" for a gender byte up to 1 (negative
/// included) and " partite" above.
const ITALIAN_MARK_MATCH_BAN: usize = 0x9f09b4; // "partita (ban)"
const ITALIAN_MATCH: usize = 0x9f09d0; // " partita"
const ITALIAN_MATCHES: usize = 0x9f09c4; // " partite"

/// A Spanish verb after the text: the mark, the singular (gender bytes 0, 1, 2 and 5) and the plural (3 and 4);
/// any other gender byte gives " ".
struct SpanishVerb {
    mark: usize,
    singular: usize,
    plural: usize,
}

/// "del" and "de la": the Spanish rule where `GRAMMAR_GENDER_NONE` gives no preposition (the original's index table at
/// 0x681374 sends 6..99 to " " and 100 to "").
const SPANISH_OF: [usize; 2] = [0x9eea28, 0x9f145c];


/// The Italian marks before the text: the article or preposition (or, for "Qualificata", the participle) for the
/// first gender byte, 0..8.
const ITALIAN_BEFORE: [GrammarRule; 11] = [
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
const ITALIAN_AFTER: [GrammarRule; 16] = [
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
const SPANISH_BEFORE: [GrammarRule; 7] = [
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
const SPANISH_AFTER_FIRST_RULES: [GrammarRule; 9] = [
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
const SPANISH_AFTER_FIRST_VERBS: [SpanishVerb; 97] = [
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
const SPANISH_AFTER_SECOND_RULES: [GrammarRule; 1] = [
    // "derrotado": " derrotado", " derrotado", " derrotada", " derrotados", " derrotadas", " derrotado"
    GrammarRule { marks: &[0x9eda4c], forms: &[0x9eda40, 0x9eda40, 0x9eda34, 0x9eda28, 0x9eda1c, 0x9eda40] },
];

/// The verbs of the second Spanish list after the text (from 0x9ed9cc up), tested after the first list.
const SPANISH_AFTER_SECOND_VERBS: [SpanishVerb; 20] = [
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

// ---- German

/// The German marks the code tests before the tables (strings of the exe).
const GERMAN_MARK_UPPER: usize = 0x9f081c; // "Upper"
const GERMAN_MARK_UPPER_POS: [usize; 3] = [0x9f0810, 0x9f0804, 0x9f07f8]; // "upper_pos1", "upper_pos2", "upper_pos3"
const GERMAN_MARK_POS: [usize; 3] = [0x9f07f0, 0x9f07e8, 0x9f07e0]; // "pos1", "pos2", "pos3"
/// "Ein": its form 4 (no article) also puts the first letter in upper case.
const GERMAN_MARK_EIN: usize = 0x9f05ac;
/// The room a player type word may grow by (the longest form is 37 bytes).
const GERMAN_PLAYER_TYPE_ROOM: usize = 0x40;

/// One German rule: the mark and the text for each gender byte, 0 masculine, 1 feminine, 2 neuter, 3 plural and 4
/// (the other plural, or no article); the original reads the byte signed, and anything out of 0..4 gives " ".
struct GermanRule {
    mark: usize,
    forms: [usize; 5],
}

impl GermanRule {
    /// A rule chosen by a switch on the gender byte (`movsx; cmp eax, 4; ja`): one text per value.
    const fn gender(mark: usize, forms: [usize; 5]) -> GermanRule {
        GermanRule { mark, forms }
    }
    /// A verb chosen by number (`test; jl; cmp 3; jle; cmp 4; jne`): the singular for 0..3, the plural for 4.
    const fn number(mark: usize, singular: usize, plural: usize) -> GermanRule {
        GermanRule { mark, forms: [singular, singular, singular, singular, plural] }
    }
}

/// A mark after that replaces the whole text by a competition word, by the gender byte 0..9 (national, international,
/// European, Asian, African, North American, South American, Oceanian, league, cup); out of 0..9 the text stays.
struct GermanScope {
    mark: usize,
    names: [usize; 10],
}

/// The German marks before the text, in the order the original tests them (after "upper", "Upper", "lower",
/// "upper_pos1".."upper_pos3" and "pos1".."pos3"): the article, preposition or verb goes before it, by the first gender
/// byte. "versuchte der" and "versuchte" are tested twice; the second test never matches.
const GERMAN_BEFORE: [GermanRule; 86] = [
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
/// The German marks after the text that replace it by a competition word (tested first after the text).
const GERMAN_SCOPES: [GermanScope; 5] = [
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
/// The German marks after the text, tested after `GERMAN_SCOPES`: the verb or ending goes after it, by the second gender
/// byte. "s" with `GRAMMAR_GENDER_NONE` is the possessive. A mark tested twice ("hatte"...) matches the first time only.
const GERMAN_AFTER: [GermanRule; 102] = [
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
const GERMAN_AFTER_LAST: [GermanRule; 36] = [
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

// ---- Danish, Norwegian and Swedish

/// The Danish mark after that adds an "e".
const DANISH_MARK_E: usize = 0x99c360; // "e"
/// The Danish club suffixes the possessive goes before (" 'B'", " U21 Tropp", " Under 21"...), ended by "*" (the
/// same strings as the Norwegian list, in a table of their own).
const DANISH_CLUB_SUFFIXES: usize = 0x9eb310;
/// The last letters after which the Danish possessive at the end of the text adds nothing: the sibilants and "c".
const DANISH_POSSESSIVE_FINAL_KEPT: &[u8] = b"CSXZcsxz";

/// "upper_the 1", "upper_the 2", "upper_the 3": the player type form 1, 2 or 3, with the first letter in upper case.
const GRAMMAR_MARK_UPPER_THE: [usize; 3] = [0x9f15a0, 0x9f1594, 0x9f1520];
/// "the 1", "the 2", "the 3": the player type form 1, 2 or 3.
const GRAMMAR_MARK_THE: [usize; 3] = [0x9f158c, 0x9f155c, 0x9f1518];
/// "FIFA", "UEFA", "CONCACAF": the texts "lower" leaves as they are in Swedish and Norwegian (the rules after the text
/// apply instead).
const GRAMMAR_LOWER_EXCEPTIONS: [usize; 3] = [0x9f15b8, 0x99c8fc, 0x9f15ac];
/// "*": the end of a club suffix list.
const GRAMMAR_LIST_END: usize = 0x989ad8;
/// The letters after which the possessive adds nothing (the index tables of the jumps at 0x670ddb, 0x670e28,
/// 0x67186e and 0x6718bb: "S", "X", "Z", "s", "x", "z").
const GRAMMAR_POSSESSIVE_SIBILANTS: &[u8] = b"SXZsxz";

/// The Swedish player type words: rows of three strings (the base form, form 1, form 2), ended by a row whose base form
/// is empty.
const SWEDISH_PLAYER_TYPES: usize = 0x9eb5bc;
/// The size of one row of `SWEDISH_PLAYER_TYPES`.
const SWEDISH_PLAYER_TYPE_ROW: usize = 0xc;
/// The Swedish club suffixes the possessive goes before (" B", " U-21 trupp", " Under 21"...), ended by "*".
const SWEDISH_CLUB_SUFFIXES: usize = 0x9eb2e0;
/// The Swedish marks after the text that are copied as the suffix: "en" and "a".
const SWEDISH_SUFFIX_MARKS: [usize; 2] = [0x9f1558, 0x99c35c];

/// The size of one row of `LANGLIB_NORWEGIAN_PLAYER_TYPES` (the base form, forms 1, 2 and 3).
const NORWEGIAN_PLAYER_TYPE_ROW: usize = 0x10;
/// The Norwegian club suffixes the possessive goes before (" 'B'", " U21 Tropp", " Under 21"...), ended by "*".
const NORWEGIAN_CLUB_SUFFIXES: usize = 0x9eb2f8;
/// "ens": the Norwegian mark after the text that gives the genitive of a cup.
const NORWEGIAN_MARK_ENS: usize = 0x9f1514;
/// " Cup", " cup": the endings that take "ens".
const NORWEGIAN_CUP_ENDINGS: [usize; 2] = [0x9f150c, 0x9f1504];
/// What "ens" appends (the original's format "%sens", 0x9f14fc).
const NORWEGIAN_ENS: &[u8] = b"ens";

/// One Norwegian article mark before the text: the article for the first gender byte 0 and for any other byte, and
/// whether the text goes to lower case.
struct NorwegianArticle {
    mark: usize,
    forms: [usize; 2],
    lower: bool,
}

const NORWEGIAN_ARTICLES: [NorwegianArticle; 4] = [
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
type GrammarModifierFn = unsafe extern "C" fn(usize, usize, usize, u32, u32) -> usize;

/// The Spanish verb whose mark is `mark`.
unsafe fn spanish_verb(verbs: &'static [SpanishVerb], mark: usize) -> Option<&'static SpanishVerb> {
    verbs.iter().find(|v| c_string_bytes_eq(mark, v.mark))
}

/// The form of a Spanish verb for a gender byte: 3 and 4 the plural, 0, 1, 2 and 5 the singular, anything else " ".
unsafe fn spanish_verb_form(verb: &SpanishVerb, gender: i8) -> Vec<u8> {
    grammar_string(match gender {
        3 | 4 => verb.plural,
        0..=5 => verb.singular,
        _ => GRAMMAR_SPACE,
    })
}

/// The first German rule of `rules` that `mark` selects.
unsafe fn german_rule(rules: &'static [GermanRule], mark: usize) -> Option<&'static GermanRule> {
    rules.iter().find(|r| c_string_bytes_eq(mark, r.mark))
}

/// Replaces a player type word of the text by its case form 1, 2 or 3 (`langlib_inflect_german_player_type`, on a
/// copy with room for the longer form, as the original's 0x800 buffer).
unsafe fn german_player_type(text: &mut Vec<u8>, form: u32) {
    let mut buffer = text.clone();
    buffer.resize(text.len() + GERMAN_PLAYER_TYPE_ROOM, 0);
    langlib_inflect_german_player_type(buffer.as_mut_ptr() as usize, form);
    *text = grammar_string(buffer.as_ptr() as usize);
}

/// Whether `text` starts with the exe string at `s` (the original's `strstr(text, s) == text`).
unsafe fn french_starts_with(text: &[u8], s: usize) -> bool {
    text.starts_with(&grammar_string(s))
}

/// The first place of the exe string at `s` in `out` (the original's strstr).
unsafe fn french_find(out: &[u8], s: usize) -> Option<usize> {
    let needle = grammar_string(s);
    out.windows(needle.len()).position(|w| w == needle.as_slice())
}

/// Replaces the text by its form `form` when it is one of the base forms of a player type table (rows of `row` bytes,
/// ended by an empty base form); any other text stays as it is. In place, this is what
/// `langlib_inflect_norwegian_player_type` (0x6820a0) does with the Norwegian table.
unsafe fn grammar_player_type_form(table: usize, row: usize, form: usize, text: &mut Vec<u8>) {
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
unsafe fn scandinavian_lower(text: &mut [u8]) -> bool {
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
unsafe fn scandinavian_possessive(suffixes: usize, final_kept: &[u8], after: usize, text: &mut Vec<u8>) -> bool {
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

/// The English rules: "upper" puts the first letter in upper case; the mark after "s" or "S" adds the possessive
/// ("'" after a final "s" or "S", otherwise "'s"); the mark before "an" or "An" gives the article by the first letter
/// ("an " or "An " before a vowel, otherwise "a " or "A "). Returns false (the caller returns null) for a possessive
/// of an empty text.
unsafe fn grammar_english(before: usize, after: usize, text: &mut Vec<u8>, prefix: &mut Vec<u8>, suffix: &mut Vec<u8>) -> bool {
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
unsafe fn grammar_portuguese(before: usize, after: usize, genders: (i8, i8), text: &mut [u8], prefix: &mut Vec<u8>, suffix: &mut Vec<u8>) {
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
unsafe fn grammar_french(before: usize, after: usize, genders: (i8, i8), text: &mut Vec<u8>, prefix: &mut Vec<u8>, suffix: &mut Vec<u8>) {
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
unsafe fn grammar_french_contraction(out: &mut Vec<u8>) {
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
unsafe fn grammar_italian(before: usize, after: usize, genders: (i8, i8), text: &mut [u8], prefix: &mut Vec<u8>, suffix: &mut Vec<u8>) {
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
unsafe fn grammar_spanish(before: usize, after: usize, genders: (i8, i8), text: &mut [u8], prefix: &mut Vec<u8>, suffix: &mut Vec<u8>) {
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
unsafe fn grammar_german(before: usize, after: usize, genders: (i8, i8), text: &mut Vec<u8>, prefix: &mut Vec<u8>, suffix: &mut Vec<u8>) -> bool {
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
unsafe fn grammar_dutch(after: usize, text: &[u8], suffix: &mut Vec<u8>) -> bool {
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
unsafe fn grammar_danish(before: usize, after: usize, text: &mut Vec<u8>, suffix: &mut Vec<u8>) -> bool {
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
unsafe fn grammar_swedish(before: usize, after: usize, text: &mut Vec<u8>, suffix: &mut Vec<u8>) -> bool {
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
unsafe fn grammar_norwegian(before: usize, after: usize, genders: (i8, i8), text: &mut Vec<u8>, prefix: &mut Vec<u8>) -> bool {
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

/// The grammar modifier writing to `out`: the prefix, the text and the suffix the rules of the language give, joined
/// (and, in French, contracted). Returns `out`, `STR_EMPTY` for a null text, or 0 when a possessive is asked of an
/// empty text (English, German, Danish, Dutch, Norwegian, Swedish).
unsafe fn grammar_modifier_into(out: usize, language: i32, text: usize, before: usize, after: usize, genders: (i8, i8)) -> usize {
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
/// A possessive of an empty text (English, German, Danish, Dutch, Norwegian, Swedish) returns null (`langlib_sprintf`
/// then faults).
///
/// Defects of the original: the null check comes after the text is copied, so a null text faults before it; the
/// Portuguese "deste" table is one gender late ("desta " for a masculine, "deste " only for the feminine plural and 4);
/// the French "en" with gender 2 falls through "au " into "aux " (and "en Nation" the same); the Danish, Norwegian and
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

/// Posts the news that a proposed loan was cancelled, with the reason, to the human clubs involved.
///
/// `post_loan_cancelled_news(offer, reason)`, from `handle_player_accepted_terms` (0x8c2180) when the squad is full or
/// the buyer nation's rule refuses the loan. The recipients: `exe::transfer_manager_collect_offer_news_recipients`
/// with 0xf, up to 30; with none, nothing. News 0xfb7: 0..3 the player (`target_staff_id()`), 4 the offer's
/// `buyer_club_id()`, 5 the club of his main contract (`news_contract_club_id`; none reads address 0, as the
/// original), 6 `reason` (signed word), 7 the id of the buyer's `.division()` or −1.
/// Original: `TRANSFER_MANAGER::post_loan_cancelled_news` (0x8e23d0, transfer_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn post_loan_cancelled_news(this: usize, offer: usize, reason: u32) {
    let offer = Offer(offer);
    let p = staff_records_staff_by_id(offer.target_staff_id());
    let buyer = friendly_club_by_id(offer.buyer_club_id());
    let mut clubs = [0usize; 30];
    let q = exe::transfer_manager_collect_offer_news_recipients(this, offer, 0xf, clubs.as_mut_ptr(), 0x1e) as i8;
    if q == 0 {
        return;
    }
    covered!("rx05_3 loan cancelled news");
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xfb7, 0);
    write_person_news_slots(n, 0, p);
    exe::newsitem_set_slot(n, 4, offer.buyer_club_id() as u32);
    exe::newsitem_set_slot(n, 5, news_contract_club_id(p));
    exe::newsitem_set_slot(n, 6, reason as i16 as i32 as u32);
    let division = buyer.division();
    exe::newsitem_set_slot(n, 7, if division.is_null() { u32::MAX } else { read_u32(division.addr()) });
    send_news_to_clubs(n, &clubs, q);
}

/// Comparer for `post_loan_cancelled_news`: the original only (the item goes to the managers' inboxes).
pub(crate) unsafe extern "thiscall" fn compare_post_loan_cancelled_news(this: usize, offer: usize, reason: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_POST_LOAN_CANCELLED_NEWS)(this, offer, reason) // simplification: original only
}

/// Posts the news that a transfer waits a few weeks for work permit decisions, to the human clubs involved.
///
/// `post_work_permit_delay_news(offer)`, from `advance_offer_to_club_approval` (0x8c2f50) before the offer waits for
/// the permits. The selling club is the club of the target's main contract (not of type 5, else none); the buyer the
/// offer's `buyer_club_id()`. The recipients: `exe::transfer_manager_collect_offer_news_recipients` with 0xf, up to
/// 30; with none, nothing. News 0xfb9: 0..3 the target, 4 the buyer's id, 5 the club of his main contract or −1
/// (`news_contract_club_id_or_none`), 6 whether the target needs a permit at the buyer
/// (`exe::transfer_manager_player_needs_work_permit` with 0), 7 how many exchange players (`exchange_players()`,
/// rewound) need one at the seller, and 8..11 the first of them, when there is one.
/// Original: `TRANSFER_MANAGER::post_work_permit_delay_news` (0x8e2a00, transfer_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn post_work_permit_delay_news(this: usize, offer: usize) {
    let offer = Offer(offer);
    let p = staff_records_staff_by_id(offer.target_staff_id());
    let seller = offer_contract_club(transfer_manager_main_contract_stored(p.addr()), true);
    let buyer = friendly_club_by_id(offer.buyer_club_id());
    let mut clubs = [0usize; 30];
    let q = exe::transfer_manager_collect_offer_news_recipients(this, offer, 0xf, clubs.as_mut_ptr(), 0x1e) as i8;
    if q == 0 {
        return;
    }
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xfb9, 0);
    write_person_news_slots(n, 0, p);
    exe::newsitem_set_slot(n, 4, read_u32(buyer.addr()));
    exe::newsitem_set_slot(n, 5, news_contract_club_id_or_none(p));
    exe::newsitem_set_slot(n, 6, exe::transfer_manager_player_needs_work_permit(this, p, buyer, 0));
    let mut count: i8 = 0;
    let mut first = Staff(0);
    let list = offer.exchange_players();
    if !list.is_null() {
        transfer_manager_llist_rewind(list);
        let mut x = exe::llist_get_next(list);
        while x != 0 {
            let e = staff_records_staff_by_id(read_usize(x));
            if exe::transfer_manager_player_needs_work_permit(this, e, seller, 0) != 0 {
                if first.is_null() {
                    first = e;
                }
                count += 1;
            }
            x = exe::llist_get_next(offer.exchange_players());
        }
    }
    exe::newsitem_set_slot(n, 7, count as i32 as u32);
    if !first.is_null() {
        covered!("rx05_3 exchange player needs a permit");
        write_person_news_slots(n, 8, first);
    }
    send_news_to_clubs(n, &clubs, q);
}

/// Comparer for `post_work_permit_delay_news`: the original only (the item goes to the managers' inboxes).
pub(crate) unsafe extern "thiscall" fn compare_post_work_permit_delay_news(this: usize, offer: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_POST_WORK_PERMIT_DELAY_NEWS)(this, offer) // simplification: original only
}

/// Posts the news that a player received a work permit for his move to a club, to the human clubs of the offer.
///
/// `post_work_permit_granted_news(person, club, offer)`, from `check_offer_work_permits` (0x8c7690) for the target
/// and for each exchange player. The recipients: `exe::transfer_manager_collect_offer_news_recipients` with 3, up to
/// 30; with none, nothing. News 0xfba: 0..3 the person, 4 the club's id, 5 the club of his main contract or −1
/// (`news_contract_club_id_or_none`).
/// Original: `TRANSFER_MANAGER::post_work_permit_granted_news` (0x8e3130, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn post_work_permit_granted_news(this: usize, person: usize, club: usize, offer: usize) {
    let mut clubs = [0usize; 30];
    let q = exe::transfer_manager_collect_offer_news_recipients(this, offer, 3, clubs.as_mut_ptr(), 0x1e) as i8;
    if q == 0 {
        return;
    }
    covered!("rx05_3 work permit granted news");
    let p = Staff(person);
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xfba, 0);
    write_person_news_slots(n, 0, p);
    exe::newsitem_set_slot(n, 4, read_u32(club));
    exe::newsitem_set_slot(n, 5, news_contract_club_id_or_none(p));
    send_news_to_clubs(n, &clubs, q);
}

/// Comparer for `post_work_permit_granted_news`: the original only (the item goes to the managers' inboxes).
pub(crate) unsafe extern "thiscall" fn compare_post_work_permit_granted_news(this: usize, person: usize, club: usize, offer: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize)>(IDX_POST_WORK_PERMIT_GRANTED_NEWS)(this, person, club, offer) // simplification: original only
}

/// Posts the news that an exchange player failed to get a work permit and left the offer, to the human buying and
/// selling clubs.
///
/// `post_exchange_player_permit_refused_news(offer, person, value)`, from `check_offer_work_permits` (0x8c7690). The
/// selling club is the club of the target's main contract (not of type 5, else none); the buyer the offer's
/// `buyer_club_id()`. Without a human manager at the buyer nor at the seller (`exe::news_club_has_human_manager`),
/// nothing. News 0xfbb: 0 the seller's id (none reads address 0, as the original), 1 the buyer's, 2..5 the target
/// (`target_staff_id()`), 6..9 the exchange player `person`, 10 `value`, 11 the offer's `fee()`; it goes to the buyer
/// and, when there is one, to the seller.
/// Original: `TRANSFER_MANAGER::post_exchange_player_permit_refused_news` (0x8e35a0, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn post_exchange_player_permit_refused_news(_this: usize, offer: usize, person: usize, value: u32) {
    let offer = Offer(offer);
    let p = staff_records_staff_by_id(offer.target_staff_id());
    let seller = offer_contract_club(transfer_manager_main_contract_stored(p.addr()), true);
    let buyer = friendly_club_by_id(offer.buyer_club_id());
    let news = read_usize(G_NEWS);
    if exe::news_club_has_human_manager(news, buyer) == 0 && (seller == 0 || exe::news_club_has_human_manager(read_usize(G_NEWS), seller) == 0) {
        return;
    }
    covered!("rx05_4 exchange player permit refused news");
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xfbb, 0);
    exe::newsitem_set_slot(n, 0, read_u32(seller));
    exe::newsitem_set_slot(n, 1, read_u32(buyer.addr()));
    write_person_news_slots(n, 2, p);
    write_person_news_slots(n, 6, Staff(person));
    exe::newsitem_set_slot(n, 10, value);
    exe::newsitem_set_slot(n, 11, offer.fee() as u32);
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, buyer);
    if seller != 0 {
        exe::news_send_to_club_manager(read_usize(G_NEWS), n, seller);
    }
}

/// Comparer for `post_exchange_player_permit_refused_news`: the original only (the item goes to the managers' inboxes).
pub(crate) unsafe extern "thiscall" fn compare_post_exchange_player_permit_refused_news(this: usize, offer: usize, person: usize, value: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32)>(IDX_POST_EXCHANGE_PLAYER_PERMIT_REFUSED_NEWS)(this, offer, person, value) // simplification: original only
}

/// Posts the news that a player's relegation or non-promotion release clause became active.
///
/// `post_release_clause_activated_news(person, competition, kind, contract)`, from the contract manager's clause
/// triggers (0x4cced0, with kind 3). Nothing without a person or a competition, without a main contract
/// (`transfer_manager_main_contract_stored`) or its club, for a retiring player (`exe::player_regen_get_retirement_status`
/// = 1) or one with a future transfer (`exe::transfer_manager_get_future_transfer` with 0). The recipients:
/// `exe::transfer_manager_collect_player_news_recipients` with 0xa, up to 20; with none, nothing. News 0xfbf: 0..3 the
/// person, 4 the id of his contract's club (any contract type; looked up again), 5 the competition's id, 6 `kind`
/// (signed byte), 7 the clause's `release_fee()` from `contract`.
/// Original: `TRANSFER_MANAGER::post_release_clause_activated_news` (0x8e3db0, transfer_manager.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn post_release_clause_activated_news(this: usize, person: usize, competition: usize, kind: u32, contract: usize) {
    if person == 0 || competition == 0 {
        return;
    }
    let p = Staff(person);
    let c = transfer_manager_main_contract_stored(person);
    if c.is_null() || friendly_club_by_id(c.club()).is_null() {
        return;
    }
    if exe::player_regen_get_retirement_status(read_usize(G_PLAYER_REGEN), p) == 1 {
        return;
    }
    if exe::transfer_manager_get_future_transfer(this, p, 0) != 0 {
        return;
    }
    let mut clubs = [0usize; 20];
    let q = exe::transfer_manager_collect_player_news_recipients(this, p, 0xa, clubs.as_mut_ptr(), 0x14) as i8;
    if q == 0 {
        return;
    }
    covered!("rx05_4 release clause news");
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xfbf, 0);
    write_person_news_slots(n, 0, p);
    exe::newsitem_set_slot(n, 4, read_u32(offer_contract_club(transfer_manager_main_contract_stored(person), false)));
    exe::newsitem_set_slot(n, 5, read_u32(competition));
    exe::newsitem_set_slot(n, 6, kind as i8 as i32 as u32);
    exe::newsitem_set_slot(n, 7, Contract(contract).release_fee() as u32);
    send_news_to_clubs(n, &clubs, q);
}

/// Comparer for `post_release_clause_activated_news`: the original only (the item goes to the managers' inboxes).
pub(crate) unsafe extern "thiscall" fn compare_post_release_clause_activated_news(this: usize, person: usize, competition: usize, kind: u32, contract: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, usize)>(IDX_POST_RELEASE_CLAUSE_ACTIVATED_NEWS)(this, person, competition, kind, contract) // simplification: original only
}

/// Posts the news that a contract offer is cancelled because the revised work permit was refused.
///
/// `post_contract_permit_refused_news(person, contract_offer)`, from `complete_accepted_contract_offer` (0x8c38b0).
/// News 0xbcc: 0..3 the person, 4 the offering club's id (`contract_offer`'s `.club()`). It goes to the club of the
/// person's main contract (any type; 0 without one) when the contract and its club exist; then, when that club is not
/// the offering one, to the same club again.
///
/// Defect of the original: the second delivery was meant for the offering club (it is tested against it), but it
/// sends to the person's own club again, so the offering club never gets the news and the player's club gets it
/// twice. The copy keeps it.
/// Original: `TRANSFER_MANAGER::post_contract_permit_refused_news` (0x8e4290, transfer_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn post_contract_permit_refused_news(_this: usize, person: usize, contract_offer: usize) {
    let p = Staff(person);
    let offer = Contract(contract_offer);
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xbcc, 0);
    write_person_news_slots(n, 0, p);
    exe::newsitem_set_slot(n, 4, offer.club() as u32);
    let has_club = || {
        let c = transfer_manager_main_contract_stored(person);
        !c.is_null() && !friendly_club_by_id(c.club()).is_null()
    };
    if has_club() {
        let club = offer_contract_club(transfer_manager_main_contract_stored(person), false);
        exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
    }
    if has_club() && read_u32(offer_contract_club(transfer_manager_main_contract_stored(person), false)) != offer.club() as u32 {
        covered!("rx05_4 contract permit refused news sent again");
        let club = offer_contract_club(transfer_manager_main_contract_stored(person), false);
        exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
    }
}

/// Comparer for `post_contract_permit_refused_news`: the original only (the item goes to the managers' inboxes).
pub(crate) unsafe extern "thiscall" fn compare_post_contract_permit_refused_news(this: usize, person: usize, contract_offer: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_POST_CONTRACT_PERMIT_REFUSED_NEWS)(this, person, contract_offer) // simplification: original only
}

/// The names of up to three exchange players of a news item, read from the slots after `first` (four slots each: id
/// and the three name ids), and the list text the transfer news templates take.
pub(crate) struct NewsPlayerList {
    /// How many players the news item names (its count slot; only the first three are read).
    pub(crate) count: i8,
    pub(crate) ids: [u32; 3],
    pub(crate) first_names: [u32; 3],
    pub(crate) second_names: [u32; 3],
    pub(crate) common_names: [u32; 3],
    pub(crate) names: [[u8; 0x12c]; 3],
    /// "A", "A and B", "A, B and C" or "<number> players" (0x190 bytes, empty without players).
    pub(crate) text: [u8; 0x190],
}

impl NewsPlayerList {
    /// Reads the players from the news item: `count` players from slot `first` on (mode 1 names) and the list text
    /// (one name copied, the two- and three-name templates 0xa91c40 and 0xa91bc0, or the number in words
    /// (`exe::utils_number_to_words`) in 0xa91ba0 for more than three).
    pub(crate) unsafe fn read(news: usize, first: u32, count: i8) -> NewsPlayerList {
        let mut l = NewsPlayerList {
            count,
            ids: [0; 3],
            first_names: [0; 3],
            second_names: [0; 3],
            common_names: [0; 3],
            names: [[0; 0x12c]; 3],
            text: [0; 0x190],
        };
        l.text[0] = read_u8(0xad9c64); // the original starts the list text with the empty string's byte
        if count <= 0 {
            // a negative count (over 127 players in the signed byte) leaves at once in the original too (signed
            // compare); `min(count, 3) as usize` would otherwise run away
            return l;
        }
        let mut slot = first;
        for k in 0..core::cmp::min(count, 3) as usize {
            l.ids[k] = exe::newsitem_get_slot(news, slot);
            l.first_names[k] = exe::newsitem_get_slot(news, slot + 1);
            l.second_names[k] = exe::newsitem_get_slot(news, slot + 2);
            l.common_names[k] = exe::newsitem_get_slot(news, slot + 3);
            slot += 4;
            news_text_person_name(l.first_names[k], l.second_names[k], l.common_names[k], &mut l.names[k], 1, l.ids[k]);
        }
        let fmt = news_text_format();
        let text = l.text.as_mut_ptr() as usize;
        let name = |k: usize| l.names[k].as_ptr() as usize;
        match count {
            1 => {
                let n = l.names[0].iter().position(|&b| b == 0).unwrap_or(0x12b);
                l.text[..=n].copy_from_slice(&l.names[0][..=n]);
            }
            2 => {
                fmt(text, 0xa91c40, name(0), name(1)); // "<name 1> and <name 2>"
            }
            3 => {
                fmt(text, 0xa91bc0, name(0), name(1), name(2)); // "<name 1>, <name 2> and <name 3>"
            }
            _ => {
                let mut words = [0u8; 0x34];
                exe::utils_number_to_words(count as i32, words.as_mut_ptr(), 0x32, 1);
                fmt(text, 0xa91ba0, words.as_ptr() as usize); // "<number> players"
            }
        }
        l
    }

    /// Links each named player (one to three of them) to his record when the item's names still match him.
    pub(crate) unsafe fn link(&self, out: usize) {
        if self.count > 0 && self.count <= 3 {
            for k in 0..self.count as usize {
                news_text_link_person(out, &self.names[k], self.ids[k], self.first_names[k], self.second_names[k], self.common_names[k], 0x7d7);
            }
        }
    }
}

/// Writes the headline or the body of the news that a transfer or a player swap was agreed, with the date it goes
/// through.
///
/// `write_transfer_agreed_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3; mode 1 in the body,
/// 5 in the headline), the buying club of slot 4, the selling club of slot 5 (−1 none), the cash part of slot 6 and
/// the total value of slot 8 (both read as floats), the date in slots 10 (day) and 11 (year), and the exchange players
/// from slot 13 (`NewsPlayerList`, count in slot 12).
///
/// The body: when the value is above the cash, the "in a deal worth <value>" templates (0xa9c0c0, or 0xa9bfc4 "plus
/// <players>"); otherwise, with cash above 0, "for <cash>" (0xa9bf10, or 0xa9bd20 with the players); without cash, the
/// swap template 0xa9bc3c with players, else 0xa9be7c (both clubs) or 0xa9be10 (no selling club). The sums go through
/// `news_text_money`; the club names are the short names with their gender, and the person's name follows the grammar
/// marker 0x64. Then "The transfer will go through on <date>" (0xa9bbec, `exe::date_get_long_date_string`) and the
/// links: the buyer, the seller when there is one, the person and the named exchange players (0x7d7).
/// The headline: "<buyer> to sign <name>" (0xa9bb9c) with the links to the buyer and the person.
///
/// Defect of the original: the "deal worth" templates read the selling club without checking slot 5, so a value
/// above the cash with no selling club (−1) would print the record before the club table; it does not happen in the
/// transfers that post this news. The copy keeps it.
/// Original: `TRANSFER_MANAGER::write_transfer_agreed_news_text` (0x8e08e0, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_transfer_agreed_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    if full == 0 {
        let (person, s1, s2, s3, s4) = (slot(0), slot(1), slot(2), slot(3), slot(4));
        news_text_person_name(s1, s2, s3, &mut name, 5, person);
        let buyer = club_at(s4 as i32 as isize);
        let g = buyer.short_gender_name() as i8 as i32;
        fmt(NEWS_TEXT_BUFFER, 0xa9bb9c, g, g, buyer.addr() + club::SHORT_NAME, np); // "<club> to sign <name>"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_club(out, s4);
        news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
        return;
    }
    let (person, s1, s2, s3, s4, s5) = (slot(0), slot(1), slot(2), slot(3), slot(4), slot(5));
    let cash = slot(6) as i32 as f32;
    let value = slot(8) as i32 as f32;
    let (day, year) = (slot(10), slot(11));
    let players = NewsPlayerList::read(news, 0xd, slot(12) as i8);
    news_text_person_name(s1, s2, s3, &mut name, 1, person);
    let mut date = [0u8; 8];
    exe::new_date(date.as_mut_ptr() as usize, day, year);
    let mut when = [0u8; 0xc8];
    exe::date_get_long_date_string(date.as_ptr() as usize, when.as_mut_ptr() as usize, 0xc8, 0xff);
    let buyer = club_at(s4 as i32 as isize);
    let seller = club_at(s5 as i32 as isize);
    let g4 = buyer.short_gender_name() as i8 as i32;
    let g5 = seller.short_gender_name() as i8 as i32;
    let (n4, n5) = (buyer.addr() + club::SHORT_NAME, seller.addr() + club::SHORT_NAME);
    let list = players.text.as_ptr() as usize;
    let mut money = [0u8; 0x34];
    let mp = money.as_ptr() as usize;
    if value > cash {
        news_text_money(value as i32 as u32, &mut money);
        if players.count == 0 {
            covered!("rx05_5 deal worth");
            fmt(NEWS_TEXT_BUFFER, 0xa9c0c0, 0x64, g4, g4, g5, g5, np, n4, n5, mp); // rx05_5: in a deal worth
        } else {
            fmt(NEWS_TEXT_BUFFER, 0xa9bfc4, 0x64, g4, g4, g5, g5, np, n4, n5, mp, list);
        }
    } else {
        news_text_money(cash as i32 as u32, &mut money);
        let paid = cash > read_f32(rdata::F32_0);
        if players.count == 0 {
            if paid {
                fmt(NEWS_TEXT_BUFFER, 0xa9bf10, 0x64, g4, g4, g5, g5, np, n4, n5, mp);
            } else if s5 as i32 != -1 {
                fmt(NEWS_TEXT_BUFFER, 0xa9be7c, 0x64, g4, g4, g5, g5, np, n4, n5);
            } else {
                fmt(NEWS_TEXT_BUFFER, 0xa9be10, 0x64, g4, g4, np, n4);
            }
        } else if paid {
            fmt(NEWS_TEXT_BUFFER, 0xa9bd20, 0x64, g4, g4, g5, g5, np, n4, n5, mp, list);
        } else {
            covered!("rx05_5 player swap agreed");
            fmt(NEWS_TEXT_BUFFER, 0xa9bc3c, 0x64, g4, g4, g5, g5, np, n4, n5, list);
        }
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    fmt(NEWS_TEXT_BUFFER, 0xa9bbec, 0x64, when.as_ptr() as usize); // "The transfer will go through on <date>."
    news_text_append(out, NEWS_TEXT_BUFFER);
    news_text_link_club(out, s4);
    if s5 as i32 != -1 {
        news_text_link_club(out, s5);
    }
    news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
    players.link(out);
}

/// Comparer for `write_transfer_agreed_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_transfer_agreed_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_TRANSFER_AGREED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_transfer_agreed_news_text(this, news, full, t), || format!("write_transfer_agreed_news_text(news {:#x}, full {})", news, full));
}

/// The text templates of the offer rejected / withdrawn news, by the meaning of their arguments: the two clubs in
/// slot order (`Std`), with the bid's cash after the first club (`Money`), with the reasons at the end (`StdReasons`,
/// `MoneyReasons`), the cancelled ones with the player before the second club (`Cancelled`, `CancelledMoney`), the
/// two clubs swapped with their genders kept (`Swapped`, the original's order), the clubs and genders swapped together
/// (`Withdrawn`), the delay template (`Delay`, `DelaySwapped`) and the single-club ones (`OneClub`, `OneClubNameFirst`).
#[derive(Clone, Copy)]
enum RejectedArgs {
    Std,
    Money,
    StdReasons,
    MoneyReasons,
    Cancelled,
    CancelledMoney,
    Swapped,
    Withdrawn,
    Delay,
    DelaySwapped,
    OneClub,
    OneClubNameFirst,
}

/// The rejection reasons of a bid (slot 8 flags) as "They <reasons>": up to two of "see him as an indispensible
/// member" (0x200), "a valuable member" (0x400, not with 0x200), "have only recently purchased him" (0x100), "do not
/// want to sell him to a rival club" (0x800), "to another <competition> club" (0x1000, not with 0x800; the
/// competition of slot 11) and "regard him as an important player for the future" (0x2000, without 0x200 and 0x400),
/// joined with "and" (0x9a9f28). Nothing for flags 2 or 8.
unsafe fn offer_rejected_reasons(flags: u32, competition: u32, out: &mut [u8; 0x418]) {
    let fmt = news_text_format();
    let mut reasons = [[0u8; 0xfa]; 5];
    let mut r = 0usize;
    if flags & 0xa == 0 {
        let mut add = |r: &mut usize, template: usize, args: Option<(i32, usize)>| {
            let at = reasons[*r].as_mut_ptr() as usize;
            match args {
                Some((g, name)) => fmt(at, template, g, g, name),
                None => fmt(at, template),
            };
            *r += 1;
        };
        let indispensable = flags & 0x200 != 0;
        let valuable = flags & 0x400 != 0;
        if indispensable {
            add(&mut r, 0xa942d0, None); // "see him as an indispensible member of their squad"
        }
        if valuable && !indispensable {
            add(&mut r, 0xa942a4, None); // "see him as a valuable member of their squad"
        }
        if r < 2 && flags & 0x100 != 0 {
            add(&mut r, 0xa94280, None); // "have only recently purchased him"
        }
        let rival = flags & 0x800 != 0;
        if r < 2 && rival {
            add(&mut r, 0xa94258, None); // "do not want to sell him to a rival club"
        }
        if r < 2 && flags & 0x1000 != 0 && !rival {
            let comp = Competition(read_usize(G_CLUB_COMP_TABLE).wrapping_add((competition as usize).wrapping_mul(0x6b)));
            let g = comp.short_gender_name() as i8 as i32;
            add(&mut r, 0xa9420c, Some((g, comp.addr() + competition::SHORT_NAME))); // "... to another <comp> club"
        }
        if r < 2 && flags & 0x2000 != 0 && !indispensable && !valuable {
            add(&mut r, 0xa941d8, None); // "regard him as an important player for the future"
        }
    }
    let o = out.as_mut_ptr() as usize;
    match r {
        1 => {
            let n = reasons[0].iter().position(|&b| b == 0).unwrap_or(0xf9);
            out[..=n].copy_from_slice(&reasons[0][..=n]);
        }
        2 => {
            fmt(o, 0x9a9f28, reasons[0].as_ptr() as usize, reasons[1].as_ptr() as usize); // "<1> and <2>"
        }
        _ => {}
    }
}

/// The template and argument order of the body of a rejected bid (slot 7 = 2): by the part exchange flag (slot 6),
/// the kind (slot 8, low word), the loan (slot 9 = 1, plain bids only), the cash (slot 10 ≠ 0) and "the"/"a" (slot 12
/// ≠ 0). Kinds: 0 plain, 5 no squad space, 0x23 no more staff allowed, 6 the delay refused (no seller: the player's
/// template), 0xa dismissed as unacceptable, others rejected with the reasons.
fn offer_rejected_template(exchange: bool, kind: u16, loan: bool, cash: bool, the: bool, seller: bool) -> (usize, RejectedArgs) {
    use RejectedArgs::*;
    let pick = |a: usize, b: usize| if the { a } else { b };
    if !exchange {
        match kind {
            0 if loan => (pick(0xa94148, 0xa940bc), Std),
            0 if cash => (pick(0xa9401c, 0xa93f7c), Money),
            0 => (pick(0xa93ef0, 0xa93e68), Std),
            5 if cash => (0xa93d70, CancelledMoney),
            5 => (0xa93c8c, Cancelled),
            0x23 if cash => (0xa93bb0, CancelledMoney),
            0x23 => (0xa93aec, Cancelled),
            6 if seller => (0xa93a20, Delay),
            6 => (0xa9398c, OneClubNameFirst),
            0xa if cash => (pick(0xa938d0, 0xa93818), Money),
            0xa => (pick(0xa93774, 0xa936d0), Std),
            _ if cash => (pick(0xa9360c, 0xa93548), MoneyReasons),
            _ => (pick(0xa93498, 0xa933ec), StdReasons),
        }
    } else {
        match kind {
            0 if cash => (pick(0xa9333c, 0xa93290), Money),
            0 => (pick(0xa931f8, 0xa93160), Std),
            5 if cash => (0xa93060, Money),
            5 => (0xa92f78, Std),
            0x23 if cash => (0xa92e98, Money),
            0x23 => (0xa92dd0, Std),
            6 => (0xa92cf8, Std),
            0xa if cash => (pick(0xa92c30, 0xa92b68), Money),
            0xa => (pick(0xa92ab8, 0xa92a08), Std),
            _ if cash => (pick(0xa92934, 0xa92864), MoneyReasons),
            _ => (pick(0xa927a8, 0xa926ec), StdReasons),
        }
    }
}

/// The template and argument order of the body of a withdrawn bid (slot 7 ≠ 2), by the part exchange flag (slot 6),
/// the kind (slot 8, low word) and the seller (slot 4 ≠ −1); `None` for a kind without a text.
fn offer_withdrawn_template(exchange: bool, kind: u16, seller: bool) -> Option<(usize, RejectedArgs)> {
    use RejectedArgs::*;
    Some(if exchange {
        match kind {
            0 => (0xa9211c, Withdrawn),
            3 => (0xa92060, Withdrawn), // the fee cannot be afforded
            4 => (0xa91f7c, Withdrawn), // no squad space
            0x22 => (0xa91eb4, Withdrawn), // no more staff allowed
            6 => (0xa92cf8, Swapped),
            2 => (0xa91e20, Withdrawn),
            _ => return None,
        }
    } else {
        match kind {
            0 if seller => (0xa92664, Withdrawn),
            0 => (0xa925fc, OneClub),
            0x16 => (0xa92540, Withdrawn), // no personal terms
            3 => (0xa92490, Withdrawn),
            4 if seller => (0xa923b8, Withdrawn),
            4 => (0xa92304, OneClub),
            0x22 if seller => (0xa9224c, Withdrawn),
            0x22 => (0xa921b4, OneClub),
            6 => (0xa93a20, DelaySwapped),
            2 => (0xa91e20, Withdrawn),
            _ => return None,
        }
    })
}

/// Writes the headline or the body of the news that a club rejected, dismissed or cancelled an offer, or that the
/// bidder withdrew it, with the reasons.
///
/// `write_offer_rejected_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3; mode 1 in the body,
/// 5 in the headline), the selling club of slot 4 (−1 none), the bidding club of slot 5, slot 6 a part exchange, slot
/// 7 the outcome (2 rejected by the seller, 3 withdrawn by the bidder), slot 8 the kind and the reason flags (low
/// word), slot 9 a loan (1), slot 10 the cash of the bid (as money text when not 0, `exe::cash_format_money` with 200
/// bytes), slot 11 a competition (−1 none), slot 12 "the" rather than "a".
///
/// The body (`offer_rejected_template`, `offer_withdrawn_template`) in `NEWS_TEXT_BUFFER`, the reasons
/// (`offer_rejected_reasons`) for the rejected kinds without their own text; then the links: the seller when there is
/// one, the bidder, the person (0x7d7) and the competition of slot 11 (0x7d0). The headline for a rejection: "transfer
/// cancelled" (0xa91c98, kind 6), "loan bid rejected" (0xa91de4) or "transfer bid rejected" (0xa91da4); for a
/// withdrawal: "loan bid withdrawn" (0xa91d68) or "transfer bid withdrawn" (0xa91d28) for kind 0, "<bidder> give up on
/// <name>" (0xa91cd4) with flag 2, else "transfer cancelled"; and the person's link.
///
/// Defects of the original: for a rejected delay of a withdrawn bid (kind 6) and for the part exchange delay the
/// clubs are printed swapped while their genders keep the slot order (`Swapped`, `DelaySwapped`); an outcome other
/// than 2 or 3 in the headline, or a withdrawal kind without a text, writes no text and sets whatever the shared
/// buffer still holds. The copy keeps them.
/// Original: `TRANSFER_MANAGER::write_offer_rejected_news_text` (0x8d5420, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_offer_rejected_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    if full == 0 {
        let (person, s1, s2, s3, s5) = (slot(0), slot(1), slot(2), slot(3), slot(5));
        let outcome = slot(7) as u8;
        let kind = slot(8);
        let loan = slot(9) as u8 == 1;
        news_text_person_name(s1, s2, s3, &mut name, 5, person);
        let cancelled = || fmt(NEWS_TEXT_BUFFER, 0xa91c98, 0x64, np); // "<name> transfer cancelled"
        if outcome == 2 {
            if kind as u16 == 6 {
                cancelled();
            } else if loan {
                fmt(NEWS_TEXT_BUFFER, 0xa91de4, np); // "<name> loan bid rejected"
            } else {
                fmt(NEWS_TEXT_BUFFER, 0xa91da4, np); // "<name> transfer bid rejected"
            }
        } else if outcome == 3 {
            if kind as u16 == 0 {
                let t = if loan { 0xa91d68 } else { 0xa91d28 }; // "<name> loan / transfer bid withdrawn"
                fmt(NEWS_TEXT_BUFFER, t, np);
            } else if kind & 2 != 0 {
                let bidder = club_at(s5 as i32 as isize);
                let g = bidder.short_gender_name() as i8 as i32;
                fmt(NEWS_TEXT_BUFFER, 0xa91cd4, g, g, bidder.addr() + club::SHORT_NAME, np); // "<club> give up on <name>"
            } else {
                cancelled();
            }
        }
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
        return;
    }
    let (person, s1, s2, s3, s4, s5) = (slot(0), slot(1), slot(2), slot(3), slot(4), slot(5));
    let exchange = slot(6) != 0;
    let outcome = slot(7) as u8;
    let flags = slot(8);
    let loan = slot(9) as u8 == 1;
    let cash = slot(10);
    let competition = slot(11);
    let the = slot(12) != 0;
    news_text_person_name(s1, s2, s3, &mut name, 1, person);
    let mut money = [0u8; 0xc8];
    if cash != 0 {
        let amount = exe::cash_get_display_amount(&cash, 6);
        exe::cash_format_money(money.as_mut_ptr() as usize, 0xc8, amount, 6);
    }
    let seller = s4 as i32 != -1;
    let mut reasons = [0u8; 0x418];
    let chosen = if outcome == 2 {
        offer_rejected_reasons(flags, competition, &mut reasons);
        Some(offer_rejected_template(exchange, flags as u16, loan, cash != 0, the, seller))
    } else {
        offer_withdrawn_template(exchange, flags as u16, seller)
    };
    if let Some((template, args)) = chosen {
        covered!("rx05_6 offer rejected body");
        // the seller (slot 4) is only read by the templates that name him: −1 would point before the club table
        let c4 = || club_at(s4 as i32 as isize);
        let c5 = club_at(s5 as i32 as isize);
        let g4 = || c4().short_gender_name() as i8 as i32;
        let n4 = || c4().addr() + club::SHORT_NAME;
        let (g5, n5) = (c5.short_gender_name() as i8 as i32, c5.addr() + club::SHORT_NAME);
        let (mp, rp) = (money.as_ptr() as usize, reasons.as_ptr() as usize);
        let b = NEWS_TEXT_BUFFER;
        use RejectedArgs::*;
        match args {
            Std => fmt(b, template, g4(), g4(), g5, g5, n4(), n5, np),
            Money => fmt(b, template, g4(), g4(), g5, g5, n4(), mp, n5, np),
            StdReasons => fmt(b, template, g4(), g4(), g5, g5, n4(), n5, np, rp),
            MoneyReasons => fmt(b, template, g4(), g4(), g5, g5, n4(), mp, n5, np, rp),
            Cancelled => fmt(b, template, g4(), g4(), g5, g5, n4(), np, n5),
            CancelledMoney => fmt(b, template, g4(), g4(), g5, g5, n4(), mp, np, n5),
            Swapped => fmt(b, template, g4(), g4(), g5, g5, n5, n4(), np),
            Withdrawn => fmt(b, template, g5, g5, g4(), g4(), n5, n4(), np),
            Delay => fmt(b, template, g4(), g4(), g5, g5, 0x64, n4(), n5, np), // rx05_6: the delay refused
            DelaySwapped => fmt(b, template, g4(), g4(), g5, g5, 0x64, n5, n4(), np),
            OneClub => fmt(b, template, g5, g5, n5, np),
            OneClubNameFirst => fmt(b, template, g5, g5, np, n5),
        };
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    if seller {
        news_text_link_club(out, s4);
    }
    news_text_link_club(out, s5);
    news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
    if competition as i32 != -1 {
        let comp = read_usize(G_CLUB_COMP_TABLE).wrapping_add((competition as usize).wrapping_mul(0x6b));
        exe::text_add_link(out, (comp + competition::SHORT_NAME) as *const u8, 0x7d0, comp);
    }
}

/// Comparer for `write_offer_rejected_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_offer_rejected_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_OFFER_REJECTED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_offer_rejected_news_text(this, news, full, t), || format!("write_offer_rejected_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of the news that a player's contract cannot be extended because a revised work
/// permit is refused.
///
/// `write_contract_permit_refused_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3; mode 1 in
/// the body, 5 in the headline) and the club of slot 4. The body: "<name>'s contract with <club> may not be extended
/// ..." (0xa9db94, the grammar marker 0x64 after the name, the club's short name and gender), the person's link
/// (0x7d7) and the club's (0x7d5). The headline: "<name> contract offer cancelled" (0xa9db58) and the person's link.
/// Original: `TRANSFER_MANAGER::write_contract_permit_refused_news_text` (0x8e4460, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_contract_permit_refused_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    let (person, s1, s2, s3, s4) = (slot(0), slot(1), slot(2), slot(3), slot(4));
    if full != 0 {
        news_text_person_name(s1, s2, s3, &mut name, 1, person);
        let club = club_at(s4 as i32 as isize);
        let g = club.short_gender_name() as i8 as i32;
        covered!("rx05_7 contract not extended body");
        fmt(NEWS_TEXT_BUFFER, 0xa9db94, 0x64, g, g, np, club.addr() + club::SHORT_NAME); // rx05_7: contract not extended
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
        news_text_link_club(out, s4);
    } else {
        news_text_person_name(s1, s2, s3, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa9db58, 0x64, np); // "<name> contract offer cancelled"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
    }
}

/// Comparer for `write_contract_permit_refused_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_contract_permit_refused_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_CONTRACT_PERMIT_REFUSED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_contract_permit_refused_news_text(this, news, full, t), || format!("write_contract_permit_refused_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of the news that a player's work permit is extended for a year, or that it
/// expires because he played too few games.
///
/// `write_work_permit_renewal_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3; mode 1 in the
/// body, 5 in the headline), slot 4 renewed (≠ 0), slot 5 the nation. The body: renewed, "<name>'s work permit has
/// been extended for another year." (0xa9d8d0); otherwise "... has expired and will not be renewed due to him not
/// having played enough games in <nation>." (0xa9d82c, the nation's name and gender); the person's link (0x7d7) and
/// the nation's, to its national team (`exe::database_get_national_team`, 0x7d5), in both. The headline: "work permit
/// renewed" (0xa9d7f4) or "work permit expires" (0xa9d7bc) and the person's link.
/// Original: `TRANSFER_MANAGER::write_work_permit_renewal_news_text` (0x8e3b80, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_work_permit_renewal_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    let (person, s1, s2, s3, renewed, s5) = (slot(0), slot(1), slot(2), slot(3), slot(4), slot(5));
    if full != 0 {
        news_text_person_name(s1, s2, s3, &mut name, 1, person);
        let nation = Nation(nation_by_id(s5 as usize));
        if renewed != 0 {
            fmt(NEWS_TEXT_BUFFER, 0xa9d8d0, 0x64, np); // "... extended for another year."
        } else {
            covered!("rx05_7 work permit expires");
            let g = nation.gender_name() as i8 as i32;
            fmt(NEWS_TEXT_BUFFER, 0xa9d82c, 0x64, g, g, np, nation.addr() + 4); // +4: the nation's name
        }
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
        let team = exe::database_get_national_team(nation);
        exe::text_add_link(out, (nation.addr() + 4) as *const u8, 0x7d5, team);
    } else {
        news_text_person_name(s1, s2, s3, &mut name, 5, person);
        let t = if renewed != 0 { 0xa9d7f4 } else { 0xa9d7bc }; // "work permit renewed" / "work permit expires"
        fmt(NEWS_TEXT_BUFFER, t, 0x64, np);
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
    }
}

/// Comparer for `write_work_permit_renewal_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_work_permit_renewal_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_WORK_PERMIT_RENEWAL_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_work_permit_renewal_news_text(this, news, full, t), || format!("write_work_permit_renewal_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of the news that a proposed transfer collapsed because the buying club will not
/// release the funds.
///
/// `write_funds_refused_news_text(news, full, out)`: the selling club of slot 0 (read only for the body), the buying
/// club of slot 1, the person of slot 2 (name from slots 3-5; mode 1 in the body, 5 in the headline). The body:
/// "<name>'s proposed transfer from <seller> to <buyer> has collapsed as <buyer> will not release the funds"
/// (0xa98e74: the clubs' long names with the genders of their short names, the grammar marker 0x64 after the name),
/// the links to the person (0x7d7), the buyer and the seller (0x7d5). The headline: "<name> transfer to <buyer> falls
/// through" (0xa98e14) with the links to the person and the buyer.
///
/// Defect of the original: the body prints the clubs' long names (`club::NAME`) with the genders of their short
/// names (`club::SHORT_GENDER_NAME`, not `club::GENDER_NAME`). The copy keeps it.
/// Original: `TRANSFER_MANAGER::write_funds_refused_news_text` (0x8dd830, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_funds_refused_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    let (s1, person, s3, s4, s5) = (slot(1), slot(2), slot(3), slot(4), slot(5));
    let buyer = club_at(s1 as i32 as isize);
    if full != 0 {
        let s0 = slot(0);
        news_text_person_name(s3, s4, s5, &mut name, 1, person);
        let seller = club_at(s0 as i32 as isize);
        let (gb, gs) = (buyer.short_gender_name() as i8 as i32, seller.short_gender_name() as i8 as i32);
        let (nb, ns) = (buyer.addr() + club::NAME, seller.addr() + club::NAME);
        covered!("rx05_7 funds refused body");
        fmt(NEWS_TEXT_BUFFER, 0xa98e74, 0x64, gs, gs, gb, gb, gb, gb, np, ns, nb, nb); // rx05_7: the funds refused
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_person(out, &name, person, s3, s4, s5, 0x7d7);
        news_text_link_club(out, s1);
        news_text_link_club(out, s0);
    } else {
        news_text_person_name(s3, s4, s5, &mut name, 5, person);
        let g = buyer.short_gender_name() as i8 as i32;
        fmt(NEWS_TEXT_BUFFER, 0xa98e14, 0x64, g, g, np, buyer.addr() + club::SHORT_NAME); // "... falls through"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_person(out, &name, person, s3, s4, s5, 0x7d7);
        news_text_link_club(out, s1);
    }
}

/// Comparer for `write_funds_refused_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_funds_refused_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_FUNDS_REFUSED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_funds_refused_news_text(this, news, full, t), || format!("write_funds_refused_news_text(news {:#x}, full {})", news, full));
}

/// The nationality adjective of a club's nation (`exe::nation_get_nationality_adjective`, 100 bytes, form 8), as the
/// work permit news texts write it.
unsafe fn club_nationality_adjective(club: Club, out: &mut [u8; 0x64]) {
    exe::nation_get_nationality_adjective(read_u32(club.addr() + club::NATION) as usize, out.as_mut_ptr() as usize, 0x64, 8);
}

/// Writes the headline or the body of the news that a player has a conditional work permit for his move to a club.
///
/// `write_work_permit_granted_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3; mode 1 in the
/// body, 5 in the headline), the destination club of slot 4 and the player's club of slot 5 (−1 none). The body:
/// "<club 5>'s <name> has been granted a conditional <nationality> work permit for his move to <club 4>." (0xa9d444)
/// or, without club 5, "<name> has been granted ..." (0xa9d39c); the nationality is the adjective of club 4's nation
/// (`club_nationality_adjective`). The links: club 4, club 5 when there is one (0x7d5) and the person (0x7d7). The
/// headline: "<name> granted work permit" (0xa9d364) and the person's link.
/// Original: `TRANSFER_MANAGER::write_work_permit_granted_news_text` (0x8e32c0, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_work_permit_granted_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    if full == 0 {
        let (person, s1, s2, s3) = (slot(0), slot(1), slot(2), slot(3));
        news_text_person_name(s1, s2, s3, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa9d364, 0x64, np); // "<name> granted work permit"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
        return;
    }
    let (person, s1, s2, s3, s4, s5) = (slot(0), slot(1), slot(2), slot(3), slot(4), slot(5));
    news_text_person_name(s1, s2, s3, &mut name, 1, person);
    let to = club_at(s4 as i32 as isize);
    let mut nationality = [0u8; 0x64];
    club_nationality_adjective(to, &mut nationality);
    let g4 = to.short_gender_name() as i8 as i32;
    let (n4, nat) = (to.addr() + club::SHORT_NAME, nationality.as_ptr() as usize);
    if s5 as i32 != -1 {
        let from = club_at(s5 as i32 as isize);
        let g5 = from.short_gender_name() as i8 as i32;
        fmt(NEWS_TEXT_BUFFER, 0xa9d444, g5, g5, 0x64, 0x64, g4, g4, from.addr() + club::SHORT_NAME, np, nat, n4); // rx05_8: the permit granted
    } else {
        fmt(NEWS_TEXT_BUFFER, 0xa9d39c, 0x64, 0x64, g4, g4, np, nat, n4);
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    news_text_link_club(out, s4);
    if s5 as i32 != -1 {
        covered!("rx05_8 permit granted from a club");
        news_text_link_club(out, s5);
    }
    news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
}

/// Comparer for `write_work_permit_granted_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_work_permit_granted_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_WORK_PERMIT_GRANTED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_work_permit_granted_news_text(this, news, full, t), || format!("write_work_permit_granted_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of the news that a player's release clause is active after his club's result in
/// a competition.
///
/// `write_release_clause_activated_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3 into 200
/// bytes; mode 1 in the body, 5 in the headline), the club of slot 4, the competition of slot 5, slot 6 the clause
/// kind (3 relegation) and slot 7 the fee (`exe::cash_format_money`, 200 bytes). The body: "<name> can now leave
/// <club> for a transfer fee of <fee> due to the club being relegated from" (0xa9da60, kind 3) or "... not achieving
/// promotion from" (0xa9d960) "the <competition>" (its long name and gender); the links to the person (0x7d7), the
/// club (0x7d5) and the competition (0x7d0) when it has an object (`G_COMP_OBJECT_TABLE`). The headline: "<name>
/// release clause activated" (0xa9d924) and the person's link.
/// Original: `TRANSFER_MANAGER::write_release_clause_activated_news_text` (0x8e3f90, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_release_clause_activated_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    let (person, s1, s2, s3) = (slot(0), slot(1), slot(2), slot(3));
    if full == 0 {
        exe::database_format_name_from_ids(s1, s2, s3, name.as_mut_ptr(), 0xc8, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa9d924, 0x64, np); // "<name> release clause activated"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
        return;
    }
    let (s4, s5) = (slot(4), slot(5));
    let kind = slot(6) as u8;
    let fee = slot(7);
    let mut money = [0u8; 0xc8];
    let amount = exe::cash_get_display_amount(&fee, 6);
    exe::cash_format_money(money.as_mut_ptr() as usize, 0xc8, amount, 6);
    exe::database_format_name_from_ids(s1, s2, s3, name.as_mut_ptr(), 0xc8, 1, person);
    let comp = Competition(read_usize(G_CLUB_COMP_TABLE).wrapping_add((s5 as usize).wrapping_mul(0x6b)));
    let club = club_at(s4 as i32 as isize);
    let gc = club.short_gender_name() as i8 as i32;
    let gp = comp.gender_name() as i8 as i32;
    let t = if kind == 3 { 0xa9da60 } else { 0xa9d960 }; // rx05_8: relegated / not promoted
    fmt(NEWS_TEXT_BUFFER, t, gc, gc, gp, gp, np, club.addr() + club::SHORT_NAME, money.as_ptr() as usize, comp.addr() + competition::NAME);
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
    news_text_link_club(out, s4);
    if read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add((s5 as usize).wrapping_mul(4))) != 0 {
        covered!("rx05_8 release clause competition link");
        exe::text_add_link(out, (comp.addr() + competition::NAME) as *const u8, 0x7d0, comp.addr());
    }
}

/// Comparer for `write_release_clause_activated_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_release_clause_activated_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_RELEASE_CLAUSE_ACTIVATED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_release_clause_activated_news_text(this, news, full, t), || format!("write_release_clause_activated_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of the news that a player who failed to get a work permit is removed from a part
/// exchange offer.
///
/// `write_exchange_player_permit_refused_news_text(news, full, out)`: the exchange player of slot 6 (name from slots
/// 7-9; mode 1 in the body, 5 in the headline), the selling club of slot 0, the buying club of slot 1 (his club), the
/// target of slot 2 (name from slots 3-5), slot 10 the new fee and slot 11 the old one. The body: "<buyer>'s
/// <player> has been removed from the part exchange offer for <seller>'s <target> as he failed to get a <nationality>
/// work permit" (0xa9d550; the nationality of the seller's nation, `club_nationality_adjective`), with "The transfer
/// fee will be adjusted to <fee>." (0xa9d660, `exe::cash_format_money` with 100 bytes) when the new fee is above the
/// old one (signed). The links: the seller, the buyer (0x7d5), the target and the exchange player (0x7d7). The
/// headline: "<player> fails to get work permit" (0xa9d514) and his link.
/// Original: `TRANSFER_MANAGER::write_exchange_player_permit_refused_news_text` (0x8e3780, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_exchange_player_permit_refused_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut player = [0u8; 0x12c];
    let pp = player.as_ptr() as usize;
    let (exchange, e1, e2, e3) = (slot(6), slot(7), slot(8), slot(9));
    if full == 0 {
        news_text_person_name(e1, e2, e3, &mut player, 5, exchange);
        fmt(NEWS_TEXT_BUFFER, 0xa9d514, 0x64, pp); // "<name> fails to get work permit"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_person(out, &player, exchange, e1, e2, e3, 0x7d7);
        return;
    }
    let (s0, s1, target, t1, t2, t3) = (slot(0), slot(1), slot(2), slot(3), slot(4), slot(5));
    let (new_fee, old_fee) = (slot(10), slot(11));
    let mut target_name = [0u8; 0x12c];
    news_text_person_name(t1, t2, t3, &mut target_name, 1, target);
    news_text_person_name(e1, e2, e3, &mut player, 1, exchange);
    let seller = club_at(s0 as i32 as isize);
    let buyer = club_at(s1 as i32 as isize);
    let mut nationality = [0u8; 0x64];
    let tp = target_name.as_ptr() as usize;
    let (ns, nb, nat) = (seller.addr() + club::SHORT_NAME, buyer.addr() + club::SHORT_NAME, nationality.as_ptr() as usize);
    if new_fee as i32 > old_fee as i32 {
        let mut money = [0u8; 0x64];
        let amount = exe::cash_get_display_amount(&new_fee, 6);
        exe::cash_format_money(money.as_mut_ptr() as usize, 0x64, amount, 6);
        club_nationality_adjective(seller, &mut nationality);
        let (gs, gb) = (seller.short_gender_name() as i8 as i32, buyer.short_gender_name() as i8 as i32);
        covered!("rx05_8 exchange player permit refused with the fee");
        fmt(NEWS_TEXT_BUFFER, 0xa9d660, gb, gb, gs, gs, 0x64, 0x64, nb, pp, ns, tp, nat, money.as_ptr() as usize);
    } else {
        club_nationality_adjective(seller, &mut nationality);
        let (gs, gb) = (seller.short_gender_name() as i8 as i32, buyer.short_gender_name() as i8 as i32);
        fmt(NEWS_TEXT_BUFFER, 0xa9d550, gb, gb, gs, gs, 0x64, 0x64, nb, pp, ns, tp, nat); // rx05_8: removed from the swap
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    news_text_link_club(out, s0);
    news_text_link_club(out, s1);
    news_text_link_person(out, &target_name, target, t1, t2, t3, 0x7d7);
    news_text_link_person(out, &player, exchange, e1, e2, e3, 0x7d7);
}

/// Comparer for `write_exchange_player_permit_refused_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_exchange_player_permit_refused_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_EXCHANGE_PLAYER_PERMIT_REFUSED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_exchange_player_permit_refused_news_text(this, news, full, t), || format!("write_exchange_player_permit_refused_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of the news that a player decided to join a club on loan until a date.
///
/// `write_loan_accepted_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3; mode 1 in the body,
/// 5 in the headline), the loan club of slot 4, his club of slot 5, the end date in slots 8 (day) and 9 (year). The
/// body: "<club 5>'s <name> has decided to join <club 4> on loan until <date>." (0xa9c6d8), or without the first
/// club when club 5's `.manager()` is the current human manager (`G_SCREEN_RECORDS_MANAGER` of the current slot)
/// (0xa9c644); the date by `exe::date_get_long_date_string`. The links: club 4, club 5 (0x7d5) and the person (0x7d7).
/// The headline: "<name> accepts loan contract" (0xa9c604) and the person's link.
/// Original: `TRANSFER_MANAGER::write_loan_accepted_news_text` (0x8e20a0, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_loan_accepted_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    if full == 0 {
        let (person, s1, s2, s3) = (slot(0), slot(1), slot(2), slot(3));
        news_text_person_name(s1, s2, s3, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa9c604, 0x64, np); // "<name> accepts loan contract"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
        return;
    }
    let (person, s1, s2, s3, s4, s5) = (slot(0), slot(1), slot(2), slot(3), slot(4), slot(5));
    let (day, year) = (slot(8), slot(9));
    let from = club_at(s5 as i32 as isize);
    let human = read_usize(G_SCREEN_RECORDS_MANAGER + 0x300 * read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as isize as usize);
    let manager = read_usize(from.addr() + club::MANAGER);
    let mine = manager != 0 && manager == human;
    news_text_person_name(s1, s2, s3, &mut name, 1, person);
    let mut date = [0u8; 8];
    exe::new_date(date.as_mut_ptr() as usize, day, year);
    let mut until = [0u8; 0xc8];
    exe::date_get_long_date_string(date.as_ptr() as usize, until.as_mut_ptr() as usize, 0xc8, 0xff);
    let to = club_at(s4 as i32 as isize);
    let g4 = to.short_gender_name() as i8 as i32;
    let up = until.as_ptr() as usize;
    if !mine {
        let g5 = from.short_gender_name() as i8 as i32;
        fmt(NEWS_TEXT_BUFFER, 0xa9c6d8, g5, g5, 0x64, g4, g4, 0x64, from.addr() + club::SHORT_NAME, np, to.addr() + club::SHORT_NAME, up); // rx05_9: loan accepted
    } else {
        covered!("rx05_9 loan accepted from the human's club");
        fmt(NEWS_TEXT_BUFFER, 0xa9c644, 0x64, g4, g4, 0x64, np, to.addr() + club::SHORT_NAME, up);
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    news_text_link_club(out, s4);
    news_text_link_club(out, s5);
    news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
}

/// Comparer for `write_loan_accepted_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_loan_accepted_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_LOAN_ACCEPTED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_loan_accepted_news_text(this, news, full, t), || format!("write_loan_accepted_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of loan negotiation news, adding a line when the bidder cancelled or made a new
/// offer.
///
/// `write_loan_negotiation_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3 into 200 bytes;
/// mode 1 in the body, 5 in the headline), the bidding club of slot 4, the player's club of slot 5, slot 10 the state.
/// With state 1 (not known yet) the offer is looked up (slot 6 its index in `G_TRANSFER_MANAGER`'s offers, the first
/// one when the index is not below the count; slot 7 its serial): an offer with that serial in status 1 keeps state
/// 1; in another status the state becomes that status and is stored in the news item's slot 11
/// (`exe::news_set_item_slot` for the current human manager); an offer for the same player (`.target_staff_id()`)
/// and bidder (`.buyer_club_id()`) gives 0, anything else 4, both stored in slot 10. The body: "<club 5> want to
/// negotiate over <club 4>'s loan offer for <name>." (0xa9dcf4, the long names and genders), the links to both clubs
/// (their long names, 0x7d5) and the person (0x7d7); then state 3 "<club 4> have cancelled the deal." (0xa9439c),
/// state 0 "<club 4> have made a new offer." (0xa9dcb8), appended when not empty; any other state empties
/// `NEWS_TEXT_BUFFER`. The headline: "<name> loan offer negotiation" (0xa9dc7c) and the person's link.
///
/// Defect of the original: the status of a found offer is stored in slot 11, not in the state slot 10, so the next
/// writing looks the offer up again. The copy keeps it.
/// Original: `TRANSFER_MANAGER::write_loan_negotiation_news_text` (0x8e47a0, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_loan_negotiation_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let (person, s1, s2, s3, s4, s5) = (slot(0), slot(1), slot(2), slot(3), slot(4), slot(5));
    let mut state = slot(10) as u8;
    if state == 1 {
        let index = slot(6) as i32;
        let serial = slot(7);
        let tm = read_usize(G_TRANSFER_MANAGER);
        let offers = read_usize(tm);
        let at = if index < read_i32(tm + 4) { offers.wrapping_add((index as usize).wrapping_mul(4)) } else { offers };
        let o = Offer(read_usize(at));
        let stored = if !o.is_null() && o.serial() as u32 == serial {
            if o.status() == 1 { None } else { Some((0xb, o.status())) }
        } else if !o.is_null() && o.target_staff_id() as u32 == person && o.buyer_club_id() as u32 == s4 {
            Some((0xa, 0))
        } else {
            Some((0xa, 4))
        };
        if let Some((k, v)) = stored {
            state = v;
            let human = read_usize(G_SCREEN_RECORDS_MANAGER + 0x300 * read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as isize as usize);
            exe::news_set_item_slot(read_usize(G_NEWS), human, read_usize(news + 0xd6), k, v as i8 as i32 as u32, 0);
        }
    }
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    if full == 0 {
        exe::database_format_name_from_ids(s1, s2, s3, name.as_mut_ptr(), 0xc8, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa9dc7c, np); // "<name> loan offer negotiation"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
        return;
    }
    exe::database_format_name_from_ids(s1, s2, s3, name.as_mut_ptr(), 0xc8, 1, person);
    let bidder = club_at(s4 as i32 as isize);
    let owner = club_at(s5 as i32 as isize);
    let (gb, go) = (bidder.gender_name() as i8 as i32, owner.gender_name() as i8 as i32);
    fmt(NEWS_TEXT_BUFFER, 0xa9dcf4, go, go, gb, gb, owner.addr() + club::NAME, bidder.addr() + club::NAME, np);
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    exe::text_add_link(out, (bidder.addr() + club::NAME) as *const u8, 0x7d5, bidder);
    exe::text_add_link(out, (owner.addr() + club::NAME) as *const u8, 0x7d5, owner);
    news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
    let g = bidder.short_gender_name() as i8 as i32;
    let t = match state {
        3 => 0xa9439c, // "<club> have cancelled the deal." rx05_9
        0 => 0xa9dcb8, // "<club> have made a new offer."
        _ => {
            write_u8(NEWS_TEXT_BUFFER, 0);
            return;
        }
    };
    covered!("rx05_9 loan negotiation outcome");
    fmt(NEWS_TEXT_BUFFER, t, g, g, bidder.addr() + club::SHORT_NAME);
    if read_u8(NEWS_TEXT_BUFFER) != 0 {
        news_text_append(out, NEWS_TEXT_BUFFER);
    }
}

/// Comparer for `write_loan_negotiation_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_loan_negotiation_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_LOAN_NEGOTIATION_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_loan_negotiation_news_text(this, news, full, t), || format!("write_loan_negotiation_news_text(news {:#x}, full {})", news, full));
}

/// Writes the headline or the body of the news that a former club gets a cut of a player's transfer fee.
///
/// `write_former_club_fee_cut_news_text(news, full, out)`: the person of slot 0 (name from slots 1-3 into 400 bytes;
/// mode 1 in the body, 5 in the headline), the buying club of slot 4, the cut in slot 5 (`exe::cash_format_money`,
/// 0x32 bytes), the former club of slot 6 and the selling club of slot 7. The body: "<former club> have been given
/// <cut> as part of <name>'s transfer from <seller> to <buyer>." (0xa9e1cc) and the links to the three clubs (former,
/// seller, buyer; 0x7d5) and the person (0x7d7). The headline: "<former club> get cut of <name>'s transfer fee"
/// (0xa9e2bc) with the links to the former club and the person.
/// Original: `TRANSFER_MANAGER::write_former_club_fee_cut_news_text` (0x8e51d0, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_former_club_fee_cut_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let fmt = news_text_format();
    let (person, s1, s2, s3, s4, cut, s6, s7) = (slot(0), slot(1), slot(2), slot(3), slot(4), slot(5), slot(6), slot(7));
    let mut name = [0u8; 0x190];
    let np = name.as_ptr() as usize;
    let former = club_at(s6 as i32 as isize);
    let gf = former.short_gender_name() as i8 as i32;
    let link_person = |name: &[u8; 0x190]| {
        let p = staff_at(person as i32 as isize);
        if exe::database_staff_matches_names(p, s1, s2, s3, 0usize) != 0 {
            exe::text_add_link(out, name.as_ptr(), 0x7d7, p);
        }
    };
    if full == 0 {
        exe::database_format_name_from_ids(s1, s2, s3, name.as_mut_ptr(), 0x190, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0xa9e2bc, gf, gf, 0x64, former.addr() + club::SHORT_NAME, np); // "... get cut of ..."
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_club(out, s6);
        link_person(&name);
        return;
    }
    let mut money = [0u8; 0x34];
    news_text_money(cut, &mut money);
    exe::database_format_name_from_ids(s1, s2, s3, name.as_mut_ptr(), 0x190, 1, person);
    let buyer = club_at(s4 as i32 as isize);
    let seller = club_at(s7 as i32 as isize);
    let (gb, gs) = (buyer.short_gender_name() as i8 as i32, seller.short_gender_name() as i8 as i32);
    covered!("rx05_9 former club fee cut body");
    fmt(NEWS_TEXT_BUFFER, 0xa9e1cc, gf, gf, 0x64, gs, gs, gb, gb, former.addr() + club::SHORT_NAME, money.as_ptr() as usize, np, seller.addr() + club::SHORT_NAME, buyer.addr() + club::SHORT_NAME); // rx05_9: fee cut
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    news_text_link_club(out, s6);
    news_text_link_club(out, s7);
    news_text_link_club(out, s4);
    link_person(&name);
}

/// Comparer for `write_former_club_fee_cut_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_former_club_fee_cut_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_FORMER_CLUB_FEE_CUT_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_former_club_fee_cut_news_text(this, news, full, t), || format!("write_former_club_fee_cut_news_text(news {:#x}, full {})", news, full));
}

// ---------- rx07_2: the staff contracts built for a new game (contract_manager.cpp) ----------

/// Whether a person's job at his club (`staff::JOB_FOR_CLUB`) takes a contract when the game is created: 0, 6 to 13
/// and 15 (not 1 to 5 nor 14).
pub(crate) fn job_takes_initial_contract(job: u8) -> bool {
    matches!(job, 0 | 6..=13 | 15)
}

/// The unset date of the database (day 31 of 1900), checked year first, as the original compares with
/// `Date::Date(0x1f, 0x76c)`.
pub(crate) unsafe fn is_unset_database_date(date: usize) -> bool {
    read_u16(date + 2) == 0x76c && read_i16(date) == 0x1f
}

/// The club contract end of person `s` at the start of a new game: an unset one (31/1900) gets day 1 to 28 of the
/// month of the club's season date (`exe::key_nation_club_in_season`) plus 10 days, `1 + utils_random(6)` years after
/// the current year; then any end not past the game start plus 8 weeks moves on by 52 weeks until it is.
pub(crate) unsafe fn set_initial_club_contract_end(s: Staff) {
    let expires = s.addr() + staff::DATE_EXPIRES_CLUB;
    let mut scratch = [0u8; 8];
    if is_unset_database_date(expires) {
        let year = read_u16(G_CURRENT_DATE + 2) as u32;
        let mut season = [0u32; 2];
        exe::date_date_54a110(season.as_mut_ptr() as usize);
        exe::key_nation_club_in_season(s.club_job(), 0, season.as_mut_ptr() as usize);
        let mut later = [0u32; 2];
        let month = exe::date_get_month(exe::date_add_days(season.as_ptr() as usize, later.as_mut_ptr() as usize, 10)) as u32;
        let years = exe::utils_random(6) as u32;
        let day = (exe::utils_random(0x1c) as u8).wrapping_add(1) as i8 as i16 as u32;
        let mut end = [0u16; 4];
        let d = exe::date_date_549f70(&mut end, day, month, years.wrapping_add(year).wrapping_add(1), u32::MAX);
        exe::date_operator_3d(expires, scratch.as_mut_ptr() as usize, d);
    }
    loop {
        let mut limit = [0u8; 8];
        let t = exe::date_add_weeks(G_GAME_START_DATE, &mut limit, 8);
        let (ty, ey) = (read_u16(t + 2), read_u16(expires + 2));
        if !(ty > ey || (ty == ey && read_i16(t) > read_i16(expires))) {
            break;
        }
        covered!("rx07_2 contract end moved a year");
        let mut next = [0u8; 8];
        let n = exe::date_add_weeks(expires, &mut next, 0x34);
        exe::date_operator_3d(expires, scratch.as_mut_ptr() as usize, n);
    }
}

/// The national contract end of person `s` at the start of a new game: an unset one (31/1900) becomes 10 June,
/// `1 + utils_random(5)` years after the current year.
pub(crate) unsafe fn set_initial_national_contract_end(s: Staff) {
    let expires = s.addr() + 0x31; // the national contract end (TCMDate after staff::DATE_JOINED_NATION)
    if !is_unset_database_date(expires) {
        return;
    }
    let year = read_u16(G_CURRENT_DATE + 2) as u32;
    let years = exe::utils_random(5) as u32;
    let mut end = [0u16; 4];
    let d = exe::date_date_549f70(&mut end, 10, 5, years.wrapping_add(year).wrapping_add(1), u32::MAX);
    let mut scratch = [0u8; 8];
    exe::date_operator_3d(expires, scratch.as_mut_ptr() as usize, d);
}

/// Rule: the staff contracts of a new game. The manager gets an 80-byte contract per person (`G_STAFF_COUNT`, kept at
/// +4; none left: the "Memory Allocation Error" box at line 0xd7 and nothing else) and no contracts in use (+8). For
/// each person, in table order: bit 7 of the staff state record's flags (`staff_state::STATUS_FLAGS`) is cleared; his
/// value (`staff::VALUE`) is worked out (`exe::contract_manager_calc_player_value` with his club, 1, -1, 0); with a
/// club, the club contract end is set (`set_initial_club_contract_end`); with a national team, the national one
/// (`set_initial_national_contract_end`); with a club and a job that takes a contract (`job_takes_initial_contract`), a
/// free contract (`exe::contract_manager_get_free_staff_contract_space`) becomes his main one and is generated
/// (`exe::staff_contract_generate_initial_contract` with his value) and, for a player, the squad number of his player
/// sheet (clamped to 1..50) is kept negated in the contract.
///
/// The original builds a STAFF_CONTRACT on its stack (0x85e410) that nothing reads; the copy leaves it out.
/// Defect of the original: with no contract given to a player (no free space), the squad number goes to address 0x3a
/// (the null contract); the copy does the same.
/// Original: `CONTRACT_MANAGER::initialise_all_staff_contracts` (0x4c7560, contract_manager.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn initialise_all_staff_contracts(this: usize) {
    let count = read_i32(G_STAFF_COUNT);
    write_i32(this + 4, count); // the contract capacity
    let contracts = exe::crt_malloc((count as usize).wrapping_mul(80) as u32);
    write_usize(this, contracts);
    if contracts == 0 {
        award_load_error_box(0x9a8190, 0xd7, 0x9a8134, (0x9a8108, 0x9a7ff8));
        return;
    }
    write_u32(this + 8, 0); // contracts in use
    for id in 0..count.max(0) as usize {
        let state = contract_manager_staff_state_record(id);
        write_u8(state + staff_state::STATUS_FLAGS, read_u8(state + staff_state::STATUS_FLAGS) & 0x7f);
        let s = Staff(read_usize(G_STAFF_TABLE).wrapping_add(id.wrapping_mul(staff::SIZE)));
        s.set_value(exe::contract_manager_calc_player_value(this, s, s.club_job(), 1, -1, 0) as usize);
        if !s.club_job().is_null() {
            set_initial_club_contract_end(s);
        }
        if !s.national_job().is_null() {
            set_initial_national_contract_end(s);
        }
        if s.club_job().is_null() || !job_takes_initial_contract(s.job_for_club()) {
            continue;
        }
        covered!("rx07_2 initial contract");
        let value = s.value();
        let k = exe::contract_manager_get_free_staff_contract_space(this, 1);
        if k >= 0 {
            let person = read_usize(s.addr());
            write_i32(contract_manager_staff_state_record(person), k);
            let c = (k as usize).wrapping_mul(80).wrapping_add(read_usize(this));
            write_usize(c, person);
            exe::staff_contract_generate_initial_contract(c, s, value as u32);
        }
        let sheet = s.player();
        if sheet.is_null() {
            continue;
        }
        let number = read_i8(sheet.addr() + 4).clamp(1, 50); // the player sheet's squad number
        let person = read_i32(s.addr());
        let mut c = 0usize;
        if person < read_i32(G_STAFF_COUNT) {
            let i = read_i32(contract_manager_staff_state_record(person as usize));
            if i >= 0 {
                c = (i as usize).wrapping_mul(80).wrapping_add(read_usize(this));
            }
        }
        write_i8(c + contract::SQUAD_NUMBER, number.wrapping_neg());
    }
}

/// Comparer for `initialise_all_staff_contracts`: only the original (it allocates and draws the contract ends); then
/// every person whose club job takes a contract must have a main contract that names him, and the contract count must
/// not pass the capacity.
pub(crate) unsafe extern "thiscall" fn compare_initialise_all_staff_contracts(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_INITIALISE_ALL_STAFF_CONTRACTS)(this);
    if read_usize(this) == 0 {
        return;
    }
    let mut wrong = Vec::new();
    for id in 0..read_i32(G_STAFF_COUNT).max(0) as usize {
        let s = Staff(read_usize(G_STAFF_TABLE).wrapping_add(id.wrapping_mul(staff::SIZE)));
        if s.club_job().is_null() || !job_takes_initial_contract(s.job_for_club()) {
            continue;
        }
        let i = read_i32(contract_manager_staff_state_record(id));
        if i < 0 || read_usize((i as usize).wrapping_mul(80).wrapping_add(read_usize(this))) != id {
            wrong.push(id);
        }
    }
    let (n, cap) = (read_i32(this + 8), read_i32(this + 4));
    SCOREBOARD.record(wrong.is_empty() && n <= cap, || format!("initialise_all_staff_contracts: {} contracts of {}, people without one {:?}", n, cap, &wrong[..wrong.len().min(20)]));
}

// ---------- rx07_3: the contract manager constructor (contract_manager.cpp) ----------

/// The sixteen static contract dates the constructor sets, in its order: (global, days after the current date).
pub(crate) const CONTRACT_MANAGER_STATIC_DATES: [(usize, u32); 16] = [
    (G_CONTRACT_DATE_PLUS_7_DAYS, 7),
    (G_CONTRACT_DATE_PLUS_30_DAYS, 0x1e),
    (G_CONTRACT_DATE_PLUS_60_DAYS, 0x3c),
    (G_CONTRACT_DATE_PLUS_91_DAYS, 0x5b),
    (G_CONTRACT_DATE_PLUS_121_DAYS, 0x79),
    (G_CONTRACT_DATE_PLUS_152_DAYS, 0x98),
    (G_CONTRACT_DATE_PLUS_182_DAYS, 0xb6),
    (G_CONTRACT_DATE_PLUS_365_DAYS, 0x16d),
    (contract_day_globals::PLUS_550_DAYS, 0x226),
    (contract_day_globals::PLUS_1095_DAYS, 0x447),
    (contract_day_globals::RULE_PLUS_7_DAYS, 7),
    (contract_day_globals::RULE_PLUS_30_DAYS, 0x1e),
    (contract_day_globals::RULE_PLUS_42_DAYS, 0x2a),
    (contract_day_globals::RULE_PLUS_60_DAYS, 0x3c),
    (contract_day_globals::RULE_PLUS_70_DAYS, 0x46),
    (contract_day_globals::RULE_PLUS_91_DAYS, 0x5b), // rx07_3: the last rule date
];

/// `CONTRACT_MANAGER::load_from_disk` thiscall(this, save) ret 4 -> 1 loaded, 0 failed.
pub(crate) const FN_CONTRACT_MANAGER_LOAD_FROM_DISK: usize = 0x4db5c0;

/// The 15 dwords of a contract manager (0x3c bytes) the constructor clears, in its order.
pub(crate) const CONTRACT_MANAGER_CLEARED_FIELDS: [usize; 15] = [0, 8, 4, 0x20, 0x24, 0x28, 0x2c, 0x30, 0xc, 0x14, 0x10, 0x18, 0x1c, 0x34, 0x38];

/// Rule: the contract manager of a new or loaded game. It waits for the game CD (`find_game_cd`, the no-CD patch read
/// at 0x4c7097 and 0x4c70d9), clears its 15 fields (the contract, decision and talks arrays with their counts, the
/// two offer lists) and sets the sixteen static contract dates to the current date plus 7, 30, 60, 91, 121, 152, 182,
/// 365, 550, 1095, 7, 30, 42, 60, 70 and 91 days (`CONTRACT_MANAGER_STATIC_DATES`); given a saved game, it loads
/// contract.dat (`FN_CONTRACT_MANAGER_LOAD_FROM_DISK`, the result ignored). Returns this.
/// Original: `CONTRACT_MANAGER::CONTRACT_MANAGER` (0x4c7040, contract_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn new_contract_manager(this: usize, save: usize) -> usize {
    find_game_cd(0x4c7097, 0x4c70d9);
    for field in CONTRACT_MANAGER_CLEARED_FIELDS {
        write_u32(this + field, 0);
    }
    covered!("rx07_3 contract dates");
    for (date, days) in CONTRACT_MANAGER_STATIC_DATES {
        let (mut later, mut scratch) = ([0u32; 2], [0u32; 2]);
        let d = exe::date_add_days(G_CURRENT_DATE, later.as_mut_ptr() as usize, days);
        exe::date_operator_3d(date, scratch.as_mut_ptr() as usize, d);
    }
    if save != 0 {
        covered!("rx07_3 contract manager loaded");
        let load: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_CONTRACT_MANAGER_LOAD_FROM_DISK);
        load(this, save);
    }
    this
}

/// Comparer for `new_contract_manager`: only the original (it waits for the CD and may read the save); then the
/// sixteen dates must be the current date plus their days and, without a save, the fields cleared.
pub(crate) unsafe extern "thiscall" fn compare_new_contract_manager(this: usize, save: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_NEW_CONTRACT_MANAGER)(this, save);
    let wrong: Vec<usize> = CONTRACT_MANAGER_STATIC_DATES.iter().filter(|&&(date, days)| {
        let mut later = [0u32; 2];
        let d = exe::date_add_days(G_CURRENT_DATE, later.as_mut_ptr() as usize, days);
        read_u32(d) != read_u32(date)
    }).map(|&(date, _)| date).collect();
    let cleared = save != 0 || CONTRACT_MANAGER_CLEARED_FIELDS.iter().all(|&f| read_u32(this + f) == 0);
    SCOREBOARD.record(r == this && wrong.is_empty() && cleared, || format!("new_contract_manager(save {:#x}): dates off {:x?}, fields cleared {}", save, wrong, cleared));
    r
}

// ---------- rx07_7: the contract news posted to a human manager: offer and trial cancelled, loan recalled (contract_manager.cpp) ----------

/// Slots 0 to 3 of a contract news item: the person's id and the ids of his first, second and common names.
pub(crate) unsafe fn set_news_person_name_slots(n: usize, person: usize) {
    exe::newsitem_set_slot(n, 0, read_u32(person));
    exe::newsitem_set_slot(n, 1, read_u32(read_usize(person + staff::FIRST_NAME) + names::ID));
    exe::newsitem_set_slot(n, 2, read_u32(read_usize(person + staff::SECOND_NAME) + names::ID));
    exe::newsitem_set_slot(n, 3, read_u32(read_usize(person + staff::COMMON_NAME) + names::ID));
}

/// News item `kind` of a person and a club with a human manager (`exe::news_club_has_human_manager`), sent to that
/// club's manager: the person and his names (slots 0 to 3) and the club (slot 4).
pub(crate) unsafe fn post_person_club_news(kind: u32, person: usize, club: usize) {
    if exe::news_club_has_human_manager(read_usize(G_NEWS), club) == 0 {
        return;
    }
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, kind, 0);
    set_news_person_name_slots(n, person);
    exe::newsitem_set_slot(n, 4, read_u32(club));
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
}

/// Rule: a human manager's contract offer to a player is cancelled because his squad has no room: news item 0xbc4 to
/// the club's manager (only a club with a human manager), with the person, his names and the club.
/// Original: `CONTRACT_MANAGER::post_offer_cancelled_no_space_news` (0x4d64e0, contract_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn post_offer_cancelled_no_space_news(_this: usize, person: usize, club: usize) {
    covered!("rx07_7 offer cancelled news");
    post_person_club_news(0xbc4, person, club);
}

/// Comparer for `post_offer_cancelled_no_space_news`: the news goes to the manager's inbox (allocates): only the
/// original runs.
pub(crate) unsafe extern "thiscall" fn compare_post_offer_cancelled_no_space_news(this: usize, person: usize, club: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_POST_OFFER_CANCELLED_NO_SPACE_NEWS)(this, person, club)
}

/// Rule: a player's proposed trial at a human manager's club is cancelled because the squad has no room: news item
/// 0xbbc to the club's manager (only a club with a human manager), with the person, his names and the club.
/// Original: `CONTRACT_MANAGER::post_trial_cancelled_news` (0x4dade0, contract_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn post_trial_cancelled_news(_this: usize, person: usize, club: usize) {
    covered!("rx07_7 trial cancelled news");
    post_person_club_news(0xbbc, person, club);
}

/// Comparer for `post_trial_cancelled_news`: only the original runs (the news goes to the inbox).
pub(crate) unsafe extern "thiscall" fn compare_post_trial_cancelled_news(this: usize, person: usize, club: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_POST_TRIAL_CANCELLED_NEWS)(this, person, club)
}

/// Rule: a loan is recalled or ended by `club`: news item 0xfb8 with the person and his names (slots 0 to 3), the club
/// he plays for (slot 4), his main contract's club (slot 5) and `club` (slot 6). It goes to the club on the other side:
/// when `club` is the one he plays for, to his main contract's club; otherwise to the one he plays for. Without a main
/// contract (`main_contract_lookup`, which also keeps it in `G_CONTRACT_LOOKUP_RESULT`), nothing.
/// Original: `CONTRACT_MANAGER::post_loan_recall_news` (0x4db0b0, contract_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn post_loan_recall_news(_this: usize, person: usize, club: usize) {
    let main_club = |p: usize| {
        let c = main_contract_lookup(Staff(p));
        if c == 0 { 0 } else { club_at(read_i32(c + contract::CLUB) as isize).addr() }
    };
    if person == 0 {
        write_u32(G_CONTRACT_LOOKUP_RESULT, 0); // the lookup of a null person
        return;
    }
    if main_club(person) == 0 {
        return;
    }
    covered!("rx07_7 loan recall news");
    let mut local = [0u32; 0x38];
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xfb8, 0);
    set_news_person_name_slots(n, person);
    let plays_for = read_usize(person + staff::CLUB_JOB);
    exe::newsitem_set_slot(n, 4, read_u32(plays_for));
    exe::newsitem_set_slot(n, 5, read_u32(main_club(person)));
    exe::newsitem_set_slot(n, 6, read_u32(club));
    let to = if club == read_usize(person + staff::CLUB_JOB) { main_club(person) } else { read_usize(person + staff::CLUB_JOB) };
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, to);
}

/// Comparer for `post_loan_recall_news`: only the original runs (the news goes to the inbox).
pub(crate) unsafe extern "thiscall" fn compare_post_loan_recall_news(this: usize, person: usize, club: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_POST_LOAN_RECALL_NEWS)(this, person, club)
}

// ---------- rx07_8: the news that a player seeks assurances; the texts of the cancelled offer and trial (contract_manager.cpp) ----------

/// Rule: a player seeks assurances about his future: news item 0xbc1 to his contract club's manager, unless he is
/// queued for a free transfer (`exe::transfer_manager_is_queued_for_free_transfer`), has offers
/// (`exe::transfer_manager_get_offers_for_player`) or is offered in an exchange
/// (`exe::transfer_manager_get_exchange_offers_for_player`), or his main contract (`main_contract_lookup`) is of type
/// 5. Slots: 0 the club, 2 to 5 the person and his names, 6 and 7 zero, 8 and 9 the contract's transfer status, 10
/// zero, 11 the person's age. Without a contract: the "Error" box (line 0x2c36).
/// Original: `CONTRACT_MANAGER::post_seeks_assurances_news` (0x4d9840, contract_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn post_seeks_assurances_news(_this: usize, contract: usize) {
    let contract = Contract(contract);
    if contract.is_null() {
        return show_error_at(0x9a8190, 0x2c36);
    }
    let club = club_at(contract.club() as isize);
    let p = staff_at(read_i32(contract.addr()) as isize);
    let tm = read_usize(G_TRANSFER_MANAGER);
    if exe::transfer_manager_is_queued_for_free_transfer(tm, p) != 0 || exe::transfer_manager_get_offers_for_player(tm, p, 0, 0) != 0
        || exe::transfer_manager_get_exchange_offers_for_player(tm, p, 0) != 0 {
        return;
    }
    let main = main_contract_lookup(p);
    if main != 0 && read_u8(main + contract::CONTRACT_TYPE) & 0x3f == 5 {
        return;
    }
    covered!("rx07_8 seeks assurances news");
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xbc1, 0);
    exe::newsitem_set_slot(n, 0, read_u32(club.addr()));
    set_news_staff_slots(n, p);
    exe::newsitem_set_slot(n, 6, 0);
    exe::newsitem_set_slot(n, 7, 0);
    let status = contract.transfer_status() as i8 as i32 as u32;
    exe::newsitem_set_slot(n, 8, status);
    exe::newsitem_set_slot(n, 9, status);
    exe::newsitem_set_slot(n, 10, 0);
    exe::newsitem_set_slot(n, 11, read_i8(p.addr() + staff::AGE) as i32 as u32);
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
}

/// Comparer for `post_seeks_assurances_news`: only the original runs (the news goes to the inbox).
pub(crate) unsafe extern "thiscall" fn compare_post_seeks_assurances_news(this: usize, contract: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_POST_SEEKS_ASSURANCES_NEWS)(this, contract)
}

/// The person and the club of a news item with the person in slot 0, his names in slots 1 to 3 and the club in slot 4:
/// (person id, first, second, common, club id).
pub(crate) unsafe fn news_person_club_slots(news: usize) -> (u32, u32, u32, u32, u32) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    (slot(0), slot(1), slot(2), slot(3), slot(4))
}

/// Rule: the text of news item 0xbc4 (a contract offer cancelled for lack of squad space). The body: 0x9aa484 with the
/// club's short-name gender twice, its short name and the person's name (mode 1), linked to the club (short name,
/// 0x7d5); the headline: "<name>{} contract offer cancelled" (0x9aa448) with 100 and the name (mode 5). Then the
/// person's link (0x7d7) when the names still match.
/// Original: `CONTRACT_MANAGER::write_offer_cancelled_no_space_news_text` (0x4d65c0, contract_manager.cpp, thiscall,
/// ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_offer_cancelled_no_space_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    let (person, s1, s2, s3, club) = news_person_club_slots(news);
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    if full != 0 {
        news_text_person_name(s1, s2, s3, &mut name, 1, person);
        let c = club_at(club as i32 as isize);
        let gender = read_i8(c.addr() + club::SHORT_GENDER_NAME) as i32;
        fmt(NEWS_TEXT_BUFFER, 0x9aa484, gender, gender, c.addr() + club::SHORT_NAME, np);
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        exe::text_add_link(out, (c.addr() + club::SHORT_NAME) as *const u8, 0x7d5, c);
    } else {
        news_text_person_name(s1, s2, s3, &mut name, 5, person); // rx07_8: the headline name
        fmt(NEWS_TEXT_BUFFER, 0x9aa448, 100, np); // "<name>{} contract offer cancelled"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    }
    covered!("rx07_8 offer cancelled text");
    news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
}

/// Comparer for `write_offer_cancelled_no_space_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_offer_cancelled_no_space_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_OFFER_CANCELLED_NO_SPACE_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_offer_cancelled_no_space_news_text(this, news, full, t),
        || format!("write_offer_cancelled_no_space_news_text(news {:#x}, full {})", news, full));
}

/// Rule: the text of news item 0xbbc (a trial cancelled for lack of squad space). The person's name (mode 1). The body:
/// 0x9af07c with 100, the club's gender four times, the name and the club's name twice, linked to the club (name,
/// 0x7d5); the headline: "<name>{} trial cancelled" (0x9af040) with 100 and the name. Then the person's link (0x7d7)
/// when the names still match.
/// Original: `CONTRACT_MANAGER::write_trial_cancelled_news_text` (0x4daec0, contract_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_trial_cancelled_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    let (person, s1, s2, s3, club) = news_person_club_slots(news);
    let mut name = [0u8; 0x12c];
    news_text_person_name(s1, s2, s3, &mut name, 1, person);
    let np = name.as_ptr() as usize;
    if full != 0 {
        let c = club_at(club as i32 as isize);
        let gender = read_i8(c.addr() + club::GENDER_NAME) as i32;
        let club_name = c.addr() + club::NAME;
        fmt(NEWS_TEXT_BUFFER, 0x9af07c, 100, gender, gender, gender, gender, np, club_name, club_name);
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        exe::text_add_link(out, club_name as *const u8, 0x7d5, c);
    } else {
        fmt(NEWS_TEXT_BUFFER, 0x9af040, 100, np); // "<name>{} trial cancelled"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    }
    covered!("rx07_8 trial cancelled text");
    news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
}

/// Comparer for `write_trial_cancelled_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_trial_cancelled_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_TRIAL_CANCELLED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_trial_cancelled_news_text(this, news, full, t),
        || format!("write_trial_cancelled_news_text(news {:#x}, full {})", news, full));
}

// ---------- rx07_9: the texts of the loan recall, the Bosman departure and the withdrawn transfer request (contract_manager.cpp) ----------

/// Links a club's name at `field` (`club::NAME` or `club::SHORT_NAME`) to the club (`exe::text_add_link`, 0x7d5).
pub(crate) unsafe fn news_text_link_club_field(out: usize, c: Club, field: usize) {
    exe::text_add_link(out, (c.addr() + field) as *const u8, 0x7d5, c);
}

/// Rule: the text of news item 0xfb8 (a loan recalled or ended): slots 0 the person, 1 to 3 his names, 4 the club he
/// plays for, 5 his main contract's club, 6 the club that ended it; the name in mode 1. The body, when the main club
/// recalls him (slot 6 = slot 5): 0x9af260 with the genders of the main club, of the loan club and of the main club
/// (twice each), the main club's short name, the name, the loan club's and the main club's short names; otherwise
/// 0x9af1b4 with the loan club's gender twice, 0, the main club's gender twice, the loan club's short name, the name
/// and the main club's short name; both clubs linked (short names, the loan club first). The headline: "<name>
/// recalled from loan" (0x9af178) or "<name>{} loan terminated" (0x9af13c, with 100). Then the person's link (0x7d7)
/// when the names still match.
/// Original: `CONTRACT_MANAGER::write_loan_recall_news_text` (0x4db2e0, contract_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_loan_recall_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let (person, s1, s2, s3) = (slot(0), slot(1), slot(2), slot(3));
    let loan_club = if full != 0 { slot(4) } else { 0 };
    let (main_club, by) = (slot(5), slot(6));
    let mut name = [0u8; 0x12c];
    news_text_person_name(s1, s2, s3, &mut name, 1, person);
    let np = name.as_ptr() as usize;
    let recalled = by == main_club;
    if full != 0 {
        let (m, l) = (club_at(main_club as i32 as isize), club_at(loan_club as i32 as isize));
        let (gm, gl) = (read_i8(m.addr() + club::GENDER_NAME) as i32, read_i8(l.addr() + club::GENDER_NAME) as i32);
        let (ms, ls) = (m.addr() + club::SHORT_NAME, l.addr() + club::SHORT_NAME);
        if recalled {
            covered!("rx07_9 loan recalled text");
            fmt(NEWS_TEXT_BUFFER, 0x9af260, gm, gm, gl, gl, gm, gm, ms, np, ls, ms);
        } else {
            fmt(NEWS_TEXT_BUFFER, 0x9af1b4, gl, gl, 0, gm, gm, ls, np, ms);
        }
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_club_field(out, l, club::SHORT_NAME);
        news_text_link_club_field(out, m, club::SHORT_NAME);
    } else {
        if recalled {
            fmt(NEWS_TEXT_BUFFER, 0x9af178, np); // "<name> recalled from loan"
        } else {
            fmt(NEWS_TEXT_BUFFER, 0x9af13c, 100, np); // "<name>{} loan terminated"
        }
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    }
    news_text_link_person(out, &name, person, s1, s2, s3, 0x7d7);
}

/// Comparer for `write_loan_recall_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_loan_recall_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_LOAN_RECALL_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_loan_recall_news_text(this, news, full, t),
        || format!("write_loan_recall_news_text(news {:#x}, full {})", news, full));
}

/// Rule: the text of news item 0xbbe (a player leaves at the end of his contract under the Bosman ruling): slots 0 his
/// club, 2 the person, 3 to 5 his names, 6 the club he joins (-1 none). The body (name mode 1): with a new club
/// 0x9ab2ec with the club's gender twice, the new club's gender twice, the name and both clubs' names; without one
/// 0x9ab258 with the club's gender twice, the name and its name; his club linked (name) and the new club too. The
/// headline (name mode 5): "<name> to join {}<club>{}" (0x9ab210, the new club's short-name gender twice and short
/// name) or "<name> to leave club" (0x9ab1e4), the new club linked (short name). Then the person's link (0x7d7) when
/// the names still match.
/// Original: `CONTRACT_MANAGER::write_bosman_departure_news_text` (0x4d6ee0, contract_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_bosman_departure_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let (club, person, s3, s4, s5, target) = (slot(0), slot(2), slot(3), slot(4), slot(5), slot(6) as i32);
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    let t = club_at(target as isize);
    if full != 0 {
        news_text_person_name(s3, s4, s5, &mut name, 1, person);
        let c = club_at(club as i32 as isize);
        let g = read_i8(c.addr() + club::GENDER_NAME) as i32;
        if target > -1 {
            covered!("rx07_9 bosman to a new club");
            let gt = read_i8(t.addr() + club::GENDER_NAME) as i32;
            fmt(NEWS_TEXT_BUFFER, 0x9ab2ec, g, g, gt, gt, np, c.addr() + club::NAME, t.addr() + club::NAME);
        } else {
            fmt(NEWS_TEXT_BUFFER, 0x9ab258, g, g, np, c.addr() + club::NAME);
        }
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_club_field(out, c, club::NAME);
        if target > -1 {
            news_text_link_club_field(out, t, club::NAME);
        }
    } else {
        news_text_person_name(s3, s4, s5, &mut name, 5, person);
        if target > -1 {
            let g = read_i8(t.addr() + club::SHORT_GENDER_NAME) as i32;
            fmt(NEWS_TEXT_BUFFER, 0x9ab210, g, g, np, t.addr() + club::SHORT_NAME); // "<name> to join {}<club>{}"
        } else {
            fmt(NEWS_TEXT_BUFFER, 0x9ab1e4, np); // "<name> to leave club"
        }
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        if target > -1 {
            news_text_link_club_field(out, t, club::SHORT_NAME);
        }
    }
    news_text_link_person(out, &name, person, s3, s4, s5, 0x7d7);
}

/// Comparer for `write_bosman_departure_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_bosman_departure_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_BOSMAN_DEPARTURE_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_bosman_departure_news_text(this, news, full, t),
        || format!("write_bosman_departure_news_text(news {:#x}, full {})", news, full));
}

/// Rule: the text of news item 0xbc0 (a player withdraws his transfer request): slots 0 the club, 2 the person, 3 to 5
/// his names, 6 the reason, 7 whether he was left out. The body (name mode 1), by the reason's low byte: bit 1,
/// 0x9ad794 with the club's gender four times, the name and the club's name twice; bits 0x14 with slot 7 set, 0x9ad6b4;
/// otherwise 0x9ad608 (both with the gender twice, the name and the club's name); the club linked (name). The headline
/// (name mode 5): "<name> happy to stay" (0x9ad5dc). Then the person's link (0x7d7) when the names still match.
/// Original: `CONTRACT_MANAGER::write_transfer_request_withdrawn_news_text` (0x4d95e0, contract_manager.cpp, thiscall,
/// ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_transfer_request_withdrawn_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let (club, person, s3, s4, s5, reason, left_out) = (slot(0), slot(2), slot(3), slot(4), slot(5), slot(6) as u8, slot(7));
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    if full != 0 {
        news_text_person_name(s3, s4, s5, &mut name, 1, person);
        let c = club_at(club as i32 as isize);
        let g = read_i8(c.addr() + club::GENDER_NAME) as i32;
        let club_name = c.addr() + club::NAME;
        if reason & 1 != 0 {
            covered!("rx07_9 request withdrawn reason 1");
            fmt(NEWS_TEXT_BUFFER, 0x9ad794, g, g, g, g, np, club_name, club_name);
        } else {
            covered!("rx07_9 request withdrawn other reason");
            let template = if reason & 0x14 != 0 && left_out != 0 { 0x9ad6b4 } else { 0x9ad608 };
            fmt(NEWS_TEXT_BUFFER, template, g, g, np, club_name);
        }
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        news_text_link_club_field(out, c, club::NAME);
    } else {
        news_text_person_name(s3, s4, s5, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0x9ad5dc, np); // "<name> happy to stay"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    }
    news_text_link_person(out, &name, person, s3, s4, s5, 0x7d7);
}

/// Comparer for `write_transfer_request_withdrawn_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_transfer_request_withdrawn_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_TRANSFER_REQUEST_WITHDRAWN_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_transfer_request_withdrawn_news_text(this, news, full, t),
        || format!("write_transfer_request_withdrawn_news_text(news {:#x}, full {})", news, full));
}

// ---------- rx07_10: the text of the news that a player seeks assurances (contract_manager.cpp) ----------

/// The sentence on the player's squad role in the seeks-assurances news, by the role (slot 7, 1 to 7): when the two
/// transfer statuses (slots 8 and 9) are the same or none of their bits below applies.
pub(crate) const ASSURANCES_ROLE_TEXTS: [usize; 7] = [0x9adbd8, 0x9adb9c, 0x9adb58, 0x9adb24, 0x9adad8, 0x9ada90, 0x9ada5c];

/// The same sentence when the new status (slot 9) has bit 2, bit 1, or the old status (slot 8) has bit 1, bit 2.
pub(crate) const ASSURANCES_STATUS_TEXTS: [[usize; 7]; 4] = [
    [0x9ae5c0, 0x9ae568, 0x9ae508, 0x9ae4b8, 0x9ae450, 0x9ae3ec, 0x9ae39c],
    [0x9ae358, 0x9ae2fc, 0x9ae29c, 0x9ae248, 0x9ae1dc, 0x9ae174, 0x9ae120],
    [0x9ae0d4, 0x9ae074, 0x9ae00c, 0x9adfb4, 0x9adf44, 0x9aded8, 0x9ade80],
    [0x9ade38, 0x9adddc, 0x9add78, 0x9add24, 0x9adcb8, 0x9adc50, 0x9adc00],
];

/// The template of the role sentence: by the transfer statuses (old `before`, new `now`) and the role 1 to 7; `None`
/// for any other role (the buffer then keeps the previous sentence).
pub(crate) fn assurances_role_text(before: u32, now: u32, role: u32) -> Option<usize> {
    let k = role.wrapping_sub(1) as usize;
    if k > 6 {
        return None;
    }
    let table = if before == now {
        &ASSURANCES_ROLE_TEXTS
    } else if now & 2 != 0 {
        &ASSURANCES_STATUS_TEXTS[0]
    } else if now & 1 != 0 {
        &ASSURANCES_STATUS_TEXTS[1]
    } else if before & 1 != 0 {
        &ASSURANCES_STATUS_TEXTS[2]
    } else if before & 2 != 0 {
        &ASSURANCES_STATUS_TEXTS[3]
    } else {
        &ASSURANCES_ROLE_TEXTS
    };
    Some(table[k])
}

/// Rule: the text of news item 0xbc1 (a player seeks assurances): slots 0 the club, 2 the person, 3 to 5 his names, 6
/// whether there is more to say, 7 his squad role, 8 and 9 the old and new transfer statuses (-1 none), 10 whether
/// to add the closing sentence. The body (name mode 1): "<name> is seeking immediate assurances regarding his future."
/// (0x9ae604); with slot 6 set and a new status (not -1), the role sentence (`assurances_role_text`; a role outside 1
/// to 7 appends the buffer again) and, with slot 10, the closing sentence (new status bit 1: 0x9ada0c; role 1:
/// 0x9ad9e4; roles 2 and 3: 0x9ad8e8; else 0x9ad990), each appended (`exe::text_append_string`); the club linked
/// (name). The headline (name mode 5): "<name> seeks assurances" (0x9ad8b8). Then the person's link (0x7d7) when the
/// names still match.
/// Original: `CONTRACT_MANAGER::write_seeks_assurances_news_text` (0x4d9a90, contract_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_seeks_assurances_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let (club, person, s3, s4, s5) = (slot(0), slot(2), slot(3), slot(4), slot(5));
    let (more, role, before, now, closing) = (slot(6), slot(7), slot(8), slot(9), slot(10));
    let _age = slot(11); // read and not used
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    if full != 0 {
        news_text_person_name(s3, s4, s5, &mut name, 1, person);
        fmt(NEWS_TEXT_BUFFER, 0x9ae604, np); // "<name> is seeking immediate assurances regarding his future."
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        if more != 0 && now as i32 != -1 {
            covered!("rx07_10 assurances role sentence");
            if let Some(t) = assurances_role_text(before, now, role) {
                fmt(NEWS_TEXT_BUFFER, t);
            }
            exe::text_append_string(out, NEWS_TEXT_BUFFER);
            if closing != 0 {
                let t = if now & 1 != 0 { 0x9ada0c } else if role == 1 { 0x9ad9e4 } else if role == 2 || role == 3 { 0x9ad8e8 } else { 0x9ad990 };
                fmt(NEWS_TEXT_BUFFER, t);
                exe::text_append_string(out, NEWS_TEXT_BUFFER);
            }
        }
        let c = club_at(club as i32 as isize);
        exe::text_add_link(out, (c.addr() + club::NAME) as *const u8, 0x7d5, c);
    } else {
        news_text_person_name(s3, s4, s5, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0x9ad8b8, np); // "<name> seeks assurances"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    }
    covered!("rx07_10 assurances text");
    news_text_link_person(out, &name, person, s3, s4, s5, 0x7d7);
}

/// Comparer for `write_seeks_assurances_news_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_seeks_assurances_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_SEEKS_ASSURANCES_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_seeks_assurances_news_text(this, news, full, t),
        || format!("write_seeks_assurances_news_text(news {:#x}, full {})", news, full));
}

// ---------- rx07_11: the text of the news that a player wants a new contract (contract_manager.cpp) ----------

/// The body templates of the wants-new-contract news by the squad status (slot 6: 1, 2, 3, any other), when he asks
/// himself (slot 11 clear; the name only) and when his agent asks (slot 11 set; 100 and the name).
pub(crate) const NEW_CONTRACT_TEXTS: [[usize; 4]; 2] = [
    [0x9ae690, 0x9ae740, 0x9ae7f4, 0x9ae8a8],
    [0x9ae934, 0x9aea00, 0x9aead0, 0x9aeba0],
];

/// Whether the inbox item of news `news` (the same item, the contract terms in slots 8 to 10) must be marked as no
/// longer current: the person's main contract no longer has the wage (slot 10) and end date (slots 8 day, 9 year) the
/// news named, or it does and the club (slot 0) has an offer for him (`contract_manager_fields::CONTRACT_OFFERS`,
/// walked with the list cursor). With no offer list, nothing.
pub(crate) unsafe fn new_contract_news_outdated(this: usize, news: usize, person: u32, club: u32) -> bool {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let mut end = [0u32; 2];
    let (year, day) = (slot(9), slot(8));
    exe::new_date(end.as_mut_ptr() as usize, day, year);
    let wage = slot(10);
    let s = read_usize(G_STAFF_TABLE).wrapping_add((person as usize).wrapping_mul(staff::SIZE));
    let id = if s == 0 { -1 } else { read_i32(s) };
    let mut c = 0usize;
    if s != 0 && id < read_i32(G_STAFF_COUNT) {
        let i = read_i32(contract_manager_staff_state_record(id as usize));
        if i >= 0 {
            c = (i as usize).wrapping_mul(80).wrapping_add(read_usize(read_usize(G_CONTRACT_MANAGER)));
        }
    }
    let end_day = read_u16(end.as_ptr() as usize);
    let end_year = read_u16(end.as_ptr() as usize + 2);
    if c == 0 || read_u32(c + contract::WAGE) != wage || read_u16(c + contract::CONTRACT_EXPIRES_YEAR) != end_year
        || read_u16(c + contract::CONTRACT_EXPIRES) != end_day {
        return true;
    }
    let list = read_usize(this + contract_manager_fields::CONTRACT_OFFERS);
    if list == 0 {
        return false;
    }
    write_usize(list + llist::CURSOR, read_usize(list + llist::HEAD));
    let mut e = exe::llist_get_next(list);
    while e != 0 {
        if read_i32(e) == id && read_u32(e + contract_offer::CLUB_ID) == club {
            return true;
        }
        e = exe::llist_get_next(list);
    }
    false
}

/// Rule: the text of news item 0xbc2 (a player or his agent asks for a better contract): slots 0 the club, 2 the
/// person, 3 to 5 his names, 6 the squad status, 7 whether the item is already outdated, 8 to 10 the contract end and
/// wage it named, 11 whether his agent asks. The body: unless slot 7 is set, an outdated item
/// (`new_contract_news_outdated`) gets slot 7 set to 1 in the human manager's inbox (`exe::news_set_item_slot` with
/// the item's id); the name (mode 1) in the template by the status and who asks (`NEW_CONTRACT_TEXTS`), the club
/// linked (name). The headline (name mode 5): "<name> wants new contract" (0x9ae660). Then the person's link (0x7d7)
/// when the names still match.
/// Original: `CONTRACT_MANAGER::write_wants_new_contract_news_text` (0x4da190, contract_manager.cpp, thiscall, ret
/// 0xc).
pub(crate) unsafe extern "thiscall" fn write_wants_new_contract_news_text(this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let (club, person, s3, s4, s5, status) = (slot(0), slot(2), slot(3), slot(4), slot(5), slot(6));
    let outdated = slot(7) as u8;
    let agent = slot(11) as u8;
    let mut name = [0u8; 0x12c];
    let np = name.as_ptr() as usize;
    if full != 0 {
        if outdated == 0 && new_contract_news_outdated(this, news, person, club) {
            covered!("rx07_11 outdated news marked");
            let manager = read_usize(G_SCREEN_RECORDS_MANAGER + 0x300 * read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as isize as usize);
            exe::news_set_item_slot(read_usize(G_NEWS), manager, read_usize(news + 0xd6), 7, 1, news as u32); // +0xd6: the item's id
        }
        news_text_person_name(s3, s4, s5, &mut name, 1, person);
        let k = match status { 1 => 0, 2 => 1, 3 => 2, _ => 3 };
        if agent != 0 {
            fmt(NEWS_TEXT_BUFFER, NEW_CONTRACT_TEXTS[1][k], 100, np);
        } else {
            fmt(NEWS_TEXT_BUFFER, NEW_CONTRACT_TEXTS[0][k], np);
        }
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        let c = club_at(club as i32 as isize);
        exe::text_add_link(out, (c.addr() + club::NAME) as *const u8, 0x7d5, c);
    } else {
        news_text_person_name(s3, s4, s5, &mut name, 5, person);
        fmt(NEWS_TEXT_BUFFER, 0x9ae660, np); // "<name> wants new contract"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    }
    covered!("rx07_11 new contract text");
    news_text_link_person(out, &name, person, s3, s4, s5, 0x7d7);
}

/// Comparer for `write_wants_new_contract_news_text`: the text side by side (`compare_text_writer`); the original runs
/// first, so its mark on the inbox item (slot 7, the same value) makes the copy skip it.
pub(crate) unsafe extern "thiscall" fn compare_write_wants_new_contract_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_WANTS_NEW_CONTRACT_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_wants_new_contract_news_text(this, news, full, t),
        || format!("write_wants_new_contract_news_text(news {:#x}, full {})", news, full));
}

// ---------- rx11_6: the English awards: the object and its 26 or 32 awards (award/england_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\england_awards.cpp" (the error boxes).
const ENGLAND_AWARDS_CPP: usize = 0x9c4460;
/// `EnglandAwards::init_awards(file)` (0x5788c0, thiscall, ret 4), through its hook.
const FN_ENGLAND_AWARDS_INIT: usize = 0x5788c0;

/// The English awards' class: the vtable 0x969f38, England (`KEY_NATION_ENGLAND`), nation id 7, type 1, with month
/// ratings (the error box at line 0x6a when they cannot be built).
const ENGLAND_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x969f38, nation_key: Some(KEY_NATION_ENGLAND), nation_id: 7, kind: 1,
    month_ratings: Some((ENGLAND_AWARDS_CPP, 0x6a)) };

/// rule: the English awards object is built for England with month ratings; from a saved game it loads them, otherwise
/// it creates its awards
///
/// `nation_awards_construct` with `ENGLAND_AWARDS`: the saved awards with a file, else the month ratings and
/// `EnglandAwards::init_awards(file)`. Returns this.
/// Original: `EnglandAwards::EnglandAwards` (0x578780, england_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn england_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &ENGLAND_AWARDS, file, core::mem::transmute(FN_ENGLAND_AWARDS_INIT))
}

/// One English division's block of awards (team of the week, manager, player and young player of the month, manager
/// of the year, the division's team of the year; six awards from `first`): the staff competition keys in that order,
/// the club competition `comp` and the reputations (national, world) of each.
pub(crate) struct EnglandDivisionAwards {
    pub(crate) keys: [usize; 6],
    pub(crate) reputations: [(u32, u32); 6],
}

/// rule: England has 26 awards (32 with the Conference): the English players' player and young player of the year;
/// then for each division (Premier, First, Second, Third and, with the lower divisions, the Conference) the team of the
/// week, the manager, player and young player of the month (August to May), the manager of the year and the
/// division's team of the year
///
/// The count +8 (0x20 with `league_selected::LOWER_DIVISIONS_LOADED` in the nation's `nation::LEAGUE_SELECTED`, else
/// 0x1a; the error box at line 0x95 without the table) and the awards (`nation_awards_build`), kind 1, no scope: the
/// players' player of the year (national and world reputations 8000/5000, no competition) and young player (7000/3500);
/// then per division, from slot 2 + 6k: the team of the week (team award, span 1), the manager of the month (a month
/// award from August (7) of the current year, the dword [`G_CURRENT_DATE_YEAR`] with the original's stack high bytes
/// left clean, to May (4) of the next; not for players), the player and the young player of the month (month awards
/// for players), the manager of the year (not for players) and the players' select team of the year (team award); the
/// reputations by division as in `ENGLAND_DIVISION_AWARDS`. The original counts the slot index only when an award's
/// new succeeds (so one failed new shifts the rest); the copy keeps the fixed slots.
/// Original: `EnglandAwards::init_awards` (0x5788c0, england_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn england_awards_init(this: usize, file: usize) {
    let y = read_u16(G_CURRENT_DATE_YEAR) as u32;
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let lower = awards_lower_divisions(this);
    let mut specs = vec![
        AwardSpec::Year([n, 0, k(KEY_STAFF_COMP_ENGLISH_PLAYERS_PLAYER_OF_THE_YEAR), 8000, 5000, u32::MAX, 1, 0, 0, f, 1]),
        AwardSpec::Year([n, 1, k(KEY_STAFF_COMP_ENGLISH_PLAYERS_YOUNG_PLAYER_OF_THE_YEAR), 7000, 3500, u32::MAX, 1, 0, 0, f, 1]),
    ];
    let divisions = if lower { &ENGLAND_DIVISION_AWARDS[..] } else { &ENGLAND_DIVISION_AWARDS[..4] };
    for (d, (comp_key, block)) in divisions.iter().enumerate() {
        let comp = k(*comp_key);
        let i = 2 + 6 * d as u32;
        let r = &block.reputations;
        let month = |j: u32, key: usize, rep: (u32, u32), players: u32| AwardSpec::Month([n, i + j, k(key), rep.0, rep.1, comp, 7, y, 4, y + 1, f, players]);
        specs.push(AwardSpec::Team([n, i, k(block.keys[0]), r[0].0, r[0].1, comp, 1, 0, f, 1]));
        specs.push(month(1, block.keys[1], r[1], 0));
        specs.push(month(2, block.keys[2], r[2], 1));
        specs.push(month(3, block.keys[3], r[3], 1)); // rx11_6: the young player of the month
        specs.push(AwardSpec::Year([n, i + 4, k(block.keys[4]), r[4].0, r[4].1, comp, 1, 0, 0, f, 0]));
        specs.push(AwardSpec::Team([n, i + 5, k(block.keys[5]), r[5].0, r[5].1, comp, 1, 0, f, 1]));
    }
    covered!("rx11_6 english awards built");
    if lower {
        covered!("rx11_6 conference awards built");
    }
    nation_awards_build(this, &specs, ENGLAND_AWARDS_CPP, 0x95);
}

/// The English divisions' award blocks for `england_awards_init`: the club competition key and the six staff
/// competitions with their (national, world) reputations, Premier to Conference.
pub(crate) const ENGLAND_DIVISION_AWARDS: [(usize, EnglandDivisionAwards); 5] = [
    (KEY_CLUB_COMP_ENGLISH_PREMIER_DIVISION, EnglandDivisionAwards {
        keys: [KEY_STAFF_COMP_ENGLISH_PREMIER_DIVISION_TEAM_OF_THE_WEE, KEY_STAFF_COMP_ENGLISH_PREMIER_DIVISION_MANAGER_OF_THE_9CFBD8,
            KEY_STAFF_COMP_ENGLISH_PREMIER_DIVISION_PLAYER_OF_THE_M, KEY_STAFF_COMP_ENGLISH_PREMIER_DIVISION_YOUNG_PLAYER_OF,
            KEY_STAFF_COMP_ENGLISH_PREMIER_DIVISION_MANAGER_OF_THE_9CFBD4, KEY_STAFF_COMP_ENGLISH_PLAYERS_PREMIER_DIVISION_SELECT],
        reputations: [(4000, 500), (5000, 1500), (5000, 1500), (4500, 1000), (7500, 3500), (6500, 2500)] }),
    (KEY_CLUB_COMP_ENGLISH_FIRST_DIVISION, EnglandDivisionAwards {
        keys: [KEY_STAFF_COMP_ENGLISH_FIRST_DIVISION_TEAM_OF_THE_WEEK, KEY_STAFF_COMP_ENGLISH_FIRST_DIVISION_MANAGER_OF_THE_MO,
            KEY_STAFF_COMP_ENGLISH_FIRST_DIVISION_PLAYER_OF_THE_MON, KEY_STAFF_COMP_ENGLISH_FIRST_DIVISION_YOUNG_PLAYER_OF_T,
            KEY_STAFF_COMP_ENGLISH_FIRST_DIVISION_MANAGER_OF_THE_YE, KEY_STAFF_COMP_ENGLISH_PLAYERS_FIRST_DIVISION_SELECT],
        reputations: [(3000, 500), (3000, 500), (3500, 500), (3000, 500), (5000, 500), (4500, 500)] }),
    (KEY_CLUB_COMP_ENGLISH_SECOND_DIVISION, EnglandDivisionAwards {
        keys: [KEY_STAFF_COMP_ENGLISH_SECOND_DIVISION_TEAM_OF_THE_WEEK, KEY_STAFF_COMP_ENGLISH_SECOND_DIVISION_MANAGER_OF_THE_M,
            KEY_STAFF_COMP_ENGLISH_SECOND_DIVISION_PLAYER_OF_THE_MO, KEY_STAFF_COMP_ENGLISH_SECOND_DIVISION_YOUNG_PLAYER_OF,
            KEY_STAFF_COMP_ENGLISH_SECOND_DIVISION_MANAGER_OF_THE_Y, KEY_STAFF_COMP_ENGLISH_PLAYERS_SECOND_DIVISION_SELECT],
        reputations: [(2000, 0), (2000, 0), (2500, 0), (2000, 0), (3000, 0), (3000, 0)] }),
    (KEY_CLUB_COMP_ENGLISH_THIRD_DIVISION, EnglandDivisionAwards {
        keys: [KEY_STAFF_COMP_ENGLISH_THIRD_DIVISION_TEAM_OF_THE_WEEK, KEY_STAFF_COMP_ENGLISH_THIRD_DIVISION_MANAGER_OF_THE_MO,
            KEY_STAFF_COMP_ENGLISH_THIRD_DIVISION_PLAYER_OF_THE_MON, KEY_STAFF_COMP_ENGLISH_THIRD_DIVISION_YOUNG_PLAYER_OF_T,
            KEY_STAFF_COMP_ENGLISH_THIRD_DIVISION_MANAGER_OF_THE_YE, KEY_STAFF_COMP_ENGLISH_PLAYERS_THIRD_DIVISION_SELECT],
        reputations: [(1500, 0), (1000, 0), (1750, 0), (1500, 0), (2000, 0), (2000, 0)] }),
    (KEY_CLUB_COMP_ENGLISH_CONFERENCE, EnglandDivisionAwards {
        keys: [KEY_STAFF_COMP_ENGLISH_CONFERENCE_TEAM_OF_THE_WEEK, KEY_STAFF_COMP_ENGLISH_CONFERENCE_MANAGER_OF_THE_MONTH,
            KEY_STAFF_COMP_ENGLISH_CONFERENCE_PLAYER_OF_THE_MONTH, KEY_STAFF_COMP_ENGLISH_CONFERENCE_YOUNG_PLAYER_OF_THE_M,
            KEY_STAFF_COMP_ENGLISH_CONFERENCE_MANAGER_OF_THE_YEAR, KEY_STAFF_COMP_ENGLISH_PLAYERS_CONFERENCE_SELECT],
        reputations: [(1500, 0), (1000, 0), (1750, 0), (1500, 0), (2000, 0), (2000, 0)] }),
];

pub(crate) unsafe extern "thiscall" fn compare_england_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_ENGLAND_AWARDS_CONSTRUCT)(this, file);
    let count = if awards_lower_divisions(this) { 0x20 } else { 0x1a };
    compare_nation_awards_built(r, this, file, &ENGLAND_AWARDS, count, "england_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_england_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_ENGLAND_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "england_awards_init");
}

// ---------- rx11_12: the reserve competition's constructor (record_utils.cpp) ----------

/// The reserve competition's sub-competitions: the B international (+0xa3) and the Under 21 international (+0xa7)
/// objects (null until built; the destructor deletes them).
pub(crate) const RESERVE_COMP_B_INT: usize = 0xa3;
pub(crate) const RESERVE_COMP_UNDER21_INT: usize = 0xa7;

/// rule: the reserve competition is a competition of its own, the reserve record of the competitions table, with no B
/// or Under 21 sub-competition yet; building it asks for the game CD first
///
/// Comp::Comp (`exe::new_comp`), the ReserveComp vtable 0x96ef54, `RESERVE_COMP_UNDER21_INT` and `RESERVE_COMP_B_INT`
/// null; the CD check (`find_game_cd`, the no-CD patch read at 0x7e603c and 0x7e607f); `league::COMPETITION` = the
/// reserve record ([`KEY_CLUB_COMP_RESERVE`] in [`G_CLUB_COMP_TABLE`], 0x6b bytes each). Returns this. The SEH frame
/// covers only the base's destructor.
/// Original: `ReserveComp::ReserveComp` (0x7e5fc0, record_utils.cpp, thiscall, ret 4; the argument is not read).
pub(crate) unsafe extern "thiscall" fn construct_reserve_comp(this: usize, _unused: u32) -> usize {
    exe::new_comp(this);
    write_usize(this, 0x96ef54); // the ReserveComp vtable
    write_usize(this + RESERVE_COMP_UNDER21_INT, 0);
    write_usize(this + RESERVE_COMP_B_INT, 0);
    find_game_cd(0x7e603c, 0x7e607f);
    covered!("rx11_12 reserve competition built");
    write_usize(this + league::COMPETITION, key_comp_record(KEY_CLUB_COMP_RESERVE)); // rx11_12: the reserve record
    this
}

/// Comparer for `construct_reserve_comp`: it builds the object (and may wait for the CD), so only the original runs;
/// then the plan: the vtable, the reserve record and no sub-competition.
pub(crate) unsafe extern "thiscall" fn compare_construct_reserve_comp(this: usize, unused: u32) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_CONSTRUCT_RESERVE_COMP)(this, unused);
    let record = key_comp_record(KEY_CLUB_COMP_RESERVE);
    SCOREBOARD.record(r == this && read_usize(this) == 0x96ef54 && read_usize(this + league::COMPETITION) == record
        && read_usize(this + RESERVE_COMP_B_INT) == 0 && read_usize(this + RESERVE_COMP_UNDER21_INT) == 0,
        || format!("construct_reserve_comp: vtable {:#x}, competition {:#x} (plan {:#x}), subs {:#x}/{:#x}", read_usize(this),
            read_usize(this + league::COMPETITION), record, read_usize(this + RESERVE_COMP_B_INT), read_usize(this + RESERVE_COMP_UNDER21_INT)));
    r
}

// ---------- rx13_5: the grammatical gender of an injury type's name (injury.cpp) ----------

/// The gender class of each injury type's name (0..=0x4c) in language 9, read from the original's jump table
/// 0x63074c (3 and 2 for a few names, 0 for none).
const INJURY_NAME_GENDER_LANGUAGE_9: [u8; 0x4d] = [
    1, 1, 1, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1,
    1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 3, 3, 1, 1, 0, 1, 0, 1, 1, 1,
    1, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 1, 1, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1,
];
/// The same in language 3 (the jump table 0x630880).
const INJURY_NAME_GENDER_LANGUAGE_3: [u8; 0x4d] = [
    2, 2, 1, 2, 2, 1, 0, 0, 1, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 0, 0, 2, 2, 2,
    1, 2, 2, 2, 4, 1, 0, 2, 0, 2, 1, 2, 1, 2, 2, 2, 2, 1, 1, 2, 1, 2, 1, 2, 2, 0,
    2, 0, 2, 0, 0, 1, 2, 2, 2, 1, 2, 1, 1, 2, 2, 2, 1, 2, 0, 2, 0, 1, 1, 1, 2,
];
/// The same in language 5 (the jump table 0x6309b4).
const INJURY_NAME_GENDER_LANGUAGE_5: [u8; 0x4d] = [
    1, 2, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 2, 2, 1, 2, 1,
    1, 3, 1, 4, 1, 1, 2, 1, 2, 1, 1, 2, 2, 2, 2, 1, 2, 4, 2, 2, 1, 1, 1, 2, 1, 1,
    1, 2, 1, 1, 2, 1, 1, 1, 1, 2, 1, 2, 4, 2, 1, 1, 2, 2, 2, 2, 1, 1, 2, 2, 2,
];

/// rule: the gender class of an injury's name, which picks the article of the news text: in languages 9, 3 and 5 each
/// injury type has its own (a type out of the table, 1); in any other language, 0
///
/// `injury_get_type_name_gender(kind)` (the type as a signed byte), by the language (`exe::langlib_get_language`):
/// 9, 3 or 5, the type's entry in `INJURY_NAME_GENDER_LANGUAGE_9`, `_3` or `_5`, and 1 for a type outside 0..=0x4c
/// (negative too: the original's unsigned compare); otherwise 0. Only the low byte is the result; `this` (the injury
/// object) is not read.
/// Original: `Injury::get_type_name_gender` (0x6306e0, injury.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn injury_get_type_name_gender(_this: usize, kind: u32) -> u32 {
    covered!("rx13_5 injury name gender");
    // ponytail: the original asks for the language up to three times; the getter has no side effect, once is the same
    let table = match exe::langlib_get_language() {
        LANGUAGE_9 => &INJURY_NAME_GENDER_LANGUAGE_9,
        LANGUAGE_3 => &INJURY_NAME_GENDER_LANGUAGE_3,
        LANGUAGE_5 => &INJURY_NAME_GENDER_LANGUAGE_5,
        _ => return 0, // rx13_5: no gender
    };
    table.get(kind as u8 as i8 as i32 as u32 as usize).copied().unwrap_or(1) as u32
}

/// Comparer for `injury_get_type_name_gender`: the low byte, side by side.
pub(crate) unsafe extern "thiscall" fn compare_injury_get_type_name_gender(this: usize, kind: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_INJURY_GET_TYPE_NAME_GENDER)(this, kind);
    let n = injury_get_type_name_gender(this, kind);
    SCOREBOARD.record(r as u8 == n as u8, || format!("injury_get_type_name_gender({}) original {} rust {}", kind as u8 as i8, r as u8, n as u8));
    r
}

// ---------- rx13_7: clearing a contract's grievances and event flags (staff_contracts.cpp) ----------

/// rule: a person's grievances (the given bits) are cleared; then the transfer request is withdrawn if no grievance
/// still justifies it, and the opinion links tied to those grievances are removed
///
/// The contract's `grievances()` lose `bits` (the old value kept); the withdrawal check
/// (`exe::staff_contract_check_transfer_request_withdrawal`(contract, old grievances)); then the person of the contract
/// (`staff_at` of the id at +0, read again after the check) loses the opinion links of `bits`
/// (`exe::staff_remove_opinion_link`(person, bits), cdecl).
/// Original: `STAFF_CONTRACT::clear_grievances` (0x8674e0, staff_contracts.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn staff_contract_clear_grievances(this: usize, bits: u32) {
    covered!("rx13_7 grievances cleared");
    let contract = Contract(this);
    let old = contract.grievances();
    contract.set_grievances(old & !bits); // rx13_7: the bits cleared
    exe::staff_contract_check_transfer_request_withdrawal(contract, old);
    let person = staff_at(read_i32(this) as isize); // +0: the person's id
    exe::staff_remove_opinion_link(person, bits as i32);
}

/// rule: the given event flag bits of a contract are cleared
///
/// The contract's `flags()` lose `bits`.
/// Original: `STAFF_CONTRACT::clear_flags` (0x8676d0, staff_contracts.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn staff_contract_clear_flags(this: usize, bits: u32) {
    covered!("rx13_7 flags cleared");
    let contract = Contract(this);
    contract.set_flags(contract.flags() & !bits); // rx13_7: the flag bits cleared
}

/// Only the original: the withdrawal check and the opinion links may post news and change other people, so it cannot
/// run twice. In the comparison mode the post-match gate of 0x8674e0 (`POS_PROLOGUES`) is installed first and keeps
/// the address, so this comparer is not installed there.
pub(crate) unsafe extern "thiscall" fn compare_staff_contract_clear_grievances(this: usize, bits: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_STAFF_CONTRACT_CLEAR_GRIEVANCES)(this, bits)
}

/// Comparer for `staff_contract_clear_flags`: side by side over the flags dword. In the comparison mode the post-match
/// gate of 0x8676d0 is installed first and keeps the address (as for 0x8674e0).
pub(crate) unsafe extern "thiscall" fn compare_staff_contract_clear_flags(this: usize, bits: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_STAFF_CONTRACT_CLEAR_FLAGS);
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&[(this + contract::FLAGS, 4)], || o(this, bits), || staff_contract_clear_flags(this, bits));
    SCOREBOARD.record(equal, || format!("staff_contract_clear_flags({:#x}) original {:x?} rust {:x?}", bits, mo, mr));
}

// ---------- rx13_10: the fate news text of the English Third Division (eng_third.cpp) ----------

/// "{club} win promotion" (the play-off winner).
const ENG_THIRD_PROMOTION_TEXT: usize = 0x989c18;

/// Whether an English Third Division fate gets the promotion headline: outcome (byte) 1 in the play-off (stage byte 0)
/// without a news object.
fn eng_third_promotion_headline(outcome: u32, stage: u32, news: u32) -> bool {
    outcome as u8 == 1 && stage as u8 == 0 && news == 0
}

/// rule: the English Third Division news of a club's fate: the play-off winner, without the full news, gets "{club} win
/// promotion"; every other fate, the base competition text
///
/// `EngThird::build_fate_news_text(club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)` (10 dwords, ret 0x28):
/// `eng_third_promotion_headline`, the headline (`fate_headline` with only the club's words and link); otherwise the
/// base text (`fate_base_text`) with the stage as passed.
/// Original: `EngThird::build_fate_news_text` (0x5785b0, eng_third.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn eng_third_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    if eng_third_promotion_headline(outcome, stage, news) {
        covered!("rx13_10 third division promotion headline");
        return fate_headline(text, club_id, read_usize(this + 4), competition::SHORT_NAME, ENG_THIRD_PROMOTION_TEXT, false, false);
    }
    fate_base_text(this, club_id, outcome, stage as i32, a4, a5, a6, a8, news, text) // rx13_10: the base text
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_eng_third_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_ENG_THIRD_BUILD_FATE_NEWS_TEXT);
    compare_fate_text("eng_third_build_fate_news_text", eng_third_promotion_headline(outcome, stage, news), club_id, outcome, stage, news, text,
        || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| eng_third_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t));
}

// ---------- rx15_2: the human manager's tactic slot constructor (human_manager.cpp) ----------

/// Builds one tactic slot of a human manager record: only the Formation block at its start (`formation_new`: the
/// default 4-4-2 named "Uninitialised"); the rest of the slot is left as it is. Returns the slot.
/// Original: `HUMAN_TACTIC_SLOT::HUMAN_TACTIC_SLOT` (0x5fb720, human_manager.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn construct_human_tactic_slot(this: usize) -> usize {
    covered!("rx15_2 human tactic slot");
    formation_new(this); // rx15_2: the slot's formation
    this
}

/// Comparer for `construct_human_tactic_slot`: side by side over the whole slot.
pub(crate) unsafe extern "thiscall" fn compare_construct_human_tactic_slot(this: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_CONSTRUCT_HUMAN_TACTIC_SLOT);
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(&[(this, HUMAN_TACTIC_SLOT_SIZE as usize)], || o(this), || construct_human_tactic_slot(this));
    SCOREBOARD.record(same && r == n, || format!("HUMAN_TACTIC_SLOT::HUMAN_TACTIC_SLOT({:#x}): {:?}", this, first_differences(&mo, &mr)));
    r
}

// ---------- rx14_5: the cup stage scalar deleting destructor ----------

/// The scalar deleting destructor of a cup knockout stage: `Cup_Stage::~Cup_Stage` (0x523300),
/// called through its detour, and, with bit 0 of `flags`, the object (`delete_through`). Returns the object.
/// Runs in the career whenever a knockout stage is deleted (vtable 0x969468, slot 0).
/// Original: `Cup_Stage::scalar_deleting_destructor` (0x5230c0, cup_stage.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_cup_stage(this: usize, flags: u32) -> usize {
    covered!("rx14_5 cup stage scalar delete");
    delete_through(this, flags, 0x523300) // rx14_5: the stage
}

/// Comparers of the scalar deleting destructors: they free memory (they cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_delete_cup_stage(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_CUP_STAGE)(this, flags)
}

// rx04_3: loading a language from language.ldb, the library's setup and shutdown (Langlib.cpp).

/// "Setup not yet called".
pub(crate) const LANGLIB_SETUP_NOT_CALLED: usize = 0x9ed828;
/// "File is not a database file".
const LANGLIB_NOT_A_DATABASE: usize = 0x9ed8c0;
/// "Requested language not found in database".
const LANGLIB_LANGUAGE_NOT_FOUND: usize = 0x9ed894;
/// "Unable to allocate memory for language".
const LANGLIB_NO_MEMORY: usize = 0x9ed86c;
/// "Changing Language" (the progress message).
const LANGLIB_CHANGING_LANGUAGE: usize = 0x9ed8fc;
/// The mark language.ldb starts with when it was written big-endian (`utils_read_file_format_marker`).
const LANGLIB_SWAPPED_MARKER: u32 = 0xf1fffff1;
/// The import slot of GetKeyboardLayout (user32).
const IAT_GET_KEYBOARD_LAYOUT: usize = 0x9671d8;
/// `LANGLIB_ENTRY::LANGLIB_ENTRY` and `LANGLIB_ENTRY::~LANGLIB_ENTRY`, given to the C runtime's array helpers.
pub(crate) const LANGLIB_ENTRY_NEW: usize = 0x66f4c0;
pub(crate) const LANGLIB_ENTRY_DROP: usize = 0x66ea10;

/// Reads one dword of language.ldb, byte-swapped when the file is big-endian.
unsafe fn langlib_read_word(file: usize, swap: bool, to: usize) {
    exe::crt_fread(to, 4, 1, file);
    if swap {
        write_u32(to, read_u32(to).swap_bytes());
    }
}

/// Destroys the language table (each entry's strings, then the array) and clears `G_LANGLIB_TABLE`. Returns what
/// `operator delete` leaves in eax, or 0 without a table (`langlib_shutdown` returns it).
unsafe fn langlib_free_table() -> u32 {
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

/// A new table of `G_LANGLIB_ENTRY_COUNT` empty entries (the count in the dword before it) in `G_LANGLIB_TABLE`;
/// false without memory (the table then 0).
unsafe fn langlib_new_table() -> bool {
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
unsafe fn langlib_read_entry(file: usize, e: usize, swap: bool) {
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
unsafe fn langlib_state_digest() -> u64 {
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

/// The game language a Windows keyboard layout suggests (its primary language and, for English, Spanish and
/// Portuguese, the sublanguage): US English 1, other English 0, French 2, German 3, Italian 4, Spanish 5 (Mexican 18),
/// Danish 6, Dutch 7, Norwegian 8, Portuguese 9 (Brazilian 17), Swedish 10, Japanese 11, Korean 12, Polish 13,
/// Russian 14; any other 0.
fn langlib_language_of_keyboard(layout: u32) -> i32 {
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
    let da = langlib_state_digest();
    SCOREBOARD.record(a == b && da == db, || format!("langlib_setup: original {} state {:#x} rust {} state {:#x}", a, da, b, db));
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

// rx04_4: whether a language is available, and the language table entry's constructor and destructor (Langlib.cpp).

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
