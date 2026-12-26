use super::*;

// The comparers of the routines in ../database.rs.

/// Comparer for `favourite_of`.
pub(crate) unsafe extern "C" fn compare_favourite_of(a: u32, b: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_FAVOURITE_OF as u32)(a, b);
    let n = favourite_of(a, b);
    SCOREBOARD.record(r == n, || format!("favourite_of original={} rust={}", r, n));
    r
}

/// Comparer for `rejected_by`.
pub(crate) unsafe extern "C" fn compare_rejected_by(a: u32, b: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_REJECTED_BY as u32)(a, b);
    let n = rejected_by(a, b);
    SCOREBOARD.record(r == n, || format!("rejected_by original={} rust={}", r, n));
    r
}

/// Comparer for `database_player_initialisation`.
///
/// Comparer of `database_player_initialisation`: original routine and copy side by side over the database it writes (whole persons, players and
/// non-players, the 79-byte-per-person table at [0xae2d0c]), [0x9b59b4], the flags 0x9b59b8/9 and the four global
/// template vectors, the text at 0xde1f64, the stored date of `exe::date_sub_weeks` and the random generator's state (the copy
/// without counting draws).
///
/// Without persons (error box and end): only the original.
pub(crate) unsafe extern "C" fn compare_database_player_initialisation(data: u32) {
    let o = original_fn::<unsafe extern "C" fn(u32)>(IDX_DATABASE_PLAYER_INITIALISATION as u32);
    let gi = |a: u32| read_i32(a).max(0) as u32;
    let rd = |a: u32| read_usize(a);
    if gi(G_STAFF_COUNT) == 0 || rd(G_STAFF_TABLE) == 0 {
        return o(data);
    }
    let mut regions = crate::rng::STATE_REGIONS.to_vec();
    regions.extend_from_slice(&[(G_EMPTY_COMMON_NAME_INDEX, 4), (0x9b59b8, 2), (G_PLAYER_INIT_ATTRIBUTE_VECTOR_A, 0xbd), (G_PLAYER_INIT_ATTRIBUTE_VECTOR_B, 0xbd), (G_NON_PLAYER_ATTRIBUTE_VECTOR, 0xbd),
        (0xae2238, 0xbd), (0xde1f64, 0x100), (0xae24aa, 1), (G_SUB_WEEKS_RESULT_DATE, 8)]);
    regions.push((rd(G_STAFF_TABLE), gi(G_STAFF_COUNT) * staff::SIZE));
    regions.push((rd(G_STAFF_STATE_TABLE), gi(G_STAFF_COUNT) * staff_state::SIZE));
    if rd(G_PLAYER_DATA_TABLE) != 0 {
        regions.push((rd(G_PLAYER_DATA_TABLE), gi(G_PLAYER_DATA_COUNT) * 70));
    }
    if rd(G_NON_PLAYER_TABLE) != 0 {
        regions.push((rd(G_NON_PLAYER_TABLE), gi(G_NON_PLAYER_COUNT) * 68));
    }
    let (_, _, igual, mut mo, mut mr) = crate::comparison::side_by_side(&regions, || o(data),
        || crate::rng::without_counting(|| database_player_initialisation(data)));
    let onde = mo.0.iter().zip(&mr.0).find_map(|((e, x), (_, y))| x.iter().zip(y).position(|(a, b)| a != b).map(|k| (e + (k as u32), x[k], y[k])));
    SCOREBOARD.record(igual, || match onde {
        Some((a, x, y)) => format!("database_player_initialisation: diverge em {:x} original={:02x} rust={:02x}", a, x, y),
        None => "database_player_initialisation: estado do sorteador diferente".to_string(),
    });
    // simplification: tens of MB per snapshot; they do not go back to the leftovers
    mo.0.clear();
    mr.0.clear();
}

/// Comparer for `database_format_name_from_strings`.
pub(crate) unsafe extern "C" fn compare_database_format_name_from_strings(name: u32, surname: u32, common: u32, text: u32, size: u32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, u32, u32, u32) -> u32>(IDX_DATABASE_FORMAT_NAME_FROM_STRINGS as u32);
    if text == 0 || (size as u16 as i16) < 0x69 || !(1..=7).contains(&(form as u8)) {
        return o(name, surname, common, text, size, form); // message box: original only
    }
    // the produced text (up to the given size, at most 128 bytes)
    let n = (size as u16 as u32).min(128);
    let (r, x, igual, mo, mr) = crate::comparison::side_by_side_light(&[(text as usize as u32, n as usize as u32)], || o(name, surname, common, text, size, form),
        || database_format_name_from_strings(name, surname, common, text, size, form));
    SCOREBOARD.record(igual && r == x, || format!("database_format_name_from_strings(form {}) original={} rust={} {:x?} x {:x?}", form as u8, r, x, mo, mr));
    r
}

/// Comparer for `database_get_job_name`.
pub(crate) unsafe extern "C" fn compare_database_get_job_name(job: u32, short: u32, capital: u32, gender: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, u32) -> u32>(IDX_DATABASE_GET_JOB_NAME as u32);
    // the text [0xae19b4] and the gender byte, if any
    let regions = [(G_JOB_NAME_BUFFER, 100u32), (gender, 1)];
    let reg = if gender != 0 { &regions[..] } else { &regions[..1] };
    let (r, x, igual, mo, mr) = crate::comparison::side_by_side_light(reg, || o(job, short, capital, gender),
        || database_get_job_name(job, short, capital, gender));
    SCOREBOARD.record(igual && r == x, || format!("database_get_job_name({}, {}, {}) original={:x} rust={:x} {:x?} x {:x?}", job as u8 as i8, short, capital, r, x, mo, mr));
    r
}

/// Comparer for `database_get_language_name`.
pub(crate) unsafe extern "C" fn compare_database_get_language_name(language: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_DATABASE_GET_LANGUAGE_NAME as u32);
    let (r, x, igual, mo, mr) = crate::comparison::side_by_side_light(&[(0xae21d4, 100)], || o(language), || database_get_language_name(language));
    SCOREBOARD.record(igual && r == x, || format!("database_get_language_name({}) original={:x} rust={:x} {:x?} x {:x?}", language as u8 as i8, r, x, mo, mr));
    r
}

/// Comparer for `club_get_national_team_name`.
pub(crate) unsafe extern "C" fn compare_club_get_national_team_name(club: u32, variant: u32, text: u32, size: i32, form: u32, aspas: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, i32, u32, u32) -> u32>(IDX_CLUB_GET_NATIONAL_TEAM_NAME as u32);
    let f = form as u8 as i8;
    if size < 0x47 || ((1..=4).contains(&f) && club == 0) {
        return o(club, variant, text, size, form, aspas); // message box: original only
    }
    let n = (size as u32).min(128);
    let (r, x, igual, mo, mr) = crate::comparison::side_by_side_light(&[(text as usize as u32, n as usize as u32)], || o(club, variant, text, size, form, aspas),
        || club_get_national_team_name(club, variant, text, size, form, aspas));
    SCOREBOARD.record(igual && r == x, || format!("club_get_national_team_name({:x}, {}, form {}, {}) original={} rust={} {:x?} x {:x?}", club, variant, f, aspas, r, x, mo, mr));
    r
}

/// Comparer for `database_get_player_attribute_name`.
pub(crate) unsafe extern "C" fn compare_database_get_player_attribute_name(attribute: u32, text: u32, size: u32, abbreviated: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, u32) -> u32>(IDX_DATABASE_GET_PLAYER_ATTRIBUTE_NAME as u32);
    let x = attribute as u8 as i8;
    if !(1..=0x1f).contains(&x) || text == 0 || (size as u16 as i16) < 100 {
        return o(attribute, text, size, abbreviated); // message box: original only
    }
    // the first 100 bytes (the minimum accepted size): the names fit in them
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(text as usize as u32, 100)], || o(attribute, text, size, abbreviated),
        || database_get_player_attribute_name(attribute, text, size, abbreviated));
    SCOREBOARD.record(igual && r == n, || format!("database_get_player_attribute_name({}, {}) original={} rust={} {:x?} x {:x?}", x, abbreviated, r, n, mo, mr));
    r
}

/// Comparer for `database_format_player_positions`.
pub(crate) unsafe extern "C" fn compare_database_format_player_positions(player: u32, text: u32, size: u32, form: u32) -> u32 {
    let player = PlayerSheet(player);
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, u32) -> u32>(IDX_DATABASE_FORMAT_PLAYER_POSITIONS as u32);
    if text == 0 || player.is_null() || (size as u16 as i16) < 0x1e {
        return o(player.addr(), text, size, form); // message box: original only
    }
    // the text, the player’s ratings (the original may write +0x13) and the start of the global text [0xde1f64]
    let n = (size as u16 as u32).min(128);
    let reg = [(text, n), (player.addr() + player_sheet::GOALKEEPER, 12), (0xde1f64, 64)];
    let (r, x, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(player.addr(), text, size, form),
        || database_format_player_positions(player.addr(), text, size, form));
    SCOREBOARD.record(igual && r == x, || format!("database_format_player_positions({:x}, form {}) original={} rust={} {:x?} x {:x?}", player.addr(), form as u8, r, x, mo, mr));
    r
}

/// Comparer for `database_format_name_from_ids`.
pub(crate) unsafe extern "C" fn compare_database_format_name_from_ids(name: i32, surname: i32, common: i32, text: u32, size: u32, form: u32, person: i32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(i32, i32, i32, u32, u32, u32, i32) -> u32>(IDX_DATABASE_FORMAT_NAME_FROM_IDS as u32);
    if text == 0 || (size as i16) < 0x69 {
        return o(name, surname, common, text, size, form, person); // message box: original only
    }
    // the produced text (up to the given size, at most 128 bytes)
    let n = (size as u16 as u32).min(128);
    let (r, x, igual, mo, mr) = crate::comparison::side_by_side_light(&[(text as usize as u32, n as usize as u32)], || o(name, surname, common, text, size, form, person),
        || database_format_name_from_ids(name, surname, common, text, size, form, person));
    SCOREBOARD.record(igual && r == x, || format!("database_format_name_from_ids({}, {}, {}, form {}, person {}) original={} rust={} {:x?} x {:x?}", name, surname, common, form, person, r, x, mo, mr));
    r
}

/// Comparer for `database_format_official_name`.
pub(crate) unsafe extern "C" fn compare_database_format_official_name(oficial: u32, text: u32, size: u32, form: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, u32) -> u32>(IDX_DATABASE_FORMAT_OFFICIAL_NAME as u32);
    if oficial == 0 || text == 0 || (size as i16) < 0x69 {
        return o(oficial, text, size, form); // message box: original only
    }
    let n = (size as u16 as u32).min(128);
    let (r, x, igual, mo, mr) = crate::comparison::side_by_side_light(&[(text as usize as u32, n as usize as u32)], || o(oficial, text, size, form),
        || database_format_official_name(oficial, text, size, form));
    SCOREBOARD.record(igual && r == x, || format!("database_format_official_name({:x}, form {}) original={} rust={} {:x?} x {:x?}", oficial, form as u8, r, x, mo, mr));
    r
}

/// Comparer for `position_mask_get_text`.
pub(crate) unsafe extern "C" fn compare_position_mask_get_text(mask: u32, text: u32, capital: u32) -> u8 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u8>(IDX_POSITION_MASK_GET_TEXT as u32);
    if text == 0 {
        return o(mask, text, capital);
    }
    // no size: the translated names fit in 128
    let (r, x, igual, mo, mr) = crate::comparison::side_by_side_light(&[(text as usize as u32, 128)], || o(mask, text, capital),
        || position_mask_get_text(mask, text, capital));
    SCOREBOARD.record(igual && r == x, || format!("position_mask_get_text({:x}, {}) original={} rust={} {:x?} x {:x?}", mask, capital as u8, r, x, mo, mr));
    r
}

/// Comparer for `write_position_name`.
pub(crate) unsafe extern "C" fn compare_write_position_name(mask: u32, text: u32, size: i32) -> u8 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, i32) -> u8>(IDX_WRITE_POSITION_NAME as u32);
    if size < 0x1e {
        return o(mask, text, size); // message box: original only
    }
    let n = (size as u32).min(128);
    let (r, x, igual, mo, mr) = crate::comparison::side_by_side_light(&[(text as usize as u32, n as usize as u32)], || o(mask, text, size),
        || write_position_name(mask, text, size));
    SCOREBOARD.record(igual && r == x, || format!("write_position_name({:x}) original={} rust={} {:x?} x {:x?}", mask, r, x, mo, mr));
    r
}

/// Comparer for `write_player_description`.
pub(crate) unsafe extern "C" fn compare_write_player_description(person: i32, position: u32, qualidades: u32, text: u32, size: i32, gender: u32) -> u8 {
    let o = original_fn::<unsafe extern "C" fn(i32, u32, u32, u32, i32, u32) -> u8>(IDX_WRITE_PLAYER_DESCRIPTION as u32);
    if size < 0x1e {
        return o(person, position, qualidades, text, size, gender); // message box: original only
    }
    let n = (size as u32).min(128);
    let (r, x, igual, mo, mr) = crate::comparison::side_by_side_light(&[(text as usize as u32, n as usize as u32)], || o(person, position, qualidades, text, size, gender),
        || write_player_description(person, position, qualidades, text, size, gender));
    SCOREBOARD.record(igual && r == x, || format!("write_player_description({}, {:x}, {:x}) original={} rust={} {:x?} x {:x?}", person, position, qualidades, r, x, mo, mr));
    r
}

/// Comparer for `staff_is_best_favoured_candidate`.
pub(crate) unsafe extern "C" fn compare_staff_is_best_favoured_candidate(person: u32, club: u32, candidate: u32) -> u8 {
    // the calls (contract, average, 0x8cca10) go through the match’s address: the random state goes back between the sides and the
    // the copy does not count, if any of them draws
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u8>(IDX_STAFF_IS_BEST_FAVOURED_CANDIDATE as u32);
    let (r, x, igual, mo, mr) = crate::comparison::side_by_side_light(&crate::rng::STATE_REGIONS, || o(person, club, candidate),
        || crate::rng::without_counting(|| staff_is_best_favoured_candidate(person, club, candidate)));
    SCOREBOARD.record(igual && r == x, || format!("staff_is_best_favoured_candidate({:x}, {:x}, {:x}) original={} rust={} {:x?} x {:x?}", person, club, candidate, r, x, mo, mr));
    r
}

/// Comparer for `staff_get_player_strength_flags`.
pub(crate) unsafe extern "C" fn compare_staff_get_player_strength_flags(person: u32, other: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_STAFF_GET_PLAYER_STRENGTH_FLAGS as u32);
    let (r, _, igual, d) = compare_with_rng_retry(|| o(person, other), || staff_get_player_strength_flags(person, other));
    SCOREBOARD.record(igual, || format!("staff_get_player_strength_flags({:x}, {:x}) {}", person, other, d));
    r
}

/// Comparer for `staff_get_player_weakness_flags`.
pub(crate) unsafe extern "C" fn compare_staff_get_player_weakness_flags(person: u32, club: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_STAFF_GET_PLAYER_WEAKNESS_FLAGS as u32);
    let (r, _, igual, d) = compare_with_rng_retry(|| o(person, club), || staff_get_player_weakness_flags(person, club));
    SCOREBOARD.record(igual, || format!("staff_get_player_weakness_flags({:x}, {:x}) {}", person, club, d));
    r
}

/// Comparer for `database_count_club_physios`.
pub(crate) unsafe extern "C" fn compare_database_count_club_physios(club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_DATABASE_COUNT_CLUB_PHYSIOS as u32)(club);
    if club == 0 {
        return r; // message box: original only
    }
    let n = database_count_club_physios(club);
    SCOREBOARD.record(r == n, || format!("database_count_club_physios({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `club_is_b_team`.
pub(crate) unsafe extern "C" fn compare_club_is_b_team(club: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_CLUB_IS_B_TEAM as u32)(club);
    if club == 0 {
        return r;
    }
    let n = club_is_b_team(club);
    SCOREBOARD.record(r == n, || format!("club_is_b_team({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `club_collect_non_playing_staff`.
pub(crate) unsafe extern "C" fn compare_club_collect_non_playing_staff(club: u32, out: *mut u32, max: u32) -> u8 {
    let o = original_fn::<unsafe extern "C" fn(u32, *mut u32, u32) -> u8>(IDX_CLUB_COLLECT_NON_PLAYING_STAFF as u32);
    if club == 0 {
        return o(club, out, max);
    }
    let reg = [(out as u32, 4 * (max as i8).max(0) as u32)];
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(club, out, max), || club_collect_non_playing_staff(club, out, max));
    SCOREBOARD.record(igual && r == n, || format!("club_collect_non_playing_staff({:x}, {:x}, {}) original={} rust={} {:x?} x {:x?}", club, out as u32, max as i8, r, n, mo, mr));
    r
}

/// Comparer for `staff_is_player_attribute_visible`.
pub(crate) unsafe extern "C" fn compare_staff_is_player_attribute_visible(who_ve: u32, person: u32, attribute: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u8>(IDX_STAFF_IS_PLAYER_ATTRIBUTE_VISIBLE as u32)(who_ve, person, attribute);
    let n = staff_is_player_attribute_visible(who_ve, person, attribute);
    SCOREBOARD.record(r == n, || format!("staff_is_player_attribute_visible({:x}, {:x}, {}) original={} rust={}", who_ve, person, attribute as u8 as i8, r, n));
    r
}

/// Comparer for `staff_get_player_attribute_for_viewer`.
pub(crate) unsafe extern "C" fn compare_staff_get_player_attribute_for_viewer(who_ve: u32, person: u32, attribute: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u8>(IDX_STAFF_GET_PLAYER_ATTRIBUTE_FOR_VIEWER as u32)(who_ve, person, attribute);
    let x = attribute as u8 as i8;
    if person == 0 || !(1..=0x1f).contains(&x) {
        return r; // message box: original only
    }
    let n = staff_get_player_attribute_for_viewer(who_ve, person, attribute);
    SCOREBOARD.record(r == n, || format!("staff_get_player_attribute_for_viewer({:x}, {:x}, {}) original={} rust={}", who_ve, person, x, r, n));
    r
}

/// Comparer for `database_get_non_player_attribute_name`.
pub(crate) unsafe extern "C" fn compare_database_get_non_player_attribute_name(attribute: u32, text: u32, size: u32, abbreviated: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, u32) -> u32>(IDX_DATABASE_GET_NON_PLAYER_ATTRIBUTE_NAME as u32);
    let x = attribute as u8 as i8;
    if !(1..=12).contains(&x) || text == 0 || (size as u16 as i16) < 100 {
        return o(attribute, text, size, abbreviated);
    }
    // the first 100 bytes (the minimum accepted size): the names fit in them
    let reg = [(text, 100)];
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(attribute, text, size, abbreviated),
        || database_get_non_player_attribute_name(attribute, text, size, abbreviated));
    SCOREBOARD.record(igual && r == n, || format!("database_get_non_player_attribute_name({}, {:x}, {}, {}) original={} rust={} {:x?} x {:x?}", x, text, size as u16 as i16, abbreviated, r, n, mo, mr));
    r
}

/// Comparer for `database_compare_staff_by_surname`.
pub(crate) unsafe extern "C" fn compare_database_compare_staff_by_surname(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_DATABASE_COMPARE_STAFF_BY_SURNAME as u32)(a, b);
    let n = database_compare_staff_by_surname(a, b);
    SCOREBOARD.record(r == n, || format!("database_compare_staff_by_surname({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `database_compare_clubs_by_reputation`.
pub(crate) unsafe extern "C" fn compare_database_compare_clubs_by_reputation(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_DATABASE_COMPARE_CLUBS_BY_REPUTATION as u32)(a, b);
    let n = database_compare_clubs_by_reputation(a, b);
    SCOREBOARD.record(r == n, || format!("database_compare_clubs_by_reputation({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `database_club_nation_is_eec`.
pub(crate) unsafe extern "C" fn compare_database_club_nation_is_eec(club: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_DATABASE_CLUB_NATION_IS_EEC as u32)(club);
    let n = database_club_nation_is_eec(club);
    SCOREBOARD.record(r == n, || format!("database_club_nation_is_eec({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `get_regions_sorted_by_name`.
pub(crate) unsafe extern "C" fn compare_get_regions_sorted_by_name(language: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_GET_REGIONS_SORTED_BY_NAME as u32);
    let reg = [(G_REGIONS_SORTED_BY_NAME, 14), (G_REGION_NAME_FORM, 1)];
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(language), || get_regions_sorted_by_name(language));
    SCOREBOARD.record(igual && r == n, || format!("get_regions_sorted_by_name({}) original={:x} rust={:x} {:x?} x {:x?}", language as u8, r, n, mo, mr));
    r
}

/// Comparer for `compare_region_names`.
pub(crate) unsafe extern "C" fn compare_compare_region_names(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_COMPARE_REGION_NAMES as u32)(a, b);
    let n = compare_region_names(a, b);
    SCOREBOARD.record(r == n, || format!("compare_region_names({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `staff_get_opinion_link_staff`.
pub(crate) unsafe extern "C" fn compare_staff_get_opinion_link_staff(person: u32, target: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_STAFF_GET_OPINION_LINK_STAFF as u32)(person, target);
    let n = staff_get_opinion_link_staff(person, target);
    SCOREBOARD.record(r == n, || format!("staff_get_opinion_link_staff({:x}, {:x}) original={:x} rust={:x}", person, target, r, n));
    r
}

/// Comparer for `club_add_favoured_staff`.
pub(crate) unsafe extern "C" fn compare_club_add_favoured_staff(club: u32, person: u32, force: u32) {
    let club = Club(club);
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32)>(IDX_CLUB_ADD_FAVOURED_STAFF as u32);
    let reg = preference_regions(if !club.is_null() { club.addr() + club::FAV_STAFF1 } else { 0 });
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(club.addr(), person, force),
        || crate::rng::without_counting(|| club_add_favoured_staff(club.addr(), person, force)));
    SCOREBOARD.record(igual, || format!("club_add_favoured_staff({:x}, {:x}, {}) {:x?} x {:x?}", club.addr(), person, force, mo, mr));
}

/// Comparer for `club_add_disliked_staff`.
pub(crate) unsafe extern "C" fn compare_club_add_disliked_staff(club: u32, person: u32, force: u32) {
    let club = Club(club);
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32)>(IDX_CLUB_ADD_DISLIKED_STAFF as u32);
    let reg = preference_regions(if !club.is_null() { club.addr() + club::FAV_STAFF1 } else { 0 });
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(club.addr(), person, force),
        || crate::rng::without_counting(|| club_add_disliked_staff(club.addr(), person, force)));
    SCOREBOARD.record(igual, || format!("club_add_disliked_staff({:x}, {:x}, {}) {:x?} x {:x?}", club.addr(), person, force, mo, mr));
}

/// Comparer for `staff_add_favoured_staff`.
pub(crate) unsafe extern "C" fn compare_staff_add_favoured_staff(person: u32, other: u32, force: u32) {
    let person = Staff(person);
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32)>(IDX_STAFF_ADD_FAVOURED_STAFF as u32);
    let pref = if !person.is_null() { person.staff_preferences() } else { 0 };
    let reg = preference_regions(if pref != 0 { pref + preferences::STAFF_FAVOURITE_STAFF1 } else { 0 });
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(person.addr(), other, force),
        || crate::rng::without_counting(|| staff_add_favoured_staff(person.addr(), other, force)));
    SCOREBOARD.record(igual, || format!("staff_add_favoured_staff({:x}, {:x}, {}) {:x?} x {:x?}", person.addr(), other, force, mo, mr));
}

/// Comparer for `staff_add_disliked_club`.
pub(crate) unsafe extern "C" fn compare_staff_add_disliked_club(person: u32, club: u32, force: u32) {
    let person = Staff(person);
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32)>(IDX_STAFF_ADD_DISLIKED_CLUB as u32);
    let pref = if !person.is_null() { person.staff_preferences() } else { 0 };
    let reg = preference_regions(if pref != 0 { pref + 4 } else { 0 });
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(person.addr(), club, force),
        || crate::rng::without_counting(|| staff_add_disliked_club(person.addr(), club, force)));
    SCOREBOARD.record(igual, || format!("staff_add_disliked_club({:x}, {:x}, {}) {:x?} x {:x?}", person.addr(), club, force, mo, mr));
}

/// Comparer for `staff_fade_staff_relationships`.
pub(crate) unsafe extern "C" fn compare_staff_fade_staff_relationships(person: u32) {
    let person = Staff(person);
    let o = original_fn::<unsafe extern "C" fn(u32)>(IDX_STAFF_FADE_STAFF_RELATIONSHIPS as u32);
    let pref = if !person.is_null() { person.staff_preferences() } else { 0 };
    let reg = preference_regions(if pref != 0 { pref + preferences::STAFF_FAVOURITE_STAFF1 } else { 0 });
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(person.addr()),
        || crate::rng::without_counting(|| staff_fade_staff_relationships(person.addr())));
    SCOREBOARD.record(igual, || format!("staff_fade_staff_relationships({:x}) {:x?} x {:x?}", person.addr(), mo, mr));
}

/// Comparer for `staff_get_disliked_staff`.
pub(crate) unsafe extern "C" fn compare_staff_get_disliked_staff(person: u32, out: u32, n: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u32>(IDX_STAFF_GET_DISLIKED_STAFF as u32);
    let mut reg = vec![(n, 1)];
    if out != 0 {
        reg.push((out, 12));
    }
    let (r, m, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(person, out, n), || staff_get_disliked_staff(person, out, n));
    SCOREBOARD.record(igual && r == m, || format!("staff_get_disliked_staff({:x}, {:x}, {:x}) original={:x} rust={:x} {:x?} x {:x?}", person, out, n, r, m, mo, mr));
    r
}

/// Comparer for `staff_get_natural_position_mask`.
pub(crate) unsafe extern "C" fn compare_staff_get_natural_position_mask(person: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_STAFF_GET_NATURAL_POSITION_MASK as u32)(person);
    let n = staff_get_natural_position_mask(person);
    SCOREBOARD.record(r == n, || format!("staff_get_natural_position_mask({:x}) original={:x} rust={:x}", person, r, n));
    r
}

/// Comparer for `club_count_squad_with_position_mask`.
pub(crate) unsafe extern "C" fn compare_club_count_squad_with_position_mask(club: u32, mask: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u8>(IDX_CLUB_COUNT_SQUAD_WITH_POSITION_MASK as u32)(club, mask);
    let n = club_count_squad_with_position_mask(club, mask);
    SCOREBOARD.record(r == n, || format!("club_count_squad_with_position_mask({:x}, {:x}) original={} rust={}", club, mask, r, n));
    r
}

/// Comparer for `staff_pick_favoured_team_mate`.
pub(crate) unsafe extern "C" fn compare_staff_pick_favoured_team_mate(person: u32, club: u32) -> u32 {
    // the calls (contract, average, 0x8cca10) go through the match’s address: the random state goes back between the sides and the
    // the copy does not count, if any of them draws
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_STAFF_PICK_FAVOURED_TEAM_MATE as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&crate::rng::STATE_REGIONS, || o(person, club),
        || crate::rng::without_counting(|| staff_pick_favoured_team_mate(person, club)));
    SCOREBOARD.record(igual && r == n, || format!("staff_pick_favoured_team_mate({:x}, {:x}) original={:x} rust={:x} {:x?} x {:x?}", person, club, r, n, mo, mr));
    r
}

/// Comparer for `club_nation_is_not_argentina`.
pub(crate) unsafe extern "C" fn compare_club_nation_is_not_argentina(club: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_CLUB_NATION_IS_NOT_ARGENTINA as u32)(club);
    let n = club_nation_is_not_argentina(club);
    SCOREBOARD.record(r == n, || format!("club_nation_is_not_argentina({:x}) original={:x} rust={:x}", club, r, n));
    r
}

/// Comparer for `club_nation_not_argentina_france_croatia`.
pub(crate) unsafe extern "C" fn compare_club_nation_not_argentina_france_croatia(club: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_CLUB_NATION_NOT_ARGENTINA_FRANCE_CROATIA as u32)(club);
    let n = club_nation_not_argentina_france_croatia(club);
    SCOREBOARD.record(r == n, || format!("club_nation_not_argentina_france_croatia({:x}) original={:x} rust={:x}", club, r, n));
    r
}

/// Comparer for `database_is_melanesian_nation`.
pub(crate) unsafe extern "C" fn compare_database_is_melanesian_nation(nation: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_DATABASE_IS_MELANESIAN_NATION as u32)(nation);
    let n = database_is_melanesian_nation(nation);
    SCOREBOARD.record(r == n, || format!("database_is_melanesian_nation({:x}) original={} rust={}", nation, r, n));
    r
}

/// Comparer for `database_is_polynesian_nation`.
pub(crate) unsafe extern "C" fn compare_database_is_polynesian_nation(nation: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_DATABASE_IS_POLYNESIAN_NATION as u32)(nation);
    let n = database_is_polynesian_nation(nation);
    SCOREBOARD.record(r == n, || format!("database_is_polynesian_nation({:x}) original={} rust={}", nation, r, n));
    r
}

/// Comparer for `database_get_coaching_job_name`.
pub(crate) unsafe extern "C" fn compare_database_get_coaching_job_name(job: u32, gender: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_DATABASE_GET_COACHING_JOB_NAME as u32);
    // the text (the translated names fit in 64) and the gender byte
    let com = [(G_COACHING_JOB_NAME_BUFFER, 64u32), (gender, 1)];
    let regions = if gender != 0 { &com[..] } else { &com[..1] };
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(regions, || o(job, gender), || database_get_coaching_job_name(job, gender));
    SCOREBOARD.record(igual && r == n, || format!("database_get_coaching_job_name({}) original={:x} rust={:x} {:x?} x {:x?}", job as i8, r, n, mo, mr));
    r
}

/// Comparer for `database_format_years_between_dates`.
pub(crate) unsafe extern "C" fn compare_database_format_years_between_dates(end: u32, start: u32, text: u32, size: i32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, i32) -> u32>(IDX_DATABASE_FORMAT_YEARS_BETWEEN_DATES as u32);
    if text == 0 || size < 5 || end == 0 || start == 0 {
        return o(end, start, text, size); // message box: original only
    }
    // ”%d” of a word: up to 6 bytes including the zero
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(text as usize as u32, 6)], || o(end, start, text, size),
        || database_format_years_between_dates(end, start, text, size));
    SCOREBOARD.record(igual && r == n, || format!("database_format_years_between_dates({:x}, {:x}) original={} rust={} {:x?} x {:x?}", end, start, r, n, mo, mr));
    r
}

/// Comparer for `database_compare_clubs_by_short_name`.
pub(crate) unsafe extern "C" fn compare_database_compare_clubs_by_short_name(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_DATABASE_COMPARE_CLUBS_BY_SHORT_NAME as u32)(a, b);
    let n = database_compare_clubs_by_short_name(a, b);
    SCOREBOARD.record(r == n, || format!("database_compare_clubs_by_short_name({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `database_compare_staff_by_full_name`.
pub(crate) unsafe extern "C" fn compare_database_compare_staff_by_full_name(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_DATABASE_COMPARE_STAFF_BY_FULL_NAME as u32)(a, b);
    let n = database_compare_staff_by_full_name(a, b);
    SCOREBOARD.record(r == n, || format!("database_compare_staff_by_full_name({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `database_staff_matches_names`.
pub(crate) unsafe extern "C" fn compare_database_staff_matches_names(person: u32, name: u32, surname: u32, common: u32, data: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, u32, u32) -> u32>(IDX_DATABASE_STAFF_MATCHES_NAMES as u32);
    if person == 0 {
        return o(person, name, surname, common, data); // message box: original only
    }
    let r = o(person, name, surname, common, data);
    let n = database_staff_matches_names(person, name, surname, common, data);
    SCOREBOARD.record(r == n, || format!("database_staff_matches_names({:x}, {:x}, {:x}, {:x}, {:x}) original={} rust={}", person, name, surname, common, data, r, n));
    r
}

/// Comparer for `database_compare_clubs_by_latitude`.
pub(crate) unsafe extern "C" fn compare_database_compare_clubs_by_latitude(a: u32, b: u32) -> i32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_DATABASE_COMPARE_CLUBS_BY_LATITUDE as u32);
    if read_usize(a) == 0 || read_usize(b) == 0 {
        return o(a, b); // message box: original only
    }
    let r = o(a, b);
    let n = database_compare_clubs_by_latitude(a, b);
    SCOREBOARD.record(r == n, || format!("database_compare_clubs_by_latitude({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `database_compare_clubs_by_longitude`.
pub(crate) unsafe extern "C" fn compare_database_compare_clubs_by_longitude(a: u32, b: u32) -> i32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_DATABASE_COMPARE_CLUBS_BY_LONGITUDE as u32);
    if read_usize(a) == 0 || read_usize(b) == 0 {
        return o(a, b); // message box: original only
    }
    let r = o(a, b);
    let n = database_compare_clubs_by_longitude(a, b);
    SCOREBOARD.record(r == n, || format!("database_compare_clubs_by_longitude({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `club_has_enough_defenders`.
pub(crate) unsafe extern "C" fn compare_club_has_enough_defenders(club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_CLUB_HAS_ENOUGH_DEFENDERS as u32)(club);
    let n = club_has_enough_defenders(club);
    SCOREBOARD.record(r == n, || format!("club_has_enough_defenders({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `club_has_enough_midfielders`.
pub(crate) unsafe extern "C" fn compare_club_has_enough_midfielders(club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_CLUB_HAS_ENOUGH_MIDFIELDERS as u32)(club);
    let n = club_has_enough_midfielders(club);
    SCOREBOARD.record(r == n, || format!("club_has_enough_midfielders({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `club_has_enough_strikers`.
pub(crate) unsafe extern "C" fn compare_club_has_enough_strikers(club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_CLUB_HAS_ENOUGH_STRIKERS as u32)(club);
    let n = club_has_enough_strikers(club);
    SCOREBOARD.record(r == n, || format!("club_has_enough_strikers({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `club_has_enough_hard_workers`.
pub(crate) unsafe extern "C" fn compare_club_has_enough_hard_workers(club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_CLUB_HAS_ENOUGH_HARD_WORKERS as u32)(club);
    let n = club_has_enough_hard_workers(club);
    SCOREBOARD.record(r == n, || format!("club_has_enough_hard_workers({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `club_has_fit_goalkeeper`.
pub(crate) unsafe extern "C" fn compare_club_has_fit_goalkeeper(club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_CLUB_HAS_FIT_GOALKEEPER as u32)(club);
    let n = club_has_fit_goalkeeper(club);
    SCOREBOARD.record(r == n, || format!("club_has_fit_goalkeeper({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `club_has_ball_winning_midfielders`.
pub(crate) unsafe extern "C" fn compare_club_has_ball_winning_midfielders(club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_CLUB_HAS_BALL_WINNING_MIDFIELDERS as u32)(club);
    let n = club_has_ball_winning_midfielders(club);
    SCOREBOARD.record(r == n, || format!("club_has_ball_winning_midfielders({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `club_lacks_aerial_strikers`.
pub(crate) unsafe extern "C" fn compare_club_lacks_aerial_strikers(club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_CLUB_LACKS_AERIAL_STRIKERS as u32)(club);
    let n = club_lacks_aerial_strikers(club);
    SCOREBOARD.record(r == n, || format!("club_lacks_aerial_strikers({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `club_lacks_aerial_defenders`.
pub(crate) unsafe extern "C" fn compare_club_lacks_aerial_defenders(club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_CLUB_LACKS_AERIAL_DEFENDERS as u32)(club);
    let n = club_lacks_aerial_defenders(club);
    SCOREBOARD.record(r == n, || format!("club_lacks_aerial_defenders({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `club_lacks_fast_defenders`.
pub(crate) unsafe extern "C" fn compare_club_lacks_fast_defenders(club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_CLUB_LACKS_FAST_DEFENDERS as u32)(club);
    let n = club_lacks_fast_defenders(club);
    SCOREBOARD.record(r == n, || format!("club_lacks_fast_defenders({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `club_has_fast_striker`.
pub(crate) unsafe extern "C" fn compare_club_has_fast_striker(club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_CLUB_HAS_FAST_STRIKER as u32)(club);
    let n = club_has_fast_striker(club);
    SCOREBOARD.record(r == n, || format!("club_has_fast_striker({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `club_has_two_creative_midfielders`.
pub(crate) unsafe extern "C" fn compare_club_has_two_creative_midfielders(club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_CLUB_HAS_TWO_CREATIVE_MIDFIELDERS as u32)(club);
    let n = club_has_two_creative_midfielders(club);
    SCOREBOARD.record(r == n, || format!("club_has_two_creative_midfielders({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `club_squad_strength_band`.
pub(crate) unsafe extern "C" fn compare_club_squad_strength_band(club: u32, other: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u8>(IDX_CLUB_SQUAD_STRENGTH_BAND as u32)(club, other);
    let n = club_squad_strength_band(club, other);
    SCOREBOARD.record(r == n, || format!("club_squad_strength_band({:x}, {:x}) original={} rust={}", club, other, r, n));
    r
}

/// Comparer for `club_reputation_for_staff`.
pub(crate) unsafe extern "C" fn compare_club_reputation_for_staff(club: u32, person: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_CLUB_REPUTATION_FOR_STAFF as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(G_CONTRACT_LOOKUP_RESULT as usize as u32, 4)], || o(club, person),
        || club_reputation_for_staff(club, person));
    // the callers read only ax (movsx)
    SCOREBOARD.record(igual && r as u16 == n as u16, || format!("club_reputation_for_staff({:x}, {:x}) original={:x} rust={:x} {:x?} x {:x?}", club, person, r, n, mo, mr));
    r
}

/// Comparer for `staff_count_disliked_staff_at_club`.
pub(crate) unsafe extern "C" fn compare_staff_count_disliked_staff_at_club(person: u32, club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u8>(IDX_STAFF_COUNT_DISLIKED_STAFF_AT_CLUB as u32)(person, club);
    let n = staff_count_disliked_staff_at_club(person, club);
    SCOREBOARD.record(r == n, || format!("staff_count_disliked_staff_at_club({:x}, {:x}) original={} rust={}", person, club, r, n));
    r
}

/// Comparer for `staff_count_favoured_staff_at_club`.
pub(crate) unsafe extern "C" fn compare_staff_count_favoured_staff_at_club(person: u32, club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u8>(IDX_STAFF_COUNT_FAVOURED_STAFF_AT_CLUB as u32)(person, club);
    let n = staff_count_favoured_staff_at_club(person, club);
    SCOREBOARD.record(r == n, || format!("staff_count_favoured_staff_at_club({:x}, {:x}) original={} rust={}", person, club, r, n));
    r
}

/// Comparer for `staff_remove_favoured_club`.
pub(crate) unsafe extern "C" fn compare_staff_remove_favoured_club(person: u32, club: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_STAFF_REMOVE_FAVOURED_CLUB as u32);
    let pref = staff_preferences(Staff(person));
    if pref == 0 {
        return o(person, club); // writes nothing
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[((pref + 4) as usize as u32, 12)], || o(person, club), || staff_remove_favoured_club(person, club));
    SCOREBOARD.record(igual && r == n, || format!("staff_remove_favoured_club({:x}, {:x}) {:x}/{:x} {:x?} x {:x?}", person, club, r, n, mo, mr));
    r
}

/// Comparer for `club_remove_favoured_staff`.
pub(crate) unsafe extern "C" fn compare_club_remove_favoured_staff(club: u32, person: u32) -> u32 {
    let club = Club(club);
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_CLUB_REMOVE_FAVOURED_STAFF as u32);
    if club.is_null() {
        return o(club.addr(), person);
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[((club.addr() + club::FAV_STAFF1) as usize as u32, 12)], || o(club.addr(), person), || club_remove_favoured_staff(club.addr(), person));
    SCOREBOARD.record(igual && r == n, || format!("club_remove_favoured_staff({:x}, {:x}) {:x}/{:x} {:x?} x {:x?}", club.addr(), person, r, n, mo, mr));
    r
}

/// Comparer for `staff_remove_favoured_staff`.
pub(crate) unsafe extern "C" fn compare_staff_remove_favoured_staff(person: u32, target: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_STAFF_REMOVE_FAVOURED_STAFF as u32);
    let pref = staff_preferences(Staff(person));
    if pref == 0 {
        return o(person, target);
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[((pref + preferences::STAFF_FAVOURITE_STAFF1) as usize as u32, 12)], || o(person, target), || staff_remove_favoured_staff(person, target));
    SCOREBOARD.record(igual && r == n, || format!("staff_remove_favoured_staff({:x}, {:x}) {:x}/{:x} {:x?} x {:x?}", person, target, r, n, mo, mr));
    r
}

/// Comparer for `staff_remove_disliked_staff`.
pub(crate) unsafe extern "C" fn compare_staff_remove_disliked_staff(person: u32, target: u32) -> u32 {
    let person = Staff(person);
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_STAFF_REMOVE_DISLIKED_STAFF as u32);
    let pref = if person.is_null() { 0 } else { person.staff_preferences() };
    if pref == 0 {
        return o(person.addr(), target); // writes nothing
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[((pref + preferences::STAFF_DISLIKED_STAFF1) as usize as u32, 12)], || o(person.addr(), target), || staff_remove_disliked_staff(person.addr(), target));
    SCOREBOARD.record(igual && r == n, || format!("staff_remove_disliked_staff({:x}, {:x}) {:x}/{:x} {:x?} x {:x?}", person.addr(), target, r, n, mo, mr));
    r
}

/// Comparer for `staff_get_favoured_staff`.
pub(crate) unsafe extern "C" fn compare_staff_get_favoured_staff(person: u32, array: u32, n: *mut i8) -> *mut i8 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, *mut i8) -> *mut i8>(IDX_STAFF_GET_FAVOURED_STAFF as u32);
    let with_array = [(array, 12), (n as u32, 1)];
    let regions: &[(u32, u32)] = if array == 0 { &with_array[1..] } else { &with_array };
    let (r, x, igual, mo, mr) = crate::comparison::side_by_side_light(regions, || o(person, array, n), || staff_get_favoured_staff(person, array, n));
    SCOREBOARD.record(igual && r == x, || format!("staff_get_favoured_staff({:x}, {:x}) {:x?} x {:x?}", person, array, mo, mr));
    r
}

/// Comparer for `club_is_in_season`.
pub(crate) unsafe extern "C" fn compare_club_is_in_season(club: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_CLUB_IS_IN_SEASON as u32)(club);
    let n = club_is_in_season(club);
    SCOREBOARD.record(r == n, || format!("club_is_in_season({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `club_is_in_major_nation`.
pub(crate) unsafe extern "C" fn compare_club_is_in_major_nation(club: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_CLUB_IS_IN_MAJOR_NATION as u32)(club);
    let n = club_is_in_major_nation(club);
    SCOREBOARD.record(r == n, || format!("club_is_in_major_nation({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `nation_is_major_nation`.
pub(crate) unsafe extern "C" fn compare_nation_is_major_nation(nation: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_NATION_IS_MAJOR_NATION as u32)(nation);
    let n = nation_is_major_nation(nation);
    SCOREBOARD.record(r == n, || format!("nation_is_major_nation({:x}) original={} rust={}", nation, r, n));
    r
}

/// Comparer for `staff_clear_opinion_links`.
pub(crate) unsafe extern "C" fn compare_staff_clear_opinion_links(person: u32) {
    let o = original_fn::<unsafe extern "C" fn(u32)>(IDX_STAFF_CLEAR_OPINION_LINKS as u32);
    let Some(c) = database_staff_state_record(person) else { return o(person) }; // writes nothing
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&[(c as usize as u32, 79)], || o(person), || staff_clear_opinion_links(person));
    SCOREBOARD.record(igual, || format!("staff_clear_opinion_links({:x}) {:x?} x {:x?}", person, mo, mr));
}

/// Comparer for `staff_add_opinion_link`.
pub(crate) unsafe extern "C" fn compare_staff_add_opinion_link(person: u32, other: u32, value: i32) {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, i32)>(IDX_STAFF_ADD_OPINION_LINK as u32);
    let Some(c) = database_staff_state_record(person) else { return o(person, other, value) };
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&[(c as usize as u32, 79)], || o(person, other, value),
        || staff_add_opinion_link(person, other, value));
    SCOREBOARD.record(igual, || format!("staff_add_opinion_link({:x}, {:x}, {}) {:x?} x {:x?}", person, other, value, mo, mr));
}

/// Comparer for `staff_remove_opinion_link`.
pub(crate) unsafe extern "C" fn compare_staff_remove_opinion_link(person: u32, value: i32) {
    let o = original_fn::<unsafe extern "C" fn(u32, i32)>(IDX_STAFF_REMOVE_OPINION_LINK as u32);
    let Some(c) = database_staff_state_record(person) else { return o(person, value) };
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&[(c as usize as u32, 79)], || o(person, value), || staff_remove_opinion_link(person, value));
    SCOREBOARD.record(igual, || format!("staff_remove_opinion_link({:x}, {}) {:x?} x {:x?}", person, value, mo, mr));
}

/// Comparer for `database_get_club_assistant`.
pub(crate) unsafe extern "C" fn compare_database_get_club_assistant(club: u32) -> u32 {
    let club = Club(club);
    let o = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_DATABASE_GET_CLUB_ASSISTANT as u32);
    if club.is_null() {
        return o(club.addr()); // message box: original only
    }
    // the club’s +0x244 flag, which 0x540a50 clears when it rejects the partner
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[((club.addr() + club::HAS_LINKED_CLUB) as usize as u32, 1)], || o(club.addr()), || database_get_club_assistant(club.addr()));
    SCOREBOARD.record(igual && r == n, || format!("database_get_club_assistant({:x}) original={:x} rust={:x} {:x?} x {:x?}", club.addr(), r, n, mo, mr));
    r
}

/// Comparer for `database_get_club_coaches`.
pub(crate) unsafe extern "C" fn compare_database_get_club_coaches(club: u32, array: *mut u32) -> u32 {
    let club = Club(club);
    let o = original_fn::<unsafe extern "C" fn(u32, *mut u32) -> u32>(IDX_DATABASE_GET_CLUB_COACHES as u32);
    if club.is_null() {
        return o(club.addr(), array); // message box: original only
    }
    // the club’s vector and flag +0x244, which 0x540a50 zeroes when it rejects the partner
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(array as u32 as usize as u32, 20), ((club.addr() + club::HAS_LINKED_CLUB) as usize as u32, 1)],
        || o(club.addr(), array), || database_get_club_coaches(club.addr(), array));
    SCOREBOARD.record(igual && r == n, || format!("database_get_club_coaches({:x}) original={} rust={} {:x?} x {:x?}", club.addr(), r, n, mo, mr));
    r
}

/// Comparer for `database_count_club_coaches`.
pub(crate) unsafe extern "C" fn compare_database_count_club_coaches(club: u32) -> u8 {
    let club = Club(club);
    let o = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_DATABASE_COUNT_CLUB_COACHES as u32);
    if club.is_null() {
        return o(club.addr()); // message box: original only
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[((club.addr() + club::HAS_LINKED_CLUB) as usize as u32, 1)], || o(club.addr()), || database_count_club_coaches(club.addr()));
    SCOREBOARD.record(igual && r == n, || format!("database_count_club_coaches({:x}) original={} rust={} {:x?} x {:x?}", club.addr(), r, n, mo, mr));
    r
}

/// Comparer for `nome_em_ingles`, the English names (`nation_get_english_three_letter_name`, `comp_get_english_name`, `staff_comp_get_english_name`) (comparison mode: see the header of
/// motor.rs).
///
/// With the names language ([0x9b5984]) ≠ 0 and ≠ 1 and the eng.lng table ([0xae2408]) still null, the first use
/// allocates and loads under the SEH frame: only the original routine.
///
/// Otherwise both run, comparing the returned pointer (no effect on memory).
pub(crate) unsafe fn compare_nome_em_ingles(name: &str, x: u32, o: unsafe extern "C" fn(u32) -> u32, r: unsafe extern "C" fn(u32) -> u32) -> u32 {
    let language = read_u32(G_DATABASE_NAMES_LANGUAGE);
    if language != 0 && language != 1 && *(G_ENGLISH_NAME_TABLES as *const u32) == 0 {
        return o(x);
    }
    let a = o(x);
    let b = r(x);
    SCOREBOARD.record(a == b, || format!("{}({:x}) language {} original={:x} rust={:x}", name, x, language, a, b));
    a
}

/// Comparer for `nation_get_english_three_letter_name`.
pub(crate) unsafe extern "C" fn compare_nation_get_english_three_letter_name(nation: u32) -> u32 {
    compare_nome_em_ingles("nation_get_english_three_letter_name", nation, original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_NATION_GET_ENGLISH_THREE_LETTER_NAME as u32), nation_get_english_three_letter_name)
}

/// Comparer for `comp_get_english_name`.
pub(crate) unsafe extern "C" fn compare_comp_get_english_name(comp: u32) -> u32 {
    compare_nome_em_ingles("comp_get_english_name", comp, original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_COMP_GET_ENGLISH_NAME as u32), comp_get_english_name)
}

/// Comparer for `staff_comp_get_english_name`.
pub(crate) unsafe extern "C" fn compare_staff_comp_get_english_name(comp: u32) -> u32 {
    compare_nome_em_ingles("staff_comp_get_english_name", comp, original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_STAFF_COMP_GET_ENGLISH_NAME as u32), staff_comp_get_english_name)
}

/// Comparer for `stadium_get_english_name`.
pub(crate) unsafe extern "C" fn compare_stadium_get_english_name(stadium: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_STADIUM_GET_ENGLISH_NAME as u32);
    let language = read_u32(G_DATABASE_NAMES_LANGUAGE);
    if language != 0 && language != 1 && *(G_ENGLISH_NAME_TABLES as *const u32) == 0 {
        return o(stadium); // first use (allocates and loads): original only
    }
    let r = o(stadium);
    let n = stadium_get_english_name(stadium);
    SCOREBOARD.record(r == n, || format!("stadium_get_english_name({:x}) language {} original={:x} rust={:x}", stadium, language, r, n));
    r
}

/// Comparador: as duas a partir do mesmo buffer do caminho (0xde279c, 0x104 bytes); compara a resposta e o caminho
/// montado (acusa o nome trocado mesmo sem o arquivo na pasta).
pub(crate) unsafe extern "C" fn compare_database_language_file_exists(language: i32) -> i32 {
    let o = original_fn::<unsafe extern "C" fn(i32) -> i32>(IDX_DATABASE_LANGUAGE_FILE_EXISTS as u32);
    let (r, x, igual, _, _) = crate::comparison::side_by_side(&[(0xde279c, 0x104)], || o(language), || database_language_file_exists(language));
    SCOREBOARD.record(igual && r == x, || format!("database_language_file_exists({}) original={} rust={} path equal {}", language, r, x, igual));
    r
}

/// Comparer for `eng_lng_free_tables`.
pub(crate) unsafe extern "thiscall" fn compare_eng_lng_free_tables(t: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_ENG_LNG_FREE_TABLES as u32)(t)
}

/// Comparer for `database_generate_extra_non_playing_staff` (`database_generate_extra_non_playing_staff`; comparison mode: see the header of motor.rs).
///
/// Original and copy side by side over the whole club and person tables, [0x9b59b4], the text at 0xde1f64 and the
/// random generator state (the copy without counting draws). With a person of job 8 outside the slots (error box), only
/// the original runs. Overflowing the 23,000 (error box) is not anticipated here: the factory database generates far
/// fewer.
pub(crate) unsafe extern "C" fn compare_database_generate_extra_non_playing_staff() -> u32 {
    let o = original_fn::<unsafe extern "C" fn() -> u32>(IDX_DATABASE_GENERATE_EXTRA_NON_PLAYING_STAFF as u32);
    if coaches_missing_from_club().next().is_some() {
        return o();
    }
    let mut regions = crate::rng::STATE_REGIONS.to_vec();
    regions.push((G_EMPTY_COMMON_NAME_INDEX, 4));
    regions.push((0xde1f64, 0x40));
    regions.push((read_usize(G_CLUB_TABLE), read_i32(G_CLUB_COUNT).max(0) as u32 * club::SIZE));
    regions.push((read_usize(G_STAFF_TABLE), read_i32(G_STAFF_COUNT).max(0) as u32 * staff::SIZE));
    let (r, m, igual, mut mo, mut mr) = crate::comparison::side_by_side(&regions, || o(),
        || crate::rng::without_counting(|| database_generate_extra_non_playing_staff()));
    let onde = first_memory_difference(&mo, &mr);
    SCOREBOARD.record(igual && r == m, || match onde {
        Some((a, x, y)) => format!("database_generate_extra_non_playing_staff: original={} rust={}, diverge em {:x} original={:02x} rust={:02x}", r, m, a, x, y),
        None => format!("database_generate_extra_non_playing_staff: original={} rust={}", r, m),
    });
    // simplification: 29 MB per snapshot; they do not go back to the leftovers
    mo.0.clear();
    mr.0.clear();
    r
}

/// Comparer for `database_trim_club_table`.
pub(crate) unsafe extern "C" fn compare_database_trim_club_table(size: u32) {
    original_fn::<unsafe extern "C" fn(u32)>(IDX_DATABASE_TRIM_CLUB_TABLE as u32)(size)
}

/// Comparer for `database_prune_comp_history_table`.
pub(crate) unsafe extern "C" fn compare_database_prune_comp_history_table() {
    original_fn::<unsafe extern "C" fn()>(IDX_DATABASE_PRUNE_COMP_HISTORY_TABLE as u32)()
}

/// Comparer for `resolve_database_indexes`.
pub(crate) unsafe extern "C" fn compare_resolve_database_indexes(leniente: u32) {
    let o = original_fn::<unsafe extern "C" fn(u32)>(IDX_RESOLVE_DATABASE_INDEXES as u32);
    let gi = |a: u32| read_i32(a);
    let rd = |a: u32| read_usize(a);
    let (persons, n) = (rd(G_STAFF_TABLE), gi(G_STAFF_COUNT));
    let caixa = (0..n.max(0) as u32).any(|i| PERSON_RANGE_CHECK_FIELDS.iter().any(|&(d, teto, ..)| gi(persons + i * staff::SIZE + d) >= gi(teto)));
    if caixa {
        return o(leniente);
    }
    let mut regions = vec![(0xde1f64u32, 0x80u32)];
    for &(p, cont, tam) in DATABASE_TABLES.iter() {
        if rd(p) != 0 && gi(cont) > 0 {
            regions.push((rd(p), gi(cont) as u32 * tam));
        }
    }
    let (_, _, igual, mut mo, mut mr) = crate::comparison::side_by_side(&regions, || o(leniente), || resolve_database_indexes(leniente));
    let onde = first_memory_difference(&mo, &mr);
    SCOREBOARD.record(igual, || match onde {
        Some((a, x, y)) => format!("resolve_database_indexes({}): diverge em {:x} original={:02x} rust={:02x}", leniente, a, x, y),
        None => format!("resolve_database_indexes({}): diverge", leniente),
    });
    // simplification: ~50 MB per photo; they do not return to the leftovers
    mo.0.clear();
    mr.0.clear();
}

/// Comparer for `database_sort_clubs_by_reputation`.
pub(crate) unsafe extern "C" fn compare_database_sort_clubs_by_reputation(redo: u32) {
    let o = original_fn::<unsafe extern "C" fn(u32)>(IDX_DATABASE_SORT_CLUBS_BY_REPUTATION as u32);
    let v = read_usize(G_CLUB_REPUTATION_ORDER);
    let n = read_i32(G_CLUB_COUNT);
    if v == 0 || n <= 0 {
        return o(redo);
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&[(v as usize as u32, (n as u32 * 4) as usize as u32)], || o(redo), || database_sort_clubs_by_reputation(redo));
    let onde = first_memory_difference(&mo, &mr);
    SCOREBOARD.record(igual, || format!("database_sort_clubs_by_reputation({}): diverge em {:x?}", redo as u8, onde));
}

/// Comparer for `database_free_staff_history_table`.
pub(crate) unsafe extern "C" fn compare_database_free_staff_history_table() {
    original_fn::<unsafe extern "C" fn()>(IDX_DATABASE_FREE_STAFF_HISTORY_TABLE as u32)()
}

/// Comparer for `database_free_staff_comp_history_table`.
pub(crate) unsafe extern "C" fn compare_database_free_staff_comp_history_table() {
    original_fn::<unsafe extern "C" fn()>(IDX_DATABASE_FREE_STAFF_COMP_HISTORY_TABLE as u32)()
}

/// Comparer for `database_grow_comp_history_table`.
pub(crate) unsafe extern "C" fn compare_database_grow_comp_history_table(n: i32) -> u32 {
    original_fn::<unsafe extern "C" fn(i32) -> u32>(IDX_DATABASE_GROW_COMP_HISTORY_TABLE as u32)(n)
}

/// Comparer for `qsort_comparator_club_ids_by_reputation`.
pub(crate) unsafe extern "C" fn compare_qsort_comparator_club_ids_by_reputation(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_QSORT_COMPARATOR_CLUB_IDS_BY_REPUTATION as u32)(a, b);
    let n = qsort_comparator_club_ids_by_reputation(a, b);
    SCOREBOARD.record(r == n, || format!("qsort_comparator_club_ids_by_reputation({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `qsort_comparator_squad_by_player_0xb`.
pub(crate) unsafe extern "C" fn compare_qsort_comparator_squad_by_player_0xb(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_QSORT_COMPARATOR_SQUAD_BY_PLAYER_0XB as u32)(a, b);
    let n = qsort_comparator_squad_by_player_0xb(a, b);
    SCOREBOARD.record(r == n, || format!("qsort_comparator_squad_by_player_0xb({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `compare_staff_by_player_ability_desc`.
pub(crate) unsafe extern "C" fn compare_compare_staff_by_player_ability_desc(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_COMPARE_STAFF_BY_PLAYER_ABILITY_DESC as u32)(a, b);
    let n = compare_staff_by_player_ability_desc(a, b);
    SCOREBOARD.record(r == n, || format!("compare_staff_by_player_ability_desc({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `normalizacao_do_jogador` (comparison mode: see the header of motor.rs): the comparer of `0x538bc0` and
/// `0x538ec0`.
///
/// Compares the whole player (70 bytes) and byte `+0x58` of the person, with the training manager ([`0xde1f44`]) zeroed
/// on both sides (taking away and giving back the progress touches the training tables, outside the regions); with a
/// training manager, the original routine then runs for real from the same state.
pub(crate) unsafe fn compare_player_normalisation(o: unsafe extern "C" fn(u32), rust: unsafe extern "C" fn(u32), person: u32,
                                           name: &'static str) {
    let person = Staff(person);
    let player = if person.is_null() { 0 } else { person.player().addr() };
    if player == 0 {
        return o(person.addr()); // does nothing: original only
    }
    let regions = [(player, 70), (person.addr() + staff::DETERMINATION, 1)];
    let manager = read_usize(G_TRAINING_MANAGER);
    let before = crate::comparison::MemorySnapshot::read(&regions);
    write_usize(G_TRAINING_MANAGER, 0);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&regions, || o(person.addr()), || rust(person.addr()));
    write_usize(G_TRAINING_MANAGER, manager);
    SCOREBOARD.record(igual, || format!("{}({:x}) {:x?} x {:x?}", name, person.addr(), mo, mr));
    if manager != 0 {
        before.write_back();
        o(person.addr());
    }
}

/// Comparer for `staff_normalise_player_physical_attributes`.
pub(crate) unsafe extern "C" fn compare_staff_normalise_player_physical_attributes(person: u32) {
    compare_player_normalisation(original_fn::<unsafe extern "C" fn(u32)>(IDX_STAFF_NORMALISE_PLAYER_PHYSICAL_ATTRIBUTES as u32), staff_normalise_player_physical_attributes, person,
        "staff_normalise_player_physical_attributes");
}

/// Comparer for `database_pick_second_name_by_weight`.
pub(crate) unsafe extern "C" fn compare_database_pick_second_name_by_weight(nation: u32) -> u32 {
    // only the CRT rand() changes ([0xad6c30]): the state is restored between the sides and the copy does not count
    let o = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_DATABASE_PICK_SECOND_NAME_BY_WEIGHT as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&crate::rng::STATE_REGIONS, || o(nation),
        || crate::rng::without_counting(|| database_pick_second_name_by_weight(nation)));
    SCOREBOARD.record(igual && r == n, || format!("database_pick_second_name_by_weight({:x}) original={:x} rust={:x} {:x?} x {:x?}", nation, r, n, mo, mr));
    r
}

/// Comparer for `staff_normalise_player_attributes`.
pub(crate) unsafe extern "C" fn compare_staff_normalise_player_attributes(person: u32) {
    compare_player_normalisation(original_fn::<unsafe extern "C" fn(u32)>(IDX_STAFF_NORMALISE_PLAYER_ATTRIBUTES as u32), staff_normalise_player_attributes, person,
        "staff_normalise_player_attributes");
}

/// Comparer for `nation_get_english_name`.
pub(crate) unsafe extern "C" fn compare_nation_get_english_name(nation: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_NATION_GET_ENGLISH_NAME as u32);
    let language = read_u32(G_DATABASE_NAMES_LANGUAGE);
    if language != 0 && language != 1 && *(G_ENGLISH_NAME_TABLES as *const u32) == 0 {
        return o(nation); // first use (allocates and loads): original only
    }
    let r = o(nation);
    let n = nation_get_english_name(nation);
    SCOREBOARD.record(r == n, || format!("nation_get_english_name({:x}) language {} original={:x} rust={:x}", nation, language, r, n));
    r
}

/// Comparer for `club_get_english_short_name`.
pub(crate) unsafe extern "C" fn compare_club_get_english_short_name(club: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_CLUB_GET_ENGLISH_SHORT_NAME as u32);
    let language = read_u32(G_DATABASE_NAMES_LANGUAGE);
    if language != 0 && language != 1 && *(G_ENGLISH_NAME_TABLES as *const u32) == 0 {
        return o(club); // first use (allocates and loads): original only
    }
    let r = o(club);
    let n = club_get_english_short_name(club);
    SCOREBOARD.record(r == n, || format!("club_get_english_short_name({:x}) language {} original={:x} rust={:x}", club, language, r, n));
    r
}

/// Comparer for `times_a_e_b`.
pub(crate) unsafe fn compare_times_a_e_b(name: &'static str, original: impl FnOnce(), rust: impl FnOnce()) {
    let regions = ab_team_regions();
    let (_, _, igual, mut mo, mut mr) = crate::comparison::side_by_side(&regions, original, rust);
    let onde = mo.0.iter().zip(&mr.0).find_map(|((e, x), (_, y))| {
        x.iter().zip(y).position(|(a, b)| a != b).map(|k| (e + (k as u32), x[k], y[k]))
    });
    SCOREBOARD.record(igual, || match onde {
        Some((a, x, y)) => format!("{}: diverge em {:x} original={:02x} rust={:02x}", name, a, x, y),
        None => format!("{}: diverge", name),
    });
    mo.0.clear();
    mr.0.clear();
}

/// Comparer for `database_trim_senior_and_b_team_squads`.
pub(crate) unsafe extern "C" fn compare_database_trim_senior_and_b_team_squads() {
    let o = original_fn::<unsafe extern "C" fn()>(IDX_DATABASE_TRIM_SENIOR_AND_B_TEAM_SQUADS as u32);
    compare_times_a_e_b("database_trim_senior_and_b_team_squads", || o(), || database_trim_senior_and_b_team_squads());
}

/// Comparer for `database_merge_b_team_staff`.
pub(crate) unsafe extern "C" fn compare_database_merge_b_team_staff() {
    let o = original_fn::<unsafe extern "C" fn()>(IDX_DATABASE_MERGE_B_TEAM_STAFF as u32);
    compare_times_a_e_b("database_merge_b_team_staff", || o(), || database_merge_b_team_staff());
}

/// Comparer for `database_build_nation_name_index`.
///
/// The original routine builds the index; the copy builds another (new malloc), the two are compared byte by byte, the
/// copy's is freed (free `exe::crt_free`) and the original's goes back to [0xae2338].
///
/// It changes the heap in comparison mode (its fingerprint is not a criterion).
pub(crate) unsafe extern "C" fn compare_database_build_nation_name_index() {
    original_fn::<unsafe extern "C" fn()>(IDX_DATABASE_BUILD_NATION_NAME_INDEX as u32)();
    let t = read_usize(G_NATION_NAME_INDEX_TABLE);
    let n = read_i32(G_NATION_COUNT).max(0) as u32 * 0x24;
    if t == 0 || n == 0 {
        return;
    }
    let mut buffer = vec![0u8; n as usize];
    let r = buffer.as_mut_ptr() as u32;
    write_usize(G_NATION_NAME_INDEX_TABLE, r);
    let ((), fix) = crate::comparison::with_fix_check(|| fill_nation_name_index(r));
    let original = core::slice::from_raw_parts(t as *const u8, n as usize);
    let copy = core::slice::from_raw_parts(r as *const u8, n as usize);
    let onde = original.iter().zip(copy).position(|(a, b)| a != b);
    // the fix 0x539750 writes the last group's stretch, which the original left out
    SCOREBOARD.record(onde.is_none() || fix, || {
        let k = onde.unwrap_or(0) & !3;
        format!("database_build_nation_name_index: diverge in the nation {} +{:#x} original={} rust={}", k / 0x24, k % 0x24,
            read_i32(t + (k as u32)), read_i32(r + (k as u32)))
    });
    write_usize(G_NATION_NAME_INDEX_TABLE, t);
}

/// Comparer for `database_remove_staff_from_club`.
pub(crate) unsafe extern "C" fn compare_database_remove_staff_from_club(club: u32, person: u32, data: u32, disable: u32, how_player: u32) -> u32 {
    let club = Club(club);
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, u32, u32) -> u32>(IDX_DATABASE_REMOVE_STAFF_FROM_CLUB as u32);
    if club.is_null() || person == 0 {
        return o(club.addr(), person, data, disable, how_player); // 0 or box: original only
    }
    // the club, the person and, for the senior national team, the U21 (the only other place the routine zeroes)
    let mut regions = vec![(club.addr(), 581), (person, 110)];
    let (id, n, nacoes) = (read_i32(club.addr()), read_i32(G_CLUB_COUNT), read_i32(G_NATION_COUNT));
    let nation = club.nation().addr();
    if id >= n.wrapping_sub(nacoes.wrapping_mul(2)) && id < n.wrapping_sub(nacoes) && nation != 0 {
        let s = exe::database_get_national_u21_team(nation);
        if s != club.addr() {
            regions.push((s, 581));
        }
    }
    let (r, m, igual, mo, mr) = crate::comparison::side_by_side(&regions, || o(club.addr(), person, data, disable, how_player),
        || database_remove_staff_from_club(club.addr(), person, data, disable, how_player));
    SCOREBOARD.record(igual && r == m, || format!("database_remove_staff_from_club({:x}, {:x}, {}, {}) original={} rust={} {:x?} x {:x?}",
        club.addr(), person, data != 0, disable, r, m, mo, mr));
    r
}

/// Comparer for `database_get_club_scouts`.
pub(crate) unsafe extern "C" fn compare_database_get_club_scouts(club: u32, array: *mut u32) -> u32 {
    let club = Club(club);
    let o = original_fn::<unsafe extern "C" fn(u32, *mut u32) -> u32>(IDX_DATABASE_GET_CLUB_SCOUTS as u32);
    if club.is_null() {
        return o(club.addr(), array); // message box: original only
    }
    // the club’s vector and flag +0x244, which 0x540a50 zeroes when it rejects the partner
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(array as u32 as usize as u32, 28), ((club.addr() + club::HAS_LINKED_CLUB) as usize as u32, 1)],
        || o(club.addr(), array), || database_get_club_scouts(club.addr(), array));
    SCOREBOARD.record(igual && r == n, || format!("database_get_club_scouts({:x}) original={} rust={} {:x?} x {:x?}", club.addr(), r, n, mo, mr));
    r
}

/// Comparer for `get_adjective_form_index`.
pub(crate) unsafe extern "C" fn compare_get_adjective_form_index(index: u32, language: u32) -> u8 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u8>(IDX_GET_ADJECTIVE_FORM_INDEX as u32);
    let r = o(index, language);
    let n = get_adjective_form_index(index, language);
    SCOREBOARD.record(r == n, || format!("get_adjective_form_index({}, language {}) original={} rust={}", index as u8 as i8, language, r, n));
    r
}

/// Comparer for `staff_get_non_player_attribute`.
pub(crate) unsafe extern "C" fn compare_staff_get_non_player_attribute(person: u32, attribute: u32) -> u8 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u8>(IDX_STAFF_GET_NON_PLAYER_ATTRIBUTE as u32);
    let r = o(person, attribute);
    let a = attribute as u8 as i8;
    if person == 0 || !(1..=12).contains(&a) {
        return r; // message box: original only
    }
    let n = staff_get_non_player_attribute(person, attribute);
    SCOREBOARD.record(r == n, || format!("staff_get_non_player_attribute({:x}, {}) original={} rust={}", person, a, r, n));
    r
}

/// Comparer for `player_attribute_rating_with_scaled_ability`.
pub(crate) unsafe extern "C" fn compare_player_attribute_rating_with_scaled_ability(player: u32, value: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_PLAYER_ATTRIBUTE_RATING_WITH_SCALED_ABILITY as u32);
    let r = o(player, value);
    let n = player_attribute_rating_with_scaled_ability(player, value);
    SCOREBOARD.record(r == n, || format!("player_attribute_rating_with_scaled_ability({:x}, {}) original={} rust={}", player, value as u8 as i8, r, n));
    r
}

/// Comparer for `database_pick_first_name_by_weight`.
pub(crate) unsafe extern "C" fn compare_database_pick_first_name_by_weight(nation: u32) -> u32 {
    // only the CRT rand() changes ([0xad6c30]): the state is restored between the sides and the copy does not count
    let o = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_DATABASE_PICK_FIRST_NAME_BY_WEIGHT as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&crate::rng::STATE_REGIONS, || o(nation),
        || crate::rng::without_counting(|| database_pick_first_name_by_weight(nation)));
    SCOREBOARD.record(igual && r == n, || format!("database_pick_first_name_by_weight({:x}) original={:x} rust={:x} {:x?} x {:x?}", nation, r, n, mo, mr));
    r
}

/// Comparer for `database_get_comp_colours`.
pub(crate) unsafe extern "C" fn compare_database_get_comp_colours(competition: u32, front: *mut u16, bottom: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, *mut u16, *mut u16) -> u32>(IDX_DATABASE_GET_COMP_COLOURS as u32);
    if competition == 0 {
        return o(competition, front, bottom); // message box: original only
    }
    let regions = [(front as u32, 2), (bottom as u32, 2)];
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&regions, || o(competition, front, bottom),
        || database_get_comp_colours(competition, front, bottom));
    SCOREBOARD.record(igual && r == n, || format!("database_get_comp_colours({:x}) original={} rust={} {:x?} x {:x?}", competition, r, n, mo, mr));
    r
}

/// Comparer for `database_club_has_room_for_job`.
pub(crate) unsafe extern "C" fn compare_database_club_has_room_for_job(club: u32, job: u32, person: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u32>(IDX_DATABASE_CLUB_HAS_ROOM_FOR_JOB as u32);
    let r = o(club, job, person);
    let c = job as u8 as i8;
    if club == 0 || person == 0 || !(1..=15).contains(&c) || c == 14 {
        return r; // message box: original only
    }
    let n = database_club_has_room_for_job(club, job, person);
    SCOREBOARD.record(r == n, || format!("database_club_has_room_for_job({:x}, {}, {:x}) original={} rust={}", club, c, person, r, n));
    r
}

/// Comparer for `database_add_staff_to_club`.
pub(crate) unsafe extern "C" fn compare_database_add_staff_to_club(club: u32, person: u32, job: u32, data: u32, write: u32, reduzir: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, u32, u32, u32) -> u32>(IDX_DATABASE_ADD_STAFF_TO_CLUB as u32);
    if club == 0 || person == 0 {
        return o(club, person, job, data, write, reduzir); // message box: original only
    }
    // writes only to the club (581 bytes) and the person (110); 0x600a50 only queries
    let regions = [(club, club::SIZE), (person, staff::SIZE)];
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&regions, || o(club, person, job, data, write, reduzir),
        || database_add_staff_to_club(club, person, job, data, write, reduzir));
    SCOREBOARD.record(igual && r == n, || format!("database_add_staff_to_club({:x}, {:x}, {}, {:x}, {}, {}) original={} rust={} {:x?} x {:x?}",
        club, person, job as u8, data, write, reduzir, r, n, mo, mr));
    r
}

/// Comparer for `database_count_club_squad`.
pub(crate) unsafe extern "C" fn compare_database_count_club_squad(club: u32, mode: u32, filter: u32) -> u8 {
    let club = Club(club);
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u8>(IDX_DATABASE_COUNT_CLUB_SQUAD as u32);
    if club.is_null() {
        return o(club.addr(), mode, filter); // message box: original only
    }
    // 0x540a50 may zero the club’s +0x244; the filter writes the last contract to [0xae1080]
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[((club.addr() + club::HAS_LINKED_CLUB) as usize as u32, 1), (G_CONTRACT_LOOKUP_RESULT as usize as u32, 4)],
        || o(club.addr(), mode, filter), || database_count_club_squad(club.addr(), mode, filter));
    SCOREBOARD.record(igual && r == n, || format!("database_count_club_squad({:x}, {}, {}) original={} rust={} {:x?} x {:x?}", club.addr(), mode as u8, filter, r, n, mo, mr));
    r
}

/// Comparer for `database_collect_club_squad`.
pub(crate) unsafe extern "C" fn compare_database_collect_club_squad(club: u32, array: *mut u32, dobro: u32) -> u32 {
    let club = Club(club);
    let o = original_fn::<unsafe extern "C" fn(u32, *mut u32, u32) -> u32>(IDX_DATABASE_COLLECT_CLUB_SQUAD as u32);
    if club.is_null() {
        return o(club.addr(), array, dobro); // message box: original only
    }
    let regions = [(array as u32, if dobro != 0 { 400 } else { 200 }), (club.addr() + club::HAS_LINKED_CLUB, 1)];
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&regions, || o(club.addr(), array, dobro),
        || database_collect_club_squad(club.addr(), array, dobro));
    SCOREBOARD.record(igual && r == n, || format!("database_collect_club_squad({:x}, {}) original={} rust={} {:x?} x {:x?}", club.addr(), dobro, r, n, mo, mr));
    r
}

/// Comparer for `club_can_be_managed`.
pub(crate) unsafe extern "C" fn compare_club_can_be_managed(club: u32) -> u8 {
    let o = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_CLUB_CAN_BE_MANAGED as u32);
    let mark = [(club.wrapping_add(0x244), 1)];
    let regions = if club == 0 { &mark[..0] } else { &mark[..] };
    let fix = core::cell::Cell::new(false);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(regions, || o(club), || {
        let (v, acted) = crate::comparison::with_fix_check(|| club_can_be_managed(club));
        fix.set(acted);
        v
    });
    // the fix 0x544859 (every senior national team can be managed) answers 1 where the original answered 0
    SCOREBOARD.record((igual && r == n) || fix.get(), || format!("club_can_be_managed({:x}) original={} rust={} {:x?} x {:x?}", club, r, n, mo, mr));
    r
}

/// Comparer for `database_vector_to_non_player`.
pub(crate) unsafe extern "C" fn compare_database_vector_to_non_player(not_player: u32, person: u32, array: u32) -> u32 {
    let not_player = NonPlayer(not_player);
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u32>(IDX_DATABASE_VECTOR_TO_NON_PLAYER as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[((not_player.addr() + non_player::ATTACKING) as usize as u32, 21)],
        || o(not_player.addr(), person, array), || database_vector_to_non_player(not_player.addr(), person, array));
    SCOREBOARD.record(igual && r == n, || format!("database_vector_to_non_player({:x}) original={:x} rust={:x} {:x?} x {:x?}", not_player.addr(), r, n, mo, mr));
    r
}

/// Comparer for `database_vector_to_player`.
pub(crate) unsafe extern "C" fn compare_database_vector_to_player(player: u32, person: u32, array: u32) -> u32 {
    let player = PlayerSheet(player);
    let person = Staff(person);
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u32>(IDX_DATABASE_VECTOR_TO_PLAYER as u32);
    // the ATTRIBUTE_VECTOR_CELLS offsets are at +0x0f..+0x44
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[((player.addr() + player_sheet::GOALKEEPER) as usize as u32, 0x44 - 0x0f + 1), ((person.addr() + staff::DETERMINATION) as usize as u32, 1)],
        || o(player.addr(), person.addr(), array), || database_vector_to_player(player.addr(), person.addr(), array));
    SCOREBOARD.record(igual && r == n, || format!("database_vector_to_player({:x}) original={:x} rust={:x} {:x?} x {:x?}", player.addr(), r, n, mo, mr));
    r
}

/// Comparer for `staff_normalise_non_player_attributes`.
pub(crate) unsafe extern "C" fn compare_staff_normalise_non_player_attributes(person: u32) {
    let person = Staff(person);
    let o = original_fn::<unsafe extern "C" fn(u32)>(IDX_STAFF_NORMALISE_NON_PLAYER_ATTRIBUTES as u32);
    let nj = NonPlayer(if person.is_null() { 0 } else { person.non_player().addr() });
    if nj.is_null() {
        return o(person.addr()); // does nothing: original only
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&[((nj.addr() + non_player::ATTACKING) as usize as u32, 21)], || o(person.addr()),
        || staff_normalise_non_player_attributes(person.addr()));
    SCOREBOARD.record(igual, || format!("staff_normalise_non_player_attributes({:x}) {:x?} x {:x?}", person.addr(), mo, mr));
}

/// Comparer for `database_get_colour_family`.
pub(crate) unsafe extern "C" fn compare_database_get_colour_family(colour: u32) -> u8 {
    let o = original_fn::<unsafe extern "C" fn(u32) -> u8>(IDX_DATABASE_GET_COLOUR_FAMILY as u32);
    let r = o(colour);
    if colour_family(colour).is_none() {
        return r; // message box: original only
    }
    let n = database_get_colour_family(colour);
    SCOREBOARD.record(r == n, || format!("database_get_colour_family({:x}: id {}) original={} rust={}", colour, read_u32(colour), r, n));
    r
}

/// Comparer for `database_colours_clash`.
pub(crate) unsafe extern "C" fn compare_database_colours_clash(a: u32, b: u32) -> u8 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u8>(IDX_DATABASE_COLOURS_CLASH as u32);
    let r = o(a, b);
    if colour_family(a).is_none() || colour_family(b).is_none() {
        return r; // message box: original only
    }
    let n = database_colours_clash(a, b);
    SCOREBOARD.record(r == n, || format!("database_colours_clash({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `staff_compute_non_player_attribute`.
pub(crate) unsafe extern "C" fn compare_staff_compute_non_player_attribute(person: u32, not_player: u32, attribute: u32) -> u8 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u8>(IDX_STAFF_COMPUTE_NON_PLAYER_ATTRIBUTE as u32);
    let r = o(person, not_player, attribute);
    let a = attribute as u8 as i8;
    if person == 0 || !(1..=12).contains(&a) || not_player == 0 {
        return r; // message box: original only
    }
    let n = staff_compute_non_player_attribute(person, not_player, attribute);
    SCOREBOARD.record(r == n, || format!("staff_compute_non_player_attribute({:x}, {:x}, {}) original={} rust={}", person, not_player, a, r, n));
    r
}

/// Comparer for `database_pick_first_name_for_nation`.
pub(crate) unsafe extern "C" fn compare_database_pick_first_name_for_nation(nation: u32) -> u32 {
    // only the CRT’s rand() changes ([0xad6c30]): the state goes back between the sides
    let o = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_DATABASE_PICK_FIRST_NAME_FOR_NATION as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&crate::rng::STATE_REGIONS, || o(nation),
        || crate::rng::without_counting(|| database_pick_first_name_for_nation(nation)));
    SCOREBOARD.record(igual && r == n, || format!("database_pick_first_name_for_nation({:x}) original={:x} rust={:x} {:x?} x {:x?}", nation, r, n, mo, mr));
    r
}

/// Comparer for `database_pick_second_name_for_nation`.
pub(crate) unsafe extern "C" fn compare_database_pick_second_name_for_nation(nation: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_DATABASE_PICK_SECOND_NAME_FOR_NATION as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&crate::rng::STATE_REGIONS, || o(nation),
        || crate::rng::without_counting(|| database_pick_second_name_for_nation(nation)));
    SCOREBOARD.record(igual && r == n, || format!("database_pick_second_name_for_nation({:x}) original={:x} rust={:x} {:x?} x {:x?}", nation, r, n, mo, mr));
    r
}

/// Comparer for `database_format_staff_name`.
pub(crate) unsafe extern "C" fn compare_database_format_staff_name(person: u32, target: u32, size: u32, style: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, u32) -> u32>(IDX_DATABASE_FORMAT_STAFF_NAME as u32);
    if person == 0 || target == 0 || (size as i16) < 0x69 || !(1..=7).contains(&(style as u8)) {
        return o(person, target, size, style); // message box: original only
    }
    // the destination has at least 0x69 bytes (the routine requires it); 0x600740 and 0x6005e0 only read
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(target as usize as u32, 0x69)], || o(person, target, size, style),
        || database_format_staff_name(person, target, size, style));
    SCOREBOARD.record(igual && r == n, || format!("database_format_staff_name({:x}, style {}) original={} rust={} {:x?} x {:x?}", person, style as u8, r, n, mo, mr));
    r
}

/// Comparer for `database_get_club_kit_colours`.
pub(crate) unsafe extern "C" fn compare_database_get_club_kit_colours(club: u32, kit: u32, front: *mut u16, bottom: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, *mut u16, *mut u16) -> u32>(IDX_DATABASE_GET_CLUB_KIT_COLOURS as u32);
    if club == 0 {
        return o(club, kit, front, bottom); // message box: original only
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(front as u32 as usize as u32, 2), (bottom as u32 as usize as u32, 2)],
        || o(club, kit, front, bottom), || database_get_club_kit_colours(club, kit, front, bottom));
    SCOREBOARD.record(igual && r == n, || format!("database_get_club_kit_colours({:x}, {}) original={} rust={} {:x?} x {:x?}", club, kit as u8, r, n, mo, mr));
    r
}

/// Comparer for `database_get_club_manager`.
pub(crate) unsafe extern "C" fn compare_database_get_club_manager(club: u32) -> u32 {
    let club = Club(club);
    let o = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_DATABASE_GET_CLUB_MANAGER as u32);
    if club.is_null() {
        return o(club.addr()); // message box: original only
    }
    // 0x540a50 clears the club’s +0x244 flag when it rejects the partner (and the rejection repeats with it cleared):
    // the region is restored between the sides
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[((club.addr() + club::HAS_LINKED_CLUB) as usize as u32, 1)], || o(club.addr()),
        || database_get_club_manager(club.addr()));
    SCOREBOARD.record(igual && r == n, || format!("database_get_club_manager({:x}) original={:x} rust={:x} {:x?} x {:x?}", club.addr(), r, n, mo, mr));
    r
}

/// Comparer for `club_get_english_name`.
pub(crate) unsafe extern "C" fn compare_club_get_english_name(club: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_CLUB_GET_ENGLISH_NAME as u32);
    let language = read_u32(G_DATABASE_NAMES_LANGUAGE);
    if language != 0 && language != 1 && *(G_ENGLISH_NAME_TABLES as *const u32) == 0 {
        return o(club); // first use (allocates and loads): original only
    }
    let r = o(club);
    let n = club_get_english_name(club);
    SCOREBOARD.record(r == n, || format!("club_get_english_name({:x}) language {} original={:x} rust={:x}", club, language, r, n));
    r
}

/// Comparer for `staff_adjust_morale`.
pub(crate) unsafe extern "C" fn compare_staff_adjust_morale(person: u32, delta: u32, limitar: u32) -> u32 {
    let person = Staff(person);
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u32>(IDX_STAFF_ADJUST_MORALE as u32);
    if delta as u8 == 0 {
        let r = o(person.addr(), delta, limitar);
        SCOREBOARD.record(r == 0, || format!("staff_adjust_morale({:x}, 0) original={}", person.addr(), r));
        return r;
    }
    // rolls (0x90cfc0): the generator state goes back between the sides and the copy does not count the rolls
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.push((person.player().addr() + player_sheet::PLAYER_MORALE, 1));
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(person.addr(), delta, limitar),
        || crate::rng::without_counting(|| staff_adjust_morale(person.addr(), delta, limitar)));
    SCOREBOARD.record(igual && r == n, || format!("staff_adjust_morale({:x}, {}, {}) original={} rust={} {:x?} x {:x?}", person.addr(), delta as u8 as i8, limitar, r, n, mo, mr));
    r
}

/// Comparer for `database_non_player_to_attribute_vector`.
pub(crate) unsafe extern "C" fn compare_database_non_player_to_attribute_vector(not_player: u32, person: u32, array: u32, end: *mut u8) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, *mut u8) -> u32>(IDX_DATABASE_NON_PLAYER_TO_ATTRIBUTE_VECTOR as u32);
    let mut regions = vec![(array, 21 * 3)];
    if !end.is_null() {
        regions.push((end as u32, 1));
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&regions, || o(not_player, person, array, end),
        || database_non_player_to_attribute_vector(not_player, person, array, end));
    SCOREBOARD.record(igual && r == n, || format!("database_non_player_to_attribute_vector({:x}) original={:x} rust={:x} {:x?} x {:x?}", not_player, r, n, mo, mr));
    r
}

/// Comparer for `staff_set_squad_flags`.
pub(crate) unsafe extern "C" fn compare_staff_set_squad_flags(person: u32, squad: u32) -> u32 {
    let person = Staff(person);
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_STAFF_SET_SQUAD_FLAGS as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[((person.addr() + staff::PLAYING_SQUAD) as usize as u32, 1)], || o(person.addr(), squad),
        || staff_set_squad_flags(person.addr(), squad));
    SCOREBOARD.record(igual && r == n, || format!("staff_set_squad_flags({:x}, {:x}) {:x?} x {:x?}", person.addr(), squad as u8, mo, mr));
    r
}

/// Comparer for `database_compare_comp_history_rows`.
pub(crate) unsafe extern "C" fn compare_database_compare_comp_history_rows(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_DATABASE_COMPARE_COMP_HISTORY_ROWS as u32)(a, b);
    let n = database_compare_comp_history_rows(a, b);
    SCOREBOARD.record(r == n, || format!("database_compare_comp_history_rows({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `database_player_to_attribute_vector`.
pub(crate) unsafe extern "C" fn compare_database_player_to_attribute_vector(player: u32, person: u32, array: u32, end_of_sides: *mut u8,
                                                            end_of_positions: *mut u8, end_of_the_weighted: *mut u8) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, *mut u8, *mut u8, *mut u8) -> u32>(IDX_DATABASE_PLAYER_TO_ATTRIBUTE_VECTOR as u32);
    let mut regions = vec![(array, 0x3f * 3)];
    for p in [end_of_sides, end_of_positions, end_of_the_weighted] {
        if !p.is_null() {
            regions.push((p as u32, 1));
        }
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&regions,
        || o(player, person, array, end_of_sides, end_of_positions, end_of_the_weighted),
        || database_player_to_attribute_vector(player, person, array, end_of_sides, end_of_positions, end_of_the_weighted));
    SCOREBOARD.record(igual && r == n, || format!("database_player_to_attribute_vector({:x}, {:x}) original={:x} rust={:x} {:x?} x {:x?}", player, person, r, n, mo, mr));
    r
}

/// Comparer for `nation_is_uk_or_ireland`.
pub(crate) unsafe extern "C" fn compare_nation_is_uk_or_ireland(nation: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_NATION_IS_UK_OR_IRELAND as u32)(nation);
    let n = nation_is_uk_or_ireland(nation);
    SCOREBOARD.record(r == n, || format!("nation_is_uk_or_ireland({:x}) original={} rust={}", nation, r, n));
    r
}

/// Comparer for `database_is_basque_club`.
pub(crate) unsafe extern "C" fn compare_database_is_basque_club(club: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_DATABASE_IS_BASQUE_CLUB as u32)(club);
    let n = database_is_basque_club(club);
    SCOREBOARD.record(r == n, || format!("database_is_basque_club({:x}) original={} rust={}", club, r, n));
    r
}

/// Comparer for `staff_is_transfer_listed`.
pub(crate) unsafe extern "C" fn compare_staff_is_transfer_listed(person: u32, club: u32) -> u32 {
    // without a club, both write the contract to [0xae1080]; 0x4cf5a0, 0x4cf5f0 and 0x600a50 (club not
    // null) only read
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_STAFF_IS_TRANSFER_LISTED as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(G_CONTRACT_LOOKUP_RESULT as usize as u32, 4)], || o(person, club),
        || staff_is_transfer_listed(person, club));
    SCOREBOARD.record(igual && r == n, || format!("staff_is_transfer_listed({:x}, {:x}) original={} rust={} {:x?} x {:x?}", person, club, r, n, mo, mr));
    r
}

/// Comparer for `staff_is_loan_listed`.
pub(crate) unsafe extern "C" fn compare_staff_is_loan_listed(person: u32, club: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_STAFF_IS_LOAN_LISTED as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(G_CONTRACT_LOOKUP_RESULT as usize as u32, 4)], || o(person, club),
        || staff_is_loan_listed(person, club));
    SCOREBOARD.record(igual && r == n, || format!("staff_is_loan_listed({:x}, {:x}) original={} rust={} {:x?} x {:x?}", person, club, r, n, mo, mr));
    r
}

/// Comparer for `staff_is_listed_by_request`.
pub(crate) unsafe extern "C" fn compare_staff_is_listed_by_request(person: u32, club: u32) -> u32 {
    // with no club, both write the contract in [0xae1080]; 0x4cf5a0 and 0x4cf5f0 only read
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_STAFF_IS_LISTED_BY_REQUEST as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(G_CONTRACT_LOOKUP_RESULT as usize as u32, 4)], || o(person, club),
        || staff_is_listed_by_request(person, club));
    SCOREBOARD.record(igual && r == n, || format!("staff_is_listed_by_request({:x}, {:x}) original={} rust={} {:x?} x {:x?}", person, club, r, n, mo, mr));
    r
}

/// Comparer for `player_attribute_rating`.
pub(crate) unsafe extern "C" fn compare_player_attribute_rating(player: u32, value: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_PLAYER_ATTRIBUTE_RATING as u32)(player, value);
    let n = player_attribute_rating(player, value);
    SCOREBOARD.record(r == n, || format!("player_attribute_rating({:x}, {}) original={} rust={}", player, value as u8 as i8, r, n));
    r
}

/// Comparer for `database_club_has_reserve_squad`.
pub(crate) unsafe extern "C" fn compare_database_club_has_reserve_squad(club: u32) -> u32 {
    let club = Club(club);
    let o = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_DATABASE_CLUB_HAS_RESERVE_SQUAD as u32);
    if club.is_null() {
        return o(club.addr()); // message box: original only
    }
    // 0x540a50 clears the club’s +0x244 mark when it refuses the partner: the region goes back between the sides
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[((club.addr() + club::HAS_LINKED_CLUB) as usize as u32, 1)], || o(club.addr()),
        || database_club_has_reserve_squad(club.addr()));
    SCOREBOARD.record(igual && r == n, || format!("database_club_has_reserve_squad({:x}) original={} rust={} {:x?} x {:x?}", club.addr(), r, n, mo, mr));
    r
}

/// Comparer for `database_get_reputation_scope`.
pub(crate) unsafe extern "C" fn compare_database_get_reputation_scope(person: u32, who_ve: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u8>(IDX_DATABASE_GET_REPUTATION_SCOPE as u32)(person, who_ve);
    let n = database_get_reputation_scope(person, who_ve);
    SCOREBOARD.record(r == n, || format!("database_get_reputation_scope({:x}, {:x}) original={} rust={}", person, who_ve, r, n));
    r
}

/// Comparer for `database_get_staff_reputation_for_viewer`.
pub(crate) unsafe extern "C" fn compare_database_get_staff_reputation_for_viewer(person: u32, who_ve: u32, not_player: u32) -> u16 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u16>(IDX_DATABASE_GET_STAFF_REPUTATION_FOR_VIEWER as u32)(person, who_ve, not_player);
    let n = database_get_staff_reputation_for_viewer(person, who_ve, not_player);
    SCOREBOARD.record(r == n, || format!("database_get_staff_reputation_for_viewer({:x}, {:x}, {}) original={} rust={}", person, who_ve, not_player, r, n));
    r
}

/// Comparer for `database_is_staff_foreign`.
pub(crate) unsafe extern "C" fn compare_database_is_staff_foreign(person: u32, nation: u32, groups: u32) -> u32 {
    // 0x4cf5a0 and the Date (in a local Date) only read: both sides can run
    let r = original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u32>(IDX_DATABASE_IS_STAFF_FOREIGN as u32)(person, nation, groups);
    let n = database_is_staff_foreign(person, nation, groups);
    SCOREBOARD.record(r == n, || format!("database_is_staff_foreign({:x}, {:x}, {}) original={} rust={}", person, nation, groups, r, n));
    r
}

/// Comparer for `database_get_staff_age`.
pub(crate) unsafe extern "C" fn compare_database_get_staff_age(person: u32, data: *const u16) -> u16 {
    let o = original_fn::<unsafe extern "C" fn(u32, *const u16) -> u16>(IDX_DATABASE_GET_STAFF_AGE as u32);
    if person == 0 {
        return o(person, data); // message box: original only
    }
    let r = o(person, data);
    let n = database_get_staff_age(person, data);
    SCOREBOARD.record(r == n, || format!("database_get_staff_age({:x}) original={} rust={}", person, r, n));
    r
}

/// Comparer for `nation_allows_free_transfers`.
pub(crate) unsafe extern "C" fn compare_nation_allows_free_transfers(nation: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_NATION_ALLOWS_FREE_TRANSFERS as u32)(nation);
    let n = nation_allows_free_transfers(nation);
    SCOREBOARD.record(r == n, || format!("nation_allows_free_transfers({:x}) original={} rust={}", nation, r, n));
    r
}

/// Comparer for `database_is_staff_eu_national`.
pub(crate) unsafe extern "C" fn compare_database_is_staff_eu_national(person: u32, nation_of_club: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_DATABASE_IS_STAFF_EU_NATIONAL as u32)(person, nation_of_club);
    let n = database_is_staff_eu_national(person, nation_of_club);
    SCOREBOARD.record(r == n, || format!("database_is_staff_eu_national({:x}, {:x}) original={} rust={}", person, nation_of_club, r, n));
    r
}

/// Comparer for `staff_is_transfer_listed_or_requested`.
pub(crate) unsafe extern "C" fn compare_staff_is_transfer_listed_or_requested(person: u32, club: u32) -> u32 {
    // with no club, both write the contract in [0xae1080]; 0x4cf5a0 and 0x4cf5f0 only read
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_STAFF_IS_TRANSFER_LISTED_OR_REQUESTED as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(G_CONTRACT_LOOKUP_RESULT as usize as u32, 4)], || o(person, club),
        || staff_is_transfer_listed_or_requested(person, club));
    SCOREBOARD.record(igual && r == n, || format!("staff_is_transfer_listed_or_requested({:x}, {:x}) original={} rust={} {:x?} x {:x?}", person, club, r, n, mo, mr));
    r
}

/// Comparer for `staff_compute_player_attribute`.
pub(crate) unsafe extern "C" fn compare_staff_compute_player_attribute(person: u32, player: u32, attribute: u32) -> u8 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u8>(IDX_STAFF_COMPUTE_PLAYER_ATTRIBUTE as u32);
    let a = attribute as u8 as i8;
    if person == 0 || !(1..=0x1f).contains(&a) || player == 0 {
        return o(person, player, attribute); // message box: original only
    }
    let r = o(person, player, attribute);
    let n = staff_compute_player_attribute(person, player, attribute);
    SCOREBOARD.record(r == n, || format!("staff_compute_player_attribute({:x}, {}) original={} rust={}", player, a, r, n));
    r
}

/// Comparer for `staff_get_player_attribute`.
pub(crate) unsafe extern "C" fn compare_staff_get_player_attribute(person: u32, attribute: u32) -> u8 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u8>(IDX_STAFF_GET_PLAYER_ATTRIBUTE as u32);
    let a = attribute as u8 as i8;
    if person == 0 || !(1..=0x1f).contains(&a) {
        return o(person, attribute); // message box: original only
    }
    let r = o(person, attribute);
    let n = staff_get_player_attribute(person, attribute);
    SCOREBOARD.record(r == n, || format!("staff_get_player_attribute({:x}, {}) original={} rust={}", person, a, r, n));
    r
}

/// Comparer for `save_database_for_game`.
pub(crate) unsafe extern "C" fn compare_save_database_for_game(save: u32, a4: u32, kind: u32) -> u32 {
    original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u32>(IDX_SAVE_DATABASE_FOR_GAME as u32)(save, a4, kind)
}

/// Comparer for `load_database_from_stream`.
pub(crate) unsafe extern "C" fn compare_load_database_from_stream(save: u32, shared: u32) -> u32 {
    original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_LOAD_DATABASE_FROM_STREAM as u32)(save, shared)
}

/// Comparer for `ball_out`.
pub(crate) unsafe extern "thiscall" fn compare_ball_out(this: u32, l: u8) -> u8 {
    let this = Engine(this);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u8) -> u8>(IDX_BALL_OUT as u32);
    // call from inside another comparison that records the commentary: original only (see port)
    if RECORDING_6D6F70.load(std::sync::atomic::Ordering::Relaxed) {
        return o(this.addr(), l);
    }
    if is_recording() {
        return call_recording(FN_CM3_MATCH_ENGINE_BALL_OUT_OF_PLAY, this.addr(), [l as u32, 0, 0, 0, 0], || o(this.addr(), l) as u32) as u8;
    }
    let mut extra = vec![(this.addr() + engine::SHOOTOUT_KICKS_TAKEN + 1, 0x20), (this.addr() + engine::BALL_RECEIVER + 2, 0x10), (this.addr() + engine::FORMATION_TABLE + 2, 0x20), (this.addr() + engine::PENDING_INCIDENTS + 0xef, 0x10)];
    let owner = this.ball_holder();
    if !owner.is_null() {
        extra.extend([(owner.addr() + match_player::SPACE_ON_BALL, 2), (owner.addr() + match_player::BALL_CONTROL, 2)]);
    }
    let (r, n) = (core::cell::Cell::new(0u8), core::cell::Cell::new(0u8));
    let (igual, k) = compare_with_commentary_at(&extra, || r.set(o(this.addr(), l)), |c| n.set(ball_out_with(this, l, c)));
    SCOREBOARD.record(igual && r.get() == n.get(), || format!("ball_out({}) original={} rust={} ({} comentarios)", l, r.get(), n.get(), k));
    r.get()
}

/// Comparer for `likes`.
pub(crate) unsafe extern "C" fn compare_likes(target: u32, person: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_LIKES as u32)(target, person);
    let n = likes(target, person);
    SCOREBOARD.record(r == n, || format!("likes original={} rust={}", r, n));
    r
}

/// Comparer for `dislikes`.
pub(crate) unsafe extern "C" fn compare_dislikes(target: u32, person: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_DISLIKES as u32)(target, person);
    let n = dislikes(target, person);
    SCOREBOARD.record(r == n, || format!("dislikes original={} rust={}", r, n));
    r
}

/// Comparer for `mark_position`.
pub(crate) unsafe extern "thiscall" fn compare_mark_position(this: u32, position: i8, sheet: *const u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i8, *const u32) -> u32>(IDX_MARK_POSITION as u32);
    let reg = [((this as i32 + (formation_fields::DESIGNATED_PEOPLE as i32) + 4 * position as i32) as u32, 4), (this + formation_fields::CHANGED_FLAG, 4)];
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, position, sheet), || mark_position(this, position, sheet));
    SCOREBOARD.record(igual && r == n, || format!("mark_position({}) original={:x?} rust={:x?}", position, mo, mr));
    r
}

/// Comparer for `foul_in_engine`.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_foul_in_engine(
    m: u32, j: u32, other: u32, kind: i8, who: i8, card: *mut u8, grav: *mut i8, advantage: *mut u8,
) -> u8 {
    let m = Engine(m);
    // the decision itself (0x6e9820) is already compared in its own hook; here only the pass-through
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, i8, i8, *mut u8, *mut i8, *mut u8) -> u8>(IDX_FOUL_IN_ENGINE as u32);
    let mut regions = vec![(m.addr() + engine::REFEREE + 8, 2), (card as u32, 1), (grav as u32, 1), (advantage as u32, 1)];
    for p in [j, other] {
        if p != 0 {
            regions.push((p, 0x1be));
        }
    }
    regions.extend(crate::rng::STATE_REGIONS);
    let (r, v, igual, _, _) = crate::comparison::side_by_side(
        &regions,
        || o(m.addr(), j, other, kind, who, card, grav, advantage),
        || crate::rng::without_counting(|| foul_in_engine(m.addr(), j, other, kind, who, card, grav, advantage)),
    );
    SCOREBOARD.record(igual && r == v, || format!("foul_in_engine original={} rust={}", r, v));
    r
}

/// Comparer for `type_not_11`.
pub(crate) unsafe extern "C" fn compare_type_not_11(kind: i8) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(i8) -> u32>(IDX_TYPE_NOT_11 as u32)(kind);
    let v = type_not_11(kind);
    SCOREBOARD.record(r == v, || format!("type_not_11({}) original={} rust={}", kind, r, v));
    r
}

/// Comparer for `type_11_to_15`.
pub(crate) unsafe extern "C" fn compare_type_11_to_15(kind: i8) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(i8) -> u32>(IDX_TYPE_11_TO_15 as u32)(kind);
    let v = type_11_to_15(kind);
    SCOREBOARD.record(r == v, || format!("type_11_to_15({}) original={} rust={}", kind, r, v));
    r
}

/// Comparer for `national_side_class`.
pub(crate) unsafe extern "stdcall" fn compare_national_side_class(club: u32, flag: u32) -> u8 {
    let r = original_fn::<unsafe extern "stdcall" fn(u32, u32) -> u8>(IDX_NATIONAL_SIDE_CLASS as u32)(club, flag);
    let v = national_side_class(club, flag);
    SCOREBOARD.record(r == v, || format!("national_side_class({:#x}, {}) original={} rust={}", club, flag, r, v));
    r
}

/// Comparer for `clear_person_mark`.
pub(crate) unsafe extern "thiscall" fn compare_clear_person_mark(this: u32, person: u32, k: i8) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, i8)>(IDX_CLEAR_PERSON_MARK as u32);
    let reg = [(person_flag_byte(this, person, k) as u32, 1)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, person, k), || clear_person_mark(this, person, k));
    SCOREBOARD.record(igual, || format!("clear_person_mark original={:x?} rust={:x?}", mo, mr));
}

/// Comparer for `free_record`.
pub(crate) unsafe extern "C" fn compare_free_record() -> u32 {
    let o = original_fn::<unsafe extern "C" fn() -> u32>(IDX_FREE_RECORD as u32);
    let mut reg: Vec<(u32, u32)> = crate::rng::STATE_REGIONS.to_vec();
    reg.push((G_EMPTY_COMMON_NAME_INDEX, 4));
    let (r, v, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(), || crate::rng::without_counting(|| free_record()));
    SCOREBOARD.record(igual && r == v, || format!("free_record original={:#x} {:x?} rust={:#x} {:x?}", r, mo, v, mr));
    r
}

/// Comparer for `database_global_9b5984`.
pub(crate) unsafe extern "C" fn compare_database_global_9b5984() -> u32 {
    let r = original_fn::<unsafe extern "C" fn() -> u32>(IDX_DATABASE_GLOBAL_9B5984 as u32)();
    let v = database_global_9b5984();
    SCOREBOARD.record(r == v, || format!("database_global_9b5984 original={:#x} rust={:#x}", r, v));
    r
}

/// Comparer for `partner_club`.
pub(crate) unsafe extern "C" fn compare_partner_club(club: u32, eh_a: *mut u32, active: u32) -> u32 {
    let club = Club(club);
    let o = original_fn::<unsafe extern "C" fn(u32, *mut u32, u32) -> u32>(IDX_PARTNER_CLUB as u32);
    let mut reg: Vec<(u32, u32)> = vec![(club.addr() + club::HAS_LINKED_CLUB, 1)];
    if !eh_a.is_null() {
        reg.push((eh_a as u32, 4));
    }
    let (r, v, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(club.addr(), eh_a, active), || partner_club(club.addr(), eh_a, active));
    SCOREBOARD.record(igual && r == v, || format!("partner_club original={:x} {:x?} rust={:x} {:x?}", r, mo, v, mr));
    r
}

/// Comparer for `likes_club`.
pub(crate) unsafe extern "C" fn compare_likes_club(person: u32, club: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_LIKES_CLUB as u32)(person, club);
    let n = likes_club(person, club);
    SCOREBOARD.record(r == n, || format!("likes_club original={} rust={}", r, n));
    r
}

/// Comparer for `dislikes_club`.
pub(crate) unsafe extern "C" fn compare_dislikes_club(person: u32, club: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> u32>(IDX_DISLIKES_CLUB as u32)(person, club);
    let n = dislikes_club(person, club);
    SCOREBOARD.record(r == n, || format!("dislikes_club original={} rust={}", r, n));
    r
}

/// Comparer for `main_national_team`.
pub(crate) unsafe extern "C" fn compare_main_national_team(nation: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_MAIN_NATIONAL_TEAM as u32)(nation);
    let v = main_national_team(nation);
    SCOREBOARD.record(r == v, || format!("main_national_team original={:x} rust={:x}", r, v));
    r
}

/// Comparer for `b_national_team`.
pub(crate) unsafe extern "C" fn compare_b_national_team(nation: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_B_NATIONAL_TEAM as u32)(nation);
    let v = b_national_team(nation);
    SCOREBOARD.record(r == v, || format!("b_national_team original={:x} rust={:x}", r, v));
    r
}

/// Comparer for `is_second_national_team`.
pub(crate) unsafe extern "C" fn compare_is_second_national_team(club: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_IS_SECOND_NATIONAL_TEAM as u32)(club);
    let v = is_second_national_team(club);
    SCOREBOARD.record(r == v, || format!("is_second_national_team original={} rust={}", r, v));
    r
}

/// Comparer for `aggregate_score`.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_aggregate_score(this: u32, l: i8, home: *mut i8, away: *mut i8, cl: *mut u8, first_leg: *mut u8, f3: *mut u8, bonus: u8) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i8, *mut i8, *mut i8, *mut u8, *mut u8, *mut u8, u8) -> u8>(IDX_AGGREGATE_SCORE as u32);
    let reg = [(home as u32, 1), (away as u32, 1), (cl as u32, 1), (first_leg as u32, 1), (f3 as u32, 1)];
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, l, home, away, cl, first_leg, f3, bonus), || aggregate_score(this, l, home, away, cl, first_leg, f3, bonus));
    SCOREBOARD.record(igual && r == n, || format!("aggregate_score({}, {}) original={} {:x?} rust={} {:x?}", l, bonus, r, mo, n, mr));
    r
}
