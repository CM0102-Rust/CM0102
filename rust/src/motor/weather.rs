use super::*;

/// Postponement outcome: random(n) != 0 -> 0 (no change), 0 -> 6 (abandoned).
pub(crate) unsafe fn abandon_if_draw_zero(n: i32) -> u8 {
    if friendly_random(n) != 0 {
        0
    } else {
        6
    }
}

/// Postponement outcome: random(n) == 0 -> 0, otherwise 5 (postponed).
pub(crate) unsafe fn postpone_if_draw_nonzero(n: i32) -> u8 {
    if friendly_random(n) == 0 {
        0
    } else {
        5
    }
}

/// Decides whether the weather postpones a match: only the home club's league matches at an uncovered stadium, outside
/// the end of the key nation's season; by the evening slot and by the weather.
///
/// `Weather::check_postponement(game)`, from the match day (`set_up_the_day`) and from the match preparation
/// (`prepare_match`). Without a stadium (`.stadium()`) with a city (`stadium::CITY`) and places (`stadium::CAPACITY`),
/// without a competition (`.competition()`), with the home club (`.home_club()`) outside a league (`.division()`) or
/// the match outside its league, or a covered stadium (`stadium::COVERED`): 0. In the home club's key nation
/// (`exe::key_nation_index_of_club`, table 0xb63d60 of 0x48 bytes), near the end of the year's season
/// (`G_LEAGUE_WORLD_CUP_END_DATE`/+0x3b): 0. In the evening slot (`.time_slice()` = 2), by the home club's finances
/// (`exe::financetable_get_club_finance`, band `exe::finance_get_wealth_band`): random(1000/2500/5000) zero returns
/// 0x12. Then the match weather (`exe::weather_get_match_weather`, written into the argument's slot as in the
/// original): rain 5 at 1 to 13 degrees, a stadium without under-soil heating (`stadium::UNDER_SOIL_HEATING`) of up to
/// 20000 places: a random draw by places and home club (`.professional_status()`), zero = 9 (postponement); rain 8
/// (without under-soil heating, up to 15000 places) and 9 (ice; by wind 4 and by 10000 places): a chain of random draws
/// that returns 0, 5 or 6.
/// Original: `Weather::check_postponement` (0x923630, weather.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn check_postponement(this: usize, game: usize) -> u8 {
    let game = Fixture(game);
    let est = game.stadium();
    if est == 0 || read_usize(est + stadium::CITY) == 0 || read_usize(est + stadium::CAPACITY) == 0 || game.competition().is_null() {
        return 0;
    }
    let home = game.home_club();
    if home.division().addr() == 0 {
        return 0;
    }
    let k: i8 = if !home.is_null() { exe::key_nation_index_of_club(home) as i8  } else { -1 };
    if game.competition() != home.division() || read_u8(est + stadium::COVERED) != 0 {
        return 0;
    }
    if (0..0x23).contains(&k) {
        let e = k as usize * 0x48;
        let end = read_i16(G_LEAGUE_WORLD_CUP_END_DATE + e);
        let year = read_u16(0xb63d9b + e);
        let day = read_i16(G_CURRENT_DATE);
        let year_current = read_u16(G_CURRENT_DATE_YEAR);
        if end > 0x3c {
            if year == year_current && (end as i32 - 0x3c) < day as i32 {
                return 0;
            }
        } else if year == year_current && day > 0x154 {
            return 0;
        }
    }
    if game.time_slice() == 2 { // cpu5: the night slice
        let fin = exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), home);
        if fin != 0 {
            let f = exe::finance_get_wealth_band(fin) as i8;
            let n = if f == -2 {
                1000
            } else if f == -1 && (read_u8(fin + finance::SQUEEZE_COUNTER) as i8) > 0xf {
                0x9c4
            } else {
                5000
            };
            covered!("cpu_5 finances rollover");
            if friendly_random(n) == 0 { // cpu5: the finances roll
                return 0x12;
            }
        }
    }
    // simplification: the original writes the weather into the slot of its own argument; if the weather is not written (no regions), what remains are the
    // bytes of the game pointer, as here.
    let mut cl = game.addr() as u32;
    exe::weather_get_match_weather(this, &mut cl as *mut u32 as usize, game);
    let [vento, chuva, temp, _] = cl.to_le_bytes();
    let temp = temp as i8;
    let est = game.stadium();
    let home = game.home_club();
    match chuva {
        5 => {
            if !(1..0xe).contains(&temp) || read_u8(est + stadium::UNDER_SOIL_HEATING) != 0 {
                return 0;
            }
            let cap = read_i32(est + stadium::CAPACITY);
            if cap > 0x4e20 {
                return 0;
            }
            let home_side = home.professional_status() == professional_status::PROFESSIONAL;
            let n = if cap > 0x30d4 {
                0xfa
            } else if cap > 0x1388 {
                if home_side { 0x96 } else { 0x1e }
            } else if home_side {
                0x32
            } else {
                0xa
            };
            covered!("cpu_5 heavy rain");
            if friendly_random(n) != 0 { // cpu5: the heavy rain random draw
                0
            } else {
                9
            }
        }
        8 => {
            if read_u8(est + stadium::UNDER_SOIL_HEATING) != 0 {
                return 0;
            }
            let cap = read_i32(est + stadium::CAPACITY);
            if cap > 0x3a98 {
                return 0;
            }
            let home_side = home.professional_status() == professional_status::PROFESSIONAL;
            if cap > 0x1d4c && home_side {
                if friendly_random(4) != 0 {
                    return 5;
                }
                return abandon_if_draw_zero(4);
            }
            if cap <= 0x1d4c && !home_side {
                if friendly_random(0x19) != 0 {
                    return 5;
                }
                return if friendly_random(3) == 0 { 0 } else { 6 };
            }
            if friendly_random(0x1e) == 0 {
                return 6;
            }
            postpone_if_draw_nonzero(0xf)
        }
        9 => {
            let (d1, d2, d3) = if vento == 4 { (10, 0x14, 10) } else { (0x14, 10, 4) };
            if read_u8(est + stadium::UNDER_SOIL_HEATING) != 0 && friendly_random(d1) != 0 {
                return 0;
            }
            if read_i32(est + stadium::CAPACITY) > 0x2710 {
                if vento == 4 {
                    if friendly_random(d2) != 0 {
                        return 5;
                    }
                    return abandon_if_draw_zero(d3);
                }
                if friendly_random(d2) == 0 {
                    return abandon_if_draw_zero(d3);
                }
                return 5;
            }
            if friendly_random(0x32) == 0 {
                return 6;
            }
            postpone_if_draw_nonzero(if vento == 4 { 8 } else { 4 })
        }
        _ => 0,
    }
}

// simplification: rolls: original only; the copy takes the branches.

/// Returns the finance record (0x167 bytes) by the club id; for a B club with an A partner, the A one (`exe::club_get_linked_b_team`); null
/// club, error box.
///
/// `FinanceTable::get_club_finance(club)` (finance.cpp): the finance record (0x167 bytes at [this]) of the club by id
/// (+0); a B club with an A partner (`exe::club_get_linked_b_team` with the returned byte 0): the A one's. Null club: the "Error" box of
/// finance.CPP (as in the original).
/// Original: `FinanceTable::get_club_finance` (0x5a0590, finance.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn get_club_finance(this: usize, club: usize) -> usize {
    if club == 0 {
        return original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_GET_CLUB_FINANCE)(this, club);
    }
    let mut eh_a: u32 = 0;
    let mut c = club;
    let p = exe::club_get_linked_b_team(club, &mut eh_a, 1);
    if p != 0 && eh_a == 0 {
        c = p;
    }
    read_usize(this).wrapping_add((read_usize(c) as u32).wrapping_mul(0x167) as usize)
}

/// City's weather region record ([this] + r x 0x6e) if 0 <= r < [this+8].
pub(crate) unsafe fn weather_region(this: usize, city: usize) -> Option<usize> {
    let r = read_i32(city + city::WEATHER);
    if r >= 0 && r < read_i32(this + 8) {
        Some(read_usize(this).wrapping_add(r as usize * 0x6e))
    } else {
        None
    }
}

/// Returns the match weather: wind (0..4), rain (0, 1, 2, 3, 5), temperature and its band, from the city, its region
/// and the period by the day; below zero, the rain becomes snow/ice (6..9).
///
/// `Weather::get_match_weather(s, game)`, in the match preparation (`prepare_match`, at +0x4756 of the engine: the wind
/// weighs on long shots), in the postponement (`check_postponement`) and in the screens. Without regions ([this], [this
/// + 8]): nothing. The city: the stadium's (`.stadium()` → `.city()`), otherwise that of the home club's stadium
/// (`.home_club()` → `.stadium()` → `stadium::CITY`), otherwise the capital of its nation (`.nation()` →
/// `nation::CAPITAL_CITY`). With a city: s[3] = the city's wind (table [this + 4], 4 bytes per city, byte 3) and its
/// region (otherwise that of the nation's capital `city::NATION`, otherwise the first). The period by the match day
/// (`.day()`; without a match, the game day) against the region's limits
/// `weather_region::PERIOD_START_DAY`/+0x31/+0x44/+0x57 (3, 0, 1, 2, 3); in the period (19 bytes from +0x20): s[0] =
/// wind by the city's reading 2 (+0x20..+0x24: 0..4), s[1] = rain by reading 1 (+0x25..+0x29: 0, 1, 2, 3, 5), and the
/// temperature band by reading 2 (+0x2a..+0x30: 1, 0, 2..6, otherwise 3). Without a city: s[3], [0] and [1] = 0 and
/// band 2. s[2] = the temperature (`exe::weather_get_temperature`); below zero, the rain becomes snow/ice: 1 → 6, 2 and
/// 3 → 6/7/8 and 5 → 8/7/9 by the city's wind 0/1/other.
/// Original: `Weather::get_match_weather` (0x923010, weather.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn get_match_weather(this: usize, s: *mut u8, game: usize) {
    let game = Fixture(game);
    if read_usize(this) == 0 || read_usize(this + 8) == 0 {
        return;
    }
    let mut cid = 0usize;
    if !game.is_null() {
        let est = Stadium(game.stadium());
        if !est.is_null() {
            cid = est.city();
        }
    }
    if cid == 0 {
        let home = game.home_club();
        if !home.is_null() {
            let c = home.stadium().addr();
            if c != 0 && read_usize(c + stadium::CITY) != 0 {
                cid = read_usize(c + stadium::CITY);
            } else {
                let n = home.nation().addr();
                if n != 0 && read_usize(n + nation::CAPITAL_CITY) != 0 {
                    cid = read_usize(n + nation::CAPITAL_CITY);
                }
            }
        }
    }
    let cidades = read_usize(this + 4);
    let mut reg = read_usize(this);
    if cid != 0 {
        let leituras = cidades.wrapping_add(read_usize(cid).wrapping_mul(4));
        *s.add(3) = read_u8(leituras + 3);
        if let Some(r) = weather_region(this, cid) {
            reg = r;
        } else {
            let n = read_usize(cid + city::NATION);
            if n != 0 {
                let capital = read_usize(n + nation::CAPITAL_CITY);
                if capital != 0 {
                    if let Some(r) = weather_region(this, capital) {
                        reg = r;
                    }
                }
            }
        }
    } else {
        *s.add(3) = 0;
    }
    let day = if !game.is_null() {
        game.day() as i16 
    } else {
        read_i16(G_CURRENT_DATE)
    };
    let limit = |o: usize| read_i16(reg + o);
    let p: usize = if day < limit(weather_region::PERIOD_START_DAY) {
        3
    } else if day < limit(0x31) {
        0
    } else if day < limit(0x44) {
        1
    } else if day < limit(0x57) {
        2
    } else {
        3
    };
    let band: u32 = if cid == 0 {
        *s = 0;
        *s.add(1) = 0;
        2
    } else {
        let per = reg + 19 * p;
        let lim = |o: usize| read_i8(per + o);
        let leitura = |k: usize| read_i8(cidades.wrapping_add(read_usize(cid).wrapping_mul(4)) + k);
        let a = leitura(2);
        *s = if a < lim(0x20) {
            0
        } else if a < lim(0x21) {
            covered!("cpu_6 light wind");
            1 // cpu6: o vento fraco
        } else if a < lim(0x22) {
            covered!("cpu_6 moderate wind");
            2 // cpu6: o vento moderado
        } else if a < lim(0x23) {
            covered!("cpu_6 strong wind");
            3 // cpu6: o vento forte
        } else if a >= lim(0x24) {
            0
        } else {
            4
        };
        let c = leitura(1);
        *s.add(1) = if c < lim(0x25) {
            0
        } else if c < lim(0x26) {
            1
        } else if c < lim(0x27) {
            2
        } else if c < lim(0x28) {
            3
        } else if c < lim(0x29) {
            5
        } else {
            0
        };
        let t = leitura(2);
        if t < lim(0x2a) {
            1
        } else if t < lim(0x2b) {
            0
        } else if t < lim(0x2c) {
            2
        } else if t < lim(0x2d) {
            3
        } else if t < lim(0x2e) {
            4
        } else if t < lim(0x2f) {
            5
        } else if t < lim(0x30) {
            6
        } else {
            3
        }
    };
    let t = exe::weather_get_temperature(this, band, game) as i8;
    *s.add(2) = t as u8;
    if t >= 0 {
        return;
    }
    let vento = *s.add(3) as i8;
    match *s.add(1) {
        1 => *s.add(1) = 6,
        2 | 3 => *s.add(1) = match vento {
            0 => 6,
            1 => 7,
            _ => 8,
        },
        5 => *s.add(1) = match vento {
            0 => 8,
            1 => 7,
            _ => 9,
        },
        _ => {}
    }
}

/// Returns the match temperature: (day × band) modulo 6/7/8 plus the band base (−5 to 35; other band −100); in the
/// evening slot, − 2 below 10, otherwise × 0.8.
///
/// `Weather::get_temperature(band, game)`, from the match weather. With the day d (of the match `.day()`, unsigned;
/// without a match, the game day) and x = d × band: band 0: x % 6 + 1; 1: x % 6 − 5; 2: x % 7 + 7; 3: x % 8 + 14; 4: x
/// % 7 + 22; 5: x % 6 + 29; 6: x % 6 + 35; other: −100. A match in the evening slot (`.time_slice()` = 2): below 10, −
/// 2; otherwise × 0.8 truncated. (It reads the match's `.time_slice()` even without a match, as the original does.)
/// Original: `Weather::get_temperature` (0x9232c0, weather.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn get_temperature(_this: usize, band: u32, game: usize) -> u8 {
    let game = Fixture(game);
    let f = band as u8 as i8 as i32;
    let d: i32 = if !game.is_null() {
        game.day() as i32
    } else {
        read_i16(G_CURRENT_DATE) as i32
    };
    let x = d.wrapping_mul(f);
    let t: i8 = match f {
        0 => (x % 6 + 1) as i8,
        1 => (x % 6 - 5) as i8,
        2 => (x % 7 + 7) as i8,
        3 => (x % 8 + 14) as i8,
        4 => (x % 7 + 0x16) as i8,
        5 => (x % 6 + 0x1d) as i8,
        6 => (x % 6 + 0x23) as i8,
        _ => -100,
    };
    if game.time_slice() == 2 {
        if t < 10 {
            return (t as u8).wrapping_sub(2);
        }
        return ftol(t as f64 * read_f64(rdata::F64_0_8)) as u8;
    }
    t as u8
}

/// Returns the pitch condition from the rain, the temperature, the stadium flag and places and a fixture remainder
/// modulo 20: 0, 1, 2, 4, 8, 0x10, 0x20 or 0x40; covered stadium, 0.
///
/// `Weather::get_pitch_condition(clima, game)`, in the match preparation (`prepare_match`, at +1 of the engine: pitch 2
/// and 0x20 weigh on shots). Without a match, without a stadium (`fixture::STADIUM`) or a covered stadium
/// (`.covered()`): 0. h = (day `fixture::DAY` + `fixture::AWAY_CLUB_ID` + `fixture::HOME_CLUB_ID` + +0) % 20. By the
/// rain clima[1] and the temperature clima[2] (1 to 28 degrees), with the stadium flag `.under_soil_heating()` and the
/// places `.capacity()`: rain 5: 2/1 or 8/1; rain 1: 2 or 0 by h < 6/4; rain 2 and 3: by h < 4/1/3; rain 4: 2 or 1/2;
/// below 1 degree, rain 1 and 8: 2, 0x10 or 1; rain 9: 2, 1 or 0x20/1; no rain at 29 degrees or more: 0x40 or 4;
/// otherwise 0.
/// Original: `Weather::get_pitch_condition` (0x923970, weather.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn get_pitch_condition(_this: usize, clima: *const u8, game: usize) -> u8 {
    let game = Fixture(game);
    if game.is_null() {
        return 0;
    }
    let est = Stadium(game.stadium());
    if est.is_null() || est.covered() != 0 {
        return 0;
    }
    let sum = (game.day() as i32)
        .wrapping_add(game.away_club_id() as i32)
        .wrapping_add(game.home_club_id() as i32)
        .wrapping_add(read_i32(game.addr()));
    let h = sum % 20;
    let chuva = *clima.add(1);
    let t = *clima.add(2) as i8;
    let mark = est.under_soil_heating() != 0;
    let places = est.capacity();
    let morno = (1..0x1d).contains(&t);
    if chuva == 5 && morno {
        if mark {
            return if places > 0x6b6c { 2 } else { 1 };
        }
        return if places <= 0x445c { 8 } else { 1 };
    }
    if chuva == 1 && morno {
        if !mark {
            return 2;
        }
        let cut = if places > 0x6b6c { 4 } else { 6 };
        return if h >= cut { 0 } else { 2 };
    }
    if (chuva == 2 || chuva == 3) && morno {
        if mark {
            if places <= 0x6b6c {
                return if h >= 4 { 0 } else { 2 };
            }
            return if h != 0 { 0 } else { 2 };
        }
        return if h >= 3 { 0 } else { 2 };
    }
    if chuva == 4 && morno {
        if mark {
            if places <= 0x6b6c {
                return 2;
            }
            return if h >= 3 { 0 } else { 2 };
        }
        return if places > 0x445c { 2 } else { 1 };
    }
    if t < 1 && (chuva == 1 || chuva == 8) {
        if mark || places > 0xafc8 {
            return 2;
        }
        return if places <= 0x30d4 { 0x10 } else { 1 };
    }
    if chuva == 9 {
        if mark {
            return if places > 0x7530 { 2 } else { 1 };
        }
        return if places <= 0x4e20 { 0x20 } else { 1 };
    }
    if chuva == 0 && t >= 0x1d {
        return if places <= 0x88b8 { 0x40 } else { 4 };
    }
    0
}

/// Next line of the file into buf (utils read_config_line `exe::utils_read_config_line`); 0 at end.
pub(crate) unsafe fn read_config_line(f: usize, buf: *mut u8) -> i32 {
    exe::utils_read_config_line(f, buf)
}

/// Updates each city's weather daily: the three readings become (reading + random(100)) × 0.5, clamped to 0..100; one
/// time in ten, a new wind = random(3).
///
/// `Weather::update_city_weather()`, every day from the game's day loop (0x5cd9aa, [0xde2f74]). Without the city table
/// (+4, 4 bytes per city): nothing. Each city (`G_CITY_COUNT`, re-read on every loop): the three readings (+0, +1, +2)
/// become (reading + random(100)) × 0.5 truncated, clamped to 0..100; random(10) zero gives the new wind (+3) =
/// random(3).
/// Original: `Weather::update_city_weather` (0x922ee0, weather.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn update_city_weather(this: usize) {
    if read_usize(this + 4) == 0 || read_usize(G_CITY_COUNT) as i32 <= 0 {
        return;
    }
    covered!("cpt_5 weather of the day");
    let mut i = 0usize;
    loop {
        for k in 0..3usize { // cpt5: as três medidas
            let p = read_usize(this + 4) + i * 4 + k;
            let r = friendly_random(100);
            write_u8(p, ftol((r as i16 as i32 + read_i8(p) as i32) as f64 * read_f64(rdata::F64_0_5)) as u8);
            let p = read_usize(this + 4) + i * 4 + k;
            let v = read_i8(p);
            if v < 0 {
                write_u8(p, 0);
            } else if v > 0x64 {
                write_u8(p, 0x64);
            }
        }
        if friendly_random(10) == 0 { // cpt5: one in ten changes the wind
            covered!("cpt_5 new wind");
            let r = friendly_random(3); // cpt5: o vento novo
            write_u8(read_usize(this + 4) + i * 4 + 3, r as u8);
        }
        i += 1;
        if i as i32 >= read_usize(G_CITY_COUNT) as i32 {
            break;
        }
    }
}

// simplification: rolls 3 or 4 times per city: original only; the copy takes the branches.

/// Reads one weather.cfg line with the region id and name ("%ld %s") and its four periods
/// (`exe::weather_read_region_period`) at +0x1e, +0x31, +0x44 and +0x57.
///
/// `Weather::read_region(f, region)`: one line of weather.cfg (`read_config_line`, buffer of 2000) with "%ld %s"
/// (0xad4e24) into the id (+0) and the name (+4) of the region (0x6e bytes); then the four periods
/// (`exe::weather_read_region_period`) at +0x1e, +0x31, +0x44 and +0x57. Returns 1 if it read everything (only al, as
/// in the original).
/// Original: `Weather::read_region` (0x922c40, weather.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn read_region(this: usize, f: usize, region: usize) -> u8 {
    let read: unsafe extern "C" fn(*const u8, usize, ...) -> i32 = core::mem::transmute(FN_946FD8);
    covered!("cpt_5 weather region");
    let mut row = [0u8; 2000];
    if read_config_line(f, row.as_mut_ptr()) == 0 {
        return 0;
    }
    if read(row.as_ptr(), 0xad4e24, region, region + 4) != 2 {
        return 0;
    }
    for k in [0x1e, 0x31, 0x44, 0x57] {
        if exe::weather_read_region_period(this, f, region + k) == 0 {
            return 0;
        }
    }
    1
}

// simplification: reads from the file (cannot read twice): original only; the copy carries the branch.

/// Reads one line with the name and 18 integers (the day, five W, five P, seven H): the period gets the day (word) and
/// the 17 bytes; a null file gives the "Error" box.
///
/// `Weather::read_region_period(f, period)`: a null file gives the "Error" box (weather.cpp, 0xea) and 0. One line
/// (`read_config_line`) with the format at 0xad4e2c (the name and 18 integers: the day, five W, five P and seven H);
/// with all 19 read, the period (0x13 bytes) receives the day (word at +0) and the next 17 bytes (+2..+0x12). Returns 1
/// if read (only al).
/// Original: `Weather::read_region_period` (0x922d20, weather.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn read_region_period(_this: usize, f: usize, period: usize) -> u8 {
    let read: unsafe extern "C" fn(*const u8, usize, ...) -> i32 = core::mem::transmute(FN_946FD8);
    if f == 0 {
        show_error_at(0xad4dec, 0xea);
        return 0;
    }
    covered!("cpt_5 weather period");
    let mut row = [0u8; 2000];
    if read_config_line(f, row.as_mut_ptr()) == 0 {
        return 0;
    }
    // simplification: the name is 200 bytes in the original; here 2000 so the %s does not overflow (with the names in the file, the same).
    let mut name = [0u8; 2000];
    let mut v = [0i32; 18];
    let p = v.as_mut_ptr();
    let n = read(row.as_ptr(), 0xad4e2c, name.as_mut_ptr(), p, p.add(1), p.add(2), p.add(3), p.add(4), p.add(5),
                p.add(6), p.add(7), p.add(8), p.add(9), p.add(10), p.add(11), p.add(12), p.add(13), p.add(14),
                p.add(15), p.add(16), p.add(17));
    if n != 0x13 {
        return 0;
    }
    write_u16(period, v[0] as u16);
    for k in 1..18usize {
        write_u8(period + 1 + k, v[k] as u8);
    }
    1
}

// simplification: reads from the file: original only; the copy takes the branch.

/// Reads CM3_DATA\weather.cfg: the region count, the regions (`exe::weather_read_region`) and the city table, with the
/// three readings and the wind drawn at random; a file or memory error stops the game.
///
/// `Weather::load_config()`, on game creation (0x9226c0, Setup.cpp). Opens CM3_DATA\weather.cfg
/// (`exe::utils_build_file_path`, fopen `exe::crt_fopen` "r"); the first line (`exe::utils_read_config_line`, buffer of
/// 1000) gives how many regions ("%ld" into +8); the regions (malloc of 0x6e bytes each at +0) and the city table
/// (malloc of 4 bytes per city `G_CITY_COUNT` at +4); each region through `exe::weather_read_region` (the first that
/// fails stops the game; the others only end the reading); each city draws the three readings ((random(100) +
/// random(100)) × 0.5) and the wind (random(3)). Closes the file (`exe::crt_fclose`). The errors (file, line, count,
/// memory) give the "Error" box of weather.cpp and the game stops.
/// Original: `Weather::load_config` (0x922810, weather.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn load_config(this: usize) {
    let read: unsafe extern "C" fn(*const u8, usize, ...) -> i32 = core::mem::transmute(FN_946FD8);
    let f = exe::crt_fopen(exe::utils_build_file_path(0x9b5348, 0xad4e18), 0x9899fc);
    if f == 0 {
        fatal_error_at(0xad4dec, 0x68);
    }
    let mut row = [0u8; 1000];
    if exe::utils_read_config_line(f, row.as_mut_ptr()) == 0 {
        fatal_error_at(0xad4dec, 0x6f);
    }
    if read(row.as_ptr(), 0x98c11c, this + 8) != 1 {
        fatal_error_at(0xad4dec, 0x75);
    }
    let r = exe::crt_malloc((read_usize(this + 8).wrapping_mul(0x6e)) as u32);
    write_usize(this, r);
    if r == 0 {
        fatal_error_at(0xad4dec, 0x7e);
    }
    let c = exe::crt_malloc((read_usize(G_CITY_COUNT).wrapping_mul(4)) as u32);
    write_usize(this + 4, c);
    if c == 0 {
        fatal_error_at(0xad4dec, 0x86);
    }
    let mut i = 0i32;
    while i < read_i32(this + 8) {
        if exe::weather_read_region(this, f, read_usize(this) + i as usize * 0x6e) == 0 {
            if i == 0 {
                fatal_error_at(0xad4dec, 0x92);
            }
            break;
        }
        i += 1;
    }
    let mut k = 0usize;
    while (k as i32) < read_i32(G_CITY_COUNT) {
        covered!("cpt_7 initial weather");
        for j in 0..3usize {
            let a = friendly_random(100);
            let b = friendly_random(100); // cpt7: the second random draw of the measure
            write_u8(read_usize(this + 4) + k * 4 + j, ftol(a.wrapping_add(b) as f64 * read_f64(rdata::F64_0_5)) as u8);
        }
        let v = friendly_random(3); // cpt7: o vento inicial
        write_u8(read_usize(this + 4) + k * 4 + 3, v as u8);
        k += 1;
    }
    exe::crt_fclose(f);
}

/// Posts the news that a league match was postponed (kind 2), for the managers of both clubs, from the match day's
/// set-up (`set_up_the_day`) when `Weather::check_postponement` stops the match: `post_weather_news`.
/// Original: `Weather::post_postponed_news` (0x923cc0, weather.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn post_postponed_news(_this: usize, fixture: usize, reason: u32) {
    covered!("sx22_1 postponed news");
    post_weather_news(2, fixture, reason);
}

/// Posts the news that a league match was abandoned (kind 0x2a), for the managers of both clubs, from the end of the
/// match day (`close_day_match`): `post_weather_news`.
/// Original: `Weather::post_abandoned_news` (0x924050, weather.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn post_abandoned_news(_this: usize, fixture: usize, reason: u32) {
    covered!("sx22_1 abandoned news");
    post_weather_news(0x2a, fixture, reason);
}

/// Writes the headline or the body of the postponed match news (slots: 0 home club, 1 away club, 2 competition, 3 the
/// reason bits).
///
/// The headline: "<home> vs <away> <league> match postponed". The body by the reason, in this order: 4 "has been
/// postponed due to bad weather", 8 "due to a water-logged pitch", 0x10 "due to flood-light failure"; then the links of
/// both clubs.
/// Defect of the original: with none of the three bits the body formats nothing, so the text is whatever the shared
/// buffer 0xde1f64 last held.
/// Original: `weather_write_postponed_news_text` (0x923dd0, weather.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_postponed_news_text(_this: usize, news: usize, full: u32, out: usize) {
    if full == 0 {
        weather_news_headline(news, out, 0xad5220); // sx22_1: "<home> vs <away> <league> match postponed"
        return;
    }
    let s: [u32; 4] = awol_news_slots(news);
    let format = if s[3] & 4 != 0 {
        Some(0xad5164) // bad weather
    } else if s[3] & 8 != 0 {
        Some(0xad50a0) // water-logged pitch
    } else if s[3] & 0x10 != 0 {
        Some(0xad4fdc) // flood-light failure
    } else {
        covered!("sx22_1 postponed body without a reason");
        None
    };
    weather_news_body(s, out, format);
}

/// Comparer for `post_postponed_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_post_postponed_news(this: usize, fixture: usize, reason: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_POST_POSTPONED_NEWS)(this, fixture, reason)
}

/// Comparer for `write_postponed_news_text`: side by side into two Texts (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_postponed_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_POSTPONED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_postponed_news_text(this, news, full, t),
        || format!("write_postponed_news_text(news {:#x}, full {})", news, full));
}

/// Comparer for `post_abandoned_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_post_abandoned_news(this: usize, fixture: usize, reason: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_POST_ABANDONED_NEWS)(this, fixture, reason)
}

/// Writes the headline or the body of the abandoned match news (slots: 0 home club, 1 away club, 2 competition, 3 the
/// reason bits).
///
/// The headline: "<home> vs <away> <league> match abandoned". The body by the reason, in this order: 0x10 "has been
/// abandoned due to floodlight failure during the match", 4 "was abandoned due to excessive snowfall", 8 "due to a
/// water-logged condition of the pitch", otherwise "was abandoned and will be replayed at a later date"; then the links
/// of both clubs (`weather_news_body`).
/// Original: `weather_write_abandoned_news_text` (0x924160, weather.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_abandoned_news_text(_this: usize, news: usize, full: u32, out: usize) {
    if full == 0 {
        weather_news_headline(news, out, 0xad55f4); // "<home> vs <away> <league> match abandoned"
        return;
    }
    covered!("sx22_2 abandoned body");
    let s: [u32; 4] = awol_news_slots(news);
    let format = if s[3] & 0x10 != 0 {
        0xad5520 // floodlight failure
    } else if s[3] & 4 != 0 {
        0xad544c // snowfall
    } else if s[3] & 8 != 0 {
        0xad5378 // water-logged pitch
    } else {
        0xad52b0 // replayed at a later date
    };
    weather_news_body(s, out, Some(format)); // sx22_2: the body by the reason
}

/// Frees the weather's two tables (+0 and +4, each with the C runtime's `free` when not null) and clears both pointers.
/// Original: `Weather::~Weather` (0x9227d0, weather.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn weather_free_tables(this: usize) {
    for table in [this, this + 4] {
        let p = read_usize(table);
        if p != 0 {
            exe::crt_free(p);
            write_usize(table, 0);
        }
    }
}

/// Comparer for `write_abandoned_news_text`: side by side into two Texts (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_abandoned_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_ABANDONED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_abandoned_news_text(this, news, full, t),
        || format!("write_abandoned_news_text(news {:#x}, full {})", news, full));
}

/// Comparer for `weather_free_tables`: only the original (it frees); both pointers end null.
pub(crate) unsafe extern "thiscall" fn compare_weather_free_tables(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WEATHER_FREE_TABLES)(this);
    SCOREBOARD.record(read_usize(this) == 0 && read_usize(this + 4) == 0,
        || format!("weather_free_tables({:#x}): tables {:#x} {:#x}", this, read_usize(this), read_usize(this + 4)));
}

/// Posts the news item of kind `kind` about a league match the weather (or the floodlights) stopped: nothing for a null
/// fixture or before the news date (`G_GAME_START_DATE`: the year unsigned, then the day signed). The local news item
/// holds the home club's id (slot 0), the away club's (1), the competition's (2) and the reason bits (3, the signed
/// byte), and goes to the managers of the home club and then of the away club.
pub(crate) unsafe fn post_weather_news(kind: u32, fixture: usize, reason: u32) {
    let game = Fixture(fixture);
    if game.is_null() {
        return;
    }
    let day = read_i16(G_GAME_START_DATE);
    let year = read_u16(G_GAME_START_DATE_YEAR);
    let today_year = read_u16(G_CURRENT_DATE_YEAR);
    if year > today_year || (year == today_year && day > read_i16(G_CURRENT_DATE)) {
        return;
    }
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, kind, 0);
    exe::newsitem_set_slot(n, 0, read_u32(game.home_club().addr())); // the record's id (+0)
    exe::newsitem_set_slot(n, 1, read_u32(game.away_club().addr()));
    exe::newsitem_set_slot(n, 2, read_u32(game.competition().addr()));
    exe::newsitem_set_slot(n, 3, reason as i8 as i32 as u32);
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, game.home_club());
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, game.away_club()); // sx22_1: both managers
}

/// The headline of a weather news item ("<home> vs <away> <league> match postponed/abandoned", `format`): the clubs'
/// short names and the competition's name, each with its gender byte, into the shared buffer and then the text. The
/// headline links nothing.
pub(crate) unsafe fn weather_news_headline(news: usize, out: usize, format: usize) {
    let s: [u32; 3] = awol_news_slots(news);
    let (home, away, comp) = weather_news_parties(s[0], s[1], s[2]);
    let (h, a) = (home.addr(), away.addr());
    let (hg, ag, cg) = (weather_news_gender(h + club::SHORT_GENDER_NAME), weather_news_gender(a + club::SHORT_GENDER_NAME),
        weather_news_gender(comp + competition::GENDER_NAME));
    news_text_format()(NEWS_TEXT_BUFFER, format, hg, hg, ag, ag, cg, cg, h + club::SHORT_NAME, a + club::SHORT_NAME, comp + competition::NAME);
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
}

/// The body of a weather news item: with a `format` ("The <league> match between <home> and <away> has been ..."), the
/// competition's and the clubs' long names with their gender bytes into the shared buffer; the text takes the buffer
/// (without a format, whatever it last held) and links the home club and the away club (long names).
pub(crate) unsafe fn weather_news_body(s: [u32; 4], out: usize, format: Option<usize>) {
    let (home, away, comp) = weather_news_parties(s[0], s[1], s[2]);
    let (h, a) = (home.addr(), away.addr());
    if let Some(f) = format {
        let (cg, hg, ag) = (weather_news_gender(comp + competition::GENDER_NAME), weather_news_gender(h + club::GENDER_NAME),
            weather_news_gender(a + club::GENDER_NAME));
        news_text_format()(NEWS_TEXT_BUFFER, f, cg, cg, hg, hg, ag, ag, comp + competition::NAME, h + club::NAME, a + club::NAME);
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    exe::text_add_link(out, (h + club::NAME) as *const u8, 0x7d5, home);
    exe::text_add_link(out, (a + club::NAME) as *const u8, 0x7d5, away);
}

/// The clubs and the competition of a weather news item from its slots 0 (home club id), 1 (away) and 2 (competition).
pub(crate) unsafe fn weather_news_parties(home: u32, away: u32, comp: u32) -> (Club, Club, usize) {
    let competition = read_usize(G_CLUB_COMP_TABLE).wrapping_add((comp as usize).wrapping_mul(0x6b)); // 107-byte records
    (club_at(home as i32 as isize), club_at(away as i32 as isize), competition)
}

/// A gender byte of a name as the language table's `{}` reads it (sign-extended).
pub(crate) unsafe fn weather_news_gender(at: usize) -> u32 {
    read_i8(at) as i32 as u32
}

/// Writes a match's weather as text into `out`, from the weather record (+0 the wind, +1 the precipitation, +2 the
/// temperature, signed bytes).
///
/// The wind: 0 none, 1 "Breezy", 2 "Gusty", 3 "Strong Wind", 4 "Gale". The precipitation: 0 "Dry" when there is no
/// wind word (else none), 1 "Wet", 2 "Drizzle", 3 "Shower", 5 "Downpour", 6 "Sleet", 7 "Hail", 8 "Light Snow", 9
/// "Heavy Snow", any other (4 included) "Invalid WeatherSeasonPrecipitation: %d". The temperature through its language
/// line. The words through the language table; then "<wind>, <precipitation>, <temperature>", leaving out an empty
/// wind or (with a wind) an empty precipitation.
/// Defect of the original: an invalid wind (above 4 or negative) writes "Invalid Wind: %d" into the temperature buffer,
/// which the temperature then overwrites, and leaves the wind text as the stack held it (here empty).
/// Original: `weather_format_description` (0x9233a0, weather.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn weather_format_description(_this: usize, out: usize, weather: usize) {
    let fmt = news_text_format();
    let crt = background_sprintf();
    let mut rain = [0u8; 0x1f4];
    let mut wind = [0u8; 0x1f4];
    let mut temperature = [0u8; 0x1f4];
    let (rp, wp, tp) = (rain.as_mut_ptr() as usize, wind.as_mut_ptr() as usize, temperature.as_mut_ptr() as usize);
    let wind_word = match read_i8(weather) { // +0: the wind
        1 => 0xad4f54, // "Breezy"
        2 => 0xad4f4c, // "Gusty"
        3 => 0xad4f40, // "Strong Wind"
        4 => 0xad4f38, // "Gale"
        _ => 0,        // 0: none (the empty string copied); invalid: see the defect
    };
    if wind_word != 0 {
        fmt(wp, wind_word);
    }
    let rain_kind = read_i8(weather + 1) as i32; // +1: the precipitation
    let rain_word = match rain_kind {
        0 if wind[0] == 0 => 0xad4f20, // "Dry"
        0 => 0,
        1 => 0xad4f1c, // "Wet"
        2 => 0xad4f14, // "Drizzle"
        3 => 0xad4f00, // "Shower"
        5 => 0xad4f08, // "Downpour"
        6 => 0xad4ee0, // "Sleet"
        7 => 0xad4ed8, // "Hail"
        8 => 0xad4ef4, // "Light Snow"
        9 => 0xad4ee8, // "Heavy Snow"
        _ => {
            crt(rp, 0xad4eb0, rain_kind); // "Invalid WeatherSeasonPrecipitation: %d"
            0
        }
    };
    if rain_word != 0 {
        fmt(rp, rain_word);
    }
    fmt(tp, 0xad4e94, read_i8(weather + 2) as i32); // +2: the temperature
    if wind[0] == 0 {
        crt(out, 0x98f6ac, rp, tp); // "%s, %s"
    } else if rain[0] == 0 {
        crt(out, 0x98f6ac, wp, tp);
    } else {
        covered!("sx22_3 wind and rain");
        crt(out, 0xad4e88, wp, rp, tp); // sx22_3: "%s, %s, %s"
    }
}

/// Writes the text of a pitch condition flag into `out`, through the language table: 1 "Muddy", 2 "Damp", 4 "Dry", 8
/// "Water-logged", 0x10 "Frozen", 0x20 "Snowy", 0x40 "Hard"; 0 and any other value "Normal" (the two commented lines
/// take the empty string).
/// Original: `pitch_condition_text` (0x923b60, weather.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn pitch_condition_text(_this: usize, out: usize, condition: u32) {
    let fmt = news_text_format();
    match condition as i8 {
        1 => fmt(out, 0xad4fac), // "Muddy"
        2 => fmt(out, 0xad4fa4), // "Damp"
        4 => fmt(out, 0xad4f20), // "Dry"
        8 => fmt(out, 0xad4f94), // "Water-logged"
        0x10 => fmt(out, 0xad4f8c), // "Frozen"
        0x20 => fmt(out, 0xad4f84), // "Snowy" (sx22_3)
        0x40 => fmt(out, 0xad4f5c, 0xad9c64), // "Hard<%s - COMMENT - pitch condition>"
        _ => fmt(out, 0xad4fb4, 0xad9c64),    // "Normal<%s - COMMENT - pitch condition>"
    };
}

/// Comparer for `weather_format_description`: the original into `out`, the copy into a local buffer, the texts equal.
/// An invalid wind is not compared (the original's wind text is stack garbage).
pub(crate) unsafe extern "thiscall" fn compare_weather_format_description(this: usize, out: usize, weather: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_WEATHER_FORMAT_DESCRIPTION)(this, out, weather);
    if read_u8(weather) > 4 {
        return;
    }
    let mut mine = [0u8; 0x600];
    weather_format_description(this, mine.as_mut_ptr() as usize, weather);
    let (o, r) = (c_string_bytes(out), c_string_bytes(mine.as_ptr() as usize));
    SCOREBOARD.record(o == r, || format!("weather_format_description(weather {:02x?}) original {:?} rust {:?}",
        core::slice::from_raw_parts(weather as *const u8, 3), String::from_utf8_lossy(&o), String::from_utf8_lossy(&r)));
}

/// Comparer for `pitch_condition_text`: the original into `out`, the copy into a local buffer, the texts equal.
pub(crate) unsafe extern "thiscall" fn compare_pitch_condition_text(this: usize, out: usize, condition: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_PITCH_CONDITION_TEXT)(this, out, condition);
    let mut mine = [0u8; 0x400];
    pitch_condition_text(this, mine.as_mut_ptr() as usize, condition);
    let (o, r) = (c_string_bytes(out), c_string_bytes(mine.as_ptr() as usize));
    SCOREBOARD.record(o == r, || format!("pitch_condition_text({:#x}) original {:?} rust {:?}", condition as i8, String::from_utf8_lossy(&o),
        String::from_utf8_lossy(&r)));
}

/// Builds the weather object: the CD check (`find_game_cd`, the no-CD patch read at 0x9226fe and 0x922741), the region
/// count (+8), the regions (+0) and the city table (+4) zeroed, and the regions and the cities' weather from
/// CM3_DATA\weather.cfg (`load_config`). Returns this.
/// Original: `Weather::Weather` (0x9226c0, weather.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn new_weather(this: usize) -> usize {
    find_game_cd(0x9226fe, 0x922741);
    write_u32(this + 8, 0); // +8: the region count
    write_u32(this, 0); // +0: the regions
    write_u32(this + 4, 0); // +4: the city table
    covered!("sbI_2 new weather");
    load_config(this); // sbI_2: the weather.cfg
    this
}

/// Comparer for `new_weather`: only the original runs (it reads weather.cfg and draws each city's weather); the regions,
/// the city table and the region count must be there.
pub(crate) unsafe extern "thiscall" fn compare_new_weather(this: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_NEW_WEATHER)(this);
    SCOREBOARD.record(r == this && read_usize(this) != 0 && read_usize(this + 4) != 0 && read_i32(this + 8) > 0,
        || format!("new_weather: regions {:#x}, cities {:#x}, {} regions", read_usize(this), read_usize(this + 4), read_i32(this + 8)));
    r
}
