use super::*;

// The comparers of the routines in ../db_files.rs.

/// Comparer for `conversor_v1`.
pub(crate) unsafe fn compare_conversor_v1(name: &str, o: V1Converter, rust: V1Converter, stream: u32, use_zip: i32,
                                records: u32, n: u32, size: u32) -> i32 {
    if use_zip != 0 {
        return o(stream, use_zip, records, n);
    }
    let pos = exe::crt_ftell(stream);
    let (mut fim_o, mut fim_r) = (0, 0);
    let (r, x, igual, mo, mr) = crate::comparison::side_by_side(&[(records as usize as u32, (n as u32 * size) as usize as u32)],
        || {
            let r = o(stream, use_zip, records, n);
            fim_o = exe::crt_ftell(stream);
            r
        },
        || {
            exe::crt_fseek(stream, pos, (0) as u32);
            let r = rust(stream, use_zip, records, n);
            fim_r = exe::crt_ftell(stream);
            r
        });
    SCOREBOARD.record(igual && r == x && fim_o == fim_r, || {
        let dif = mo.0.first().zip(mr.0.first()).and_then(|(a, b)| a.1.iter().zip(&b.1).position(|(p, q)| p != q));
        format!("{}(n {}) original={} rust={} file em {} x {} (de {}), 1º byte different {:?}", name, n, r, x, fim_o, fim_r, pos, dif)
    });
    r
}

/// Comparer for `db_files_read_clubs_v1`.
pub(crate) unsafe extern "C" fn compare_db_files_read_clubs_v1(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    compare_conversor_v1("db_files_read_clubs_v1", original_fn::<V1Converter>(IDX_DB_FILES_READ_CLUBS_V1 as u32), db_files_read_clubs_v1, stream, use_zip, records, n, 581)
}

/// Comparer for `db_files_read_players_v1`.
pub(crate) unsafe extern "C" fn compare_db_files_read_players_v1(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    compare_conversor_v1("db_files_read_players_v1", original_fn::<V1Converter>(IDX_DB_FILES_READ_PLAYERS_V1 as u32), db_files_read_players_v1, stream, use_zip, records, n, 68)
}

/// Comparer for `db_files_read_non_players_v1`.
pub(crate) unsafe extern "C" fn compare_db_files_read_non_players_v1(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    compare_conversor_v1("db_files_read_non_players_v1", original_fn::<V1Converter>(IDX_DB_FILES_READ_NON_PLAYERS_V1 as u32), db_files_read_non_players_v1, stream, use_zip, records, n, 70)
}

/// Comparer for `db_files_write_staff_history`.
pub(crate) unsafe extern "C" fn compare_db_files_write_staff_history(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_STAFF_HISTORY as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_write_comps`.
pub(crate) unsafe extern "C" fn compare_db_files_write_comps(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_COMPS as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_write_comp_history`.
pub(crate) unsafe extern "C" fn compare_db_files_write_comp_history(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_COMP_HISTORY as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_write_staff_comps`.
pub(crate) unsafe extern "C" fn compare_db_files_write_staff_comps(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_STAFF_COMPS as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_write_officials`.
pub(crate) unsafe extern "C" fn compare_db_files_write_officials(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_OFFICIALS as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_write_records_0x3a`.
pub(crate) unsafe extern "C" fn compare_db_files_write_records_0x3a(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_RECORDS_0X3A as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_write_or_read_records_0x3c`.
pub(crate) unsafe extern "C" fn compare_db_files_write_or_read_records_0x3c(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_OR_READ_RECORDS_0X3C as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_open_for_read`.
pub(crate) unsafe extern "C" fn compare_db_files_open_for_read(folder: u32, name: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_DB_FILES_OPEN_FOR_READ as u32)(folder, name);
    check_database_path("db_files_open_for_read", folder, name);
    r
}

/// Comparer for `db_files_open_for_write`.
pub(crate) unsafe extern "C" fn compare_db_files_open_for_write(folder: u32, name: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_DB_FILES_OPEN_FOR_WRITE as u32)(folder, name);
    check_database_path("db_files_open_for_write", folder, name);
    r
}

/// Comparer for `db_files_write_continents`.
pub(crate) unsafe extern "C" fn compare_db_files_write_continents(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_CONTINENTS as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_write_nations`.
pub(crate) unsafe extern "C" fn compare_db_files_write_nations(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_NATIONS as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_write_cities`.
pub(crate) unsafe extern "C" fn compare_db_files_write_cities(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_CITIES as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_write_stadiums`.
pub(crate) unsafe extern "C" fn compare_db_files_write_stadiums(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_STADIUMS as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_write_clubs`.
pub(crate) unsafe extern "C" fn compare_db_files_write_clubs(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_CLUBS as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_write_staff`.
pub(crate) unsafe extern "C" fn compare_db_files_write_staff(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_STAFF as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_write_players`.
pub(crate) unsafe extern "C" fn compare_db_files_write_players(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_PLAYERS as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_write_non_players`.
pub(crate) unsafe extern "C" fn compare_db_files_write_non_players(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_NON_PLAYERS as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_write_staff_extra`.
pub(crate) unsafe extern "C" fn compare_db_files_write_staff_extra(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_WRITE_STAFF_EXTRA as u32)(stream, use_zip, records, n)
}

/// Comparer for `db_files_read_officials`.
pub(crate) unsafe extern "C" fn compare_db_files_read_officials(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_OFFICIALS as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_colours`.
pub(crate) unsafe extern "C" fn compare_db_files_read_colours(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_COLOURS as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_names`.
pub(crate) unsafe extern "C" fn compare_db_files_read_names(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_NAMES as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_clubs`.
pub(crate) unsafe extern "C" fn compare_db_files_read_clubs(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_CLUBS as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_comps`.
pub(crate) unsafe extern "C" fn compare_db_files_read_comps(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_COMPS as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_players`.
pub(crate) unsafe extern "C" fn compare_db_files_read_players(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_PLAYERS as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_non_players`.
pub(crate) unsafe extern "C" fn compare_db_files_read_non_players(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_NON_PLAYERS as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_staff`.
pub(crate) unsafe extern "C" fn compare_db_files_read_staff(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_STAFF as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_staff_extra`.
pub(crate) unsafe extern "C" fn compare_db_files_read_staff_extra(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_STAFF_EXTRA as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_continents`.
pub(crate) unsafe extern "C" fn compare_db_files_read_continents(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_CONTINENTS as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_nations`.
pub(crate) unsafe extern "C" fn compare_db_files_read_nations(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_NATIONS as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_cities`.
pub(crate) unsafe extern "C" fn compare_db_files_read_cities(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_CITIES as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_stadiums`.
pub(crate) unsafe extern "C" fn compare_db_files_read_stadiums(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_STADIUMS as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_staff_v1`.
pub(crate) unsafe extern "C" fn compare_db_files_read_staff_v1(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_STAFF_V1 as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_staff_history`.
pub(crate) unsafe extern "C" fn compare_db_files_read_staff_history(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_STAFF_HISTORY as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_comp_history`.
pub(crate) unsafe extern "C" fn compare_db_files_read_comp_history(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_COMP_HISTORY as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_staff_comps`.
pub(crate) unsafe extern "C" fn compare_db_files_read_staff_comps(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_STAFF_COMPS as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_staff_comp_history`.
pub(crate) unsafe extern "C" fn compare_db_files_read_staff_comp_history(stream: u32, use_zip: i32, records: u32, entry: u32) -> i32 {
    original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_STAFF_COMP_HISTORY as u32)(stream, use_zip, records, entry)
}

/// Comparer for `db_files_read_comps_v1`.
pub(crate) unsafe extern "C" fn compare_db_files_read_comps_v1(stream: u32, use_zip: i32, records: u32, n: u32) -> i32 {
    let o = original_fn::<unsafe extern "C" fn(u32, i32, u32, u32) -> i32>(IDX_DB_FILES_READ_COMPS_V1 as u32);
    if use_zip != 0 {
        return o(stream, use_zip, records, n);
    }
    let pos = exe::crt_ftell(stream);
    let (mut fim_o, mut fim_r) = (0, 0);
    let (r, x, igual, mo, mr) = crate::comparison::side_by_side(&[(records as usize as u32, (n as u32 * 107) as usize as u32)],
        || {
            let r = o(stream, use_zip, records, n);
            fim_o = exe::crt_ftell(stream);
            r
        },
        || {
            exe::crt_fseek(stream, pos, (0) as u32);
            let r = db_files_read_comps_v1(stream, use_zip, records, n);
            fim_r = exe::crt_ftell(stream);
            r
        });
    SCOREBOARD.record(igual && r == x && fim_o == fim_r, || {
        let dif = mo.0.first().zip(mr.0.first()).and_then(|(a, b)| a.1.iter().zip(&b.1).position(|(p, q)| p != q));
        format!("db_files_read_comps_v1(n {}) original={} rust={} file em {} x {} (de {}), 1º byte different {:?}", n, r, x, fim_o, fim_r, pos, dif)
    });
    r
}
