use super::*;

// The comparers of the routines in ../weather.rs.

/// Comparer for `check_postponement`.
pub(crate) unsafe extern "thiscall" fn compare_check_postponement(this: u32, game: u32) -> u8 {
    original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u8>(IDX_CHECK_POSTPONEMENT as u32)(this, game)
}

/// Comparer for `get_club_finance`.
pub(crate) unsafe extern "thiscall" fn compare_get_club_finance(this: u32, club: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_GET_CLUB_FINANCE as u32);
    if club == 0 {
        return o(this, club);
    }
    let r = o(this, club);
    let n = get_club_finance(this, club);
    SCOREBOARD.record(r == n, || format!("get_club_finance(club {:#x}) original={:#x} rust={:#x}", club, r, n));
    r
}

/// Comparer for `get_match_weather`.
pub(crate) unsafe extern "thiscall" fn compare_get_match_weather(this: u32, s: *mut u8, game: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, *mut u8, u32)>(IDX_GET_MATCH_WEATHER as u32);
    let regions = [(s as u32, 4)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&regions, || o(this, s, game), || get_match_weather(this, s, game));
    SCOREBOARD.record(igual, || format!("get_match_weather(game {:#x}) {:x?} x {:x?}", game, mo.0, mr.0));
}

/// Comparer for `get_temperature`.
pub(crate) unsafe extern "thiscall" fn compare_get_temperature(this: u32, band: u32, game: u32) -> u8 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u8>(IDX_GET_TEMPERATURE as u32)(this, band, game);
    let n = get_temperature(this, band, game);
    SCOREBOARD.record(r == n, || format!("get_temperature(band {}, game {:#x}) original={} rust={}", band as u8 as i8, game, r as i8, n as i8));
    r
}

/// Comparer for `get_pitch_condition`.
pub(crate) unsafe extern "thiscall" fn compare_get_pitch_condition(this: u32, clima: *const u8, game: u32) -> u8 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, *const u8, u32) -> u8>(IDX_GET_PITCH_CONDITION as u32)(this, clima, game);
    let n = get_pitch_condition(this, clima, game);
    SCOREBOARD.record(r == n, || format!("get_pitch_condition(clima {:x?}, game {:#x}) original={:#x} rust={:#x}", core::slice::from_raw_parts(clima, 4), game, r, n));
    r
}

/// Comparer for `update_city_weather`.
pub(crate) unsafe extern "thiscall" fn compare_update_city_weather(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_UPDATE_CITY_WEATHER as u32)(this)
}

/// Comparer for `read_region`.
pub(crate) unsafe extern "thiscall" fn compare_read_region(this: u32, f: u32, region: u32) -> u8 {
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u8>(IDX_READ_REGION as u32)(this, f, region)
}

/// Comparer for `read_region_period`.
pub(crate) unsafe extern "thiscall" fn compare_read_region_period(this: u32, f: u32, period: u32) -> u8 {
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u8>(IDX_READ_REGION_PERIOD as u32)(this, f, period)
}

/// Comparer for `load_config`.
pub(crate) unsafe extern "thiscall" fn compare_load_config(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_LOAD_CONFIG as u32)(this)
}
