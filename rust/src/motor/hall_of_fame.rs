use super::*;

/// Puts a human manager's score in the calendar year table (0) of the hall of fame.
///
/// `HallOfFame::add_calendar_year_entry(staff, score)`. Without a person, the game's error box (line 0xff) and 0; a
/// person who is not one of the 16 human managers gives 0; otherwise `try_add_entry` with table 0.
/// Original: `HallOfFame::add_calendar_year_entry` (0x5ef270, hall_of_fame.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn add_calendar_year_entry(this: u32, staff: u32, score: u32) -> u32 {
    if staff == 0 {
        show_error_at(hall_of_fame_consts::HALL_OF_FAME_CPP, 0xff);
        return 0;
    }
    if !is_human_manager_row(staff) {
        return 0;
    }
    covered!("mwg_7 calendar year entry");
    hall_of_fame_try_add(this, 0, staff, score) // mwg7: the calendar year table
}

/// Comparer for `add_calendar_year_entry`.
pub(crate) unsafe extern "thiscall" fn compare_add_calendar_year_entry(this: u32, staff: u32, score: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_ADD_CALENDAR_YEAR_ENTRY as u32);
    compare_hall_of_fame_entry(this, staff, "add_calendar_year_entry", || o(this, staff, score), || add_calendar_year_entry(this, staff, score))
}

/// Puts a human manager's score in the hall of fame table of a league's nation.
///
/// `HallOfFame::add_league_entry(staff, nation_id, score)`. Without a person or with a nation id outside the nation
/// table (`G_NATION_COUNT`), the game's error box (line 0x11b) and 0; a person who is not one of the 16 human managers
/// gives 0. The table is the position (1..27) of the nation in `LEAGUE_NATIONS`.
/// fix (DEFEITOS_DO_ORIGINAL 0x5ef330, 0x5ef93b): for any other nation the original goes on with table −1, which
/// `try_add_entry` refuses with its error box (line 0x13b) at every season's end of a manager there. No table, no entry.
/// Original: `HallOfFame::add_league_entry` (0x5ef330, hall_of_fame.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn add_league_entry(this: u32, staff: u32, nation_id: i32, score: u32) -> u32 {
    if staff == 0 || nation_id < 0 || nation_id > read_i32(G_NATION_COUNT) - 1 {
        show_error_at(hall_of_fame_consts::HALL_OF_FAME_CPP, 0x11b);
        return 0;
    }
    if !is_human_manager_row(staff) {
        return 0;
    }
    covered!("mwg_7 league entry");
    let table = hall_of_fame_consts::LEAGUE_NATIONS
        .iter()
        .position(|&k| nation_id == read_i32(k)); // mwg7: the league's table
    let Some(table) = table else {
        fixed!("0x5ef330", "nation {} has no hall of fame table: no entry (the original would show an error box)", nation_id);
        return 0;
    };
    hall_of_fame_try_add(this, table as u32 + 1, staff, score)
}

/// Comparer for `add_league_entry`.
pub(crate) unsafe extern "thiscall" fn compare_add_league_entry(this: u32, staff: u32, nation_id: i32, score: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, i32, u32) -> u32>(IDX_ADD_LEAGUE_ENTRY as u32);
    compare_hall_of_fame_entry(this, staff, "add_league_entry", || o(this, staff, nation_id, score), || add_league_entry(this, staff, nation_id, score))
}

/// Puts a manager's score in one of the 28 hall of fame tables when it beats the lowest entry, and keeps the table
/// sorted.
///
/// `HallOfFame::try_add_entry(table, staff, score)` (the table is read as a byte). A table outside 0..27 or no person
/// shows the game's error box (line 0x13b) and gives 0. A score of 0, or not above the last (100th) entry's, gives 0.
/// The new entry: the manager's name (`exe::database_format_staff_name`, style 1, 50 characters), "club/nation" from
/// his club (`.club_job()`) and national team (`.national_job()`) names (`exe::club_get_national_team_name`), the one
/// he has, or "No Club/Nation"; the time stamp (time(0)), the score, the game's random seed (`G_GAME_RANDOM_SEED`) and
/// today. An entry among the first 99 with the same name, seed and date is a repeat: 0. Otherwise the new entry
/// replaces the last one, the table is sorted again (qsort with `hall_of_fame_compare_entries`: score high to low,
/// then older first) and 1 is returned.
/// Original: `HallOfFame::try_add_entry` (0x5ef5e0, hall_of_fame.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn try_add_entry(this: u32, table: u32, staff: u32, score: u32) -> u32 {
    use hall_of_fame_consts as hf;
    let mut today = [0u8; 8];
    exe::date_date_54a110(today.as_mut_ptr() as u32);
    let t = table as u8 as i8;
    if !(0..=0x1b).contains(&t) || staff == 0 {
        show_error_at(hf::HALL_OF_FAME_CPP, 0x13b);
        return 0;
    }
    let base = this + t as u32 * hf::TABLE_SIZE;
    let last = base + (hf::ENTRIES - 1) * hf::ENTRY_SIZE;
    if score == 0 || score <= read_u32(last + hf::SCORE) {
        return 0;
    }
    covered!("mwg_7 entry beats the last one");
    let strncpy: unsafe extern "C" fn(*mut u8, *const u8, u32) -> u32 = core::mem::transmute(hf::STRNCPY as usize);
    let team: unsafe extern "C" fn(u32) -> u32 = core::mem::transmute(hf::TIME_FN as usize);
    let mut text = [0u8; 200];
    let mut name = [0u8; hf::NAME_LEN as usize];
    let mut club_text = [0u8; hf::NAME_LEN as usize];
    exe::database_format_staff_name(staff, text.as_mut_ptr() as u32, 200, 1);
    strncpy(name.as_mut_ptr(), text.as_ptr(), hf::NAME_LEN as u32);
    name[(hf::NAME_LEN - 1) as usize] = 0;
    let person = Staff(staff);
    let mut club_name = [0u8; 200];
    let mut nation_name = [0u8; 200];
    if !person.club_job().is_null() {
        exe::club_get_national_team_name(person.club_job(), 0u32, club_name.as_mut_ptr() as u32, 200, 1, 1);
    }
    if !person.national_job().is_null() {
        exe::club_get_national_team_name(person.national_job(), 0u32, nation_name.as_mut_ptr() as u32, 200, 1, 1);
    }
    let (c, n) = (club_name.as_ptr() as u32, nation_name.as_ptr() as u32);
    let out = text.as_mut_ptr() as u32;
    match (club_name[0] != 0, nation_name[0] != 0) {
        (true, true) => {
            let format: unsafe extern "C" fn(u32, u32, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF as usize);
            format(out, hf::CLUB_AND_NATION, c, n);
        }
        (true, false) => {
            strncpy(text.as_mut_ptr(), club_name.as_ptr(), 200);
        }
        (false, true) => {
            strncpy(text.as_mut_ptr(), nation_name.as_ptr(), 200);
        }
        (false, false) => {
            let translate: unsafe extern "C" fn(u32, u32, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF as usize);
            translate(out, hf::NO_CLUB_OR_NATION);
        }
    }
    strncpy(club_text.as_mut_ptr(), text.as_ptr(), hf::NAME_LEN as u32);
    club_text[(hf::NAME_LEN - 1) as usize] = 0;
    let stamp = team(0);
    let seed = read_u32(G_GAME_RANDOM_SEED);
    let mut tmp = [0u8; 8];
    exe::date_operator_3d(today.as_mut_ptr() as u32, tmp.as_mut_ptr() as u32, G_CURRENT_DATE);
    let same_name = |e: u32| {
        let mut k = 0;
        loop {
            let (a, b) = (read_u8(e + k), name[k as usize]);
            if a != b {
                return false;
            }
            if a == 0 {
                return true;
            }
            k += 1;
        }
    };
    for i in 0..hf::ENTRIES - 1 {
        let e = base + i * hf::ENTRY_SIZE;
        if same_name(e) && read_u32(e + hf::SEED) == seed && read_u16(e + hf::DATE + 2) == u16::from_le_bytes([today[2], today[3]])
            && read_u16(e + hf::DATE) == u16::from_le_bytes([today[0], today[1]]) {
            covered!("mwg_7 repeated entry");
            return 0;
        }
    }
    core::ptr::copy_nonoverlapping(name.as_ptr(), last as *mut u8, hf::NAME_LEN as usize);
    core::ptr::copy_nonoverlapping(club_text.as_ptr(), (last + hf::CLUB) as *mut u8, hf::NAME_LEN as usize);
    write_u32(last + hf::TIME, stamp);
    write_u32(last + hf::SCORE, score); // mwg7: the entry's score
    write_u32(last + hf::SEED, seed);
    exe::date_operator_3d(last + hf::DATE, tmp.as_mut_ptr() as u32, today.as_ptr() as u32);
    exe::crt_qsort(base, hf::ENTRIES as u32, hf::ENTRY_SIZE as u32, hf::COMPARE_ENTRIES);
    1
}

/// Comparer for `try_add_entry`: side by side over the 28 tables.
pub(crate) unsafe extern "thiscall" fn compare_try_add_entry(this: u32, table: u32, staff: u32, score: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u32>(IDX_TRY_ADD_ENTRY as u32);
    let regions = [(this, hall_of_fame_consts::TABLES * hall_of_fame_consts::TABLE_SIZE)];
    let (r, n, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, table, staff, score), || try_add_entry(this, table, staff, score));
    SCOREBOARD.record(equal && r == n, || {
        let (a, b) = (&mo.0[0].1, &mr.0[0].1);
        let k = (0..a.len()).find(|&k| a[k] != b[k]).unwrap_or(0);
        format!("try_add_entry(table {}, staff {:x}, score {}) original={} rust={}, tables differ from byte {:#x}", table as u8 as i8, staff, score, r, n, k)
    });
    r
}

/// `try_add_entry` through the exe (the detour runs its comparer in comparison mode).
pub(crate) unsafe fn hall_of_fame_try_add(this: u32, table: u32, staff: u32, score: u32) -> u32 {
    exe::halloffame_try_add_entry(this, table, staff, score)
}

/// Whether the person is one of the 16 human managers (the last 16 staff rows).
pub(crate) unsafe fn is_human_manager_row(staff: u32) -> bool {
    read_i32(staff) >= read_i32(G_STAFF_COUNT) - 16
}

/// Comparer of the hall of fame entry routines: side by side over the 28 tables when the person is a human manager
/// (otherwise nothing is written and the return value is compared).
pub(crate) unsafe fn compare_hall_of_fame_entry(this: u32, staff: u32, what: &str, original: impl FnOnce() -> u32, copy: impl FnOnce() -> u32) -> u32 {
    use hall_of_fame_consts as hf;
    if staff == 0 || !is_human_manager_row(staff) {
        let r = original();
        let n = copy();
        SCOREBOARD.record(r == n, || format!("{}(staff {:x}) original={} rust={}", what, staff, r, n));
        return r;
    }
    let regions = [(this, hf::TABLES * hf::TABLE_SIZE)];
    let (r, n, equal, mo, mr) = crate::comparison::side_by_side(&regions, original, copy);
    SCOREBOARD.record(equal && r == n, || {
        let (a, b) = (&mo.0[0].1, &mr.0[0].1);
        let k = (0..a.len()).find(|&k| a[k] != b[k]).unwrap_or(0);
        format!("{}(staff {:x}) original={} rust={}, tables differ from byte {:#x}", what, staff, r, n, k)
    });
    r
}

/// Reads `hall_of_fame.bin` into the 28 hall of fame tables; returns 1, or 0 when the file is missing or bad.
///
/// `HallOfFame::load()`: opens the file ("rb"); missing: 0 with no box. Reads the 5-byte header (failing: the "Error"
/// box, hall_of_fame.cpp line 0x1c0), checks the magic dword 0x3abfb2 (0x1c8) and the version byte 1 (0x1d0); these
/// close the file and return 0. Then the tables (`hall_of_fame_consts`, 28 × 12000 = 0x52080 bytes, into `this`; 0x1d8),
/// the checksum dword (0x1e1) and the unscrambling with its check (`hall_of_fame_unscramble_and_check`; 0x1ea): any of
/// these failing shows the box, clears the whole table, closes the file and returns 0. Otherwise the file is closed and
/// it returns 1. Called once by the constructor `HallOfFame::HallOfFame` (0x5ef0b0), which writes a new file when it
/// fails.
/// Original: `HallOfFame::load` (0x5efaa0, hall_of_fame.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn hall_of_fame_load(this: u32) -> u32 {
    use hall_of_fame_consts as hf;
    const BYTES: u32 = (hf::TABLES * hf::TABLE_SIZE) as u32;
    let file = exe::crt_fopen(0x9ce450u32, 0x98f928u32); // "hall_of_fame.bin", "rb"
    if file == 0 {
        return 0;
    }
    let failed = |row: u32, clear: bool| {
        show_error_at(hf::HALL_OF_FAME_CPP, row);
        if clear {
            core::ptr::write_bytes(this as *mut u8, 0, BYTES as u32 as usize);
        }
        exe::crt_fclose(file);
        0
    };
    let mut header = [0u8; 5];
    if exe::crt_fread(header.as_mut_ptr() as u32, 5, 1, file) != 1 {
        return failed(0x1c0, false);
    }
    if read_u32(header.as_ptr() as u32) != 0x3abfb2 {
        return failed(0x1c8, false); // not a hall of fame file
    }
    if header[4] != 1 {
        return failed(0x1d0, false); // another version
    }
    if exe::crt_fread(this, BYTES, 1, file) != 1 {
        return failed(0x1d8, true);
    }
    let mut checksum = 0u32;
    if exe::crt_fread(&mut checksum as *mut u32 as u32, 4, 1, file) != 1 {
        return failed(0x1e1, true);
    }
    let check: unsafe extern "C" fn(u32, i32, u32) -> u32 = core::mem::transmute(FN_HALL_OF_FAME_UNSCRAMBLE_AND_CHECK as usize);
    if check(this, BYTES as i32, checksum) == 0 {
        return failed(0x1ea, true); // sx12_7: a bad checksum
    }
    covered!("sx12_7 hall of fame loaded");
    exe::crt_fclose(file);
    1
}

/// Unscrambles a hall of fame buffer in place and tells whether its byte sum matches the checksum.
///
/// `hall_of_fame_unscramble_and_check(buffer, length, checksum)`: a null buffer or a negative length shows the "Error"
/// box (hall_of_fame.cpp line 0x39f) and returns 0. From the last byte down (i = length − 1 .. 0), it swaps the bytes
/// at key[i mod 480] mod length and key[(i + 1) mod 480] mod length (the key dwords at 0x9cdc88, signed remainders);
/// then XORs each byte i with the low byte of key[i mod 480] and adds the result to a sum. Returns 1 when the sum
/// equals the checksum, else 0.
/// Original: `hall_of_fame_unscramble_and_check` (0x5f0680, hall_of_fame.cpp, cdecl).
pub(crate) unsafe extern "C" fn hall_of_fame_unscramble_and_check(buffer: u32, length: i32, checksum: u32) -> u32 {
    if buffer == 0 || length < 0 {
        show_error_at(hall_of_fame_consts::HALL_OF_FAME_CPP, 0x39f);
        return 0;
    }
    let key = |i: u32| read_i32(HALL_OF_FAME_KEY + 4 * (i % 0x1e0) as u32);
    let mut i = length - 1;
    while i >= 0 {
        let a = buffer + (key(i as u32) % length) as u32;
        let b = buffer + (key(i as u32 + 1) % length) as u32;
        let t = read_u8(a);
        write_u8(a, read_u8(b));
        write_u8(b, t);
        i -= 1;
    }
    let mut sum = 0u32;
    for i in 0..length as u32 {
        let v = read_u8(buffer + i as u32) ^ key(i) as u8;
        write_u8(buffer + i as u32, v); // sx12_7: the unscrambled byte
        sum = sum.wrapping_add(v as u32);
    }
    covered!("sx12_7 hall of fame unscrambled");
    (sum == checksum) as u32
}

/// Orders two hall of fame entries for qsort: the higher score (`hall_of_fame_consts::SCORE`, unsigned) first, then
/// the older time stamp (`hall_of_fame_consts::TIME`, signed) first; equal: 0. A null a gives 1 and a null b -1.
/// Original: `hall_of_fame_compare_entries` (0x5f0620, hall_of_fame.cpp, cdecl).
pub(crate) unsafe extern "C" fn hall_of_fame_compare_entries(a: u32, b: u32) -> i32 {
    use hall_of_fame_consts as hf;
    if a == 0 {
        return 1;
    }
    if b == 0 {
        return -1;
    }
    let (sa, sb) = (read_u32(a + hf::SCORE), read_u32(b + hf::SCORE));
    if sa < sb {
        return 1;
    }
    if sa > sb {
        return -1;
    }
    covered!("sx12_7 hall of fame equal scores");
    let (ta, tb) = (read_i32(a + hf::TIME), read_i32(b + hf::TIME));
    if tb < ta {
        1
    } else if ta >= tb {
        0
    } else {
        -1 // sx12_7: the older entry first
    }
}

/// Comparer for `hall_of_fame_load`: the original loads into the table; when it succeeds the copy loads the same file
/// into a buffer of its own and the two tables and returns are compared. A failed load (missing file or the "Error"
/// box): only the original.
pub(crate) unsafe extern "thiscall" fn compare_hall_of_fame_load(this: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_HALL_OF_FAME_LOAD as u32)(this);
    if r == 0 {
        return r;
    }
    let bytes = hall_of_fame_consts::TABLES * hall_of_fame_consts::TABLE_SIZE;
    let mut copy = vec![0u8; bytes as usize];
    let n = hall_of_fame_load(copy.as_mut_ptr() as u32);
    let original = core::slice::from_raw_parts(this as *const u8, bytes as usize);
    let first = original.iter().zip(copy.iter()).position(|(x, y)| x != y);
    SCOREBOARD.record(r == n && first.is_none(), || format!("HallOfFame::load original {} rust {}, first different byte {:?}", r, n, first));
    r
}

/// Comparer for `hall_of_fame_unscramble_and_check`: the buffer and the return, side by side. A null buffer or a
/// negative length (the "Error" box): only the original.
pub(crate) unsafe extern "C" fn compare_hall_of_fame_unscramble_and_check(buffer: u32, length: i32, checksum: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, i32, u32) -> u32>(IDX_HALL_OF_FAME_UNSCRAMBLE_AND_CHECK as u32);
    if buffer == 0 || length < 0 {
        return o(buffer, length, checksum);
    }
    let (r, n, equal, mo, mr) = crate::comparison::side_by_side(&[(buffer as usize as u32, length as u32 as usize as u32)], || o(buffer, length, checksum),
        || hall_of_fame_unscramble_and_check(buffer, length, checksum));
    SCOREBOARD.record(equal && r == n, || format!("hall_of_fame_unscramble_and_check({}) original {} rust {}: {:?}", length, r, n, first_differences(&mo, &mr)));
    r
}

/// Comparer for `hall_of_fame_compare_entries`: the return, side by side (the routine only reads).
pub(crate) unsafe extern "C" fn compare_hall_of_fame_compare_entries(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_HALL_OF_FAME_COMPARE_ENTRIES as u32)(a, b);
    let n = hall_of_fame_compare_entries(a, b);
    SCOREBOARD.record(r == n, || format!("hall_of_fame_compare_entries({:#x}, {:#x}) original {} rust {}", a, b, r, n));
    r
}


/// The 480 dwords of the hall of fame scrambling key.
pub(crate) const HALL_OF_FAME_KEY: u32 = 0x9cdc88;

/// Writes the hall of fame (28 tables, 0x52080 bytes) to `hall_of_fame.bin`; returns 1, or 0 after an error.
///
/// `HallOfFame::save()`: `hall_of_fame.bin` opened "wb"; failing: the box with the translated "Error saving to disk" and
/// its message (0x9ce464) and 0. The header (the magic dword 0x3abfb2 and the version byte 1, 5 bytes; failing: the
/// "Error" box, hall_of_fame.cpp line 0x294, the file closed, 0). A null `this`: the boxes of lines 0x375 and 0x29c,
/// closed, 0. The table is scrambled in place: each byte i is added (unscrambled) to the checksum and XORed with the
/// low byte of the key dword i mod 480 (0x9cdc88); then for i from 0 up, the bytes at key[i mod 480] mod 0x52080 and
/// key[(i + 1) mod 480] mod 0x52080 (signed remainders) are swapped. The scrambled table is written (failing: line
/// 0x2a4), then the checksum (0x2ac), each failing with the file closed and 0; the table is unscrambled and checked
/// again (`hall_of_fame_unscramble_and_check`; failing: 0x2b4, closed, 0). The file closed, 1. Called by the game save
/// (0x82e430), the hall of fame screen (0x825cc0) and the constructor when the load fails. Defect of the original: a
/// failed write of the table or the checksum leaves the table in memory scrambled.
/// Original: `HallOfFame::save` (0x5f00c0, hall_of_fame.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn hall_of_fame_save(this: u32) -> u32 {
    use hall_of_fame_consts as hf;
    const BYTES: u32 = hf::TABLES * hf::TABLE_SIZE;
    let file = exe::crt_fopen(0x9ce450u32, 0x9a7f28u32); // "hall_of_fame.bin", "wb"
    if file == 0 {
        let text: unsafe extern "C" fn(u32, u32, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF as usize);
        let (mut title, mut message) = ([0u8; 0x200], [0u8; 0x200]);
        text(title.as_mut_ptr() as u32, 0x9ce4e4); // "Error saving to disk"
        text(message.as_mut_ptr() as u32, 0x9ce464);
        exe::gui_show_message_box(title.as_ptr() as u32, message.as_ptr() as u32, 0);
        return 0;
    }
    let failed = |row: u32| {
        show_error_at(hf::HALL_OF_FAME_CPP, row);
        exe::crt_fclose(file);
        0
    };
    let mut header = [0xb2u8, 0xbf, 0x3a, 0x00, 1]; // the magic 0x3abfb2 and the version 1
    if exe::crt_fwrite(header.as_mut_ptr() as u32, 5, 1, file) != 1 {
        return failed(0x294);
    }
    if this == 0 {
        show_error_at(hf::HALL_OF_FAME_CPP, 0x375);
        return failed(0x29c);
    }
    let key = |i: u32| read_i32(0x9cdc88 + 4 * (i % 0x1e0)); // the 480 key dwords
    let mut checksum = 0u32;
    for i in 0..BYTES {
        let b = read_u8(this + i);
        checksum = checksum.wrapping_add(b as u32); // sx12b_5: the checksum of the plain bytes
        write_u8(this + i, b ^ key(i) as u8);
    }
    for i in 0..BYTES {
        let a = this.wrapping_add((key(i) % BYTES as i32) as u32);
        let b = this.wrapping_add((key(i + 1) % BYTES as i32) as u32);
        let t = read_u8(a);
        write_u8(a, read_u8(b));
        write_u8(b, t);
    }
    if exe::crt_fwrite(this, BYTES as u32, 1, file) != 1 {
        return failed(0x2a4);
    }
    if exe::crt_fwrite(&mut checksum as *mut u32 as u32, 4, 1, file) != 1 {
        return failed(0x2ac);
    }
    let check: unsafe extern "C" fn(u32, i32, u32) -> u32 = core::mem::transmute(FN_HALL_OF_FAME_UNSCRAMBLE as usize);
    if check(this, BYTES as i32, checksum) == 0 {
        return failed(0x2b4);
    }
    covered!("sx12b_5 hall of fame saved");
    exe::crt_fclose(file);
    1
}

/// Comparer for `hall_of_fame_save`: the original writes the file; the copy then writes it again (the same file name,
/// the same table): the file bytes, the table and the return are compared. When the original fails (a box), only the
/// original.
pub(crate) unsafe extern "thiscall" fn compare_hall_of_fame_save(this: u32) -> u32 {
    let bytes = hall_of_fame_consts::TABLES * hall_of_fame_consts::TABLE_SIZE;
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_HALL_OF_FAME_SAVE as u32)(this);
    if r == 0 {
        return r;
    }
    let written = std::fs::read("hall_of_fame.bin").unwrap_or_default();
    let table = core::slice::from_raw_parts(this as *const u8, bytes as usize).to_vec();
    let n = hall_of_fame_save(this);
    let again = std::fs::read("hall_of_fame.bin").unwrap_or_default();
    let now = core::slice::from_raw_parts(this as *const u8, bytes as usize);
    let first = written.iter().zip(again.iter()).position(|(x, y)| x != y);
    SCOREBOARD.record(r == n && written == again && table == now, || format!("HallOfFame::save original {} rust {}: file sizes {} {}, first different byte {:?}, table equal {}",
        r, n, written.len(), again.len(), first, table == now));
    r
}

/// `hall_of_fame_unscramble_and_check` (cdecl(buffer, length, checksum) -> 1/0), called through the exe so that its
/// own detour runs.
pub(crate) const FN_HALL_OF_FAME_UNSCRAMBLE: u32 = 0x5f0680;

/// Builds the hall of fame: the 2800 entries (28 tables of 100), cleared, then read from `hall_of_fame.bin`; when that
/// fails (no file or a bad one), a new file is written from the cleared tables.
///
/// `HallOfFame::HallOfFame()`: the entry constructors (`HallOfFameEntry::HallOfFameEntry`, by the vector iterator, the
/// empty destructor), the whole table zeroed (0x52080 bytes), `HallOfFame::load`, and `HallOfFame::save` when it
/// returns 0. Returns this. Called once at the program start (0x5cc773).
/// Original: `HallOfFame::HallOfFame` (0x5ef0b0, hall_of_fame.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn construct_hall_of_fame(this: u32) -> u32 {
    use hall_of_fame_consts as hf;
    exe::crt_vector_constructor_iterator(this, hf::ENTRY_SIZE as u32, (hf::TABLES * hf::ENTRIES) as u32,
        FN_HALL_OF_FAME_ENTRY_CONSTRUCTOR, 0x5a53c0u32); // the empty destructor
    core::ptr::write_bytes(this as *mut u8, 0, (hf::TABLES * hf::TABLE_SIZE) as usize);
    let load: unsafe extern "thiscall" fn(u32) -> u32 = core::mem::transmute(FN_HALL_OF_FAME_LOAD as usize);
    if load(this) == 0 {
        covered!("sx12b_3 hall of fame file written anew");
        let save: unsafe extern "thiscall" fn(u32) -> u32 = core::mem::transmute(FN_HALLOFFAME_SAVE as usize);
        save(this);
    }
    this
}

/// Builds one hall of fame entry (120 bytes): only its date (`hall_of_fame_consts::DATE`, `Date::Date` empty).
/// Returns the entry.
/// Original: `HallOfFameEntry::HallOfFameEntry` (0x5ef120, hall_of_fame.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn construct_hall_of_fame_entry(this: u32) -> u32 {
    exe::date_date_54a110(this + hall_of_fame_consts::DATE); // sx12b_3: the entry date
    this
}

/// Comparer for `construct_hall_of_fame`: the whole table and the return, side by side (the load reads the same file
/// twice; when it fails, the original writes a new file and the copy then reads it back: the table is the same).
pub(crate) unsafe extern "thiscall" fn compare_construct_hall_of_fame(this: u32) -> u32 {
    let bytes = hall_of_fame_consts::TABLES * hall_of_fame_consts::TABLE_SIZE;
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_CONSTRUCT_HALL_OF_FAME as u32);
    let (r, n, equal, mo, mr) = crate::comparison::side_by_side(&[(this as usize as u32, bytes as usize as u32)], || o(this), || construct_hall_of_fame(this));
    SCOREBOARD.record(equal && r == n, || format!("HallOfFame::HallOfFame: {:?}", first_differences(&mo, &mr)));
    r
}

/// Comparer for `construct_hall_of_fame_entry`: the entry, side by side (it runs 2800 times at the start and at each
/// hall of fame construction).
pub(crate) unsafe extern "thiscall" fn compare_construct_hall_of_fame_entry(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_CONSTRUCT_HALL_OF_FAME_ENTRY as u32);
    let (r, n, equal, mo, mr) = crate::comparison::side_by_side_light(&[(this as usize as u32, hall_of_fame_consts::ENTRY_SIZE as usize as u32)], || o(this),
        || construct_hall_of_fame_entry(this));
    SCOREBOARD.record(equal && r == n, || format!("HallOfFameEntry::HallOfFameEntry({:#x}): {:?}", this, first_differences(&mo, &mr)));
    r
}

/// `HallOfFame::load` (thiscall, eax 1/0) and `HallOfFameEntry::HallOfFameEntry`, called through the exe so that their
/// own detours run.
pub(crate) const FN_HALL_OF_FAME_LOAD: u32 = 0x5efaa0;

pub(crate) const FN_HALL_OF_FAME_ENTRY_CONSTRUCTOR: u32 = 0x5ef120;

/// Builds the 2800 entries of the hall of fame import buffer (`HALL_OF_FAME_IMPORT_BUFFER`) at program start
/// (`HallOfFameEntry::HallOfFameEntry` by the vector iterator, the empty destructor) and registers their destructor
/// with `atexit`.
/// Original: `hall_of_fame_import_buffer_init` (0x5efd00, hall_of_fame.cpp, cdecl).
pub(crate) unsafe extern "C" fn hall_of_fame_import_buffer_init() {
    exe::crt_vector_constructor_iterator(HALL_OF_FAME_IMPORT_BUFFER, 0x78, 0xaf0, 0x5ef120u32, 0x5a53c0u32); // HallOfFameEntry::HallOfFameEntry
    exe::crt_atexit(0x5efd30u32); // hall_of_fame_import_buffer_destroy
}

/// Destroys the 2800 entries of the hall of fame import buffer at program exit (the vector iterator with the empty
/// destructor).
/// Original: `hall_of_fame_import_buffer_destroy` (0x5efd30, hall_of_fame.cpp, cdecl).
pub(crate) unsafe extern "C" fn hall_of_fame_import_buffer_destroy() {
    exe::crt_vector_destructor_iterator(HALL_OF_FAME_IMPORT_BUFFER, 0x78, 0xaf0, 0x5a53c0u32);
}

/// Comparer for `hall_of_fame_import_buffer_init`: only the original (the atexit registration does not run twice).
pub(crate) unsafe extern "C" fn compare_hall_of_fame_import_buffer_init() {
    original_fn::<unsafe extern "C" fn()>(IDX_HALL_OF_FAME_IMPORT_BUFFER_INIT as u32)()
}

/// Comparer for `hall_of_fame_import_buffer_destroy`: only the original (program exit).
pub(crate) unsafe extern "C" fn compare_hall_of_fame_import_buffer_destroy() {
    original_fn::<unsafe extern "C" fn()>(IDX_HALL_OF_FAME_IMPORT_BUFFER_DESTROY as u32)()
}

/// Copies one hall of fame entry, chosen by table (0..27) and rank (0..99), into `out` (`HallOfFameEntry::operator=`);
/// returns 1. A table or rank out of range: the "Error" box (hall_of_fame.cpp line 0xe7) and 0.
/// Original: `HallOfFame::get_entry` (0x5ef130, hall_of_fame.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn hall_of_fame_get_entry(this: u32, table: i8, rank: i8, out: u32) -> u32 {
    use hall_of_fame_consts as hf;
    if !(0..hf::TABLES as i8).contains(&table) || !(0..hf::ENTRIES as i8).contains(&rank) {
        show_error_at(hf::HALL_OF_FAME_CPP, 0xe7);
        return 0;
    }
    let assign: unsafe extern "thiscall" fn(u32, u32) -> u32 = core::mem::transmute(FN_HALL_OF_FAME_ENTRY_ASSIGN as usize);
    assign(out, this + (table as u32 * hf::ENTRIES + rank as u32) * hf::ENTRY_SIZE); // sx12b_7: the chosen entry
    1
}

/// Copies a hall of fame entry: the manager name (50 bytes), the club or nation (50 bytes), the time stamp, the score,
/// the game's random seed and the date (`Date::operator=`). Returns this.
/// Original: `HallOfFameEntry::operator=` (0x5ef200, hall_of_fame.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn hall_of_fame_entry_assign(this: u32, from: u32) -> u32 {
    use hall_of_fame_consts as hf;
    core::ptr::copy(from as *const u8, this as *mut u8, hf::NAME_LEN as usize);
    core::ptr::copy((from + hf::CLUB) as *const u8, (this + hf::CLUB) as *mut u8, hf::NAME_LEN as usize);
    for field in [hf::TIME, hf::SCORE, hf::SEED] {
        write_u32(this + field, read_u32(from + field));
    }
    let mut tmp = [0u8; 8];
    exe::date_operator_3d(this + hf::DATE, tmp.as_mut_ptr() as u32, from + hf::DATE);
    covered!("sx12b_7 hall of fame entry copied");
    this
}

/// Adds an imported entry to a hall of fame table; returns 1 when it went in.
///
/// `HallOfFame::merge_entry(table, entry)`: a table out of 0..27 or a null entry: the "Error" box (line 0x18f) and 0.
/// An identical entry among the table's first 99 (all 120 bytes): 0. An entry with no score, or a score not above the
/// table's last (100th) entry (unsigned): 0. Otherwise it replaces the last entry (`HallOfFameEntry::operator=`) and
/// the table is sorted again (qsort with `hall_of_fame_compare_entries`); 1.
/// Original: `HallOfFame::merge_entry` (0x5ef970, hall_of_fame.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn hall_of_fame_merge_entry(this: u32, table: i8, entry: u32) -> u32 {
    use hall_of_fame_consts as hf;
    if !(0..hf::TABLES as i8).contains(&table) || entry == 0 {
        show_error_at(hf::HALL_OF_FAME_CPP, 0x18f);
        return 0;
    }
    let t = this + table as u32 * hf::TABLE_SIZE;
    let new = core::slice::from_raw_parts(entry as *const u8, hf::ENTRY_SIZE as usize);
    if (0..hf::ENTRIES - 1).any(|k| core::slice::from_raw_parts((t + k * hf::ENTRY_SIZE) as *const u8, hf::ENTRY_SIZE as usize) == new) {
        return 0; // already in the table
    }
    let last = t + (hf::ENTRIES - 1) * hf::ENTRY_SIZE;
    let score = read_u32(entry + hf::SCORE);
    if score == 0 || score <= read_u32(last + hf::SCORE) {
        return 0; // sx12b_7: not above the last entry
    }
    let assign: unsafe extern "thiscall" fn(u32, u32) -> u32 = core::mem::transmute(FN_HALL_OF_FAME_ENTRY_ASSIGN as usize);
    assign(last, entry);
    exe::crt_qsort(t, hf::ENTRIES as u32, hf::ENTRY_SIZE as u32, hf::COMPARE_ENTRIES);
    covered!("sx12b_7 imported entry merged");
    1
}

/// Reads a hall of fame file into the import buffer and checks it; unless `check_only`, merges its entries into the
/// tables. Returns 1, or 0 when the file is missing or bad.
///
/// `HallOfFame::import_file(path, check_only)`: a null path, the file not opened ("rb"), a short header, a magic other
/// than 0x3abfb2, a version other than 1, short tables (0x52080 bytes into `HALL_OF_FAME_IMPORT`), a short checksum or
/// a checksum that does not match after unscrambling (`hall_of_fame_unscramble_and_check`) give 0, with the "Error"
/// box (lines 0x20f, 0x218, 0x220, 0x229, 0x232, 0x23b, 0x244, 0x24d) only without `check_only`; the file is closed
/// when it was opened. Otherwise, without `check_only`, each imported entry with a time stamp above 0 (signed) is
/// merged into its table (`HallOfFame::merge_entry`, the 28 tables of 100 in order); the file closed, 1.
/// Original: `HallOfFame::import_file` (0x5efd50, hall_of_fame.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn hall_of_fame_import_file(this: u32, path: u32, check_only: u32) -> u32 {
    use hall_of_fame_consts as hf;
    let reject = |row: u32| {
        if check_only == 0 {
            show_error_at(hf::HALL_OF_FAME_CPP, row);
        }
        0
    };
    if path == 0 {
        return reject(0x20f);
    }
    let file = exe::crt_fopen(path, 0x98f928u32); // "rb"
    if file == 0 {
        return reject(0x218);
    }
    let failed = |row: u32| {
        reject(row);
        exe::crt_fclose(file);
        0
    };
    let mut header = [0u8; 5];
    if exe::crt_fread(header.as_mut_ptr() as u32, 5, 1, file) != 1 {
        return failed(0x220);
    }
    if read_u32(header.as_ptr() as u32) != 0x3abfb2 {
        return failed(0x229);
    }
    if header[4] != 1 {
        return failed(0x232);
    }
    const BYTES: u32 = hall_of_fame_consts::TABLES * hall_of_fame_consts::TABLE_SIZE;
    if exe::crt_fread(HALL_OF_FAME_IMPORT, BYTES as u32, 1, file) != 1 {
        return failed(0x23b);
    }
    let mut checksum = 0u32;
    if exe::crt_fread(&mut checksum as *mut u32 as u32, 4, 1, file) != 1 {
        return failed(0x244);
    }
    let check: unsafe extern "C" fn(u32, i32, u32) -> u32 = core::mem::transmute(FN_HALL_OF_FAME_UNSCRAMBLE_AND_CHECK as usize); // hall_of_fame_unscramble_and_check
    if check(HALL_OF_FAME_IMPORT, BYTES as i32, checksum) == 0 {
        return failed(0x24d);
    }
    if check_only == 0 {
        covered!("sx12b_7 hall of fame file imported");
        let merge: unsafe extern "thiscall" fn(u32, i8, u32) -> u32 = core::mem::transmute(FN_HALL_OF_FAME_MERGE_ENTRY as usize);
        for table in 0..hf::TABLES {
            for k in 0..hf::ENTRIES {
                let entry = HALL_OF_FAME_IMPORT + (table * hf::ENTRIES + k) * hf::ENTRY_SIZE;
                if read_i32(entry + hf::TIME) > 0 {
                    merge(this, table as i8, entry); // sx12b_7: each dated entry merged
                }
            }
        }
    }
    exe::crt_fclose(file);
    1
}

/// Writes the 28 hall of fame tables to a text file; returns 1, or 0 when the file cannot be created.
///
/// `HallOfFame::export_to_csv(path)`: the file opened "w" (failing: the "Error" box, line 0x2d4, and 0). The
/// translated "Hall of Fame" heading ("%s\n\n"); for each table its long name (`hall_of_fame_get_table_name`) as a
/// heading, then each entry with a score (rank 1..100): "%s,%s,%s,%s,%d\n" with the rank as an ordinal
/// (`utils_format_ordinal`), the manager, the club or nation, the date of its time stamp (`localtime`, `Date::set` and
/// the short weekday date string) and the score; a blank line after each table. The file closed, 1.
/// Original: `HallOfFame::export_to_csv` (0x5f0430, hall_of_fame.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn hall_of_fame_export_to_csv(this: u32, path: u32) -> u32 {
    use hall_of_fame_consts as hf;
    let mut date = [0u8; 8];
    exe::date_date_54a110(date.as_mut_ptr() as u32);
    let file = exe::crt_fopen(path, 0x99c370u32); // "w"
    if file == 0 {
        show_error_at(hf::HALL_OF_FAME_CPP, 0x2d4);
        return 0;
    }
    let fprintf: unsafe extern "C" fn(u32, u32, ...) -> i32 = core::mem::transmute(FN_9464F0 as usize);
    let text: unsafe extern "C" fn(u32, u32, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF as usize);
    let name: unsafe extern "C" fn(i8, u32, i32, u32) -> u32 = core::mem::transmute(FN_HALL_OF_FAME_GET_TABLE_NAME as usize);
    let mut line = [0u8; 0xc8];
    text(line.as_mut_ptr() as u32, 0x9ce514); // "Hall of Fame"
    fprintf(file, 0x9ce50c, line.as_ptr()); // "%s\n\n"
    for table in 0..hf::TABLES {
        name(table as i8, line.as_mut_ptr() as u32, 0xc8, 0);
        fprintf(file, 0x9ce50c, line.as_ptr());
        for rank in 1..=hf::ENTRIES {
            let entry = this + table * hf::TABLE_SIZE + (rank - 1) * hf::ENTRY_SIZE;
            let score = read_u32(entry + hf::SCORE);
            if score == 0 {
                continue;
            }
            let mut stamp = read_u32(entry + hf::TIME);
            let tm = exe::at_946c40(&mut stamp as *mut u32 as u32); // localtime
            exe::date_set(date.as_mut_ptr() as u32, read_u16(tm + crt_tm::DAY_OF_MONTH) as u32, read_u8(tm + crt_tm::MONTH) as u32,
                read_u16(tm + crt_tm::YEAR).wrapping_add(1900) as u32, -1); // tm_mday, tm_mon, tm_year
            exe::date_get_short_weekday_date_string(date.as_mut_ptr(), line.as_mut_ptr(), 0xc8, 0xff);
            let ordinal = exe::utils_format_ordinal(rank as i32, -1);
            fprintf(file, 0x9ce4fc, ordinal, entry, entry + hf::CLUB, line.as_ptr(), score); // sx12b_7: one entry line
        }
        fprintf(file, 0x99cae4); // "\n"
    }
    exe::crt_fclose(file);
    1
}

/// Checks a hall of fame file for the import dialog: with the hall of fame (`[0xb5ded8]`) present,
/// `HallOfFame::import_file(path, 1)` (check only, no box) answers 1 when the file is good; otherwise (or with no hall
/// of fame) 2.
/// Original: `hall_of_fame_try_load_quiet` (0x5f1090, hall_of_fame.cpp, cdecl).
pub(crate) unsafe extern "C" fn hall_of_fame_try_load_quiet(path: u32) -> u16 {
    let hall_of_fame = read_usize(0xb5ded8);
    if hall_of_fame == 0 {
        return 2;
    }
    let import: unsafe extern "thiscall" fn(u32, u32, u32) -> u32 = core::mem::transmute(FN_HALL_OF_FAME_IMPORT_FILE as usize);
    if import(hall_of_fame, path, 1) != 0 { 1 } else { 2 } // sx12b_7: the file accepted
}

/// Fills the menu order of the 28 hall of fame tables (`HALL_OF_FAME_LEAGUE_ORDER`, bytes 0..27), keeps the name form
/// (`form`, as `hall_of_fame_get_table_name` takes it) and sorts the order by the tables' names (qsort with
/// `hall_of_fame_compare_league_names`); returns the order.
/// Original: `hall_of_fame_sort_league_order` (0x5f10c0, hall_of_fame.cpp, cdecl).
pub(crate) unsafe extern "C" fn hall_of_fame_sort_league_order(form: u32) -> u32 {
    for k in 0..0x1cu32 {
        write_u8(HALL_OF_FAME_LEAGUE_ORDER + k, k as u8);
    }
    write_u32(HALL_OF_FAME_LEAGUE_ORDER_FORM, form);
    exe::crt_qsort(HALL_OF_FAME_LEAGUE_ORDER, 0x1c, 1, FN_HALL_OF_FAME_COMPARE_LEAGUE_NAMES); // sx12b_7: by name
    HALL_OF_FAME_LEAGUE_ORDER
}

/// Orders two hall of fame table indices (byte pointers) by their names for the menu sort: a null a goes after (1), a
/// null b before (-1); table 0 (the calendar year) goes before any league; otherwise the names in the kept form
/// (`hall_of_fame_get_table_name`, 200-byte buffers) compared by `utils_string_compare` (with 1, 0).
/// Original: `hall_of_fame_compare_league_names` (0x5f1100, hall_of_fame.cpp, cdecl).
pub(crate) unsafe extern "C" fn hall_of_fame_compare_league_names(a: u32, b: u32) -> i32 {
    if a == 0 {
        return 1;
    }
    if b == 0 {
        return -1;
    }
    let (ta, tb) = (read_u8(a), read_u8(b));
    if ta == 0 && tb != 0 {
        return -1; // sx12b_7: the calendar year first
    }
    if ta != 0 && tb == 0 {
        return 1;
    }
    let name: unsafe extern "C" fn(i8, u32, i32, u32) -> u32 = core::mem::transmute(FN_HALL_OF_FAME_GET_TABLE_NAME as usize);
    let (mut na, mut nb) = ([0u8; 0xc8], [0u8; 0xc8]);
    name(ta as i8, na.as_mut_ptr() as u32, 0xc8, read_u32(HALL_OF_FAME_LEAGUE_ORDER_FORM));
    name(tb as i8, nb.as_mut_ptr() as u32, 0xc8, read_u32(HALL_OF_FAME_LEAGUE_ORDER_FORM));
    exe::utils_string_compare(na.as_ptr(), nb.as_ptr(), 1, 0)
}

/// Writes the name of a hall of fame table into `out`: the short menu form when `short` is set (the league's nation
/// with the menu comment; "Jan - Dec" for table 0), otherwise the long form ("English League"; "January - December"),
/// translated (`langlib_sprintf`; `size` is checked, not used). Returns 1; a table out of 0..27, a null `out` or a
/// `size` below 50: the "Error" box (line 0x3e6) and 0.
/// Original: `hall_of_fame_get_table_name` (0x5f07c0, hall_of_fame.cpp, cdecl).
pub(crate) unsafe extern "C" fn hall_of_fame_get_table_name(table: i8, out: u32, size: i32, short: u32) -> u32 {
    if !(0..0x1c).contains(&table) || out == 0 || size < 0x32 {
        show_error_at(hall_of_fame_consts::HALL_OF_FAME_CPP, 0x3e6);
        return 0;
    }
    let text: unsafe extern "C" fn(u32, u32, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF as usize);
    let (menu, long) = HALL_OF_FAME_TABLE_NAMES[table as u32 as usize];
    if short == 0 {
        text(out, long);
    } else if table == 0 {
        text(out, menu);
    } else {
        text(out, menu, 0xad9c64u32); // sx12b_7: the menu form
    }
    1
}

/// Comparer for `hall_of_fame_get_entry`: the copied entry and the return, side by side; out of range (the box): only
/// the original.
pub(crate) unsafe extern "thiscall" fn compare_hall_of_fame_get_entry(this: u32, table: i8, rank: i8, out: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i8, i8, u32) -> u32>(IDX_HALL_OF_FAME_GET_ENTRY as u32);
    if !hall_of_fame_table_ok(table) || !(0..hall_of_fame_consts::ENTRIES as i8).contains(&rank) {
        return o(this, table, rank, out);
    }
    let (r, n, equal, mo, mr) = crate::comparison::side_by_side(&[(out as usize as u32, hall_of_fame_consts::ENTRY_SIZE as usize as u32)], || o(this, table, rank, out),
        || hall_of_fame_get_entry(this, table, rank, out));
    SCOREBOARD.record(equal && r == n, || format!("HallOfFame::get_entry({}, {}) (hall of fame screen): {:?}", table, rank, first_differences(&mo, &mr)));
    r
}

/// Comparer for `hall_of_fame_entry_assign`: the destination entry and the return, side by side.
pub(crate) unsafe extern "thiscall" fn compare_hall_of_fame_entry_assign(this: u32, from: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_HALL_OF_FAME_ENTRY_ASSIGN as u32);
    let (r, n, equal, mo, mr) = crate::comparison::side_by_side_light(&[(this as usize as u32, hall_of_fame_consts::ENTRY_SIZE as usize as u32)], || o(this, from),
        || hall_of_fame_entry_assign(this, from));
    SCOREBOARD.record(equal && r == n, || format!("HallOfFameEntry::operator= (hall of fame screen): {:?}", first_differences(&mo, &mr)));
    r
}

/// Comparer for `hall_of_fame_merge_entry`: the table and the return, side by side; a bad table or entry (the box):
/// only the original.
pub(crate) unsafe extern "thiscall" fn compare_hall_of_fame_merge_entry(this: u32, table: i8, entry: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i8, u32) -> u32>(IDX_HALL_OF_FAME_MERGE_ENTRY as u32);
    if !hall_of_fame_table_ok(table) || entry == 0 {
        return o(this, table, entry);
    }
    let t = this + table as u32 * hall_of_fame_consts::TABLE_SIZE;
    let (r, n, equal, mo, mr) = crate::comparison::side_by_side(&[(t as usize as u32, hall_of_fame_consts::TABLE_SIZE as usize as u32)], || o(this, table, entry),
        || hall_of_fame_merge_entry(this, table, entry));
    SCOREBOARD.record(equal && r == n, || format!("HallOfFame::merge_entry({}) (hall of fame import) original {} rust {}: {:?}", table, r, n, first_differences(&mo, &mr)));
    r
}

/// Comparer for `hall_of_fame_import_file`: the original first checks the file (check only: no box, only the import
/// buffer is written); a bad file: only the original with the real arguments (its box once). A good one: the tables,
/// the import buffer and the return, side by side (the file is read twice).
pub(crate) unsafe extern "thiscall" fn compare_hall_of_fame_import_file(this: u32, path: u32, check_only: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_HALL_OF_FAME_IMPORT_FILE as u32);
    if o(this, path, 1) == 0 {
        return o(this, path, check_only);
    }
    let bytes = hall_of_fame_consts::TABLES * hall_of_fame_consts::TABLE_SIZE;
    let (r, n, equal, mo, mr) = crate::comparison::side_by_side(&[(this as usize as u32, bytes as usize as u32), (HALL_OF_FAME_IMPORT as usize as u32, bytes as usize as u32)],
        || o(this, path, check_only), || hall_of_fame_import_file(this, path, check_only));
    SCOREBOARD.record(equal && r == n, || format!("HallOfFame::import_file(check only {}) (hall of fame screen) original {} rust {}: {:?}",
        check_only, r, n, first_differences(&mo, &mr)));
    r
}

/// Comparer for `hall_of_fame_export_to_csv`: the original writes the file; the copy writes it again (same path,
/// same tables): the two files and the returns are compared. When the original fails (the box): only the original.
pub(crate) unsafe extern "thiscall" fn compare_hall_of_fame_export_to_csv(this: u32, path: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_HALL_OF_FAME_EXPORT_TO_CSV as u32)(this, path);
    if r == 0 {
        return r;
    }
    let name = std::ffi::CStr::from_ptr(path as *const core::ffi::c_char).to_string_lossy().into_owned();
    let written = std::fs::read(&name).unwrap_or_default();
    let n = hall_of_fame_export_to_csv(this, path);
    let again = std::fs::read(&name).unwrap_or_default();
    let first = written.iter().zip(again.iter()).position(|(x, y)| x != y);
    SCOREBOARD.record(r == n && written == again, || format!("HallOfFame::export_to_csv({}) original {} rust {}: sizes {} {}, first different byte {:?}",
        name, r, n, written.len(), again.len(), first));
    r
}

/// Comparer for `hall_of_fame_try_load_quiet`: the import buffer and the answer, side by side.
pub(crate) unsafe extern "C" fn compare_hall_of_fame_try_load_quiet(path: u32) -> u16 {
    let o = original_fn::<unsafe extern "C" fn(u32) -> u16>(IDX_HALL_OF_FAME_TRY_LOAD_QUIET as u32);
    let bytes = hall_of_fame_consts::TABLES * hall_of_fame_consts::TABLE_SIZE;
    let (r, n, equal, mo, mr) = crate::comparison::side_by_side(&[(HALL_OF_FAME_IMPORT as usize as u32, bytes as usize as u32)], || o(path), || hall_of_fame_try_load_quiet(path));
    SCOREBOARD.record(equal && r == n, || format!("hall_of_fame_try_load_quiet (import dialog) original {} rust {}: {:?}", r, n, first_differences(&mo, &mr)));
    r
}

/// Comparer for `hall_of_fame_sort_league_order`: the order, its form and the return, side by side.
pub(crate) unsafe extern "C" fn compare_hall_of_fame_sort_league_order(form: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_HALL_OF_FAME_SORT_LEAGUE_ORDER as u32);
    let (r, n, equal, mo, mr) = crate::comparison::side_by_side_light(&[(HALL_OF_FAME_LEAGUE_ORDER_FORM as usize as u32, 4 + 0x1c)], || o(form),
        || hall_of_fame_sort_league_order(form));
    SCOREBOARD.record(equal && r == n, || format!("hall_of_fame_sort_league_order({}) (hall of fame menu): {:?}", form, first_differences(&mo, &mr)));
    r
}

/// Comparer for `hall_of_fame_compare_league_names`: the answer (the routine only reads).
pub(crate) unsafe extern "C" fn compare_hall_of_fame_compare_league_names(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_HALL_OF_FAME_COMPARE_LEAGUE_NAMES as u32)(a, b);
    let n = hall_of_fame_compare_league_names(a, b);
    SCOREBOARD.record(r == n, || format!("hall_of_fame_compare_league_names (hall of fame menu) original {} rust {}", r, n));
    r
}

/// Comparer for `hall_of_fame_get_table_name`: the text written and the return, side by side; bad arguments (the
/// box): only the original.
pub(crate) unsafe extern "C" fn compare_hall_of_fame_get_table_name(table: i8, out: u32, size: i32, short: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(i8, u32, i32, u32) -> u32>(IDX_HALL_OF_FAME_GET_TABLE_NAME as u32);
    if !hall_of_fame_table_ok(table) || out == 0 || size < 0x32 {
        return o(table, out, size, short);
    }
    let (r, n, equal, mo, mr) = crate::comparison::side_by_side_light(&[(out as usize as u32, (size as u32).min(0xc8) as usize as u32)], || o(table, out, size, short),
        || hall_of_fame_get_table_name(table, out, size, short));
    SCOREBOARD.record(equal && r == n, || format!("hall_of_fame_get_table_name({}, short {}) (hall of fame screen): {:?}", table, short, first_differences(&mo, &mr)));
    r
}

/// Whether a hall of fame table and rank (or table alone) are in range, as the routines check before their box.
pub(crate) fn hall_of_fame_table_ok(table: i8) -> bool {
    (0..hall_of_fame_consts::TABLES as i8).contains(&table)
}

/// The hall of fame import buffer: 2800 entries of 120 bytes, read by the import of a hall of fame file.
pub(crate) const HALL_OF_FAME_IMPORT_BUFFER: u32 = 0xb0be38;

/// `HallOfFameEntry::operator=`, `HallOfFame::merge_entry`, `HallOfFame::import_file`,
/// `hall_of_fame_compare_league_names` and `hall_of_fame_unscramble_and_check`, called through the exe so that their
/// own detours run.
pub(crate) const FN_HALL_OF_FAME_ENTRY_ASSIGN: u32 = 0x5ef200;

pub(crate) const FN_HALL_OF_FAME_MERGE_ENTRY: u32 = 0x5ef970;

pub(crate) const FN_HALL_OF_FAME_COMPARE_LEAGUE_NAMES: u32 = 0x5f1100;

/// The league order of the hall of fame menu (28 table indices) and the name form it was sorted by.
pub(crate) const HALL_OF_FAME_LEAGUE_ORDER: u32 = 0xb5debc;

pub(crate) const HALL_OF_FAME_LEAGUE_ORDER_FORM: u32 = 0xb5deb8;

/// The hall of fame import buffer (2800 entries, 0x52080 bytes).
pub(crate) const HALL_OF_FAME_IMPORT: u32 = 0xb0be38;

/// The two names of each hall of fame table: the short menu form (with the menu comment, filled with 0xad9c64) and the
/// long form. Table 0 is the calendar year; 1..27 the leagues, in the order of `hall_of_fame_consts::LEAGUE_NATIONS`.
pub(crate) const HALL_OF_FAME_TABLE_NAMES: [(u32, u32); 28] = [
    (0x9cebbc, 0x9ceba8), // "Jan - Dec", "January - December"
    (0x9ceb7c, 0x9ceb68), (0x9ceb3c, 0x9ceb28), (0x9ceafc, 0x9ceaec), (0x9ceac0, 0x9ceaac), // Argentina .. Brazil
    (0x9cea80, 0x9cea70), (0x9cea44, 0x9cea34), (0x9cea08, 0x9ce9f8), (0x9ce9cc, 0x9ce9bc), // Croatia .. Finland
    (0x9ce990, 0x9ce980), (0x9ce954, 0x9ce944), (0x9ce918, 0x9ce908), (0x9ce8dc, 0x9ce8cc), // France .. Holland
    (0x9ce894, 0x9ce884), (0x9ce85c, 0x9ce84c), (0x9ce824, 0x9ce814), (0x9ce7e0, 0x9ce7c8), // Ireland .. Northern Ireland
    (0x9ce79c, 0x9ce788), (0x9ce75c, 0x9ce74c), (0x9ce720, 0x9ce70c), (0x9ce6e0, 0x9ce6d0), // Norway .. Russia
    (0x9ce6a4, 0x9ce694), (0x9ce66c, 0x9ce65c), (0x9ce630, 0x9ce620), (0x9ce5f4, 0x9ce5e4), // Scotland .. Turkey
    (0x9ce5b4, 0x9ce59c), (0x9ce574, 0x9ce564), (0x9ce534, 0x9ce524), // United States, Wales, South Korea
];
