use super::*;

/// `EuroChampQual::set_up_rules()` (0x57e8f0, thiscall, ret 0, euro_champ_qual.cpp; virtual +0x8c, from the constructor
/// in 2001-000; SEH frame for the local Date, no destructor): sets points, rounds, tie-breakers, qualification places
/// and the draw date, and builds the round table; returns 1.
///
/// 3 points for a win (+0xc2) and 1 for a draw (+0xc3), +0x4a = 3, two rounds (+0x3c = 2, word), match category 0xa
/// (+0xc4), +0x43 = 2, tie-breakers 1, 2, 4, 5 (+0xc5..+0xc8), one direct place (+0xbe = 1) and one play-off place
/// (+0xbf = 1), no relegation (+0xc0 = +0xc1 = 0), +0x49 = 7, +0xa7 = 0xffff (word).
///
/// The draw date (+0xb6, the day of the year) = Date(10, 2, year +0x40, 5) (`exe::date_date_549f70`: push 5; push year; push 2; push
/// 0xa; lea ecx, local -> thiscall, ret 0x10: 10 March moved to the Friday [inference]); +0xb8 = 0 (word); the round
/// table from virtual +0x3c (push 0; push &+0x3a; push &+0xa9; push −1; mov ecx -> thiscall, ret 0x10) at +0xba.
///
/// Returns 1.
pub(crate) unsafe fn set_up_rules(this: League) -> u32 {
    this.set_win_points(3);
    this.set_substitutions_allowed(3);
    this.set_legs(2); // cqs8: dois turnos
    this.set_draw_points(1);
    this.set_match_category(match_category::NATIONAL_TEAMS);
    this.set_comp_type(comp_type::LEAGUE);
    for (k, v) in [1u8, 2, 4, 5].into_iter().enumerate() {
        write_u8(this.addr() + league::TIEBREAKS + k, v);
    }
    this.set_promoted_count(1);
    this.set_promotion_playoff_count(1);
    this.set_relegation_playoff_count(0);
    this.set_relegated_count(0);
    this.set_substitutes_named(7);
    this.set_games_per_club(0xffffu16 as i16);
    let mut data = [0u32; 2];
    // simplification: the original pushes the year in ecx with the high 16 bits of the cup pointer; 0x549f70 reads the word
    exe::date_date_549f70((&mut data) as *mut [u32; 2] as *mut [u16; 4], 0xa, 2, this.year() as u16 as u32, 5); // cqs8: the draw date
    this.set_next_draw_day((data[0] as u16) as i16);
    this.set_next_draw_year_offset((0) as i16);
    covered!("cqs_8 euro rules");
    let rounds: unsafe extern "thiscall" fn(usize, u32, usize, usize, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let t = rounds(this.addr(), 0xffff_ffff, this.addr() + league::ROUND_COUNT, this.addr() + league::STAGE_ID, 0);
    this.set_round_dates((t as u32) as usize);
    1
}

/// EuroChampQual::set_up_rules hook entry: sets the European Championship qualifying rules (points, two legs,
/// tiebreaks, one direct and one play-off place, draw date) and builds the round table (see set_up_rules); returns 1.
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_set_up_rules(this: usize) -> u32 {
    set_up_rules(League(this))
}

/// `g.get_group_team_count()` (`exe::eurochampqual_get_group_team_count`, thiscall, ret 4, euro_champ_qual.cpp): the number of teams in
/// group `g`, 6 or 5 depending on the format (+0xf6).
///
/// With format 1 (9 groups [inference]), groups 0, 2 and 5 have 6 national teams and the others 5; with format 2 (10
/// groups [inference]), groups 0, 2, 5 and 7 have 6 and the others 5; any other format shows the error box for line
/// 0x245 and returns 5. `g` is the argument's byte.
pub(crate) unsafe fn group_team_count(this: usize, g: u32) -> i16 {
    let g = g as u8;
    match read_i8(this + euro_champ_qual::GROUP_FORMAT) {
        1 => if matches!(g, 0 | 2 | 5) { 6 } else { 5 }, // cqs8: the groups of 6 in format 1
        2 => if matches!(g, 0 | 2 | 5 | 7) { 6 } else { 5 },
        _ => {
            show_error_at(0x9c4674, 0x245);
            5
        }
    }
}

/// g.get_group_team_count(): number of nations in qualifying group g of the European Championship (6 or 5
/// depending on the format at +0xf6; see group_team_count).
pub(crate) unsafe extern "thiscall" fn get_group_team_count(this: usize, g: u32) -> i16 {
    group_team_count(this, g)
}

/// `clube.get_qualification_status()` (`0x580b50`, thiscall, ret 4, `euro_champ_qual.cpp`; the virtual
/// giving a club's status): −2 if the low byte of the club's stat `0x12` is below 14, otherwise −3.
///
/// Reads the club's stat `0x12` from the cup statistics (Comp_Stats::get_club_stat `0x4a2e10`: push 0x12; push club;
/// mov ecx, [this+8] -> thiscall, ret 8, returns a float), truncated (_ftol `0x945640`): with the low byte below 14
/// (signed), −2; otherwise −3 (word).
pub(crate) unsafe fn qualification_status(this: usize, club: usize) -> i16 {
    let x = ftol(exe::comp_stats_get_club_stat(read_usize(this + 8), club, 0x12));
    ((((x as u8 as i8) < 0xe) as i32) - 3) as i16 // cqs8: the situation by statistic 0x12
}

/// club.get_qualification_status(): the club's qualification status in the European Championship
/// qualifiers, from its competition stat 0x12 (Comp_Stats): -2 if that value (low byte, signed) is below 14, else -3.
pub(crate) unsafe extern "thiscall" fn get_qualification_status(this: usize, club: usize) -> i16 {
    qualification_status(this, club)
}

/// EuroChampQual::init_group_one_table(): sets up group 1 of the European Championship qualifiers (the cup itself):
/// stores the group size (+0x3e), allocates the league table (one 0x3b-byte row per team at +0xb1), sets the cached
/// match count (+0xa7) to (teams - 1) x rounds (+0x3c), fills one table row per national team from the list at +0xf7
/// and sends the group-draw news. Returns 1, or 0 out of memory.
pub(crate) unsafe extern "thiscall" fn init_group_one_table(this: usize) -> u32 {
    let this = League(this);
    let n = exe::eurochampqual_get_group_team_count(this, 0xffff_ffff);
    this.set_club_count(n);
    let t = exe::crt_malloc((n as i32 * 0x3b) as u32);
    this.set_table((t as u32) as usize);
    if t == 0 {
        show_error_at(0x9c4674, 0x2d2);
        return 0;
    }
    let n = this.club_count();
    this.set_games_per_club(n.wrapping_sub(1).wrapping_mul(this.legs())); // cqs8: the group 1 rounds
    covered!("cqs_8 euro group 1");
    let mut i: i8 = 0;
    if n > 0 {
        loop {
            let c = read_usize(read_usize(this.addr() + euro_champ_qual::DRAWN_TEAMS) + i as isize as usize * 4);
            exe::league_init_table_row(this, i as u8 as u32, c, 0, 0);
            i = i.wrapping_add(1);
            if (i as i16) >= this.club_count() {
                break;
            }
        }
    }
    exe::league_send_group_draw_news(this);
    1
}

/// Rule: the European Championship qualifying entrants are drawn into the groups: in 1998 by a fixed table, otherwise
/// by up to six pots in which the group order is shuffled and each group in turn takes the next entrant while it has
/// room.
///
/// `this.draw_groups()`: allocates the drawn array (`euro_champ_qual::DRAWN_TEAMS`, 6 dwords per group, groups = +0xff
/// + 2: `exe::crt_malloc`, cdecl; out of memory: the error box at line 0x262 and nothing more) and fills it
/// (`draw_groups_into`). The slots no entrant reaches keep what the allocation left.
/// Original: `EuroChampQual::draw_groups` (0x57dab0, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_draw_groups(this: usize) {
    let groups = read_u8(this + euro_champ_qual::LAST_GROUP_STAGE).wrapping_add(2);
    let a = exe::crt_malloc(((groups.wrapping_mul(6) as i8 as i32) << 2) as u32);
    write_usize(this + euro_champ_qual::DRAWN_TEAMS, a);
    if a == 0 {
        show_error_at(0x9c4674, 0x262);
        return;
    }
    draw_groups_into(this, a);
}

/// Comparer for `euro_champ_qual_draw_groups`: the original runs for real (its array stays); from the generator state
/// before it, the copy draws again into a local array without counting the draws; the generator state after both and
/// every dword the copy wrote must equal the original's array. (In 1998 the copy also rewrites the entrants with the same
/// national teams.)
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_draw_groups(this: usize) {
    let rng_before = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_DRAW_GROUPS)(this);
    let a = read_usize(this + euro_champ_qual::DRAWN_TEAMS);
    if a == 0 {
        return;
    }
    let rng_after = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    rng_before.write_back();
    let slots = (read_u8(this + euro_champ_qual::LAST_GROUP_STAGE).wrapping_add(2) as usize * 6).max(54);
    let local = vec![0u32; slots];
    let written = crate::rng::pause_trace(|| crate::rng::without_counting(|| draw_groups_into(this, local.as_ptr() as usize)));
    let rng_copy = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
    rng_after.write_back();
    let bad = written.iter().find(|&&k| local[k] as usize != read_usize(a + 4 * k)).copied();
    SCOREBOARD.record(bad.is_none() && rng_copy == rng_after, || format!("euro_champ_qual_draw_groups({:#x}): {} slots written, first different {:?}, generator equal {}",
        this, written.len(), bad, rng_copy == rng_after));
}

/// The work of `draw_groups` over the drawn array `drawn` (6 dwords per group): returns the indices of the dwords it
/// wrote, in order.
///
/// Edition year (+0x40, word) 1998: the fixed draw `EURO_QUAL_1998_DRAW`: entrant k (the entrants array
/// `+0xee`) becomes the national team of the nation of its key (`exe::database_get_national_team`([`G_NATION_TABLE`] +
/// `nation::SIZE` × key), cdecl) and goes into its slot. Other years: groups = +0xff + 2 (a signed byte; the
/// constructor sets +0xff to 7, so 9); a group order 0..8 and a fill count per group (zero); entrant i = 0. Up to 6 pot
/// rounds, while i is below the entrant count (+0xf2, dword): the order is shuffled by 20 swaps of two positions drawn
/// with `exe::utils_random`(groups) (cdecl); then, for each position j of the order (while i is below the count), its
/// group g (skipped when g ≥ groups) takes entrant i when its fill count is below
/// `EuroChampQual::get_group_team_count`(g − 1) (`exe::eurochampqual_get_group_team_count`: push; ecx = this ->
/// thiscall, ret 4; the byte g − 1, a defect of the original: the capacity of the previous group, so in format 1 the
/// groups of six are 1, 3 and 6, and group 0 asks for group −1), at slot g × 6 + fill; then i + 1 and fill + 1.
pub(crate) unsafe fn draw_groups_into(this: usize, drawn: usize) -> Vec<usize> {
    let this = League(this);
    let mut written = Vec::new();
    let entrants = read_usize(this.addr() + euro_champ_qual::ENTRY_POOL);
    if (this.year() as u16) == 0x7ce {
        covered!("gra_22 the fixed 1998 draw");
        for (k, &(key, slot)) in EURO_QUAL_1998_DRAW.iter().enumerate() {
            let team = exe::database_get_national_team(read_usize(G_NATION_TABLE).wrapping_add((read_u32(key) as usize).wrapping_mul(nation::SIZE)));
            write_usize(entrants + 4 * k, team);
            write_usize(drawn + 4 * slot as usize, read_usize(entrants + 4 * k));
            written.push(slot as usize);
        }
        return written;
    }
    let groups = read_u8(this.addr() + euro_champ_qual::LAST_GROUP_STAGE).wrapping_add(2) as i8;
    // ponytail: 16-entry tables; the original has 9 (groups is always 9; above 9 it reads stack leftovers)
    let mut order: [i8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 0, 0, 0, 0, 0];
    let mut fill = [0i8; 16];
    let mut i: i8 = 0;
    let count = read_i32(this.addr() + euro_champ_qual::ENTRY_POOL_COUNT);
    for _pot in 0..6 {
        if i as i32 >= count {
            break;
        }
        for _ in 0..0x14 { // gra22: 20 swaps per pot
            let a = exe::utils_random(groups as i32) as i8 as usize;
            let b = exe::utils_random(groups as i32) as i8 as usize;
            order.swap(a, b);
        }
        covered!("gra_22 pot drawn");
        let mut j: i8 = 0;
        while j < groups {
            if i as i32 >= count {
                break;
            }
            let g = order[j as usize];
            if g < groups {
                let c = fill[g as usize];
                let cap = exe::eurochampqual_get_group_team_count(this, g.wrapping_sub(1) as u8 as u32); // gra22: the capacity asked for g - 1
                if (c as i16) < cap {
                    let slot = (c as i32 + g as i32 * 6) as usize;
                    write_usize(drawn + 4 * slot, read_usize(entrants + 4 * i as usize));
                    written.push(slot);
                    i += 1;
                    fill[g as usize] = c + 1;
                }
            }
            j += 1;
        }
    }
    written
}

/// The fixed draw of the 1998 edition (the qualifiers of Euro 2000): for each entrant k, its nation key and its slot in
/// the drawn array (group × 6 + place; 9 groups, groups 1, 3, 6 and 8 with six teams).
pub(crate) const EURO_QUAL_1998_DRAW: [(usize, u8); 49] = [
    (KEY_NATION_BELARUS, 0), (KEY_NATION_WALES, 1), (KEY_NATION_SWITZERLAND, 2), (KEY_NATION_DENMARK, 3), (KEY_NATION_ITALY, 4),
    (KEY_NATION_SLOVENIA, 6), (KEY_NATION_LATVIA, 7), (KEY_NATION_GEORGIA, 8), (KEY_NATION_GREECE, 9), (KEY_NATION_NORWAY, 10),
    (KEY_NATION_ALBANIA, 11), (KEY_NATION_MOLDOVA, 12), (KEY_NATION_NORTHERN_IRELAND, 13), (KEY_NATION_FINLAND, 14),
    (KEY_NATION_TURKEY, 15), (KEY_NATION_GERMANY, 16), (KEY_NATION_ARMENIA, 18), (KEY_NATION_ICELAND, 19),
    (KEY_NATION_UKRAINE, 20), (KEY_NATION_FRANCE, 21), (KEY_NATION_RUSSIA, 22), (KEY_NATION_ANDORRA, 23),
    (KEY_NATION_LUXEMBOURG, 24), (KEY_NATION_POLAND, 25), (KEY_NATION_SWEDEN, 26), (KEY_NATION_BULGARIA, 27),
    (KEY_NATION_ENGLAND, 28), (KEY_NATION_SAN_MARINO, 30), (KEY_NATION_CYPRUS, 31), (KEY_NATION_ISRAEL, 32),
    (KEY_NATION_AUSTRIA, 33), (KEY_NATION_SPAIN, 34), (KEY_NATION_LIECHTENSTEIN, 36), (KEY_NATION_HUNGARY, 37),
    (KEY_NATION_SLOVAKIA, 38), (KEY_NATION_PORTUGAL, 39), (KEY_NATION_ROMANIA, 40), (KEY_NATION_AZERBAIJAN, 41),
    (KEY_NATION_MALTA, 42), (KEY_NATION_FYR_OF_MACEDONIA, 43), (KEY_NATION_REPUBLIC_OF_IRELAND, 44), (KEY_NATION_CROATIA, 45),
    (KEY_NATION_YUGOSLAVIA, 46), (KEY_NATION_SCOTLAND, 48), (KEY_NATION_FAROE_ISLANDS, 49),
    (KEY_NATION_BOSNIA_HERZEGOVINA, 50), (KEY_NATION_LITHUANIA, 51), (KEY_NATION_ESTONIA, 52), (KEY_NATION_CZECH_REPUBLIC, 53),
];

/// Builds the European Championship qualifiers on the League base: League::League (`exe::new_league`), the competition
/// record in `league::COMPETITION`, the vtable 0x96a0d4, `club_sides` 4, `upper_division_id` and `lower_division_id`
/// −1, `active` 0, the drawn teams, the entrants, their count and the qualified flag (+0xfb) 0, the hosts count
/// (`euro_champ_qual::GROUP_FORMAT`) 1, `discipline_rule` 0, the last group stage index (+0xff) 7, the runners-up stage
/// index (+0x100) 8 and the play-off stage index (+0x101) 9, the edition `year` (the next finals year from `year` − 1,
/// `euro_qual_edition`), `league_flags` 0x24, the stored group results (+0x10, a new `LLIST` of 0xe bytes:
/// `exe::crt_operator_new` and `exe::new_llist`, or null) and `importance` 0xf. If the saved state loads
/// (`exe::league_load_from_temp_file`(this, 1) nonzero), returns this.
///
/// Otherwise: the rules (`euro_champ_qual_set_up_rules`; 0: the box at line 0x5e and this), the statistics
/// (`exe::crt_operator_new`(0x5ce) and `exe::new_comp_stats`; null: the box at line 0x66 and this), `stage_index`
/// `stage_index::MAIN`, `current_stage` −1, `stage_count` 10 and the stage vector (`exe::crt_malloc`(0x28),
/// unchecked). When the season `year` (signed word) is after the edition (only a 1999 start: the 1998 edition), the
/// Euro 2000 groups and results (EuroChampQual::create_groups_and_results 0x580bd0). When the edition is more than two
/// years after `year`, `active` 0 again. Returns this.
/// Original: `EuroChampQual::EuroChampQual` (0x57ce10, euro_champ_qual.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_euro_champ_qual(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    let l = this;
    exe::new_league(this);
    write_usize(this.addr() + league::COMPETITION, record);
    write_usize(this.addr(), 0x96a0d4); // the qualifiers' vtable
    l.set_club_sides(4);
    l.set_upper_division_id(-1);
    l.set_lower_division_id(0xffff_ffff);
    l.set_active(0);
    write_usize(this.addr() + euro_champ_qual::DRAWN_TEAMS, 0);
    write_usize(this.addr() + euro_champ_qual::ENTRY_POOL, 0); // the entrants
    write_u32(this.addr() + euro_champ_qual::ENTRY_POOL_COUNT, 0); // their count
    write_u32(this.addr() + euro_champ_qual::PLAY_OFF_QUALIFIERS_MARKED, 0); // the qualified flag
    write_u8(this.addr() + euro_champ_qual::GROUP_FORMAT, 1);
    l.set_discipline_rule(0);
    write_u8(this.addr() + euro_champ_qual::LAST_GROUP_STAGE, 7); // the last group stage index
    write_u8(this.addr() + euro_champ_qual::RUNNERS_UP_STAGE, 8); // the runners-up stage index
    write_u8(this.addr() + euro_champ_qual::PLAY_OFF_STAGE, 9); // the play-off stage index
    let season = year as u16 as i16;
    l.set_year(euro_qual_edition(season.wrapping_sub(1)));
    l.set_league_flags(0x24);
    let p = exe::crt_operator_new(0xe);
    write_usize(this.addr() + euro_champ_qual::STORED_RESULTS, if p != 0 { exe::new_llist(p) } else { 0 }); // the stored group results
    l.set_importance(0xf);
    if exe::league_load_from_temp_file(this, 1) != 0 {
        return this.addr();
    }
    if euro_champ_qual_set_up_rules(this.addr()) == 0 {
        show_error_at(0x9c4674, 0x5e); // euro_champ_qual.cpp
        return this.addr();
    }
    let p = exe::crt_operator_new(0x5ce);
    let stats = if p != 0 { exe::new_comp_stats(p, this) } else { 0 };
    l.set_comp_stats(stats);
    if stats == 0 {
        show_error_at(0x9c4674, 0x66);
        return this.addr();
    }
    covered!("cx06_3 euro qualifiers built");
    l.set_stage_index(stage_index::MAIN);
    l.set_current_stage(0xffff_ffff);
    l.set_stage_count(10);
    l.set_stages(exe::crt_malloc(0x28));
    if season > l.year() {
        covered!("cx06_3 the 1998 edition");
        let groups_and_results: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_EUROCHAMPQUAL_CREATE_GROUPS_AND_RESULTS); // EuroChampQual::create_groups_and_results
        groups_and_results(this.addr());
    }
    if (l.year() as i32) - (season as i32) > 2 {
        l.set_active(0);
    }
    this.addr()
}

/// Lists the entrants of the European Championship qualifiers: the European nations' national teams but the hosts.
///
/// `euro_champ_qual::GROUP_FORMAT` counts the European hosts of the finals: without the host table
/// (`G_HOST_COUNTRY`), the box at line 0x4c3; otherwise HostCountry::find_hosts (`exe::hostcountry_find_hosts`: the
/// competition id in `KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP`, the edition `year()` + 2, the two host ids, 1) and
/// each host (up to the count, stopping at −1) whose nation's continent (`nation::CONTINENT`, its id) is
/// `KEY_CONTINENT_EUROPE` adds one. Below 0 or above 2: the box at line 0x4dd and 1. The entrant count (+0xf2) is 51 −
/// hosts; the old list (+0xee) is freed and a new one allocated (`exe::crt_malloc`; out of memory: the box at line 0x4ec
/// and 0); every European nation in table order (`G_NATION_TABLE`, `G_NATION_COUNT`), while the list has room, gives
/// its national team (`exe::database_get_national_team`) unless its id is one of the two hosts. A short list: the box at
/// line 0x506 and 0. The list is sorted by reputation (`exe::crt_qsort` with 0x4b07d0). Returns 1.
/// Original: `EuroChampQual::collect_entrants` (0x57f600, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_collect_entrants(this: usize) -> u32 {
    let l = League(this);
    write_u32(this + euro_champ_qual::ENTRY_POOL_COUNT, 0x33); // the entrant count
    write_u8(this + euro_champ_qual::GROUP_FORMAT, 0);
    let mut hosts = [-1i32; 2];
    let is_european = |nation: usize| {
        let continent = read_usize(nation + nation::CONTINENT);
        continent != 0 && read_u32(continent) == read_u32(KEY_CONTINENT_EUROPE)
    };
    let nation_at = |id: usize| read_usize(G_NATION_TABLE).wrapping_add(id.wrapping_mul(nation::SIZE));
    if read_usize(G_HOST_COUNTRY) == 0 {
        show_error_at(0x9c4674, 0x4c3); // euro_champ_qual.cpp
    } else {
        let (first, second) = hosts.split_at_mut(1);
        let n = exe::hostcountry_find_hosts(read_usize(G_HOST_COUNTRY), read_u32(KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP) as usize,
            l.year().wrapping_add(2) as u16 as u32, &mut first[0], &mut second[0], 1) as i8;
        let mut k = 0i8;
        while k < n {
            let Some(&host) = hosts.get(k as usize) else { break };
            if host == -1 {
                break;
            }
            if is_european(nation_at(host as usize)) {
                covered!("cx06_3 european host");
                write_u8(this + euro_champ_qual::GROUP_FORMAT, read_u8(this + euro_champ_qual::GROUP_FORMAT).wrapping_add(1));
            }
            k += 1;
        }
    }
    let european_hosts = read_u8(this + euro_champ_qual::GROUP_FORMAT) as i8;
    if !(0..=2).contains(&european_hosts) {
        show_error_at(0x9c4674, 0x4dd);
        write_u8(this + euro_champ_qual::GROUP_FORMAT, 1);
    }
    let count = 0x33 - read_u8(this + euro_champ_qual::GROUP_FORMAT) as i8 as i32;
    write_i32(this + euro_champ_qual::ENTRY_POOL_COUNT, count);
    if read_usize(this + euro_champ_qual::ENTRY_POOL) != 0 {
        exe::crt_free(read_usize(this + euro_champ_qual::ENTRY_POOL));
    }
    let list = exe::crt_malloc((count as u32).wrapping_mul(4));
    write_usize(this + euro_champ_qual::ENTRY_POOL, list); // the entrants
    if list == 0 {
        show_error_at(0x9c4674, 0x4ec);
        return 0;
    }
    let mut added = 0i32;
    let mut k: i16 = 0;
    while (k as i32) < read_i32(G_NATION_COUNT) {
        let nation = nation_at(k as usize);
        if is_european(nation) && added < read_i32(this + euro_champ_qual::ENTRY_POOL_COUNT) {
            let team = exe::database_get_national_team(nation);
            let id = read_i32(nation);
            if id != hosts[0] && id != hosts[1] {
                write_usize(read_usize(this + euro_champ_qual::ENTRY_POOL) + 4 * added as usize, team);
                added += 1;
            }
        }
        k = k.wrapping_add(1);
    }
    if added < read_i32(this + euro_champ_qual::ENTRY_POOL_COUNT) {
        show_error_at(0x9c4674, 0x506);
        return 0;
    }
    covered!("cx06_3 qualifiers entrants");
    exe::crt_qsort(read_usize(this + euro_champ_qual::ENTRY_POOL), added as u32, 4, 0x4b07d0usize); // by reputation, descending
    1
}

/// Sets the predicted final positions of the qualifiers' entrants: without statistics, the box at line 0x6f3. The
/// entrants (+0xee, count +0xf2) sorted by reputation (`exe::crt_qsort` with 0x4b07d0); the national teams freed from
/// their European competitions (NationalTeams::release_competitions_of_continent
/// `exe::nationalteams_release_competitions_of_continent` on the continent `KEY_CONTINENT_EUROPE`, 0xc6-byte records of
/// `G_CONTINENT_TABLE`, with 1); then each entrant k, in order, its band (`euro_qual_predicted_band`, Comp_Stats
/// set_club_final_position `exe::comp_stats_set_club_final_position`) and the qualifiers as its nation's current
/// competition (NationalTeams::set_current_competition `exe::nationalteams_set_current_competition`).
/// Original: `EuroChampQual::set_predicted_positions` (0x5806d0, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_set_predicted_positions(this: usize) {
    let l = League(this);
    if l.comp_stats() == 0 {
        show_error_at(0x9c4674, 0x6f3); // euro_champ_qual.cpp
        return;
    }
    exe::crt_qsort(read_usize(this + euro_champ_qual::ENTRY_POOL), read_u32(this + euro_champ_qual::ENTRY_POOL_COUNT), 4, 0x4b07d0usize);
    let europe = read_usize(G_CONTINENT_TABLE).wrapping_add((read_u32(KEY_CONTINENT_EUROPE) as usize).wrapping_mul(0xc6)); // continent records
    exe::nationalteams_release_competitions_of_continent(read_usize(G_NATIONAL_TEAMS), europe, 1);
    let mut k: i16 = 0;
    while (k as i32) < read_i32(this + euro_champ_qual::ENTRY_POOL_COUNT) {
        let team = Club(read_usize(read_usize(this + euro_champ_qual::ENTRY_POOL) + 4 * k as usize));
        if let Some(band) = euro_qual_predicted_band(read_u8(this + euro_champ_qual::GROUP_FORMAT), k) {
            covered!("cx06_3 qualifiers predicted band");
            exe::comp_stats_set_club_final_position(l.comp_stats(), team, band);
        }
        exe::nationalteams_set_current_competition(read_usize(G_NATIONAL_TEAMS), team.nation(), l.competition());
        k = k.wrapping_add(1);
    }
}

/// Comparer for `construct_euro_champ_qual`: only the original runs (it allocates and loads); the plan: this returned,
/// the vtable, the record, the edition year (`euro_qual_edition`; any year when loading a saved game) and importance
/// 0xf (`compare_nations_tournament_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_euro_champ_qual(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_EURO_CHAMP_QUAL);
    compare_nations_tournament_ctor("construct_euro_champ_qual", League(this), record, 0x96a0d4, euro_qual_edition((year as u16 as i16).wrapping_sub(1)), || o(this, year, record))
}

/// Comparer for `euro_champ_qual_collect_entrants`: only the original runs (it frees and allocates the list); the plan:
/// on success the count is 51 minus the hosts (0 to 2), every entrant a national team, sorted by reputation
/// (`club::REPUTATION`, descending).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_collect_entrants(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_EURO_CHAMP_QUAL_COLLECT_ENTRANTS)(this);
    if r != 1 {
        return r;
    }
    let (list, count, hosts) = (read_usize(this + euro_champ_qual::ENTRY_POOL), read_i32(this + euro_champ_qual::ENTRY_POOL_COUNT), read_u8(this + euro_champ_qual::GROUP_FORMAT) as i32);
    let teams: Vec<Club> = (0..count.clamp(0, 64) as usize).map(|k| Club(read_usize(list + 4 * k))).collect();
    let sorted = teams.windows(2).all(|w| w[0].reputation() >= w[1].reputation());
    let ok = count == 0x33 - hosts && (0..=2).contains(&hosts) && teams.iter().all(|t| t.addr() != 0) && sorted;
    SCOREBOARD.record(ok, || format!("euro_champ_qual_collect_entrants({:#x}): {} entrants, {} hosts, sorted {}", this, count, hosts, sorted));
    r
}

/// Comparer for `euro_champ_qual_set_predicted_positions`: only the original runs (the national teams' competitions
/// change); the plan: by reputation the entrants' final positions make the bands (`predicted_by_reputation_check`).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_set_predicted_positions(this: usize) {
    let (list, count) = (read_usize(this + euro_champ_qual::ENTRY_POOL), read_i32(this + euro_champ_qual::ENTRY_POOL_COUNT));
    let clubs: Vec<usize> = if list != 0 && (0..=64).contains(&count) { (0..count as usize).map(|k| read_usize(list + 4 * k)).collect() } else { Vec::new() };
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_SET_PREDICTED_POSITIONS)(this);
    let format = read_u8(this + euro_champ_qual::GROUP_FORMAT);
    let bands: Vec<u32> = (0..clubs.len() as i16).filter_map(|k| euro_qual_predicted_band(format, k)).collect();
    if bands.len() == clubs.len() {
        predicted_by_reputation_check("euro_champ_qual_set_predicted_positions", this, &clubs, &bands);
    }
}

/// Builds the round table of a qualifiers' stage (`euro_qual_phase` with the round-table machine `build_phase_table`):
/// ten group matchdays for each group, one play-off round of two legs for 6 or 8 nations. With the play-off and a
/// format other than 1 or 2, the box at line 0x11b after the table (which is still returned).
/// Original: `EuroChampQual::create_schedule` (0x57d190, euro_champ_qual.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let plan = euro_qual_phase(this, stage);
    let unknown_format = plan.is_some_and(|p| p.league == 0) && !matches!(read_u8(this + euro_champ_qual::GROUP_FORMAT), 1 | 2);
    let table = build_phase_table(League(this), plan, rounds, extra, league, 0x9c4674);
    if table != 0 && unknown_format {
        show_error_at(0x9c4674, 0x11b); // euro_champ_qual.cpp
    }
    table
}

/// Creates the League_Stage of qualifying group `g` + 1 (stage `g`).
///
/// The round table of stage `g` (`comp_vtable::CREATE_SCHEDULE`: g, &rounds, &id, 0). Without a team list, the group's
/// size (`exe::eurochampqual_get_group_team_count`(g)) and a list of its drawn teams (`euro_champ_qual::DRAWN_TEAMS`,
/// slots 6 × (g + 1) on; `exe::crt_malloc`; out of memory: the box at line 0x3b4 and 0); with `list`, the round table
/// is freed (the stage gets none) and `count` teams of `list` are used. The stage (`exe::crt_operator_new`(0xee) and
/// League_Stage::League_Stage `FN_LEAGUE_STAGE_LEAGUE_STAGE`, thiscall, ret 0x58: the qualifiers, the teams, the
/// list, 2, `.competition()`, the round table, the rounds, the win, draw and category bytes, &tie-breaks, &promoted,
/// the year, g, the id, the importance, 4, 0, `.league_flags()`, −1, 0, 2) into `.stages()`[g]; none: the box at line
/// 0x3d0 and 0 (the list and the round table are not freed). Then the own list and the round table freed,
/// `.current_stage()` = g, the group draw news (`exe::league_send_group_draw_news` on the stage) and 1.
/// Original: `EuroChampQual::create_group_stage` (0x57ed10, euro_champ_qual.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_create_group_stage(this: usize, g: u32, list: usize, count: u32) -> u32 {
    let this = League(this);
    let l = this;
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut id) = (0i16, 0i16);
    let mut table = schedule(this.addr(), g, &mut rounds, &mut id, 0);
    let (teams, n) = if list == 0 {
        let n = exe::eurochampqual_get_group_team_count(this, g);
        let teams = exe::crt_malloc((n as i32 as u32).wrapping_mul(4));
        if teams == 0 {
            show_error_at(0x9c4674, 0x3b4); // euro_champ_qual.cpp
            return 0;
        }
        covered!("cx06_4 group drawn teams");
        let drawn = read_usize(this.addr() + euro_champ_qual::DRAWN_TEAMS);
        for k in 0..n.max(0) as usize {
            write_usize(teams + 4 * k, read_usize(drawn + 4 * (6 * (g as usize + 1) + k)));
        }
        (teams, n as u16 as u32)
    } else {
        if table != 0 {
            exe::crt_free(table);
        }
        table = 0;
        (list, count as u16 as u32)
    };
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
        core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let p = exe::crt_operator_new(0xee);
    let stage = if p != 0 {
        construct(p, this.addr(), n, teams, 2, l.competition().addr(), table, rounds as u16 as u32, l.win_points() as u32, l.draw_points() as u32,
            l.match_category() as u32, this.addr() + league::TIEBREAKS, this.addr() + league::PROMOTED_COUNT, l.year() as u16 as u32, g, id as u16 as u32,
            l.importance() as u32, 4, 0, l.league_flags() as u16 as u32, -1, 0, 2)
    } else {
        0
    };
    write_usize(l.stages() + 4 * g as usize, stage);
    if read_usize(l.stages() + 4 * g as usize) == 0 {
        show_error_at(0x9c4674, 0x3d0);
        return 0;
    }
    if list == 0 {
        exe::crt_free(teams);
    }
    if table != 0 {
        exe::crt_free(table);
    }
    l.set_current_stage(g as usize);
    exe::league_send_group_draw_news(read_usize(l.stages() + 4 * g as usize));
    1
}

/// The qualifiers' day. Before the draw date (`oceania_nations_draw_date`: `.next_draw_day()` of `.year()` +
/// `.next_draw_year_offset()`; today's year unsigned, its day signed) nothing happens and 0 is returned (al; the
/// League day does not run).
///
/// On the draw date itself, while not `active` and with `full`: the entrants (EuroChampQual::collect_entrants 0x57f600),
/// the groups draw (`euro_champ_qual_draw_groups`), group 1's table (`init_group_one_table`; 0: the box at line 0x5a8 and
/// 0), its fixtures (`exe::league_create_fixtures`; 0: the box at line 0x5af and 0), its table sorted
/// (`exe::league_sort_table`(this, 0); 0: the box at line 0x5b6 and 0), the stages of groups 2 to 9
/// (`euro_champ_qual_create_group_stage`(g, 0, 6), g = 0..7), the drawn teams freed and cleared, the runners-up stage
/// (EuroChampQual::create_runners_up_stage 0x57f920), the predicted positions (`comp_vtable::SET_PREDICTED_POSITIONS`),
/// the entrants freed and cleared with their count, and `active` 1. On other days, when the competition has a fixture
/// on the date (`fix_man_comp_has_fixture_on_date` on a copy of today), the runners-up table
/// (EuroChampQual::update_runners_up_table 0x57fa10). Then the League day (`exe::league_update_for_date`(this, today,
/// `full`)), whose result it returns.
/// Original: `EuroChampQual::update_for_date` (0x57fd60, euro_champ_qual.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    let l = League(this);
    let (draw_day, draw_year) = oceania_nations_draw_date(l);
    let (day, year) = (read_i16(today), read_u16(today + 2));
    if year < draw_year || (year == draw_year && day < draw_day as i16) {
        return 0;
    }
    if year == draw_year && day as u16 == draw_day && l.active() == 0 && full != 0 {
        covered!("cx06_4 qualifiers draw day");
        let collect_entrants: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(FN_EUROCHAMPQUAL_COLLECT_ENTRANTS); // EuroChampQual::collect_entrants
        collect_entrants(this);
        euro_champ_qual_draw_groups(this);
        if init_group_one_table(this) == 0 {
            show_error_at(0x9c4674, 0x5a8); // euro_champ_qual.cpp
            return 0;
        }
        if exe::league_create_fixtures(this) == 0 {
            show_error_at(0x9c4674, 0x5af);
            return 0;
        }
        if exe::league_sort_table(this, 0) == 0 {
            show_error_at(0x9c4674, 0x5b6);
            return 0;
        }
        for g in 0..8 {
            euro_champ_qual_create_group_stage(this, g, 0, 6);
        }
        exe::crt_free(read_usize(this + euro_champ_qual::DRAWN_TEAMS));
        write_usize(this + euro_champ_qual::DRAWN_TEAMS, 0);
        let create_runners_up_stage: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_EUROCHAMPQUAL_CREATE_RUNNERS_UP_STAGE); // EuroChampQual::create_runners_up_stage
        create_runners_up_stage(this);
        let predicted: unsafe extern "thiscall" fn(usize) = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::SET_PREDICTED_POSITIONS));
        predicted(this);
        exe::crt_free(read_usize(this + euro_champ_qual::ENTRY_POOL)); // the entrants
        write_usize(this + euro_champ_qual::ENTRY_POOL, 0);
        write_u32(this + euro_champ_qual::ENTRY_POOL_COUNT, 0);
        l.set_active(1);
    } else {
        let date = [read_u32(today), read_u32(today + 4)];
        if fix_man_comp_has_fixture_on_date(date.as_ptr() as usize, read_u32(l.competition().addr())) != 0 {
            covered!("cx06_4 qualifiers match day");
            let update_runners_up_table: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_EUROCHAMPQUAL_UPDATE_RUNNERS_UP_TABLE); // EuroChampQual::update_runners_up_table
            update_runners_up_table(this);
        }
    }
    exe::league_update_for_date(this, today, full) as u32
}

/// Comparer for `euro_champ_qual_create_schedule`: side by side (`compare_phase_table`: the outputs and the bytes
/// written to the two tables).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_EURO_CHAMP_QUAL_CREATE_SCHEDULE);
    compare_phase_table("euro_champ_qual_create_schedule", stage, euro_qual_phase(this, stage), rounds, extra, league, || o(this, stage, rounds, extra, league),
        |r, e, l| euro_champ_qual_create_schedule(this, stage, r, e, l))
}

/// Comparer for `euro_champ_qual_create_group_stage`: it allocates the stage and sends the draw news (it cannot run
/// twice), so only the original runs; the plan: on success the stage at `.stages()`[g] with the group's teams (the
/// drawn ones or the list, as a set: the stage sorts its table), `.current_stage()` = g.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_create_group_stage(this: usize, g: u32, list: usize, count: u32) -> u32 {
    let l = League(this);
    let expected: Vec<usize> = if list == 0 {
        let drawn = read_usize(this + euro_champ_qual::DRAWN_TEAMS);
        let n = exe::eurochampqual_get_group_team_count(this, g).clamp(0, 6) as usize;
        if drawn != 0 { (0..n).map(|k| read_usize(drawn + 4 * (6 * (g as usize + 1) + k))).collect() } else { Vec::new() }
    } else {
        (0..(count as u16 as i16).clamp(0, 8) as usize).map(|k| read_usize(list + 4 * k)).collect()
    };
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize, u32) -> u32>(IDX_EURO_CHAMP_QUAL_CREATE_GROUP_STAGE)(this, g, list, count);
    if r != 1 {
        return r;
    }
    let stage = League(read_usize(l.stages() + 4 * g as usize));
    let mut got: Vec<usize> = (0..stage.club_count().clamp(0, 8) as usize).map(|k| read_usize(stage.table() + k * league_table_row::SIZE)).collect();
    let mut want = expected.clone();
    got.sort_unstable();
    want.sort_unstable();
    SCOREBOARD.record(got == want && l.current_stage() == g as usize, || format!("euro_champ_qual_create_group_stage({:#x}, {}): teams {:x?} expected {:x?}", this, g, got, want));
    r
}

/// Comparer for `euro_champ_qual_update_for_date`: the day draws, allocates and updates the league (it cannot run
/// twice), so only the original runs; the plan: after the draw day, `active` 1, the drawn teams and the entrants
/// cleared and group 1's table built.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    let l = League(this);
    let draws = full != 0 && l.active() == 0 && {
        let (day, year) = oceania_nations_draw_date(l);
        read_u16(today) == day && read_u16(today + 2) == year
    };
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_EURO_CHAMP_QUAL_UPDATE_FOR_DATE)(this, today, full);
    if draws {
        let ok = l.active() == 1 && read_usize(this + euro_champ_qual::DRAWN_TEAMS) == 0 && read_usize(this + euro_champ_qual::ENTRY_POOL) == 0 && l.table() != 0;
        SCOREBOARD.record(ok, || format!("euro_champ_qual_update_for_date({:#x}): the draw day left active {}, table {:#x}", this, l.active(), l.table()));
    }
    r
}

/// The qualifiers' edition: from `start`, up one year at a time while the remainder of (year − 1990) by 4 is not 0
/// (signed, as the original's `and 0x80000003` with its sign adjustment): the year of the next finals.
pub(crate) fn euro_qual_edition(start: i16) -> i16 {
    let mut year = start;
    while (year as i32 - 0x7c6) % 4 != 0 {
        year = year.wrapping_add(1);
    }
    year
}

/// The predicted final position of the `k`-th entrant (by reputation) of the qualifiers, by the number of European
/// hosts (`format`): one host, 9 group winners (1), then the best runners-up and the play-off bands 10, 13 and 16 (3
/// each), then 19, 28 and 37 (9 each) and 46; two hosts, 1 (9), 10 (1), 11 (4), 15 (4), 19, 28, 37 (9 each) and 46. No
/// position for any other format.
pub(crate) fn euro_qual_predicted_band(format: u8, k: i16) -> Option<u32> {
    let bands: &[(i16, u32)] = match format {
        1 => &[(9, 1), (0xc, 0xa), (0xf, 0xd), (0x12, 0x10), (0x1b, 0x13), (0x24, 0x1c), (0x2d, 0x25)],
        2 => &[(9, 1), (0xa, 0xa), (0xe, 0xb), (0x12, 0xf), (0x1b, 0x13), (0x24, 0x1c), (0x2d, 0x25)],
        _ => return None,
    };
    Some(bands.iter().find(|b| k < b.0).map_or(0x2e, |b| b.1))
}

/// The round table of the qualifiers' stage `stage` (signed byte): up to the last group stage (+0xff) the group table
/// (a league, 10 rounds, the stage id 0x3e9 + stage, 0x28a bytes, box line 0xbb); the play-off stage (+0x101, unless
/// it is also the runners-up stage +0x100) the play-off round (not a league, 1 round, id 0, 0x68 bytes, box line 0xf5)
/// with the size of the format (`euro_champ_qual::GROUP_FORMAT` 1 or 2); any other stage none.
pub(crate) unsafe fn euro_qual_phase(this: usize, stage: u32) -> Option<GoldcupStagePlan> {
    let f = stage as u8 as i8;
    if f <= read_u8(this + euro_champ_qual::LAST_GROUP_STAGE) as i8 { // the last group stage
        return Some(GoldcupStagePlan { league: 1, rounds: 10, extra: (f as i16).wrapping_add(0x3e9), extra_check: false, size: 0x28a, row: 0xbb,
            ops: &EURO_QUAL_GROUP_OPS, ops2: &[], name: "cx06_4 qualifiers group rounds" });
    }
    if f == read_u8(this + euro_champ_qual::RUNNERS_UP_STAGE) as i8 || f != read_u8(this + euro_champ_qual::PLAY_OFF_STAGE) as i8 { // the runners-up / play-off stages
        return None;
    }
    let ops2: &'static [GoldcupScheduleOp] = match read_u8(this + euro_champ_qual::GROUP_FORMAT) {
        1 => &EURO_QUAL_PLAYOFF_SIX,
        2 => &EURO_QUAL_PLAYOFF_EIGHT,
        _ => &[],
    };
    Some(GoldcupStagePlan { league: 0, rounds: 1, extra: 0, extra_check: false, size: 0x68, row: 0xf5, ops: &EURO_QUAL_PLAYOFF_OPS, ops2,
        name: "cx06_4 qualifiers play-off round" })
}

/// The qualifiers' group round table: ten matchdays (`D`: day, month from 0 = January, years after the edition year,
/// weekday, code 1 or 2, value 0), each with its first match slot empty (`L`): 2 and 6 September, 7 and 11 October,
/// 24 and 28 March, 6 June, 2 and 6 September and 7 October.
pub(crate) const EURO_QUAL_GROUP_OPS: [GoldcupScheduleOp; 20] = [
    Cqp12D(0, 2, 8, 0, 5, 1, 0), Cqp12L(0, 0, -1, -1, -1, 0), Cqp12D(1, 6, 8, 0, 2, 2, 0), Cqp12L(1, 0, -1, -1, -1, 0),
    Cqp12D(2, 7, 9, 0, 5, 1, 0), Cqp12L(2, 0, -1, -1, -1, 0), Cqp12D(3, 0xb, 9, 0, 2, 2, 0), Cqp12L(3, 0, -1, -1, -1, 0),
    Cqp12D(4, 0x18, 2, 1, 5, 1, 0), Cqp12L(4, 0, -1, -1, -1, 0), Cqp12D(5, 0x1c, 2, 1, 2, 2, 0), Cqp12L(5, 0, -1, -1, -1, 0),
    Cqp12D(6, 6, 5, 1, 2, 2, 0), Cqp12L(6, 0, -1, -1, -1, 0), Cqp12D(7, 2, 8, 1, 5, 1, 0), Cqp12L(7, 0, -1, -1, -1, 0),
    Cqp12D(8, 6, 8, 1, 2, 2, 0), Cqp12L(8, 0, -1, -1, -1, 0), Cqp12D(9, 7, 9, 1, 5, 1, 0), Cqp12L(9, 0, -1, -1, -1, 0),
];

/// The qualifiers' play-off round: the draw on 11 October of the year after the edition year (`S`, weekday 2), the
/// two legs from 11 November (`J`, weekday 5, time 1), round code 0xa0, tie rules 3, category 10, two legs (+0x21 2),
/// +0x22 4 and the prize words cleared.
pub(crate) const EURO_QUAL_PLAYOFF_OPS: [GoldcupScheduleOp; 15] = [
    Cqp12S(0, 0xb, 9, 1, 2), Cqp12J(0, 0xb, 0xa, 1, 5, 1, 0), Cqp12W(0x7, 0xa0), Cqp12W(0x9, 0), Cqp12W(0xb, 0), Cqp12W(0xd, 0),
    Cqp12B(0x17, 0xa), Cqp12W(0xf, 3), Cqp12W(0x1e, 0), Cqp12B(0x20, 0), Cqp12B(0x21, 2), Cqp12B(0x22, 4), Cqp12X(0x5c, 0),
    Cqp12X(0x60, 0), Cqp12X(0x64, 0),
];

/// The play-off size with one European host: 6 nations, 3 ties.
pub(crate) const EURO_QUAL_PLAYOFF_SIX: [GoldcupScheduleOp; 3] = [Cqp12W(0x18, 6), Cqp12W(0x1a, 3), Cqp12W(0x1c, 6)];

/// The play-off size with two European hosts: 8 nations, 4 ties.
pub(crate) const EURO_QUAL_PLAYOFF_EIGHT: [GoldcupScheduleOp; 3] = [Cqp12W(0x18, 8), Cqp12W(0x1a, 4), Cqp12W(0x1c, 8)];

/// Reads the European Championship qualifiers' own data from the saved game: the count of stored group results, each
/// result (a fixture record, `fixture::SIZE` bytes) with its pointers rebuilt from the ids (the home and away clubs
/// `club_at`, the competition record `club_comp_record`, the stadium `G_STADIUM_TABLE` + `stadium::SIZE` × id or null for
/// −1) and added to the results list (+0x10, `exe::llist_add_tail`), then the hosts count (+0xf6, 1 byte) and the
/// qualified flag (+0xfb, 4 bytes). A short read, or a result with no home club, away club or competition (id −1), shows
/// the euro_champ_qual.cpp box (lines 0x64a, 0x652, 0x65a, 0x661, 0x669, 0x683, 0x68a) and returns 0; otherwise 1.
/// Original: `EuroChampQual::load_extra_data` (0x580130, euro_champ_qual.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_load_extra_data(this: usize, file: usize) -> u32 {
    let mut count = 0i32;
    if exe::crt_fread(&mut count as *mut i32 as usize, 4, 1, file) != 1 {
        show_error_at(0x9c4674, 0x64a); // euro_champ_qual.cpp
        return 0;
    }
    let mut result = [0u8; fixture::SIZE];
    let f = Fixture(result.as_mut_ptr() as usize);
    for _ in 0..count.max(0) {
        if exe::crt_fread(f, fixture::SIZE as u32, 1, file) != 1 {
            show_error_at(0x9c4674, 0x652);
            return 0;
        }
        let home = f.home_club_id() as i32;
        if home == -1 {
            show_error_at(0x9c4674, 0x65a);
            return 0;
        }
        write_usize(f.addr() + fixture::HOME_CLUB, club_at(home as isize).addr());
        let away = f.away_club_id() as i32;
        if away == -1 {
            show_error_at(0x9c4674, 0x661);
            return 0;
        }
        write_usize(f.addr() + fixture::AWAY_CLUB, club_at(away as isize).addr());
        let comp = f.comp_id();
        if comp == -1 {
            show_error_at(0x9c4674, 0x669);
            return 0;
        }
        write_usize(f.addr() + fixture::COMPETITION, club_comp_record(comp as usize));
        let stadium = f.stadium_id() as i32;
        f.set_stadium(if stadium == -1 { 0 } else { read_usize(G_STADIUM_TABLE).wrapping_add((stadium as usize).wrapping_mul(stadium::SIZE)) });
        covered!("cx06_2 qualifiers result loaded");
        exe::llist_add_tail(read_usize(this + euro_champ_qual::STORED_RESULTS), f, fixture::SIZE as u32); // the stored group results
    }
    covered!("cx06_2 qualifiers data loaded");
    if exe::crt_fread(this + euro_champ_qual::GROUP_FORMAT, 1, 1, file) != 1 {
        show_error_at(0x9c4674, 0x683);
        return 0;
    }
    if exe::crt_fread(this + euro_champ_qual::PLAY_OFF_QUALIFIERS_MARKED, 4, 1, file) != 1 { // the qualified flag
        show_error_at(0x9c4674, 0x68a);
        return 0;
    }
    1
}

/// Writes the European Championship qualifiers' own data to the saved game: a count placeholder (0), each stored group
/// result (the results list +0x10 from its head, `list_rewind` and `exe::llist_get_next`; `fixture::SIZE` bytes each,
/// unchecked), then the real count over the placeholder (the stream position saved and restored with fgetpos/fsetpos),
/// the hosts count (+0xf6, 1 byte) and the qualified flag (+0xfb, 4 bytes). A failed position or write shows the
/// euro_champ_qual.cpp box (lines 0x6a2, 0x6ac, 0x6bb, 0x6c2, 0x6c7, 0x6ce, 0x6d5, 0x6dc) and returns 0 (the original
/// leaves the box's eax); otherwise 1 (the last write's count).
/// Original: `EuroChampQual::save_extra_data` (0x580410, euro_champ_qual.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_save_extra_data(this: usize, file: usize) -> u32 {
    let getpos: unsafe extern "C" fn(usize, *mut i64) -> i32 = core::mem::transmute(FN_CRT_FGETPOS);
    let setpos: unsafe extern "C" fn(usize, *const i64) -> i32 = core::mem::transmute(FN_CRT_FSETPOS);
    let mut count = 0i32;
    let (mut count_at, mut end) = (0i64, 0i64);
    let fail = |row: u32| {
        show_error_at(0x9c4674, row); // euro_champ_qual.cpp
        0
    };
    if getpos(file, &mut count_at) != 0 {
        return fail(0x6a2);
    }
    if exe::crt_fwrite(&count as *const i32 as usize, 4, 1, file) != 1 {
        return fail(0x6ac);
    }
    let results = read_usize(this + euro_champ_qual::STORED_RESULTS); // the stored group results
    list_rewind(results);
    loop {
        let item = exe::llist_get_next(results);
        if item == 0 {
            break;
        }
        covered!("cx06_2 qualifiers result saved");
        exe::crt_fwrite(item, fixture::SIZE as u32, 1, file);
        count += 1;
    }
    if getpos(file, &mut end) != 0 {
        return fail(0x6bb);
    }
    if setpos(file, &count_at) != 0 {
        return fail(0x6c2);
    }
    if exe::crt_fwrite(&count as *const i32 as usize, 4, 1, file) != 1 {
        return fail(0x6c7);
    }
    if setpos(file, &end) != 0 {
        return fail(0x6ce);
    }
    covered!("cx06_2 qualifiers data saved");
    if exe::crt_fwrite(this + euro_champ_qual::GROUP_FORMAT, 1, 1, file) != 1 {
        return fail(0x6d5);
    }
    if exe::crt_fwrite(this + euro_champ_qual::PLAY_OFF_QUALIFIERS_MARKED, 4, 1, file) != 1 { // the qualified flag
        return fail(0x6dc);
    }
    1
}

/// Comparer for `euro_champ_qual_load_extra_data`: the reading adds to the results list (it cannot run twice), so only
/// the original runs; the plan: on success the stream moved by the count, the results (`fixture::SIZE` each) and the 5
/// trailing bytes, and the list grew by the count read.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_EURO_CHAMP_QUAL_LOAD_EXTRA_DATA);
    let results = read_usize(this + euro_champ_qual::STORED_RESULTS);
    let at = exe::crt_ftell(file);
    let before = if results != 0 { read_u16(results + llist::COUNT) } else { 0 };
    let r = o(this, file);
    if r != 1 || results == 0 {
        return r;
    }
    let end = exe::crt_ftell(file);
    let mut count = 0i32;
    exe::crt_fseek(file, at, 0);
    exe::crt_fread(&mut count as *mut i32 as usize, 4, 1, file);
    exe::crt_fseek(file, end, 0);
    let added = read_u16(results + llist::COUNT).wrapping_sub(before) as i32;
    let moved = end.wrapping_sub(at) as i32;
    SCOREBOARD.record(added == count && moved == 4 + count * fixture::SIZE as i32 + 5, || format!("euro_champ_qual_load_extra_data({:#x}): {} results read, {} added, file moved {}", this, count, added, moved));
    r
}

/// Comparer for `euro_champ_qual_save_extra_data`: it writes the saved game (it cannot run twice), so only the original
/// runs; the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_EURO_CHAMP_QUAL_SAVE_EXTRA_DATA)(this, file)
}

/// `fgetpos` of the CRT (cdecl: the stream and the position to fill, 8 bytes); 0 on success.
pub(crate) const FN_CRT_FGETPOS: usize = 0x946c1e;

/// `fsetpos` of the CRT (cdecl: the stream and the position to go back to, 8 bytes); 0 on success.
pub(crate) const FN_CRT_FSETPOS: usize = 0x946c06;

/// Creates the qualifiers' runners-up stage (`.stages()`[+0x100]): a League_Stage of the 9 group runners-up, with no
/// teams, round table or rounds of its own, the tie-breaks 1, 2 and 5 (a local array), id 0x3fc. While it is built
/// `.promoted_count()` is 0 (the stage copies it) and then 1 again. The stage (`exe::crt_operator_new`(0xee) and
/// League_Stage::League_Stage `FN_LEAGUE_STAGE_LEAGUE_STAGE`, thiscall, ret 0x58: the qualifiers, 9, no list, 0,
/// `.competition()`, no table, 0 rounds, the win, draw and category bytes, the local tie-breaks, &promoted, the year, the
/// stage index, 0x3fc, 0, 1, 0, 2, −1, 0, 2; null if out of memory) goes into its slot, `.current_stage()` becomes its
/// index and the table is filled (`euro_champ_qual_update_runners_up_table`).
/// Original: `EuroChampQual::create_runners_up_stage` (0x57f920, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_create_runners_up_stage(this: usize) {
    let this = League(this);
    let l = this;
    let tiebreaks: [u8; 4] = [1, 2, 5, 0];
    l.set_promoted_count(0);
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
        core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let index = read_u8(this.addr() + euro_champ_qual::RUNNERS_UP_STAGE) as i8; // the runners-up stage index
    let p = exe::crt_operator_new(0xee);
    let stage = if p != 0 {
        covered!("cx06_5 runners-up stage built");
        construct(p, this.addr(), 9, 0, 0, l.competition().addr(), 0, 0, l.win_points() as u32, l.draw_points() as u32, l.match_category() as u32,
            tiebreaks.as_ptr() as usize, this.addr() + league::PROMOTED_COUNT, l.year() as u16 as u32, index as u8 as u32, 0x3fc, 0, 1, 0, 2, -1, 0, 2)
    } else {
        0
    };
    write_usize(l.stages() + 4 * index as isize as usize, stage);
    l.set_promoted_count(1);
    l.set_current_stage(index as isize as usize);
    euro_champ_qual_update_runners_up_table(this.addr());
}

/// Ranks the qualifying groups' runners-up on their results against the top four of their own group.
///
/// The period: from 1 June 1998 (edition 1998, Date::Date `exe::date_date_549f70`(1, 5, 1998, −1)) or the first round
/// date (`.round_dates()`), to one week (`exe::date_add_weeks`) after the last round date (`.round_count()` − 1); the
/// dates go through Date::operator= (`exe::date_operator_3d`). For each group (the qualifiers themselves, then
/// `.stages()`[0..7]): its table sorted (`exe::league_sort_table`), its runner-up (row 1, `exe::league_get_table_row`)
/// and the ids of its top four in a new list (`exe::crt_malloc`(0x10); out of memory: the box at line 0x55b and
/// return, without the final sort); the sub-league of their games (`runners_up_sub_league`); when the runner-up is one
/// of its first 4 rows, that row is copied into row k + 1 of the runners-up table (`.stages()`[+0x100]) with its
/// head-to-head and position-history pointers cleared (the sub-league owns them); the sub-league destroyed (its virtual
/// 0 with 1; a null sub-league is read as one, a defect of the original out of memory) and the list freed. At the end
/// the runners-up table sorted.
/// Original: `EuroChampQual::update_runners_up_table` (0x57fa10, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_update_runners_up_table(this: usize) {
    let l = League(this);
    let (mut from, mut to, mut copy, mut date) = ([0u8; 8], [0u8; 8], [0u8; 8], [0u16; 4]);
    exe::date_date_54a110(from.as_mut_ptr() as usize);
    exe::date_date_54a110(to.as_mut_ptr() as usize);
    if l.year() == 0x7ce {
        exe::date_date_549f70(&mut date, 1, 5, 0x7ce, 0xffff_ffff); // 1 June 1998
    } else {
        let first = l.round_dates();
        exe::new_date(date.as_mut_ptr() as usize, read_u16(first) as u32, read_u16(first + 2).wrapping_add(l.year() as u16) as u32);
    }
    exe::date_operator_3d(from.as_mut_ptr() as usize, copy.as_mut_ptr() as usize, date.as_ptr() as usize);
    let last = l.round_dates().wrapping_add((l.round_count() as i32 as usize).wrapping_mul(league_round_date::SIZE)).wrapping_sub(league_round_date::SIZE);
    exe::new_date(date.as_mut_ptr() as usize, read_u16(last) as u32, read_u16(last + 2).wrapping_add(l.year() as u16) as u32);
    let mut later = [0u8; 8];
    let week_after = exe::date_add_weeks(date.as_ptr() as usize, &mut later, 1);
    exe::date_operator_3d(to.as_mut_ptr() as usize, copy.as_mut_ptr() as usize, week_after);
    let runners_up_stage = || League(read_usize(l.stages() + 4 * read_u8(this + euro_champ_qual::RUNNERS_UP_STAGE) as i8 as isize as usize));
    for k in -1i32..8 {
        let group = if k <= -1 { l } else { League(read_usize(l.stages() + 4 * k as usize)) };
        exe::league_sort_table(group, 0);
        let runner = read_usize(exe::league_get_table_row(group, 1)); // cx06_5: the group runner-up
        let ids = exe::crt_malloc(0x10);
        if ids == 0 {
            show_error_at(0x9c4674, 0x55b); // euro_champ_qual.cpp
            return;
        }
        for i in 0..4 {
            write_u32(ids + 4 * i as usize, read_u32(read_usize(exe::league_get_table_row(group, i))));
        }
        let sub = runners_up_sub_league(l, group, ids, from.as_ptr() as usize, to.as_ptr() as usize);
        for j in 0..4 {
            if read_usize(exe::league_get_table_row(sub, j)) == runner {
                covered!("cx06_5 runner-up row copied");
                let row = runners_up_stage().table() + (k + 1) as usize * league_table_row::SIZE;
                core::ptr::copy_nonoverlapping((League(sub).table() + j as usize * league_table_row::SIZE) as *const u8, row as *mut u8, league_table_row::SIZE);
                write_u32(row + league_table_row::POSITION_HISTORY, 0);
                write_u32(row + league_table_row::H2H_ENTRIES, 0);
                break;
            }
        }
        if sub != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(sub) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
            destroy(sub, 1);
        }
        exe::crt_free(ids);
    }
    exe::league_sort_table(runners_up_stage(), 0);
}

/// Comparer for `euro_champ_qual_create_runners_up_stage`: it allocates the stage (it cannot run twice), so only the
/// original runs; the plan: the stage in its slot with 9 rows, `.promoted_count()` 1 and `.current_stage()` its index.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_create_runners_up_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_CREATE_RUNNERS_UP_STAGE)(this);
    let l = League(this);
    let index = read_u8(this + euro_champ_qual::RUNNERS_UP_STAGE) as i8 as isize as usize;
    let stage = League(read_usize(l.stages() + 4 * index));
    let ok = stage.addr() != 0 && stage.club_count() == 9 && l.promoted_count() == 1 && l.current_stage() == index;
    SCOREBOARD.record(ok, || format!("euro_champ_qual_create_runners_up_stage({:#x}): stage {:#x}, current stage {}", this, stage.addr(), l.current_stage() as i32));
}

/// Comparer for `euro_champ_qual_update_runners_up_table`: side by side on the runners-up table (its 9 rows); the
/// groups' sorts and the sub-leagues are the same on both sides.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_update_runners_up_table(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_UPDATE_RUNNERS_UP_TABLE);
    let l = League(this);
    let stage = League(read_usize(l.stages() + 4 * read_u8(this + euro_champ_qual::RUNNERS_UP_STAGE) as i8 as isize as usize));
    if stage.addr() == 0 || stage.table() == 0 {
        return o(this);
    }
    let regions = [(stage.table(), stage.club_count().clamp(0, 9) as usize * league_table_row::SIZE)];
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this), || euro_champ_qual_update_runners_up_table(this));
    SCOREBOARD.record(same, || format!("euro_champ_qual_update_runners_up_table({:#x}): {}", this, first_differences(&mo, &mr).join(", ")));
}

/// Builds the Euro 2000 qualifying groups and enters their 1998 and 1999 results (only in a game that starts in 1999,
/// from the constructor).
///
/// `euro_champ_qual::GROUP_FORMAT` 2 and an entrant list of 51 (`exe::crt_malloc`(0xcc); out of memory: the box at
/// line 0x7f9 and return), filled from 0. Each group of `EURO_2000_GROUPS` (the nation ids read from the keys at the
/// start; an empty slot or an absent nation, −1, is skipped) gives a team list of its national teams
/// (`national_team_of_id`; each is also added to the entrants): group 1 is the qualifiers' own table (`.club_count()`,
/// `exe::crt_malloc`; out of memory: the box at line 0x815 and return; `exe::league_init_table_row` for each row), the
/// others stages 0 to 7 (EuroChampQual::create_group_stage 0x57ed10 with the list and its size). Then the runners-up
/// stage (EuroChampQual::create_runners_up_stage 0x57f920), the predicted positions
/// (`comp_vtable::SET_PREDICTED_POSITIONS`), the entrant list freed and cleared (its count is kept), `active` 1, and every
/// result of `EURO_2000_RESULTS` in order (`euro_champ_qual_add_historic_fixture`).
/// Original: `EuroChampQual::create_groups_and_results` (0x580bd0, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_create_groups_and_results(this: usize) {
    let l = League(this);
    let ids: Vec<[i32; 6]> = EURO_2000_GROUPS.iter().map(|g| g.map(|key| key.map_or(-1, |k| read_i32(k)))).collect();
    write_u8(this + euro_champ_qual::GROUP_FORMAT, 2);
    write_u32(this + euro_champ_qual::ENTRY_POOL_COUNT, 0x33); // the entrant count
    let entrants = exe::crt_malloc(0xcc);
    write_usize(this + euro_champ_qual::ENTRY_POOL, entrants);
    if entrants == 0 {
        return show_error_at(0x9c4674, 0x7f9); // euro_champ_qual.cpp
    }
    write_u32(this + euro_champ_qual::ENTRY_POOL_COUNT, 0);
    for (g, group) in ids.iter().enumerate() {
        let mut teams = [0usize; 6];
        let mut n = 0i8;
        for &id in group {
            if id == -1 {
                continue;
            }
            teams[n as usize] = national_team_of_id(id as usize);
            n += 1;
            let count = read_u32(this + euro_champ_qual::ENTRY_POOL_COUNT);
            write_usize(read_usize(this + euro_champ_qual::ENTRY_POOL) + 4 * count as usize, national_team_of_id(id as usize));
            write_u32(this + euro_champ_qual::ENTRY_POOL_COUNT, count + 1);
        }
        if g == 0 {
            l.set_club_count(n as i16);
            let table = exe::crt_malloc((l.club_count() as i32 as u32).wrapping_mul(league_table_row::SIZE as u32));
            l.set_table(table);
            if table == 0 {
                return show_error_at(0x9c4674, 0x815);
            }
            let mut row = 0i8;
            while (row as i16) < l.club_count() {
                exe::league_init_table_row(this, row as u8 as u32, teams[row as usize], 0, 0);
                row += 1;
            }
        } else {
            let create_group_stage: unsafe extern "thiscall" fn(usize, u32, usize, u32) -> u32 = core::mem::transmute(FN_EUROCHAMPQUAL_CREATE_GROUP_STAGE); // EuroChampQual::create_group_stage
            create_group_stage(this, g as u32 - 1, teams.as_ptr() as usize, n as i16 as u16 as u32);
        }
    }
    covered!("cx06_15 euro 2000 groups");
    let create_runners_up_stage: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_EUROCHAMPQUAL_CREATE_RUNNERS_UP_STAGE); // EuroChampQual::create_runners_up_stage
    create_runners_up_stage(this);
    let predicted: unsafe extern "thiscall" fn(usize) = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::SET_PREDICTED_POSITIONS));
    predicted(this);
    exe::crt_free(read_usize(this + euro_champ_qual::ENTRY_POOL));
    write_usize(this + euro_champ_qual::ENTRY_POOL, 0);
    l.set_active(1);
    for f in EURO_2000_RESULTS.iter() {
        euro_champ_qual_add_historic_fixture(this, f.stage as u8 as u32, f.day as u32, f.month as u32, f.year as u32, read_u32(f.home), f.home_goals as u32,
            read_u32(f.away), f.away_goals as u32);
    }
}

/// Adds one past qualifying fixture of the 1998 edition and, when it was played before the game start, its result.
///
/// The stage must exist: with no stage vector, a stage after `.current_stage()` or a missing stage, the box at line 0x936;
/// a year other than 1998 or 1999 or a stage outside −1..7, the box at line 0x93d; nothing else then. The fixture
/// record: the competition and its id, the season `year()`, round name 0, the round prefix (the stage id of the stage,
/// `league::STAGE_ID`), the category, the draw and tie rules, the stage index, the squad rules (the named substitutes and
/// the substitutions of the qualifiers, `league::SUBSTITUTES_NAMED` and `SUBSTITUTIONS_ALLOWED`), the goals, the
/// half-time, extra-time, penalty and aggregate bytes 0xff, the match statistics slot −1, the result marks 0, the stage
/// byte 0xff, the side marks 1, the date (Date::Date `exe::date_date_549f70` with the day, the month, the year and −1)
/// also as the next round's date, round number 0, the time slice 1 on Fridays and Saturdays (`exe::date_get_weekday` 5
/// or 6) and 2 otherwise, the two national teams (`national_team_of_id`) and their ids; the venue
/// (Stadium::set_fixture_venue `exe::stadium_set_fixture_venue` on `G_STADIUM` with 0, the fixture, −1). A fixture dated
/// after the game start (`G_GAME_START_DATE`) is unplayed (both goals 0xff). The fixture goes to the fixture manager
/// (`exe::fixture_manager_add_fixture` with 1); a played one is added as a result (`comp_vtable::ADD_RESULT` with 0) and
/// its group sorted (`exe::league_sort_table`); either way the runners-up table is rebuilt
/// (EuroChampQual::update_runners_up_table 0x57fa10).
///
/// Defect of the original: the referee word (`fixture::REFEREE`), the neutral-venue and flag bytes
/// (`fixture::NEUTRAL_VENUE`, `fixture::FLAGS`, unless the venue routine writes them) and the top 4 bits of the squad
/// rules keep what the stack held; the copy's record starts at zero.
/// Original: `EuroChampQual::add_historic_fixture` (0x582ef0, euro_champ_qual.cpp, thiscall, ret 0x20).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_add_historic_fixture(this: usize, stage: u32, day: u32, month: u32, year: u32, home: u32, home_goals: u32, away: u32,
    away_goals: u32) {
    let l = League(this);
    let stage = stage as u8 as i8;
    let stage_of = |s: i8| read_usize(l.stages() + 4 * s as isize as usize);
    if l.stages() == 0 || stage as i32 > l.current_stage() as i32 || (stage != -1 && stage_of(stage) == 0) {
        return show_error_at(0x9c4674, 0x936); // euro_champ_qual.cpp
    }
    if !(0x7ce..=0x7cf).contains(&(year as u16)) || !(-1..=7).contains(&stage) {
        return show_error_at(0x9c4674, 0x93d);
    }
    let mut record = [0u8; fixture::SIZE];
    let f = record.as_mut_ptr() as usize;
    let squad = (l.substitutes_named() & 0xf) as u16 | (((l.substitutions_allowed() & 0xf) as u16) << 4);
    write_u16(f + fixture::SQUAD_RULES, squad);
    write_usize(f + fixture::COMPETITION, l.competition().addr());
    write_u32(f + fixture::COMP_ID, read_u32(l.competition().addr()));
    write_i16(f + fixture::SEASON_YEAR, l.year());
    write_u16(f + fixture::ROUND_NAME, 0);
    let prefix = if stage == -1 { l.stage_id() } else { League(stage_of(stage)).stage_id() };
    write_u16(f + fixture::ROUND_PREFIX, prefix as u16);
    write_u8(f + fixture::CATEGORY, l.match_category());
    write_u16(f + fixture::ROUND_DRAW_RULES, l.round_draw_rules() as u16);
    write_u16(f + fixture::TIE_RULES, l.match_rules() as u16);
    write_u8(f + fixture::HOME_GOALS, home_goals as u8);
    write_u8(f + fixture::STAGE_INDEX, stage as u8);
    write_u8(f + fixture::AWAY_GOALS, away_goals as u8);
    for b in fixture::HOME_GOALS_HALF_TIME..=fixture::AWAY_AGGREGATE {
        write_u8(f + b, 0xff);
    }
    write_i32(f + fixture::MATCH_STATS_SLOT, -1);
    write_u8(f + fixture::HOME_RESULT_MARK, 0);
    write_u8(f + fixture::AWAY_RESULT_MARK, 0);
    write_u8(f + fixture::STAGE, 0xff);
    write_u8(f + fixture::HOME_SIDE_MARK, 1);
    write_u8(f + fixture::AWAY_SIDE_MARK, 1);
    let mut date = [0u16; 4];
    exe::date_date_549f70(&mut date, day, month, year, 0xffff_ffff);
    write_u16(f + fixture::DAY, date[0]);
    write_u16(f + fixture::YEAR, date[1]);
    let weekday = exe::date_get_weekday(date.as_ptr() as usize) as u16;
    let weekend = weekday == 5 || exe::date_get_weekday(date.as_ptr() as usize) as u16 == 6;
    write_u8(f + fixture::TIME_SLICE, if weekend { 1 } else { 2 });
    write_u16(f + fixture::NEXT_ROUND_DAY, date[0]);
    write_u16(f + fixture::NEXT_ROUND_YEAR, date[1]);
    write_u16(f + fixture::ROUND_NUMBER, 0);
    let (home_team, away_team) = (national_team_of_id(home as usize), national_team_of_id(away as usize));
    write_usize(f + fixture::HOME_CLUB, home_team);
    write_usize(f + fixture::AWAY_CLUB, away_team);
    write_u32(f + fixture::HOME_CLUB_ID, read_u32(home_team));
    write_u32(f + fixture::AWAY_CLUB_ID, read_u32(away_team));
    exe::stadium_set_fixture_venue(read_usize(G_STADIUM), 0, f, 0xffff_ffffusize);
    let (start_day, start_year) = (read_i16(G_GAME_START_DATE), read_u16(G_GAME_START_DATE + 2));
    if start_year < date[1] || (start_year == date[1] && start_day < date[0] as i16) {
        covered!("cx06_15 fixture after the start");
        write_u8(f + fixture::HOME_GOALS, 0xff);
        write_u8(f + fixture::AWAY_GOALS, 0xff);
    }
    exe::fixture_manager_add_fixture(read_usize(G_FIXTURE_MANAGER), f, 1);
    if read_u8(f + fixture::HOME_GOALS) != 0xff {
        covered!("cx06_15 past result");
        let add_result: unsafe extern "thiscall" fn(usize, usize, u32) -> u32 = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::ADD_RESULT));
        add_result(this, f, 0);
        exe::league_sort_table(if read_u8(f + fixture::STAGE_INDEX) as i8 == -1 { this } else { stage_of(read_u8(f + fixture::STAGE_INDEX) as i8) }, 0);
    }
    let update_runners_up_table: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_EUROCHAMPQUAL_UPDATE_RUNNERS_UP_TABLE); // EuroChampQual::update_runners_up_table
    update_runners_up_table(this);
}

/// Comparer for `euro_champ_qual_create_groups_and_results`: it allocates the groups and enters fixtures (it cannot run
/// twice), so only the original runs; the plan: 9 groups (group 1 with its rows, stages 0 to 7) and `active` 1.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_create_groups_and_results(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_CREATE_GROUPS_AND_RESULTS)(this);
    let l = League(this);
    let ok = l.table() != 0 && (0..8).all(|g| read_usize(l.stages() + 4 * g) != 0) && l.active() == 1;
    SCOREBOARD.record(ok, || format!("euro_champ_qual_create_groups_and_results({:#x}): table {:#x}, active {}", this, l.table(), l.active()));
}

/// Comparer for `euro_champ_qual_add_historic_fixture`: it adds a fixture and a result (it cannot run twice), so only the
/// original runs.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_add_historic_fixture(this: usize, stage: u32, day: u32, month: u32, year: u32, home: u32, home_goals: u32,
    away: u32, away_goals: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32)>(IDX_EURO_CHAMP_QUAL_ADD_HISTORIC_FIXTURE)(this, stage, day, month, year, home, home_goals, away, away_goals)
}

/// The record of a group's runner-up against the top four of its group, built as a sub-league of their games.
///
/// SubLeague::SubLeague (`exe::crt_operator_new`(0xee) and `FN_SUBLEAGUE_SUBLEAGUE`, thiscall, ret 0x30): the 4 club
/// ids `ids`, −1, −1, the dates `from` and `to`, the competition id, the win and draw points, &tie-breaks, 9 × n × (n −
/// 1) (n = the group's `.club_count()`) and the stored group results (+0x10). Null if out of memory.
pub(crate) unsafe fn runners_up_sub_league(this: League, group: League, ids: usize, from: usize, to: usize) -> usize {
    #[allow(clippy::type_complexity)]
    let p = exe::crt_operator_new(0xee);
    if p == 0 {
        return 0;
    }
    let n = group.club_count() as i32;
    exe::new_subleague(p, 4, ids, -1, -1, from, to, read_i32(this.competition().addr()), this.win_points() as u32, this.draw_points() as u32, this.addr() + league::TIEBREAKS, (n.wrapping_sub(1).wrapping_mul(n).wrapping_mul(9)) as u32, read_usize(this.addr() + euro_champ_qual::STORED_RESULTS))
}

/// The Euro 2000 qualifying groups (the 1998 edition), group 1 first, by nation key (`None`: an empty slot).
pub(crate) const EURO_2000_GROUPS: [[Option<usize>; 6]; 9] = [
    [Some(KEY_NATION_ITALY), Some(KEY_NATION_DENMARK), Some(KEY_NATION_SWITZERLAND), Some(KEY_NATION_WALES), Some(KEY_NATION_BELARUS), None],
    [Some(KEY_NATION_NORWAY), Some(KEY_NATION_SLOVENIA), Some(KEY_NATION_LATVIA), Some(KEY_NATION_GREECE), Some(KEY_NATION_GEORGIA), Some(KEY_NATION_ALBANIA)],
    [Some(KEY_NATION_GERMANY), Some(KEY_NATION_TURKEY), Some(KEY_NATION_FINLAND), Some(KEY_NATION_NORTHERN_IRELAND), Some(KEY_NATION_MOLDOVA), None],
    [Some(KEY_NATION_UKRAINE), Some(KEY_NATION_RUSSIA), Some(KEY_NATION_FRANCE), Some(KEY_NATION_ICELAND), Some(KEY_NATION_ARMENIA), Some(KEY_NATION_ANDORRA)],
    [Some(KEY_NATION_SWEDEN), Some(KEY_NATION_POLAND), Some(KEY_NATION_ENGLAND), Some(KEY_NATION_BULGARIA), Some(KEY_NATION_LUXEMBOURG), None],
    [Some(KEY_NATION_SPAIN), Some(KEY_NATION_ISRAEL), Some(KEY_NATION_AUSTRIA), Some(KEY_NATION_CYPRUS), Some(KEY_NATION_SAN_MARINO), None],
    [Some(KEY_NATION_PORTUGAL), Some(KEY_NATION_ROMANIA), Some(KEY_NATION_SLOVAKIA), Some(KEY_NATION_HUNGARY), Some(KEY_NATION_AZERBAIJAN), Some(KEY_NATION_LIECHTENSTEIN)],
    [Some(KEY_NATION_YUGOSLAVIA), Some(KEY_NATION_REPUBLIC_OF_IRELAND), Some(KEY_NATION_FYR_OF_MACEDONIA), Some(KEY_NATION_CROATIA), Some(KEY_NATION_MALTA), None],
    [Some(KEY_NATION_CZECH_REPUBLIC), Some(KEY_NATION_SCOTLAND), Some(KEY_NATION_BOSNIA_HERZEGOVINA), Some(KEY_NATION_LITHUANIA), Some(KEY_NATION_ESTONIA), Some(KEY_NATION_FAROE_ISLANDS)],
];

/// The Euro 2000 qualifying results entered at the start of a 1999 game, in the original's order (`hf`: the stage, -1
/// for group 1; the day; the month from 0 = January; the year; the home nation and goals; the away nation and goals).
pub(crate) const EURO_2000_RESULTS: [HistoricFixture; 220] = [
    hf(-1, 5, 8, 1998, KEY_NATION_WALES, 0, KEY_NATION_ITALY, 2), hf(-1, 5, 8, 1998, KEY_NATION_BELARUS, 0, KEY_NATION_DENMARK, 0),
    hf(-1, 10, 9, 1998, KEY_NATION_DENMARK, 1, KEY_NATION_WALES, 2), hf(-1, 10, 9, 1998, KEY_NATION_ITALY, 2, KEY_NATION_SWITZERLAND, 0),
    hf(-1, 14, 9, 1998, KEY_NATION_WALES, 3, KEY_NATION_BELARUS, 2), hf(-1, 14, 9, 1998, KEY_NATION_SWITZERLAND, 1, KEY_NATION_DENMARK, 1),
    hf(-1, 27, 2, 1999, KEY_NATION_BELARUS, 0, KEY_NATION_SWITZERLAND, 1), hf(-1, 27, 2, 1999, KEY_NATION_DENMARK, 1, KEY_NATION_ITALY, 2),
    hf(-1, 31, 2, 1999, KEY_NATION_SWITZERLAND, 2, KEY_NATION_WALES, 0), hf(-1, 31, 2, 1999, KEY_NATION_ITALY, 1, KEY_NATION_BELARUS, 1),
    hf(-1, 5, 5, 1999, KEY_NATION_DENMARK, 1, KEY_NATION_BELARUS, 0), hf(-1, 5, 5, 1999, KEY_NATION_ITALY, 4, KEY_NATION_WALES, 0),
    hf(-1, 9, 5, 1999, KEY_NATION_WALES, 0, KEY_NATION_DENMARK, 2), hf(-1, 9, 5, 1999, KEY_NATION_SWITZERLAND, 0, KEY_NATION_ITALY, 0),
    hf(-1, 4, 8, 1999, KEY_NATION_BELARUS, 1, KEY_NATION_WALES, 2), hf(-1, 4, 8, 1999, KEY_NATION_DENMARK, 2, KEY_NATION_SWITZERLAND, 1),
    hf(-1, 8, 8, 1999, KEY_NATION_ITALY, 2, KEY_NATION_DENMARK, 3), hf(-1, 8, 8, 1999, KEY_NATION_SWITZERLAND, 2, KEY_NATION_BELARUS, 0),
    hf(-1, 9, 9, 1999, KEY_NATION_BELARUS, 0, KEY_NATION_ITALY, 0), hf(-1, 9, 9, 1999, KEY_NATION_WALES, 0, KEY_NATION_SWITZERLAND, 2),
    hf(0, 5, 8, 1998, KEY_NATION_GEORGIA, 1, KEY_NATION_ALBANIA, 0), hf(0, 6, 8, 1998, KEY_NATION_GREECE, 2, KEY_NATION_SLOVENIA, 2),
    hf(0, 6, 8, 1998, KEY_NATION_NORWAY, 1, KEY_NATION_LATVIA, 3), hf(0, 10, 9, 1998, KEY_NATION_LATVIA, 1, KEY_NATION_GEORGIA, 0),
    hf(0, 10, 9, 1998, KEY_NATION_SLOVENIA, 1, KEY_NATION_NORWAY, 2), hf(0, 14, 9, 1998, KEY_NATION_GREECE, 3, KEY_NATION_GEORGIA, 0),
    hf(0, 14, 9, 1998, KEY_NATION_NORWAY, 2, KEY_NATION_ALBANIA, 2), hf(0, 14, 9, 1998, KEY_NATION_SLOVENIA, 1, KEY_NATION_LATVIA, 0),
    hf(0, 18, 10, 1998, KEY_NATION_ALBANIA, 0, KEY_NATION_GREECE, 0), hf(0, 27, 2, 1999, KEY_NATION_GREECE, 0, KEY_NATION_NORWAY, 2),
    hf(0, 27, 2, 1999, KEY_NATION_GEORGIA, 1, KEY_NATION_SLOVENIA, 1), hf(0, 31, 2, 1999, KEY_NATION_LATVIA, 0, KEY_NATION_GREECE, 0),
    hf(0, 28, 3, 1999, KEY_NATION_LATVIA, 0, KEY_NATION_ALBANIA, 0), hf(0, 28, 3, 1999, KEY_NATION_GEORGIA, 1, KEY_NATION_NORWAY, 4),
    hf(0, 30, 4, 1999, KEY_NATION_NORWAY, 1, KEY_NATION_GEORGIA, 0), hf(0, 5, 5, 1999, KEY_NATION_ALBANIA, 1, KEY_NATION_NORWAY, 2),
    hf(0, 5, 5, 1999, KEY_NATION_LATVIA, 1, KEY_NATION_SLOVENIA, 2), hf(0, 5, 5, 1999, KEY_NATION_GEORGIA, 1, KEY_NATION_GREECE, 2),
    hf(0, 9, 5, 1999, KEY_NATION_ALBANIA, 0, KEY_NATION_SLOVENIA, 1), hf(0, 9, 5, 1999, KEY_NATION_GREECE, 1, KEY_NATION_LATVIA, 2),
    hf(0, 18, 7, 1999, KEY_NATION_SLOVENIA, 2, KEY_NATION_ALBANIA, 0), hf(0, 4, 8, 1999, KEY_NATION_ALBANIA, 3, KEY_NATION_LATVIA, 3),
    hf(0, 4, 8, 1999, KEY_NATION_SLOVENIA, 2, KEY_NATION_GEORGIA, 1), hf(0, 4, 8, 1999, KEY_NATION_NORWAY, 1, KEY_NATION_GREECE, 0),
    hf(0, 8, 8, 1999, KEY_NATION_GEORGIA, 2, KEY_NATION_LATVIA, 2), hf(0, 8, 8, 1999, KEY_NATION_NORWAY, 4, KEY_NATION_SLOVENIA, 0),
    hf(0, 8, 8, 1999, KEY_NATION_GREECE, 2, KEY_NATION_ALBANIA, 0), hf(0, 9, 9, 1999, KEY_NATION_SLOVENIA, 0, KEY_NATION_GREECE, 3),
    hf(0, 9, 9, 1999, KEY_NATION_LATVIA, 1, KEY_NATION_NORWAY, 2), hf(0, 9, 9, 1999, KEY_NATION_ALBANIA, 2, KEY_NATION_GEORGIA, 1),
    hf(1, 5, 8, 1998, KEY_NATION_FINLAND, 3, KEY_NATION_MOLDOVA, 2), hf(1, 5, 8, 1998, KEY_NATION_TURKEY, 3, KEY_NATION_NORTHERN_IRELAND, 0),
    hf(1, 10, 9, 1998, KEY_NATION_NORTHERN_IRELAND, 1, KEY_NATION_FINLAND, 0), hf(1, 10, 9, 1998, KEY_NATION_TURKEY, 1, KEY_NATION_GERMANY, 0),
    hf(1, 14, 9, 1998, KEY_NATION_TURKEY, 1, KEY_NATION_FINLAND, 3), hf(1, 14, 9, 1998, KEY_NATION_MOLDOVA, 1, KEY_NATION_GERMANY, 3),
    hf(1, 18, 10, 1998, KEY_NATION_NORTHERN_IRELAND, 2, KEY_NATION_MOLDOVA, 2), hf(1, 27, 2, 1999, KEY_NATION_NORTHERN_IRELAND, 0, KEY_NATION_GERMANY, 3),
    hf(1, 27, 2, 1999, KEY_NATION_TURKEY, 2, KEY_NATION_MOLDOVA, 0), hf(1, 31, 2, 1999, KEY_NATION_MOLDOVA, 0, KEY_NATION_NORTHERN_IRELAND, 0),
    hf(1, 31, 2, 1999, KEY_NATION_GERMANY, 2, KEY_NATION_FINLAND, 0), hf(1, 4, 5, 1999, KEY_NATION_GERMANY, 6, KEY_NATION_MOLDOVA, 1),
    hf(1, 5, 5, 1999, KEY_NATION_FINLAND, 2, KEY_NATION_TURKEY, 4), hf(1, 9, 5, 1999, KEY_NATION_MOLDOVA, 0, KEY_NATION_FINLAND, 0),
    hf(1, 4, 8, 1999, KEY_NATION_NORTHERN_IRELAND, 0, KEY_NATION_TURKEY, 3), hf(1, 4, 8, 1999, KEY_NATION_FINLAND, 1, KEY_NATION_GERMANY, 2),
    hf(1, 8, 8, 1999, KEY_NATION_GERMANY, 4, KEY_NATION_NORTHERN_IRELAND, 0), hf(1, 8, 8, 1999, KEY_NATION_MOLDOVA, 1, KEY_NATION_TURKEY, 1),
    hf(1, 9, 9, 1999, KEY_NATION_FINLAND, 4, KEY_NATION_NORTHERN_IRELAND, 1), hf(1, 9, 9, 1999, KEY_NATION_GERMANY, 0, KEY_NATION_TURKEY, 0),
    hf(2, 5, 8, 1998, KEY_NATION_ARMENIA, 3, KEY_NATION_ANDORRA, 1), hf(2, 5, 8, 1998, KEY_NATION_ICELAND, 1, KEY_NATION_FRANCE, 1),
    hf(2, 5, 8, 1998, KEY_NATION_UKRAINE, 3, KEY_NATION_RUSSIA, 2), hf(2, 10, 9, 1998, KEY_NATION_ANDORRA, 0, KEY_NATION_UKRAINE, 2),
    hf(2, 10, 9, 1998, KEY_NATION_ARMENIA, 0, KEY_NATION_ICELAND, 0), hf(2, 10, 9, 1998, KEY_NATION_RUSSIA, 2, KEY_NATION_FRANCE, 3),
    hf(2, 14, 9, 1998, KEY_NATION_ICELAND, 1, KEY_NATION_RUSSIA, 0), hf(2, 14, 9, 1998, KEY_NATION_UKRAINE, 2, KEY_NATION_ARMENIA, 0),
    hf(2, 14, 9, 1998, KEY_NATION_FRANCE, 2, KEY_NATION_ANDORRA, 0), hf(2, 27, 2, 1999, KEY_NATION_ANDORRA, 0, KEY_NATION_ICELAND, 2),
    hf(2, 27, 2, 1999, KEY_NATION_ARMENIA, 0, KEY_NATION_RUSSIA, 3), hf(2, 27, 2, 1999, KEY_NATION_FRANCE, 0, KEY_NATION_UKRAINE, 0),
    hf(2, 31, 2, 1999, KEY_NATION_RUSSIA, 6, KEY_NATION_ANDORRA, 1), hf(2, 31, 2, 1999, KEY_NATION_UKRAINE, 1, KEY_NATION_ICELAND, 1),
    hf(2, 31, 2, 1999, KEY_NATION_FRANCE, 2, KEY_NATION_ARMENIA, 0), hf(2, 5, 5, 1999, KEY_NATION_ICELAND, 2, KEY_NATION_ARMENIA, 0),
    hf(2, 5, 5, 1999, KEY_NATION_UKRAINE, 4, KEY_NATION_ANDORRA, 0), hf(2, 5, 5, 1999, KEY_NATION_FRANCE, 2, KEY_NATION_RUSSIA, 3),
    hf(2, 9, 5, 1999, KEY_NATION_RUSSIA, 1, KEY_NATION_ICELAND, 0), hf(2, 9, 5, 1999, KEY_NATION_ARMENIA, 0, KEY_NATION_UKRAINE, 0),
    hf(2, 9, 5, 1999, KEY_NATION_ANDORRA, 0, KEY_NATION_FRANCE, 1), hf(2, 4, 8, 1999, KEY_NATION_UKRAINE, 0, KEY_NATION_FRANCE, 0),
    hf(2, 4, 8, 1999, KEY_NATION_RUSSIA, 2, KEY_NATION_ARMENIA, 0), hf(2, 4, 8, 1999, KEY_NATION_ICELAND, 3, KEY_NATION_ANDORRA, 0),
    hf(2, 8, 8, 1999, KEY_NATION_ARMENIA, 2, KEY_NATION_FRANCE, 3), hf(2, 8, 8, 1999, KEY_NATION_ICELAND, 0, KEY_NATION_UKRAINE, 1),
    hf(2, 8, 8, 1999, KEY_NATION_ANDORRA, 1, KEY_NATION_RUSSIA, 2), hf(2, 9, 9, 1999, KEY_NATION_FRANCE, 3, KEY_NATION_ICELAND, 2),
    hf(2, 9, 9, 1999, KEY_NATION_RUSSIA, 1, KEY_NATION_UKRAINE, 1), hf(2, 9, 9, 1999, KEY_NATION_ANDORRA, 0, KEY_NATION_ARMENIA, 3),
    hf(3, 5, 8, 1998, KEY_NATION_SWEDEN, 2, KEY_NATION_ENGLAND, 1), hf(3, 6, 8, 1998, KEY_NATION_BULGARIA, 0, KEY_NATION_POLAND, 3),
    hf(3, 10, 9, 1998, KEY_NATION_ENGLAND, 0, KEY_NATION_BULGARIA, 0), hf(3, 10, 9, 1998, KEY_NATION_POLAND, 3, KEY_NATION_LUXEMBOURG, 0),
    hf(3, 14, 9, 1998, KEY_NATION_BULGARIA, 0, KEY_NATION_SWEDEN, 1), hf(3, 14, 9, 1998, KEY_NATION_LUXEMBOURG, 0, KEY_NATION_ENGLAND, 3),
    hf(3, 27, 2, 1999, KEY_NATION_ENGLAND, 3, KEY_NATION_POLAND, 1), hf(3, 27, 2, 1999, KEY_NATION_SWEDEN, 2, KEY_NATION_LUXEMBOURG, 0),
    hf(3, 31, 2, 1999, KEY_NATION_LUXEMBOURG, 0, KEY_NATION_BULGARIA, 2), hf(3, 31, 2, 1999, KEY_NATION_POLAND, 0, KEY_NATION_SWEDEN, 1),
    hf(3, 4, 5, 1999, KEY_NATION_POLAND, 2, KEY_NATION_BULGARIA, 0), hf(3, 5, 5, 1999, KEY_NATION_ENGLAND, 0, KEY_NATION_SWEDEN, 0),
    hf(3, 9, 5, 1999, KEY_NATION_BULGARIA, 1, KEY_NATION_ENGLAND, 1), hf(3, 9, 5, 1999, KEY_NATION_LUXEMBOURG, 2, KEY_NATION_POLAND, 3),
    hf(3, 4, 8, 1999, KEY_NATION_SWEDEN, 1, KEY_NATION_BULGARIA, 0), hf(3, 4, 8, 1999, KEY_NATION_ENGLAND, 6, KEY_NATION_LUXEMBOURG, 0),
    hf(3, 8, 8, 1999, KEY_NATION_POLAND, 0, KEY_NATION_ENGLAND, 0), hf(3, 8, 8, 1999, KEY_NATION_LUXEMBOURG, 0, KEY_NATION_SWEDEN, 1),
    hf(3, 9, 9, 1999, KEY_NATION_SWEDEN, 2, KEY_NATION_POLAND, 0), hf(3, 10, 9, 1999, KEY_NATION_BULGARIA, 3, KEY_NATION_LUXEMBOURG, 0),
    hf(4, 5, 8, 1998, KEY_NATION_AUSTRIA, 1, KEY_NATION_ISRAEL, 1), hf(4, 5, 8, 1998, KEY_NATION_CYPRUS, 3, KEY_NATION_SPAIN, 2),
    hf(4, 10, 9, 1998, KEY_NATION_CYPRUS, 0, KEY_NATION_AUSTRIA, 3), hf(4, 10, 9, 1998, KEY_NATION_SAN_MARINO, 0, KEY_NATION_ISRAEL, 5),
    hf(4, 14, 9, 1998, KEY_NATION_SAN_MARINO, 1, KEY_NATION_AUSTRIA, 4), hf(4, 14, 9, 1998, KEY_NATION_ISRAEL, 1, KEY_NATION_SPAIN, 2),
    hf(4, 18, 10, 1998, KEY_NATION_SAN_MARINO, 0, KEY_NATION_CYPRUS, 1), hf(4, 10, 1, 1999, KEY_NATION_CYPRUS, 4, KEY_NATION_SAN_MARINO, 0),
    hf(4, 27, 2, 1999, KEY_NATION_SPAIN, 9, KEY_NATION_AUSTRIA, 0), hf(4, 28, 2, 1999, KEY_NATION_ISRAEL, 3, KEY_NATION_CYPRUS, 0),
    hf(4, 31, 2, 1999, KEY_NATION_SAN_MARINO, 0, KEY_NATION_SPAIN, 6), hf(4, 28, 3, 1999, KEY_NATION_AUSTRIA, 7, KEY_NATION_SAN_MARINO, 0),
    hf(4, 5, 5, 1999, KEY_NATION_SPAIN, 9, KEY_NATION_SAN_MARINO, 0), hf(4, 6, 5, 1999, KEY_NATION_ISRAEL, 5, KEY_NATION_AUSTRIA, 0),
    hf(4, 4, 8, 1999, KEY_NATION_AUSTRIA, 1, KEY_NATION_SPAIN, 3), hf(4, 5, 8, 1999, KEY_NATION_CYPRUS, 3, KEY_NATION_ISRAEL, 2),
    hf(4, 8, 8, 1999, KEY_NATION_SPAIN, 8, KEY_NATION_CYPRUS, 0), hf(4, 8, 8, 1999, KEY_NATION_ISRAEL, 8, KEY_NATION_SAN_MARINO, 0),
    hf(4, 9, 9, 1999, KEY_NATION_SPAIN, 3, KEY_NATION_ISRAEL, 0), hf(4, 10, 9, 1999, KEY_NATION_AUSTRIA, 3, KEY_NATION_CYPRUS, 1),
    hf(5, 2, 8, 1998, KEY_NATION_ROMANIA, 7, KEY_NATION_LIECHTENSTEIN, 0), hf(5, 5, 8, 1998, KEY_NATION_SLOVAKIA, 3, KEY_NATION_AZERBAIJAN, 0),
    hf(5, 6, 8, 1998, KEY_NATION_HUNGARY, 1, KEY_NATION_PORTUGAL, 3), hf(5, 10, 9, 1998, KEY_NATION_LIECHTENSTEIN, 0, KEY_NATION_SLOVAKIA, 4),
    hf(5, 10, 9, 1998, KEY_NATION_AZERBAIJAN, 0, KEY_NATION_HUNGARY, 4), hf(5, 10, 9, 1998, KEY_NATION_PORTUGAL, 0, KEY_NATION_ROMANIA, 1),
    hf(5, 14, 9, 1998, KEY_NATION_LIECHTENSTEIN, 2, KEY_NATION_AZERBAIJAN, 1), hf(5, 14, 9, 1998, KEY_NATION_HUNGARY, 1, KEY_NATION_ROMANIA, 1),
    hf(5, 14, 9, 1998, KEY_NATION_SLOVAKIA, 0, KEY_NATION_PORTUGAL, 3), hf(5, 26, 2, 1999, KEY_NATION_PORTUGAL, 7, KEY_NATION_AZERBAIJAN, 0),
    hf(5, 27, 2, 1999, KEY_NATION_HUNGARY, 5, KEY_NATION_LIECHTENSTEIN, 0), hf(5, 27, 2, 1999, KEY_NATION_ROMANIA, 0, KEY_NATION_SLOVAKIA, 0),
    hf(5, 31, 2, 1999, KEY_NATION_SLOVAKIA, 0, KEY_NATION_HUNGARY, 0), hf(5, 31, 2, 1999, KEY_NATION_AZERBAIJAN, 0, KEY_NATION_ROMANIA, 1),
    hf(5, 31, 2, 1999, KEY_NATION_LIECHTENSTEIN, 0, KEY_NATION_PORTUGAL, 5), hf(5, 5, 5, 1999, KEY_NATION_AZERBAIJAN, 4, KEY_NATION_LIECHTENSTEIN, 0),
    hf(5, 5, 5, 1999, KEY_NATION_PORTUGAL, 1, KEY_NATION_SLOVAKIA, 0), hf(5, 5, 5, 1999, KEY_NATION_ROMANIA, 2, KEY_NATION_HUNGARY, 0),
    hf(5, 9, 5, 1999, KEY_NATION_HUNGARY, 0, KEY_NATION_SLOVAKIA, 1), hf(5, 9, 5, 1999, KEY_NATION_PORTUGAL, 8, KEY_NATION_LIECHTENSTEIN, 0),
    hf(5, 9, 5, 1999, KEY_NATION_ROMANIA, 4, KEY_NATION_AZERBAIJAN, 0), hf(5, 3, 8, 1999, KEY_NATION_AZERBAIJAN, 1, KEY_NATION_PORTUGAL, 1),
    hf(5, 4, 8, 1999, KEY_NATION_LIECHTENSTEIN, 0, KEY_NATION_HUNGARY, 0), hf(5, 4, 8, 1999, KEY_NATION_SLOVAKIA, 1, KEY_NATION_ROMANIA, 5),
    hf(5, 8, 8, 1999, KEY_NATION_SLOVAKIA, 2, KEY_NATION_LIECHTENSTEIN, 0), hf(5, 8, 8, 1999, KEY_NATION_ROMANIA, 1, KEY_NATION_PORTUGAL, 1),
    hf(5, 8, 8, 1999, KEY_NATION_HUNGARY, 3, KEY_NATION_AZERBAIJAN, 0), hf(5, 9, 9, 1999, KEY_NATION_LIECHTENSTEIN, 0, KEY_NATION_ROMANIA, 3),
    hf(5, 9, 9, 1999, KEY_NATION_AZERBAIJAN, 0, KEY_NATION_SLOVAKIA, 1), hf(5, 10, 9, 1999, KEY_NATION_PORTUGAL, 3, KEY_NATION_HUNGARY, 0),
    hf(6, 5, 8, 1998, KEY_NATION_REPUBLIC_OF_IRELAND, 2, KEY_NATION_CROATIA, 0), hf(6, 6, 8, 1998, KEY_NATION_FYR_OF_MACEDONIA, 4, KEY_NATION_MALTA, 0),
    hf(6, 10, 9, 1998, KEY_NATION_MALTA, 1, KEY_NATION_CROATIA, 4), hf(6, 14, 9, 1998, KEY_NATION_CROATIA, 3, KEY_NATION_FYR_OF_MACEDONIA, 2),
    hf(6, 14, 9, 1998, KEY_NATION_REPUBLIC_OF_IRELAND, 5, KEY_NATION_MALTA, 0), hf(6, 18, 10, 1998, KEY_NATION_YUGOSLAVIA, 1, KEY_NATION_REPUBLIC_OF_IRELAND, 0),
    hf(6, 18, 10, 1998, KEY_NATION_MALTA, 1, KEY_NATION_FYR_OF_MACEDONIA, 2), hf(6, 10, 1, 1999, KEY_NATION_MALTA, 0, KEY_NATION_YUGOSLAVIA, 3),
    hf(6, 5, 5, 1999, KEY_NATION_FYR_OF_MACEDONIA, 1, KEY_NATION_CROATIA, 1), hf(6, 8, 5, 1999, KEY_NATION_YUGOSLAVIA, 4, KEY_NATION_MALTA, 1),
    hf(6, 9, 5, 1999, KEY_NATION_REPUBLIC_OF_IRELAND, 1, KEY_NATION_FYR_OF_MACEDONIA, 0), hf(6, 18, 7, 1999, KEY_NATION_YUGOSLAVIA, 0, KEY_NATION_CROATIA, 0),
    hf(6, 21, 7, 1999, KEY_NATION_CROATIA, 2, KEY_NATION_MALTA, 1), hf(6, 1, 8, 1999, KEY_NATION_REPUBLIC_OF_IRELAND, 2, KEY_NATION_YUGOSLAVIA, 1),
    hf(6, 4, 8, 1999, KEY_NATION_CROATIA, 1, KEY_NATION_REPUBLIC_OF_IRELAND, 0), hf(6, 4, 8, 1999, KEY_NATION_YUGOSLAVIA, 3, KEY_NATION_FYR_OF_MACEDONIA, 1),
    hf(6, 8, 8, 1999, KEY_NATION_MALTA, 2, KEY_NATION_REPUBLIC_OF_IRELAND, 3), hf(6, 8, 8, 1999, KEY_NATION_FYR_OF_MACEDONIA, 2, KEY_NATION_YUGOSLAVIA, 4),
    hf(6, 10, 9, 1999, KEY_NATION_CROATIA, 2, KEY_NATION_YUGOSLAVIA, 2), hf(6, 10, 9, 1999, KEY_NATION_FYR_OF_MACEDONIA, 1, KEY_NATION_REPUBLIC_OF_IRELAND, 1),
    hf(7, 4, 5, 1998, KEY_NATION_ESTONIA, 5, KEY_NATION_FAROE_ISLANDS, 0), hf(7, 19, 7, 1998, KEY_NATION_BOSNIA_HERZEGOVINA, 1, KEY_NATION_FAROE_ISLANDS, 0),
    hf(7, 5, 8, 1998, KEY_NATION_LITHUANIA, 0, KEY_NATION_SCOTLAND, 0), hf(7, 5, 8, 1998, KEY_NATION_BOSNIA_HERZEGOVINA, 1, KEY_NATION_ESTONIA, 1),
    hf(7, 6, 8, 1998, KEY_NATION_FAROE_ISLANDS, 0, KEY_NATION_CZECH_REPUBLIC, 1), hf(7, 10, 9, 1998, KEY_NATION_SCOTLAND, 3, KEY_NATION_ESTONIA, 2),
    hf(7, 10, 9, 1998, KEY_NATION_BOSNIA_HERZEGOVINA, 1, KEY_NATION_CZECH_REPUBLIC, 3), hf(7, 10, 9, 1998, KEY_NATION_LITHUANIA, 0, KEY_NATION_FAROE_ISLANDS, 0),
    hf(7, 14, 9, 1998, KEY_NATION_CZECH_REPUBLIC, 4, KEY_NATION_ESTONIA, 1), hf(7, 14, 9, 1998, KEY_NATION_SCOTLAND, 2, KEY_NATION_FAROE_ISLANDS, 1),
    hf(7, 14, 9, 1998, KEY_NATION_LITHUANIA, 4, KEY_NATION_BOSNIA_HERZEGOVINA, 2), hf(7, 27, 2, 1999, KEY_NATION_CZECH_REPUBLIC, 2, KEY_NATION_LITHUANIA, 0),
    hf(7, 31, 2, 1999, KEY_NATION_LITHUANIA, 1, KEY_NATION_ESTONIA, 2), hf(7, 31, 2, 1999, KEY_NATION_SCOTLAND, 1, KEY_NATION_CZECH_REPUBLIC, 2),
    hf(7, 5, 5, 1999, KEY_NATION_FAROE_ISLANDS, 1, KEY_NATION_SCOTLAND, 1), hf(7, 5, 5, 1999, KEY_NATION_ESTONIA, 0, KEY_NATION_CZECH_REPUBLIC, 2),
    hf(7, 5, 5, 1999, KEY_NATION_BOSNIA_HERZEGOVINA, 2, KEY_NATION_LITHUANIA, 0), hf(7, 9, 5, 1999, KEY_NATION_FAROE_ISLANDS, 2, KEY_NATION_BOSNIA_HERZEGOVINA, 2),
    hf(7, 9, 5, 1999, KEY_NATION_ESTONIA, 1, KEY_NATION_LITHUANIA, 2), hf(7, 9, 5, 1999, KEY_NATION_CZECH_REPUBLIC, 3, KEY_NATION_SCOTLAND, 2),
    hf(7, 4, 8, 1999, KEY_NATION_BOSNIA_HERZEGOVINA, 1, KEY_NATION_SCOTLAND, 2), hf(7, 4, 8, 1999, KEY_NATION_FAROE_ISLANDS, 0, KEY_NATION_ESTONIA, 2),
    hf(7, 4, 8, 1999, KEY_NATION_LITHUANIA, 0, KEY_NATION_CZECH_REPUBLIC, 4), hf(7, 8, 8, 1999, KEY_NATION_ESTONIA, 0, KEY_NATION_SCOTLAND, 0),
    hf(7, 8, 8, 1999, KEY_NATION_FAROE_ISLANDS, 0, KEY_NATION_LITHUANIA, 1), hf(7, 8, 8, 1999, KEY_NATION_CZECH_REPUBLIC, 3, KEY_NATION_BOSNIA_HERZEGOVINA, 0),
    hf(7, 5, 9, 1999, KEY_NATION_SCOTLAND, 1, KEY_NATION_BOSNIA_HERZEGOVINA, 0), hf(7, 9, 9, 1999, KEY_NATION_CZECH_REPUBLIC, 2, KEY_NATION_FAROE_ISLANDS, 0),
    hf(7, 9, 9, 1999, KEY_NATION_SCOTLAND, 3, KEY_NATION_LITHUANIA, 0), hf(7, 9, 9, 1999, KEY_NATION_ESTONIA, 1, KEY_NATION_BOSNIA_HERZEGOVINA, 4),
];

/// Destroys the European Championship qualifiers: the vtable 0x96a0d4 back, the table freed (`exe::league_free_table`
/// with 0), the round dates freed and cleared, every stage up to the current one destroyed and the stage vector freed
/// and cleared (`delete_stages_and_vector`), the stored group results (the `LLIST` at +0x10: `exe::drop_llist` and the
/// operator delete), the statistics (`delete_comp_stats`), the entrant list (+0xee, freed but not cleared), then
/// League::~League (`exe::drop_league`). The pointers of the list, the statistics and the entrants are left as they are.
/// Original: `EuroChampQual::~EuroChampQual` (0x57d0a0, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_euro_champ_qual(this: usize) {
    let l = League(this);
    covered!("cx06_1 euro qualifiers destroyed");
    write_usize(this, 0x96a0d4); // the qualifiers' vtable
    exe::league_free_table(this, 0);
    if l.round_dates() != 0 {
        exe::crt_free(l.round_dates());
        l.set_round_dates(0);
    }
    delete_stages_and_vector(l);
    let results = read_usize(this + euro_champ_qual::STORED_RESULTS); // the stored group results (LLIST)
    if results != 0 {
        exe::drop_llist(results);
        exe::crt_operator_delete(results);
    }
    delete_comp_stats(l.comp_stats());
    let entrants = read_usize(this + euro_champ_qual::ENTRY_POOL); // the entrant list
    if entrants != 0 {
        exe::crt_free(entrants);
    }
    exe::drop_league(this);
}

/// The scalar deleting destructor of the European Championship qualifiers: `EuroChampQual::~EuroChampQual` and, with
/// bit 0 of `flags`, the object (`delete_through`).
/// Original: `EuroChampQual::scalar_deleting_destructor` (0x57d080, euro_champ_qual.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_euro_champ_qual(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x57d0a0)
}

/// Writes a nation's progress in the European Championship qualifiers into `buf`: in a group stage (`round` 0x3e8 to
/// 0x3f5) "Qualified For Finals" for status 7 (with the competition name's gender, `competition::GENDER_NAME` of
/// `comp`), otherwise "Group Stage"; elsewhere (the play-off) "Qualified For Finals" for status 1, otherwise "Playoff".
/// The texts are translated (`FN_LANGLIB_SPRINTF`). A buffer under 30 bytes shows the euro_champ_qual.cpp box (line
/// 0x31d) and writes nothing. Returns what the writer returned (the original leaves it in eax; 0 after the box). `this`
/// and `sub_round` are not read.
/// Original: `EuroChampQual::write_progress_text` (0x57e9d0, euro_champ_qual.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_write_progress_text(_this: usize, buf: usize, size: i32, round: u32, _sub_round: u32, status: u32, comp: usize) -> i32 {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    if size < 0x1e {
        show_error_at(0x9c4674, 0x31d); // euro_champ_qual.cpp
        return 0;
    }
    let qualified_for_finals = || format(buf, 0x9c48a4, read_u8(comp + competition::GENDER_NAME) as i8 as i32, 0xad9c64usize); // "Qualified For Finals"
    let status = status as u8;
    if (0x3e8..=0x3f5).contains(&(round as u16 as i16)) {
        covered!("cx06_1 qualifiers group progress");
        return if status == 7 { qualified_for_finals() } else { format(buf, 0x99b800) }; // "Group Stage"
    }
    covered!("cx06_1 qualifiers playoff progress");
    if status == 1 { qualified_for_finals() } else { format(buf, 0x9a751c) } // "Playoff"
}

/// Comparer for `euro_champ_qual_write_progress_text`: the original into the caller's buffer, the copy into a local one
/// of the same size (up to 4 KB) side by side; the texts must match. Below 30 bytes (the box) only the original.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_write_progress_text(this: usize, buf: usize, size: i32, round: u32, sub_round: u32, status: u32, comp: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, u32, u32, u32, usize) -> i32>(IDX_EURO_CHAMP_QUAL_WRITE_PROGRESS_TEXT);
    let r = o(this, buf, size, round, sub_round, status, comp);
    if size < 0x1e || buf == 0 {
        return r;
    }
    let mut local = vec![0u8; (size as usize).min(0x1000)];
    euro_champ_qual_write_progress_text(this, local.as_mut_ptr() as usize, local.len() as i32, round, sub_round, status, comp);
    let c = |p: *const u8| core::ffi::CStr::from_ptr(p as *const core::ffi::c_char).to_bytes().to_vec();
    let (mo, mr) = (c(buf as *const u8), c(local.as_ptr()));
    SCOREBOARD.record(mo == mr, || format!("euro_champ_qual_write_progress_text(round {:#x}, status {}): original {:?} rust {:?}", round as u16, status as u8, String::from_utf8_lossy(&mo), String::from_utf8_lossy(&mr)));
    r
}

/// Comparers of the destructors: they free memory (they cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_euro_champ_qual(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_EURO_CHAMP_QUAL)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_euro_champ_qual(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_EURO_CHAMP_QUAL)(this, flags)
}

/// Destroys a statistics object (`Comp_Stats::~Comp_Stats` and the operator delete).
pub(crate) unsafe fn delete_comp_stats(stats: usize) {
    if stats != 0 {
        cup_load_delete_comp_stats(stats);
    }
}

/// Adds a result to the qualifiers: a group stage result (the fixture's `fixture::STAGE_INDEX`, signed, up to the last
/// group stage +0xff) is first kept as a copy in the stored group results (+0x10, `exe::llist_add_tail` of
/// `fixture::SIZE` bytes), for the runners-up table; then League::add_result (`exe::league_add_result`), whose result
/// it returns.
/// Original: `EuroChampQual::add_result` (0x57ffd0, euro_champ_qual.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_add_result(this: usize, fixture: usize, update_stats: u32) -> u32 {
    let fixture = Fixture(fixture);
    if fixture.stage_index() as i8 <= read_u8(this + 0xff) as i8 { // the last group stage
        covered!("cx06_10 group result kept");
        exe::llist_add_tail(read_usize(this + 0x10), fixture, fixture::SIZE as u32); // the stored group results
    }
    exe::league_add_result(this, fixture, update_stats)
}

/// Updates the qualifiers' positions and statuses (League::update_positions_and_status 0x684cd0) and, while the
/// qualified flag (+0xfb) is clear and the competition is complete (`comp_vtable::CHECK_COMPLETE` with 1, 0), marks the
/// qualified nations (EuroChampQual::mark_qualified_teams 0x580040).
/// Original: `EuroChampQual::update_positions_and_status` (0x580010, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_update_positions_and_status(this: usize) {
    covered!("cx06_10 qualifiers positions");
    let update: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_LEAGUE_UPDATE_POSITIONS_AND_STATUS); // League::update_positions_and_status
    update(this);
    if read_u32(this + 0xfb) != 0 { // already marked
        return;
    }
    let complete: unsafe extern "thiscall" fn(usize, u32, u32) -> u8 = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CHECK_COMPLETE));
    if complete(this, 1, 0) != 0 {
        covered!("cx06_10 qualifiers complete");
        let mark_qualified_teams: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_EUROCHAMPQUAL_MARK_QUALIFIED_TEAMS); // EuroChampQual::mark_qualified_teams
        mark_qualified_teams(this);
    }
}

/// Stores a nation's progress in the qualifiers in its statistics entry (`exe::comp_stats_find_club_entry`, not checked
/// for null): in a group stage (`stage`, signed, up to +0xff) the codes 1 to 6 of best, current and worst become
/// `EURO_QUAL_GROUP_BEST` and `EURO_QUAL_GROUP_CURRENT` (current and worst); in the play-off stage (+0x101) the codes 1
/// and 2 become 13 and 16; other codes and stages stay. The bytes go to `comp_stats_club::BEST_POSITION`,
/// `CURRENT_POSITION` and `WORST_POSITION`, in that order.
/// Original: `EuroChampQual::set_club_progress` (0x580980, euro_champ_qual.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let e = exe::comp_stats_find_club_entry(League(this).comp_stats(), club);
    let stage = stage as u8 as i8;
    let code = |c: u32, table: &[u8]| {
        let c = c as u8;
        if (1..=table.len()).contains(&(c as usize)) { table[c as usize - 1] } else { c }
    };
    let (best, current, worst) = if stage <= read_u8(this + 0xff) as i8 {
        covered!("cx06_10 qualifiers group progress");
        (code(best, &EURO_QUAL_GROUP_BEST), code(current, &EURO_QUAL_GROUP_CURRENT), code(worst, &EURO_QUAL_GROUP_CURRENT))
    } else if stage == read_u8(this + 0x101) as i8 {
        covered!("cx06_10 qualifiers play-off progress");
        (code(best, &EURO_QUAL_PLAYOFF_CODES), code(current, &EURO_QUAL_PLAYOFF_CODES), code(worst, &EURO_QUAL_PLAYOFF_CODES))
    } else {
        (best as u8, current as u8, worst as u8)
    };
    write_u8(e + comp_stats_club::BEST_POSITION, best);
    write_u8(e + comp_stats_club::CURRENT_POSITION, current);
    write_u8(e + comp_stats_club::WORST_POSITION, worst);
}

/// Comparer for `euro_champ_qual_add_result`: the league result cannot be applied twice, so only the original runs; the
/// plan: a group stage result adds one item to the stored results.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_add_result(this: usize, fixture: usize, update_stats: u32) -> u32 {
    let fixture = Fixture(fixture);
    let results = read_usize(this + 0x10);
    let kept = results != 0 && fixture.stage_index() as i8 <= read_u8(this + 0xff) as i8;
    let before = if results != 0 { read_u16(results + llist::COUNT) } else { 0 };
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_EURO_CHAMP_QUAL_ADD_RESULT)(this, fixture.addr(), update_stats);
    if results != 0 {
        let added = read_u16(results + llist::COUNT).wrapping_sub(before);
        SCOREBOARD.record(added == kept as u16, || format!("euro_champ_qual_add_result({:#x}, stage {}): {} results kept", this, fixture.stage_index() as i8, added));
    }
    r
}

/// Comparer for `euro_champ_qual_update_positions_and_status`: the statuses are announced (they cannot be set twice),
/// so only the original runs; the plan: the qualified flag (+0xfb), once set, stays set.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_update_positions_and_status(this: usize) {
    let marked = read_u32(this + 0xfb) != 0;
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_UPDATE_POSITIONS_AND_STATUS)(this);
    SCOREBOARD.record(!marked || read_u32(this + 0xfb) != 0, || format!("euro_champ_qual_update_positions_and_status({:#x}): the qualified flag was cleared", this));
}

/// Comparer for `euro_champ_qual_set_club_progress`: side by side on the 3 bytes of the entry; only the original without
/// an entry (`compare_group_championship_progress`).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_EURO_CHAMP_QUAL_SET_CLUB_PROGRESS);
    compare_group_championship_progress("euro_champ_qual_set_club_progress", this, club, || o(this, club, stage, current, best, worst),
        || euro_champ_qual_set_club_progress(this, club, stage, current, best, worst));
}

/// Moves the qualifiers to the next stage: past the last one (`.current_stage()` ≥ `.stage_count()` − 1, signed) the
/// euro_champ_qual.cpp box at line 0x38b and nothing else; otherwise `.current_stage()` + 1 and, entering the runners-up
/// stage (+0x100) or the play-off stage (+0x101), the play-off (`euro_champ_qual_create_playoff_stage`).
/// Original: `EuroChampQual::advance_stage` (0x57ec60, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_advance_stage(this: usize) {
    let l = League(this);
    let stage = l.current_stage() as i32;
    if stage >= (l.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0x9c4674, 0x38b); // euro_champ_qual.cpp
    }
    let stage = stage + 1;
    l.set_current_stage(stage as usize);
    if stage == read_u8(this + 0x100) as i8 as i32 || stage == read_u8(this + 0x101) as i8 as i32 { // the runners-up / play-off stages
        covered!("cx06_11 qualifiers play-off stage");
        euro_champ_qual_create_playoff_stage(this);
    }
}

/// Ends the qualifying groups and creates the play-off.
///
/// Without a runners-up stage (+0x100 = −1): every group row (the qualifiers and `.stages()`[0..=+0xff]) not marked
/// qualified (`league_table_row::STATUS` 7) fails (`euro_qual_failed`), and nothing else.
///
/// Otherwise: the best runners-up (the first 3 rows of the runners-up table with one European host, 1 with two) are
/// found in their groups, marked qualified (status 7, announced through `comp_vtable::ANNOUNCE_TEAM_STATUS` with 7, the
/// runners-up stage index, 0, 0) and their group gets `.promoted_count()` 2 and `.promotion_playoff_count()` 0; the
/// group scan stops when all of them are found. The play-off list (`exe::crt_malloc`; out of memory: the box at line
/// 0x441 and return) takes the last 6 (one host) or 8 (two) rows of the runners-up table; in every group those nations
/// get status 1 and the qualified-for-round record (round 0xa0, weight 0x1e), and the others not marked qualified fail
/// (`euro_qual_failed`). Then the progress 1, 1, 1 at stage −1 (`comp_vtable::SET_CLUB_PROGRESS`) for the first
/// (rows − play-off size) rows of the last group scanned: a defect of the original (the best runners-up of the runners-up
/// table were meant; the last group has 5 rows, fewer than the play-off, so nothing happens).
///
/// The play-off's round table (`comp_vtable::CREATE_SCHEDULE` with the play-off stage index) and its stage
/// (`exe::crt_operator_new`(0xb2) and Cup_Stage::Cup_Stage `FN_CUP_STAGE_CUP_STAGE`: the qualifiers, the play-off size,
/// the list, the rounds, `.competition()`, the round table, the year, the stage index, 4, 0, 0x14, the pairing mode, 0,
/// 0, no seeds) into `.stages()`[+0x101]. Before the game start date (`G_GAME_START_DATE` after `G_CURRENT_DATE`: the
/// 1998 edition) the list is the fixed `EURO_2000_PLAYOFF` (8 nations even with a list of 6, a defect of the original),
/// the round's byte +0xe gets bit 2 and the pairs are kept (mode 1); otherwise they are drawn (mode 0). The list and the
/// round table freed; no stage: the box at line 0x4a3 and return; with it, its first round set up (`exe::cup_set_up_round`
/// with 0) and `.current_stage()` the play-off stage index.
/// Original: `EuroChampQual::create_playoff_stage` (0x57ef50, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_create_playoff_stage(this: usize) {
    let l = League(this);
    let last = read_u8(this + 0xff) as i8 as i32; // the last group stage
    let row = |group: League, r: i32| exe::league_get_table_row(group, r);
    if read_u8(this + 0x100) as i8 == -1 { // no runners-up stage
        let mut g = -1;
        while g <= last {
            let group = euro_qual_group(l, g);
            for r in 0..group.club_count() as i32 {
                let at = group.table() + r as usize * league_table_row::SIZE;
                if read_u8(at + league_table_row::STATUS) != 7 {
                    euro_qual_failed(l, read_usize(at));
                }
            }
            g += 1;
        }
        return;
    }
    let one_host = read_u8(this + euro_champ_qual::GROUP_FORMAT) == 1;
    let best_runners_up: i8 = if one_host { 3 } else { 1 };
    let runners_up = || League(read_usize(l.stages() + 4 * read_u8(this + 0x100) as i8 as isize as usize));
    let mut qualified = 0;
    let mut g = -1;
    while g <= last {
        let group = euro_qual_group(l, g);
        for r in 0..group.club_count() as i32 {
            for k in 0..best_runners_up {
                let candidate = row(runners_up(), k as i32);
                if read_usize(row(group, r)) == read_usize(candidate) {
                    covered!("cx06_11 best runner-up qualified");
                    write_u8(row(group, r) + league_table_row::STATUS, 7);
                    let announce: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::ANNOUNCE_TEAM_STATUS));
                    announce(this, read_usize(row(group, r)), 7, read_u8(this + 0x100) as u32, 0, 0);
                    group.set_promoted_count(2);
                    group.set_promotion_playoff_count(0);
                    qualified += 1;
                    break;
                }
            }
        }
        if qualified == best_runners_up as i32 {
            break;
        }
        g += 1;
    }
    let size: i16 = if one_host { 6 } else { 8 };
    let list = exe::crt_malloc((size as u32) * 4);
    if list == 0 {
        return show_error_at(0x9c4674, 0x441); // euro_champ_qual.cpp
    }
    let table_of = runners_up();
    let mut k = 0;
    for r in (table_of.club_count() as i32 - size as i32)..table_of.club_count() as i32 {
        write_usize(list + 4 * k, read_usize(row(table_of, r)));
        k += 1;
    }
    let mut scanned = table_of;
    let mut g = -1;
    while g <= last {
        let group = euro_qual_group(l, g);
        scanned = group;
        for r in 0..group.club_count() as i32 {
            let at = group.table() + r as usize * league_table_row::SIZE;
            if (0..size as usize).any(|k| read_usize(list + 4 * k) == read_usize(at)) {
                covered!("cx06_11 play-off nation");
                write_u8(at + league_table_row::STATUS, 1);
                european_cup_add_qualified_record(read_usize(group.table() + r as usize * league_table_row::SIZE), l.competition().addr(), 0, 0xa0, 0x1e);
                continue;
            }
            if read_u8(at + league_table_row::STATUS) != 7 {
                euro_qual_failed(l, read_usize(at));
            }
        }
        g += 1;
    }
    let progress: unsafe extern "thiscall" fn(usize, usize, i32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::SET_CLUB_PROGRESS));
    let mut r = 0i32;
    while r < scanned.club_count() as i32 - size as i32 {
        progress(this, read_usize(scanned.table() + r as usize * league_table_row::SIZE), -1, 1, 1, 1);
        r += 1;
    }
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut id) = (0i16, 0i16);
    let index = read_u8(this + 0x101); // the play-off stage index
    let table = schedule(this, index as u32, &mut rounds, &mut id, 0);
    let (start_day, start_year) = (read_i16(G_GAME_START_DATE), read_u16(G_GAME_START_DATE + 2));
    let (day, year) = (read_i16(G_CURRENT_DATE), read_u16(G_CURRENT_DATE_YEAR));
    let historic = start_year > year || (start_year == year && start_day > day);
    if historic {
        covered!("cx06_11 the euro 2000 play-off");
        for (k, &key) in EURO_2000_PLAYOFF.iter().enumerate() {
            write_usize(list + 4 * k, national_team_of_id(read_u32(key) as usize));
        }
        write_u8(table + 0xe, read_u8(table + 0xe) | 2); // the round's fixed-pairs bit
    }
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, *const u8) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this, size as u16 as u32, list, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, index as u32, 4, 0, 0x14,
            historic as u32, 0, 0, core::ptr::null())
    } else {
        0
    };
    write_usize(l.stages() + 4 * index as i8 as isize as usize, stage);
    exe::crt_free(list);
    exe::crt_free(table);
    let stage = read_usize(l.stages() + 4 * index as i8 as isize as usize);
    if stage == 0 {
        return show_error_at(0x9c4674, 0x4a3);
    }
    exe::cup_set_up_round(stage, 0);
    l.set_current_stage(index as i8 as isize as usize);
}

/// Marks the nations qualified through the play-off, once (the qualified flag +0xfb set first): in every group (the
/// qualifiers and `.stages()`[0..=+0xff]) the row of each nation flagged as through (+5 = 1) in the play-off's team
/// table (`.stages()`[+0x101], 6-byte entries) gets status 7 (`league_table_row::STATUS`).
/// Original: `EuroChampQual::mark_qualified_teams` (0x580040, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_mark_qualified_teams(this: usize) {
    if read_u32(this + 0xfb) != 0 { // already marked
        return;
    }
    write_u32(this + 0xfb, 1);
    let l = League(this);
    let last = read_u8(this + 0xff) as i8 as i32;
    let playoff = || Cup(read_usize(l.stages() + 4 * read_u8(this + 0x101) as i8 as isize as usize));
    let mut g = -1;
    while g <= last {
        let group = euro_qual_group(l, g);
        let mut i = 0i32;
        while i < playoff().team_count() as i32 {
            let entry = playoff().team_table() + 6 * i as usize;
            if read_u8(entry + 5) == 1 { // through
                for r in 0..group.club_count() as i32 {
                    if read_usize(exe::league_get_table_row(group, r)) == read_usize(entry) {
                        covered!("cx06_11 play-off winner marked");
                        write_u8(exe::league_get_table_row(group, r) + league_table_row::STATUS, 7);
                        break;
                    }
                }
            }
            i += 1;
        }
        g += 1;
    }
}

/// Comparer for `euro_champ_qual_advance_stage`: the play-off allocates and draws (it cannot run twice), so only the
/// original runs; the plan: `.current_stage()` one up (unchanged past the last stage; the play-off sets it again).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_advance_stage(this: usize) {
    let l = League(this);
    let before = l.current_stage() as i32;
    let last = (l.stage_count() as i32).wrapping_sub(1);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_ADVANCE_STAGE)(this);
    let now = l.current_stage() as i32;
    let ok = if before >= last { now == before } else { now == before + 1 || now == read_u8(this + 0x101) as i8 as i32 };
    SCOREBOARD.record(ok, || format!("euro_champ_qual_advance_stage({:#x}): stage {} -> {}", this, before, now));
}

/// Comparer for `euro_champ_qual_create_playoff_stage`: it writes records, announces and allocates the play-off (it
/// cannot run twice), so only the original runs; the plan: with a runners-up stage, the play-off stage built with 6 or 8
/// nations and `.current_stage()` its index.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_create_playoff_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_CREATE_PLAYOFF_STAGE)(this);
    let l = League(this);
    if read_u8(this + 0x100) as i8 == -1 {
        return;
    }
    let index = read_u8(this + 0x101) as i8 as isize as usize;
    let stage = Cup(read_usize(l.stages() + 4 * index));
    let size = if read_u8(this + euro_champ_qual::GROUP_FORMAT) == 1 { 6 } else { 8 };
    let ok = stage.addr() != 0 && stage.team_count() == size && l.current_stage() == index;
    SCOREBOARD.record(ok, || format!("euro_champ_qual_create_playoff_stage({:#x}): stage {:#x}, current stage {}", this, stage.addr(), l.current_stage() as i32));
}

/// Comparer for `euro_champ_qual_mark_qualified_teams`: side by side on the qualified flag and every group table (the
/// statuses).
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_mark_qualified_teams(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EURO_CHAMP_QUAL_MARK_QUALIFIED_TEAMS);
    let l = League(this);
    let mut regions = vec![(this + 0xfb, 4usize)];
    for g in -1..=read_u8(this + 0xff) as i8 as i32 {
        let group = euro_qual_group(l, g);
        if group.addr() == 0 || group.table() == 0 {
            return o(this);
        }
        regions.push((group.table(), group.club_count().clamp(0, 8) as usize * league_table_row::SIZE));
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this), || euro_champ_qual_mark_qualified_teams(this));
    SCOREBOARD.record(same, || format!("euro_champ_qual_mark_qualified_teams({:#x}): {}", this, first_differences(&mo, &mr).join(", ")));
}

/// Writes the staff history records of a nation's fate in the qualifiers (virtual +0x44).
///
/// Before the play-off stage (`stage`, signed, below +0x101): `outcome` 7 (qualified from the groups),
/// `euro_qual_qualified` with weight 0x64, `left` (when not null) gets 3, the nation added to the finals' nations
/// (NationalTeams::add_qualified_nation 0x7779b0 on `G_NATIONAL_TEAMS` with the finals' record), and −1; 1 and 0xfe, −1;
/// others, 0. In the play-off: 1 (through), `euro_qual_qualified` with weight 0x28 and `left` 3 (when not null); 2
/// (out), knocked out (`european_cup_add_knocked_out_record` with the fixture's `round_prefix` and `round_name`, weight
/// 0x28) and the national team's competition ended (`clear_national_team_competition`); returns 0.
/// Original: `EuroChampQual::update_staff_records_for_status` (0x57d5b0, euro_champ_qual.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, left: usize, game: usize, _a6: u32) -> i32 {
    let (outcome, stage) = (outcome as u8, stage as u8 as i8);
    if stage < read_u8(this + 0x101) as i8 { // the play-off stage
        return match outcome {
            7 => {
                covered!("cx06_12 qualified from the groups");
                euro_qual_qualified(club, 0x64);
                if left != 0 {
                    write_u8(left, 3);
                }
                let add_qualified_nation: unsafe extern "thiscall" fn(usize, usize, usize) = core::mem::transmute(FN_NATIONALTEAMS_ADD_QUALIFIED_NATION); // NationalTeams::add_qualified_nation
                add_qualified_nation(read_usize(G_NATIONAL_TEAMS), club, euro_finals_record());
                -1
            }
            1 | 0xfe => -1,
            _ => 0,
        };
    }
    match outcome {
        1 => {
            covered!("cx06_12 qualified from the play-off");
            euro_qual_qualified(club, 0x28);
            if left != 0 {
                write_u8(left, 3);
            }
        }
        2 => {
            let game = Fixture(game);
            european_cup_add_knocked_out_record(club, League(this).competition().addr(), game.round_prefix() as u16 as u32, game.round_name() as u16 as u32, 0x28);
            clear_national_team_competition(Club(club));
        }
        _ => {}
    }
    0
}

/// Writes the news text of a nation's fate in the qualifiers. `group` is the round's stage id.
///
/// In a group (`group` 0x3e8 to 0x3f0): `outcome` 7 with `news` the group news (`exe::comp_util_write_group_qualify_news`
/// with 7), without it "{nation} qualify for {finals}" (0x9c470c, `euro_qual_finals_text`); 0xfe the group news with −2.
/// In the runners-up stage (0x3fc) with 7: with `news` "{nation} have finished as one of the three best second placed
/// teams in the {qualifiers} tournament" (0x9c4800, one European host) or "are the best second placed team" (0x9c4764),
/// with the qualifiers' full name and link (`european_cup_fate_text`); without it the qualify text. Elsewhere, for a
/// play-off fixture (`fixture::ROUND_NAME` 0xa4): with `news` the cup tie news (`exe::comp_util_write_cup_tie_result_news`),
/// otherwise 1 "qualify for" and other outcomes "out of {finals}" (0x9c46b8). Nothing in the other cases.
/// Original: `EuroChampQual::build_fate_news_text` (0x57d700, euro_champ_qual.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_build_fate_news_text(this: usize, club_id: u32, outcome: u32, _stage: u32, group: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    let this = League(this);
    let fixture = Fixture(fixture);
    let d = outcome as u8;
    let id = group as u16 as i16;
    let comp = this.competition().addr();
    if (0x3e8..=0x3f0).contains(&id) {
        if d == 7 {
            if news != 0 {
                exe::comp_util_write_group_qualify_news(club_id, group, comp, 7, news, text);
            } else {
                covered!("cx06_12 group qualify text");
                euro_qual_finals_text(text, club_id, 0x9c470c); // "qualify for"
            }
        } else if d == 0xfe {
            exe::comp_util_write_group_qualify_news(club_id, group, comp, -2, news, text);
        }
        return;
    }
    if id == 0x3fc && d == 7 { // the runners-up stage
        if news != 0 {
            covered!("cx06_12 best runner-up text");
            let format = if read_u8(this.addr() + euro_champ_qual::GROUP_FORMAT) == 1 { 0x9c4800 } else { 0x9c4764 };
            european_cup_fate_text(text, club_id, format, read_u8(comp + competition::GENDER_NAME), comp + competition::NAME, comp);
        } else {
            euro_qual_finals_text(text, club_id, 0x9c470c);
        }
        return;
    }
    if fixture.is_null() || fixture.round_name() != 0xa4 { // the play-off round
        return;
    }
    if news != 0 {
        exe::comp_util_write_cup_tie_result_news(club_id, fixture.addr() as u32, a8, outcome, a6, text);
    } else {
        covered!("cx06_12 play-off fate text");
        euro_qual_finals_text(text, club_id, if d == 1 { 0x9c470c } else { 0x9c46b8 }); // "qualify for" / "out of"
    }
}

/// Tells how a nation's qualifying position changed: the previous (`exe::comp_stats_get_club_stat` 0x13) and current
/// (0x12) position codes, truncated (`ftol`), against 14 (the low byte, signed): now below 14, −1 if it was not, else 0;
/// now 14 or more, 1 if it was below, else 0. The original keeps the high bytes of the current code's dword in eax
/// (0 for the codes of the statistics), and so does the copy.
/// Original: `EuroChampQual::get_qualification_status_change` (0x580b80, euro_champ_qual.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_get_qualification_status_change(this: usize, club: usize) -> i32 {
    covered!("cx06_12 status change");
    let stats = League(this).comp_stats();
    let before = ftol(exe::comp_stats_get_club_stat(stats, club, 0x13)) as u8 as i8;
    let now = ftol(exe::comp_stats_get_club_stat(stats, club, 0x12)) as u32;
    let was_in = (before < 0xe) as u32;
    let r = (now & !0xff) | was_in;
    if ((now as u8) as i8) < 0xe { r.wrapping_sub(1) as i32 } else { r as i32 }
}

/// Comparer for `euro_champ_qual_update_staff_records_for_status`: the records go to the managers' histories, the nation
/// to the finals and its call-ups end (they cannot run twice), so only the original runs; the plan: the return value of
/// the outcome and `left` 3 for the qualified.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, left: usize, game: usize, a6: u32) -> i32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, usize, usize, u32) -> i32>(IDX_EURO_CHAMP_QUAL_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, left, game, a6);
    let groups = (stage as u8 as i8) < read_u8(this + 0x101) as i8;
    let (d, want) = (outcome as u8, if groups && matches!(outcome as u8, 7 | 1 | 0xfe) { -1 } else { 0 });
    let qualified = (groups && d == 7) || (!groups && d == 1);
    SCOREBOARD.record(r == want && (!qualified || left == 0 || read_u8(left) == 3), || format!("euro_champ_qual_update_staff_records_for_status(outcome {}, stage {}) returned {}", d, stage as u8 as i8, r));
    r
}

/// Comparer for `euro_champ_qual_build_fate_news_text`: the text-only paths side by side (`compare_text_writer`); the
/// group and tie news only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, group: u32, fixture: usize, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_EURO_CHAMP_QUAL_BUILD_FATE_NEWS_TEXT);
    if !euro_qual_fate_text_only(outcome, group, fixture, news, text) {
        return o(this, club_id, outcome, stage, group, fixture, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, group, fixture, a6, a7, a8, news, text),
        |t| euro_champ_qual_build_fate_news_text(this, club_id, outcome, stage, group, fixture, a6, a7, a8, news, t),
        || format!("euro_champ_qual_build_fate_news_text(club {}, outcome {}, group {:#x})", club_id, outcome as u8, group as u16));
}

/// Comparer for `euro_champ_qual_get_qualification_status_change`: side by side (it only reads), the values must match.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_get_qualification_status_change(this: usize, club: usize) -> i32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> i32>(IDX_EURO_CHAMP_QUAL_GET_QUALIFICATION_STATUS_CHANGE)(this, club);
    let c = euro_champ_qual_get_qualification_status_change(this, club);
    SCOREBOARD.record(r == c, || format!("euro_champ_qual_get_qualification_status_change({:#x}, club {:#x}): original {} rust {}", this, club, r, c));
    r
}

/// Starts the qualifiers' next edition: `season_closed` 0, the table freed (`exe::league_free_table` with 0), the round
/// dates freed and cleared, every stage up to the current one destroyed (virtual 0 with 1; the stage vector is kept),
/// `.current_stage()` −1, the stored group results emptied (`exe::llist_clear`), the entrants freed and cleared with
/// their count; the edition `year()` moved on by 4 until it is not before the current year (`G_CURRENT_DATE_YEAR`);
/// `active`, `stopped` and the qualified flag (+0xfb) 0; the statistics archived (`exe::comp_stats_archive_season_and_reset`
/// with 1) and the rules set up again (`comp_vtable::SET_UP_RULES`; 0: the box at line 0x378 and 0). Returns what the
/// rules returned.
/// Original: `EuroChampQual::start_new_season` (0x57eb20, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_start_new_season(this: usize) -> u32 {
    let l = League(this);
    covered!("cx06_13 qualifiers new season");
    l.set_season_closed(0);
    exe::league_free_table(this, 0);
    if l.round_dates() != 0 {
        exe::crt_free(l.round_dates());
        l.set_round_dates(0);
    }
    let mut k = 0i32;
    while k <= l.current_stage() as i32 {
        let stage = read_usize(l.stages() + 4 * k as usize);
        if stage != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(stage) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
            destroy(stage, 1);
        }
        k += 1;
    }
    l.set_current_stage(0xffff_ffff);
    if read_usize(this + 0x10) != 0 { // the stored group results
        exe::llist_clear(read_usize(this + 0x10));
    }
    if read_usize(this + 0xee) != 0 { // the entrants
        exe::crt_free(read_usize(this + 0xee));
        write_usize(this + 0xee, 0);
        write_u32(this + 0xf2, 0);
    }
    while (l.year() as i32) < read_u16(G_CURRENT_DATE_YEAR) as i32 {
        l.set_year(l.year().wrapping_add(4));
    }
    l.set_active(0);
    l.set_stopped(0);
    write_u32(this + 0xfb, 0); // the qualified flag
    if l.comp_stats() != 0 {
        exe::comp_stats_archive_season_and_reset(l.comp_stats(), 1);
    }
    let set_up_rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::SET_UP_RULES));
    let r = set_up_rules(this);
    if r == 0 {
        show_error_at(0x9c4674, 0x378); // euro_champ_qual.cpp
    }
    r
}

/// Stops the qualifiers at the season's turn (`stopped` 1) and returns 1, so that the daily pass does not restart the
/// competition while it spans two seasons.
/// Original: `EuroChampQual::skip_season_reset` (0x57eb10, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_skip_season_reset(this: usize) -> u32 {
    covered!("cx06_13 qualifiers season stop");
    League(this).set_stopped(1);
    1
}

/// The competition record of the European Championship finals, the competition the qualifiers feed
/// (`comp_record_of_key` with `KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP`; `this` is not read).
/// Original: `EuroChampQual::get_finals_comp` (0x57d060, euro_champ_qual.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn euro_champ_qual_get_finals_comp(_this: usize) -> usize {
    covered!("cx06_13 qualifiers finals record");
    comp_record_of_key(KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP)
}

/// Comparer for `euro_champ_qual_start_new_season`: it frees the stages and lists (it cannot run twice), so only the
/// original runs; the plan: the edition not before the current year and on the 4-year step, `.current_stage()` −1, not
/// active and the qualified flag clear.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_start_new_season(this: usize) -> u32 {
    let l = League(this);
    let before = l.year() as i32;
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_EURO_CHAMP_QUAL_START_NEW_SEASON)(this);
    let year = l.year() as i32;
    let ok = (year == before || year >= read_u16(G_CURRENT_DATE_YEAR) as i32) && (year - before) % 4 == 0 && l.current_stage() as i32 == -1 && l.active() == 0
        && read_u32(this + 0xfb) == 0;
    SCOREBOARD.record(ok, || format!("euro_champ_qual_start_new_season({:#x}): year {} -> {}", this, before, year));
    r
}

/// Comparer for `euro_champ_qual_skip_season_reset`: side by side on `stopped`; the return values must match.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_skip_season_reset(this: usize) -> u32 {
    let this = League(this);
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_EURO_CHAMP_QUAL_SKIP_SEASON_RESET);
    let (r, c, same, _, _) = crate::comparison::side_by_side_light(&[(this.addr() + league::STOPPED, 1)], || o(this.addr()), || euro_champ_qual_skip_season_reset(this.addr()));
    SCOREBOARD.record(same && r == c, || format!("euro_champ_qual_skip_season_reset({:#x}): {} x {}", this.addr(), r, c));
    r
}

/// Comparer for `euro_champ_qual_get_finals_comp`: side by side (it only reads); the records must match.
pub(crate) unsafe extern "thiscall" fn compare_euro_champ_qual_get_finals_comp(this: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_EURO_CHAMP_QUAL_GET_FINALS_COMP)(this);
    let c = euro_champ_qual_get_finals_comp(this);
    SCOREBOARD.record(r == c, || format!("euro_champ_qual_get_finals_comp: original {:#x} rust {:#x}", r, c));
    r
}

/// The league of group stage `g` of the qualifiers: −1 the qualifiers themselves (group 1), otherwise `.stages()`[g].
pub(crate) unsafe fn euro_qual_group(this: League, g: i32) -> League {
    if g == -1 { this } else { League(read_usize(this.stages() + 4 * g as usize)) }
}

/// A nation that failed to qualify: the failed-to-qualify record (`european_cup_add_failed_to_qualify_record`: round
/// 0x41c, weight 0x64) and its national team's competition ended (`clear_national_team_competition`).
pub(crate) unsafe fn euro_qual_failed(this: League, club: usize) {
    european_cup_add_failed_to_qualify_record(club, this.competition().addr(), 0x41c, 0x64);
    clear_national_team_competition(Club(club));
}

/// The European Championship finals' competition record (`comp_record_of_key` with
/// `KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP`).
pub(crate) unsafe fn euro_finals_record() -> usize {
    comp_record_of_key(KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP)
}

/// A nation qualified for the European Championship finals: the qualified-for-round record for the finals (stage 0,
/// round 0, `weight`; `european_cup_add_qualified_record`) and the nation added to the finals (EuroChamp::add_qualified_team
/// 0x57c120 on the finals' object, `G_COMP_OBJECT_TABLE`[the finals' id]).
pub(crate) unsafe fn euro_qual_qualified(club: usize, weight: u32) {
    european_cup_add_qualified_record(club, euro_finals_record(), 0, 0, weight);
    let finals = read_usize(read_usize(G_COMP_OBJECT_TABLE) + 4 * read_u32(KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP) as usize);
    let add_qualified_team: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(FN_EUROCHAMP_ADD_QUALIFIED_TEAM); // EuroChamp::add_qualified_team
    add_qualified_team(finals, club);
}

/// The fate texts against the finals: "{nation} qualify for {finals}" / "out of {finals}" with the finals' short name and
/// link (`european_cup_fate_text`).
pub(crate) unsafe fn euro_qual_finals_text(text: usize, club_id: u32, format: usize) {
    let finals = euro_finals_record();
    european_cup_fate_text(text, club_id, format, read_u8(finals + competition::SHORT_GENDER_NAME), finals + competition::SHORT_NAME, finals);
}

/// Whether `euro_champ_qual_build_fate_news_text` only writes the text on this call (what its comparer compares side
/// by side).
pub(crate) unsafe fn euro_qual_fate_text_only(outcome: u32, group: u32, fixture: usize, news: u32, text: usize) -> bool {
    let fixture = Fixture(fixture);
    let (d, id) = (outcome as u8, group as u16 as i16);
    if text == 0 {
        return false;
    }
    if (0x3e8..=0x3f0).contains(&id) {
        return d == 7 && news == 0;
    }
    if id == 0x3fc && d == 7 {
        return true;
    }
    news == 0 && !fixture.is_null() && fixture.round_name() == 0xa4
}

/// The progress codes of the qualifiers' groups: best 1, 10, 19, 28, 37, 46 for the codes 1 to 6; current and worst 1,
/// 16, 19, 28, 37, 46.
pub(crate) const EURO_QUAL_GROUP_BEST: [u8; 6] = [1, 0xa, 0x13, 0x1c, 0x25, 0x2e];

pub(crate) const EURO_QUAL_GROUP_CURRENT: [u8; 6] = [1, 0x10, 0x13, 0x1c, 0x25, 0x2e];

/// The progress codes of the play-off: 13 and 16 for the codes 1 and 2.
pub(crate) const EURO_QUAL_PLAYOFF_CODES: [u8; 2] = [0xd, 0x10];

/// The fixed Euro 2000 play-off (the 1998 edition, before the game starts), in pairs: Scotland × England, Israel ×
/// Denmark, Slovenia × Ukraine, Republic of Ireland × Turkey.
pub(crate) const EURO_2000_PLAYOFF: [usize; 8] = [KEY_NATION_SCOTLAND, KEY_NATION_ENGLAND, KEY_NATION_ISRAEL, KEY_NATION_DENMARK, KEY_NATION_SLOVENIA,
    KEY_NATION_UKRAINE, KEY_NATION_REPUBLIC_OF_IRELAND, KEY_NATION_TURKEY];
