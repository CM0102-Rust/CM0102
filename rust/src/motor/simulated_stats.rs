use super::*;

/// Writes the count (+0) and the 0x44-byte records from `[+4]` into the simulated_stats.dat item; on error the "Error"
/// box without closing the item.
///
/// `SimulatedStats::save(save)`: writes into the `simulated_stats.dat` item the count (+0, u32) and the 0x44-byte
/// records of `[+4]`. Error on open or write: the "Error" box (simulated_stats.cpp 0x209, 0x210, 0x218), without
/// closing the item. Does not check for a null container.
/// Original: `SimulatedStats::save` (0x84c680, simulated_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn simulated_stats_save(this: u32, save: u32) {
    const FONTE: u32 = 0xa8278c;
    covered!("cpx_7 save simulated stats");
    let mut z = zip_open_item(save, 0xa827c0);
    if z == 0 {
        show_error_at(FONTE, 0x209);
        return;
    }
    if zip_write(this, 4, 1, z) != 1 {
        show_error_at(FONTE, 0x210);
        return;
    }
    if zip_write(read_usize(this + 4), 0x44, read_usize(this) as u32, z) != read_usize(this) as u32 { // cpx7: os registros simulados
        show_error_at(FONTE, 0x218);
        return;
    }
    zip_close(&mut z);
}

/// Plays the day's simulated matches of the clubs outside the playable leagues. On the first call it builds the
/// static match record (its two team blocks, `match_team_block_construct`/`match_team_block_destruct`) and registers
/// its destruction (0x84c500) with `atexit`. Then it mixes the groups (`simulated_stats_mix_groups`) and plays the
/// groups whose index matches today's day of the year modulo 7 (`simulated_stats_play_group`), except in months 5
/// and 6 (`Date::get_month`). Every match is a fresh fixture (competition -2, category 2) played to the end by a new
/// match engine, then summarised into the static record and passed to the player statistics, contracts, injuries,
/// awards and appearance clauses (`SIMULATED_MATCH_RECORDERS`).
/// Defects of the original: when the match engine cannot be built (the error box, line 0x15e) or set up
/// (`init_match` 0, leaking the engine), the same pair is tried again without end; a club with 0 free players
/// can still be the second of a pair (only -1, a busy club, stops the pairing); the fixture's match statistics slot,
/// dates, referee, round and rule fields, stage, result marks, time slice, stage index and flags byte are never set:
/// the original passes what its stack holds there (the copy, what the previous match of the call left, else 0).
/// Original: `SimulatedStats::play_daily_matches` (0x84be20, simulated_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn simulated_stats_play_daily_matches(this: u32) {
    let guard = read_u8(SIMULATED_MATCH_RECORD_GUARD);
    if guard & 1 == 0 {
        write_u8(SIMULATED_MATCH_RECORD_GUARD, guard | 1);
        exe::crt_vector_constructor_iterator(SIMULATED_MATCH_RECORD + match_record::HOME_TEAM, match_record::SIDE_SIZE as u32, 2, 0x453c30u32, 0x453c10u32);
        exe::crt_atexit(0x84c500u32);
    }
    if read_i32(this) > 0 {
        simulated_stats_mix_groups(this);
    }
    let mut game = [0u8; (fixture::SIZE + 1) as usize];
    let parallel = crate::parallel::matches_on();
    let mut pairs = Vec::new();
    let mut g = 0i32;
    while g < read_i32(this) {
        let today = read_i16(G_CURRENT_DATE) as i32;
        if today % 7 == g % 7 { // sx20_1: each group plays one day in seven
            if exe::date_get_month(G_CURRENT_DATE) as i8 <= 4 || exe::date_get_month(G_CURRENT_DATE) as i8 >= 7 {
                if parallel {
                    pairs.extend(simulated_stats_pair_group(this, g as u32));
                } else {
                    simulated_stats_play_group(this, g as u32, game.as_mut_ptr() as u32);
                }
            }
        }
        g += 1;
    }
    if parallel {
        simulated_stats_play_at_once(&pairs, game.as_mut_ptr() as u32);
    }
}

/// performance (branch desempenho): the pairs of a group, as `simulated_stats_play_group` makes them, without playing.
/// The groups' pairs are all made first and then played at once (`simulated_stats_play_at_once`): a group's free
/// players do not depend on another group's matches (other clubs).
pub(crate) unsafe fn simulated_stats_pair_group(this: u32, g: u32) -> Vec<(i32, i32)> {
    let mut pairs = Vec::new();
    simulated_stats_group_pairs(this, g, &mut |home, away| {
        pairs.push((home, away));
        true
    });
    pairs
}

/// performance (branch desempenho): plays the simulated matches of the day at once. In order, each match gets its
/// fixture (as `simulated_stats_play_match`), its virtual players in a block of its own (slot `PARALLEL_SLOT_FIRST` −
/// k), its engine, its stream of draws (`crate::rng::Stream::seeded`) and its `init_match` (the lineups read shared
/// lists); then the engine runs on the threads, each with its own stream; then, in order again, the record and the recorders, the engine freed and the
/// fixture released. A match whose engine could not be set up is played again the old way (as the original retries
/// the same pair). As many at a time as there are virtual blocks.
pub(crate) unsafe fn simulated_stats_play_at_once(pairs: &[(i32, i32)], game: u32) {
    let blocks = parallel_fixture_blocks().max(1);
    for chunk in pairs.chunks(blocks as usize) {
        let mut games = vec![[0u8; (fixture::SIZE + 1) as usize]; chunk.len()];
        let mut engines = vec![0u32; chunk.len()];
        let mut streams = Vec::with_capacity(chunk.len());
        let mut ready = Vec::with_capacity(chunk.len());
        for (k, &(home, away)) in chunk.iter().enumerate() {
            let f = games[k].as_mut_ptr() as u32;
            simulated_stats_set_fixture(f, home, away);
            exe::virtual_staff_fill_fixture_squads(read_usize(G_VIRTUAL_STAFF), f, (PARALLEL_SLOT_FIRST - k as i16) as i32, 0);
            let mut engine = exe::crt_operator_new(0xf63b);
            if engine != 0 {
                engine = exe::new_cm3_match_engine(engine);
            }
            engines[k] = engine;
            let mut stream = crate::rng::Stream::seeded();
            // init_match picks the lineups, which read the game's shared lists (the fixture lists and their cursors,
            // a year switch reading and writing files): in order here, with the match's own stream
            let set_up = engine != 0 && stream.run(|| crate::timed!("sim: init_match", exe::cm3_match_engine_init_match(engine, f, 1, 0u32, 0)) != 0);
            ready.push(set_up);
            streams.push(stream);
        }
        let ok: Vec<core::sync::atomic::AtomicBool> = (0..chunk.len()).map(|_| core::sync::atomic::AtomicBool::new(false)).collect();
        let shared = (games.as_ptr() as u32, engines.as_ptr() as u32, streams.as_mut_ptr() as u32);
        crate::timed!("sim: at once (engine run)", crate::parallel::tasks(chunk.len(), crate::parallel::match_workers(), |k| {
            let (games, engines, streams) = shared;
            let f = games + ((k * ((fixture::SIZE + 1) as usize)) as u32);
            let engine = read_usize(engines + ((4 * k) as u32));
            let stream = &mut *(streams as *mut crate::rng::Stream).add(k);
            let _ = f;
            if !ready[k] {
                return;
            }
            stream.run(|| exe::cm3_match_engine_run_match_steps(engine, -1));
            ok[k].store(true, core::sync::atomic::Ordering::Relaxed);
        }));
        for (k, &(home, away)) in chunk.iter().enumerate() {
            let f = games[k].as_mut_ptr() as u32;
            let engine = engines[k];
            crate::simulation::add_draws(streams[k].draws);
            if ok[k].load(core::sync::atomic::Ordering::Relaxed) {
                covered!("sx20_1 simulated match");
                exe::match_stats_fill_match_record(read_usize(G_MATCH_STATS), engine, SIMULATED_MATCH_RECORD, 0);
                for (owner, routine) in SIMULATED_MATCH_RECORDERS { // sx20_1: the routines that take the match
                    let record: unsafe extern "thiscall" fn(u32, u32, u32) = core::mem::transmute(routine as usize);
                    record(read_usize(owner), f, SIMULATED_MATCH_RECORD);
                }
            }
            if engine != 0 {
                exe::drop_cm3_match_engine(engine);
                exe::crt_operator_delete(engine);
            }
            exe::virtual_staff_release_fixture(read_usize(G_VIRTUAL_STAFF), f);
            if !ok[k].load(core::sync::atomic::Ordering::Relaxed) {
                while !simulated_stats_play_match(game, home, away) {}
            }
        }
    }
}

/// Comparer for `simulated_stats_play_daily_matches`.
pub(crate) unsafe extern "thiscall" fn compare_simulated_stats_play_daily_matches(this: u32) {
    // simplification: plays matches and draws random numbers (cannot run twice); the copy is proven by the career
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_SIMULATED_STATS_PLAY_DAILY_MATCHES as u32)(this)
}

/// Builds the simulated statistics: first waits for the game CD (unless the interactive mode flag
/// `G_INTERACTIVE_MODE_FLAG` is set: `wait_for_game_cd`). With a saved game `save`, loads the groups from it
/// (`SimulatedStats::load`). Otherwise takes the clubs outside the played competitions that are not national teams
/// (`simulated_stats_collect_clubs`; without memory for the list, the error box, line 0x49, the fatal cleanup and
/// `exit(-1)`), the group count = ⌈count / 16⌉ at +0, sorts them by reputation, shuffles them a little and deals them
/// into a new table of groups at +4 (`simulated_stats_fill_groups`). Returns `this`.
/// Defects of the original: with fewer than 16 × (16 − count % 16) clubs the short groups ask for more clubs than
/// there are (the box, then ids read past the list); the group table is not checked for null.
/// Original: `SimulatedStats::SimulatedStats` (0x84b940, simulated_stats.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn simulated_stats_simulated_stats(this: u32, save: u32) -> u32 {
    if read_u32(G_INTERACTIVE_MODE_FLAG) == 0 {
        wait_for_game_cd(SIMULATED_STATS_CD_DRIVE_TYPE_JUMP, SIMULATED_STATS_CD_FOUND_TEST);
    }
    if save != 0 {
        let load: unsafe extern "thiscall" fn(u32, u32) = core::mem::transmute(FN_SIMULATEDSTATS_LOAD as usize); // SimulatedStats::load
        load(this, save);
        return this;
    }
    let list = exe::crt_malloc(read_u32(G_CLUB_COUNT).wrapping_mul(4));
    if list == 0 {
        fatal_error_at(SIMULATED_STATS_SOURCE, 0x49);
    }
    let n = simulated_stats_collect_clubs(list);
    let rest = n % 16;
    write_i32(this, n / 16 + (rest != 0) as i32);
    covered!("sx20_2 simulated stats groups");
    simulated_stats_sort_by_reputation(list, n);
    simulated_stats_shuffle_clubs(list, n);
    write_usize(this + 4, exe::crt_malloc((read_i32(this) as u32).wrapping_mul(SIMULATED_GROUP_SIZE as u32)));
    simulated_stats_fill_groups(this, list, n, rest);
    exe::crt_free(list);
    this
}

/// Frees the group table (+4) when there is one.
/// Original: `SimulatedStats::~SimulatedStats` (0x84be10, simulated_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn simulated_stats_destructor(this: u32) {
    if read_usize(this + 4) != 0 {
        exe::crt_free(read_usize(this + 4));
    }
}

/// Comparer for `simulated_stats_simulated_stats`.
pub(crate) unsafe extern "thiscall" fn compare_simulated_stats_simulated_stats(this: u32, save: u32) -> u32 {
    // simplification: allocates and draws random numbers (cannot run twice); the copy is proven by the career
    original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_SIMULATED_STATS_SIMULATED_STATS as u32)(this, save)
}

/// Comparer for `simulated_stats_destructor`.
pub(crate) unsafe extern "thiscall" fn compare_simulated_stats_destructor(this: u32) {
    // simplification: frees memory (cannot run twice)
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_SIMULATED_STATS_DESTRUCTOR as u32)(this)
}

/// Mixes the groups: as many times as there are groups, a random group and one near it (`simulated_nearby_index`)
/// swap a random club each.
pub(crate) unsafe fn simulated_stats_mix_groups(this: u32) {
    let groups = || read_i32(this);
    let mut i = 0;
    while i < groups() {
        let a = exe::utils_random(groups());
        let b = simulated_nearby_index(a, groups);
        let ka = exe::utils_random(read_i32(simulated_group(this, a as u32)));
        let kb = exe::utils_random(read_i32(simulated_group(this, b as u32)));
        let (sa, sb) = (simulated_group_slot(this, a as u32, ka as u32), simulated_group_slot(this, b as u32, kb as u32));
        let club = read_u32(sa);
        write_u32(sa, read_u32(sb));
        write_u32(sb, club);
        i += 1;
    }
}

/// Plays one group's matches today: each club's free players (`simulated_stats_free_players`), the clubs sorted by
/// them (most first), the clubs with free players shuffled among themselves (count² random swaps, when more than two),
/// then the clubs paired in order (first with second, third with fourth...) while the first of the pair has free
/// players and the second is not busy.
pub(crate) unsafe fn simulated_stats_play_group(this: u32, g: u32, game: u32) {
    simulated_stats_group_pairs(this, g, &mut |home, away| crate::timed!("sim: play match", simulated_stats_play_match(game, home, away)));
}

/// The pairing of `simulated_stats_play_group`, each pair given to `play` (true: played, the next pair).
pub(crate) unsafe fn simulated_stats_group_pairs(this: u32, g: u32, play: &mut dyn FnMut(i32, i32) -> bool) {
    let count = || read_i32(simulated_group(this, g));
    let mut clubs = [0i32; SIMULATED_GROUP_CLUBS as usize];
    let mut free = [0i8; SIMULATED_GROUP_CLUBS as usize];
    let mut with_free = 0i8;
    let mut k = 0;
    while k < count() as u32 {
        clubs[k as usize] = read_i32(simulated_group_slot(this, g, k));
        free[k as usize] = crate::timed!("sim: free players", simulated_stats_free_players(clubs[k as usize]));
        if free[k as usize] > 0 {
            with_free += 1;
        }
        k += 1;
    }
    let n = count() as u32;
    for i in 0..n.saturating_sub(1) {
        for j in i + 1..n {
            if free[i as usize] < free[j as usize] { // sx20_1: most free players first
                free.swap(i as usize, j as usize);
                clubs.swap(i as usize, j as usize);
            }
        }
    }
    let rounds = with_free as i32 * with_free as i32;
    if rounds > 0 && with_free > 2 {
        for _ in 0..rounds {
            let a = exe::utils_random(with_free as i32) as u32;
            let b = exe::utils_random(with_free as i32) as u32;
            free.swap(a as usize, b as usize);
            clubs.swap(a as usize, b as usize);
        }
    }
    let mut k = 0u32;
    while (k as i32) < count() - 1 {
        if free[k as usize] <= 0 || free[(k + 1) as usize] <= -1 { // sx20_1: a pair needs free players
            break;
        }
        if play(clubs[k as usize], clubs[(k + 1) as usize]) {
            k += 2;
        }
    }
}

/// The CD search some constructors start with: each CD drive (`GetLogicalDriveStringsA`, `GetDriveTypeA` = 5) is
/// looked at for "<root>cm0102.exe" (`file_find_first`) until one has it, with the "Insert CD" box (OK) in between, in
/// the original. Corrected (Lucas, 15/12/2026): the Rust version never asks for the CD, so every copy takes the path of
/// the portable copy (cm0102-1080), where the drive type's `jne` is a `nop` and the found test a `xor`: the first drive
/// counts and is "found". The same search as `club_history_find_cd`, for any routine's addresses (kept for the
/// comparers).
pub(crate) unsafe fn wait_for_game_cd(drive_type_jump: u32, found_test: u32) {
    let drives: unsafe extern "system" fn(u32, *mut u8) -> u32 = core::mem::transmute(read_usize(0x9670f8) as usize);
    let kind: unsafe extern "system" fn(u32) -> u32 = core::mem::transmute(read_usize(0x967100) as usize);
    let format: unsafe extern "C" fn(u32, u32, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF as usize);
    let text: unsafe extern "C" fn(u32, u32, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF as usize);
    // correction decided by Lucas on 15/12/2026: the Rust version never asks for the CD; every copy takes the portable path
    let _ = (drive_type_jump, found_test);
    let (any_drive, always_found) = (true, true);
    loop {
        // simplification: the drive list starts zeroed (as club_history_find_cd)
        let mut list = [0u8; 0x100];
        if drives(200, list.as_mut_ptr()) != 0 && list[0] != 0 {
            let mut i = 0u32;
            loop {
                let root = list.as_ptr() as u32 + i;
                if any_drive || kind(root) == 5 {
                    let (mut name, mut found) = ([0u8; 0x104], [0u8; 0x114]);
                    format(name.as_mut_ptr() as u32, 0x987e00, root, 0x63u32, 0x6du32, 0x30u32, 0x31u32, 0x30u32, 0x32u32, 0x2eu32, 0x65u32, 0x78u32, 0x65u32);
                    if exe::file_find_first(name.as_ptr() as u32, found.as_mut_ptr() as u32, 0) == 0 || always_found {
                        return;
                    }
                    exe::file_find_close(found.as_mut_ptr() as u32);
                }
                // simplification: the original steps with a signed byte (only past 32 drives would it differ)
                i += 4;
                if list[i as usize] == 0 {
                    break;
                }
            }
        }
        covered!("sx20_2 insert CD");
        let (mut title, mut message) = ([0u8; 0x100], [0u8; 0x100]);
        text(title.as_mut_ptr() as u32, 0x987df4); // "Insert CD"
        text(message.as_mut_ptr() as u32, 0x987dc4); // "Please insert the CM01/02 CD and click on OK"
        exe::gui_show_message_box(title.as_ptr() as u32, message.as_ptr() as u32, 1);
    }
}

/// Writes into `list` the ids of the clubs that play simulated matches: neither their division nor their reserve
/// division is played and they are not a national or all-star team. Returns how many.
pub(crate) unsafe fn simulated_stats_collect_clubs(list: u32) -> i32 {
    let mut n = 0i32;
    for i in 0..read_i32(G_CLUB_COUNT) {
        let club = club_at(i as i32);
        if simulated_stats_is_played(club.division()) || simulated_stats_is_played(club.reserve_division()) {
            continue;
        }
        if exe::nationalteams_is_national_or_all_star_team(read_usize(G_NATIONAL_TEAMS), club) != 0 {
            continue;
        }
        write_i32(list + 4 * n as u32, read_i32(club.addr())); // the club id (+0)
        n += 1;
    }
    n
}

/// Sorts the club ids of `list` by reputation, highest first (a pairwise exchange sort, as the original).
pub(crate) unsafe fn simulated_stats_sort_by_reputation(list: u32, n: i32) {
    for i in 0..(n - 1).max(0) as u32 {
        for j in i + 1..n as u32 {
            let (a, b) = (read_i32(list + 4 * i), read_i32(list + 4 * j));
            if club_at(a as i32).reputation() < club_at(b as i32).reputation() { // sx20_2: highest reputation first
                write_i32(list + 4 * i, b);
                write_i32(list + 4 * j, a);
            }
        }
    }
}

/// Shuffles the sorted clubs a little: n / 2 times a random club swaps with one near it (`simulated_nearby_index`).
pub(crate) unsafe fn simulated_stats_shuffle_clubs(list: u32, n: i32) {
    let swaps = n / 2; // sx20_2: how many swaps
    for _ in 0..swaps {
        let a = exe::utils_random(n);
        let b = simulated_nearby_index(a, || n);
        let club = read_i32(list + 4 * b as u32);
        write_i32(list + 4 * b as u32, read_i32(list + 4 * a as u32));
        write_i32(list + 4 * a as u32, club);
    }
}

/// Deals the clubs of `list` in order into the groups: 16 each, except that, when the club count is not a multiple
/// of 16 (`rest` = count % 16), the first 16 − `rest` groups take 15. Out of clubs the last group ends (the original's error
/// box, line 0x95, and what it read past the list are gone).
pub(crate) unsafe fn simulated_stats_fill_groups(this: u32, list: u32, n: i32, rest: i32) {
    let mut next = 0i32;
    for g in 0..read_i32(this) {
        let group = simulated_group(this, g as u32);
        write_i32(group, 0);
        for slot in 0..SIMULATED_GROUP_CLUBS as i32 {
            if next == n {
                // fix (0x84bb50): a small world has fewer clubs outside its leagues than the short groups ask for; the original showed
                // its box and read ids past the list. The last group has the ones there are, never none
                fixed!("simulated groups", "{} clubs in {} groups", n, read_i32(this));
                break;
            }
            let count = read_i32(group);
            write_i32(group + 4 + 4 * count as u32, read_i32(list.wrapping_add((next as u32).wrapping_mul(4))));
            write_i32(group, count + 1);
            next += 1;
            if rest != 0 && g < 16 - rest && slot == 14 { // sx20_2: the short groups take 15
                break;
            }
        }
    }
}

/// The address of group `g` of a SimulatedStats object.
pub(crate) unsafe fn simulated_group(this: u32, g: u32) -> u32 {
    read_usize(this + 4) + g * SIMULATED_GROUP_SIZE
}

/// The address of club slot `k` of group `g`.
pub(crate) unsafe fn simulated_group_slot(this: u32, g: u32, k: u32) -> u32 {
    simulated_group(this, g) + 4 + k * 4
}

/// A random index near `index` among `count`: `index` minus random(count / 150) plus random(count / 150), drawn again
/// until it falls from 0 to `count` less one (the same draw the constructor's shuffle uses).
pub(crate) unsafe fn simulated_nearby_index(index: i32, count: impl Fn() -> i32) -> i32 {
    loop {
        let back = exe::utils_random(count() / 150);
        let near = index.wrapping_sub(back).wrapping_add(exe::utils_random(count() / 150));
        if near >= 0 && near < count() {
            return near;
        }
    }
}

/// How many players of `club_id` could play a simulated match today: -1 when the club has a fixture from two days
/// ago to three days ahead (`exe::fixture_manager_find_fixtures` with competition -2) or no nation; otherwise each of
/// the 50 squad slots with a player sheet that is not out injured (injury status 2) and not away on international
/// duty today.
pub(crate) unsafe fn simulated_stats_free_players(club_id: i32) -> i8 {
    let mut before = [0u8; 8];
    let mut after = [0u8; 8];
    let from = exe::date_sub_days(G_CURRENT_DATE, before.as_mut_ptr() as u32, 2);
    let to = exe::date_add_days(G_CURRENT_DATE, after.as_mut_ptr() as u32, 3); // sx20_1: three days ahead
    let busy = exe::fixture_manager_find_fixtures(read_usize(G_FIXTURE_MANAGER), read_u32(from), read_u32(from + 2), read_u32(to),
        read_u32(to + 2), club_id as u32, 0u32, u32::MAX, 0xffff_fffe, u32::MAX);
    let club = club_at(club_id as i32);
    if busy != 0 || club.nation().is_null() {
        return -1;
    }
    let mut free = 0i8;
    for k in 0..50 {
        let person = Staff(club.squad(k));
        if person.is_null() || person.player().is_null() {
            continue;
        }
        if exe::injury_get_player_injury_status(read_usize(G_INJURY), person) == 2 { // sx20_1: out injured
            continue;
        }
        if exe::nationalteams_get_international_duty_club(read_usize(G_NATIONAL_TEAMS), person, G_CURRENT_DATE, club, 0, 0) == 0 {
            free += 1;
        }
    }
    free
}

/// Plays one simulated match between the clubs `home` and `away` in the fixture `game` (kept by the caller, as the
/// original's stack slot): competition -2, no stadium, category 2, both side marks 1, score 0-0 and no half-time,
/// extra time, shoot-out or aggregate. Returns false when the match engine could not be built (the error box) or
/// set up; the original then retries the same pair.
pub(crate) unsafe fn simulated_stats_play_match(game: u32, home: i32, away: i32) -> bool {
    simulated_stats_set_fixture(game, home, away);
    exe::virtual_staff_fill_fixture_squads(read_usize(G_VIRTUAL_STAFF), game, -2, 0);
    let mut engine = exe::crt_operator_new(0xf63b);
    if engine != 0 {
        engine = exe::new_cm3_match_engine(engine);
    }
    if engine == 0 {
        show_error_at(0xa8278c, 0x15e);
        return false;
    }
    if crate::timed!("sim: init_match", exe::cm3_match_engine_init_match(engine, game, 1, 0u32, 0)) == 0 {
        return false;
    }
    covered!("sx20_1 simulated match");
    crate::timed!("sim: engine run", exe::cm3_match_engine_run_match_steps(engine, -1));
    exe::match_stats_fill_match_record(read_usize(G_MATCH_STATS), engine, SIMULATED_MATCH_RECORD, 0);
    for (owner, routine) in SIMULATED_MATCH_RECORDERS { // sx20_1: the routines that take the match
        let record: unsafe extern "thiscall" fn(u32, u32, u32) = core::mem::transmute(routine as usize);
        record(read_usize(owner), game, SIMULATED_MATCH_RECORD);
    }
    exe::drop_cm3_match_engine(engine);
    exe::crt_operator_delete(engine);
    exe::virtual_staff_release_fixture(read_usize(G_VIRTUAL_STAFF), game);
    true
}

/// The fixture of a simulated match between the clubs `home` and `away`: competition -2, no stadium, category 2, both
/// side marks 1, score 0-0 and no half-time, extra time, shoot-out or aggregate.
pub(crate) unsafe fn simulated_stats_set_fixture(game: u32, home: i32, away: i32) {
    write_i32(game + fixture::HOME_CLUB_ID, home);
    write_u8(game + fixture::SQUAD_RULES, 0);
    write_i32(game + fixture::AWAY_CLUB_ID, away);
    write_usize(game + fixture::HOME_CLUB, club_at(home as i32).addr());
    write_usize(game + fixture::AWAY_CLUB, club_at(away as i32).addr());
    write_i32(game + fixture::COMP_ID, -2);
    write_usize(game + fixture::COMPETITION, 0);
    write_u8(game + fixture::HOME_SIDE_MARK, 1);
    write_u8(game + fixture::AWAY_SIDE_MARK, 1);
    write_usize(game + fixture::STADIUM, 0);
    write_i32(game + fixture::STADIUM_ID, -1);
    write_u8(game + fixture::NEUTRAL_VENUE, 0);
    write_u8(game + fixture::CATEGORY, 2); // sx20_1: the category of a simulated match
    write_u8(game + fixture::HOME_GOALS, 0);
    write_u8(game + fixture::AWAY_GOALS, 0);
    for o in fixture::HOME_GOALS_HALF_TIME..=fixture::AWAY_AGGREGATE {
        write_u8(game + o, 0xff);
    }
}

/// Whether a club's division or reserve division is a competition the game plays (its object in
/// `G_COMP_OBJECT_TABLE`).
pub(crate) unsafe fn simulated_stats_is_played(division: Competition) -> bool {
    !division.is_null() && read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add((read_i32(division.addr()) as u32).wrapping_mul(4))) != 0
}

/// A SimulatedStats group (`SIMULATED_GROUP_SIZE` bytes): +0 the club count, +4 up to `SIMULATED_GROUP_CLUBS` club ids.
/// The SimulatedStats object holds the group count at +0 and the group table at +4.
pub(crate) const SIMULATED_GROUP_SIZE: u32 = 0x44;

/// The static match record the simulated matches are summarised into (built on the first call, with its two team
/// blocks from `match_record::HOME_TEAM`), and its guard byte (bit 0: built).
pub(crate) const SIMULATED_MATCH_RECORD: u32 = 0xdd7168;

pub(crate) const SIMULATED_MATCH_RECORD_GUARD: u32 = 0xdd7160;

/// The routines that take a played simulated match (`this`, the fixture, the match record), in the original's order:
/// PlayerStats::record_match, CONTRACT_MANAGER::update_after_match, Injury::apply_match_effects,
/// AWARD_MANAGER::process_fixture and the appearance clauses of TRANSFER_MANAGER.
pub(crate) const SIMULATED_MATCH_RECORDERS: [(u32, u32); 5] = [
    (G_PLAYER_STATS, 0x7c0d70),
    (G_CONTRACT_MANAGER, 0x4ca6d0),
    (G_INJURY, 0x62c080),
    (G_AWARD_MANAGER, 0x4134c0),
    (G_TRANSFER_MANAGER, 0x8c39f0),
];

/// simulated_stats.cpp, the source path of the error boxes.
pub(crate) const SIMULATED_STATS_SOURCE: u32 = 0xa8278c;

/// The two bytes of the constructor's CD search that a no-CD exe patches (as `cm0102-1080`: the drive type's `jne`
/// made `nop`, the found test made `xor`).
pub(crate) const SIMULATED_STATS_CD_DRIVE_TYPE_JUMP: u32 = 0x84b9a0;

pub(crate) const SIMULATED_STATS_CD_FOUND_TEST: u32 = 0x84b9e3;

pub(crate) const SIMULATED_GROUP_CLUBS: u32 = 16;

/// Reads the groups from the saved game: nothing without a save (0); the "simulated_stats.dat" item (missing: the
/// error box, line 0x1dd, and 0), the group count at +0 (short: line 0x1e4 and 0), a new group table of count × 0x44
/// bytes at +4 read in one go (short: line 0x1ef and 0); closes the item and returns 1. The item stays open after an
/// error.
/// Original: `SimulatedStats::load` (0x84c510, simulated_stats.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn simulated_stats_load(this: u32, save: u32) -> u32 {
    if save == 0 {
        return 0;
    }
    let mut z = exe::zopen(save, 0xa827c0, 0, 0x16, 4); // "simulated_stats.dat"
    if z == 0 {
        show_error_at(SIMULATED_STATS_SOURCE, 0x1dd);
        return 0;
    }
    if exe::zread(this, 4, 1, z) != 1 {
        show_error_at(SIMULATED_STATS_SOURCE, 0x1e4);
        return 0;
    }
    covered!("sx20_7 load simulated stats");
    write_usize(this + 4, exe::crt_malloc(read_u32(this).wrapping_mul(SIMULATED_GROUP_SIZE as u32)));
    if exe::zread(read_usize(this + 4), SIMULATED_GROUP_SIZE as u32, read_u32(this), z) != read_u32(this) { // sx20_7: every group read
        show_error_at(SIMULATED_STATS_SOURCE, 0x1ef);
        return 0;
    }
    exe::zclose(&mut z);
    simulated_stats_drop_strangers(this);
    1
}

/// fix (0x84bb50): a small world saved before `simulated_stats_fill_groups` ended at its last club has ids of no club in its groups,
/// where the game stopped when they were to play: they leave, and so does a group left with nobody.
unsafe fn simulated_stats_drop_strangers(this: u32) {
    let (mut kept, mut gone) = (0u32, 0);
    for g in 0..read_i32(this).max(0) as u32 {
        let from = simulated_group(this, g);
        let count = (read_i32(from).max(0) as u32).min(SIMULATED_GROUP_CLUBS);
        let clubs: Vec<i32> = (0..count).map(|k| read_i32(from + 4 + 4 * k)).filter(|c| (0..read_i32(G_CLUB_COUNT)).contains(c)).collect();
        gone += count - (clubs.len() as u32);
        if clubs.is_empty() {
            continue;
        }
        let to = simulated_group(this, kept);
        write_i32(to, clubs.len() as i32);
        clubs.iter().enumerate().for_each(|(k, c)| write_i32(to + 4 + ((4 * k) as u32), *c));
        kept += 1;
    }
    if gone > 0 {
        fixed!("simulated groups", "{} ids of no club left the groups of the saved game", gone);
        write_i32(this, kept as i32);
    }
}

/// Comparer for `simulated_stats_load`.
pub(crate) unsafe extern "thiscall" fn compare_simulated_stats_load(this: u32, save: u32) -> u32 {
    // simplification: reads the save item and allocates (cannot run twice); the copy is proven by loading the save
    original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_SIMULATED_STATS_LOAD as u32)(this, save)
}

/// Builds the sound player: no buffers, not ok; creates the DirectSound device (`DirectSoundCreate`) and sets the
/// normal cooperative level with the game window; on any failure the device is released and cleared, otherwise the
/// ok flag is set. Returns the player.
/// Original: `SoundPlayer::SoundPlayer` (0x84ca80, simulated_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn sound_player_sound_player(this: u32) -> u32 {
    write_u32(this + SOUND_OK, 0);
    core::ptr::write_bytes(this as *mut u8, 0, (4 * SOUND_SLOTS as u32) as usize);
    let create: unsafe extern "system" fn(u32, u32, u32) -> i32 = core::mem::transmute(DIRECT_SOUND_CREATE as usize);
    if create(0, this + SOUND_DEVICE, 0) != 0 {
        write_usize(this + SOUND_DEVICE, 0);
        return this;
    }
    let device = read_usize(this + SOUND_DEVICE);
    let level: unsafe extern "system" fn(u32, u32, u32) -> i32 = core::mem::transmute((com_method(device, DS_SET_COOPERATIVE_LEVEL)) as usize);
    if level(device, read_usize(G_GAME_WINDOW), 1) != 0 { // sx20_14: DSSCL_NORMAL
        if read_usize(this + SOUND_DEVICE) != 0 {
            com_call0(read_usize(this + SOUND_DEVICE), COM_RELEASE);
        }
        write_usize(this + SOUND_DEVICE, 0);
        return this;
    }
    write_u32(this + SOUND_OK, 1);
    this
}

/// Releases the DirectSound device and clears it.
/// Original: `SoundPlayer::~SoundPlayer` (0x84caf0, simulated_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn sound_player_destructor(this: u32) {
    if read_usize(this + SOUND_DEVICE) != 0 {
        com_call0(read_usize(this + SOUND_DEVICE), COM_RELEASE);
    }
    write_usize(this + SOUND_DEVICE, 0);
}

/// Stops, rewinds and releases every one of the ten buffers (with a device).
/// Original: `SoundPlayer::stop_all` (0x84cb10, simulated_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn sound_player_stop_all(this: u32) {
    if read_usize(this + SOUND_DEVICE) == 0 {
        return;
    }
    for slot in 0..SOUND_SLOTS {
        sound_release_slot(this, slot);
    }
}

/// Stops, rewinds and releases the buffer in `slot` (0 to 9).
/// Original: `SoundPlayer::stop_slot` (0x84cb70, simulated_stats.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn sound_player_stop_slot(this: u32, slot: i8) {
    sound_release_slot(this, slot);
}

/// A volume in hundredths of a decibel; no sound at all for the tests (`CM_SILENT=1`).
fn sound_volume(v: i32) -> u32 {
    (if crate::win::ambiente("CM_SILENT") { -10000 } else { v }) as u32
}

/// Plays a WAV file in the first empty slot: nothing (0xff) without a device, a path or an empty slot, or with a pan
/// kind other than 0 (left, -5000), 1 (right, 5000) or 2 (centre, 0); the file loaded into the slot
/// (`SoundPlayer::load_wav`; failing, 0xff), then the pan, the volume 10000 and play, looping when `looped`. Returns
/// the slot.
/// Defect of the original: the volume 10000 is outside DirectSound's range (-10000 to 0), so the call fails and the
/// buffer keeps its full volume.
/// Original: `SoundPlayer::play_file` (0x84cbc0, simulated_stats.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn sound_player_play_file(this: u32, pan_kind: i8, path: u32, looped: u32) -> u8 {
    if read_usize(this + SOUND_DEVICE) == 0 || path == 0 {
        return 0xff;
    }
    let Some(slot) = (0..SOUND_SLOTS).find(|&k| read_usize(this + 4 * k as u32) == 0) else {
        return 0xff;
    };
    let pan: i32 = match pan_kind {
        0 => -5000,
        1 => 5000, // sx20_14: the right pan
        2 => 0,
        _ => return 0xff,
    };
    let load: unsafe extern "thiscall" fn(u32, i8, u32) -> u32 = core::mem::transmute(FN_SOUNDPLAYER_LOAD_WAV as usize); // SoundPlayer::load_wav
    if load(this, slot, path) == 0 {
        return 0xff;
    }
    let buffer = read_usize(this + 4 * slot as u32);
    if buffer != 0 {
        com_call1(buffer, DSB_SET_PAN, pan as u32);
        com_call1(buffer, DSB_SET_VOLUME, sound_volume(10000));
        let play: unsafe extern "system" fn(u32, u32, u32, u32) -> i32 = core::mem::transmute((com_method(buffer, DSB_PLAY)) as usize);
        play(buffer, 0, 0, (looped != 0) as u32);
    }
    slot as u8
}

/// Whether the buffer in `slot` reports a playing or looping status (0 without a device, a valid slot or a buffer).
/// Original: `SoundPlayer::is_slot_playing` (0x84cc80, simulated_stats.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn sound_player_is_slot_playing(this: u32, slot: i8) -> u32 {
    match sound_slot(this, slot) {
        Some(at) if read_usize(at) != 0 => sound_buffer_busy(read_usize(at)) as u32,
        _ => 0,
    }
}

/// Sets the volume of `slot` from a percentage 0 to 100: (percent − 100) × 100 hundredths of a decibel.
/// Original: `SoundPlayer::set_slot_volume` (0x84ccc0, simulated_stats.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn sound_player_set_slot_volume(this: u32, slot: i8, percent: i32) {
    if let Some(at) = sound_slot(this, slot) {
        if (0..=100).contains(&percent) && read_usize(at) != 0 {
            com_call1(read_usize(at), DSB_SET_VOLUME, sound_volume((percent - 100) * 100)); // sx20_14: the volume scale
        }
    }
}

/// Reads a WAV file into a new static sound buffer in `slot`: nothing (0) without a device or a file; a header
/// without "RIFF", "WAVE" and "fmt" closes the file and gives 0. The buffer format comes from the 44-byte header (the
/// format tag, 1 or 2 channels, the sample rate, the average bytes as block align × rate, the block align, the bits per
/// sample) and its size is the data size (+0x28), with flags 0xe2; the buffer is created, locked, filled from the file
/// and unlocked (any failure clears the slot, closes the file and gives 0). Returns 1.
/// Defects of the original: a buffer whose lock or unlock fails is dropped from the slot without being released; a
/// header with extra chunks before "data" is read wrongly (the header is assumed to be the canonical 44 bytes).
/// Original: `SoundPlayer::load_wav` (0x84cd10, simulated_stats.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn sound_player_load_wav(this: u32, slot: i8, path: u32) -> u32 {
    let device = read_usize(this + SOUND_DEVICE);
    if device == 0 {
        return 0;
    }
    let file = exe::crt_fopen(path, 0x98f928); // "rb"
    if file == 0 {
        return 0;
    }
    let mut header = [0u8; 0x2c];
    exe::crt_fread(header.as_mut_ptr() as u32, 0x2c, 1, file);
    if &header[0..4] != b"RIFF" || &header[8..12] != b"WAVE" || &header[12..15] != b"fmt" {
        exe::crt_fclose(file);
        return 0;
    }
    let word = |o: u32| u16::from_le_bytes([header[o as usize], header[(o + 1) as usize]]);
    let dword = |o: u32| u32::from_le_bytes([header[o as usize], header[(o + 1) as usize], header[(o + 2) as usize], header[(o + 3) as usize]]);
    let mut format = [0u8; 0x12];
    format[0..2].copy_from_slice(&word(0x14).to_le_bytes());
    format[2..4].copy_from_slice(&(if word(0x16) > 1 { 2u16 } else { 1 }).to_le_bytes());
    format[4..8].copy_from_slice(&dword(0x18).to_le_bytes());
    format[8..12].copy_from_slice(&(word(0x20) as u32).wrapping_mul(dword(0x18)).to_le_bytes());
    format[0xc..0xe].copy_from_slice(&word(0x20).to_le_bytes()); // (with 1 for a sound of 16 bits, as here until 26/12/2026, no buffer is made)
    format[0xe..0x10].copy_from_slice(&word(0x22).to_le_bytes());
    let size = dword(0x28);
    let mut desc = [0u32; 5];
    desc[0] = 0x14;
    desc[1] = 0xe2;
    desc[2] = size;
    desc[4] = format.as_ptr() as u32;
    let at = this.wrapping_add((slot as i32 * 4) as u32);
    let create: unsafe extern "system" fn(u32, u32, u32, u32) -> i32 = core::mem::transmute((com_method(device, DS_CREATE_SOUND_BUFFER)) as usize);
    if create(device, desc.as_ptr() as u32, at, 0) != 0 {
        write_usize(at, 0);
        exe::crt_fclose(file);
        return 0;
    }
    let buffer = read_usize(at);
    let (mut data, mut bytes) = (0u32, size);
    let lock: unsafe extern "system" fn(u32, u32, u32, *mut u32, *mut u32, u32, u32, u32) -> i32 = core::mem::transmute((com_method(buffer, DSB_LOCK)) as usize);
    if lock(buffer, 0, size, &mut data, &mut bytes, 0, 0, 0) != 0 {
        write_usize(at, 0);
        exe::crt_fclose(file);
        return 0;
    }
    exe::crt_fread(data, 1, bytes, file);
    exe::crt_fclose(file);
    let buffer = read_usize(at);
    let unlock: unsafe extern "system" fn(u32, u32, u32, u32, u32) -> i32 = core::mem::transmute((com_method(buffer, DSB_UNLOCK)) as usize);
    if unlock(buffer, data, bytes, 0, 0) != 0 {
        write_usize(at, 0);
        return 0;
    }
    covered!("sx20_14 wav loaded");
    1
}

/// The first of the ten slots whose buffer exists and neither plays nor loops; 0xff when none, 0 without a device.
/// Original: `SoundPlayer::find_free_slot` (0x84cf00, simulated_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn sound_player_find_free_slot(this: u32) -> u8 {
    if read_usize(this + SOUND_DEVICE) == 0 {
        return 0;
    }
    for slot in 0..SOUND_SLOTS {
        let buffer = read_usize(this + 4 * slot as u32);
        if buffer != 0 && !sound_buffer_busy(buffer) { // sx20_14: an idle buffer
            return slot as u8;
        }
    }
    0xff
}

/// Whether Windows lists at least one local printer (`EnumPrintersA` level 5 into a 20-byte buffer).
/// Defect of the original [inference]: a 20-byte buffer holds no printer record with its names, so with any printer
/// installed the call fails for lack of room and the answer is no.
/// Original: `printer_is_installed` (0x84c7f0, simulated_stats.cpp, cdecl).
pub(crate) unsafe extern "C" fn printer_is_installed() -> u32 {
    let enumerate: unsafe extern "system" fn(u32, u32, u32, *mut u8, u32, *mut u32, *mut u32) -> i32 = core::mem::transmute(ENUM_PRINTERS as usize);
    let (mut buffer, mut needed, mut returned) = ([0u8; 0x14], 0u32, 0u32);
    if enumerate(2, 0, 5, buffer.as_mut_ptr(), 0x14, &mut needed, &mut returned) == 0 {
        return 0;
    }
    (returned != 0) as u32
}

/// Comparer for `sound_player_sound_player`.
pub(crate) unsafe extern "thiscall" fn compare_sound_player_sound_player(this: u32) -> u32 {
    // simplification: creates the DirectSound device (cannot run twice)
    original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_SOUND_PLAYER_SOUND_PLAYER as u32)(this)
}

/// Comparer for `sound_player_destructor`.
pub(crate) unsafe extern "thiscall" fn compare_sound_player_destructor(this: u32) {
    // simplification: releases the DirectSound device (cannot run twice)
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_SOUND_PLAYER_DESTRUCTOR as u32)(this)
}

/// Comparer for `sound_player_stop_all`.
pub(crate) unsafe extern "thiscall" fn compare_sound_player_stop_all(this: u32) {
    // simplification: stops and releases sound buffers (cannot run twice)
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_SOUND_PLAYER_STOP_ALL as u32)(this)
}

/// Comparer for `sound_player_stop_slot`.
pub(crate) unsafe extern "thiscall" fn compare_sound_player_stop_slot(this: u32, slot: i8) {
    // simplification: stops and releases a sound buffer (cannot run twice)
    original_fn::<unsafe extern "thiscall" fn(u32, i8)>(IDX_SOUND_PLAYER_STOP_SLOT as u32)(this, slot)
}

/// Comparer for `sound_player_play_file`.
pub(crate) unsafe extern "thiscall" fn compare_sound_player_play_file(this: u32, pan_kind: i8, path: u32, looped: u32) -> u8 {
    // simplification: loads and plays a sound (cannot run twice)
    original_fn::<unsafe extern "thiscall" fn(u32, i8, u32, u32) -> u8>(IDX_SOUND_PLAYER_PLAY_FILE as u32)(this, pan_kind, path, looped)
}

/// Comparer for `sound_player_is_slot_playing`.
pub(crate) unsafe extern "thiscall" fn compare_sound_player_is_slot_playing(this: u32, slot: i8) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, i8) -> u32>(IDX_SOUND_PLAYER_IS_SLOT_PLAYING as u32)(this, slot);
    let n = sound_player_is_slot_playing(this, slot);
    SCOREBOARD.record(r == n, || format!("sound_player_is_slot_playing({}) original={} rust={}", slot, r, n));
    r
}

/// Comparer for `sound_player_set_slot_volume`.
pub(crate) unsafe extern "thiscall" fn compare_sound_player_set_slot_volume(this: u32, slot: i8, percent: i32) {
    // simplification: sets the volume of a playing buffer (the device keeps it; nothing to compare in the game's memory)
    original_fn::<unsafe extern "thiscall" fn(u32, i8, i32)>(IDX_SOUND_PLAYER_SET_SLOT_VOLUME as u32)(this, slot, percent)
}

/// Comparer for `sound_player_load_wav`.
pub(crate) unsafe extern "thiscall" fn compare_sound_player_load_wav(this: u32, slot: i8, path: u32) -> u32 {
    // simplification: creates a sound buffer from a file (cannot run twice)
    original_fn::<unsafe extern "thiscall" fn(u32, i8, u32) -> u32>(IDX_SOUND_PLAYER_LOAD_WAV as u32)(this, slot, path)
}

/// Comparer for `sound_player_find_free_slot`.
pub(crate) unsafe extern "thiscall" fn compare_sound_player_find_free_slot(this: u32) -> u8 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u8>(IDX_SOUND_PLAYER_FIND_FREE_SLOT as u32)(this);
    let n = sound_player_find_free_slot(this);
    SCOREBOARD.record(r == n, || format!("sound_player_find_free_slot original={} rust={}", r, n));
    r
}

/// Comparer for `printer_is_installed`.
pub(crate) unsafe extern "C" fn compare_printer_is_installed() -> u32 {
    let r = original_fn::<unsafe extern "C" fn() -> u32>(IDX_PRINTER_IS_INSTALLED as u32)();
    let n = printer_is_installed();
    SCOREBOARD.record(r == n, || format!("printer_is_installed original={} rust={}", r, n));
    r
}

/// rule: printing a list of text lines: the Windows print dialog, then the lines in Courier, as many characters across
/// the page as asked, one under the other from the printable top; a page is started when the next line would pass the
/// page's height, and a null line (not the last) starts a new page
///
/// `print_text_lines(lines, count, chars)` (the object in ecx is not read). The print dialog (PrintDlgA with a 0x42
/// byte PRINTDLGA: the owner window, `PD_RETURNDC` 0x100, from/to page 1, one copy); cancelled, nothing. StartDocA
/// (DOCINFOA of 0x14 bytes with the document name); failing, nothing more. Without `lines`, only EndDoc. The font
/// (CreateFontA: height 0, width HORZRES / `chars` as a signed word, the rest 0, "Courier"); none, EndDoc. The text
/// metrics (GetTextMetricsA); failing, or no lines, the font deleted and EndDoc. Then for each line k: the first, a
/// null line before the last, or a line whose bottom (y + tmHeight − PHYSICALOFFSETY − 1) reaches VERTRES starts a page
/// (EndPage of the open one, StartPage; failing, the font deleted and EndDoc; SelectObject of the font; y =
/// PHYSICALOFFSETY); a non-null line is written (TextOutA at x = PHYSICALOFFSETX, y, its length) and y moves down
/// tmHeight. At the end, EndPage of the open page, DeleteObject of the font and EndDoc. Defect of the original: the
/// printer DC and the dialog's hDevMode and hDevNames are never freed.
/// Original: `print_text_lines` (0x84c830, simulated_stats.cpp, stdcall (ecx unread), ret 0xc).
pub(crate) unsafe extern "stdcall" fn print_text_lines(lines: u32, count: i32, chars: u32) {
    let mut pd = [0u8; 0x42];
    let p = pd.as_mut_ptr() as u32;
    write_u32(p, 0x42);
    write_usize(p + 4, read_usize(PRINT_OWNER_WINDOW));
    write_u32(p + print_dlg::FLAGS, 0x100); // PD_RETURNDC
    write_u16(p + print_dlg::FROM_PAGE, 1);
    write_u16(p + print_dlg::TO_PAGE, 1);
    write_u16(p + print_dlg::COPIES, 1);
    let print_dlg: unsafe extern "system" fn(u32) -> i32 = core::mem::transmute(read_usize(IAT_PRINT_DLG_A) as usize);
    if print_dlg(p) == 0 {
        return;
    }
    covered!("rx13_18 print dialog accepted");
    let dc = read_usize(p + print_dlg::DC);
    let doc: [u32; 5] = [0x14, PRINT_DOC_NAME as u32, 0, 0, 0];
    let start_doc: unsafe extern "system" fn(u32, u32) -> i32 = core::mem::transmute(read_usize(IAT_START_DOC_A) as usize);
    if start_doc(dc, doc.as_ptr() as u32) <= 0 {
        return;
    }
    if lines != 0 {
        print_lines_on(dc, lines, count, chars);
    }
    let end_doc: unsafe extern "system" fn(u32) -> i32 = core::mem::transmute(read_usize(IAT_END_DOC) as usize);
    end_doc(dc);
}

/// Only the original (it prints).
pub(crate) unsafe extern "stdcall" fn compare_print_text_lines(lines: u32, count: i32, chars: u32) {
    original_fn::<unsafe extern "stdcall" fn(u32, i32, u32)>(IDX_PRINT_TEXT_LINES as u32)(lines, count, chars)
}

/// The method at `slot` of a COM object's vtable.
pub(crate) unsafe fn com_method(object: u32, slot: u32) -> u32 {
    read_usize(read_usize(object) + slot)
}

/// A COM method with one dword argument (SetCurrentPosition, SetVolume, SetPan, GetStatus with a pointer).
pub(crate) unsafe fn com_call1(object: u32, slot: u32, a: u32) -> i32 {
    let f: unsafe extern "system" fn(u32, u32) -> i32 = core::mem::transmute((com_method(object, slot)) as usize);
    f(object, a)
}

/// The buffer in sound slot `slot`, when the player has a device and the slot is 0 to 9.
pub(crate) unsafe fn sound_slot(this: u32, slot: i8) -> Option<u32> {
    if read_usize(this + SOUND_DEVICE) == 0 || !(0..SOUND_SLOTS).contains(&slot) {
        return None;
    }
    Some(this + 4 * slot as u32)
}

/// Whether a sound buffer reports a playing or looping status (bits 1 and 4).
pub(crate) unsafe fn sound_buffer_busy(buffer: u32) -> bool {
    let mut status = 0u32;
    com_call1(buffer, DSB_GET_STATUS, &mut status as *mut u32 as u32);
    status & 5 != 0
}

/// Stops, rewinds and releases the buffer in one slot (with a device and a slot 0 to 9).
pub(crate) unsafe fn sound_release_slot(this: u32, slot: i8) {
    if let Some(at) = sound_slot(this, slot) {
        let buffer = read_usize(at);
        if buffer != 0 {
            com_call0(buffer, DSB_STOP);
            com_call1(read_usize(at), DSB_SET_CURRENT_POSITION, 0);
            com_call0(read_usize(at), COM_RELEASE);
            write_usize(at, 0);
        }
    }
}

/// The body of `print_text_lines` between StartDocA and EndDoc: the font, the metrics, the pages and the lines, and the
/// font deleted when it was made.
pub(crate) unsafe fn print_lines_on(dc: u32, lines: u32, count: i32, chars: u32) {
    let width = device_caps(dc, HORZRES) / (chars as i16 as i32);
    let create_font: unsafe extern "system" fn(i32, i32, i32, i32, i32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32 =
        core::mem::transmute(read_usize(IAT_CREATE_FONT_A) as usize);
    let font = create_font(0, width, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, PRINT_FONT_FACE);
    if font == 0 {
        return;
    }
    let mut tm = [0u8; 0x38];
    let metrics: unsafe extern "system" fn(u32, u32) -> i32 = core::mem::transmute(read_usize(IAT_GET_TEXT_METRICS_A) as usize);
    if metrics(dc, tm.as_mut_ptr() as u32) != 0 && count > 0 {
        let height = read_i32(tm.as_ptr() as u32); // tmHeight
        let page = |name: u32| -> unsafe extern "system" fn(u32) -> i32 { core::mem::transmute(read_usize(name) as usize) };
        let (mut open, mut y) = (false, 0i32);
        for k in 0..count {
            let line = read_usize(lines + k as u32 * 4);
            let new_page = if k == 0 {
                true
            } else if line == 0 {
                k < count - 1 // rx13_18: a null line breaks the page
            } else {
                let bottom = height + y - device_caps(dc, PHYSICALOFFSETY) - 1;
                bottom >= device_caps(dc, VERTRES)
            };
            if new_page {
                if open {
                    page(IAT_END_PAGE)(dc);
                }
                open = page(IAT_START_PAGE)(dc) > 0;
                if !open {
                    break;
                }
                let select: unsafe extern "system" fn(u32, u32) -> u32 = core::mem::transmute(read_usize(IAT_SELECT_OBJECT) as usize);
                select(dc, font);
                y = device_caps(dc, PHYSICALOFFSETY);
            }
            if line != 0 {
                let mut len = 0u32;
                while read_u8(line + len) != 0 {
                    len += 1;
                }
                let x = device_caps(dc, PHYSICALOFFSETX);
                let text_out: unsafe extern "system" fn(u32, i32, i32, u32, i32) -> i32 = core::mem::transmute(read_usize(IAT_TEXT_OUT_A) as usize);
                text_out(dc, x, y, line, len as i32);
                y += height;
            }
        }
        if open {
            page(IAT_END_PAGE)(dc);
        }
    }
    let delete: unsafe extern "system" fn(u32) -> i32 = core::mem::transmute(read_usize(IAT_DELETE_OBJECT) as usize);
    delete(font);
}

/// GetDeviceCaps(`dc`, `index`) through the game's import.
pub(crate) unsafe fn device_caps(dc: u32, index: i32) -> i32 {
    let f: unsafe extern "system" fn(u32, i32) -> i32 = core::mem::transmute(read_usize(IAT_GET_DEVICE_CAPS) as usize);
    f(dc, index)
}

/// The sound player: ten DirectSound buffer slots (+0), the DirectSound object (+0x28) and the ok flag (+0x2c).
pub(crate) const SOUND_SLOTS: i8 = 10;

pub(crate) const SOUND_DEVICE: u32 = 0x28;

pub(crate) const SOUND_OK: u32 = 0x2c;

/// The exe's import thunks for DirectSoundCreate and EnumPrintersA, and the game window.
pub(crate) const DIRECT_SOUND_CREATE: u32 = 0x944c22;

pub(crate) const ENUM_PRINTERS: u32 = 0x944c10;

pub(crate) const G_GAME_WINDOW: u32 = 0xb67a2c;

/// IDirectSound and IDirectSoundBuffer methods (vtable byte offsets).
pub(crate) const COM_RELEASE: u32 = 0x8;

pub(crate) const DS_CREATE_SOUND_BUFFER: u32 = 0xc;

pub(crate) const DS_SET_COOPERATIVE_LEVEL: u32 = 0x18;

pub(crate) const DSB_GET_STATUS: u32 = 0x24;

pub(crate) const DSB_LOCK: u32 = 0x2c;

pub(crate) const DSB_PLAY: u32 = 0x30;

pub(crate) const DSB_SET_CURRENT_POSITION: u32 = 0x34;

pub(crate) const DSB_SET_VOLUME: u32 = 0x3c;

pub(crate) const DSB_SET_PAN: u32 = 0x40;

pub(crate) const DSB_STOP: u32 = 0x48;

pub(crate) const DSB_UNLOCK: u32 = 0x4c;

/// The Windows imports `print_text_lines` calls through the game's import table (all stdcall): PrintDlgA,
/// StartDocA, GetDeviceCaps, CreateFontA, GetTextMetricsA, StartPage, SelectObject, TextOutA, EndPage, DeleteObject,
/// EndDoc.
pub(crate) const IAT_PRINT_DLG_A: u32 = 0x967260;

pub(crate) const IAT_START_DOC_A: u32 = 0x967040;

pub(crate) const IAT_GET_DEVICE_CAPS: u32 = 0x96701c;

pub(crate) const IAT_CREATE_FONT_A: u32 = 0x967020;

pub(crate) const IAT_GET_TEXT_METRICS_A: u32 = 0x967024;

pub(crate) const IAT_START_PAGE: u32 = 0x96702c;

pub(crate) const IAT_SELECT_OBJECT: u32 = 0x967030;

pub(crate) const IAT_TEXT_OUT_A: u32 = 0x967034;

pub(crate) const IAT_END_PAGE: u32 = 0x967028;

pub(crate) const IAT_DELETE_OBJECT: u32 = 0x967038;

pub(crate) const IAT_END_DOC: u32 = 0x96703c;

/// The print dialog's owner window (the game's main window) [inference].
pub(crate) const PRINT_OWNER_WINDOW: u32 = 0xb67a2c;

/// The document name "..." (0xa827dc) and the face "Courier" (0xa827d4).
pub(crate) const PRINT_DOC_NAME: u32 = 0xa827dc;

pub(crate) const PRINT_FONT_FACE: u32 = 0xa827d4;

/// GetDeviceCaps indices: HORZRES, VERTRES, PHYSICALOFFSETX, PHYSICALOFFSETY.
pub(crate) const HORZRES: i32 = 8;

pub(crate) const VERTRES: i32 = 0xa;

pub(crate) const PHYSICALOFFSETX: i32 = 0x70;

pub(crate) const PHYSICALOFFSETY: i32 = 0x71;
