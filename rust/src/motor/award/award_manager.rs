use super::*;

/// Raises the reputations of an award winner: for a player, the world, home and current reputations rise by a fraction
/// of the award's reputations (up to 10000 and at least them); for a non-player, they rise up to the award floors and
/// the board confidence gains 1000. `award_raise_winner_reputation(person, club, nation, world, player)`, called for
/// the player-of-the-month slot (`set_winner`) and for the yearly and national side awards. A player (`.player()`) in a
/// player award: world (`player_sheet::WORLD_REPUTATION`) + 5% (`rdata::F64_0_05`) of the award's world reputation, up
/// to 10000 and at least that value; home (`player_sheet::HOME_REPUTATION`): for the club of his own nation
/// (`.nation()` of the club = `.nation()` of the person), + 10% (`rdata::F64_0_1`) of the national reputation and at
/// least that value; otherwise + 2.5% (`rdata::F64_0_025`) of the sum and at least the average; current
/// (`player_sheet::CURRENT_REPUTATION`) + 10% of the national reputation, at least that value; puts the player in the
/// clubs' lists (`exe::shortlist_manager_add_player_to_club_shortlists`, with 1) if the list manager exists. A
/// non-player (`.non_player()`) in a non-player award: the three rise to the floors (`.world_reputation()` world,
/// `.home_reputation()` by the club's nation, `.current_reputation()` national) and, with a club, the board confidence
/// (+6 of the 73-byte row of `G_MANAGER_MANAGER`) + 1000, between 6500 and 10000. Only the low words of the reputations
/// count.
/// Original: `award_raise_winner_reputation` (0x412f00, award_manager.cpp, cdecl).
pub(crate) unsafe extern "C" fn award_raise_winner_reputation(person: usize, club: usize, nation: u32, world: u32, player: u32) {
    let person = Staff(person);
    let club = Club(club);
    let nation = nation as u16 as i16;
    let world = world as u16 as i16;
    let p = person.player();
    if !p.is_null() && player != 0 {
        covered!("cpw_6 player award");
        add_to_word(p.addr() + player_sheet::WORLD_REPUTATION, ftol(world as i32 as f64 * read_f64(rdata::F64_0_05))); // cpw6: the worldwide increase;
        if p.world_reputation() > 10000 {
            p.set_world_reputation(10000);
        }
        if p.world_reputation() <= world { // cpw6: o piso mundial
            p.set_world_reputation(world);
        }
        if !club.is_null() && club.nation() == person.nation() { // cpw6: the club of the player’s nation
            add_to_word(p.addr() + player_sheet::HOME_REPUTATION, ftol(nation as i32 as f64 * read_f64(rdata::F64_0_1)));
            clamp_word(p.addr() + player_sheet::HOME_REPUTATION, nation);
        } else {
            add_to_word(p.addr() + player_sheet::HOME_REPUTATION, ftol((nation as i32 + world as i32) as f64 * read_f64(rdata::F64_0_025)));
            if p.home_reputation() > 10000 {
                p.set_home_reputation(10000);
            }
            let floor = nation as i32 / 2 + world as i32 / 2;
            if (p.home_reputation() as i32) <= floor {
                p.set_home_reputation(floor as i16);
            }
        }
        add_to_word(p.addr() + player_sheet::CURRENT_REPUTATION, ftol(nation as i32 as f64 * read_f64(rdata::F64_0_1)));
        clamp_word(p.addr() + player_sheet::CURRENT_REPUTATION, nation);
        let lists = read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SHORTLIST_MANAGER);
        if lists != 0 && !MONTH_AWARD_DRY_RUN.load(Relaxed) {
            exe::shortlist_manager_add_player_to_club_shortlists(lists, person, 1);
        }
        return;
    }
    let np = person.non_player();
    if np.is_null() || player != 0 {
        return;
    }
    if np.world_reputation() <= world {
        np.set_world_reputation(world);
    }
    if !club.is_null() && club.nation() == person.nation() {
        if np.home_reputation() <= nation {
            np.set_home_reputation(nation);
        }
    } else {
        let floor = nation as i32 / 2 + world as i32 / 2;
        if (np.home_reputation() as i32) <= floor {
            np.set_home_reputation(floor as i16);
        }
    }
    if np.current_reputation() <= nation {
        np.set_current_reputation(nation);
    }
    if club.is_null() {
        return;
    }
    let row = read_usize(read_usize(G_MANAGER_MANAGER)).wrapping_add((read_i32(club.addr()) as usize).wrapping_mul(73)).wrapping_add(6);
    let v = read_i16(row).wrapping_add(1000);
    let v = if v < 1 {
        1
    } else if v > 10000 {
        10000
    } else {
        v
    };
    write_i16(row, if v < 6500 { 6500 } else { v });
}

/// Passes a news text request to one award of a nation: the award `award` of the nation awards `nation` writes the text
/// of `item` into `text` (headline or body by `body`).
///
/// The award object is [[`award_manager_fields::NATION_AWARDS`][nation] + 4][award] (no checks); its virtual +0xc
/// (`write_news`(item, text, body): YEAR_AWARD::write_news, TEAM_AWARD::write_news..., thiscall, ret 0xc), whose eax it
/// returns.
/// Original: `AWARD_MANAGER::write_award_news` (0x4143f0, award_manager.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn write_award_news(this: usize, nation: i32, award: i32, item: usize, text: usize, body: u32) -> u32 {
    let awards = read_usize(read_usize(this + award_manager_fields::NATION_AWARDS).wrapping_add((nation as isize * 4) as usize));
    let object = read_usize(read_usize(awards + 4).wrapping_add((award as isize * 4) as usize));
    covered!("mwg_15 award news");
    let write: unsafe extern "thiscall" fn(usize, usize, usize, u32) -> u32 = core::mem::transmute(read_usize(read_usize(object) + 0xc));
    write(object, item, text, body) // mwg15: headline or body
}

/// Comparer for `write_award_news`: side by side into two Texts (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_award_news(this: usize, nation: i32, award: i32, item: usize, text: usize, body: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, i32, i32, usize, usize, u32) -> u32>(IDX_WRITE_AWARD_NEWS);
    let mut r = 0;
    compare_text_writer(text, || r = o(this, nation, award, item, text, body), |t| {
        write_award_news(this, nation, award, item, t, body);
    }, || format!("write_award_news(nation {}, award {}, body {})", nation, award, body));
    r
}

/// Appends a shortlist to the award manager's growable array and gives its index.
///
/// When the count (`SHORTLIST_COUNT`, signed word) is not below the capacity (`SHORTLIST_CAPACITY`), the capacity goes up
/// by 5 and the array (`SHORTLISTS`) is allocated (`exe::crt_malloc`, first time) or grown (`exe::crt_realloc`) to 4 ×
/// capacity bytes; out of memory, the array becomes null, the error box (line 0x39a) and −1 (in ax; the original's high
/// word is the box's). Otherwise the shortlist goes into slot `count`, the count goes up by one and the result is the new
/// count − 1 in ax (the original computes it from esi, whose high word is still `this`'s: kept).
/// Original: `AWARD_MANAGER::add_shortlist` (0x4147f0, award_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn add_shortlist(this: usize, shortlist: usize) -> u32 {
    use award_manager_fields as am;
    let capacity = read_u16(this + am::SHORTLIST_CAPACITY);
    if read_i16(this + am::SHORTLIST_COUNT) >= capacity as i16 {
        let capacity = capacity.wrapping_add(5);
        write_u16(this + am::SHORTLIST_CAPACITY, capacity);
        let bytes = ((capacity as i16 as i32) << 2) as u32;
        let array = read_usize(this + am::SHORTLISTS);
        let array = if array == 0 { exe::crt_malloc(bytes) } else { exe::crt_realloc(array, bytes) };
        write_usize(this + am::SHORTLISTS, array);
        if array == 0 {
            show_error_at(AWARD_MANAGER_CPP, 0x39a);
            return 0xffff;
        }
        covered!("mwg_15 shortlists grown");
    }
    let count = read_i16(this + am::SHORTLIST_COUNT);
    write_usize(read_usize(this + am::SHORTLISTS).wrapping_add((count as isize * 4) as usize), shortlist);
    let count = count.wrapping_add(1);
    write_i16(this + am::SHORTLIST_COUNT, count);
    ((this as u32 & 0xffff_0000) | count as u16 as u32).wrapping_sub(1)
}

/// Comparer for `add_shortlist`.
pub(crate) unsafe extern "thiscall" fn compare_add_shortlist(this: usize, shortlist: usize) -> u32 {
    use award_manager_fields as am;
    let before = read_i16(this + am::SHORTLIST_COUNT);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_ADD_SHORTLIST)(this, shortlist);
    let after = read_i16(this + am::SHORTLIST_COUNT);
    let ok = r as u16 == 0xffff || (after == before.wrapping_add(1) && r as u16 as i16 == before
        && read_usize(read_usize(this + am::SHORTLISTS) + before as usize * 4) == shortlist);
    SCOREBOARD.record(ok, || format!("add_shortlist({:#x}) count {} -> {}, returned {:#x}", shortlist, before, after, r));
    r
}

/// Appends a year award history record to the year award file list.
///
/// `AWARD_MANAGER::add_year_award_record(record, first, last)`: `exe::file_llist_add_node` on the first file list
/// (`YEAR_AWARD_FILE`) with (first, last, record), and returns what it returns.
/// Original: `AWARD_MANAGER::add_year_award_record` (0x4142c0, award/award_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn award_manager_add_year_award_record(this: usize, record: usize, first: usize, last: usize) -> usize {
    exe::file_llist_add_node(read_usize(this + award_manager_consts::YEAR_AWARD_FILE), first, last, record as *const u8)
}

/// Comparer for `award_manager_add_year_award_record`.
///
/// The record is written to the history file: it cannot run twice. Only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_award_manager_add_year_award_record(this: usize, record: usize, first: usize, last: usize) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize) -> usize>(IDX_AWARD_MANAGER_ADD_YEAR_AWARD_RECORD)(this, record, first, last)
}

/// Appends a team award history record to the team award file list.
///
/// `AWARD_MANAGER::add_team_award_record(record, first, last)`: `exe::file_llist_add_node` on the second file list
/// (`TEAM_AWARD_FILE`) with (first, last, record), and returns what it returns.
/// Original: `AWARD_MANAGER::add_team_award_record` (0x414300, award/award_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn award_manager_add_team_award_record(this: usize, record: usize, first: usize, last: usize) -> usize {
    exe::file_llist_add_node(read_usize(this + award_manager_consts::TEAM_AWARD_FILE), first, last, record as *const u8)
}

/// Comparer for `award_manager_add_team_award_record`.
///
/// The record is written to the history file: it cannot run twice. Only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_award_manager_add_team_award_record(this: usize, record: usize, first: usize, last: usize) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize) -> usize>(IDX_AWARD_MANAGER_ADD_TEAM_AWARD_RECORD)(this, record, first, last)
}

/// The nation award object of a nation: the first of the 30 slots (`NATION_AWARDS`) holding one of kind 1 for that
/// nation, or 0.
///
/// `AWARD_MANAGER::find_nation_awards(nation)`. Without a nation, the game's error box (line 0x2b3) and 0.
/// Original: `AWARD_MANAGER::find_nation_awards` (0x414340, award/award_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn find_nation_awards(this: usize, nation: usize) -> usize {
    use award_manager_consts as am;
    if nation == 0 {
        show_error_at(am::AWARD_MANAGER_CPP, 0x2b3);
        return 0;
    }
    covered!("mwg_6 nation awards");
    let table = read_usize(this + am::NATION_AWARDS);
    (0..am::NATION_AWARD_SLOTS)
        .map(|i| read_usize(table + i * 4))
        .find(|&e| e != 0 && read_u8(e + am::AWARDS_KIND) == 1 && read_usize(e + am::AWARDS_NATION) == nation) // mwg6: the nation's awards
        .unwrap_or(0)
}

/// Feeds a played match to the award objects: the nation awards of the match's competition nation and both year
/// ratings.
///
/// `AWARD_MANAGER::process_fixture(fixture, record)`, from the end of a match (match_day.rs, with `G_AWARD_MANAGER`). A
/// friendly (`fixture::CATEGORY` 1) counts for nothing. The nation is the competition's (`competition::NATION`; none
/// without a fixture, a competition or a nation); the first of the 30 nation award objects
/// (`award_manager_consts::NATION_AWARDS`) whose nation (`award_manager_consts::AWARDS_NATION`) is that one gets the
/// match through its virtual +8 (`record_match_ratings(fixture, record)`). With no nation, the first object with no
/// nation takes it (the international awards). Then the world year ratings (+0x10, the players above 2000 of current
/// reputation) and the selected nations' year ratings (+0xc), each when it exists.
/// Original: `AWARD_MANAGER::process_fixture` (0x4134c0, award_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn award_manager_process_fixture(this: usize, fixture: usize, record: usize) {
    use award_manager_consts as am;
    let game = Fixture(fixture);
    if game.category() == 1 {
        return;
    }
    let mut nation = 0;
    if fixture != 0 && !game.competition().is_null() && !game.competition().nation().is_null() {
        nation = game.competition().nation().addr();
    }
    let table = read_usize(this + am::NATION_AWARDS);
    if let Some(awards) = (0..am::NATION_AWARD_SLOTS).map(|i| read_usize(table + i * 4)).find(|&e| e != 0 && read_usize(e + am::AWARDS_NATION) == nation) {
        covered!("sx03_1 nation awards take the match");
        // virtual +8: record_match_ratings(fixture, record), thiscall, ret 8
        let record_match: unsafe extern "thiscall" fn(usize, usize, usize) = core::mem::transmute(read_usize(read_usize(awards) + 8));
        record_match(awards, fixture, record); // sx03_1: the nation's awards
    }
    let year_ratings: unsafe extern "thiscall" fn(usize, usize, usize, usize) = core::mem::transmute(FN_YEAR_RATINGS_RECORD_MATCH_RATINGS);
    let world = read_usize(this + AWARD_MANAGER_WORLD_YEAR_RATINGS);
    if world != 0 {
        covered!("sx03_1 world year ratings");
        year_ratings(world, fixture, record, AWARD_FILTER_REPUTATION_OVER_2000); // sx03_1: the world year ratings
    }
    let selected = read_usize(this + AWARD_MANAGER_SELECTED_YEAR_RATINGS);
    if selected != 0 {
        year_ratings(selected, fixture, record, AWARD_FILTER_SELECTED_NATIONS);
    }
}

pub(crate) unsafe extern "thiscall" fn compare_award_manager_process_fixture(this: usize, fixture: usize, record: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_AWARD_MANAGER_PROCESS_FIXTURE)(this, fixture, record)
}

/// Runs the day for the award objects: each nation award object's daily slot, the past award block and both year
/// ratings.
///
/// `AWARD_MANAGER::process_date(today)`, once a day. Each of the 30 nation award objects
/// (`award_manager_consts::NATION_AWARDS`) that exists gets its virtual +4 (`daily_update(today)`), in slot order.
/// When the past award flag (+0xdc) is set, the 0x30 dwords of the past award state (+0x1c) and the flag are cleared.
/// Then the world year ratings (+0x10) and the selected nations' year ratings (+0xc) are reset when the year is theirs
/// (`YEAR_RATINGS::reset_if_year(today)`), each when it exists.
/// Original: `AWARD_MANAGER::process_date` (0x413540, award_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn award_manager_process_date(this: usize, today: usize) {
    use award_manager_consts as am;
    let table = read_usize(this + am::NATION_AWARDS);
    for i in 0..am::NATION_AWARD_SLOTS {
        let awards = read_usize(table + i * 4);
        if awards != 0 {
            covered!("sx03_1 daily slot");
            // virtual +4: daily_update(today), thiscall, ret 4
            let daily: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(read_usize(read_usize(awards) + 4));
            daily(awards, today); // sx03_1: each nation's awards
        }
    }
    // +0xdc: the past award state block (+0x1c, 0x30 dwords) holds something
    if read_u32(this + 0xdc) != 0 {
        covered!("sx03_1 past award block cleared");
        for k in 0..0x30usize {
            write_u32(this + award_manager_fields::VOTE_SLOTS + k * 4, 0);
        }
        write_u32(this + 0xdc, 0);
    }
    let reset: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(FN_YEAR_RATINGS_RESET_IF_YEAR);
    for ratings in [read_usize(this + AWARD_MANAGER_WORLD_YEAR_RATINGS), read_usize(this + AWARD_MANAGER_SELECTED_YEAR_RATINGS)] {
        if ratings != 0 {
            reset(ratings, today);
        }
    }
}

pub(crate) unsafe extern "thiscall" fn compare_award_manager_process_date(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_AWARD_MANAGER_PROCESS_DATE)(this, today)
}

/// Builds the base part of an award: its vtable, competitions, the two values the award class passes on, its
/// reputations and whether it is for players.
///
/// `AWARD::AWARD(a1, a2, staff_comp, national_reputation, world_reputation, club_comp, unused, for_players)`, from the
/// month, year and team award constructors. The vtable is the base one (0x967864); +5 is the staff competition record
/// `staff_comp` of `G_STAFF_COMP_TABLE` (101-byte records, no check for −1); +9 is the club competition record
/// `club_comp` of `G_CLUB_COMP_TABLE` (107-byte records), or 0 for −1; +0xd and +0x11 take `a1` and
/// `a2`; the reputations go to `award_fields::NATIONAL_REPUTATION` and `award_fields::WORLD_REPUTATION` (their low
/// words) and the player flag to `award_fields::FOR_PLAYERS`. The seventh argument is not read. Returns the object.
/// Original: `AWARD::AWARD` (0x412e40, award_manager.cpp, thiscall, ret 0x20).
pub(crate) unsafe extern "thiscall" fn construct_award(this: usize, a1: u32, a2: u32, staff_comp: i32, national_reputation: u32, world_reputation: u32, club_comp: i32, _unused: u32, for_players: u32) -> usize {
    covered!("sx03_1 award built");
    write_u32(this, 0x967864);
    write_usize(this + 5, read_usize(G_STAFF_COMP_TABLE).wrapping_add((staff_comp as usize).wrapping_mul(101)));
    if club_comp == -1 {
        write_usize(this + 9, 0);
    } else {
        write_usize(this + 9, read_usize(G_CLUB_COMP_TABLE).wrapping_add((club_comp as usize).wrapping_mul(107)));
    }
    write_u32(this + award_base::NATION_ID, a1);
    write_u32(this + award_base::INDEX, a2);
    write_u16(this + award_fields::NATIONAL_REPUTATION, national_reputation as u16); // sx03_1: the national reputation
    write_u16(this + award_fields::WORLD_REPUTATION, world_reputation as u16);
    write_u32(this + award_fields::FOR_PLAYERS, for_players);
    this
}

/// Comparer for `construct_award`: side by side over the 0x1d bytes of the base part.
pub(crate) unsafe extern "thiscall" fn compare_construct_award(this: usize, a1: u32, a2: u32, staff_comp: i32, national_reputation: u32, world_reputation: u32, club_comp: i32, unused: u32, for_players: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, i32, u32, u32, i32, u32, u32) -> usize>(IDX_CONSTRUCT_AWARD);
    let (r, _, equal, mo, mr) = crate::comparison::side_by_side(&[(this, 0x1d)], || o(this, a1, a2, staff_comp, national_reputation, world_reputation, club_comp, unused, for_players), || construct_award(this, a1, a2, staff_comp, national_reputation, world_reputation, club_comp, unused, for_players));
    SCOREBOARD.record(equal, || format!("construct_award(staff comp {}, club comp {}) original={:x?} rust={:x?}", staff_comp, club_comp, mo, mr));
    r
}

/// YEAR_RATINGS::record_match_ratings (0x9315d0, thiscall(fixture, record, filter), ret 0xc).
pub(crate) const FN_YEAR_RATINGS_RECORD_MATCH_RATINGS: usize = 0x9315d0;

/// YEAR_RATINGS::reset_if_year (0x931aa0, thiscall(today), ret 4).
pub(crate) const FN_YEAR_RATINGS_RESET_IF_YEAR: usize = 0x931aa0;

/// The award manager's two year ratings (+0x10: every player, +0xc: the selected nations) and the filters (cdecl
/// `filter(person, fixture)`) each one is fed with.
pub(crate) const AWARD_MANAGER_WORLD_YEAR_RATINGS: usize = 0x10;

pub(crate) const AWARD_MANAGER_SELECTED_YEAR_RATINGS: usize = 0xc;

/// award_rating_filter_reputation_over_2000: a player whose current reputation is above 2000.
pub(crate) const AWARD_FILTER_REPUTATION_OVER_2000: usize = 0x414b20;

/// award_rating_filter_selected_nations: Denmark, Belgium, France, Holland or Sweden (the player's or the fixture's).
pub(crate) const AWARD_FILTER_SELECTED_NATIONS: usize = 0x414b40;

/// Rule: a human manager's pending vote is the player he picked on the nominations screen and the award's indices,
/// kept in his own slot until he casts it.
///
/// `AWARD_MANAGER::set_pending_vote(manager, player, first, second)`: the slot of `award_vote_slot_index`(manager)
/// gets the player, `first` and `second` (three dwords); a manager outside the slots: the award_manager.cpp box at line
/// 0x3bc and nothing written.
/// Original: `AWARD_MANAGER::set_pending_vote` (0x4148e0, award_manager.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn award_manager_set_pending_vote(this: usize, manager: usize, player: usize, first: u32, second: u32) {
    let Some(k) = award_vote_slot_index(manager) else {
        return show_error_at(0x987e24, 0x3bc);
    };
    covered!("rx10_10 pending vote set");
    let slot = this + AWARD_VOTE_SLOTS + k * AWARD_VOTE_SLOT_SIZE;
    write_usize(slot, player);
    write_u32(slot + 4, first);
    write_u32(slot + 8, second);
}

/// Comparer for `award_manager_set_pending_vote`: the original (outside the slots only the original, with its box);
/// then the slot must hold the three arguments.
pub(crate) unsafe extern "thiscall" fn compare_award_manager_set_pending_vote(this: usize, manager: usize, player: usize, first: u32, second: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32)>(IDX_AWARD_MANAGER_SET_PENDING_VOTE)(this, manager, player, first, second);
    if let Some(k) = award_vote_slot_index(manager) {
        let slot = this + AWARD_VOTE_SLOTS + k * AWARD_VOTE_SLOT_SIZE;
        let ok = read_usize(slot) == player && read_u32(slot + 4) == first && read_u32(slot + 8) == second;
        SCOREBOARD.record(ok, || format!("award_manager_set_pending_vote({:#x}, slot {}): {:#x} {} {}", this, k, read_usize(slot), read_u32(slot + 4), read_u32(slot + 8)));
    }
}

/// Rule: the nominations screen asks whether the human already picked a given player: his slot when it holds that
/// player, else nothing.
///
/// `AWARD_MANAGER::get_pending_vote(manager, player)`: no manager: 0; a manager outside the slots: the
/// award_manager.cpp box at line 0x3e1 and 0; otherwise the address of his slot when its player is `player`, else 0.
/// Original: `AWARD_MANAGER::get_pending_vote` (0x4149a0, award_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn award_manager_get_pending_vote(this: usize, manager: usize, player: usize) -> usize {
    if manager == 0 {
        return 0;
    }
    let Some(k) = award_vote_slot_index(manager) else {
        show_error_at(0x987e24, 0x3e1);
        return 0;
    };
    let slot = this + AWARD_VOTE_SLOTS + k * AWARD_VOTE_SLOT_SIZE;
    if read_usize(slot) == player {
        covered!("rx10_10 pending vote found");
        slot
    } else {
        0
    }
}

/// Comparer for `award_manager_get_pending_vote`: side by side (it only reads; outside the slots only the original,
/// so the box is not shown twice): the same return.
pub(crate) unsafe extern "thiscall" fn compare_award_manager_get_pending_vote(this: usize, manager: usize, player: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> usize>(IDX_AWARD_MANAGER_GET_PENDING_VOTE)(this, manager, player);
    if manager != 0 && award_vote_slot_index(manager).is_none() {
        return r;
    }
    let c = award_manager_get_pending_vote(this, manager, player);
    SCOREBOARD.record(r == c, || format!("award_manager_get_pending_vote({:#x}, {:#x}, {:#x}): original {:#x} copy {:#x}", this, manager, player, r, c));
    r
}

/// Rule: the year awards' past winners shown on the award screen are the history records between two offsets of the
/// manager's first history file.
///
/// `AWARD_MANAGER::get_year_award_records(first, last)`: FILE_LLIST::get_nodes (`exe::file_llist_get_nodes`) on the
/// first history list (+0), a new LLIST (or 0).
/// Original: `AWARD_MANAGER::get_year_award_records` (0x4142e0, award_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn award_manager_get_year_award_records(this: usize, first: u32, last: u32) -> usize {
    covered!("rx10_10 year award records");
    exe::file_llist_get_nodes(read_usize(this), first, last) // rx10_10: the year awards' history file
}

/// Rule: the team awards' past teams shown on the award screen are the history records between two offsets of the
/// manager's second history file.
///
/// `AWARD_MANAGER::get_team_award_records(first, last)`: FILE_LLIST::get_nodes on the second history list (+4).
/// Original: `AWARD_MANAGER::get_team_award_records` (0x414320, award_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn award_manager_get_team_award_records(this: usize, first: u32, last: u32) -> usize {
    covered!("rx10_10 team award records");
    exe::file_llist_get_nodes(read_usize(this + 4), first, last) // rx10_10: the team awards' history file
}

/// Comparer for `award_manager_get_year_award_records` (`compare_award_history_records`).
pub(crate) unsafe extern "thiscall" fn compare_award_manager_get_year_award_records(this: usize, first: u32, last: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32) -> usize>(IDX_AWARD_MANAGER_GET_YEAR_AWARD_RECORDS);
    compare_award_history_records("award_manager_get_year_award_records", read_usize(this), first, last, || o(this, first, last))
}

/// Comparer for `award_manager_get_team_award_records` (`compare_award_history_records`).
pub(crate) unsafe extern "thiscall" fn compare_award_manager_get_team_award_records(this: usize, first: u32, last: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32) -> usize>(IDX_AWARD_MANAGER_GET_TEAM_AWARD_RECORDS);
    compare_award_history_records("award_manager_get_team_award_records", read_usize(this + 4), first, last, || o(this, first, last))
}

/// The vote slot index of a manager: its staff id minus the staff count plus 16, when it is from 0 to 16 (the last
/// 16 staff records, and one past them).
pub(crate) unsafe fn award_vote_slot_index(manager: usize) -> Option<usize> {
    let k = (read_u32(manager) as i32).wrapping_sub(read_u32(G_STAFF_COUNT) as i32).wrapping_add(0x10);
    if (0..=0x10).contains(&k) { Some(k as usize) } else { None }
}

/// The history list comparer: only the original (each call reads the file and allocates a new list; a second read
/// is not risked on a screen), then the plan: no list, or a list whose node count is not negative.
pub(crate) unsafe fn compare_award_history_records(name: &str, file_list: usize, first: u32, last: u32, original: impl FnOnce() -> usize) -> usize {
    let r = original();
    let ok = r == 0 || read_i16(r + llist::COUNT) >= 0;
    SCOREBOARD.record(ok, || format!("{}({:#x}, {}, {}): list {:#x}", name, file_list, first, last, r));
    r
}

/// The human managers' vote slots of the AWARD_MANAGER: 17 slots of 12 bytes from +0x1c (the player, then the two
/// award indices), one per human manager by staff id (the humans are the last staff records).
pub(crate) const AWARD_VOTE_SLOTS: usize = 0x1c;

pub(crate) const AWARD_VOTE_SLOT_SIZE: usize = 0xc;

/// Builds the award manager: the CD check, the history file lists of the past year awards and team awards, then the
/// award objects and the two year ratings tables, from the saved game or new.
///
/// `AWARD_MANAGER::AWARD_MANAGER(save)`: the CD search (`find_game_cd`, honouring a no-CD exe's patch at 0x4131db and
/// 0x41321d). The 16 dwords from +0x1c and the dword at +0xdc cleared. The year award history (`YEAR_AWARD_FILE`,
/// "CM3_TEMP\past_year_awards.tmp", records of 0x4a bytes) and the team award history (`TEAM_AWARD_FILE`,
/// "past_team_awards.tmp", 0x205 bytes); a failed allocation leaves 0, unchecked. The shortlists (`SHORTLISTS`) 0 and
/// their count and capacity 0. With a save, `award_manager_load` and, when it answers, that is all. Otherwise the award
/// objects (`AWARD_MANAGER::create_nation_awards(0)`), the staff competition history table freed
/// (`database_free_staff_comp_history_table`, the new game starts without it), the world year ratings
/// (`AWARD_MANAGER_WORLD_YEAR_RATINGS`, turning over on 20 May) and the selected nations' ones
/// (`AWARD_MANAGER_SELECTED_YEAR_RATINGS`, on day 364), each 0 when its allocation fails. Returns the object.
/// Original: `AWARD_MANAGER::AWARD_MANAGER` (0x413180, award_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn award_manager_construct(this: usize, save: usize) -> usize {
    use award_manager_build as b;
    use award_manager_consts as am;
    find_game_cd(b::CD_DRIVE_TYPE_JUMP, b::CD_FOUND_TEST);
    for k in 0..b::CLEARED_DWORDS {
        write_u32(this + b::CLEARED + 4 * k, 0);
    }
    write_u32(this + b::LAST_DWORD, 0);
    write_usize(this + am::YEAR_AWARD_FILE, award_manager_new_file_list(b::YEAR_AWARD_TMP, b::YEAR_AWARD_RECORD_SIZE));
    write_usize(this + am::TEAM_AWARD_FILE, award_manager_new_file_list(b::TEAM_AWARD_TMP, b::TEAM_AWARD_RECORD_SIZE));
    write_usize(this + award_manager_fields::SHORTLISTS, 0);
    write_u16(this + award_manager_fields::SHORTLIST_COUNT, 0);
    write_u16(this + award_manager_fields::SHORTLIST_CAPACITY, 0);
    if save != 0 && award_manager_load(this, save) != 0 {
        covered!("rxf_1 award manager from the save");
        return this;
    }
    covered!("rxf_1 new award manager");
    let create: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(FN_AWARD_MANAGER_CREATE_NATION_AWARDS);
    create(this, 0); // rxf_1: the new game's award objects
    let free_history: unsafe extern "C" fn() = core::mem::transmute(FN_DATABASE_FREE_STAFF_COMP_HISTORY_TABLE);
    free_history();
    write_usize(this + AWARD_MANAGER_WORLD_YEAR_RATINGS, award_manager_new_year_ratings(award_manager_world_ratings_day(), 0));
    write_usize(this + AWARD_MANAGER_SELECTED_YEAR_RATINGS, award_manager_new_year_ratings(b::SELECTED_RATINGS_DAY, 0));
    this
}

/// Comparer for `award_manager_construct`.
///
/// It searches the CD, builds the file lists and allocates (or loads) the awards: it cannot run twice. Only the
/// original runs; the copy is proven by the new career's .qst and by loading the holiday save (levas/N/CARGA).
pub(crate) unsafe extern "thiscall" fn compare_award_manager_construct(this: usize, save: usize) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_AWARD_MANAGER_CONSTRUCT)(this, save)
}

/// Destroys the award manager: the 30 award objects, the two history file lists, the two year ratings tables and the
/// shortlists.
///
/// `AWARD_MANAGER::~AWARD_MANAGER()`: with a table (`NATION_AWARDS`), each of its 30 objects present goes through the
/// base destructor `NationAwards::~NationAwards` (called directly, not the virtual one) and `operator delete`; the table
/// is freed (`free`). Then each present of the year award history, the team award history, the world year ratings and
/// the selected nations' ratings goes through 0x58e330 (`FILE_LLIST::~FILE_LLIST`, the same code serves YEAR_RATINGS:
/// it frees the pointer at +0) and `operator delete`; the shortlists (`SHORTLISTS`) present are freed. No pointer is
/// zeroed.
/// Original: `AWARD_MANAGER::~AWARD_MANAGER` (0x413410, award_manager.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn award_manager_destruct(this: usize) {
    use award_manager_consts as am;
    let table = read_usize(this + am::NATION_AWARDS);
    if table != 0 {
        let destroy: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_NATION_AWARDS_DESTRUCT);
        for k in 0..am::NATION_AWARD_SLOTS {
            let awards = read_usize(read_usize(this + am::NATION_AWARDS) + 4 * k);
            if awards != 0 {
                destroy(awards);
                exe::crt_operator_delete(awards);
            }
        }
        exe::crt_free(read_usize(this + am::NATION_AWARDS));
    }
    let destroy: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FILE_LLIST_DESTRUCT);
    for field in [am::YEAR_AWARD_FILE, am::TEAM_AWARD_FILE, AWARD_MANAGER_WORLD_YEAR_RATINGS, AWARD_MANAGER_SELECTED_YEAR_RATINGS] {
        let p = read_usize(this + field);
        if p != 0 {
            destroy(p);
            exe::crt_operator_delete(p);
        }
    }
    let shortlists = read_usize(this + award_manager_fields::SHORTLISTS);
    if shortlists != 0 {
        exe::crt_free(shortlists);
    }
}

/// Comparer for `award_manager_destruct`.
///
/// It frees the awards and the lists: it cannot run twice. Only the original runs; the copy is proven by loading the
/// holiday save (free_game_data destroys the manager first) and by the careers (the game creation frees it).
pub(crate) unsafe extern "thiscall" fn compare_award_manager_destruct(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_AWARD_MANAGER_DESTRUCT)(this)
}

/// Reads the award manager from the saved game: the award objects, then the world and the selected nations' year
/// ratings.
///
/// `AWARD_MANAGER::load(save)`: no save: the award_manager.cpp "Error" box (line 0x21d) and 0. The "awards.dat" item of
/// the save (`zopen` with 0, 0x16, 4; missing: the box, line 0x225, and 0). The award objects built from the item
/// (`AWARD_MANAGER::create_nation_awards(item)`), the world year ratings (`AWARD_MANAGER_WORLD_YEAR_RATINGS`, turning
/// over on 20 May) and the selected nations' ones (`AWARD_MANAGER_SELECTED_YEAR_RATINGS`, day 364) read from it (0
/// when an allocation fails); the item closed and 1.
/// Original: `AWARD_MANAGER::load` (0x413fe0, award_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn award_manager_load(this: usize, save: usize) -> u32 {
    use award_manager_build as b;
    if save == 0 {
        show_error_box(award_manager_consts::AWARD_MANAGER_CPP, 0x21d);
        return 0;
    }
    let mut z = exe::zopen(save, b::AWARDS_DAT, 0, 0x16, 4);
    if z == 0 {
        show_error_box(award_manager_consts::AWARD_MANAGER_CPP, 0x225);
        return 0;
    }
    covered!("rxf_1 load awards.dat");
    let create: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(FN_AWARD_MANAGER_CREATE_NATION_AWARDS);
    create(this, z);
    write_usize(this + AWARD_MANAGER_WORLD_YEAR_RATINGS, award_manager_new_year_ratings(award_manager_world_ratings_day(), z));
    write_usize(this + AWARD_MANAGER_SELECTED_YEAR_RATINGS, award_manager_new_year_ratings(b::SELECTED_RATINGS_DAY, z));
    exe::zclose(&mut z);
    1 // rxf_1: the awards came from the save
}

/// Comparer for `award_manager_load`.
///
/// It builds the awards from the save item: it cannot run twice. Only the original runs; the copy is proven by loading
/// the holiday save in the save proof (levas/N/CARGA).
pub(crate) unsafe extern "thiscall" fn compare_award_manager_load(this: usize, save: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_AWARD_MANAGER_LOAD)(this, save)
}

/// Builds the award manager's table of award objects: the World Cup's and the international ones always, the
/// European ones with a European nation chosen, and those of each chosen nation, each built new or from the save.
///
/// `AWARD_MANAGER::create_nation_awards(file)`: the table (`NATION_AWARDS`) is a new zeroed block of 30 pointers
/// (`calloc`, not checked). Each slot of `AWARD_SLOTS` in order whose gate opens (`award_slot_open`) gets its object:
/// `operator new(0x17)` and the class's constructor with `file` (0 on a new game, the open "awards.dat" item on a load;
/// a failed allocation leaves 0). The international, Finnish, French and Irish awards use their old class when the
/// staff competition key of the new one is -1 (a database without those awards). A slot whose gate stays shut keeps
/// 0. Nothing is returned.
/// Original: `AWARD_MANAGER::create_nation_awards` (0x4135b0, award_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn award_manager_create_nation_awards(this: usize, file: usize) {
    write_usize(this + award_manager_consts::NATION_AWARDS, exe::crt_calloc(award_manager_consts::NATION_AWARD_SLOTS as u32, 4));
    covered!("rxf_2 create the award objects");
    for (k, &(gate, ctor, old)) in AWARD_SLOTS.iter().enumerate() {
        if !award_slot_open(gate) {
            continue;
        }
        let ctor = match old {
            Some((key, old_ctor)) if read_i32(key) == -1 => old_ctor,
            _ => ctor,
        };
        let construct: unsafe extern "thiscall" fn(usize, usize) -> usize = core::mem::transmute(ctor);
        let p = exe::crt_operator_new(0x17);
        let awards = if p != 0 { construct(p, file) } else { 0 };
        write_usize(read_usize(this + award_manager_consts::NATION_AWARDS) + 4 * k, awards);
    }
}

/// Comparer for `award_manager_create_nation_awards`: it allocates the table and every award object (and reads the
/// save item on a load), so it cannot run twice. Only the original runs; the copy is proven by the new career's .qst
/// ("awards.dat") and by loading the holiday save (levas/N/CARGA).
pub(crate) unsafe extern "thiscall" fn compare_award_manager_create_nation_awards(this: usize, file: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_AWARD_MANAGER_CREATE_NATION_AWARDS)(this, file)
}

/// Writes the award manager to the save's "awards.dat": each award object, then the world and the selected nations'
/// year ratings.
///
/// `AWARD_MANAGER::save(save)`: no save: the award_manager.cpp "Error" box (line 0x246). The "awards.dat" item (`zopen`
/// with 1, 0x16, 4; missing: the box, line 0x24e). Each of the 30 award objects present (`NATION_AWARDS`) writes itself
/// (`NationAwards::save`), then the world year ratings (`AWARD_MANAGER_WORLD_YEAR_RATINGS`) and the selected nations'
/// ones (`AWARD_MANAGER_SELECTED_YEAR_RATINGS`) when present (`YEAR_RATINGS::save_to_disk`); their answers are not read.
/// The item closed. The original returns no value (eax is what the last call left); the caller (the save, 0x82ee6e)
/// does not read it.
/// Original: `AWARD_MANAGER::save` (0x4141a0, award_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn award_manager_save(this: usize, save: usize) {
    if save == 0 {
        show_error_box(award_manager_consts::AWARD_MANAGER_CPP, 0x246);
        return;
    }
    let mut z = exe::zopen(save, 0x987e18usize, 1, 0x16, 4); // "awards.dat"
    if z == 0 {
        show_error_box(award_manager_consts::AWARD_MANAGER_CPP, 0x24e);
        return;
    }
    covered!("rxf_2 save awards.dat");
    let save_awards: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_NATION_AWARDS_SAVE);
    for k in 0..award_manager_consts::NATION_AWARD_SLOTS {
        let awards = read_usize(read_usize(this + award_manager_consts::NATION_AWARDS) + 4 * k);
        if awards != 0 {
            save_awards(awards, z);
        }
    }
    let save_ratings: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_YEAR_RATINGS_SAVE_TO_DISK);
    for field in [AWARD_MANAGER_WORLD_YEAR_RATINGS, AWARD_MANAGER_SELECTED_YEAR_RATINGS] {
        let ratings = read_usize(this + field);
        if ratings != 0 {
            save_ratings(ratings, z); // rxf_2: the year ratings
        }
    }
    exe::zclose(&mut z);
}

/// Comparer for `award_manager_save`: it writes into the save container, so it cannot run twice; only the original
/// runs. The copy is proven by the save proof (the .qst written with and without the batch, item by item).
pub(crate) unsafe extern "thiscall" fn compare_award_manager_save(this: usize, save: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_AWARD_MANAGER_SAVE)(this, save)
}

/// A year ratings table on the heap: `operator new(0xe)` and `YEAR_RATINGS::YEAR_RATINGS(day, file)` (loaded from the
/// open save item when there is one); a failed allocation gives 0.
pub(crate) unsafe fn award_manager_new_year_ratings(day: u32, file: usize) -> usize {
    let construct: unsafe extern "thiscall" fn(usize, u32, usize) -> usize = core::mem::transmute(FN_YEAR_RATINGS_CONSTRUCT);
    let p = exe::crt_operator_new(0xe);
    if p == 0 {
        return 0;
    }
    construct(p, day, file)
}

/// The day word of the world year ratings (+0x10): the first word of the date 20 May 2001 (`Date::Date(20, 5, 2001,
/// -1)`), the day the world ratings turn over.
pub(crate) unsafe fn award_manager_world_ratings_day() -> u32 {
    let mut date = [0u16; 4];
    read_u16(exe::date_date_549f70(&mut date, 0x14, 5, 0x7d1, u32::MAX)) as u32
}

/// A history file list in the temporary folder: `operator new(8)` and `FILE_LLIST::FILE_LLIST("CM3_TEMP\<name>",
/// record size)`; a failed allocation gives 0.
pub(crate) unsafe fn award_manager_new_file_list(name: usize, record_size: u32) -> usize {
    let list = exe::crt_operator_new(8);
    if list == 0 {
        return 0;
    }
    exe::new_file_llist(list, exe::utils_build_file_path(award_manager_build::TEMP_FOLDER, name), record_size)
}

/// Whether a slot of the award manager's table gets its object: always; Europe when the continent of
/// `KEY_CONTINENT_EUROPE` has a nation chosen to be played (`exe::key_nation_continent_has_selected_nation`); a nation
/// when its record (`G_NATION_TABLE` at the key's index, not checked) is chosen to be played (`.league_selected()`).
pub(crate) unsafe fn award_slot_open(gate: AwardSlotGate) -> bool {
    match gate {
        AwardSlotGate::Always => true,
        AwardSlotGate::Europe => {
            let europe = read_usize(G_CONTINENT_TABLE) + read_u32(KEY_CONTINENT_EUROPE) as usize * CONTINENT_SIZE;
            exe::key_nation_continent_has_selected_nation(europe) != 0
        }
        AwardSlotGate::Nation(key) => Nation(read_usize(G_NATION_TABLE) + read_u32(key) as usize * nation::SIZE).league_selected() != 0,
    }
}

/// `AWARD_MANAGER::create_nation_awards(file)` (0x4135b0, thiscall, ret 4).
pub(crate) const FN_AWARD_MANAGER_CREATE_NATION_AWARDS: usize = 0x4135b0;

/// `YEAR_RATINGS::YEAR_RATINGS(day, file)` (0x931360, thiscall, ret 8).
pub(crate) const FN_YEAR_RATINGS_CONSTRUCT: usize = 0x931360;

/// `database_free_staff_comp_history_table()` (0x527f20, cdecl).
pub(crate) const FN_DATABASE_FREE_STAFF_COMP_HISTORY_TABLE: usize = 0x527f20;

/// `NationAwards::~NationAwards()` (0x7682b0, thiscall): the base destructor, called directly (not the virtual one).
pub(crate) const FN_NATION_AWARDS_DESTRUCT: usize = 0x7682b0;

/// The 30 slots of the award manager's table, in order: the gate, the class's constructor (`Class::Class(file)` on
/// 0x17 bytes, thiscall, ret 4) and, for the classes with an old variant, the staff competition key that picks the new
/// one (key at -1: the old constructor).
pub(crate) const AWARD_SLOTS: [(AwardSlotGate, usize, Option<(usize, usize)>); 30] = [
    (AwardSlotGate::Always, 0x92fc10, None), // WorldCupAwards
    (AwardSlotGate::Always, 0x632ac0, Some((KEY_STAFF_COMP_IRISH_PLAYER_OF_THE_MONTH, 0x79e580))), // InternationalAwards / OldInternationalAwards
    (AwardSlotGate::Europe, 0x583400, None), // EuropeanAwards
    (AwardSlotGate::Nation(KEY_NATION_ARGENTINA), 0x40a350, None), // ArgentinaAwards
    (AwardSlotGate::Nation(KEY_NATION_BELGIUM), 0x424480, None), // BelgiumAwards
    (AwardSlotGate::Nation(KEY_NATION_BRAZIL), 0x43d2b0, None), // BrazilAwards
    (AwardSlotGate::Nation(KEY_NATION_DENMARK), 0x554dc0, None), // DenmarkAwards
    (AwardSlotGate::Nation(KEY_NATION_ENGLAND), 0x578780, None), // EnglandAwards
    (AwardSlotGate::Nation(KEY_NATION_FINLAND), 0x5a8f70, Some((KEY_STAFF_COMP_FINNISH_FIRST_DIVISION_PLAYER_OF_THE_MON, 0x79d540))), // FinlandAwards / OldFinlandAwards
    (AwardSlotGate::Nation(KEY_NATION_FRANCE), 0x5c0980, Some((KEY_STAFF_COMP_FRENCH_FIRST_DIVISION_TEAM_OF_THE_YEAR, 0x79dcf0))), // FranceAwards / OldFranceAwards
    (AwardSlotGate::Nation(KEY_NATION_GERMANY), 0x5df650, None), // GermanyAwards
    (AwardSlotGate::Nation(KEY_NATION_HOLLAND), 0x5f8fe0, None), // HollandAwards
    (AwardSlotGate::Nation(KEY_NATION_REPUBLIC_OF_IRELAND), 0x63b640, Some((KEY_STAFF_COMP_IRISH_PLAYER_OF_THE_MONTH, 0x79ea00))), // IrelandAwards / OldIrelandAwards
    (AwardSlotGate::Nation(KEY_NATION_ITALY), 0x65fe30, None), // ItalyAwards
    (AwardSlotGate::Nation(KEY_NATION_JAPAN), 0x666690, None), // JapanAwards
    (AwardSlotGate::Nation(KEY_NATION_NORWAY), 0x793940, None), // NorwayAwards
    (AwardSlotGate::Nation(KEY_NATION_PORTUGAL), 0x7d3630, None), // PortugalAwards
    (AwardSlotGate::Nation(KEY_NATION_SCOTLAND), 0x7f5170, None), // ScotlandAwards
    (AwardSlotGate::Nation(KEY_NATION_SPAIN), 0x858ea0, None), // SpainAwards
    (AwardSlotGate::Nation(KEY_NATION_SWEDEN), 0x893720, None), // SwedenAwards
    (AwardSlotGate::Nation(KEY_NATION_UNITED_STATES), 0x906980, None), // UsaAwards
    (AwardSlotGate::Nation(KEY_NATION_POLAND), 0x7cd130, None), // PolandAwards
    (AwardSlotGate::Nation(KEY_NATION_GREECE), 0x5ec850, None), // GreeceAwards
    (AwardSlotGate::Nation(KEY_NATION_CROATIA), 0x517f10, None), // CroatiaAwards
    (AwardSlotGate::Nation(KEY_NATION_AUSTRALIA), 0x412540, None), // AustraliaAwards
    (AwardSlotGate::Nation(KEY_NATION_NORTHERN_IRELAND), 0x792d80, None), // NorthernIrelandAwards
    (AwardSlotGate::Nation(KEY_NATION_TURKEY), 0x901c70, None), // TurkeyAwards
    (AwardSlotGate::Nation(KEY_NATION_RUSSIA), 0x7ec210, None), // RussiaAwards
    (AwardSlotGate::Nation(KEY_NATION_WALES), 0x90ead0, None), // WalesAwards
    (AwardSlotGate::Nation(KEY_NATION_SOUTH_KOREA), 0x66e030, None), // KoreaAwards
];

/// `NationAwards::save(file)` (0x76a380, thiscall, ret 4) and `YEAR_RATINGS::save_to_disk(file)` (0x9314e0, thiscall,
/// ret 4).
pub(crate) const FN_NATION_AWARDS_SAVE: usize = 0x76a380;

pub(crate) const FN_YEAR_RATINGS_SAVE_TO_DISK: usize = 0x9314e0;

/// When a slot of the award manager's table gets its award object: always, when a European nation is chosen to be
/// played, or when the nation of a key is.
#[derive(Clone, Copy)]
pub(crate) enum AwardSlotGate {
    Always,
    Europe,
    Nation(usize),
}

/// Destroys an award base object: puts back the base class's vtable (`AWARD_VTABLE`); nothing else to free.
///
/// `AWARD::~AWARD()`: the tail of the derived award classes' destructors (WorldCupAwards' and others call or jump to
/// it).
/// Original: `AWARD::~AWARD` (0x412ef0, award_manager.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn award_destruct(this: usize) {
    covered!("rxf_3 award destructor");
    write_usize(this, AWARD_VTABLE);
}

/// Comparer for `award_destruct`: side by side over the object's vtable dword.
pub(crate) unsafe extern "thiscall" fn compare_award_destruct(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_AWARD_DESTRUCT);
    let (_, _, equal, a, b) = crate::comparison::side_by_side(&[(this, 4)], || o(this), || award_destruct(this));
    SCOREBOARD.record(equal, || format!("award_destruct {:?}", first_differences(&a, &b)));
}

/// The scalar deleting destructor of the award base class: the base destructor (the vtable put back) and, with bit 0
/// of `flags`, `operator delete` on the object. Returns the object.
///
/// `AWARD::scalar deleting destructor(flags)`: slot 0 of `AWARD_VTABLE`; only an object whose dynamic class is the base
/// `AWARD` reaches it (every derived class has its own), so it does not run in the careers.
/// Original: `AWARD::scalar_deleting_destructor` (0x412ed0, award_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn award_scalar_destruct(this: usize, flags: u32) -> usize {
    covered!("rxf_3 award scalar destructor");
    write_usize(this, AWARD_VTABLE);
    if flags & 1 != 0 {
        exe::crt_operator_delete(this);
    }
    this
}

/// Comparer for `award_scalar_destruct`: with the delete bit it frees the object, so only the original runs; without
/// it, side by side over the vtable dword.
pub(crate) unsafe extern "thiscall" fn compare_award_scalar_destruct(this: usize, flags: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_AWARD_SCALAR_DESTRUCT);
    if flags & 1 != 0 {
        return o(this, flags);
    }
    let (r, v, equal, a, b) = crate::comparison::side_by_side(&[(this, 4)], || o(this, flags), || award_scalar_destruct(this, flags));
    SCOREBOARD.record(equal && r == v, || format!("award_scalar_destruct {:?}", first_differences(&a, &b)));
    r
}

/// Writes the headline or the body of an award shortlist news item, and the human's vote when he has cast one.
///
/// `AWARD_MANAGER::write_shortlist_news(news, out, body)`. Slots: 0 the nation awards, 1 the award, 2/3 the
/// announcement day and year, 4 whether the vote is already in the item, 5 the voted club (-1 none), 6 the voted person,
/// 7..9 his name ids. The award is [[`NATION_AWARDS`][slot 0] + 4][slot 1] and its competition record is at +5.
/// The headline (`body` 0): "<award> shortlist decided" with the competition's short name; the body: "You have been
/// invited to vote in this year's <award> award." with its full name; either goes into the shared buffer `JOB_TEXT` and
/// becomes the text (`Text::set_string`).
/// Slot 4 at 0: when the award has a shortlist (`YEAR_AWARD_SHORTLIST`) announced on the item's date (slots 2/3 as a
/// date against `award_shortlist_fields::DATE`) and the screen slot's manager (`G_SCREEN_RECORDS_MANAGER`) has voted in
/// it (`AWARD_SHORTLIST::get_vote_status` ≥ 0), the vote is written into the stored item for him
/// (`News::set_item_slot` with the item's id: 4 = 1, 5 the entry's club, 6..9 the person's reference by
/// `fill_staff_name_ref`: id, then the three name ids) and used below; otherwise the award's two links (short name
/// and name, link 0x7d4 to the competition) end the text. Slot 4 set: the vote comes from slots 5..9.
/// With a vote, only the body goes on: the person's name (`database_format_name_from_ids`, 300 bytes, style 1), the
/// line "You voted for <club> <player>." (the club's short name) or "You voted for <player>." appended
/// (`Text::append_string`), the person's link (0x7d7) when the names still match him (`database_staff_matches_names`)
/// and the club's link (0x7d5). The headline with a vote has no links.
/// Original: `AWARD_MANAGER::write_shortlist_news` (0x414420, award_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_shortlist_news(this: usize, news: usize, out: usize, body: u32) {
    let fmt = news_text_format();
    let s: [u32; 5] = core::array::from_fn(|k| exe::newsitem_get_slot(news, k as u32));
    let awards = read_usize(read_usize(this + award_manager_consts::NATION_AWARDS) + 4 * s[0] as usize);
    let award = read_usize(read_usize(awards + 4) + 4 * s[1] as usize);
    let comp = read_usize(award + 5);
    if body == 0 {
        let g = read_i8(comp + competition::SHORT_GENDER_NAME) as i32;
        fmt(JOB_TEXT, SHORTLIST_DECIDED, g, g, comp + competition::SHORT_NAME);
    } else {
        let g = read_i8(comp + competition::GENDER_NAME) as i32;
        fmt(JOB_TEXT, SHORTLIST_VOTE_INVITE, g, g, comp + competition::NAME);
    }
    exe::text_set_string(out, JOB_TEXT as *const u8);
    // the vote: (club id, person id, the three name ids)
    let vote = if s[4] != 0 {
        let v: [u32; 5] = core::array::from_fn(|k| exe::newsitem_get_slot(news, 5 + k as u32));
        Some((v[0], v[1], [v[2], v[3], v[4]]))
    } else {
        shortlist_vote_into_news(news, read_usize(award + YEAR_AWARD_SHORTLIST), s[2], s[3])
    };
    let Some((club, person, names)) = vote else {
        covered!("rxf_4 shortlist news without a vote");
        exe::text_add_link(out, (comp + competition::SHORT_NAME) as *const u8, 0x7d4, comp);
        exe::text_add_link(out, (comp + competition::NAME) as *const u8, 0x7d4, comp);
        return;
    };
    if body == 0 {
        return;
    }
    covered!("rxf_4 shortlist news with the vote");
    let mut name = [0u8; 0x12c];
    exe::database_format_name_from_ids(names[0], names[1], names[2], name.as_mut_ptr(), 0x12c, 1, person);
    let c = club_at(club as i32 as isize);
    if club as i32 != -1 {
        let g = (c.short_gender_name() as i8) as i32;
        fmt(JOB_TEXT, SHORTLIST_VOTED_WITH_CLUB, g, g, 0x64, c.addr() + club::SHORT_NAME, name.as_ptr()); // rxf_4: the vote line
    } else {
        fmt(JOB_TEXT, SHORTLIST_VOTED, name.as_ptr());
    }
    exe::text_append_string(out, JOB_TEXT);
    let p = staff_at(person as i32 as isize);
    if exe::database_staff_matches_names(p, names[0], names[1], names[2], 0usize) != 0 {
        exe::text_add_link(out, name.as_ptr(), 0x7d7, p);
    }
    if club as i32 != -1 {
        exe::text_add_link(out, (c.addr() + club::SHORT_NAME) as *const u8, 0x7d5, c);
    }
}

/// Comparer for `write_shortlist_news`: side by side into two Texts (`compare_text_writer`). The vote written into the
/// stored item is the same both times.
pub(crate) unsafe extern "thiscall" fn compare_write_shortlist_news(this: usize, news: usize, out: usize, body: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32)>(IDX_WRITE_SHORTLIST_NEWS);
    compare_text_writer(out, || o(this, news, out, body), |t| write_shortlist_news(this, news, t, body),
        || format!("write_shortlist_news(news {:#x}, body {})", news, body));
}

/// The screen slot manager's vote in an award's shortlist, written into his stored copy of the news item: with a
/// shortlist announced on the item's day and year and a vote cast (`AWARD_SHORTLIST::get_vote_status` ≥ 0), the voted
/// entry's club and person (`fill_staff_name_ref`: name ids, then the id) go into slots 4..9 of the stored item
/// (`News::set_item_slot`: 4 = 1, 5 the club, 6 the id, 7..9 the names) and come back as (club, id, names); otherwise
/// None.
pub(crate) unsafe fn shortlist_vote_into_news(news: usize, shortlist: usize, day: u32, year: u32) -> Option<(u32, u32, [u32; 3])> {
    if shortlist == 0 {
        return None;
    }
    let mut d = [0u16; 4];
    exe::new_date(d.as_mut_ptr() as usize, day, year);
    if d[1] != read_u16(shortlist + award_shortlist_fields::DATE + 2) || d[0] != read_u16(shortlist + award_shortlist_fields::DATE) {
        return None;
    }
    let slot_manager = || read_usize(G_SCREEN_RECORDS_MANAGER + 0x300 * read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as isize as usize);
    let k = exe::award_shortlist_get_vote_status(shortlist, slot_manager()) as i16;
    if k < 0 {
        return None;
    }
    let entry = read_usize(shortlist + award_shortlist_fields::ENTRIES) + k as usize * award_shortlist_fields::ENTRY_SIZE;
    let club = read_u32(entry + award_shortlist_fields::ENTRY_CLUB_ID);
    let mut r = [0u32; 6]; // the name reference: the three name ids, the id, then the date of birth
    exe::fill_staff_name_ref(staff_at(read_i32(entry) as isize), r.as_mut_ptr() as usize);
    let manager = slot_manager();
    let id = read_u32(news + news_item::ID);
    for (slot, value) in [(4, 1), (5, club), (6, r[3]), (7, r[0]), (8, r[1]), (9, r[2])] {
        exe::news_set_item_slot(read_usize(G_NEWS), manager, id as usize, slot, value, 0);
    }
    Some((club, r[3], [r[0], r[1], r[2]]))
}

/// The vtable of the award base class `AWARD` (slot 0 its scalar deleting destructor 0x412ed0).
pub(crate) const AWARD_VTABLE: usize = 0x967864;

/// The award shortlist news' texts: the headline "<award> shortlist decided", the body "You have been invited to vote
/// in this year's <award> award.", and the vote line "You voted for <club> <player>." (or without a club).
pub(crate) const SHORTLIST_DECIDED: usize = 0x987f64;

pub(crate) const SHORTLIST_VOTE_INVITE: usize = 0x987ef4;

pub(crate) const SHORTLIST_VOTED_WITH_CLUB: usize = 0x987e94;

pub(crate) const SHORTLIST_VOTED: usize = 0x987e5c;

/// The year award's shortlist (+0x1f) [inference: read only here and by the shortlist news].
pub(crate) const YEAR_AWARD_SHORTLIST: usize = 0x1f;

/// Rule: the base award writes no news; each award class writes its own.
///
/// `AWARD::write_news(a, b, c)`: does nothing and drops its three arguments. Only the AWARD base vtable (0x967864,
/// slot 0xc) holds it; every award class overrides the slot.
/// Original: `AWARD::write_news` (0x412ec0, award_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn award_write_news(_this: usize, _a: u32, _b: u32, _c: u32) {}


/// Comparer for `award_write_news`: the original, then the copy (both empty).
pub(crate) unsafe extern "thiscall" fn compare_award_write_news(this: usize, a: u32, b: u32, c: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32)>(IDX_AWARD_WRITE_NEWS)(this, a, b, c);
    award_write_news(this, a, b, c);
}
