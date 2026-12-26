use super::*;

/// Returns nation id's record ([G_NATION_TABLE] + id × 0x122).
pub(crate) unsafe fn nation_by_id(id: u32) -> u32 {
    read_usize(G_NATION_TABLE).wrapping_add(id.wrapping_mul(nation::SIZE))
}

/// Calls Stadium::add_booking (`add_booking`): books the stadium on the date.
pub(crate) unsafe fn add_stadium_booking(this: u32, stadium: u32, data: u32) {
    exe::stadium_add_booking(this, stadium, data)
}

/// Calls Stadium::is_stadium_free_on_date (`is_stadium_free_on_date`).
pub(crate) unsafe fn is_stadium_free(this: u32, stadium: u32, data: u32) -> bool {
    exe::stadium_is_stadium_free_on_date(this, stadium, data) != 0
}

/// Calls a cdecl list comparer (0x85e2f0 by nation, 0x85e320 by continent, `stadium_compare_venues_by_capacity` by capacity) on (a, b).
pub(crate) unsafe fn call_stadium_compare(f: u32, a: u32, b: u32) -> i32 {
    let f: unsafe extern "C" fn(u32, u32) -> i32 = core::mem::transmute(f as usize);
    f(a, b)
}

/// The neutral venue search: in the venue list sorted by nation, continent or capacity, it looks at up to 30 candidates
/// of the key; the ordinary neutral venue is the free one with the best score; the host rotation of a tournament (flags
/// `0x40..0x4000`) takes the candidate whose position modulo 9 matches the flag; failing that, the national stadium
/// (flags 4/8/`0x20`) or none. `find_available_venue(marks, cont, nation, data, home, away, fixture)` (flags,
/// continent, nation, date, home, away, fixture). The venue list is this `stadium_obj::VENUES`, count
/// `stadium_obj::VENUE_COUNT`; 16-byte slots: `+0` the nation, `+4` the continent, `+8` 1 if it is a club ground
/// [inference], `stadium_venue::STADIUM` the stadium. It is sorted (`exe::crt_qsort`) by nation (with a nation; flag
/// `stadium_obj::VENUE_SORT` = 1), by continent (with a continent; 2) or only by capacity (3). With a nation or
/// continent, the binary search (`exe::crt_bsearch`) finds the first slot of the key; with neither, it starts from the
/// first. It looks at up to 30 slots (never the last one in the list), skipping the stashed venue
/// (`G_STADIUM_STASHED_VENUE_ID`) and, in club matches with flags < `0x40`, both clubs' grounds; it stops at the first
/// slot of another key. Flags without `0x40`/`0x80`/`0x7f00` (the ordinary neutral venue): with 4 only club slots, with
/// 2 only the others; among those free on the date (`is_stadium_free`), the one with the best score
/// (`exe::stadium_score_venue_for_fixture`), which is booked (`add_stadium_booking`, with the fixture). With
/// `0x40..0x4000` (the host rotation of a tournament): the non-club slot whose (counted) position modulo 9 is the
/// flag's (`0x40` → 0, `0x80` → 1, `0x100` → 2 ... `0x4000` → 8), free on the date (or, in competition
/// `KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION`, without checking), is booked and returned. With nothing found:
/// with a nation, flags without 2 and with 4/8/`0x20`, that nation's national stadium (`national_stadium()`); otherwise
/// 0.
/// Original: `Stadium::find_available_venue` (0x85c800, stadium.cpp, thiscall, ret 0x1c).
pub(crate) unsafe extern "thiscall" fn find_available_venue(this: u32, marks: u32, cont: u32, nation: u32, data: u32, home: u32, away: u32, fixture: u32) -> u32 {
    let nation = Nation(nation);
    let home = Club(home);
    let away = Club(away);
    let state = (this + stadium_obj::VENUE_SORT) as *mut u8;
    // the key: only the order field and +0xc (0) matter to the comparers
    let mut key = [0u32; 4];
    let mut cmp = 0u32;
    let mut e;
    if !nation.is_null() {
        if *state != 1 {
            exe::crt_qsort(read_usize(this + stadium_obj::VENUES), read_usize(this + stadium_obj::VENUE_COUNT) as u32, 0x10, 0x85e2f0);
            *state = 1;
        }
        key[0] = read_usize(nation.addr()) as u32;
        cmp = 0x85e2f0;
    } else if cont != 0 {
        if *state != 2 {
            exe::crt_qsort(read_usize(this + stadium_obj::VENUES), read_usize(this + stadium_obj::VENUE_COUNT) as u32, 0x10, 0x85e320);
            *state = 2;
        }
        key[1] = read_usize(cont) as u32;
        cmp = 0x85e320;
    } else {
        if *state != 3 {
            exe::crt_qsort(read_usize(this + stadium_obj::VENUES), read_usize(this + stadium_obj::VENUE_COUNT) as u32, 0x10, 0x85e350);
            *state = 3;
        }
    }
    let k = key.as_ptr() as u32;
    if cmp != 0 {
        e = exe::crt_bsearch(k, read_usize(this + stadium_obj::VENUES), read_usize(this + stadium_obj::VENUE_COUNT) as u32, 0x10, cmp);
        if e != 0 {
            // loop back to the first slot with the same key
            loop {
                if read_usize(this + stadium_obj::VENUES) >= e {
                    break;
                }
                e -= 0x10;
                if call_stadium_compare(cmp, e, k) != 0 {
                    e += 0x10;
                    break;
                }
                if e == 0 {
                    break;
                }
            }
        }
    } else {
        e = read_usize(this + stadium_obj::VENUES);
    }
    if e != 0 {
        let mut i: i16 = 0;
        let mut best = 0i32;
        let mut chosen = 0u32;
        loop {
            if i >= 0x1e {
                break;
            }
            let last = (read_usize(this + stadium_obj::VENUE_COUNT) as u32).wrapping_add(0x0fff_ffff).wrapping_shl(4).wrapping_add(read_usize(this + stadium_obj::VENUES) as u32);
            if e as u32 == last {
                break;
            }
            let mut count = true;
            'vaga: {
                if read_usize(read_usize(e + stadium_venue::STADIUM)) == read_usize(G_STADIUM_STASHED_VENUE_ID) {
                    count = false;
                    break 'vaga;
                }
                if !home.is_null() && !away.is_null() && !fin_prm_is_national_team(home) && (marks as i32) < 0x40 {
                    let s = read_usize(e + stadium_venue::STADIUM);
                    if s == home.stadium().addr() || s == away.stadium().addr() {
                        break 'vaga;
                    }
                }
                if (!nation.is_null() || cont != 0) && call_stadium_compare(cmp, e, k) != 0 {
                    // another key: end of the search
                    i = 0x1e;
                    count = false;
                    break 'vaga;
                }
                if marks & 0x40 == 0 && marks & 0x80 == 0 && marks & 0x7f00 == 0 {
                    if marks & 4 != 0 && read_usize(e + 8) == 0 {
                        count = false;
                        break 'vaga;
                    }
                    if marks & 2 != 0 && read_usize(e + 8) != 0 {
                        count = false;
                        break 'vaga;
                    }
                    if !is_stadium_free(this, read_usize(e + stadium_venue::STADIUM), data) {
                        break 'vaga;
                    }
                    let n = exe::stadium_score_venue_for_fixture(this, read_usize(e + stadium_venue::STADIUM), marks, home, away, fixture);
                    if n > best {
                        best = n; // cqo1: a melhor nota
                        chosen = e;
                    }
                } else {
                    if read_usize(e + 8) != 0 {
                        count = false;
                        break 'vaga;
                    }
                    let p = i as i32 % 9;
                    let team = (marks & 0x40 != 0 && p == 0)
                        || (marks & 0x80 != 0 && p == 1)
                        || (marks & 0x100 != 0 && p == 2)
                        || (marks & 0x200 != 0 && p == 3)
                        || (marks & 0x400 != 0 && p == 4)
                        || (marks & 0x800 != 0 && p == 5)
                        || (marks & 0x1000 != 0 && p == 6)
                        || (marks & 0x2000 != 0 && p == 7)
                        || (marks & 0x4000 != 0 && p == 8);
                    if team && ((fixture != 0 && read_usize(fixture) == read_usize(KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION)) || is_stadium_free(this, read_usize(e + stadium_venue::STADIUM), data)) {
                        covered!("cqo_1 rotation");
                        add_stadium_booking(this, read_usize(e + stadium_venue::STADIUM), data);
                        return read_usize(e + stadium_venue::STADIUM);
                    }
                }
            }
            if i >= 0x1e {
                break;
            }
            if count {
                i += 1;
            }
            e = e.wrapping_add(0x10);
            if e == 0 {
                break;
            }
        }
        if best > 0 {
            covered!("cqo_1 neutral by rating");
            if fixture != 0 {
                add_stadium_booking(this, read_usize(chosen + stadium_venue::STADIUM), data);
            }
            return read_usize(chosen + stadium_venue::STADIUM);
        }
    }
    if !nation.is_null() && marks & 2 == 0 && marks & 0x2c != 0 {
        return nation.national_stadium();
    }
    0
}

/// Memory regions of the stadium choice: RNG state, header, stadium list and bookings; None when a booking could
/// allocate.
pub(crate) unsafe fn stadium_choice_regions(this: u32, extra: Option<(u32, u32)>) -> Option<([(u32, u32); 6], u32)> {
    let nr = read_usize(this + stadium_obj::BOOKING_COUNT);
    if read_usize(this) == 0 || nr == read_usize(this + stadium_obj::BOOKING_CAPACITY) {
        return None;
    }
    let mut r = [(0u32, 0u32); 6];
    let mut m = 0;
    // the neutral stadium rating (0x85da00) rolls: the roller state goes in (and the copy runs without counting)
    for x in crate::rng::STATE_REGIONS {
        r[m] = x;
        m += 1;
    }
    r[m] = (this, 0x1c);
    m += 1;
    r[m] = (read_usize(this), (nr + 1) * 12);
    m += 1;
    let nv = read_usize(this + stadium_obj::VENUE_COUNT);
    if read_usize(this + stadium_obj::VENUES) != 0 && nv > 0 && nv < 0x10000 {
        r[m] = (read_usize(this + stadium_obj::VENUES), nv * 16);
        m += 1;
    }
    if let Some(x) = extra {
        r[m] = x;
        m += 1;
    }
    Some((r, m as u32))
}

/// Sets the fixture venue (`set_stadium` the pointer, `set_stadium_id` the id, -1 if none; `fixture::NEUTRAL_VENUE` 1
/// on neutral ground). Convention: thiscall, ret `0xc`, `stadium.cpp`; this = `G_STADIUM`. `set_fixture_venue(marks,
/// fixture, estadio)` (flags, fixture, stadium). Null fixture: the error box (line `0x1f0`). The date is the fixture's
/// (`day()` the day, `year()` the year). The rules, by flags: `0x8000`: the Monaco ground (`G_KEY_CLUB_AS_MONACO`), if
/// neither club is Monaco; otherwise as 4. 4: in the English club competition (competition nation `nation()` =
/// `KEY_NATION_ENGLAND`), with the stashed venue (`G_STADIUM_STASHED_VENUE_ID` != -1), the Welsh national stadium
/// (`KEY_NATION_WALES`: the Millennium, while Wembley is being rebuilt); otherwise as the others. 0 (the ordinary
/// match): the England national team before 2003 goes to neutral ground (as `0x20`); in the Champions League
/// (`KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE`) with a Finnish team (`KEY_NATION_FINLAND`) outside stage
/// `stage_index::MAIN`, if the Finnish national stadium is free on the date (without the booking, `FN_CRT_BSEARCH` with
/// `0x85e380`) and the club ground has fewer than 40,000 seats, it plays there (booked); otherwise the home club's
/// ground (`stadium()`), except Italian or French clubs in a friendly (`exe::friendly_is_friendly_competition`, they go
/// to neutral ground as `0x20`); with no ground: a national team as `0x20`, a club none. `0x10`: the stadium `estadio`
/// (table `G_STADIUM_TABLE`, `0x4e` bytes), without it none; 1: none. The others (neutral ground): the competition
/// hosts in year `season_year()` (`exe::hostcountry_find_hosts`): with two, the first and the second swap roles
/// according to the rotation flags (`0x40`/`0x100`/`0x400`/`0x1000`/`0x4000` → 4/`0x40`/`0x80`/`0x100`/`0x200`, the
/// second as alternative; `0x80`/`0x200`/`0x800`/`0x2000` → `0x40`/`0x80`/`0x100`/`0x200`, the first as alternative);
/// with one, that one; with none, the competition nation (`nation()`). With `0x20`, a national team plays in its own
/// country. With 4, the nation's national stadium (booked); without it, `0x20` (national team) or `0x40`. Then the
/// neutral venue search (`FN_STADIUM_FIND_AVAILABLE_VENUE`) in the nation and, failing that, in the alternative (flags
/// `0x40..0x200` → `0x400..0x2000`).
/// Original: `Stadium::set_fixture_venue` (0x85c260, stadium.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn set_fixture_venue(this: u32, marks: u32, fixture: u32, estadio: u32) {
    if fixture == 0 {
        return show_error_at(0xa835b0, 0x1f0);
    }
    let fx = Fixture(fixture);
    fx.set_stadium(0);
    fx.set_stadium_id(u32::MAX as u32);
    let ano = fx.year();
    let d = crate::date::Data { day: (fx.day() as i16), year: ano, is_leap_year: crate::date::is_leap_year(ano) };
    let pd = &d as *const crate::date::Data as u32;
    let fixar = |st: u32| {
        fx.set_stadium(st);
        fx.set_stadium_id(read_usize(st));
    };
    let neutro = (fx.addr() + fixture::NEUTRAL_VENUE) as *mut u8;
    let mut f = marks;
    // 0 = the general rules (0x85c5a7); 1 = the English rule of 4 (0x85c38e)
    let mut step_towards = 0;
    if f == 0x8000 {
        let monaco = read_usize(G_KEY_CLUB_AS_MONACO);
        if read_usize(fx.home_club().addr()) != monaco && read_usize(fx.away_club().addr()) != monaco {
            fixar(read_usize(read_usize(G_CLUB_TABLE) + monaco * club::SIZE + club::STADIUM));
            return;
        }
        f = 4;
        step_towards = 1;
    } else if f == 4 {
        step_towards = 1;
    } else if f == 0 {
        let home = fx.home_club();
        if d.year < 0x7d3 && fin_prm_is_national_team(home) && read_usize(home.nation().addr()) == read_usize(KEY_NATION_ENGLAND) {
            f = 0x20;
        }
        let home = fx.home_club();
        let n = home.nation().addr();
        let fin = read_usize(KEY_NATION_FINLAND);
        if n != 0 && read_usize(n) == fin && fx.stage_index() != stage_index::MAIN && read_usize(fx.addr()) == read_usize(KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE) && home.stadium().addr() != 0 {
            let st = read_usize(nation_by_id(fin) + nation::NATIONAL_STADIUM);
            let mut free = true;
            if read_usize(this) != 0 {
                let search: unsafe extern "C" fn(u32, u32, u32, u32, u32) -> u32 = core::mem::transmute(FN_CRT_BSEARCH as usize);
                let mut key = [0u32; 3];
                key[0] = read_usize(st) as u32;
                key[1] = (d.day as u16 as u32) | ((d.year as u32) << 16);
                key[2] = d.is_leap_year as u32;
                free = search(key.as_ptr() as u32, read_usize(this), read_usize(this + stadium_obj::BOOKING_COUNT) as u32, 0xc, 0x85e380) == 0;
            }
            if free && ((fx.home_club().stadium().capacity() as u32) as i32) < 40000 {
                *neutro = 1;
                fixar(read_usize(nation_by_id(fin) + nation::NATIONAL_STADIUM));
                add_stadium_booking(this, fx.stadium(), pd);
                return;
            }
        }
        *neutro = 0;
        let home = fx.home_club();
        if f != 0x20 && !home.is_null() && home.stadium().addr() != 0 {
            let n = home.nation().addr();
            let mut friendly = false;
            if n != 0 && (read_usize(n) == read_usize(KEY_NATION_ITALY) || read_usize(n) == read_usize(KEY_NATION_FRANCE)) {
                friendly = exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), fx.competition()) != 0;
            }
            if !friendly {
                covered!("cqo_1 home team stadium");
                fixar(fx.home_club().stadium().addr()); // cqo1: the home team stadium
                return;
            }
        } else if !fin_prm_is_national_team(fx.home_club()) {
            fx.set_stadium(0);
            fx.set_stadium_id(u32::MAX as u32);
            return;
        }
        f = 0x20;
    }
    if step_towards == 1 {
        let comp = fx.competition();
        if !comp.is_null() {
            let n = comp.nation().addr();
            if n != 0 && read_usize(n) == read_usize(KEY_NATION_ENGLAND) && !fin_prm_is_national_team(fx.home_club()) && read_usize(G_STADIUM_STASHED_VENUE_ID) as i32 != -1 {
                *neutro = 1;
                fixar(read_usize(nation_by_id(read_usize(KEY_NATION_WALES)) + nation::NATIONAL_STADIUM));
                return;
            }
        }
    }
    // the general rules
    *neutro = 1;
    if f & 0x10 != 0 {
        if estadio as i32 == -1 {
            fx.set_stadium(0);
            fx.set_stadium_id(u32::MAX as u32);
            return;
        }
        fx.set_stadium_id(estadio as u32);
        fx.set_stadium(read_usize(G_STADIUM_TABLE).wrapping_add((estadio as u32).wrapping_mul(0x4e)));
        return;
    }
    if f == 1 {
        fx.set_stadium(0);
        fx.set_stadium_id(u32::MAX as u32);
        return;
    }
    let comp = fx.competition();
    let (mut a, mut b) = (0u32, 0u32);
    // simplification: the original pushes eax with the year (word +0x2c) in the low 16 bits and leftover in the high ones; 0x5fa730 only reads the word
    let r = exe::hostcountry_find_hosts(read_usize(G_HOST_COUNTRY), (read_usize(comp.addr()) as u32) as u32 as u32, fx.season_year() as u32, (&mut a) as *mut u32 as *mut i32, (&mut b) as *mut u32 as *mut i32, 1) as u8;
    let mut target;
    let mut alt = 0u32;
    if r == 2 {
        let (na, nb) = (nation_by_id(a as u32), nation_by_id(b as u32));
        target = nb;
        if f & 0x80 == 0 && f & 0x2a00 == 0 {
            if f & 0x40 != 0 || f & 0x5500 != 0 {
                if f & 0x40 != 0 {
                    f = 4;
                } else if f & 0x100 != 0 {
                    f = 0x40;
                } else if f & 0x400 != 0 {
                    f = 0x80;
                } else if f & 0x1000 != 0 {
                    f = 0x100;
                } else if f & 0x4000 != 0 {
                    f = 0x200;
                }
                alt = nb;
                target = na;
            }
        } else {
            if f & 0x80 != 0 {
                f = 0x40;
            } else if f & 0x200 != 0 {
                f = 0x80;
            } else if f & 0x800 != 0 {
                f = 0x100;
            } else if f & 0x2000 != 0 {
                f = 0x200;
            }
            alt = na;
        }
    } else if r == 1 {
        covered!("cqo_1 single host");
        target = nation_by_id(a as u32); // cqo1: a sede única
    } else {
        target = comp.nation().addr();
    }
    if f & 0x20 != 0 && fin_prm_is_national_team(fx.home_club()) {
        target = fx.home_club().nation().addr();
    }
    if f & 4 != 0 && target != 0 {
        let st = read_usize(target + nation::NATIONAL_STADIUM);
        if st != 0 {
            covered!("cqo_1 national stadium");
            fixar(st);
            add_stadium_booking(this, fx.stadium(), pd);
            return;
        }
        f = if fin_prm_is_national_team(fx.home_club()) { 0x20 } else { 0x40 };
    }
    let search: unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32 = core::mem::transmute(FN_STADIUM_FIND_AVAILABLE_VENUE as usize);
    let r = search(this, f, comp.continent(), target, pd, fx.home_club().addr(), fx.away_club().addr(), fx.addr());
    fx.set_stadium(r);
    if r == 0 && alt != 0 {
        f = match f {
            0x40 => 0x400,
            0x80 => 0x800,
            0x100 => 0x1000,
            0x200 => 0x2000,
            x => x,
        };
        let r = search(this, f, comp.continent(), alt, pd, fx.home_club().addr(), fx.away_club().addr(), fx.addr());
        fx.set_stadium(r);
    }
    let st = fx.stadium();
    if st == 0 {
        fx.set_stadium_id(u32::MAX as u32);
    } else {
        fx.set_stadium_id(read_usize(st));
    }
}

/// Game random number 0..n−1 (FN_UTILS_RANDOM, `exe::utils_random`).
pub(crate) unsafe fn random_below(n: u32) -> i32 {
    exe::utils_random((n) as i32)
}

/// Returns the stadium's city (+0x38); without stadium or city, a random city from G_CITY_TABLE.
pub(crate) unsafe fn stadium_city(est: u32) -> u32 {
    let est = Stadium(est);
    if !est.is_null() && est.city() != 0 {
        return est.city();
    }
    let r = random_below(read_usize(G_CITY_COUNT) as u32);
    read_usize(G_CITY_TABLE).wrapping_add((r as u32).wrapping_mul(0x38))
}

/// Raises the side's factor to a floor by competition type (+0x3a), stage limits (+0x30/+0x32) and the side club's
/// reputation thresholds (4250, 5750).
pub(crate) unsafe fn apply_side_factor_floor(game: Fixture, side: u8, f: &mut [f64; 2]) {
    let t = game.category();
    let rep = |l: u8| read_i16(read_usize(game.addr() + if l == 0 { 0x1c } else { 0x20 }) + club::REPUTATION);
    let k = side as u32;
    let floor = |f: &mut f64, m: f64| {
        if *f < m {
            *f = m;
        }
    };
    let high = |lim: i16| -> bool {
        // sides beyond 1 count as high (like the original)
        side > 1 || rep(side) >= lim
    };
    if t == 8 {
        let a = game.round_name() as u16;
        if a == 0x96 {
            if high(0x1676) {
                floor(&mut f[k as usize], read_f64(rdata::F64_2_75));
            } else {
                floor(&mut f[k as usize], read_f64(rdata::F64_3_5));
            }
        } else if a == 0x82 && f[k as usize] < read_f64(rdata::F64_2_5) {
            if high(0x1676) {
                floor(&mut f[k as usize], read_f64(rdata::F64_2_25));
            } else {
                floor(&mut f[k as usize], read_f64(rdata::F64_3));
            }
        } else if side > 1 || rep(side) >= 0x1676 {
            floor(&mut f[k as usize], read_f64(rdata::F64_1_05));
        } else if rep(side) >= 0x109a {
            floor(&mut f[k as usize], read_f64(rdata::F64_1_25));
        } else {
            floor(&mut f[k as usize], read_f64(rdata::F64_1_75));
        }
    }
    if t == 6 {
        let a = game.round_name() as u16;
        if a == 0x96 {
            if high(0x109a) {
                floor(&mut f[k as usize], read_f64(rdata::F64_2_75));
            } else {
                floor(&mut f[k as usize], read_f64(rdata::F64_3_5));
            }
        } else if a == 0x82 && f[k as usize] < read_f64(rdata::F64_2_5) {
            f[k as usize] = read_f64(rdata::F64_2_5);
        } else {
            floor(&mut f[k as usize], read_f64(rdata::F64_1_25));
        }
    } else if game.round_name() as u16 == 0x96 && t == 5 {
        if high(0x109a) {
            floor(&mut f[k as usize], read_f64(rdata::F64_2_75));
        } else {
            floor(&mut f[k as usize], read_f64(rdata::F64_3_5));
        }
    } else if game.round_prefix() as u16 == 0xa0 && t == 5 {
        if side == 0 {
            if rep(0) < 0x109a && f[0] < read_f64(rdata::F64_3_25) {
                f[0] = read_f64(rdata::F64_3_25);
            } else {
                floor(&mut f[0], read_f64(rdata::F64_2_5));
            }
        } else {
            floor(&mut f[k as usize], read_f64(rdata::F64_2_5));
        }
    } else if t == 10 && f[k as usize] < read_f64(rdata::F64_1_25) {
        f[k as usize] = read_f64(rdata::F64_1_25);
    } else if t == 9 && f[k as usize] < read_f64(rdata::F64_0_8) {
        f[k as usize] = read_f64(rdata::F64_0_8);
    } else {
        floor(&mut f[k as usize], read_f64(rdata::F64_0_1));
    }
}

/// Computes the match attendance, writes the total, the home and the away crowd to `out` and returns the total.
/// Convention: thiscall, ret 8, `stadium.cpp`; this = `G_STADIUM`; called by the match engine `0x6b7f20`.
/// `calculate_match_attendance(game, out)` (fixture, output). With no fixture, `G_STADIUM_DEFAULT_ATTENDANCE` (15,000).
/// R = club reputation (`club::REPUTATION`) / 500 (at least 1). For each side, the factor starts at the competition's
/// reputation (`reputation()`, at least 1; with no competition 1), +2 in competitions of type 6, 8 and 10; in leagues
/// (table `G_COMP_OBJECT_TABLE`, outside friendlies `exe::friendly_is_friendly_competition` and the nations of
/// `FN_COMP_IS_RESERVE_OR_MINOR_COMP`, without `league::COMP_TYPE` = 2) plus the difference (`round_number()` of the
/// fixture − `league::LEGS` of the league, between −6 and 5). The home factor times the away R / its own R (if it has R
/// < 15 or below the other's), ×1.1 with the other above 17, ×1.25 with the other above 12 and it below 14; divided by
/// the reputation of the club's league (`club::DIVISION` → `reputation()`), without one ×0.2 (type 10) or ×0.05. The
/// away factor, the same with the roles swapped. Floors by competition type (apply_side_factor_floor: cups 8, 6 and 5
/// with the limits `+0x30`/`+0x32` and the reputation; 10 1.25; 9 0.8; otherwise 0.1). With a stadium off neutral
/// ground: the cities of the stadium and of the two clubs (drawn when there is no city), the distance factor
/// (`exe::stadium_get_travel_distance_factor`, at least 0.15); the home side gets the average (`attendance()`) × factor
/// × distance, the away side (`attendance()` + `min_attendance()`) × factor × distance × 0.5; in the home club's
/// league, by position (`exe::comp_stats_find_club_entry` on the league table): +50/100/150 × the league's reputation
/// at the top, +25/50 × it in the race, −25/−10 × it at the bottom, and by form (`+0x72`/`+0x73`/`+0x74`); in the
/// ground of a club's city, its crowd between the minimum (`min_attendance()`) and the maximum (`max_attendance()`).
/// With no stadium or on neutral ground: average × factor. Derby (`club::RIVAL1`/`club::RIVAL2`/`club::RIVAL3`): ×1.5
/// (same city ×1.35); rival away side ×1.35; off neutral ground with `stage()` != `0xff` ×1.05 and ×0.85. In the league
/// with `own_stadium()`: the minimum by the league's reputation (and the maximum with a reputation up to 4). A stadium
/// with fewer than 1,500 seats becomes R × 1,000 (at least 1,500). Limits by capacity (the away side up to max(5%,
/// min(capacity − away average × home factor, 15%)) and the home side the rest; neutral half), with no stadium 40,000
/// and 25,000; with no crowd, 1 to 50 and 1 to 15. Total = home + away − random(50) (negative: 45 to 194).
/// Original: `Stadium::calculate_match_attendance` (0x85cba0, stadium.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn calculate_match_attendance(this: u32, game: u32, out: *mut i32) -> i32 {
    let game = Fixture(game);
    if game.is_null() {
        return read_i32(G_STADIUM_DEFAULT_ATTENDANCE);
    }
    let home = game.home_club();
    let away = game.away_club();
    let r500 = |c: u32| -> i8 { (read_i16(c + club::REPUTATION) as i32 / 500) as i8 };
    let mut rc = r500(home.addr());
    let mut rf = r500(away.addr());
    if rc < 1 {
        rc = 1;
    }
    if rf < 1 {
        rf = 1;
    }
    let mut f = [0f64; 2];
    let mut side: u8 = 0;
    while side < 2 {
        let k = side as u32;
        let comp = game.competition();
        if !comp.is_null() {
            f[k as usize] = comp.reputation() as i32 as f64;
            if f[k as usize] < read_f64(rdata::F64_1) {
                f[k as usize] = 1.0;
            }
        } else {
            f[k as usize] = 1.0;
        }
        let t = game.category();
        if t == 8 || t == 10 || t == 6 {
            f[k as usize] += read_f64(rdata::F64_2);
        }
        let mut adjust = read_f64(rdata::F64_0);
        if exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), comp) == 0 && read_usize(G_COMP_OBJECT_TABLE) != 0 && read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_usize(comp.addr()) * 4) != 0 && read_usize(G_RESERVE_COMP) != 0 {
            let group: unsafe extern "stdcall" fn(u32) -> u32 = core::mem::transmute(FN_COMP_IS_RESERVE_OR_MINOR_COMP as usize);
            if group(game.competition().addr()) == 0 {
                let league = read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_usize(game.competition().addr()) * 4);
                if read_u8(league + league::COMP_TYPE) != 2 {
                    let x = ((game.round_number() as u8).wrapping_sub(read_u8(league + league::LEGS)) as i8) as i32 as f64;
                    adjust = if x < read_f64(rdata::F64_NEG_6) {
                        read_f64(rdata::F64_NEG_6)
                    } else if x <= read_f64(rdata::F64_5) {
                        x
                    } else {
                        read_f64(rdata::F64_5)
                    };
                }
            }
        }
        let v = adjust + f[k as usize];
        f[k as usize] = v;
        if side <= 1 {
            // the home team (side 0) against the away team; the away team with the roles swapped
            let (eu, outro, clube) = if side == 0 { (rc, rf, home) } else { (rf, rc, away) };
            if eu < 0xf || eu < outro {
                f[k as usize] = outro as i32 as f64 / eu as i32 as f64 * v;
            }
            if outro > 0x11 {
                f[k as usize] *= read_f64(rdata::F64_1_1);
            }
            if outro > 0xc && eu < 0xe {
                f[k as usize] *= read_f64(rdata::F64_1_25);
            }
            let _ = clube;
            let lg = Competition(read_usize(read_usize(game.addr() + if side == 0 { 0x1c } else { 0x20 }) + club::DIVISION));
            if !lg.is_null() && lg.reputation() != 0 {
                f[k as usize] /= lg.reputation() as i32 as f64;
            } else if game.category() == match_category::NATIONAL_TEAMS {
                f[k as usize] *= read_f64(rdata::F64_0_2);
            } else {
                f[k as usize] *= read_f64(rdata::F64_0_05); // cqo2: the factor without the club league;
            }
        }
        apply_side_factor_floor(game, side, &mut f);
        side += 1;
    }
    let mut pc: i32; // the home side’s attendance ([esp+0x14] / esi)
    let mut pf: i32; // the away team’s ([esp+0x18])
    let est = game.stadium();
    if est != 0 && game.neutral_venue() == 0 {
        let c_est = stadium_city(est);
        let c_home = stadium_city(home.stadium().addr());
        let c_away = stadium_city(away.stadium().addr());
        let mut d = exe::stadium_get_travel_distance_factor(this, game, c_est, c_home, f[0]);
        if d < read_f64(rdata::F64_0_15) {
            d = read_f64(rdata::F64_0_15);
        }
        pc = ftol(home.attendance() as f64 * f[0] * d);
        let mut d = exe::stadium_get_travel_distance_factor(this, game, c_est, c_away, f[1]);
        if d < read_f64(rdata::F64_0_15) {
            d = read_f64(rdata::F64_0_15);
        }
        pf = ftol(away.min_attendance().wrapping_add(away.attendance()) as f64 * f[1] * d * read_f64(rdata::F64_0_5));
        let comp = game.competition();
        if !comp.is_null() && !home.is_null() && home.division() == comp {
            let league = read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_usize(comp.addr()) * 4);
            if league != 0 && read_usize(league + 8) != 0 {
                let p = CompStatsClub(exe::comp_stats_find_club_entry(read_usize(league + 8), home));
                if !p.is_null() {
                    let n = comp.reputation() as i32;
                    let v = p.winning_run() as i32;
                    if v > 1 {
                        covered!("cqo_2 top position");
                        pc = pc.wrapping_add(if v < 4 || n < 0xc {
                            n * 50
                        } else if v < 7 {
                            n * 100 // cqo2: os primeiros
                        } else {
                            n * 150
                        });
                    } else if p.unbeaten_run() > 2 {
                        pc = pc.wrapping_add(if p.unbeaten_run() >= 4 && n >= 0xc { n * 50 } else { n * 25 });
                    } else if (p.losing_run() as i32) > 2 {
                        pc = pc.wrapping_sub(n * 25);
                    } else if p.winless_run() > 3 {
                        pc = pc.wrapping_sub(n * 10);
                    }
                    let dl = p.best_position();
                    if dl != p.worst_position() && read_u8(p.addr() + 4) > 4 {
                        let cl = p.current_position();
                        let bl = p.final_position();
                        let mut ax = (bl as i16).wrapping_sub(cl as i16);
                        if bl < 4 && ax <= 0 {
                            ax = if cl == 1 {
                                4
                            } else if cl < 4 {
                                2
                            } else {
                                ftol(ax as i32 as f64 * read_f64(rdata::F64_0_25)) as i16
                            };
                        }
                        let m = if bl < 4 && dl == 1 { 25 } else { 15 };
                        pc = pc.wrapping_add(n.wrapping_mul(ax as i32).wrapping_mul(m));
                    }
                }
            }
        }
        if c_est == c_home {
            let (mx, mn) = (home.max_attendance(), home.min_attendance());
            if pc > mx {
                pc = mx;
            } else if pc < mn {
                pc = mn;
            }
        }
        if c_est == c_away {
            let (mx, mn) = (away.max_attendance(), away.min_attendance());
            if pf > mx {
                pf = mx;
            } else if pf < mn {
                pf = mn;
            }
        }
    } else {
        pc = ftol(home.attendance() as f64 * f[0]);
        pf = ftol(away.attendance() as f64 * f[1]);
    }
    // the derbies
    let (home, away) = (game.home_club(), game.away_club());
    let rival = |a: u32, b: u32| read_usize(a + club::RIVAL1) == b || read_usize(a + club::RIVAL2) == b || read_usize(a + club::RIVAL3) == b;
    if rival(home.addr(), away.addr()) {
        covered!("cqo_2 derby");
        pc = ftol(pc as f64 * read_f64(rdata::F64_1_5)); // cqo2: o clássico;
    } else if home.stadium().addr() != 0 && away.stadium().addr() != 0 && home.stadium().city() == away.stadium().city() {
        pc = ftol(pc as f64 * read_f64(rdata::F64_1_35));
    }
    if rival(away.addr(), home.addr()) {
        pf = ftol(pf as f64 * read_f64(rdata::F64_1_35));
    }
    if game.neutral_venue() == 0 && game.stage() != 0xff {
        pc = ftol(pc as f64 * read_f64(rdata::F64_1_05));
        pf = ftol(pf as f64 * read_f64(rdata::F64_0_85));
    }
    let comp = game.competition();
    if !comp.is_null() && !home.is_null() && home.division() == comp && home.own_stadium() != 0 {
        let n = comp.reputation();
        if n > 0xc {
            let m = (n.wrapping_sub(0xc) as i32 + 3) * 2000;
            if pc < m {
                pc = m;
            }
        } else if n > 8 {
            let m = (n.wrapping_sub(8) as i32 + 4) * 750;
            if pc < m {
                pc = m;
            }
        } else if n > 4 {
            let m = (n.wrapping_sub(4) as i32 + 2) * 500;
            if pc < m {
                pc = m;
            }
        } else {
            let n = n as i32;
            if pc < n * 250 {
                pc = n * 250;
            } else if pc > n * 1500 {
                pc = n * 1500 - ftol((pc - n * 1500) as f64 * read_f64(rdata::F64_NEG_0_2));
            }
        }
    }
    let est = game.stadium();
    if est != 0 && read_i32(est + stadium::CAPACITY) < 0x5dc {
        write_i32(est + stadium::CAPACITY, rc as i32 * 1000);
        if read_i32(est + stadium::CAPACITY) < 0x5dc {
            write_i32(est + stadium::CAPACITY, 0x5dc);
        }
    }
    if pf.wrapping_add(pc) != 0 {
        let est = game.stadium();
        if est != 0 {
            let lot = read_i32(est + stadium::CAPACITY);
            let vis = if game.neutral_venue() == 0 {
                let a = lot as f64;
                let x = a - game.away_club().attendance() as f64 * f[0];
                let y = a * read_f64(rdata::F64_0_15);
                let z = if x < y { x } else { y };
                let w = a * read_f64(rdata::F64_0_05);
                ftol(if w > z { w } else { z })
            } else {
                lot / 2
            };
            let m = lot.wrapping_sub(vis);
            if pc > m {
                pc = m;
            }
            if pf > vis {
                pf = vis;
            }
        } else {
            if pc > 40000 {
                pc = 40000;
            }
            if pf > 25000 {
                pf = 25000;
            }
        }
    } else {
        pc = random_below(0x32) + 1;
        pf = random_below(0xf) + 1;
    }
    let r = random_below(0x32); // cqo2: the random draw of the total
    let mut total = pf.wrapping_add(pc).wrapping_sub(r);
    if total < 0 {
        total = random_below(0x96) + 0x2d;
    }
    if !out.is_null() {
        *out = total;
        *out.add(1) = pc;
        *out.add(2) = pf;
    }
    total
}

/// Distance between two cities (x at +0x23, y at +0x2b, doubles) × 44.44, truncated.
pub(crate) unsafe fn stadium_city_distance(a: u32, b: u32) -> i32 {
    let dx = (read_f64(a + city::LATITUDE) - read_f64(b + city::LATITUDE)).abs();
    let dy = (read_f64(a + city::LONGITUDE) - read_f64(b + city::LONGITUDE)).abs();
    ftol((dy * dy + dx * dx).sqrt() * read_f64(rdata::F64_44_44444444))
}

/// Scores a venue for a neutral fixture: the English national stadium before 2004 scores 0; the score starts at 100000,
/// changes with the city distances (flag 8) or with the seats against the expected crowd (flag `0x20`) or becomes
/// random(seats) (flag 4), and ends × (random(100) × 0.004 + 0.8). `score_venue_for_fixture(est, marks, home, away,
/// game)` (stadium, flags, home, away, match), called by the neutral venue search `0x85c800` (with flags `0x20` in
/// career matches). The English national stadium (nation `KEY_NATION_ENGLAND` `national_stadium()`) before 2004: 0. The
/// score starts at 100000: flags & 8, with the cities of both clubs (`stadium()` → `city()`) and the stadium's
/// (`city()`) and more than 10000 seats (`capacity()`): by the distances d1 (home-away), d2 (home-stadium), d3
/// (away-stadium): with d1 < 30, 200000/180000/140000 if d2 and d3 < 15/30/50 and 50000 if either exceeds 100;
/// otherwise 200000 if both < 0.588·d1 and 50000 if either ≥ 0.8333·d1. flags & `0x20`: the expected crowd (10000; home
/// national team 60000; otherwise the sum of the crowds `attendance()` of both clubs, at least 5000 and, above 40000,
/// half of it without going below either of the two); seats above it: × 1.2; above 1.5× it: / ((seats −
/// 1.5·expected)·8.33e-5 + 1); below 0.3/0.5/0.7/0.9 of it: × 0.1/0.3/0.7/0.9. Otherwise, with flags & 4: the score is
/// random(seats). At the end, score × (random(100) × 0.004 + 0.8), truncated.
/// Original: `Stadium::score_venue_for_fixture` (0x85da00, stadium.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn score_venue_for_fixture(_this: u32, est: u32, marks: u32, home: u32, away: u32, game: u32) -> i32 {
    let est = Stadium(est);
    let game = Fixture(game);
    let home = Club(home);
    let away = Club(away);
    let inglaterra = Nation(read_usize(G_NATION_TABLE).wrapping_add(read_usize(KEY_NATION_ENGLAND).wrapping_mul(nation::SIZE)));
    if est.addr() == inglaterra.national_stadium() && read_u16(G_CURRENT_DATE_YEAR) < 0x7d4 {
        return 0;
    }
    let m = marks as u8;
    let mut rating: i32 = 100000;
    if m & 8 != 0 {
        let cc = home.stadium();
        let cf = away.stadium();
        let (cidc, cidf) = (if !cc.is_null() { cc.city() } else { 0 }, if !cf.is_null() { cf.city() } else { 0 });
        let cide = est.city();
        if !cc.is_null() && cidc != 0 && !cf.is_null() && cidf != 0 && cide != 0 && est.capacity() > 0x2710 {
            let d1 = stadium_city_distance(cidc, cidf);
            let d2 = stadium_city_distance(cidc, cide);
            let d3 = stadium_city_distance(cidf, cide);
            if d1 < 0x1e {
                if d2 < 0xf && d3 < 0xf {
                    rating = 200000;
                } else if d2 < 0x1e && d3 < 0x1e {
                    rating = 180000;
                } else if d2 < 0x32 && d3 < 0x32 {
                    rating = 140000;
                } else if d2 >= 0x64 || d3 >= 0x64 {
                    rating = 50000;
                }
            } else {
                let (f1, f2, f3) = (d1 as f64, d2 as f64, d3 as f64);
                let near = f1 * read_f64(rdata::F64_0_5882352941);
                let far = f1 * read_f64(rdata::F64_0_8333333333);
                if f2 < near && f3 < near {
                    rating = 200000;
                } else if !(f2 < far && f3 < far) {
                    rating = 50000;
                }
            }
        }
    }
    let places = est.capacity();
    if m & 0x20 != 0 {
        let mut expected: i32 = 0x2710;
        if !game.is_null() {
            if exe::database_is_national_team(game.home_club()) != 0 {
                expected = 0xea60;
            } else {
                let a = game.away_club().attendance();
                let c = game.home_club().attendance();
                let s = c.wrapping_add(a);
                if s < 0x1388 {
                    expected = 0x1388;
                } else if s > 0x9c40 {
                    let mut h = s / 2;
                    if h <= c {
                        h = c;
                    }
                    if h <= a {
                        h = a;
                    }
                    expected = h;
                } else {
                    expected = s;
                }
            }
        }
        if places > expected {
            rating = ftol(rating as f64 * read_f64(rdata::F64_1_2));
        }
        let (l, e) = (places as f64, expected as f64);
        let t = e * read_f64(rdata::F64_1_5);
        if l > t {
            rating = ftol(rating as f64 / ((l - t) * read_f64(rdata::F64_8_333333333ENEG_05) + read_f64(rdata::F64_1)));
        } else if l < e * read_f64(rdata::F64_0_3) {
            rating = ftol(rating as f64 * read_f64(rdata::F64_0_1));
        } else if l < e * read_f64(rdata::F64_0_5) {
            rating = ftol(rating as f64 * read_f64(rdata::F64_0_3));
        } else if l < e * read_f64(rdata::F64_0_7) {
            rating = ftol(rating as f64 * read_f64(rdata::F64_0_7));
        } else if l < e * read_f64(rdata::F64_0_9) {
            rating = ftol(rating as f64 * read_f64(rdata::F64_0_9));
        }
    } else if m & 4 != 0 {
        rating = friendly_random(places);
    }
    covered!("cpt_7 stadium rating");
    let r = friendly_random(100); // cpt7: the random draw of the rating
    ftol((r as f64 * read_f64(rdata::F64_0_004) + read_f64(rdata::F64_0_8)) * rating as f64)
}

// simplification: rolls random numbers (and, with flag 4, draws the places): original only; the copy takes the branch.

/// Returns the travel distance factor for the attendance: 1 − distance × k (squared without `neutral_venue()`), divided
/// by (reputation + 1)² when far and with reputation, with several minimums. Returns the double in st0.
/// `get_travel_distance_factor(game, cid_est, cid_club, base)` (match, stadium city, club city, base), in the match
/// attendance (`0x85cba0`, called by the engine `0x6b7f20`). D = distance between the cities (halved with match
/// `round_name()` = `0xa0` and `category()` = 5); F = 1 − D·`rdata::F64_0_1333333333`, squared without
/// `neutral_venue()`; with D and the reputation R (`state_of_development()` of nation `nation()` of the away club
/// `away_club()`) above `rdata::F64_0`: F / (R + 1)². With base above `rdata::F64_14`, the minimum 1 − (`rdata::F64_20`
/// − base)·`rdata::F64_0_15`; with `category()` = 10, the minimum 0.2; with both clubs of the same nation, 0.05; and
/// always `rdata::F64_0_03`.
/// Original: `Stadium::get_travel_distance_factor` (0x85d8a0, stadium.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn get_travel_distance_factor(_this: u32, game: u32, cid_est: u32, cid_club: u32, base: f64) -> f64 {
    let game = Fixture(game);
    let nation = game.away_club().nation();
    // fix (DEFEITOS_DO_ORIGINAL 0x85d8a0, "virtual staff 195"): the original reads [nation +0x7e] without checking;
    // an away club without a nation (edited database) crashed the game. Approved: no nation counts as 0
    let r = if nation.is_null() {
        fixed!("0x85d8a0", "away club without a nation: state of development 0");
        0.0
    } else {
        (nation.state_of_development() as i8) as i32 as f64
    };
    let dy = read_f64(cid_est + city::LONGITUDE) - read_f64(cid_club + city::LONGITUDE);
    let dx = read_f64(cid_est + city::LATITUDE) - read_f64(cid_club + city::LATITUDE);
    let mut d = (dx * dx + dy * dy).sqrt();
    let kind = game.category();
    if (game.round_name() as u16) == 0xa0 && kind == 5 {
        d *= read_f64(rdata::F64_0_5);
    }
    let mut f = read_f64(rdata::F64_1) - d * read_f64(rdata::F64_0_1333333333);
    if game.neutral_venue() == 0 {
        f *= f;
    }
    if d > read_f64(rdata::F64_0) && r > read_f64(rdata::F64_0) {
        let q = r + read_f64(rdata::F64_1);
        f /= q * q;
    }
    if base > read_f64(rdata::F64_14) {
        let minimum = read_f64(rdata::F64_1) - (read_f64(rdata::F64_20) - base) * read_f64(rdata::F64_0_15);
        if f < minimum {
            return minimum;
        }
    }
    if kind == 0xa && f < read_f64(rdata::F64_0_2) {
        return read_f64(rdata::F64_0_2);
    }
    if f < read_f64(rdata::F64_0_05) && game.home_club().nation() == nation {
        return read_f64(rdata::F64_0_05);
    }
    if f < read_f64(rdata::F64_0_03) {
        return read_f64(rdata::F64_0_03);
    }
    f
}

// simplification: opens the file, allocates and rolls: original only; the copy takes the branch.

/// Returns England's nation record ([G_NATION_TABLE] + KEY_NATION_ENGLAND × 0x122).
pub(crate) unsafe fn england_nation() -> u32 {
    read_usize(G_NATION_TABLE).wrapping_add(read_usize(KEY_NATION_ENGLAND).wrapping_mul(nation::SIZE))
}

/// Returns the nation's main national team (FN_DATABASE_GET_NATIONAL_TEAM, `exe::database_get_national_team`).
pub(crate) unsafe fn nation_national_team(nation: u32) -> u32 {
    exe::database_get_national_team(nation)
}

/// Returns stadium id's record ([G_STADIUM_TABLE] + id × 0x4e).
pub(crate) unsafe fn stadium_by_id(id: u32) -> u32 {
    read_usize(G_STADIUM_TABLE).wrapping_add(id.wrapping_mul(0x4e))
}

/// qsorts a list of n 12-byte stadium entries with the comparer `stadium_compare_bookings`.
pub(crate) unsafe fn sort_stadium_list(list: u32, n: u32) {
    exe::crt_qsort(list, n, 0xc, 0x85e380);
}

/// The stadium daily update: on day 0 it rebuilds the venue list; before 2003 it closes the England national stadium
/// and reopens it on 1/6/2003 with 90000 seats; every 30 days it removes the expired bookings and re-sorts.
/// `daily_update(today)` (today), every day from the game's day loop (`G_STADIUM`). On day 0 of the year it rebuilds
/// the venue list (`exe::stadium_build_venue_list`). Before 2003, the England national stadium (nation
/// `nation::NATIONAL_STADIUM`) closes: the id goes to `G_STADIUM_STASHED_VENUE_ID`, the nation and the senior national
/// team (`club::STADIUM`) are left without a stadium. On 1/6/2003 (`exe::date_date_549f70`) it comes back with 90000
/// seats (`stadium::CAPACITY`, `stadium::SEATING_CAPACITY`). Every 30 days, the bookings (list at `+0`, count at
/// `stadium_obj::BOOKING_COUNT`, 12 bytes: id and date) before today are removed: the original counts the first k (year
/// unsigned, day signed), copies over them, moving forward, the k that start at n − k − 1 (not at n − k) and re-sorts
/// the n − k (`sort_stadium_list`: `0x945333` with `0x85e380`).
/// Original: `Stadium::daily_update` (0x85b820, stadium.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn stadium_daily_update(this: u32, today: u32) {
    if read_u16(today) == 0 {
        exe::stadium_build_venue_list(this);
    }
    if read_u16(today + 2) < 0x7d3 {
        let nation = england_nation();
        let e = read_usize(nation + nation::NATIONAL_STADIUM);
        if e != 0 {
            covered!("cps_7 closes the national stadium");
            write_u32(G_STADIUM_STASHED_VENUE_ID, read_usize(e) as u32); // cps7: stores the id of the closed stadium
            write_u32(nation + nation::NATIONAL_STADIUM, 0);
            write_u32(nation_national_team(england_nation()) + club::STADIUM, 0); // cps7: the national team without a home
        }
    }
    let mut t = [0u8; 8];
    let r = exe::date_date_549f70((t.as_mut_ptr() as u32) as *mut [u16; 4], 1, 6, 0x7d3, 0xffff_ffff);
    let reabre = read_usize(r) as u32;
    if (reabre >> 16) as u16 == read_u16(today + 2) && reabre as u16 == read_u16(today) && read_usize(G_STADIUM_STASHED_VENUE_ID) as i32 != -1 {
        covered!("cps_7 reopens the national stadium");
        write_u32(england_nation() + nation::NATIONAL_STADIUM, stadium_by_id(read_usize(G_STADIUM_STASHED_VENUE_ID)) as u32);
        let nation = england_nation();
        write_u32(nation_national_team(nation) + club::STADIUM, read_usize(nation + nation::NATIONAL_STADIUM) as u32);
        write_u32(stadium_by_id(read_usize(G_STADIUM_STASHED_VENUE_ID)) + stadium::CAPACITY, 0x15f90);
        write_u32(stadium_by_id(read_usize(G_STADIUM_STASHED_VENUE_ID)) + stadium::SEATING_CAPACITY, 0x15f90);
        write_u32(G_STADIUM_STASHED_VENUE_ID, 0xffff_ffff);
    }
    if (read_u16(today) as i16 as i32) % 0x1e != 0 {
        return;
    }
    let list = read_usize(this);
    if list == 0 || (read_usize(this + stadium_obj::BOOKING_COUNT) as i32) <= 0 {
        return;
    }
    let (day, year) = (read_u16(today) as i16, read_u16(today + 2));
    // k in 32 bits, the index in 16 signed (like the original: [esp+0x10] and si)
    let mut k = 0u32;
    let mut i = 0i16;
    loop {
        let e = list.wrapping_add((i as i32 as u32).wrapping_mul(12));
        let year_and = read_u16(e + 6);
        let before = year > year_and || (year == year_and && day > read_u16(e + 4) as i16);
        if !before {
            break;
        }
        k = k.wrapping_add(1);
        i = i.wrapping_add(1);
        if i as i32 >= read_usize(this + stadium_obj::BOOKING_COUNT) as i32 {
            break;
        }
    }
    if k as u16 == 0 {
        return;
    }
    covered!("cps_7 reservations expired");
    let k = k as i16 as i32;
    let n = read_usize(this + stadium_obj::BOOKING_COUNT) as i32;
    if k < n {
        let of = list.wrapping_add(((n - k - 1) as u32).wrapping_mul(12));
        // forward rep movsd: the regions may overlap
        for j in 0..(k as u32 * 3) {
            write_u32(list + j * 4, read_usize(of + j * 4) as u32);
        }
    }
    write_u32(this + stadium_obj::BOOKING_COUNT, (n - k) as u32);
    sort_stadium_list(read_usize(this), (n - k) as u32);
}

/// Appends a booking (stadium id and date) to the list, which grows 30 at a time, and re-sorts by date and id.
/// `add_booking(stadium, data)` (stadium, date): appends the booking (stadium id, copy of the date via
/// `exe::date_operator_3d`) to the list (`+0`; count `stadium_obj::BOOKING_COUNT`, capacity
/// `stadium_obj::BOOKING_CAPACITY`), which starts with 30 (`exe::crt_malloc`, `0x168` bytes) and grows 30 at a time
/// (`exe::crt_realloc`), and re-sorts (`sort_stadium_list`: `0x945333` with `0x85e380`). Null stadium or date, or out
/// of memory: the "Error" box (lines `0x810`, `0x81b`, `0x82b`). Called by the venue choice (`0x85c260`, `0x85c800`).
/// Original: `Stadium::add_booking` (0x85de20, stadium.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn add_booking(this: u32, stadium: u32, data: u32) {
    if stadium == 0 || data == 0 {
        return show_error_at(0xa835b0, 0x810);
    }
    if read_usize(this) == 0 {
        let l = exe::crt_malloc(0x168);
        write_u32(this, l as u32);
        if l == 0 {
            return show_error_at(0xa835b0, 0x81b);
        }
        write_u32(this + stadium_obj::BOOKING_CAPACITY, 0x1e);
    } else if read_usize(this + stadium_obj::BOOKING_COUNT) == read_usize(this + stadium_obj::BOOKING_CAPACITY) {
        let l = exe::crt_realloc(read_usize(this), (read_usize(this + stadium_obj::BOOKING_CAPACITY) as u32).wrapping_mul(3).wrapping_add(0x5a).wrapping_mul(4));
        write_u32(this, l as u32);
        if l == 0 {
            return show_error_at(0xa835b0, 0x82b);
        }
        write_u32(this + stadium_obj::BOOKING_CAPACITY, (read_usize(this + stadium_obj::BOOKING_CAPACITY) as u32).wrapping_add(0x1e));
    }
    let e = read_usize(this).wrapping_add(read_usize(this + stadium_obj::BOOKING_COUNT).wrapping_mul(12));
    write_u32(e, read_usize(stadium) as u32);
    let mut t = [0u8; 8];
    exe::date_operator_3d(e + 4, t.as_mut_ptr() as u32, data);
    let n = (read_usize(this + stadium_obj::BOOKING_COUNT) as u32).wrapping_add(1);
    write_u32(this + stadium_obj::BOOKING_COUNT, n);
    sort_stadium_list(read_usize(this), n);
}

/// Returns 1 when there is no booking of the stadium on the date. `is_stadium_free_on_date(stadium, data)` (stadium,
/// date): 1 with no booking list; otherwise 1 if the binary search (`exe::crt_bsearch` with `0x85e380`) does not find
/// the booking (stadium id, date copied via `exe::date_operator_3d`). Called by the neutral venue choice (`0x85c800`).
/// Original: `Stadium::is_stadium_free_on_date` (0x85ddb0, stadium.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn is_stadium_free_on_date(this: u32, stadium: u32, data: u32) -> u32 {
    if read_usize(this) == 0 {
        return 1;
    }
    let mut key = [0u8; 12];
    let mut t = [0u8; 8];
    core::ptr::write_unaligned(key.as_mut_ptr() as *mut u32, read_usize(stadium) as u32);
    exe::date_operator_3d(key.as_mut_ptr() as u32 + 4, t.as_mut_ptr() as u32, data);
    let r = exe::crt_bsearch(key.as_ptr() as u32, read_usize(this), read_usize(this + stadium_obj::BOOKING_COUNT) as u32, 0xc, 0x85e380);
    covered!("cps_7 reservation checked");
    (r == 0) as u32 // cps7: free without the reservation
}

/// bookings qsort: by date (+4), then by stadium id (+0)
/// Original: `stadium_compare_bookings` (0x85e380, stadium.cpp, cdecl).
pub(crate) unsafe extern "C" fn stadium_compare_bookings(a: u32, b: u32) -> i32 {
    let (d0, d1) = (read_usize(b + 4) as u32, read_usize(b + 8) as u32);
    if exe::date_operator_3c(a + 4, d0, d1) != 0 {
        return -1;
    }
    if exe::date_operator_3e(a + 4, d0, d1) != 0 {
        return 1;
    }
    read_i32(a).wrapping_sub(read_i32(b))
}

/// Rebuilds the list of venues for neutral-ground matches (finals and semi-finals): grounds with a city, nation and
/// continent qualify, except the City of Manchester Stadium (under construction) and, in nations with competitions,
/// those under 5000 seats; each nation's national stadium is flagged. `Stadium::build_venue_list`:
/// `stadium_obj::VENUES` the list of 16-byte records, `stadium_obj::VENUE_COUNT` the count,
/// `stadium_obj::VENUE_CAPACITY` the capacity; the old list is released. The hosts of the next editions of three
/// competitions (keys `KEY_CLUB_COMP_FIFA_WORLD_CUP`, `KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP`,
/// `KEY_CLUB_COMP_AFRICAN_CUP_OF_NATIONS`; `exe::hostcountry_find_next_hosts` on HostCountry `G_HOST_COUNTRY`, without
/// it the box of line `0x858`) are found, but change nothing (their loop ends the same way on both paths). The stadiums
/// that go in (records of `0x4e` bytes in `G_STADIUM_TABLE`, count `G_STADIUM_COUNT`) are those with a city (`city()`),
/// the city's nation (`city::NATION`) and the nation's continent (`continent()`), except the "City of Manchester
/// Stadium" (still under construction in 2001) and, in nations with competitions (`league_selected()`), those with
/// fewer than 5000 seats (`capacity()`). Each record: `+0` the nation id, `+4` the continent id, `+8` whether it is the
/// national stadium (`national_stadium()` of the nation), `stadium_venue::STADIUM` the stadium. The list grows 30 at a
/// time (`exe::crt_malloc`, realloc `exe::crt_realloc`; out of memory, the boxes of lines `0x89c` and `0x8ac`, and it
/// stops). At the end it is sorted (`exe::crt_qsort` with `0x85e2f0`) and `stadium_obj::VENUE_SORT` = 1.
/// Original: `Stadium::build_venue_list` (0x85dfc0, stadium.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn build_venue_list(this: u32) {
    let (lista, conta, cap) = ((this + stadium_obj::VENUES) as *mut u32, (this + stadium_obj::VENUE_COUNT) as *mut i32, (this + stadium_obj::VENUE_CAPACITY) as *mut i32);
    if *lista != 0 {
        exe::crt_free(*lista);
        *lista = 0;
        *cap = 0;
        *conta = 0;
    }
    let hc = read_u32(G_HOST_COUNTRY) as u32;
    if hc == 0 {
        show_error_at(0xa835b0, 0x858);
    } else {
        // the venues: only found (the original does not use them afterwards); the outputs overlap as in the original
        let mut s = [0u32; 8];
        let mut b = exe::hostcountry_find_next_hosts(hc, read_u32(KEY_CLUB_COMP_FIFA_WORLD_CUP), s.as_mut_ptr(), s.as_mut_ptr().add(1)) as i8;
        b = b.wrapping_add(exe::hostcountry_find_next_hosts(hc, read_u32(KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP), s.as_mut_ptr().add(b as u32 as usize), s.as_mut_ptr().add((b as u32 + 1) as usize)) as i8);
        exe::hostcountry_find_next_hosts(hc, read_u32(KEY_CLUB_COMP_AFRICAN_CUP_OF_NATIONS), s.as_mut_ptr().add(b as u32 as usize), s.as_mut_ptr().add((b as u32 + 1) as usize));
    }
    let mut k = 0i32;
    while k < read_u32(G_STADIUM_COUNT) as i32 {
        let e = Stadium(read_u32(G_STADIUM_TABLE) as u32 + 0x4e * k as u32);
        k = (k as i16).wrapping_add(1) as i32;
        let city = (e.city() as u32) as u32;
        if city == 0 {
            continue;
        }
        let nation = Nation(read_u32(city + city::NATION) as u32);
        if nation.is_null() || (nation.continent() as u32) == 0 {
            continue;
        }
        if core::ffi::CStr::from_ptr((e.addr() + stadium::NAME) as *const core::ffi::c_char).to_bytes() == b"City of Manchester Stadium" {
            continue;
        }
        if nation.league_selected() != 0 && ((e.capacity() as u32) as i32) < 0x1388 { // cqn3: menos de 5000 lugares
            covered!("cqn_3 small stadium");
            continue; // cqn3: the small stadium is left out
        }
        if *lista == 0 {
            *lista = exe::crt_malloc(0x1e0);
            if *lista == 0 {
                show_error_at(0xa835b0, 0x89c);
                return;
            }
            *cap = 0x1e;
        } else if *conta == *cap {
            *lista = exe::crt_realloc(*lista, ((*cap + 0x1e) << 4) as u32);
            if *lista == 0 {
                show_error_at(0xa835b0, 0x8ac);
                return;
            }
            *cap += 0x1e;
        }
        let r = *lista + 16 * *conta as u32;
        write_u32(r, read_u32(nation.addr()));
        write_u32(r + 4, read_u32((nation.continent() as u32) as u32));
        write_usize(r + stadium_venue::STADIUM, e.addr());
        covered!("cqn_3 enters the list");
        write_u32(r + 8, ((nation.national_stadium() as u32) as u32 == e.addr()) as u32); // cqn3: o estádio nacional
        *conta += 1;
    }
    exe::crt_qsort(*lista, *conta as u32, 0x10, 0x85e2f0);
    write_u8(this + stadium_obj::VENUE_SORT, 1);
}

/// venue qsort: places (`capacity()`) of the stadium (`stadium_venue::STADIUM`), largest first; without a stadium, 0
/// Original: `stadium_compare_venues_by_capacity` (0x85e350, stadium.cpp, cdecl).
pub(crate) unsafe extern "C" fn stadium_compare_venues_by_capacity(a: u32, b: u32) -> i32 {
    let ea = Stadium(read_usize(a + stadium_venue::STADIUM));
    if ea.is_null() {
        return 0;
    }
    let eb = Stadium(read_usize(b + stadium_venue::STADIUM));
    if eb.is_null() {
        return 0;
    }
    eb.capacity().wrapping_sub(ea.capacity())
}

/// Rule: loading a saved game reads back the stadium bookings (the dates each venue is taken) and the venue list, and
/// (from data version 0x3e029 on) the stashed venue id.
///
/// `Stadium::load_from_temp_file()`. Without CM3_TEMP\Stadium.tmp (a new game): 0. Otherwise, with fread
/// (`exe::crt_fread`, cdecl): the booking capacity (+8, 4 bytes; short: the error box at line 0xf2) and count (+4; the
/// box at line 0xf9); with a capacity, the booking array +0 made (`exe::crt_malloc`(12 × capacity); out of memory: the
/// box at line 0x105) and, with a count, that many 12-byte bookings read into it (the box at line 0x113); the venue
/// capacity (+0x14; the box at line 0x11d), count (+0x10; the box at line 0x124) and flag (+0x18, 1 byte; the box at
/// line 0x12b); with a capacity, the venue array +0xc made (16 × capacity; the box at line 0x137) and, with a count,
/// that many 16-byte venues read into it (the box at line 0x145), each venue's stadium (+0xc) rebuilt from its id: −1
/// gives null, otherwise [`G_STADIUM_TABLE`] + 0x4e × id. With the data version (`game_data_version`) from 0x3e029 on,
/// [`G_STADIUM_STASHED_VENUE_ID`] read (4 bytes; short: the box at line 0x15c, the file left open). The file closed
/// (`exe::crt_fclose`) and 1; on the other boxes the file is closed and it returns 0. (The old arrays are not freed
/// before the new ones, as the original.)
/// Original: `Stadium::load_from_temp_file` (0x85ba40, stadium.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn stadium_load_from_temp_file(this: u32) -> u32 {
    let f = temp_file_open_for_read(0xa835e0);
    if f == 0 {
        covered!("cqx_13 stadium without the file");
        return 0;
    }
    let fail = |line: u32| -> u32 {
        show_error_at(0xa835b0, line);
        exe::crt_fclose(f);
        0
    };
    if exe::crt_fread(this + 8, 4, 1, f) != 1 {
        return fail(0xf2);
    }
    if exe::crt_fread(this + 4, 4, 1, f) != 1 {
        return fail(0xf9);
    }
    if read_u32(this + 8) != 0 {
        let b = exe::crt_malloc(read_u32(this + 8).wrapping_mul(12));
        write_usize(this, b);
        if b == 0 {
            return fail(0x105);
        }
    }
    if read_u32(this + 4) != 0 && exe::crt_fread(read_usize(this), 0xc, read_u32(this + 4), f) != read_u32(this + 4) {
        return fail(0x113);
    }
    if exe::crt_fread(this + stadium_obj::VENUE_CAPACITY, 4, 1, f) != 1 {
        return fail(0x11d);
    }
    if exe::crt_fread(this + stadium_obj::VENUE_COUNT, 4, 1, f) != 1 {
        return fail(0x124);
    }
    if exe::crt_fread(this + stadium_obj::VENUE_SORT, 1, 1, f) != 1 {
        return fail(0x12b);
    }
    if read_u32(this + stadium_obj::VENUE_CAPACITY) != 0 {
        let v = exe::crt_malloc(read_u32(this + stadium_obj::VENUE_CAPACITY) << 4);
        write_usize(this + stadium_obj::VENUES, v);
        if v == 0 {
            return fail(0x137);
        }
    }
    if read_u32(this + stadium_obj::VENUE_COUNT) != 0 {
        if exe::crt_fread(read_usize(this + stadium_obj::VENUES), 0x10, read_u32(this + stadium_obj::VENUE_COUNT), f) != read_u32(this + stadium_obj::VENUE_COUNT) {
            return fail(0x145);
        }
        covered!("cqx_13 stadium venues read");
        let mut i = 0i32;
        while i < read_i32(this + stadium_obj::VENUE_COUNT) {
            let p = read_usize(this + 0xc) + 0x10 * i as u32 + 0xc;
            let id = read_i32(p);
            write_usize(p, if id == -1 { 0 } else { read_usize(G_STADIUM_TABLE).wrapping_add((id as u32).wrapping_mul(0x4e)) }); // cqx13: the venue's stadium
            i += 1;
        }
    }
    if game_data_version() >= 0x3e029 && exe::crt_fread(G_STADIUM_STASHED_VENUE_ID, 4, 1, f) != 1 {
        show_error_at(0xa835b0, 0x15c);
        return 0;
    }
    exe::crt_fclose(f);
    1
}

/// Comparer for `stadium_load_from_temp_file`, side by side over the same object: the original first, then the copy,
/// which reads the same file again into new arrays; the counts, capacities and flag (+4..+0x19 without the venue
/// pointer), the bookings, the venues and the stashed venue id must be equal, and the return; the copy's arrays are
/// freed and the original's put back.
pub(crate) unsafe extern "thiscall" fn compare_stadium_load_from_temp_file(this: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_STADIUM_LOAD_FROM_TEMP_FILE as u32)(this);
    let read = |this: u32| -> Vec<u8> {
        let mut v: Vec<u8> = (4..0xcu32).chain(0x10..0x19).map(|k| read_u8(this + k)).collect();
        let (b, n) = (read_usize(this), read_i32(this + 4).clamp(0, 0x10000) as u32);
        if b != 0 {
            v.extend((0..12 * n).map(|k| read_u8(b + k)));
        }
        let (s, m) = (read_usize(this + stadium_obj::VENUES), read_i32(this + stadium_obj::VENUE_COUNT).clamp(0, 0x10000) as u32);
        if s != 0 {
            v.extend((0..16 * m).map(|k| read_u8(s + k)));
        }
        v.extend_from_slice(&read_u32(G_STADIUM_STASHED_VENUE_ID).to_le_bytes());
        v
    };
    let original = read(this);
    let (b, s) = (read_usize(this), read_usize(this + stadium_obj::VENUES));
    let c = stadium_load_from_temp_file(this);
    let copy = read(this);
    for (o, mine) in [(0u32, b), (0xc, s)] {
        let p = read_usize(this + o);
        if p != mine && p != 0 {
            exe::crt_free(p);
        }
        write_usize(this + o, mine);
    }
    SCOREBOARD.record(r == c && copy == original, || format!("stadium_load_from_temp_file({:#x}): original {} copy {}, bytes equal {}", this, r, c, copy == original));
    r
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
pub(crate) unsafe extern "thiscall" fn stadium_save_to_temp_file(this: u32) {
    const STADIUM_CPP: u32 = 0xa835b0; // "...\comp\stadium.cpp"
    let f = open_temp_file_for_write(0xa835e0); // "Stadium.tmp"
    if f == 0 {
        show_error_at(STADIUM_CPP, 0x179);
        return;
    }
    let one = |at: u32, size: u32, row: u32| -> bool {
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
        let venue = |k: i32| read_usize(this + stadium_obj::VENUES) + 0x10 * k as u32 + stadium_venue::STADIUM;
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
            write_usize(venue(k), if id != -1 { stadium_by_id(id as u32) } else { 0 });
            k += 1;
        }
    }
    if !one(G_STADIUM_STASHED_VENUE_ID, 4, 0x1d1) {
        return;
    }
    exe::crt_fclose(f);
}

/// Comparer for `stadium_save_to_temp_file`: it writes the temporary file (it cannot run twice), so only the original
/// runs; then the plan: the venues' stadiums are back as they were.
pub(crate) unsafe extern "thiscall" fn compare_stadium_save_to_temp_file(this: u32) {
    let venues = read_usize(this + stadium_obj::VENUES);
    let n = if venues == 0 { 0 } else { read_i32(this + stadium_obj::VENUE_COUNT).max(0) as u32 };
    let before: Vec<u32> = (0..n).map(|k| read_usize(venues + 0x10 * k + stadium_venue::STADIUM)).collect();
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_STADIUM_SAVE_TO_TEMP_FILE as u32)(this);
    let after: Vec<u32> = (0..n).map(|k| read_usize(venues + 0x10 * k + stadium_venue::STADIUM)).collect();
    SCOREBOARD.record(before == after, || format!("stadium_save_to_temp_file({:#x}): the venues changed", this));
}

/// Destroys the stadium object: the booking list (`stadium_obj::BOOKINGS`) and the neutral venue list
/// (`stadium_obj::VENUES`) freed, each only when there is one, both left as they are.
/// Original: `Stadium::~Stadium` (0x85b7f0, stadium.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_stadium(this: u32) {
    for list in [read_usize(this + stadium_obj::BOOKINGS), read_usize(this + stadium_obj::VENUES)] {
        if list != 0 {
            exe::crt_free(list);
        }
    }
}

pub(crate) unsafe extern "thiscall" fn compare_drop_stadium(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_DROP_STADIUM as u32)(this)
}

/// qsort order of the 16-byte neutral venues by nation id (+0, the dword difference), then by stadium capacity, the
/// largest first (`stadium_compare_venues_by_capacity`). The order `build_venue_list` leaves (`stadium_obj::VENUE_SORT` 1) and that
/// `find_available_venue` sorts back to before looking in a nation.
/// Original: `stadium_compare_venues_by_nation` (0x85e2f0, stadium.cpp, cdecl).
pub(crate) unsafe extern "C" fn stadium_compare_venues_by_nation(a: u32, b: u32) -> i32 {
    let nation = read_u32(a).wrapping_sub(read_u32(b)) as i32; // the venue's nation id
    if nation != 0 {
        return nation;
    }
    covered!("cx15_4 venues of one nation by capacity");
    stadium_compare_venues_by_capacity(a, b)
}

/// qsort order of the 16-byte neutral venues by continent id (+4, the dword difference), then by stadium capacity, the
/// largest first (`stadium_compare_venues_by_capacity`). `find_available_venue` sorts the list this way (`stadium_obj::VENUE_SORT` 2)
/// before looking in a continent.
/// Original: `stadium_compare_venues_by_continent` (0x85e320, stadium.cpp, cdecl).
pub(crate) unsafe extern "C" fn stadium_compare_venues_by_continent(a: u32, b: u32) -> i32 {
    let continent = read_u32(a + 4).wrapping_sub(read_u32(b + 4)) as i32; // the venue's continent id
    if continent != 0 {
        return continent;
    }
    covered!("cx15_4 venues of one continent by capacity");
    stadium_compare_venues_by_capacity(a, b)
}

/// Comparers of the two orders: both run on the same pair and the results must be equal.
pub(crate) unsafe extern "C" fn compare_stadium_compare_venues_by_nation(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_STADIUM_COMPARE_VENUES_BY_NATION as u32)(a, b);
    let n = stadium_compare_venues_by_nation(a, b);
    SCOREBOARD.record(r == n, || format!("stadium_compare_venues_by_nation({:#x}, {:#x}) original={} rust={}", a, b, r, n));
    r
}

pub(crate) unsafe extern "C" fn compare_stadium_compare_venues_by_continent(a: u32, b: u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32) -> i32>(IDX_STADIUM_COMPARE_VENUES_BY_CONTINENT as u32)(a, b);
    let n = stadium_compare_venues_by_continent(a, b);
    SCOREBOARD.record(r == n, || format!("stadium_compare_venues_by_continent({:#x}, {:#x}) original={} rust={}", a, b, r, n));
    r
}

/// Builds the stadium object (bookings and neutral venues), for a new game or from Stadium.tmp.
///
/// - The CD check (`find_game_cd`, the no-CD patch read at 0x85b6b0 and 0x85b6f4).
/// - The bookings, their count and capacity and the venues, their count and capacity (`stadium_obj`) 0
/// (`stadium_obj::VENUE_SORT` is not touched).
/// - When `stadium_load_from_temp_file` reads the temporary file, nothing else.
/// - Otherwise the national teams lose their ground: from the last club of `G_CLUB_TABLE` down to the first of the
/// national team rows (`G_CLUB_COUNT` − `G_NATION_COUNT`, both read again at each step), each one that is a national
/// team (`exe::club_is_national_team`) gets no stadium (`set_stadium`); then the neutral venues list
/// (`build_venue_list`).
///
/// Returns this.
/// Original: `Stadium::Stadium` (0x85b670, stadium.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn new_stadium_manager(this: u32) -> u32 {
    find_game_cd(0x85b6b0, 0x85b6f4);
    for field in [stadium_obj::BOOKINGS, stadium_obj::BOOKING_COUNT, stadium_obj::BOOKING_CAPACITY,
                  stadium_obj::VENUES, stadium_obj::VENUE_COUNT, stadium_obj::VENUE_CAPACITY] {
        write_u32(this + field, 0);
    }
    if stadium_load_from_temp_file(this) != 0 {
        covered!("sbI_3 stadiums from the temporary file");
        return this;
    }
    covered!("sbI_3 new stadium object");
    let mut i = read_i32(G_CLUB_COUNT) - 1;
    while i >= read_i32(G_CLUB_COUNT) - read_i32(G_NATION_COUNT) {
        let club = club_at(i as i32);
        if exe::club_is_national_team(club) != 0 {
            club.set_stadium(Stadium(0)); // sbI_3: a national team without a ground
        }
        i -= 1;
    }
    build_venue_list(this);
    this
}

/// Comparer for `new_stadium_manager`: only the original runs (it waits for the CD, reads the temporary file and
/// allocates the venues); the bookings must be within their capacity and the venues there.
pub(crate) unsafe extern "thiscall" fn compare_new_stadium_manager(this: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_NEW_STADIUM_MANAGER as u32)(this);
    let (bookings, capacity) = (read_i32(this + stadium_obj::BOOKING_COUNT), read_i32(this + stadium_obj::BOOKING_CAPACITY));
    let (venues, count) = (read_usize(this + stadium_obj::VENUES), read_i32(this + stadium_obj::VENUE_COUNT));
    SCOREBOARD.record(r == this && bookings <= capacity && venues != 0 && count > 0,
        || format!("new_stadium_manager: bookings {}/{}, venues {:#x} ({})", bookings, capacity, venues, count));
    r
}
