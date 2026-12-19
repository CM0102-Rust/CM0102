use super::*;

/// Returns statistic `which` 1..22 of the record (bytes, percentages ×100.0f, per-match averages, the two ratings
/// completed with under 20 matches ×0.05f), in x87 like the original.
///
/// Statistic `which` of record `r` (matches at +0, bytes +2..+0xd, words +0xe..+0x1a, +0x1c integer), as the original
/// leaves it in x87: 1..12 the bytes; 13 and 16 the percentages (+0x12/+0x10 and +0x1a/+0x18, times 100.0f); 14, 15, 17
/// and 21 the per-match averages; 18 the average of +0xe with fewer than 20 matches completed by `weight` (times
/// 0.05f); 20 the rating (2×+9 − +0xa + matches, completed by 1.5 with fewer than 20 matches; 1.5f with no matches); 22
/// the integer. No divisor: 0.0. Null `r` (`player_stats.cpp 1753`), 19 or outside 1..22 (`1963`): the error box and
/// 0.0.
/// Original: `player_statistic` (0x7c2150, player_stats.cpp, stdcall).
pub(crate) unsafe extern "stdcall" fn player_statistic(r: *const u8, which: i8, weight: f32) -> f64 {
    if r.is_null() || !(1..=22).contains(&which) || which == 19 {
        show_error_at(0xa78310, if r.is_null() { 0x6d9 } else { 0x7ab });
        return read_f32(rdata::F32_0) as f64;
    }
    let b = |o: usize| *r.add(o) as f64;
    let w = |o: usize| core::ptr::read_unaligned(r.add(o) as *const i16) as f64;
    let games = *r;
    let cem = read_f32(rdata::F32_100) as f64;
    let vinte_avos = read_f32(rdata::F32_0_05000000075_AT_96D61C) as f64;
    match which {
        1 => b(0),
        2..=4 => b(which as usize),
        5..=12 => b(which as usize + 1),
        13 | 16 => {
            let (n, d) = if which == 13 { (0x12, 0x10) } else { (0x1a, 0x18) };
            if core::ptr::read_unaligned(r.add(d) as *const i16) > 0 {
                w(n) / w(d) * cem
            } else {
                0.0
            }
        }
        14 | 15 | 17 | 21 => {
            let o = match which { 14 => 0x14, 15 => 0x16, 17 => 0xe, _ => 0x18 };
            if games != 0 { w(o) / games as f64 } else { 0.0 }
        }
        18 => {
            if games < 20 {
                ((20 - games as i32) as f64 * weight as f64 + w(0xe)) * vinte_avos
            } else {
                w(0xe) / games as f64
            }
        }
        20 => {
            if games == 0 {
                return read_f32(rdata::F32_1_5) as f64;
            }
            let rating = (*r.add(9) as i32 * 2 - *r.add(10) as i32 + games as i32) as f64;
            if games < 20 {
                (rating + (20 - games as i32) as f64 * read_f64(rdata::F64_1_5)) * vinte_avos
            } else {
                rating / games as f64
            }
        }
        _ => core::ptr::read_unaligned(r.add(0x1c) as *const i32) as f64,
    }
}

/// Returns the average of the record's five 4-bit ratings (zero counts as 27), 16-bit, divided by 4.
///
/// The average of the five 4-bit ratings of record `*index` (0x27 bytes each, starting at `[this +
/// player_stats_fields::PLAYER_ENTRIES]`): the two halves of `player_stats_entry::RECENT_RATINGS` and of
/// `player_stats_entry::RECENT_RATINGS` + 1 and the low half of `player_stats_entry::LAST_RATING`, each ×4 (zero counts
/// as 27), summed in 16 bits and divided by 4 (truncating). Null `index`: the error box (`player_stats.cpp 1141`) and
/// 0.
/// Original: `ratings_average` (0x7c1950, player_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn ratings_average(this: usize, index: *const i32) -> i32 {
    if index.is_null() {
        // ponytail: al = 0 as in the original; its upper bytes come from the box's return
        show_error_at(0xa78310, 0x475);
        return 0;
    }
    let reg = (*index).wrapping_mul(0x27).wrapping_add(read_i32(this + player_stats_fields::PLAYER_ENTRIES)) as usize;
    let rating = |n: u8| if n == 0 { 0x1b } else { n as u16 * 4 };
    let (a, c, e) = (read_u8(reg + player_stats_entry::RECENT_RATINGS), read_u8(reg + player_stats_entry::RECENT_RATINGS + 1), read_u8(reg + player_stats_entry::LAST_RATING));
    let sum = rating(a & 0xf)
        .wrapping_add(rating(a >> 4))
        .wrapping_add(rating(c & 0xf))
        .wrapping_add(rating(c >> 4))
        .wrapping_add(rating(e & 0xf));
    sum as i16 as i32 / 4
}

compare_value!(compare_ratings_average, ratings_average, IDX_RATINGS_AVERAGE, (indice: *const i32) -> i32);
compare_value!(compare_centre_backs_without_conflict, centre_backs_without_conflict, IDX_CENTRE_BACKS_WITHOUT_CONFLICT, () -> u8);

/// The comparer's rehearsal: the copy runs without writing to the history file (FILE_LLIST::add_node 0x58e340, which
/// writes to the file and moves the player sheet's positions); the nodes it would write go straight into the sum of
/// matches and goals per club.
pub(crate) static ARCHIVE_STATS_DRY_RUN: AtomicBool = AtomicBool::new(false);
pub(crate) static mut ARCHIVE_STATS_PENDING_TOTALS: (u16, u16) = (0, 0);
pub(crate) static ARCHIVE_STATS_CLUB_ID: AtomicI32 = AtomicI32::new(-1);

/// Builds the 0x2b-byte career history node: club season year, club id, category bytes, value, type and category bits.
pub(crate) unsafe fn career_history_node(club: Club, data: Option<usize>, value: u32, mark: u8) -> [u8; 0x2b] {
    let mut r = [0u8; 0x2b];
    r[0..2].copy_from_slice(&exe::key_nation_get_club_season_year(club).to_le_bytes());
    let id = if club.is_null() { 0xffff_ffffu32 } else { read_usize(club.addr()) as u32 };
    r[2..6].copy_from_slice(&id.to_le_bytes());
    if let Some(d) = data {
        core::ptr::copy_nonoverlapping(d as *const u8, r.as_mut_ptr().add(6), 32);
    }
    r[0x26..0x2a].copy_from_slice(&value.to_le_bytes());
    r[0x2a] = mark;
    r
}

/// Appends the node to the end of the player's history list in the archive file [this] (record +0x18/+0x1c); in
/// dry-run, only counts.
pub(crate) unsafe fn append_history_node(this: usize, reg: usize, in_the: &[u8; 0x2b]) {
    if ARCHIVE_STATS_DRY_RUN.load(Relaxed) {
        if i32::from_le_bytes([in_the[2], in_the[3], in_the[4], in_the[5]]) == ARCHIVE_STATS_CLUB_ID.load(Relaxed) && in_the[0x2a] & 0xf8 == 0x10 {
            ARCHIVE_STATS_PENDING_TOTALS.0 = ARCHIVE_STATS_PENDING_TOTALS.0.wrapping_add(in_the[6] as u16);
            ARCHIVE_STATS_PENDING_TOTALS.1 = ARCHIVE_STATS_PENDING_TOTALS.1.wrapping_add(in_the[8] as u16);
        }
        return;
    }
    exe::file_llist_add_node(read_usize(this), reg + player_stats_entry::HISTORY_START, reg + player_stats_entry::HISTORY_LAST, in_the.as_ptr());
}

/// When the player leaves a club: the season's stats of each category go to the history file (with the year, the club,
/// the fee and the kind of exit) and are cleared; an empty node when the last category is missing; and the games and
/// goals for the club are recounted from the history.
///
/// `PlayerStats::archive_player_stats(p, value, loan, end, club_id, other)`, called from club exits (contracts
/// 0x4c7ac0/`toggle_squad_placement`/`sign_loan_contract`/`end_loan`, `manager_manager_remove_player_from_squad` the
/// squad, `end_season_for_key_nation` the national teams). The node type: 2 with `loan`, 1 with `end`, 3 with `other`,
/// otherwise 0. Null person: the error box (line 0xf28) and 0; without a record: 0. Each of the six categories with a
/// record (the record's 39-byte entry in `player_stats_fields::PLAYER_ENTRIES`) goes to the history (the current year
/// and club, `.club_job()`, the record's 32 bytes in `player_stats_fields::CATEGORY_RECORDS`, `value`, the category and
/// the type) and the record is cleared. Without the sixth category, an empty category 6 node with `value` when: `value`
/// ≥ 0 or `end`; or `club_id` ≥ 0 and: outside the season of the club's nation (table `G_LEAGUE_WORLD_CUP_START_DATE`);
/// or, without the nation or in its season, less than 365 days since joining the club
/// (`.date_joined_club()`/`.date_joined_club_leap_year()`, `exe::date_days_since`). With `club_id` ≥ 0 or `value` ≥ 0:
/// the games (`player_stats_entry::CLUB_LEAGUE_GAMES`) and goals (`player_stats_entry::CLUB_LEAGUE_GOALS`) for
/// `club_id` are recounted from the category 2 nodes of the history (`exe::file_llist_get_nodes`). Returns 1.
/// Original: `PlayerStats::archive_player_stats` (0x7c5fe0, player_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn archive_player_stats(this: usize, p: usize, value: u32, loan: u32, end: u32, club_id: u32, other: u32) -> u32 {
    let p = Staff(p);
    let kind: u8 = if loan as u8 != 0 {
        2
    } else if end as u8 != 0 {
        1
    } else if other != 0 {
        3
    } else {
        0
    };
    if p.is_null() {
        show_error_at(0xa78310, 0xf28);
        return 0;
    }
    let club = p.club_job();
    let f = p.player();
    if f.is_null() {
        return 0;
    }
    let reg = read_usize(this + player_stats_fields::PLAYER_ENTRIES).wrapping_add((read_i32(f.addr()) as isize * 0x27) as usize);
    let mut sexta = false;
    for cat in 0..6usize {
        let id = read_i32(reg + 4 * cat);
        if id == -1 {
            continue;
        }
        let data = read_usize(this + player_stats_fields::CATEGORY_RECORDS).wrapping_add((id as isize * 0x20) as usize);
        let in_the = career_history_node(club, Some(data), value, (((cat + 1) as u8) << 3) | kind); // cqh8: the category and the node type
        covered!("cqh_8 archived category");
        append_history_node(this, reg, &in_the);
        if cat == 5 {
            sexta = true;
        }
        core::ptr::write_bytes(data as *mut u8, 0, 32); // cqh8: the category record zeroed
    }
    // no club nation (or outside the table) or within its season: the flag that asks for the 365 days
    let mark = if club.is_null() || club.nation().addr() == 0 {
        true
    } else {
        let k = (exe::key_nation_index_of_nation(club.nation().addr()) as u32) as i8;
        if !(0..0x23).contains(&k) {
            true
        } else {
            let t = G_LEAGUE_WORLD_CUP_START_DATE + k as usize * 0x48;
            let (day, year) = (read_i16(G_CURRENT_DATE), read_u16(G_CURRENT_DATE_YEAR));
            let (d0, a0) = (read_i16(t), read_u16(t + 2));
            let (d1, a1) = (read_i16(t + 0xf), read_u16(t + 0x11));
            let after_of_start = (day > d0 && year == a0) || year > a0;
            let before_of_end = (day < d1 && year == a1) || year < a1;
            after_of_start && before_of_end
        }
    };
    if !sexta {
        let write = if (value as i32) > -1 || end as u8 != 0 {
            true
        } else if (club_id as i32) <= -1 {
            false
        } else if !mark {
            true
        } else {
            exe::date_days_since(G_CURRENT_DATE, p.date_joined_club() as u32, p.date_joined_club_leap_year() as u32) < 0x16d
        };
        if write {
            let in_the = career_history_node(club, None, value, 0x30 | kind); // cqh8: the empty node of the sixth category
            covered!("cqh_8 on empty");
            append_history_node(this, reg, &in_the);
        }
    }
    if (club_id as i32) > -1 || (value as i32) > -1 {
        write_u16(reg + player_stats_entry::CLUB_LEAGUE_GAMES, 0);
        write_u16(reg + player_stats_entry::CLUB_LEAGUE_GOALS, 0);
        let list = Llist(exe::file_llist_get_nodes(read_usize(this), read_usize(reg + player_stats_entry::HISTORY_START) as u32, read_usize(reg + player_stats_entry::HISTORY_LAST) as u32));
        if !list.is_null() {
            list.set_cursor((list.head() as u32) as usize);
            let mut in_the = exe::llist_get_next(list);
            while in_the != 0 {
                if read_usize(in_the + career_entry::CLUB_ID) as u32 == club_id && *((in_the + career_entry::KIND) as *const u8) & 0xf8 == 0x10 {
                    covered!("cqh_8 matches by club");
                    let a = (reg + player_stats_entry::CLUB_LEAGUE_GAMES) as *mut u16;
                    core::ptr::write_unaligned(a, core::ptr::read_unaligned(a).wrapping_add(read_u8(in_the + career_entry::STATS) as u16)); // cqh8: the matches for the club
                    let g = (reg + player_stats_entry::CLUB_LEAGUE_GOALS) as *mut u16;
                    core::ptr::write_unaligned(g, core::ptr::read_unaligned(g).wrapping_add(read_u8(in_the + career_entry::STATS_GOALS) as u16));
                }
                in_the = exe::llist_get_next(list);
            }
            exe::drop_llist(list);
            exe::crt_operator_delete(list);
        }
        if ARCHIVE_STATS_DRY_RUN.load(Relaxed) {
            let a = (reg + player_stats_entry::CLUB_LEAGUE_GAMES) as *mut u16;
            core::ptr::write_unaligned(a, core::ptr::read_unaligned(a).wrapping_add(ARCHIVE_STATS_PENDING_TOTALS.0));
            let g = (reg + player_stats_entry::CLUB_LEAGUE_GOALS) as *mut u16;
            core::ptr::write_unaligned(g, core::ptr::read_unaligned(g).wrapping_add(ARCHIVE_STATS_PENDING_TOTALS.1));
        }
    }
    1
}

/// The size of one table entry (one category of one season at one club).
///
/// +0 the year, +2 the club id (−1 none), +6..+0x26 the 32 bytes of the category (+6 matches, +7 ..., +0x14 the word),
/// +0x26 the transfer fee (−1 none), +0x2a category × 8 with the type in the low 3 bits. Six entries (categories 1..6)
/// per season.
pub(crate) const HISTORY_ENTRY_SIZE: usize = 0x2b;

/// The entry built on the stack by the original routine (0x2b bytes, zeroed before each one).
pub(crate) struct PlayerStatsEntry(pub(crate) [u8; HISTORY_ENTRY_SIZE]);

impl PlayerStatsEntry {
    pub(crate) fn new(year: u16, club: u32, cat: u8, transfer: u32) -> PlayerStatsEntry {
        let mut r = [0u8; HISTORY_ENTRY_SIZE];
        r[0..2].copy_from_slice(&year.to_le_bytes());
        r[2..6].copy_from_slice(&club.to_le_bytes());
        r[0x26..0x2a].copy_from_slice(&transfer.to_le_bytes());
        r[0x2a] = cat << 3;
        PlayerStatsEntry(r)
    }
    pub(crate) unsafe fn gravar(&self, a: usize) {
        core::ptr::copy_nonoverlapping(self.0.as_ptr(), a as *mut u8, HISTORY_ENTRY_SIZE);
    }
}

/// Shows player_stats.cpp's "Error" box at linha.
pub(crate) unsafe fn show_player_stats_error(row: u32) {
    show_error_at(0xa78310, row);
}

/// Entry k (from 1) after count n in the history buffer: buf + (n + k - 1) × 0x2b.
pub(crate) fn history_entry_at(buf: usize, n: i32, k: i32) -> usize {
    buf.wrapping_add(((n + k) as isize * HISTORY_ENTRY_SIZE as isize - HISTORY_ENTRY_SIZE as isize) as usize)
}

/// Builds the player's career table, six entries (categories) per season and club: the current season, then those from
/// the history file from newest to oldest with the empty years filled, the repeated entries of the same season and club
/// summed and the empty groups removed.
///
/// `PlayerStats::build_career_history(p, &count)`: the table (malloc `exe::crt_malloc` of 500 entries, realloc
/// `exe::crt_realloc` in steps of 500; the caller frees it with `exe::crt_free`) with six entries per season and club,
/// and the count in `*count`. Null person (line 0xb98) or without a record (0xbaa): the error box and 0; id from
/// `G_STAFF_COUNT` on: 0; out of memory: the error box (0xbb2, 0xc00, 0xc26, 0xc41) and 0.
///
/// (1) The current season: the six categories with the year of the club's season
/// (`exe::key_nation_get_club_season_year`), the club (`.club_job()`; −1 without one), transfer −1 and the category's
/// 32 bytes (`exe::playerstats_get_category_record`) when present. (2) The history from the file (FILE_LLIST::get_nodes
/// `exe::file_llist_get_nodes` of `[this]` by the positions
/// `player_stats_entry::HISTORY_START`/`player_stats_entry::HISTORY_LAST` of the record's 0x27-byte entry in
/// `player_stats_fields::PLAYER_ENTRIES`), from end to start (`exe::llist_get_prev`): each node of another season, club
/// or type opens a group: the count moves on by 6; empty years between the two (until the count exceeds 500) become
/// empty groups (club −1, transfer −1); the node's group takes the year, the club, the transfer and the node's type;
/// the node goes into the entry for its category (`career_entry::KIND` / 8) in the group. The list is destroyed
/// (`exe::drop_llist` and `exe::crt_operator_delete`). (3) The count moves on by 6; each entry takes the transfer and
/// the type of the entry six ahead (those of the last group, −1 and 0). (4) A group followed by one of the same year
/// and club, with no transfer in either, the following one's type other than 1 and the word
/// `career_entry::STATS_RATING_TOTAL` other than −1 in both, adds bytes `career_entry::STATS`..+0x13 and the word
/// `career_entry::STATS_RATING_TOTAL` into the following one and disappears (year 0). (5) A group without matches
/// (`career_entry::STATS`, `career_entry::STATS_SUB_APPEARANCES` of the first and the last entry), with a year, without
/// a transfer and of type 0 disappears when it has no club or when another group has its year and the next group is of
/// the same club; one with matches whose last entry has no club (+0xd9) also disappears. (6) The year-0 groups leave
/// the table (the following ones move down) and the count drops by 6 per group.
/// Original: `PlayerStats::build_career_history` (0x7c3e40, player_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn build_career_history(this: usize, p: usize, count: *mut i32) -> usize {
    let p = Staff(p);
    *count = 0;
    if p.is_null() {
        show_player_stats_error(0xb98);
        return 0;
    }
    if read_i32(p.addr()) >= read_i32(G_STAFF_COUNT) {
        return 0;
    }
    let f = p.player();
    if f.is_null() {
        show_player_stats_error(0xbaa);
        return 0;
    }
    let mut buf = exe::crt_malloc((0x53fc) as u32);
    if buf == 0 {
        show_player_stats_error(0xbb2);
        return 0;
    }
    let mut cap: i32 = 500;
    let club = p.club_job();
    let mut last = PlayerStatsEntry::new(0, 0, 0, 0);
    for cat in 1..=6u8 {
        let year = exe::key_nation_get_club_season_year(club);
        let id = if club.is_null() { 0xffff_ffff } else { read_usize(club.addr()) as u32 }; // cqf8: the club of the current season
        covered!("cqf_8 current season");
        let mut r = PlayerStatsEntry::new(year, id, cat, 0xffff_ffff);
        let c = exe::playerstats_get_category_record(this, f, cat as u32);
        if c != 0 {
            core::ptr::copy_nonoverlapping(c as *const u8, r.0.as_mut_ptr().add(6), 32);
        }
        r.gravar(history_entry_at(buf, *count, cat as i32));
        last = r;
    }
    // the year, the club and the type of the open group (the type starts at 0xff: the first node always opens a group)
    let mut year_current = u16::from_le_bytes([last.0[0], last.0[1]]);
    let mut club_current = u32::from_le_bytes([last.0[2], last.0[3], last.0[4], last.0[5]]);
    let mut kind_current: u8 = 0xff;
    let reg_sheet = read_usize(this + player_stats_fields::PLAYER_ENTRIES).wrapping_add((read_i32(f.addr()) as isize * 0x27) as usize);
    let list = Llist(exe::file_llist_get_nodes(read_usize(this), read_usize(reg_sheet + player_stats_entry::HISTORY_START) as u32, read_usize(reg_sheet + player_stats_entry::HISTORY_LAST) as u32));
    if !list.is_null() {
        list.set_cursor((list.tail() as u32) as usize);
        let mut in_the = exe::llist_get_prev(list);
        while in_the != 0 {
            let kind = read_u8(in_the + career_entry::KIND);
            if !(read_u16(in_the) == year_current && read_usize(in_the + career_entry::CLUB_ID) as u32 == club_current && kind & 7 == kind_current) {
                *count += 6;
                year_current = year_current.wrapping_sub(1);
                if year_current > read_u16(in_the) {
                    loop {
                        let mut size = cap as usize * HISTORY_ENTRY_SIZE;
                        for cat in 1..=6u8 {
                            let r = PlayerStatsEntry::new(year_current, 0xffff_ffff, cat, 0xffff_ffff);
                            if *count + cat as i32 - 1 >= cap {
                                size += 0x53fc;
                                cap += 500;
                                buf = exe::crt_realloc(buf, (size) as u32);
                                if buf == 0 {
                                    show_player_stats_error(0xc00);
                                    return 0;
                                }
                            }
                            r.gravar(history_entry_at(buf, *count, cat as i32));
                        }
                        *count += 6;
                        if *count > 500 {
                            break;
                        }
                        year_current = year_current.wrapping_sub(1);
                        if year_current <= read_u16(in_the) {
                            break;
                        }
                    }
                }
                let mut size = cap as usize * HISTORY_ENTRY_SIZE;
                let year_in = read_u16(in_the); // cqf8: the year of the group of the node
                let club_in = read_usize(in_the + career_entry::CLUB_ID) as u32; // cqf8: the club of the group of the node
                for cat in 1..=6u8 {
                    let mut r = PlayerStatsEntry::new(year_in, club_in, cat, read_usize(in_the + career_entry::TRANSFER_FEE) as u32);
                    r.0[0x2a] = (cat << 3) | (kind & 7);
                    covered!("cqf_8 history season");
                    if *count + cat as i32 - 1 >= cap {
                        size += 0x53fc;
                        cap += 500;
                        buf = exe::crt_realloc(buf, (size) as u32);
                        if buf == 0 {
                            show_player_stats_error(0xc26);
                            return 0;
                        }
                    }
                    r.gravar(history_entry_at(buf, *count, cat as i32));
                }
                year_current = read_u16(in_the);
                club_current = read_usize(in_the + career_entry::CLUB_ID) as u32;
                kind_current = kind & 7;
            }
            if (kind >> 3) as i32 - 1 + *count >= cap {
                cap += 500;
                buf = exe::crt_realloc(buf, (cap as usize * HISTORY_ENTRY_SIZE) as u32);
                if buf == 0 {
                    show_player_stats_error(0xc41);
                    return 0;
                }
            }
            core::ptr::copy_nonoverlapping(in_the as *const u8, history_entry_at(buf, *count, (kind >> 3) as i32) as *mut u8, HISTORY_ENTRY_SIZE);
            in_the = exe::llist_get_prev(list);
        }
        exe::drop_llist(list);
        exe::crt_operator_delete(list);
    }
    *count += 6;
    // (3) the transfer and the type move down from the next group
    let n = *count;
    for i in 0..n {
        let e = buf + i as usize * HISTORY_ENTRY_SIZE;
        if i + 6 < n {
            write_u32(e + career_entry::TRANSFER_FEE, read_usize(e + 6 * HISTORY_ENTRY_SIZE + career_entry::TRANSFER_FEE) as u32);
            write_u8(e + career_entry::KIND, (read_u8(e + career_entry::KIND) & 0xf8) | (read_u8(e + 6 * HISTORY_ENTRY_SIZE + career_entry::KIND) & 7));
        } else {
            write_u32(e + career_entry::TRANSFER_FEE, 0xffff_ffff);
            write_u8(e + career_entry::KIND, read_u8(e + career_entry::KIND) & 0xf8);
        }
    }
    // (4) equal entries of the next group add up and the one above disappears
    let mut k = 6i32;
    while k - 6 < *count {
        let ei = buf + (k - 6) as usize * HISTORY_ENTRY_SIZE;
        let mut j = k;
        while j < *count {
            let ej = buf + j as usize * HISTORY_ENTRY_SIZE;
            if read_u16(ei) == read_u16(ej)
                && read_u8(ej + career_entry::KIND) & 7 != 1
                && read_i32(ej + career_entry::TRANSFER_FEE) == -1
                && read_i32(ei + career_entry::TRANSFER_FEE) == -1
                && read_usize(ei + career_entry::CLUB_ID) == read_usize(ej + career_entry::CLUB_ID)
                && read_u16(ei + career_entry::STATS_RATING_TOTAL) != 0xffff
                && read_u16(ej + career_entry::STATS_RATING_TOTAL) != 0xffff
            {
                for o in 6..0x14 {
                    write_u8(ej + o, read_u8(ej + o).wrapping_add(read_u8(ei + o))); // cqf8: sum of the repeated entry
                }
                write_u16(ej + career_entry::STATS_RATING_TOTAL, read_u16(ej + career_entry::STATS_RATING_TOTAL).wrapping_add(read_u16(ei + career_entry::STATS_RATING_TOTAL)));
                if read_i32(ei + career_entry::TRANSFER_FEE) != -1 || (read_u8(ei + career_entry::KIND) & 7 == 1 && read_i32(ej + career_entry::TRANSFER_FEE) == -1) {
                    write_u32(ej + career_entry::TRANSFER_FEE, read_usize(ei + career_entry::TRANSFER_FEE) as u32);
                    write_u8(ej + career_entry::KIND, (read_u8(ej + career_entry::KIND) & 0xf8) | (read_u8(ei + career_entry::KIND) & 7));
                }
                write_u16(ei, 0);
                break;
            }
            j += 6;
        }
        k += 1;
    }
    // (5) empty groups disappear (year 0)
    let mut g = 0i32;
    while g < *count {
        let e = buf + g as usize * HISTORY_ENTRY_SIZE;
        let clear = if read_u8(e + career_entry::STATS) == 0
            && read_u8(e + career_entry::STATS_SUB_APPEARANCES) == 0
            && read_u8(e + 0xdd) == 0
            && read_u8(e + 0xde) == 0
            && read_u16(e) != 0
            && read_i32(e + career_entry::TRANSFER_FEE) == -1
            && read_u8(e + career_entry::KIND) & 7 == 0
        {
            let mut z = false;
            let mut j = 0i32;
            while j < *count {
                if g != j {
                    let c = read_i32(e + career_entry::CLUB_ID);
                    if c == -1 {
                        z = true;
                        break;
                    }
                    let ej = buf + (j / 6) as usize * 0x102;
                    if read_u16(ej) == read_u16(e) && g + 6 < *count && read_i32(e + 0x104) == c {
                        z = true;
                        break;
                    }
                }
                j += 6;
            }
            z
        } else {
            read_i32(e + 0xd9) == -1
        };
        if clear {
            for t in 0..6 {
                write_u16(e + t * HISTORY_ENTRY_SIZE, 0); // cqf8: o grupo some
            }
        }
        g += 6;
    }
    // (6) the year-0 groups leave and the following ones move down
    let mut i = 0i32;
    while i < *count {
        let e = buf + (i / 6) as usize * 0x102;
        if read_u16(e) == 0 {
            let mut d = i + 6;
            let mut a = e + 0x102;
            while d < *count {
                core::ptr::copy(a as *const u8, (a - 0x102) as *mut u8, 0x102);
                d += 6;
                a += 0x102;
            }
            *count -= 6;
            i -= 6;
        }
        i += 6;
    }
    buf
}

/// Returns how many years since the person played for the club: 0 when they are there, −1 when never.
///
/// `player_stats_years_since_at_club(p, club)`: how many years since the person played for the club: 0 if they are in
/// it (`.club_job()`), −1 if never; otherwise today's year (`G_CURRENT_DATE_YEAR`) minus the highest year among the
/// history groups (`exe::playerstats_build_career_history` on `G_PLAYER_STATS`; the last entry of each group, +0xd7 the
/// year, +0xd9 the club) with the club. Null person (line 0x133f), null club (0x1347) or without a record (0x135f): the
/// error box and −1; id from `G_STAFF_COUNT` on: −1. The caller calls it with the PlayerStats in ecx, which it does not
/// use. Called from 0x5b03e0 (does not run in the automatic career: it passes through untested).
/// Original: `player_stats_years_since_at_club` (0x7c6e30, player_stats.cpp, stdcall).
pub(crate) unsafe extern "stdcall" fn player_stats_years_since_at_club(p: usize, club: usize) -> i16 {
    let p = Staff(p);
    if p.is_null() {
        show_player_stats_error(0x133f);
        return -1;
    }
    if club == 0 {
        show_player_stats_error(0x1347);
        return -1;
    }
    if read_i32(p.addr()) >= read_i32(G_STAFF_COUNT) {
        return -1;
    }
    if p.club_job() == Club(club) {
        return 0;
    }
    if p.player().is_null() {
        show_player_stats_error(0x135f);
        return -1;
    }
    let mut n = 0i32;
    let t = exe::playerstats_build_career_history(read_usize(G_PLAYER_STATS), p, &mut n);
    let mut greater = 0x7b3i32;
    if t != 0 {
        let mut i = 0i32;
        let mut e = t + 0xd7;
        while i < n {
            let c = read_i32(e + 2);
            if c >= 0 && c == read_i32(club) && read_u16(e) as i32 > greater {
                greater = read_u16(e) as i32;
            }
            i += 6;
            e += 0x102;
        }
    }
    exe::crt_free(t);
    if greater == 0x7b3 {
        return -1;
    }
    read_u16(G_CURRENT_DATE_YEAR).wrapping_sub(greater as u16) as i16
}

/// The qsort order of the history records: by person, by year and by the first field.
///
/// `player_stats_compare_history_by_staff(a, b)`, the qsort order of the staff_history.dat records when the statistics
/// are created (0x7bfd50, pointer at 0x7c05ad): null `a` 1, null `b` −1; by person (+4, unsigned), then by year (+8,
/// signed word), then the difference of the first dword.
/// Original: `player_stats_compare_history_by_staff` (0x7c6de0, player_stats.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_stats_compare_history_by_staff(a: usize, b: usize) -> i32 {
    if a == 0 {
        return 1;
    }
    if b == 0 {
        return -1;
    }
    let (pa, pb) = (read_usize(a + 4) as u32, read_usize(b + 4) as u32);
    if pa > pb {
        return 1;
    }
    if pa < pb {
        return -1;
    }
    let (aa, ab) = (read_u16(a + 8) as i16, read_u16(b + 8) as i16);
    if aa > ab {
        return 1;
    }
    if aa != ab {
        return -1;
    }
    read_i32(a).wrapping_sub(read_i32(b))
}

/// Returns the requested statistic of the category record (without a record, the default for the rating and the
/// average), or the combined ratings of categories 2 to 5.
///
/// `PlayerStats::get_stat(player, category, which, default)`, as the original leaves it in x87. No player: the "Error"
/// box (line 0x659) and 0.0; id (+0) outside the table (`G_PLAYER_DATA_COUNT`): 0.0. With `which` ≠ 0x13 and the
/// category (signed byte) up to 6: the category record (`exe::playerstats_get_category_record`) gives the statistic
/// (`FN_PLAYER_STATS_GET_RECORD_VALUE` with `which` and `default`); without a record, `default` for 0x12 and 0x14 and
/// 0.0 for the others. Otherwise the combined ratings from categories 2+3 (matches n and total t of
/// `player_category_stats::RATING_TOTAL`: n < 20, ((20 − n)·5 + t)·0.05f; otherwise t/n; stored as f32), 4 (n < 8, ((8
/// − n)·3 + t)·0.125; otherwise t/n; f32) and 5 (n < 5, ((5 − n) + t)·0.2f; otherwise t/n; in x87): category 100,
/// (c5·1.5 + c4·2.5 + c23·6)·0.1; 101, (c5·3 + c4·5 + 2·c23)·0.1; 102, (c5·5 + c4·4 + c23)·0.1; the others 0.0. Without
/// record 4 or 5 the original reads uninitialised locals (the copy uses zero; the comparer leaves those cases to the
/// original). Called from the line-up choice `lineup_slot_score`, MATCH_PLAYER::setup `exe::match_player_setup`, the
/// club reputation `club_reputation_for_staff`, the player strength `staff_get_player_strength_flags`, the staff's
/// daily pass 0x5ce2d0 and others. Hot: no counter.
/// Original: `PlayerStats::get_stat` (0x7c1e30, player_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn get_stat(this: usize, player: usize, category: u32, which: u32, default: f32) -> f64 {
    if player == 0 {
        show_error_at(0xa78310, 0x659);
        return 0.0;
    }
    if read_usize(player) as i32 >= read_usize(G_PLAYER_DATA_COUNT) as i32 {
        return 0.0;
    }
    if which as u8 != 0x13 && category as u8 as i8 <= 6 {
        let r = exe::playerstats_get_category_record(this, player, category);
        if r != 0 {
            let value: unsafe extern "stdcall" fn(usize, u32, u32) -> f64 = core::mem::transmute(FN_PLAYER_STATS_GET_RECORD_VALUE);
            return value(r, which, default.to_bits()); // cpu3: the record value
        }
        if which as u8 == 0x12 || which as u8 == 0x14 {
            return default as f64; // cpu3: without a record, the default
        }
        return 0.0; // cpu3: no record, zero
    }
    let (mut n, mut t) = (0u8, 0i16);
    let r2 = exe::playerstats_get_category_record(this, player, 2);
    if r2 != 0 {
        n = read_u8(r2);
        t = read_i16(r2 + player_category_stats::RATING_TOTAL);
    }
    let r3 = exe::playerstats_get_category_record(this, player, 3);
    if r3 != 0 {
        n = n.wrapping_add(read_u8(r3));
        t = t.wrapping_add(read_i16(r3 + player_category_stats::RATING_TOTAL));
    }
    let c23 = if n < 0x14 {
        (((0x14 - n as i32) as f64 * 5.0 + t as f64) * (0.05f32 as f64)) as f32
    } else {
        (t as f64 / n as f64) as f32
    };
    // simplification: without record 4 the original reads the slot of byte n with the 3 upper bytes without a value; the copy uses zero
    let mut c4 = f32::from_bits(n as u32);
    let r4 = exe::playerstats_get_category_record(this, player, 4);
    if r4 != 0 {
        let k = read_u8(r4);
        let v = read_i16(r4 + player_category_stats::RATING_TOTAL) as f64;
        c4 = if k < 8 { (((8 - k as i32) as f64 * 3.0 + v) * 0.125) as f32 } else { (v / k as f64) as f32 };
    }
    let mut c5 = 0.0f64; // simplification: without record 5, the original loads an uninitialized slot; the copy uses zero
    let r5 = exe::playerstats_get_category_record(this, player, 5);
    if r5 != 0 {
        let k = read_u8(r5);
        let v = read_i16(r5 + player_category_stats::RATING_TOTAL) as f64;
        c5 = if k < 5 { ((5 - k as i32) as f64 + v) * (0.2f32 as f64) } else { v / k as f64 };
    }
    let (c23, c4) = (c23 as f64, c4 as f64);
    match category as u8 as i8 as i32 {
        100 => ((c5 * 1.5 + c4 * 2.5) + c23 * 6.0) * 0.1,
        101 => ((c5 * 3.0 + c4 * 5.0) + (c23 + c23)) * 0.1,
        102 => ((c5 * 5.0 + c4 * 4.0) + c23) * 0.1,
        _ => 0.0,
    }
}

/// The order of the language records: by person id and by language, with 0xff matching any language.
///
/// `player_stats_compare_language_entries(a, b)` (the qsort and bsearch of the languages, 6-byte records {id, language,
/// fluency}): null a, −1; null b, 1; different ids (+0), the difference; language 0xff in either one, 0; otherwise the
/// difference of the languages (`language_entry::LANGUAGE`, signed). Used by the language fluency
/// `get_language_fluency` and by the languages added, removed and improved.
/// Original: `player_stats_compare_language_entries` (0x7c6d40, player_stats.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_stats_compare_language_entries(a: usize, b: usize) -> i32 {
    if a == 0 {
        return -1;
    }
    if b == 0 {
        return 1;
    }
    let (ia, ib) = (read_usize(a) as i32, read_usize(b) as i32);
    if ia != ib {
        return ia.wrapping_sub(ib);
    }
    let (la, lb) = (read_u8(a + language_entry::LANGUAGE), read_u8(b + language_entry::LANGUAGE));
    if la == 0xff || lb == 0xff {
        return 0;
    }
    la as i8 as i32 - lb as i8 as i32
}

/// the order of the player history by the dword +0xa and then by +4
/// Original: `player_stats_compare_history_by_club` (0x7c6d90, player_stats.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_stats_compare_history_by_club(a: usize, b: usize) -> i32 {
    if a == 0 {
        return 1;
    }
    if b == 0 {
        return -1;
    }
    let (ua, ub) = (read_usize(a + staff_history::CLUB) as u32, read_usize(b + staff_history::CLUB) as u32);
    if ua != ub {
        return if ua > ub { 1 } else { -1 };
    }
    let (va, vb) = (read_usize(a + 4) as u32, read_usize(b + 4) as u32);
    if va > vb {
        1
    } else if va < vb {
        -1
    } else {
        0
    }
}

/// Sums the goals of every season and club of the player's career table (`build_career_history`), in 16 bits.
///
/// The original receives the PlayerStats in ecx and does not read it. `player_stats_get_career_goals(person)` (called
/// from MATCH_PLAYER::setup `exe::match_player_setup`, which writes it into +0x43 of the match player): null person,
/// the "Error" box (line 0xb4b) and 0; id from `G_STAFF_COUNT` on, 0; without the player record (`.player()`), the
/// error box (line 0xb5d) and 0. Otherwise the career table (`exe::playerstats_build_career_history` of
/// `G_PLAYER_STATS`: 0x2b-byte entries, six per season and club) and the sum, in 16 bits, of byte +8 of the sixth entry
/// of each group (+0xdf); the table is freed (`exe::crt_free`, also when null). Hot (every player of every match): no
/// counter.
/// Original: `player_stats_get_career_goals` (0x7c3d20, player_stats.cpp, stdcall, ret 4).
pub(crate) unsafe extern "stdcall" fn player_stats_get_career_goals(person: usize) -> u16 {
    let person = Staff(person);
    if person.is_null() {
        show_error_at(0xa78310, 0xb4b);
        return 0;
    }
    if read_i32(person.addr()) >= read_i32(G_STAFF_COUNT) {
        return 0;
    }
    if person.player().is_null() {
        show_error_at(0xa78310, 0xb5d);
        return 0;
    }
    let mut n = 0i32;
    let t = exe::playerstats_build_career_history(read_usize(G_PLAYER_STATS), person, &mut n);
    let mut s = 0u16;
    if t != 0 {
        let mut i = 0i32; // cps9: from the first group
        while i < n {
            s = s.wrapping_add(read_u8(t + 0xdf + (i / 6) as usize * 0x102) as u16);
            i += 6;
        }
    }
    exe::crt_free(t);
    s // cps9: the career goals
}

// simplification: the history goes to the file (does not run twice) and the copy writes nothing else: original only; the
// copy takes the branch.

/// Address of the category (1..6) slot in the player's 39-byte stats index record in [this+0x30]; None without player
/// or out of range.
pub(crate) unsafe fn category_slot(this: usize, player: usize, category: u32) -> Option<usize> {
    let k = (category as u8 as i8 as i32).wrapping_sub(1);
    if player == 0 || k as u32 > 5 {
        return None;
    }
    Some(read_usize(this + player_stats_fields::PLAYER_ENTRIES).wrapping_add(read_usize(player).wrapping_mul(39)) + 4 * k as usize)
}

/// Shows player_stats.cpp's (0xa78310) "Memory Allocation Error" box for a line and text; the game continues.
///
/// Text "v%s %s.%s %d (%s)" (version 0x90d130, name and extension, `linha`, `texto`) at 0xae24d0, the translated title
/// (0x66f4e0) at 0xae28bc, the body (0x9a7ff8 with 0xae24d0) at 0xae26c4, and the box `exe::gui_show_message_box`.
pub(crate) unsafe fn show_stats_memory_error(row: u32, text: usize) {
    let version: unsafe extern "C" fn(*mut u8, *mut u8, u32, usize) -> usize = core::mem::transmute(FN_UTILS_GET_VERSION_STRING);
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let translate: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let (mut nome, mut ext) = ([0u8; 256], [0u8; 256]);
    exe::crt_strtok(0xa78310, 0, 0, nome.as_mut_ptr(), ext.as_mut_ptr());
    let s = version(nome.as_mut_ptr(), ext.as_mut_ptr(), row, text);
    format(0xae24d0, 0x9a8120, s, nome.as_ptr(), ext.as_ptr(), row, text);
    translate(0xae28bc, 0x9a8108);
    translate(0xae26c4, 0x9a7ff8, 0xae24d0usize);
    exe::gui_show_message_box(0xae28bc, 0xae26c4, 0);
}

/// Returns the 0x20-byte record of the player's category (1..6), through the index in the 39-byte entry of his id; 0
/// without an index.
///
/// `PlayerStats::get_category_record(player, category)`: the 0x20-byte record (`[this +
/// player_stats_fields::CATEGORY_RECORDS]` + 32 × index) of the player's category (category_slot), or 0 when the index
/// is −1 or lower. No player (`player_stats.cpp 2661`) or outside 1..6 (`2727`): the error box and 0. Called from
/// PlayerStats::record_match 0x7c10e6 and PlayerStats::get_stat `get_stat` (the match engine's averages). Hot: no
/// counter.
/// Original: `PlayerStats::get_category_record` (0x7c3920, player_stats.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn get_category_record(this: usize, player: usize, category: u32) -> usize {
    let slot = match category_slot(this, player, category) {
        Some(v) => v,
        _ => {
            show_error_at(0xa78310, if player == 0 { 0xa65 } else { 0xaa7 });
            return 0;
        }
    };
    let i = read_usize(slot) as i32; // the category index
    if i <= -1 {
        return 0;
    }
    read_usize(this + player_stats_fields::CATEGORY_RECORDS).wrapping_add((i as usize) << 5)
}

/// Returns the player's category record; without an index, the first free record (`player_category_stats::RATING_TOTAL`
/// = 0xffff) or a new one at the end (grows by 100), zeroed.
///
/// `PlayerStats::create_stats(player, category)`: the player's category record (category_slot); without an index (−1),
/// with loose records (`player_stats_fields::FREE_CATEGORY_COUNT`), the first record of
/// `player_stats_fields::CATEGORY_RECORDS` (count `player_stats_fields::CATEGORY_COUNT`) with
/// `player_category_stats::RATING_TOTAL` = 0xffff becomes his (cleared; the loose count goes down); otherwise one at
/// the end (cleared; the count goes up): when full (capacity `player_stats_fields::CATEGORY_CAPACITY`), it grows in
/// steps of 100 (realloc `exe::crt_realloc`; out of memory, the error box 0xef4 and 0). No player (`player_stats.cpp
/// 3730`) or outside 1..6 (`3786`): the error box and 0. Called from PlayerStats::record_match 0x7c10f9.
/// Original: `PlayerStats::create_stats` (0x7c5d80, player_stats.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn create_stats(this: usize, player: usize, category: u32) -> usize {
    let slot = match category_slot(this, player, category) {
        Some(v) => v,
        _ => {
            show_error_at(0xa78310, if player == 0 { 0xe92 } else { 0xeca });
            return 0;
        }
    };
    if read_usize(slot) as i32 != -1 {
        return read_usize(this + player_stats_fields::CATEGORY_RECORDS).wrapping_add(read_usize(slot) << 5);
    }
    if read_usize(this + player_stats_fields::FREE_CATEGORY_COUNT) != 0 {
        let n = read_usize(this + player_stats_fields::CATEGORY_COUNT) as i32;
        let mut i = 0i32;
        while i < n {
            let r = read_usize(this + player_stats_fields::CATEGORY_RECORDS).wrapping_add((i as usize) << 5);
            if read_u16(r + player_category_stats::RATING_TOTAL) == 0xffff {
                covered!("cpq_10 record freed");
                core::ptr::write_bytes(r as *mut u8, 0, 0x20);
                write_usize(slot, i as usize);
                write_usize(this + player_stats_fields::FREE_CATEGORY_COUNT, read_usize(this + player_stats_fields::FREE_CATEGORY_COUNT).wrapping_sub(1));
                return r;
            }
            i += 1;
        }
    }
    let n = read_usize(this + player_stats_fields::CATEGORY_COUNT) as i32;
    if n >= read_usize(this + player_stats_fields::CATEGORY_CAPACITY) as i32 {
        let cap = read_usize(this + player_stats_fields::CATEGORY_CAPACITY).wrapping_add(100);
        write_usize(this + player_stats_fields::CATEGORY_CAPACITY, cap);
        let p = exe::crt_realloc(read_usize(this + player_stats_fields::CATEGORY_RECORDS), (cap << 5) as u32);
        write_usize(this + player_stats_fields::CATEGORY_RECORDS, p);
        if p == 0 {
            show_stats_memory_error(0xef4, 0xa784fc); // "PLAYER_STATS::create_stats() : Unable to allocate enough memory"
            return 0;
        }
    }
    covered!("cpq_10 new record");
    write_usize(slot, read_usize(this + player_stats_fields::CATEGORY_COUNT)); // the new index
    write_usize(this + player_stats_fields::CATEGORY_COUNT, read_usize(this + player_stats_fields::CATEGORY_COUNT).wrapping_add(1));
    let r = read_usize(this + player_stats_fields::CATEGORY_RECORDS).wrapping_add(read_usize(slot) << 5);
    core::ptr::write_bytes(r as *mut u8, 0, 0x20);
    r
}

compare_value!(compare_is_retirement_pending, is_retirement_pending, IDX_IS_RETIREMENT_PENDING, (pessoa: usize) -> u8);

/// The person's 6-byte language record (id, language, fluency) via bsearch in [this+0x3c]; 0 if not found.
pub(crate) unsafe fn find_language_record(this: usize, person: usize, language: u8) -> usize {
    let mut key = [0u8; 8];
    core::ptr::write_unaligned(key.as_mut_ptr() as *mut u32, read_usize(person) as u32);
    key[4] = language; // the comparison only reads byte +4 of the key
    exe::crt_bsearch((key.as_ptr()) as usize, read_usize(this + player_stats_fields::LANGUAGES), read_usize(this + player_stats_fields::LANGUAGE_COUNT) as u32, 6, 0x7c6d40)
}

/// Appends the new entry to the language table (6 bytes: id, language, fluency up to 10; starts at 100, grows by 100)
/// and sorts it when asked (qsort).
///
/// `PlayerStats::add_language(person, language, fluencia, sort)`: the language table (6 bytes per record in
/// `player_stats_fields::LANGUAGES`, capacity `player_stats_fields::LANGUAGE_CAPACITY`, count
/// `player_stats_fields::LANGUAGE_COUNT`) starts with 100 (malloc `exe::crt_malloc` 0x258) and grows by 100 (realloc
/// `exe::crt_realloc`) when full; the new record at the end: the person's id, the language (`language_entry::LANGUAGE`)
/// and the fluency (`language_entry::FLUENCY`, at most 10, signed); with `sort`, qsort (`exe::crt_qsort`) with the
/// comparison `player_stats_compare_language_entries`. Out of memory: fatal error box.
/// Original: `PlayerStats::add_language` (0x7c6a30, player_stats.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn add_language(this: usize, person: usize, language: u32, fluencia: u32, sort: u32) {
    if read_usize(this + player_stats_fields::LANGUAGES) == 0 {
        let p = exe::crt_malloc(0x258);
        write_u32(this + player_stats_fields::LANGUAGES, p as u32);
        if p == 0 {
            show_error_at(0xa78310, 0x11fd);
            fatal_exit();
        }
        write_u32(this + player_stats_fields::LANGUAGE_CAPACITY, 0x64);
    }
    let before = read_usize(this + player_stats_fields::LANGUAGES); // realloc keeps the order
    let cap = read_usize(this + player_stats_fields::LANGUAGE_CAPACITY);
    if cap == read_usize(this + player_stats_fields::LANGUAGE_COUNT) {
        let p = exe::crt_realloc(read_usize(this + player_stats_fields::LANGUAGES), (cap as u32).wrapping_mul(3).wrapping_add(0x12c).wrapping_mul(2));
        write_u32(this + player_stats_fields::LANGUAGES, p as u32);
        if p == 0 {
            show_error_at(0xa78310, 0x1208);
            fatal_exit();
        }
        write_u32(this + player_stats_fields::LANGUAGE_CAPACITY, (read_usize(this + player_stats_fields::LANGUAGE_CAPACITY) as u32).wrapping_add(0x64));
    }
    covered!("cpo_12 new language");
    let n = read_usize(this + player_stats_fields::LANGUAGE_COUNT);
    let table = read_usize(this + player_stats_fields::LANGUAGES);
    let f = fluencia as u8;
    let mut record = [0u8; 6];
    record[..4].copy_from_slice(&(read_usize(person) as u32).to_le_bytes());
    record[4] = language as u8;
    record[5] = if (f as i8) > 10 { 10 } else { f };
    // branch desempenho: a table known to be strictly sorted, with no language 0xff (which the comparison finds equal
    // to any), takes the record at its place: the order qsort would give, without sorting the whole table at every new
    // language (with every league, hundreds of thousands of records at the game's creation)
    let key = record.as_ptr() as usize;
    let mut place = None;
    if sort != 0 && language as u8 != 0xff && languages_sorted(this) == Some((before, n)) {
        let (mut lo, mut hi) = (0usize, n);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if player_stats_compare_language_entries(table + mid * 6, key) <= 0 {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        // an equal record already there: the order of the two is qsort's business
        if lo == 0 || player_stats_compare_language_entries(table + (lo - 1) * 6, key) != 0 {
            place = Some(lo);
        }
    }
    let sorted = place.is_some();
    if let Some(lo) = place {
        core::ptr::copy((table + lo * 6) as *const u8, (table + lo * 6 + 6) as *mut u8, (n - lo) * 6);
        core::ptr::copy_nonoverlapping(record.as_ptr(), (table + lo * 6) as *mut u8, 6);
    } else {
        core::ptr::copy_nonoverlapping(record.as_ptr(), table.wrapping_add(n.wrapping_mul(6)) as *mut u8, 6);
    }
    write_u32(this + player_stats_fields::LANGUAGE_COUNT, (n as u32).wrapping_add(1));
    if sort != 0 {
        covered!("cpo_12 languages sorted");
        if !sorted {
            exe::crt_qsort(table, (n + 1) as u32, 6, 0x7c6d40);
        }
        // strictly increasing, with no language 0xff: two records the comparison finds equal (the original makes some,
        // the same person and language twice) take the order of qsort's partitions, which only qsort gives
        let clean = sorted
            || ((0..=n).all(|k| read_u8(table + k * 6 + language_entry::LANGUAGE) != 0xff)
                && (0..n).all(|k| player_stats_compare_language_entries(table + k * 6, table + k * 6 + 6) < 0));
        set_languages_sorted(this, if clean { Some((table, n + 1)) } else { None });
    } else {
        set_languages_sorted(this, None);
    }
}

/// The language table last left strictly sorted by `add_language`, with no language 0xff: (object, table, count). Anything else
/// that changes the table (the removal, the load) changes its count or its address, or clears this.
static LANGUAGES_SORTED: std::sync::Mutex<Option<(usize, usize, usize)>> = std::sync::Mutex::new(None);

fn languages_sorted(this: usize) -> Option<(usize, usize)> {
    match *LANGUAGES_SORTED.lock().unwrap_or_else(|e| e.into_inner()) {
        Some((o, t, n)) if o == this => Some((t, n)),
        _ => None,
    }
}

pub(crate) fn set_languages_sorted(this: usize, v: Option<(usize, usize)>) {
    *LANGUAGES_SORTED.lock().unwrap_or_else(|e| e.into_inner()) = v.map(|(t, n)| (this, t, n));
}

/// finds the person's entry for the language (bsearch) and adds the increase to the fluency, up to 10; without one,
/// adds the language with the increase as fluency
/// Original: `PlayerStats::improve_language` (0x7c6ca0, player_stats.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn improve_language(this: usize, person: usize, language: u32, raise: u32, sort: u32) {
    if read_usize(this + player_stats_fields::LANGUAGES) == 0 {
        exe::playerstats_add_language(this, person, language, raise, sort);
        return;
    }
    let r = find_language_record(this, person, language as u8);
    if r == 0 {
        exe::playerstats_add_language(this, person, language, raise, sort);
        return;
    }
    covered!("cpo_12 language improved");
    let f = read_u8(r + language_entry::FLUENCY).wrapping_add(raise as u8);
    write_u8(r + language_entry::FLUENCY, f);
    if (f as i8) > 10 {
        write_u8(r + language_entry::FLUENCY, 10);
    }
}

/// frees the player's 6 category records (+0xe = −1, +1 to the free count), clears the league totals and recent ratings
/// and empties the history; turned off (DESLIGADAS) from 2026-10-29 to 2026-10-31, when the test criterion changed and the list was emptied: with the detour the career in Rust mode left the reference
/// be54a138 (bisection of batch 251's 39 routines; with `construct_news_item`, the news constructor, the game later crashed in
/// `player_stats_reset_player` on a broken index); the cause (stack residue or a difference in the copy) is not isolated yet; the copy
/// stays in the code and does not run. No person (`player_stats.cpp 4209`) or no player sheet (`4213`): the error box
/// and the game stops
/// Original: `PlayerStats::reset_player` (0x7c6650, player_stats.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_stats_reset_player(this: usize, person: usize) -> usize {
    let person = Staff(person);
    if person.is_null() {
        fatal_error_at(0xa78310, 0x1071);
    }
    if person.player().is_null() {
        fatal_error_at(0xa78310, 0x1075);
    }
    let r = read_usize(this + player_stats_fields::PLAYER_ENTRIES).wrapping_add(read_usize(person.player().addr()).wrapping_mul(39)); // the id of the player profile (+0x61), not the person’s
    for k in 0..6usize {
        let i = read_usize(r + 4 * k);
        if i as u32 == 0xffff_ffff {
            continue;
        }
        write_u16(read_usize(this + player_stats_fields::CATEGORY_RECORDS).wrapping_add(i << 5) + player_category_stats::RATING_TOTAL, 0xffff);
        write_u32(this + player_stats_fields::FREE_CATEGORY_COUNT, (read_usize(this + player_stats_fields::FREE_CATEGORY_COUNT) as u32).wrapping_add(1));
        write_u32(r + 4 * k, 0xffff_ffff);
    }
    write_u16(r + player_stats_entry::CLUB_LEAGUE_GAMES, 0);
    write_u16(r + player_stats_entry::CLUB_LEAGUE_GOALS, 0);
    write_u8(r + player_stats_entry::LAST_RATING, 0);
    write_u8(r + player_stats_entry::RECENT_RATINGS + 1, 0);
    write_u8(r + player_stats_entry::RECENT_RATINGS, 0);
    exe::file_llist_reset_last_offset(read_usize(this), r + player_stats_entry::HISTORY_START, r + player_stats_entry::HISTORY_LAST)
}

/// Returns from 0 to 10 how well the person speaks the language: the contract level, 10 for a nation (or the second
/// one) speaking the language, or the learned language (binary search).
///
/// `PlayerStats::get_language_fluency(person, club, language, by_contract)`: how well the person speaks `language` (0
/// to 10). Human manager (id ≥ `G_STAFF_COUNT`): 10 if it is the language (`.first_language()`) of their nation
/// (`.nation()`), otherwise 0. With `by_contract`, the contract with the club
/// (`exe::contract_manager_get_contract_for_club`) of someone playing at a club (`.club_job()`) of the same nation as
/// `club` (`.nation()`): the contract level (`.squad_status()` & 0xf). 10 if the nation (`.nation()`) or the second one
/// (`.second_nation()`) speaks the language of `club`'s nation or `language`. Otherwise the learned language: the
/// binary search (bsearch `exe::crt_bsearch`, comparison `player_stats_compare_language_entries`, 6-byte records at
/// `player_stats_fields::LANGUAGES`, `player_stats_fields::LANGUAGE_COUNT` of them) for the key {id, language}, byte
/// `language_entry::FLUENCY`; without the table or the record, 0. The callers read only `al`.
/// Original: `PlayerStats::get_language_fluency` (0x7c6830, player_stats.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn get_language_fluency(this: usize, person: usize, club: usize, language: u32, by_contract: u32) -> u8 {
    let person = Staff(person);
    let club = Club(club);
    let language = language as u8;
    if !person.is_null() && read_usize(person.addr()) as i32 >= read_usize(G_STAFF_COUNT) as i32 {
        return if (person.nation().first_language() as u8) == language { 10 } else { 0 }; // the human manager
    }
    if by_contract != 0 {
        let c = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), person, club));
        if !c.is_null() {
            let cp = person.club_job();
            if !cp.is_null() && club.nation() == cp.nation() {
                return c.squad_status() & 0xf;
            }
        }
    }
    let say = |l: u8| {
        if (person.nation().first_language() as u8) == l {
            return true;
        }
        let s = person.second_nation();
        !s.is_null() && (s.first_language() as u8) == l // the second nation
    };
    if !club.is_null() {
        let n = club.nation();
        if !n.is_null() && say(n.first_language() as u8) {
            return 10;
        }
    }
    if say(language) {
        return 10;
    }
    let base = read_usize(this + player_stats_fields::LANGUAGES);
    if base == 0 {
        return 0;
    }
    let mut key = [0u8; 8];
    key[..4].copy_from_slice(&(read_usize(person.addr()) as u32).to_le_bytes());
    key[4] = language;
    let e = exe::crt_bsearch((key.as_ptr()) as usize, base, read_usize(this + player_stats_fields::LANGUAGE_COUNT) as u32, (6) as u32, 0x7c6d40);
    if e == 0 {
        return 0;
    }
    read_u8(e + language_entry::FLUENCY)
}

/// Records a match in the statistics: by each side's category (friendly, reserves, competition type; a random draw in a
/// simulated match), adds the rating and the match to the double sums and each player who played to the category
/// records (games, goals, score, rating, minutes...), to the player's games and goals and to contract
/// `contract::CLUB_APPEARANCES`; shifts the form by half a byte.
///
/// `PlayerStats::record_match(p, game)` (the fixture and the match): null `p` (`player_stats.cpp 652`) or `game`
/// (`660`), the error box and 0.
/// Competition −2 (simulated match): the category is random(9) ≠ 0 ? 2 : 3 for both sides; otherwise each side's own
/// (match_stats_category). In each row that counts (match_lineup_row): the rating (`lineup_row::RATING`) and one match
/// into the double sums of `this` (`player_stats_fields::FLAGGED_RATING_SUM`/`player_stats_fields::FLAGGED_RATED_COUNT`
/// with the match's flag `match_stats_record::NO_STATISTICS`, otherwise
/// `player_stats_fields::RATING_SUM`/`player_stats_fields::RATED_COUNT`); into the 0x20-byte category records
/// (`get_category_record`, or created by `exe::playerstats_create_stats`): matches, appearances, goals/assists and the
/// rest of the row (`lineup_row::GOALS`..`lineup_row::RED_CARD`), goals for (the side's
/// `match_stats_record::HOME_GOALS`) and against (`match_stats_record::AWAY_GOALS` − side), win and defeat, man of the
/// match (`match_stats_record::MAN_OF_THE_MATCH_ID`), the words (`lineup_row::RATING`, `lineup_row::PASSES`,
/// `lineup_row::PASSES_COMPLETED`, `lineup_row::TACKLES_WON`, `lineup_row::DRIBBLES`, `lineup_row::SHOTS`,
/// `lineup_row::SHOTS_ON_TARGET`) and the minutes (`lineup_row::MINUTE_LEFT_PITCH`, `lineup_row::MINUTE_OFF` or the
/// match duration `match_stats_record::DURATION`; a substitute subtracts the entry time `lineup_row::ENTRY_MINUTE`). In
/// category 2 or with the competition counting (`exe::comp_util_is_league_division`): +1 match and the goals in the
/// player's record (`player_stats_fields::PLAYER_ENTRIES`, 0x27 bytes: `player_stats_entry::CLUB_LEAGUE_GAMES`,
/// `player_stats_entry::CLUB_LEAGUE_GOALS`) and, without a loan (`exe::contract_manager_get_loan_contract`), +1 on the
/// contract's `contract::CLUB_APPEARANCES` (`contract_of_staff`). Finally the form
/// (`player_stats_entry::RECENT_RATINGS`..`player_stats_entry::LAST_RATING`) shifts by half a byte and receives the
/// rating. Returns 1.
/// Original: `PlayerStats::record_match` (0x7c0d70, player_stats.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn player_stats_record_match(this: usize, p: usize, game: usize) -> u32 {
    if p == 0 || game == 0 {
        show_error_at(0xa78310, if p == 0 { 0x28c } else { 0x294 });
        return 0;
    }
    let simulated = read_usize(p) as i32 == -2;
    let mut cat: u8 = 0;
    if simulated {
        cat = if exe::utils_random(9) != 0 { 2 } else { 3 };
    }
    let mut contou = false;
    for side in 0..2usize {
        if !simulated {
            let mut error = false;
            cat = match_stats_category(Fixture(p), side as i32, true, &mut error);
        }
        let gf = game + match_stats_record::SIDE_SIZE * side + match_stats_record::HOME_GOALS;
        let gc = game + match_stats_record::AWAY_GOALS - match_record::SIDE_SIZE * side;
        for k in 0..20usize {
            let Some((e, person, dados)) = match_lineup_row(game, side, k) else { continue };
            let rating = read_u8(e + lineup_row::RATING);
            if read_u8(game + match_stats_record::NO_STATISTICS) != 0 {
                add_f64_at(this + player_stats_fields::FLAGGED_RATING_SUM, rating as i32 as f64);
                add_f64_at(this + player_stats_fields::FLAGGED_RATED_COUNT, 1.0);
            } else {
                add_f64_at(this + player_stats_fields::RATING_SUM, rating as i32 as f64);
                add_f64_at(this + player_stats_fields::RATED_COUNT, 1.0);
            }
            if !contou {
                contou = true;
                covered!("cpx_12 match recorded");
            }
            for c in stats_categories_for(cat).into_iter().flatten() {
                let mut r = player_category_record(this, dados, c);
                if r == 0 {
                    r = exe::playerstats_create_stats(this, dados, c as u32);
                }
                add_u8_at(r, 1); // cpx12: the match
                if k > 10 {
                    add_u8_at(r + player_category_stats::SUB_APPEARANCES, 1);
                }
                add_u8_at(r + player_category_stats::GOALS, read_u8(e + lineup_row::GOALS));
                add_u8_at(r + 3, read_u8(e + lineup_row::GOALS_CONCEDED));
                add_u8_at(r + 4, read_u8(e + lineup_row::PENALTIES_TAKEN));
                add_u8_at(r + 5, read_u8(e + lineup_row::PENALTIES_SCORED));
                add_u8_at(r + 6, read_u8(e + lineup_row::ASSISTS));
                let (f, a) = (read_u8(gf), read_u8(gc));
                add_u8_at(r + player_category_stats::TEAM_GOALS_FOR, f);
                add_u8_at(r + player_category_stats::TEAM_GOALS_AGAINST, a);
                if f > a {
                    add_u8_at(r + player_category_stats::WINS, 1);
                }
                if f < a {
                    add_u8_at(r + player_category_stats::DEFEATS, 1);
                }
                add_u8_at(r + player_category_stats::YELLOW_CARDS, read_u8(e + lineup_row::YELLOW_CARDS));
                add_u8_at(r + player_category_stats::RED_CARDS, read_u8(e + lineup_row::RED_CARD));
                if read_usize(e + lineup_row::PLAYER_ID) == read_usize(game + match_stats_record::MAN_OF_THE_MATCH_ID) {
                    add_u8_at(r + player_category_stats::MAN_OF_THE_MATCH, 1);
                }
                add_u16_at(r + player_category_stats::RATING_TOTAL, rating as u16); // cpx12: a nota
                add_u16_at(r + player_category_stats::PASSES, read_u8(e + lineup_row::PASSES) as u16);
                add_u16_at(r + player_category_stats::PASSES_COMPLETED, read_u8(e + lineup_row::PASSES_COMPLETED) as u16);
                add_u16_at(r + player_category_stats::TACKLES_WON, read_u8(e + lineup_row::TACKLES_WON) as u16);
                add_u16_at(r + player_category_stats::DRIBBLES, read_u8(e + lineup_row::DRIBBLES) as u16);
                add_u16_at(r + player_category_stats::SHOTS, read_u8(e + lineup_row::SHOTS) as u16);
                add_u16_at(r + player_category_stats::SHOTS_ON_TARGET, read_u8(e + lineup_row::SHOTS_ON_TARGET) as u16);
                let left = |e: usize| {
                    let (s34, s30) = (read_u8(e + lineup_row::MINUTE_LEFT_PITCH) as i8, read_u8(e + lineup_row::MINUTE_OFF) as i8);
                    if s34 > -1 {
                        s34 as i32
                    } else if s30 > -1 {
                        s30 as i32
                    } else {
                        read_i16(game + match_stats_record::DURATION) as i32
                    }
                };
                let min = r + player_category_stats::MINUTES;
                if k < 11 {
                    write_i32(min, (read_usize(min) as i32).wrapping_add(left(e)));
                } else if read_u8(e + lineup_row::ENTRY_MINUTE) != 0xff {
                    let v = left(e).wrapping_sub(read_u8(e + lineup_row::ENTRY_MINUTE) as i8 as i32);
                    write_i32(min, (read_usize(min) as i32).wrapping_add(v));
                }
            }
            let reg = read_usize(this + player_stats_fields::PLAYER_ENTRIES).wrapping_add(read_usize(e + lineup_row::PLAYER_ID).wrapping_mul(0x27));
            if cat == 2 || (read_usize(p) as i32 > -1 && exe::comp_util_is_league_division(read_usize(p) as i32) != 0) {
                add_u16_at(reg + player_stats_entry::CLUB_LEAGUE_GAMES, 1);
                add_u16_at(reg + player_stats_entry::CLUB_LEAGUE_GOALS, read_u8(e + lineup_row::GOALS) as u16);
                if exe::contract_manager_get_loan_contract(read_usize(G_CONTRACT_MANAGER), person) == 0 && contract_of_staff(person) != Contract(0) {
                    add_u16_at((contract_of_staff(person)).addr() + contract::CLUB_APPEARANCES, 1);
                }
            }
            let (f24, f25, f26) = (read_u8(reg + player_stats_entry::RECENT_RATINGS), read_u8(reg + player_stats_entry::RECENT_RATINGS + 1), read_u8(reg + player_stats_entry::LAST_RATING));
            write_u8(reg + player_stats_entry::RECENT_RATINGS, (f25 << 4) | (f24 >> 4));
            write_u8(reg + player_stats_entry::RECENT_RATINGS + 1, (f26 << 4) | (f25 >> 4));
            write_u8(reg + player_stats_entry::LAST_RATING, ((rating ^ f26) & 0xf) ^ f26);
        }
    }
    1
}

/// For the nation's clubs (up to the first national team), archives (`exe::playerstats_archive_player_stats`) the
/// statistics of every squad player not on loan elsewhere; 1 (0 and the "Error" box without a nation).
///
/// `PlayerStats::end_season_for_key_nation(nation)`: without a nation, the "Error" box at line 0x396 and 0. Walks the
/// clubs of `G_CLUB_COUNT` up to the first national team (`injury_is_national_team`: it stops there); a club of the
/// nation (`exe::key_nation_index_of_club`, 72-byte record at 0xb63d60): each player (`.player()`, id below
/// `G_STAFF_COUNT`) of the 50 slots (`.squad()`) without a loan (`exe::contract_manager_get_loan_contract` on
/// `G_CONTRACT_MANAGER`) or on loan to the club itself (`.club_job()`) has his statistics archived
/// (`exe::playerstats_archive_player_stats` with −1, 0, 0, −1, 0). Returns 1.
/// Original: `PlayerStats::end_season_for_key_nation` (0x7c1350, player_stats.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn end_season_for_key_nation(this: usize, nation: usize) -> u32 {
    if nation == 0 {
        show_error_at(0xa78310, 0x396);
        return 0;
    }
    let mut i = 0i32;
    while i < read_i32(G_CLUB_COUNT) {
        let club = Club((injury_club_by_index(i)).addr());
        if injury_is_national_team(club) {
            break; // the first national team ends it
        }
        let k = (exe::key_nation_index_of_club(club) as i8) as isize; // only al
        if (0xb63d60usize).wrapping_add((k * 72) as usize) == nation {
            for s in 0..50usize {
                let p = Staff(club.squad(s));
                if p.is_null() || p.player().is_null() || read_i32(p.addr()) >= read_i32(G_STAFF_COUNT) {
                    continue;
                }
                if exe::contract_manager_get_loan_contract(read_usize(G_CONTRACT_MANAGER), p) == 0 || p.club_job() == club {
                    covered!("cpp_10 archive");
                    exe::playerstats_archive_player_stats(this, p, -1, 0, 0, -1, 0);
                }
            }
        }
        i += 1;
    }
    1
}

/// Removes a language from the player's language table (binary search) and shifts the later entries down.
///
/// Removes language `language` of player `sheet` from the language table (`[stats + player_stats_fields::LANGUAGES]`,
/// `[stats + player_stats_fields::LANGUAGE_COUNT]` entries of 6 bytes: id, language, fluency), found by binary search
/// (`exe::crt_bsearch` with `player_stats_compare_language_entries`): the following entries move down one place, the
/// last one becomes id −1 and language 0, and the count drops. Without a table or without the entry: nothing.
/// Original: `PlayerStats::remove_language` (0x7c6bf0, player_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn remove_language(stats: usize, sheet: usize, language: i8) {
    let table = read_usize(stats + player_stats_fields::LANGUAGES);
    if table == 0 {
        return;
    }
    // simplification: byte 5 of the key holds stack garbage in the original; the comparer 0x7c6d40 only reads id and language
    let mut key = [0u8; 6];
    key[..4].copy_from_slice(&read_u32(sheet).to_le_bytes());
    key[4] = language as u8;
    let count = (stats + player_stats_fields::LANGUAGE_COUNT) as *mut i32;
    let found = exe::crt_bsearch(key.as_ptr() as usize, table, *count as u32, 6, 0x7c6d40);
    if found == 0 {
        return;
    }
    let mut i = (found.wrapping_sub(table) as u32 / 6) as i32;
    while i < *count - 1 {
        let (para, de) = (table + 6 * i as usize, table + 6 * (i + 1) as usize);
        write_u32(para, read_u32(de));
        write_u16(para + language_entry::LANGUAGE, read_u16(de + language_entry::LANGUAGE));
        i += 1;
    }
    let last = (table as isize + *count as isize * 6) as usize;
    write_u32(last - 6, u32::MAX);
    write_u8(last - 2, 0);
    *count -= 1;
}

/// Returns the player's league appearances (field 1) or league goals (field 2) at the club, as a float.
///
/// The player's league statistic at the club, as a float (fild): field 1 the matches (word +0x20) and field 2 the goals
/// (word +0x22) of the 39-byte record at `[stats + player_stats_fields::PLAYER_ENTRIES]` + id × 39. Null player
/// (`player_stats.cpp 3311`) or any other field (`3335`): the error box and 0.0.
/// Original: `PlayerStats::get_club_league_stat` (0x7c47b0, player_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn get_club_league_stat(stats: usize, player: usize, field: i8) -> f32 {
    if player == 0 || !(1..=2).contains(&field) {
        show_error_at(0xa78310, if player == 0 { 0xcef } else { 0xd07 });
        return read_f32(rdata::F32_0);
    }
    let record = (read_usize(stats + player_stats_fields::PLAYER_ENTRIES) as isize + read_i32(player) as isize * 39) as usize;
    let offset = if field == 1 { 0x20 } else { 0x22 };
    read_i16(record + offset) as f32
}

/// Returns the player's last match rating (6.5 with none).
///
/// The last match rating of player `*id` (the low 4 bits of byte `player_stats_entry::LAST_RATING` of the 39-byte
/// record at `[stats + player_stats_fields::PLAYER_ENTRIES]`, the statistics); with no rating, 6.5 (`rdata::F32_6_5`).
/// Null player: the error box (`player_stats.cpp 1213`) and 0.0. Returns in st0.
/// Original: `PlayerStats::get_last_match_rating` (0x7c1a60, player_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn get_last_match_rating(stats: usize, id: *const i32) -> f32 {
    if id.is_null() {
        show_error_at(0xa78310, 0x4bd);
        return read_f32(rdata::F32_0);
    }
    let record = (read_usize(stats + player_stats_fields::PLAYER_ENTRIES) as isize + *id as isize * 39) as usize;
    let rating = read_u8(record + player_stats_entry::LAST_RATING) & 0xf;
    if rating != 0 { rating as f32 } else { read_f32(rdata::F32_6_5) }
}

/// Sums the goals of the player's seasons for the club in the career table (`build_career_history`), in 16 bits.
///
/// The original receives the PlayerStats in ecx and does not read it. `player_stats_get_goals_for_club(person, club)`
/// (called from MATCH_PLAYER::setup `exe::match_player_setup`, which writes it into +0x3d of the match player): null
/// person, the "Error" box (line 0xb04) and 0; null club, the one at line 0xb0c and 0; id from `G_STAFF_COUNT` on, 0;
/// without the player record (`.player()`), the one at line 0xb1e and 0. Otherwise the career table
/// (`exe::playerstats_build_career_history` of `G_PLAYER_STATS`: 0x2b-byte entries, six per season and club) and the
/// sum, in 16 bits, of byte +0xdf of the groups whose club (+0xd9, signed, non-negative) is the id of `club`; the table
/// is freed (`exe::crt_free`, also when null). Hot (every player of every match): no counter.
/// Original: `player_stats_get_goals_for_club` (0x7c3bb0, player_stats.cpp, stdcall, ret 8).
pub(crate) unsafe extern "stdcall" fn player_stats_get_goals_for_club(person: usize, club: usize) -> u16 {
    let person = Staff(person);
    if person.is_null() {
        show_error_at(0xa78310, 0xb04);
        return 0;
    }
    if club == 0 {
        show_error_at(0xa78310, 0xb0c);
        return 0;
    }
    if read_i32(person.addr()) >= read_i32(G_STAFF_COUNT) {
        return 0;
    }
    if person.player().is_null() {
        show_error_at(0xa78310, 0xb1e);
        return 0;
    }
    let mut n = 0i32;
    let t = exe::playerstats_build_career_history(read_usize(G_PLAYER_STATS), person, &mut n);
    let mut s = 0u16;
    if t != 0 {
        let mut i = 0i32;
        while i < n {
            let g = t + 0xd9 + (i / 6) as usize * 0x102;
            let v = read_i32(g);
            if v >= 0 && v == read_i32(club) { // cps10: only the club groups
                s = s.wrapping_add(read_u8(g + 6) as u16);
            }
            i += 6;
        }
    }
    exe::crt_free(t);
    s // cps10: the goals for the club
}

/// Returns the weight of language `code` for the person by his two nationalities (500/1000/300/100).
///
/// The weight of language `code` for person `p` by his nation (`.nation()`) and second nation (`.second_nation()`): in
/// the four special cases (`KEY_NATION_SWEDEN` with languages 0x16/0x20, `KEY_NATION_NORWAY` with 0x1e/0x20,
/// `KEY_NATION_DENMARK` with 0x16/0x1e, `KEY_NATION_BELGIUM` with 7) and in the nation's languages
/// `.second_language()`/`.third_language()`: 500/1000/500/300 by the first nation, 300/500/300/100 by the second; no
/// nation, 0. The nation's first language (`nation::FIRST_LANGUAGE`) is not tested here. The caller at `0x7c0120` runs
/// it for each language code and turns the weight into a fluency. Returns only `ax`.
/// Original: `competition_weight` (0x7c6930, player_stats.cpp, stdcall).
pub(crate) unsafe extern "stdcall" fn competition_weight(p: usize, code: i8) -> u16 {
    let p = Staff(p);
    let k = |a: usize| read_i32(a);
    // as in the original: the first constant equal to the id decides (without the right code, goes to the codes)
    let special = |id: i32| -> u8 {
        if id == k(KEY_NATION_SWEDEN) {
            (code == 0x16 || code == 0x20) as u8
        } else if id == k(KEY_NATION_NORWAY) {
            (code == 0x1e || code == 0x20) as u8
        } else if id == k(KEY_NATION_DENMARK) {
            (code == 0x16 || code == 0x1e) as u8
        } else if id == k(KEY_NATION_BELGIUM) && code == 7 {
            2
        } else {
            0
        }
    };
    let c1 = p.nation();
    if c1.is_null() {
        return 0;
    }
    match special(k(c1.addr())) {
        1 => return 500,
        2 => return 1000,
        _ => {}
    }
    if c1.second_language() == code {
        return 500;
    }
    if c1.third_language() == code {
        return 300;
    }
    let c2 = p.second_nation();
    if c2.is_null() {
        return 0;
    }
    match special(k(c2.addr())) {
        1 => return 300,
        2 => return 500,
        _ => {}
    }
    if c2.second_language() == code {
        return 300;
    }
    if c2.third_language() == code { 100 } else { 0 }
}

/// Builds the player statistics of a new game, or loads them from the saved game.
///
/// `PlayerStats::PlayerStats(path)`, the subsystem exe::playerstats_load_stats(`setup.rs`, LoadStep 0x11): the CD check
/// (`player_stats_check_cd`); the history file (operator new of 8 bytes, FILE_LLIST 0x58e280 on "CM3_TEMP\player stats
/// history.tmp" with 0x2b-byte nodes, into `player_stats_fields::HISTORY_FILE`; failing: the fatal error box of line
/// 0x5e). With `path`, the statistics come from the saved game (0x7c48b0); when it answers, nothing else. Otherwise:
/// the storage (`player_stats_init_storage`), the languages every person starts with
/// (`player_stats_initial_languages`) and the real player histories (`player_stats_real_histories`). Returns `this`.
/// Original: `PlayerStats::PlayerStats` (0x7bfd50, player_stats.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn construct_player_stats(this: usize, path: usize) -> usize {
    let mut drives = [0u8; 0xc8];
    player_stats_check_cd(&mut drives);
    let file = exe::crt_operator_new(8);
    let file = if file != 0 {
        exe::new_file_llist(file, exe::utils_build_file_path(0x987da0, 0xa78340), 0x2b)
    } else {
        0
    };
    write_usize(this + player_stats_fields::HISTORY_FILE, file);
    if file == 0 {
        show_player_stats_error(0x5e);
        fatal_exit();
    }
    if path != 0 {
        if exe::playerstats_load_stats(this, path) != 0 {
            return this;
        }
    }
    player_stats_init_storage(this);
    let threshold = player_stats_initial_languages(this);
    player_stats_real_histories(this, read_usize(G_STAFF_HISTORY_TABLE), threshold, &drives, false);
    this
}

/// Comparer of `construct_player_stats` (comparison mode: see the header of motor.rs).
///
/// With a saved game only the original runs. In a new game the copy makes the plan first in a scratch object, with
/// the drive list of the moment and a copy of the history table (`plan`: no CD loop, no history file, no lists, no
/// career records, no boxes, the table not freed); then the original builds the real object (it sorts and frees the
/// game's table). Compared: the return, the capacities and counts, the four rating doubles, every per-player entry but
/// the two history positions, and the whole language table. The plan's arrays are freed.
pub(crate) unsafe extern "thiscall" fn compare_construct_player_stats(this: usize, path: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_CONSTRUCT_PLAYER_STATS);
    if path != 0 {
        return o(this, path);
    }
    let drive_strings: unsafe extern "system" fn(u32, *mut u8) -> u32 = core::mem::transmute(read_usize(0x9670f8));
    let mut drives = [0u8; 0xc8];
    drive_strings(0xc8, drives.as_mut_ptr());
    let mut plan = [0u8; 0x48];
    let po = plan.as_mut_ptr() as usize;
    let table = read_usize(G_STAFF_HISTORY_TABLE);
    let mut copy: Vec<u8> = Vec::new();
    if table != 0 {
        let n = (read_i32(G_STAFF_HISTORY_COUNT).max(0) as usize) * 0x11;
        copy.extend_from_slice(core::slice::from_raw_parts(table as *const u8, n));
    }
    player_stats_init_storage(po);
    let threshold = player_stats_initial_languages(po);
    player_stats_real_histories(po, copy.as_mut_ptr() as usize, threshold, &drives, true);
    let r = o(this, path);
    let mut wrong: Vec<String> = Vec::new();
    for off in [0x8usize, 0xc, 0x34, 0x38, 0x40, 0x44] {
        if read_u32(this + off) != read_u32(po + off) {
            wrong.push(format!("+{:#x} {} x {}", off, read_u32(this + off), read_u32(po + off)));
        }
    }
    for off in (0x10usize..0x30).step_by(8) {
        if read_u64(this + off) != read_u64(po + off) {
            wrong.push(format!("double +{:#x}", off));
        }
    }
    if read_u32(this + player_stats_save_consts::ENTRY_COUNT) == read_u32(po + player_stats_save_consts::ENTRY_COUNT) {
        let (eo, ep) = (read_usize(this + player_stats_fields::PLAYER_ENTRIES), read_usize(po + player_stats_fields::PLAYER_ENTRIES));
        for k in 0..read_i32(po + player_stats_save_consts::ENTRY_COUNT).max(0) as usize {
            let (a, b) = (eo + k * 0x27, ep + k * 0x27);
            let same = (0..0x18).chain(0x20..0x27).all(|j| read_u8(a + j) == read_u8(b + j));
            if !same && wrong.len() < 8 {
                wrong.push(format!("entry {} games {}/{} goals {}/{}", k, read_u16(a + player_stats_entry::CLUB_LEAGUE_GAMES), read_u16(b + player_stats_entry::CLUB_LEAGUE_GAMES), read_u16(a + player_stats_entry::CLUB_LEAGUE_GOALS), read_u16(b + player_stats_entry::CLUB_LEAGUE_GOALS)));
            }
        }
    }
    if read_u32(this + player_stats_fields::LANGUAGE_COUNT) == read_u32(po + player_stats_fields::LANGUAGE_COUNT) {
        let n = read_u32(po + player_stats_fields::LANGUAGE_COUNT) as usize * 6;
        let (lo, lp) = (read_usize(this + player_stats_fields::LANGUAGES), read_usize(po + player_stats_fields::LANGUAGES));
        if let Some(k) = (0..n).find(|&j| read_u8(lo + j) != read_u8(lp + j)) {
            wrong.push(format!("language record {} (person {}, language {}, fluency {} x {})", k / 6, read_u32(lo + k / 6 * 6), read_u8(lo + k / 6 * 6 + 4), read_u8(lo + k / 6 * 6 + 5), read_u8(lp + k / 6 * 6 + 5)));
        }
    }
    for off in [player_stats_fields::CATEGORY_RECORDS, player_stats_fields::PLAYER_ENTRIES, player_stats_fields::LANGUAGES] {
        if read_usize(po + off) != 0 {
            exe::crt_free(read_usize(po + off));
        }
    }
    SCOREBOARD.record(r == this && wrong.is_empty(), || format!("construct_player_stats({:#x}) {:?}", this, wrong));
    r
}

/// The CD check of the player statistics: among the drives (GetLogicalDriveStringsA, 200 bytes into `drives`) the first
/// CD drive (GetDriveTypeA 5) holding "cm0102.exe" (`exe::file_find_first` 0, then closed, `exe::file_find_close`);
/// none: the "Insert CD" box (langlib_sprintf of 0x987df4 and 0x987dc4, the box with 1) and again, forever. The buffer
/// keeps what the last GetLogicalDriveStringsA wrote: the original reuses those stack bytes as the language counters
/// of the history pass (`PlayerStatsHistoryPass::days`). Corrected (Lucas, 15/12/2026): the Rust version never asks for
/// the CD, so every copy takes the path of the portable copy (cm0102-1080), where the drive type's `jne` is a `nop` and
/// the found test a `xor`: the first drive counts and is "found". (Addresses: 0x7bfdc4, 0x7bfe06.)
/// Original: part of `PlayerStats::PlayerStats` (0x7bfd50, player_stats.cpp).
pub(crate) unsafe fn player_stats_check_cd(drives: &mut [u8; 0xc8]) {
    let drive_strings: unsafe extern "system" fn(u32, *mut u8) -> u32 = core::mem::transmute(read_usize(0x9670f8));
    let drive_type: unsafe extern "system" fn(usize) -> u32 = core::mem::transmute(read_usize(0x967100));
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let text: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    // correction decided by Lucas on 15/12/2026: the Rust version never asks for the CD; every copy takes the portable path
    // (cm0102-1080: the drive type's jump at 0x7bfdc4 is a nop, the found test at 0x7bfe06 a xor)
    let (any_drive, always_found) = (true, true);
    loop {
        if drive_strings(0xc8, drives.as_mut_ptr()) != 0 && drives[0] != 0 {
            let mut i = 0usize;
            loop {
                let root = drives.as_ptr() as usize + i;
                if drive_type(root) == 5 || any_drive {
                    let mut name = [0u8; 0x104];
                    let mut found = [0u8; 0x140];
                    let nm = name.as_mut_ptr() as usize;
                    format(nm, 0x987e00, root, 0x63u32, 0x6du32, 0x30u32, 0x31u32, 0x30u32, 0x32u32, 0x2eu32, 0x65u32, 0x78u32, 0x65u32);
                    let f = found.as_mut_ptr() as usize;
                    if exe::file_find_first(nm, f, 0) == 0 || always_found {
                        return;
                    }
                    exe::file_find_close(f);
                }
                // simplification: the original walks with an i8 (steps of 4): it would only pass 127 with more than 32
                // drives, impossible
                i += 4;
                if i >= 0xc8 || drives[i] == 0 {
                    break;
                }
            }
        }
        let mut title = [0u8; 0x100];
        let mut msg = [0u8; 0x100];
        text(title.as_mut_ptr() as usize, 0x987df4); // "Insert CD"
        text(msg.as_mut_ptr() as usize, 0x987dc4); // "Please insert the CM01/02 CD and click on OK"
        exe::gui_show_message_box(title.as_ptr() as usize, msg.as_ptr() as usize, 1);
    }
}

/// The storage of a new game: the category records (100 of 0x20 bytes, malloc 0xc80), the per-player entries
/// (`G_PLAYER_DATA_COUNT` of 0x27 bytes: the eight dwords −1, the league games and goals and the ratings 0), the rating
/// averages (680.0 over 100.0 twice) and the empty language table. Out of memory: the fatal error box (lines 0x79, 0x85).
pub(crate) unsafe fn player_stats_init_storage(this: usize) {
    write_u32(this + player_stats_fields::CATEGORY_CAPACITY, 0x64);
    write_u32(this + player_stats_fields::CATEGORY_COUNT, 0);
    write_u32(this + player_stats_fields::FREE_CATEGORY_COUNT, 0);
    let c = exe::crt_malloc(0xc80);
    write_usize(this + player_stats_fields::CATEGORY_RECORDS, c);
    if c == 0 {
        show_player_stats_error(0x79);
        fatal_exit();
    }
    let n = read_i32(G_PLAYER_DATA_COUNT);
    write_i32(this + player_stats_save_consts::ENTRY_COUNT, n); // the number of per-player entries
    let e = exe::crt_malloc((n as u32).wrapping_mul(0x27));
    write_usize(this + player_stats_fields::PLAYER_ENTRIES, e);
    if e == 0 {
        show_player_stats_error(0x85);
        fatal_exit();
    }
    write_f64(this + player_stats_fields::RATING_SUM, 680.0);
    write_f64(this + player_stats_fields::RATED_COUNT, 100.0);
    write_f64(this + player_stats_fields::FLAGGED_RATING_SUM, 680.0);
    write_f64(this + player_stats_fields::FLAGGED_RATED_COUNT, 100.0);
    for k in 0..n.max(0) as usize {
        let r = e + k * 0x27;
        for j in 0..8 {
            write_u32(r + 4 * j, 0xffff_ffff);
        }
        write_u16(r + player_stats_entry::CLUB_LEAGUE_GAMES, 0);
        write_u16(r + player_stats_entry::CLUB_LEAGUE_GOALS, 0);
        write_u8(r + player_stats_entry::LAST_RATING, 0);
        write_u8(r + player_stats_entry::RECENT_RATINGS + 1, 0);
        write_u8(r + player_stats_entry::RECENT_RATINGS, 0);
    }
    write_u32(this + player_stats_fields::LANGUAGES, 0);
    write_u32(this + player_stats_fields::LANGUAGE_CAPACITY, 0);
    write_u32(this + player_stats_fields::LANGUAGE_COUNT, 0);
}

/// The languages every person starts with, and the last threshold computed (the original keeps it in a local the
/// history pass reads before setting it).
///
/// For each person: languages 1..64 by the weight of his two nations (`exe::player_stats_get_native_language_points`):
/// a weight that is not 0 and reaches the threshold (`player_stats_language_threshold`) adds the language with
/// `player_stats_fluency_over` (unsorted). A non-player (no `.player()`, with `.non_player()`) at a club whose nation is
/// not his own: the years at the club (low byte of the game's start year, `G_GAME_START_DATE_YEAR`, minus the low byte of
/// `.date_joined_club_year()`; negative or 0: nothing; at most 10) × adaptability × 0.05 (truncated) in the club nation's
/// first language (`player_stats_raise_language`). In the end the table is sorted (qsort with 0x7c6d40).
pub(crate) unsafe fn player_stats_initial_languages(this: usize) -> u16 {
    let mut threshold = 0u16;
    for i in 0..read_i32(G_STAFF_COUNT).max(0) as isize {
        let p = staff_at(i);
        threshold = player_stats_language_threshold(p);
        for k in 1..=0x40u8 {
            let w = exe::player_stats_get_native_language_points(p, k as i8) as u16;
            if w != 0 && (w as i16) >= (threshold as i16) {
                covered!("gra_27 native language");
                exe::playerstats_add_language(this, p, k as u32, player_stats_fluency_over(w, threshold), 0);
            }
        }
        if !p.player().is_null() || p.non_player().is_null() {
            continue;
        }
        let club = p.club_job();
        if club.is_null() {
            continue;
        }
        let nation = club.nation();
        if nation.is_null() || nation == p.nation() {
            continue;
        }
        let years = read_u8(G_GAME_START_DATE_YEAR).wrapping_sub(p.date_joined_club_year() as u8) as i8;
        if years < 0 {
            continue;
        }
        let years = if years > 10 { 10 } else { years }; // gra_27 the years abroad
        if years == 0 {
            continue;
        }
        covered!("gra_27 language of the club abroad");
        let fluency = ftol((years as i32 * p.adaptability() as i32) as f64 * read_f64(rdata::F64_0_05)) as u8;
        player_stats_raise_language(this, p, nation.first_language() as u8, fluency);
    }
    exe::crt_qsort(read_usize(this + player_stats_fields::LANGUAGES), read_u32(this + player_stats_fields::LANGUAGE_COUNT), 6, 0x7c6d40);
    threshold
}

/// The real player histories of a new game (staff_history.dat, `G_STAFF_HISTORY_TABLE`, `G_STAFF_HISTORY_COUNT` records
/// of 17 bytes), turned into career lists, games and goals at the current club, club career records and languages.
///
/// Only without "norealplhist" on the command line, with byte 0xb74348 clear and byte 0x9b5981 set; without the table:
/// the error box (line 0xef) and nothing else. (1) Sorted by club and person (qsort with 0x7c6d90); goals without games
/// become 0; each run of records of the same person at the same club (with a player sheet and a club) sums games and
/// goals and goes to the club's career records (0x448cb0 on `G_CLUB_RECORDS`, only the words are read); with
/// "checkgks" on the command line a goalkeeper with 6 goals or more in a record is the error box (line 0x139). (2)
/// Sorted by person and year (qsort with 0x7c6de0); a record of the same person and year as the next one, at another
/// club, when the record after that has the first club again (and the same person, another year) swaps with the next
/// one. (3) The pass of `player_stats_history_record` over every record, then the last list is written. (4) The table
/// is freed (0x527ee0). `table` is the table to work on (the game's, or the comparer's copy in `plan`, which skips the
/// progress bar, the career records, the boxes, the lists and the freeing).
pub(crate) unsafe fn player_stats_real_histories(this: usize, table: usize, threshold: u16, drives: &[u8; 0xc8], plan: bool) {
    if exe::crt_strstr(0xae2c98, 0xa78300) != 0 || read_u8(0xb74348) != 0 || read_u8(0x9b5981) == 0 {
        return;
    }
    if read_usize(G_STAFF_HISTORY_TABLE) == 0 {
        if !plan {
            show_player_stats_error(0xef);
        }
        return;
    }
    let mut label = [0u8; 0x100];
    if !plan {
        let text: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
        text(label.as_mut_ptr() as usize, 0x9b5084); // "Player histories"
    }
    let count = || read_i32(G_STAFF_HISTORY_COUNT);
    let rec = |i: i32| table.wrapping_add((i as usize).wrapping_mul(0x11));
    exe::crt_qsort(table, count() as u32, 0x11, 0x7c6d90);
    let (mut person, mut club, mut games, mut goals) = (0usize, 0usize, 0u16, 0u16);
    let mut i = 0;
    while i <= count() - 1 {
        if !plan {
            player_stats_history_progress(i, i + 1, count().wrapping_mul(2), &label);
        }
        let r = rec(i);
        if read_u8(r + staff_history::GOALS) != 0 && read_u8(r + staff_history::APPEARANCES) == 0 {
            write_u8(r + staff_history::GOALS, 0);
        }
        let p = read_usize(r + staff_history::STAFF_ID);
        if p != 0 && !Staff(p).player().is_null() && read_usize(r + staff_history::CLUB) != 0 {
            let c = read_usize(r + staff_history::CLUB);
            if p != person || c != club {
                if person != 0 && club != 0 && !plan {
                    covered!("gra_27 career records of a club");
                    exe::club_records_update_career_records(read_usize(G_CLUB_RECORDS), person, club, games as u32, goals as u32);
                }
                club = c;
                person = p;
                games = 0;
                goals = 0;
            }
            if !plan && exe::crt_strstr(0xae2c98, 0xa782f4) != 0 {
                let sheet = Staff(p).player();
                if !sheet.is_null() && exe::formation_get_position_mask(sheet) == 1 && read_u8(r + staff_history::GOALS) >= 6 {
                    player_stats_goalkeeper_goals_box(p);
                }
            }
            games = games.wrapping_add(read_u8(r + staff_history::APPEARANCES) as u16);
            goals = goals.wrapping_add(read_u8(r + staff_history::GOALS) as u16);
        }
        i += 1;
    }
    if person != 0 && club != 0 && !plan {
        exe::club_records_update_career_records(read_usize(G_CLUB_RECORDS), person, club, games as u32, goals as u32);
    }
    exe::crt_qsort(table, count() as u32, 0x11, 0x7c6de0);
    let mut j = 1;
    while count() - 2 > 1 && j < count() - 2 {
        let (a, b, c) = (rec(j - 1), rec(j), rec(j + 1));
        let pa = read_u32(a + staff_history::STAFF_ID);
        let ya = read_u16(a + staff_history::YEAR);
        let ca = read_u32(a + staff_history::CLUB);
        if pa == read_u32(b + staff_history::STAFF_ID)
            && ya != read_u16(c + staff_history::YEAR)
            && ya == read_u16(b + staff_history::YEAR)
            && ca != read_u32(b + staff_history::CLUB)
            && ca == read_u32(c + staff_history::CLUB)
            && pa == read_u32(c + staff_history::STAFF_ID)
        {
            covered!("gra_27 season order swapped");
            let mut t = [0u8; 0x11];
            core::ptr::copy_nonoverlapping(a as *const u8, t.as_mut_ptr(), 0x11);
            core::ptr::copy_nonoverlapping(b as *const u8, a as *mut u8, 0x11);
            core::ptr::copy_nonoverlapping(t.as_ptr(), b as *mut u8, 0x11);
        }
        j += 1;
    }
    let mut s = PlayerStatsHistoryPass { previous: 0, list: 0, nodes: [0, 0], last_year: 0, entry: 0, threshold, days: [0; 0x41] };
    for k in 1..0x41usize {
        s.days[k] = u16::from_le_bytes([drives[2 * k - 2], drives[2 * k - 1]]);
    }
    let mut i = 0;
    while i < count() {
        if !plan {
            player_stats_history_progress(i, count() + i + 1, count().wrapping_mul(2), &label);
        }
        player_stats_history_record(this, rec(i), &mut s, plan);
        i += 1;
    }
    if s.list != 0 && !plan {
        player_stats_flush_history(this, &mut s);
    }
    if !plan {
        exe::database_free_staff_history_table();
    }
}

/// The fluency a language weight or a days counter gives over the person's threshold: (w − threshold) / 50, at most 10
/// (16-bit values, signed).
pub(crate) fn player_stats_fluency_over(w: u16, threshold: u16) -> u32 {
    let v = (w as i16 as i32 - threshold as i16 as i32) / 50; // gra_27 the fluency divisor
    if v > 10 { 10 } else { v as u8 as u32 }
}

/// The person's language threshold: (20 − adaptability) × 10, in 16 bits.
pub(crate) unsafe fn player_stats_language_threshold(p: Staff) -> u16 {
    (20i16.wrapping_sub(p.adaptability() as i16)).wrapping_mul(10) as u16
}

/// Adds `fluency` to the person's language: with a language table, the record found by bsearch gains it (at most 10,
/// signed); without the table or the record, a new record with `sort` 1 (`exe::playerstats_add_language`).
pub(crate) unsafe fn player_stats_raise_language(this: usize, p: Staff, language: u8, fluency: u8) {
    if read_usize(this + player_stats_fields::LANGUAGES) != 0 {
        let r = find_language_record(this, p.addr(), language);
        if r != 0 {
            let f = read_u8(r + language_entry::FLUENCY).wrapping_add(fluency);
            write_u8(r + language_entry::FLUENCY, f);
            if (f as i8) > 10 {
                write_u8(r + language_entry::FLUENCY, 10);
            }
            return;
        }
    }
    exe::playerstats_add_language(this, p, language as u32, fluency as u32, 1);
}

/// Writes the finished career list of the player to the history file (FILE_LLIST 0x58e9b0 on
/// `player_stats_fields::HISTORY_FILE`, the positions in the entry's `player_stats_entry::HISTORY_START` /
/// `player_stats_entry::HISTORY_LAST`) and destroys it.
pub(crate) unsafe fn player_stats_flush_history(this: usize, s: &mut PlayerStatsHistoryPass) {
    exe::file_llist_add_node_list(read_usize(this + player_stats_fields::HISTORY_FILE), s.entry + player_stats_entry::HISTORY_START, s.entry + player_stats_entry::HISTORY_LAST, s.list);
    exe::drop_llist(s.list);
    exe::crt_operator_delete(s.list);
}

/// One record of the history pass (17 bytes of staff_history.dat, already sorted by person and year), from 1900 up to
/// the year before the game's start (`G_GAME_START_DATE_YEAR`).
///
/// No person: the list of the previous player is written (only when there was one) and the previous person is
/// forgotten (the two nodes are not: the original keeps their pointers into the freed list). A person without a player
/// sheet only becomes the previous person. A new person: the list of the previous player is written; the days abroad
/// of the previous person (`player_stats_languages_abroad`); the counters are zeroed, the threshold is the new one's
/// and the entry is his player's. Then the record: a 0x2b-byte node (year, club id or −2, games, goals, fee −1, mark
/// 0x30) whose previous pair of nodes gets the loan bit of the record (+0xe: mark & 0xf9 | 1; otherwise & 0xf8); a
/// year earlier than the previous record's is the error box (line 0x1e0); the node goes into the list twice (category
/// 6, mark 0x30, and category 2, mark 0x10; `exe::llist_add_tail`). A club whose nation is neither of the person's two
/// and whose language is 1..64 adds 2 × (3 × (games + 30) − today's year + the year) days to that language, and for
/// the person's current club at least (today's year − the year he joined) × 365 − the day he joined + today's day, ×
/// 0.7; the current club also adds the games and goals into the entry. In `plan` the list (only marked as there), the
/// nodes and the box are skipped.
pub(crate) unsafe fn player_stats_history_record(this: usize, rec: usize, s: &mut PlayerStatsHistoryPass, plan: bool) {
    let year = read_u16(rec + staff_history::YEAR);
    if (year as i16) < 0x76c || (year as i16 as i32) >= read_u16(G_GAME_START_DATE_YEAR) as i32 {
        return;
    }
    let person = read_usize(rec + staff_history::STAFF_ID);
    if person == 0 {
        if s.previous != 0 && s.list != 0 {
            if !plan {
                player_stats_flush_history(this, s);
            }
            s.list = 0;
            s.last_year = 0;
            s.previous = 0;
        }
        return;
    }
    let p = Staff(person);
    if p.player().is_null() {
        s.previous = person;
        return;
    }
    if person != s.previous {
        if s.list != 0 {
            if !plan {
                player_stats_flush_history(this, s);
            }
            s.nodes = [0, 0];
            s.list = 0;
            s.last_year = 0;
        }
        s.entry = read_usize(this + player_stats_fields::PLAYER_ENTRIES).wrapping_add((read_i32(p.player().addr()) as usize).wrapping_mul(0x27));
        if s.previous != 0 {
            player_stats_languages_abroad(this, s);
        }
        s.days = [0; 0x41];
        s.threshold = player_stats_language_threshold(p);
    }
    let games = read_u8(rec + staff_history::APPEARANCES);
    let goals = read_u8(rec + staff_history::GOALS);
    let mut node = [0u8; 0x2b];
    node[0..2].copy_from_slice(&year.to_le_bytes());
    let club = read_usize(rec + staff_history::CLUB);
    let id = if club != 0 { read_u32(club) } else { 0xffff_fffe };
    node[2..6].copy_from_slice(&id.to_le_bytes());
    node[0x14..0x16].copy_from_slice(&0xffffu16.to_le_bytes());
    node[0x2a] = 0x30;
    node[6] = games;
    node[8] = goals;
    node[0x26..0x2a].copy_from_slice(&0xffff_ffffu32.to_le_bytes());
    if !plan && s.nodes[0] != 0 && s.nodes[1] != 0 {
        for &n in &s.nodes {
            let b = read_u8(n + career_entry::KIND);
            write_u8(n + career_entry::KIND, if read_u8(rec + staff_history::ON_LOAN) != 0 { (b & 0xf9) | 1 } else { b & 0xf8 });
        }
    }
    if !plan && year < s.last_year as u16 {
        show_player_stats_error(0x1e0);
    }
    s.last_year = u32::from_le_bytes([node[0], node[1], node[2], node[3]]);
    if plan {
        s.list = 1; // the plan keeps no list, only that there is one (it decides the flushes and the forgetting)
    } else {
        if s.list == 0 {
            let l = exe::crt_operator_new(0xe);
            s.list = if l != 0 { exe::new_llist(l) } else { 0 };
        }
        node[0x2a] = (node[0x2a] & 7) | 0x30;
        s.nodes[0] = exe::llist_add_tail(s.list, node.as_ptr() as usize, 0x2b);
        node[0x2a] = (node[0x2a] & 7) | 0x10;
        s.nodes[1] = exe::llist_add_tail(s.list, node.as_ptr() as usize, 0x2b);
    }
    let own_club = p.club_job();
    if (id as i32) > -1 {
        let n = club_at(id as i32 as isize).nation();
        let second = p.second_nation();
        if !n.is_null() && n != p.nation() && (second.is_null() || n != second) {
            let language = n.first_language();
            if language > 0 && language <= 0x40 {
                covered!("gra_27 days abroad from the history");
                let slot = &mut s.days[language as usize];
                let add = (3u32.wrapping_mul(games as u32 + 0x1e)).wrapping_sub(read_u16(G_CURRENT_DATE_YEAR) as u32).wrapping_add(year as u32).wrapping_mul(2);
                *slot = slot.wrapping_add(add as u16);
                if !own_club.is_null() && read_u32(own_club.addr()) == id {
                    let years = (read_u16(G_CURRENT_DATE_YEAR) as i32).wrapping_sub(p.date_joined_club_year() as i32);
                    let days = years.wrapping_mul(365).wrapping_sub(p.date_joined_club() as u16 as i16 as i32).wrapping_add(read_i16(G_CURRENT_DATE) as i32);
                    let scaled = days as f64 * read_f64(rdata::F64_0_7); // gra_27 the days at the current club
                    let have = *slot as i16 as f64;
                    *slot = ftol(if scaled > have { scaled } else { have }) as u16;
                }
            }
        }
    }
    if !own_club.is_null() && read_u32(own_club.addr()) == id {
        covered!("gra_27 games at the current club");
        let g = s.entry + player_stats_entry::CLUB_LEAGUE_GAMES;
        write_u16(g, read_u16(g).wrapping_add(games as u16));
        let a = s.entry + player_stats_entry::CLUB_LEAGUE_GOALS;
        write_u16(a, read_u16(a).wrapping_add(goals as u16));
    }
    s.previous = person;
}

/// The progress bar of the history passes: every 500 records, "Player histories" at `done` of `total`
/// (`exe::screenmanager_send_network_status_message`).
pub(crate) unsafe fn player_stats_history_progress(i: i32, done: i32, total: i32, label: &[u8; 0x100]) {
    if i % 500 == 0 {
        exe::screenmanager_send_network_status_message(G_SCREEN_MANAGER, label.as_ptr() as usize, done, total as u32, -1);
    }
}

/// The "checkgks" box: "Too many goals for goalkeeper - " with the person's name (`exe::database_format_staff_name`,
/// 2000 bytes, mode 1) and the text at 0x99cae4, in the buffer at 0xde1f64, then the error box of line 0x139.
pub(crate) unsafe fn player_stats_goalkeeper_goals_box(person: usize) {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    format(0xde1f64, 0xa782d0);
    let len = |a: usize| (0..).take_while(|&k| read_u8(a + k) != 0).count();
    exe::database_format_staff_name(person, 0xde1f64 + len(0xde1f64), 0x7d0, 1);
    let end = 0xde1f64 + len(0xde1f64);
    let n = len(0x99cae4);
    core::ptr::copy_nonoverlapping(0x99cae4 as *const u8, end as *mut u8, n + 1);
    show_player_stats_error(0x139);
}

/// The days abroad of the person who has just finished (`s.previous`): for each language 1..64 while he has a nation,
/// at a club whose nation speaks it and his own nation does not, the counter becomes at least the days since he joined
/// that club (`exe::date_days_since` from `G_GAME_START_DATE`, asked twice when it wins, as in the original); each
/// counter that is not 0 and reaches his threshold raises the language by `player_stats_fluency_over`.
pub(crate) unsafe fn player_stats_languages_abroad(this: usize, s: &mut PlayerStatsHistoryPass) {
    let p = Staff(s.previous);
    for k in 1..=0x40u8 {
        if p.nation().is_null() {
            break;
        }
        let club = p.club_job();
        if !club.is_null() && read_u8(club.nation().addr() + nation::FIRST_LANGUAGE) == k && read_u8(p.nation().addr() + nation::FIRST_LANGUAGE) != k {
            let since = || exe::date_days_since(G_GAME_START_DATE, p.date_joined_club() as u32, p.date_joined_club_leap_year() as u32) as u16;
            let d = since();
            if !((s.days[k as usize] as i16) > (d as i16)) {
                s.days[k as usize] = since();
            }
        }
        let w = s.days[k as usize];
        if w != 0 && (w as i16) >= (s.threshold as i16) {
            covered!("gra_27 language from the career");
            player_stats_raise_language(this, p, k, player_stats_fluency_over(w, s.threshold) as u8);
        }
    }
}

/// The state the history pass carries from record to record (registers and locals of the original).
pub(crate) struct PlayerStatsHistoryPass {
    /// The person of the previous record (0 none).
    pub(crate) previous: usize,
    /// The career list being built (`exe::new_llist`), 0 none.
    pub(crate) list: usize,
    /// The two nodes of the previous record (category 6 and category 2).
    pub(crate) nodes: [usize; 2],
    /// The previous record's year and the low word of its club id (only the year is compared).
    pub(crate) last_year: u32,
    /// The 0x27-byte entry of the current player.
    pub(crate) entry: usize,
    /// The language threshold of the person being counted.
    pub(crate) threshold: u16,
    /// Days per language 1..64 (index 0 unused): the original's stack buffer, which starts with the drive list left by
    /// the CD check and is only zeroed when a person with a player sheet begins.
    pub(crate) days: [u16; 0x41],
}

/// Writes the player statistics into the saved game's "player stats.dat" item.
///
/// `PlayerStats::save_stats(save)`: no save: the player_stats.cpp 0xe09 box and 0. The item opened for writing
/// (`zip_open_item`; failing stops the game, line 0xe11). Then, each short write stopping the game: the category
/// capacity and count (0xe18, 0xe20) and the count's 0x20-byte category records (0xe28), the entry count (0xe30) and
/// its 0x27-byte per-player entries (0xe38), the four rating doubles (`RATING_SUM`, `RATED_COUNT`,
/// `FLAGGED_RATING_SUM`, `FLAGGED_RATED_COUNT`; 0xe40, 0xe48, 0xe50, 0xe58) and the free category count (0xe60). The
/// languages last, where a short write only shows the box (0xe68, 0xe6e, 0xe74), closes the item and answers 0: the
/// capacity, the count and as many 6-byte records as the capacity (not the count; `player_stats_load` reads the
/// same). The item closed; 1.
/// Original: `PlayerStats::save_stats` (0x7c55a0, player_stats.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_stats_save(this: usize, save: usize) -> u32 {
    use player_stats_fields as f;
    use player_stats_save_consts as c;
    if save == 0 {
        show_error_at(c::PLAYER_STATS_CPP, 0xe09);
        return 0;
    }
    let mut z = zip_open_item(save, c::SAVE_ITEM);
    if z == 0 {
        fatal_error_at(c::PLAYER_STATS_CPP, 0xe11);
    }
    covered!("rx08_2 save player stats");
    let write = |data: usize, size: u32, n: u32, row: u32| zwrite_or_stop(c::PLAYER_STATS_CPP, row, z, data, size, n);
    write(this + f::CATEGORY_CAPACITY, 4, 1, 0xe18);
    write(this + f::CATEGORY_COUNT, 4, 1, 0xe20);
    write(read_usize(this + f::CATEGORY_RECORDS), c::CATEGORY_SIZE, read_u32(this + f::CATEGORY_COUNT), 0xe28);
    write(this + c::ENTRY_COUNT, 4, 1, 0xe30);
    let entries = read_u32(this + c::ENTRY_COUNT); // rx08_2: every player's entry
    write(read_usize(this + f::PLAYER_ENTRIES), c::ENTRY_SIZE, entries, 0xe38);
    for (field, row) in [(f::RATING_SUM, 0xe40), (f::RATED_COUNT, 0xe48), (f::FLAGGED_RATING_SUM, 0xe50), (f::FLAGGED_RATED_COUNT, 0xe58)] {
        write(this + field, 8, 1, row);
    }
    write(this + f::FREE_CATEGORY_COUNT, 4, 1, 0xe60);
    let languages = [(this + f::LANGUAGE_CAPACITY, 4, 1, 0xe68), (this + f::LANGUAGE_COUNT, 4, 1, 0xe6e),
        (read_usize(this + f::LANGUAGES), c::LANGUAGE_SIZE, read_u32(this + f::LANGUAGE_CAPACITY), 0xe74)];
    for (data, size, n, row) in languages {
        if exe::zwrite(data, size, n, z) != n {
            show_error_at(c::PLAYER_STATS_CPP, row);
            zip_close(&mut z);
            return 0;
        }
    }
    zip_close(&mut z);
    1
}

/// Comparer for `player_stats_save`: it writes to the save container and cannot run twice; only the original runs. The
/// copy is proven by the save proof (the .qst written by the original and by the copy, item by item).
pub(crate) unsafe extern "thiscall" fn compare_player_stats_save(this: usize, save: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_PLAYER_STATS_SAVE)(this, save)
}

/// Writes `n` items of `size` bytes to an open save item; a short write shows the error box of `file` (the source
/// file's path) at `row` and stops the game.
pub(crate) unsafe fn zwrite_or_stop(file: usize, row: u32, z: usize, data: usize, size: u32, n: u32) {
    if exe::zwrite(data, size, n, z) != n {
        fatal_error_at(file, row);
    }
}

/// rule: the names of the player statistics categories: 1 "Non Competitive" (friendlies and reserves), 2 "League", 3
/// "Cup", 4 "Continental", 5 "International", 6 "Senior Club"
///
/// `player_stats_write_label` with `PLAYER_STATS_CATEGORY_NAMES`, the category byte (signed), the boxes of lines 0x3ce (no or short
/// buffer) and 0x404 (unknown category). `this` is not read.
/// Original: `player_stats_get_category_name` (0x7c14b0, player_stats.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn player_stats_get_category_name(_this: usize, category: u32, buf: usize, size: i32) -> u32 {
    covered!("rx08_8 category name");
    player_stats_write_label(&PLAYER_STATS_CATEGORY_NAMES, category, buf, size, 0x3ce, 0x404)
}

/// rule: the short column headings of the player stat fields: 1 "Apps", 2 "Gls", 3 "Con" (conceded), 4 "Pens", 5
/// "Asts", 6 "Tgls", 7 "Tcon", 8 "Won", 9 "Lost", 10 "Yel", 11 "Red", 12 "MoM", 13 "Pass %", 14 "Tck", 15 "Drb", 16 "Sh
/// Tar", 17 "Av R"
///
/// `player_stats_write_label` with `PLAYER_STATS_FIELD_LABELS`, the field byte (signed), the boxes of lines 0x5bc (no or short
/// buffer) and 0x63f (unknown field). `this` is not read.
/// Original: `player_stats_get_field_label` (0x7c1b20, player_stats.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn player_stats_get_field_label(_this: usize, field: u32, buf: usize, size: i32) -> u32 {
    covered!("rx08_8 field label");
    player_stats_write_label(&PLAYER_STATS_FIELD_LABELS, field, buf, size, 0x5bc, 0x63f) // rx08_8: the field headings
}

/// rule: a player's last five match ratings, oldest first, as "7-6-8-": each rating present (non zero) followed by a
/// dash, and the last dash dropped; none at all, "-"
///
/// `this.format_recent_ratings(player, buf, size)`: the buffer is emptied first (unchecked); no player: the
/// player_stats.cpp box of line 0x41d (and it goes on); no buffer or one shorter than 51 bytes: the box of line 0x424
/// (and it goes on). A player id (+0) not below the player data count (`G_PLAYER_DATA_COUNT`): "-" (`FN_CRT_SPRINTF`),
/// returning its count. Otherwise the player's entry (`player_stats_fields::PLAYER_ENTRIES`, 0x27 bytes) gives the five
/// 4-bit ratings, in order the low and high halves of `player_stats_entry::RECENT_RATINGS` and of the next byte and the
/// low half of `player_stats_entry::LAST_RATING`; each non zero one is appended as "%d-". A result of two or more
/// characters loses its last one (returns 0); an empty one becomes "-" (`news_strcpy`, returns 2). The pieces are
/// printed straight after each other in the buffer, as the original's sprintf into a local and strcat.
/// Original: `PlayerStats::format_recent_ratings` (0x7c1660, player_stats.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn format_recent_ratings(this: usize, player: usize, buf: usize, size: i32) -> u32 {
    let sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    write_u8(buf, 0);
    if player == 0 {
        show_error_at(PLAYER_STATS_CPP_PATH, 0x41d);
    }
    if buf == 0 || size < 0x33 {
        show_error_at(PLAYER_STATS_CPP_PATH, 0x424);
    }
    let id = read_i32(player);
    if id >= read_i32(G_PLAYER_DATA_COUNT) {
        return sprintf(buf, 0x98ba0c) as u32; // "-"
    }
    covered!("rx08_8 recent ratings");
    let entry = read_usize(this + player_stats_fields::PLAYER_ENTRIES) + id as usize * 0x27;
    let (a, b, c) = (read_u8(entry + player_stats_entry::RECENT_RATINGS), read_u8(entry + player_stats_entry::RECENT_RATINGS + 1), read_u8(entry + player_stats_entry::LAST_RATING));
    let mut len = 0usize;
    for rating in [a & 0xf, a >> 4, b & 0xf, b >> 4, c & 0xf] { // rx08_8: oldest first
        if rating != 0 {
            len += sprintf(buf + len, 0xa7841c, rating as u32) as usize; // "%d-" appended
        }
    }
    if len >= 2 {
        write_u8(buf + len - 1, 0);
        return 0;
    }
    news_strcpy(buf, 0x98ba0c); // "-"
    2
}

/// rule: one stat of a player in one category, as text: the stat field of the player's record of that category (see
/// `PlayerStats::format_record_field`); without a record, "-" ("----" for the average rating, field 17)
///
/// `this.format_player_stat(player, category, field, buf, size, subs, apps, zero)`: no buffer or one shorter than 51
/// bytes: the player_stats.cpp box of line 0x7c5 and 0. The buffer gets the placeholder ("----" for field 0x11, "-"
/// otherwise). No player: the box of line 0x7d7 and 0. A player id (+0) not below the player data count: 1. The
/// player's record of the category (`get_category_record`, the Rust port, thiscall(player, category)); none: 0.
/// Otherwise PlayerStats::format_record_field(record, field, buf, size, subs, apps, zero)
/// (`exe::playerstats_format_record_field`), whose result it passes on.
/// Original: `PlayerStats::format_player_stat` (0x7c25b0, player_stats.cpp, thiscall, ret 0x20).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn format_player_stat(this: usize, player: usize, category: u32, field: u32, buf: usize, size: i32, subs: u32, apps: u32, zero: u32) -> u32 {
    if buf == 0 || size < 0x33 {
        show_error_at(PLAYER_STATS_CPP_PATH, 0x7c5);
        return 0;
    }
    news_strcpy(buf, if field as u8 == 0x11 { 0x99cc4c } else { 0x98ba0c }); // rx08_8: the placeholder, "----" or "-"
    if player == 0 {
        show_error_at(PLAYER_STATS_CPP_PATH, 0x7d7);
        return 0;
    }
    if read_i32(player) >= read_i32(G_PLAYER_DATA_COUNT) {
        return 1;
    }
    let record = exe::playerstats_get_category_record(this, player, category);
    if record == 0 {
        return 0;
    }
    covered!("rx08_8 player stat");
    exe::playerstats_format_record_field(this, record, field, buf, size as u32, subs, apps, zero) as u32
}

pub(crate) unsafe extern "thiscall" fn compare_player_stats_get_category_name(this: usize, category: u32, buf: usize, size: i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize, i32) -> u32>(IDX_PLAYER_STATS_GET_CATEGORY_NAME);
    compare_player_stats_text(&format!("player_stats_get_category_name({})", category as u8 as i8), buf, size, || o(this, category, buf, size), || player_stats_get_category_name(this, category, buf, size))
}

pub(crate) unsafe extern "thiscall" fn compare_player_stats_get_field_label(this: usize, field: u32, buf: usize, size: i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize, i32) -> u32>(IDX_PLAYER_STATS_GET_FIELD_LABEL);
    compare_player_stats_text(&format!("player_stats_get_field_label({})", field as u8 as i8), buf, size, || o(this, field, buf, size), || player_stats_get_field_label(this, field, buf, size))
}

pub(crate) unsafe extern "thiscall" fn compare_format_recent_ratings(this: usize, player: usize, buf: usize, size: i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, i32) -> u32>(IDX_FORMAT_RECENT_RATINGS);
    if player == 0 {
        return o(this, player, buf, size);
    }
    compare_player_stats_text(&format!("format_recent_ratings(player {})", read_i32(player)), buf, size, || o(this, player, buf, size), || format_recent_ratings(this, player, buf, size))
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_format_player_stat(this: usize, player: usize, category: u32, field: u32, buf: usize, size: i32, subs: u32, apps: u32, zero: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, usize, i32, u32, u32, u32) -> u32>(IDX_FORMAT_PLAYER_STAT);
    if player == 0 {
        return o(this, player, category, field, buf, size, subs, apps, zero);
    }
    compare_player_stats_text(&format!("format_player_stat(player {}, category {}, field {})", read_i32(player), category as u8, field as u8), buf, size,
        || o(this, player, category, field, buf, size, subs, apps, zero), || format_player_stat(this, player, category, field, buf, size, subs, apps, zero))
}

/// rule: one field of a player's season statistics record as text: the count, with the appearances after a slash when
/// asked; appearances and penalties can show a part in brackets; the average rating with two decimals, the per-game
/// figures with one, the passing and shooting success as percentages; nothing written while the player has no
/// appearances (unless asked for a zero)
///
/// `this.format_record_field(record, field, buf, size, subs, apps, zero)` over the 32-byte season record (unsigned bytes:
/// +0 appearances, +1 of them as a substitute, +2..+0xd the counts; signed words: +0xe the rating sum, +0x10/+0x12 and
/// +0x18/+0x1a attempts and successes, +0x14 and +0x16 per-game sums). `stats_field_start` (box 0x7ff). No record: the
/// box of line 0x811 and 0. By field (signed byte):
/// - 1: with substitute appearances and `subs`, "%d (%d)" (appearances − substitute ones, substitute ones); otherwise the
///   appearances ("%d"), nothing when none and not `zero`;
/// - 2, 3, 5..12 (the counts +2, +3, +6..+0xd): nothing with no appearances and not `zero`; the count, "%d / %d" with
///   the appearances when `apps`;
/// - 4 (+4, with the part +5): with +4 and `subs`, "%d (%d) / %d" (+4, +5, appearances) or "%d (%d)"; otherwise as
///   the counts with +4;
/// - 13 and 16 (attempts +0x10/+0x18, successes +0x12/+0x1a): with attempts above 0, the percentage
///   (`stats_write_percent`);
/// - 14 and 15 (+0x14, +0x16): with appearances, the sum over the appearances, "%3.1f" or "%3.1f / %d";
/// - 17: with appearances, the rating sum over them, "%4.2f" or "%4.2f / %d"; without, "----";
/// - any other: the box of line 0x91b and 0.
///
/// Every written field (and every one left as the placeholder) answers 1. `this` is not read.
/// Original: `PlayerStats::format_record_field` (0x7c2750, player_stats.cpp, thiscall, ret 0x1c).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn format_record_field(_this: usize, record: usize, field: u32, buf: usize, size: i32, subs: u32, apps: u32, zero: u32) -> u32 {
    if !stats_field_start(field, buf, size, 0x7ff) {
        return 0;
    }
    if record == 0 {
        show_error_at(STATS_FIELD_CPP, 0x811);
        return 0;
    }
    covered!("rx08b_3 season stat field");
    let byte = |k: usize| read_u8(record + k) as i32;
    let word = |k: usize| read_i16(record + k) as i32;
    let appearances = byte(0);
    let count = |k: usize| {
        if appearances != 0 || zero != 0 {
            stats_write_count(buf, byte(k), appearances, apps);
        }
    };
    match field as u8 as i8 {
        1 => {
            if byte(1) != 0 && subs != 0 {
                stats_sprintf()(buf, STATS_INT_SUBS, appearances - byte(1), byte(1));
            } else if appearances != 0 || zero != 0 {
                stats_sprintf()(buf, STATS_INT, appearances);
            }
        }
        2 => count(2),
        3 => count(3),
        4 => {
            if byte(4) != 0 && subs != 0 {
                if apps != 0 {
                    stats_sprintf()(buf, STATS_INT_SUBS_APPS, byte(4), byte(5), appearances);
                } else {
                    stats_sprintf()(buf, STATS_INT_SUBS, byte(4), byte(5));
                }
            } else {
                count(4);
            }
        }
        k @ 5..=12 => count(k as usize + 1), // rx08b_3: the counts +6..+0xd
        13 => {
            if word(0x10) > 0 {
                stats_write_percent(buf, word(0x12), word(0x10), appearances, apps);
            }
        }
        16 => {
            if word(0x18) > 0 {
                stats_write_percent(buf, word(0x1a), word(0x18), appearances, apps);
            }
        }
        14 | 15 => {
            if appearances != 0 {
                let at = if field as u8 == 14 { 0x14 } else { 0x16 };
                stats_write_average(buf, word(at) as f64 / appearances as f64, appearances, apps, (STATS_AVERAGE, STATS_AVERAGE_APPS));
            }
        }
        0x11 => {
            if appearances == 0 {
                news_strcpy(buf, STATS_NO_RATING);
            } else {
                stats_write_average(buf, word(0xe) as f64 / appearances as f64, appearances, apps, (STATS_RATING, STATS_RATING_APPS));
            }
        }
        _ => {
            show_error_at(STATS_FIELD_CPP, 0x91b);
            return 0;
        }
    }
    1
}

/// rule: one field of a player's career totals as text, in the same layout as the season record (see
/// `format_record_field`), with these differences: the per-game figures are per 90 minutes and need 150 minutes; the
/// passing success needs 20 attempts; the shooting success needs 25 shots, or 5 to 24 shots at no more than 45
/// minutes a shot; without the brackets, the penalties column shows the second total
///
/// `this.format_totals_field(totals, field, buf, size, subs, apps, zero)` over the totals block (signed dwords: +0
/// appearances, +4 of them as a substitute, +4 × k the count of field k, +0x38 the rating sum, +0x48 the minutes;
/// signed words: +0x3c/+0x3e and +0x44/+0x46 attempts and successes, +0x40 and +0x42 the per-game sums).
/// `stats_field_start` (box 0x932). No totals: the box of line 0x944 and 0. By field:
/// - 1: with substitute appearances and `subs`, "%d (%d)" (appearances − substitute ones, substitute ones); otherwise the
///   appearances, nothing when none and not `zero`;
/// - 2, 3, 5..12 (the dwords +8, +0xc, +0x18..+0x34): as in the season record;
/// - 4: with +0x10 and `subs`, "%d (%d) / %d" (+0x10, +0x14, appearances) or "%d (%d)"; otherwise the count is the
///   dword +0x14, the part in brackets (the season record shows its first figure there; DEFEITOS_DO_ORIGINAL);
/// - 13 (+0x3c attempts, +0x3e successes): above 19 attempts, the percentage;
/// - 14 and 15 (+0x40, +0x42): with 150 minutes or more, the sum × 90 (`rdata::F32_90`) over the minutes;
/// - 16 (+0x44 shots, +0x46 on target): above 24 shots, or 5 to 24 shots with at most 45 minutes a shot (signed
///   division; with more, it also needs more than 540 minutes and more than 10 shots): the percentage;
/// - 17: with appearances, the rating sum over them, "%4.2f" or "%4.2f / %d"; without, "----";
/// - any other: the box of line 0xa50 and 0.
/// Original: `PlayerStats::format_totals_field` (0x7c3060, player_stats.cpp, thiscall, ret 0x1c).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn format_totals_field(_this: usize, totals: usize, field: u32, buf: usize, size: i32, subs: u32, apps: u32, zero: u32) -> u32 {
    if !stats_field_start(field, buf, size, 0x932) {
        return 0;
    }
    if totals == 0 {
        show_error_at(STATS_FIELD_CPP, 0x944);
        return 0;
    }
    covered!("rx08b_3 career stat field");
    let int = |k: usize| read_i32(totals + k);
    let word = |k: usize| read_i16(totals + k) as i32;
    let appearances = int(0);
    let minutes = int(0x48);
    let count = |k: usize| {
        if appearances != 0 || zero != 0 {
            stats_write_count(buf, int(k), appearances, apps);
        }
    };
    let per_90 = |k: usize| {
        if minutes >= 0x96 {
            let average = word(k) as f64 * read_f32(rdata::F32_90) as f64 / minutes as f64;
            stats_write_average(buf, average, appearances, apps, (STATS_AVERAGE, STATS_AVERAGE_APPS));
        }
    };
    match field as u8 as i8 {
        1 => {
            if int(4) != 0 && subs != 0 {
                stats_sprintf()(buf, STATS_INT_SUBS, appearances.wrapping_sub(int(4)), int(4));
            } else if appearances != 0 || zero != 0 {
                stats_sprintf()(buf, STATS_INT, appearances);
            }
        }
        2 => count(8),
        3 => count(0xc),
        4 => {
            if int(0x10) != 0 && subs != 0 {
                if apps != 0 {
                    stats_sprintf()(buf, STATS_INT_SUBS_APPS, int(0x10), int(0x14), appearances);
                } else {
                    stats_sprintf()(buf, STATS_INT_SUBS, int(0x10), int(0x14));
                }
            } else {
                count(0x14); // rx08b_3: the original's second total here (the season record shows the first)
            }
        }
        k @ 5..=12 => count(4 * (k as usize + 1)),
        13 => {
            if word(0x3c) > 0x13 {
                stats_write_percent(buf, word(0x3e), word(0x3c), appearances, apps);
            }
        }
        14 => per_90(0x40),
        15 => per_90(0x42),
        16 => {
            let shots = word(0x44);
            let enough = shots > 0x18 || (shots > 4 && minutes / shots <= 0x2d) || (minutes > 0x21c && shots > 0xa); // rx08b_3: the shooting threshold
            if enough {
                stats_write_percent(buf, word(0x46), shots, appearances, apps);
            }
        }
        0x11 => {
            if appearances == 0 {
                news_strcpy(buf, STATS_NO_RATING);
            } else {
                stats_write_average(buf, int(0x38) as f64 / appearances as f64, appearances, apps, (STATS_RATING, STATS_RATING_APPS));
            }
        }
        _ => {
            show_error_at(STATS_FIELD_CPP, 0xa50);
            return 0;
        }
    }
    1
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_format_record_field(this: usize, record: usize, field: u32, buf: usize, size: i32, subs: u32, apps: u32, zero: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize, i32, u32, u32, u32) -> u32>(IDX_FORMAT_RECORD_FIELD);
    compare_stats_field(&format!("PlayerStats::format_record_field(field {}, subs {}, apps {}, zero {})", field as u8, subs, apps, zero), record, buf, size,
        || o(this, record, field, buf, size, subs, apps, zero), || format_record_field(this, record, field, buf, size, subs, apps, zero))
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_format_totals_field(this: usize, totals: usize, field: u32, buf: usize, size: i32, subs: u32, apps: u32, zero: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize, i32, u32, u32, u32) -> u32>(IDX_FORMAT_TOTALS_FIELD);
    compare_stats_field(&format!("PlayerStats::format_totals_field(field {}, subs {}, apps {}, zero {})", field as u8, subs, apps, zero), totals, buf, size,
        || o(this, totals, field, buf, size, subs, apps, zero), || format_totals_field(this, totals, field, buf, size, subs, apps, zero))
}

/// Writes the label of entry `which` (from 1) of `labels` into `buf`: a missing buffer or one shorter than 51 bytes
/// shows the player_stats.cpp box at `short_row` and answers 0; otherwise the buffer is emptied, an unknown entry shows
/// the box at `bad_row` and answers 0, a known one is written (`player_stats_label`) and answers 1.
pub(crate) unsafe fn player_stats_write_label(labels: &[(usize, bool)], which: u32, buf: usize, size: i32, short_row: u32, bad_row: u32) -> u32 {
    if buf == 0 || size < 0x33 {
        show_error_at(PLAYER_STATS_CPP_PATH, short_row);
        return 0;
    }
    write_u8(buf, 0);
    let k = (which as u8 as i8 as i32).wrapping_sub(1);
    match labels.get(k as usize).filter(|_| k >= 0) {
        Some(&(template, comment)) => {
            player_stats_label(buf, template, comment);
            1
        }
        None => {
            show_error_at(PLAYER_STATS_CPP_PATH, bad_row);
            0
        }
    }
}

/// Side by side on the first 51 bytes of a label buffer (the routines only write when the buffer is at least that
/// long); the result too. A missing or short buffer runs only the original (the box).
pub(crate) unsafe fn compare_player_stats_text(name: &str, buf: usize, size: i32, original: impl FnOnce() -> u32, copy: impl FnOnce() -> u32) -> u32 {
    if buf == 0 || size < 0x33 {
        return original();
    }
    let (a, b, same, mo, mr) = crate::comparison::side_by_side(&[(buf, 0x33)], original, copy);
    SCOREBOARD.record(same && a == b, || format!("{}: original {} {:?}, rust {} {:?}", name, a, first_differences(&mo, &mr), b, first_differences(&mo, &mr)));
    a
}

/// The C runtime's sprintf (the formats take ints and doubles).
pub(crate) unsafe fn stats_sprintf() -> unsafe extern "C" fn(usize, usize, ...) -> i32 {
    core::mem::transmute(FN_CRT_SPRINTF)
}

/// Writes `value` with the appearances when `apps` ("%d / %d"), alone otherwise ("%d").
pub(crate) unsafe fn stats_write_count(buf: usize, value: i32, appearances: i32, apps: u32) {
    if apps != 0 {
        stats_sprintf()(buf, STATS_INT_APPS, value, appearances);
    } else {
        stats_sprintf()(buf, STATS_INT, value);
    }
}

/// Writes an average with the appearances when `apps` (format `with_apps`), alone otherwise (format `alone`).
pub(crate) unsafe fn stats_write_average(buf: usize, average: f64, appearances: i32, apps: u32, (alone, with_apps): (usize, usize)) {
    if apps != 0 {
        stats_sprintf()(buf, with_apps, average, appearances);
    } else {
        stats_sprintf()(buf, alone, average);
    }
}

/// Writes the percentage `part × 100 / whole` (`rdata::F32_100`, truncated) with the appearances when `apps`.
pub(crate) unsafe fn stats_write_percent(buf: usize, part: i32, whole: i32, appearances: i32, apps: u32) {
    let percent = ftol(part as f64 * read_f32(rdata::F32_100) as f64 / whole as f64);
    if apps != 0 {
        stats_sprintf()(buf, STATS_PERCENT_APPS, percent, appearances);
    } else {
        stats_sprintf()(buf, STATS_PERCENT, percent);
    }
}

/// The checks both field formatters start with: no buffer or one shorter than 51 bytes shows the box at `short_row`
/// and answers false; otherwise the buffer gets the placeholder ("----" for the average rating, "-" otherwise).
pub(crate) unsafe fn stats_field_start(field: u32, buf: usize, size: i32, short_row: u32) -> bool {
    if buf == 0 || size < 0x33 {
        show_error_at(STATS_FIELD_CPP, short_row);
        return false;
    }
    news_strcpy(buf, if field as u8 == STATS_FIELD_RATING { STATS_NO_RATING } else { STATS_DASH });
    true
}

/// Side by side on the first 51 bytes of the buffer (the formatters only write when it is at least that long) and on
/// the answer; a missing or short buffer, or a missing record, runs only the original (the box).
pub(crate) unsafe fn compare_stats_field(name: &str, data: usize, buf: usize, size: i32, original: impl FnOnce() -> u32, copy: impl FnOnce() -> u32) -> u32 {
    if buf == 0 || size < 0x33 || data == 0 {
        return original();
    }
    let (a, b, same, mo, mr) = crate::comparison::side_by_side(&[(buf, 0x33)], original, copy);
    SCOREBOARD.record(same && a == b, || format!("{}: original {} rust {} {:?}", name, a, b, first_differences(&mo, &mr)));
    a
}

/// Writes a translated template into `buf` (`FN_LANGLIB_SPRINTF`), with the empty comment argument when `comment`.
pub(crate) unsafe fn player_stats_label(buf: usize, template: usize, comment: bool) {
    let sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    if comment {
        sprintf(buf, template, EMPTY_COMMENT);
    } else {
        sprintf(buf, template);
    }
}

/// The player statistics' source file (the error boxes).
pub(crate) const PLAYER_STATS_CPP_PATH: usize = 0xa78310;

/// The empty string the translated templates with a COMMENT take as their extra argument.
pub(crate) const EMPTY_COMMENT: usize = 0xad9c64;

/// The player statistics categories 1 to 6: non competitive (friendlies and reserves), league, cup, continental,
/// international and senior club; the templates with a COMMENT take the empty comment.
pub(crate) const PLAYER_STATS_CATEGORY_NAMES: [(usize, bool); 6] = [(0xa783dc, true), (0x990f4c, false), (0x990f48, false), (0xa783a4, true), (0xa78368, true), (0xa7835c, false)];

/// The column headings of the stat fields 1 to 17 (see `player_stats_get_field_label`).
pub(crate) const PLAYER_STATS_FIELD_LABELS: [(usize, bool); 17] = [(0xa78494, false), (0xa78490, false), (0xa78464, true), (0x990e40, false), (0xa7845c, false), (0xa78454, false),
    (0xa7844c, false), (0x990b1c, true), (0xa78444, false), (0x98e978, false), (0xa78440, false), (0xa7843c, false), (0xa7842c, false),
    (0xa161c8, false), (0xa78428, false), (0xa78420, false), (0xa78434, false)];

/// "E:\dev\CM3\cm3 00-01\cm3\code\player_stats.cpp" (the error boxes of the two field formatters).
pub(crate) const STATS_FIELD_CPP: usize = 0xa78310;

/// The formats of the field formatters: "%d", "%d (%d)", "%d / %d", "%d (%d) / %d", "%4.2f", "%4.2f / %d", "%3.1f",
/// "%3.1f / %d", "%d%%" and "%d%% / %d"; the placeholders "-" and "----" (the average rating, field 17).
pub(crate) const STATS_INT: usize = 0x98806c;

pub(crate) const STATS_INT_SUBS: usize = 0x99cc58;

pub(crate) const STATS_INT_APPS: usize = 0xa784d0;

pub(crate) const STATS_INT_SUBS_APPS: usize = 0xa784c0;

pub(crate) const STATS_RATING: usize = 0x98fe94;

pub(crate) const STATS_RATING_APPS: usize = 0xa784b4;

pub(crate) const STATS_AVERAGE: usize = 0x99ccc8;

pub(crate) const STATS_AVERAGE_APPS: usize = 0xa7849c;

pub(crate) const STATS_PERCENT: usize = 0x98e8d4;

pub(crate) const STATS_PERCENT_APPS: usize = 0xa784a8;

pub(crate) const STATS_DASH: usize = 0x98ba0c;

pub(crate) const STATS_NO_RATING: usize = 0x99cc4c;

/// The average rating field.
pub(crate) const STATS_FIELD_RATING: u8 = 0x11;

/// Destroys the player statistics object: the history file list, the category records, the per-player entries and the
/// language records.
///
/// `PlayerStats::~PlayerStats()`: the history list present is destroyed (FILE_LLIST::~FILE_LLIST, then `operator
/// delete`) and zeroed; the category records present freed with their pointer, capacity and count zeroed; the entries
/// present freed with their pointer and count zeroed; the languages present freed with their pointer and capacity
/// zeroed (their count `player_stats_fields::LANGUAGE_COUNT` is left as it was).
/// Original: `PlayerStats::~PlayerStats` (0x7c0d00, player_stats.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn drop_player_stats(this: usize) {
    use player_stats_fields as f;
    let list = read_usize(this + f::HISTORY_FILE);
    if list != 0 {
        let destroy: unsafe extern "thiscall" fn(usize) = core::mem::transmute(club_history_consts::FILE_LLIST_DESTRUCTOR);
        destroy(list);
        exe::crt_operator_delete(list);
        write_usize(this + f::HISTORY_FILE, 0);
    }
    let arrays: [(usize, &[usize]); 3] = [(f::CATEGORY_RECORDS, &[f::CATEGORY_CAPACITY, f::CATEGORY_COUNT]),
        (f::PLAYER_ENTRIES, &[player_stats_save_consts::ENTRY_COUNT]), (f::LANGUAGES, &[f::LANGUAGE_CAPACITY])];
    for (pointer, sizes) in arrays {
        let p = read_usize(this + pointer);
        if p != 0 {
            exe::crt_free(p);
            write_usize(this + pointer, 0);
            for &k in sizes {
                write_u32(this + k, 0);
            }
        }
    }
}

/// Comparer for `drop_player_stats`: it frees, so it cannot run twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_player_stats(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_PLAYER_STATS)(this)
}

/// Reads the player statistics from the saved game's "player stats.dat" item.
///
/// `PlayerStats::load_stats(save)`: no save: the player_stats.cpp 0xd1a box and 0; the item missing (`zopen` with 0,
/// 0x16, 4): the 0xd22 box and 0. Then, each short read or failed allocation stopping the game: the category capacity
/// and count (0xd29, 0xd31), the category records (`malloc` of capacity × 0x20, 0xd3a): in an old saved game
/// (`player_stats_old_layout`) one 0x10-byte record at a time with the new +0x10..+0x1f zeroed (0xd46), otherwise the
/// count's 0x20-byte records at once (0xd58); the entry count (0xd61), the entries (`malloc` of count × 0x27, 0xd6a;
/// read at once, 0xd72); the four rating doubles (0xd7a, 0xd82, 0xd8a, 0xd92) and the free category count (0xd9a).
/// The languages: the capacity and the count, where a short read only shows the box (0xda2, 0xda8), closes the item
/// and answers 0; the records (`malloc` of capacity × 6 into `LANGUAGES`, but the original tests the capacity, not the
/// block: a zero capacity stops the game, line 0xdaf, and a failed allocation goes on), as many 6-byte records as the
/// capacity (short: the 0xdb3 box, closed, 0). The item closed; an old saved game has its history converted
/// (`player_stats_convert_history`). Returns 1.
/// Original: `PlayerStats::load_stats` (0x7c48b0, player_stats.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_stats_load(this: usize, save: usize) -> u32 {
    use player_stats_fields as f;
    use player_stats_load_consts as c;
    use player_stats_save_consts as s;
    if save == 0 {
        show_error_at(s::PLAYER_STATS_CPP, 0xd1a);
        return 0;
    }
    let mut z = exe::zopen(save, s::SAVE_ITEM, 0, 0x16, 4);
    if z == 0 {
        show_error_at(s::PLAYER_STATS_CPP, 0xd22);
        return 0;
    }
    covered!("rx08_3 load player stats");
    let read = |data: usize, size: u32, n: u32, row: u32| zread_or_stop(s::PLAYER_STATS_CPP, row, z, data, size, n);
    read(this + f::CATEGORY_CAPACITY, 4, 1, 0xd29);
    read(this + f::CATEGORY_COUNT, 4, 1, 0xd31);
    let records = exe::crt_malloc(read_u32(this + f::CATEGORY_CAPACITY) << 5);
    write_usize(this + f::CATEGORY_RECORDS, records);
    if records == 0 {
        fatal_error_at(s::PLAYER_STATS_CPP, 0xd3a);
    }
    if player_stats_old_layout() {
        for k in 0..read_i32(this + f::CATEGORY_COUNT).max(0) as usize {
            let r = read_usize(this + f::CATEGORY_RECORDS) + k * s::CATEGORY_SIZE as usize;
            read(r, c::OLD_CATEGORY_SIZE, 1, 0xd46);
            core::ptr::write_bytes((r + player_category_stats::PASSES) as *mut u8, 0, 0x10); // the fields the old records lack
        }
    } else {
        read(records, s::CATEGORY_SIZE, read_u32(this + f::CATEGORY_COUNT), 0xd58);
    }
    read(this + s::ENTRY_COUNT, 4, 1, 0xd61);
    let entries = exe::crt_malloc(read_u32(this + s::ENTRY_COUNT).wrapping_mul(s::ENTRY_SIZE));
    write_usize(this + f::PLAYER_ENTRIES, entries);
    if entries == 0 {
        fatal_error_at(s::PLAYER_STATS_CPP, 0xd6a);
    }
    read(entries, s::ENTRY_SIZE, read_u32(this + s::ENTRY_COUNT), 0xd72);
    for (field, row) in [(f::RATING_SUM, 0xd7a), (f::RATED_COUNT, 0xd82), (f::FLAGGED_RATING_SUM, 0xd8a), (f::FLAGGED_RATED_COUNT, 0xd92)] {
        read(this + field, 8, 1, row);
    }
    read(this + f::FREE_CATEGORY_COUNT, 4, 1, 0xd9a);
    for (field, row) in [(f::LANGUAGE_CAPACITY, 0xda2), (f::LANGUAGE_COUNT, 0xda8)] {
        if exe::zread(this + field, 4, 1, z) != 1 {
            show_error_at(s::PLAYER_STATS_CPP, row);
            exe::zclose(&mut z);
            return 0;
        }
    }
    let capacity = read_u32(this + f::LANGUAGE_CAPACITY);
    set_languages_sorted(this, None);
    write_usize(this + f::LANGUAGES, exe::crt_malloc(capacity.wrapping_mul(s::LANGUAGE_SIZE)));
    if capacity == 0 {
        fatal_error_at(s::PLAYER_STATS_CPP, 0xdaf);
    }
    if exe::zread(read_usize(this + f::LANGUAGES), s::LANGUAGE_SIZE, capacity, z) != capacity {
        show_error_at(s::PLAYER_STATS_CPP, 0xdb3);
        exe::zclose(&mut z);
        return 0;
    }
    exe::zclose(&mut z);
    if player_stats_old_layout() {
        player_stats_convert_history(this);
    }
    1 // rx08_3: the statistics loaded
}

/// Comparer for `player_stats_load`: it allocates and reads the save item (and may rewrite the history file), so it
/// cannot run twice; only the original runs. The copy is proven by loading the holiday save (levas/N/CARGA).
pub(crate) unsafe extern "thiscall" fn compare_player_stats_load(this: usize, save: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_PLAYER_STATS_LOAD)(this, save)
}

/// Whether the saved game predates the new player statistics layout: the absolute value of the data version
/// (`G_GAME_DATA_VERSION`, signed) below 0x3e015.
pub(crate) unsafe fn player_stats_old_layout() -> bool {
    read_i32(G_GAME_DATA_VERSION).wrapping_abs() < player_stats_load_consts::NEW_LAYOUT_VERSION
}

/// Converts the career history of an old saved game: the history file of 0x1b-byte nodes is rewritten as one of
/// 0x2b-byte nodes, player by player.
///
/// The history list replaced by one over the same file ("CM3_TEMP\player stats history.tmp") with the old 0x1b-byte
/// nodes, and a scratch list on "new_history.tmp" with 0x2b-byte nodes. Each per-player entry (count +0x34): its nodes
/// (`exe::file_llist_get_nodes` from `player_stats_entry::HISTORY_START` to `HISTORY_LAST`); none: both offsets −1.
/// Otherwise each node, from the head, converted (`player_stats_convert_node`) and appended to a local list
/// (`exe::llist_add_tail`, 0x2b), both offsets −1, the local list written to the scratch file
/// (`exe::file_llist_add_node_list`, which sets the new offsets), the local list cleared and the node list destroyed.
/// Then both lists destroyed (the history pointer is not zeroed: it is replaced at the end), the history file removed,
/// the scratch file copied over it and removed, and the history list opened again with 0x2b-byte nodes (0 without
/// memory).
pub(crate) unsafe fn player_stats_convert_history(this: usize) {
    use player_stats_fields as f;
    use player_stats_load_consts as c;
    covered!("rx08_3 old player history converted");
    let mut local = [0u8; 0x10];
    let local = exe::new_llist(local.as_mut_ptr() as usize);
    player_stats_drop_file_list(read_usize(this + f::HISTORY_FILE));
    write_usize(this + f::HISTORY_FILE, player_stats_new_file_list(exe::utils_build_file_path(c::TEMP_FOLDER, c::HISTORY_TMP), c::OLD_NODE_SIZE));
    let scratch = player_stats_new_file_list(c::NEW_HISTORY_TMP, c::NODE_SIZE);
    for k in 0..read_i32(this + player_stats_save_consts::ENTRY_COUNT).max(0) as usize {
        let e = read_usize(this + f::PLAYER_ENTRIES) + k * player_stats_save_consts::ENTRY_SIZE as usize;
        let (start, last) = (e + player_stats_entry::HISTORY_START, e + player_stats_entry::HISTORY_LAST);
        let nodes = exe::file_llist_get_nodes(read_usize(this + f::HISTORY_FILE), read_u32(start), read_u32(last));
        if nodes != 0 {
            write_u32(nodes + llist::CURSOR, read_u32(nodes + 2)); // the walk starts at the head
            loop {
                let old = exe::llist_get_next(nodes);
                if old == 0 {
                    break;
                }
                let node = player_stats_convert_node(core::slice::from_raw_parts(old as *const u8, c::OLD_NODE_SIZE as usize));
                exe::llist_add_tail(local, node.as_ptr() as usize, c::NODE_SIZE);
            }
        }
        write_u32(start, u32::MAX);
        write_u32(last, u32::MAX);
        if nodes != 0 {
            exe::file_llist_add_node_list(scratch, start, last, local);
            exe::llist_clear(local);
            exe::drop_llist(nodes);
            exe::crt_operator_delete(nodes);
        }
    }
    player_stats_drop_file_list(read_usize(this + f::HISTORY_FILE));
    player_stats_drop_file_list(scratch);
    exe::crt_remove(exe::utils_build_file_path(c::TEMP_FOLDER, c::HISTORY_TMP) as *const u8);
    let copy: unsafe extern "C" fn(usize, usize) -> u32 = core::mem::transmute(FN_UTILS_COPY_FILE);
    copy(c::NEW_HISTORY_TMP, exe::utils_build_file_path(c::TEMP_FOLDER, c::HISTORY_TMP));
    exe::crt_remove(c::NEW_HISTORY_TMP as *const u8);
    write_usize(this + f::HISTORY_FILE, player_stats_new_file_list(exe::utils_build_file_path(c::TEMP_FOLDER, c::HISTORY_TMP), c::NODE_SIZE));
    exe::drop_llist(local);
}

/// A new 0x2b-byte history node from an old 0x1b-byte one: the first 0x16 bytes as they are, 0x10 new bytes of zero,
/// then the old bytes 0x16..0x1b.
pub(crate) fn player_stats_convert_node(old: &[u8]) -> [u8; 0x2b] {
    let mut node = [0u8; 0x2b];
    node[..0x16].copy_from_slice(&old[..0x16]);
    node[0x26..0x2b].copy_from_slice(&old[0x16..0x1b]);
    node
}

/// A new FILE_LLIST of `record_size`-byte nodes on `path` (operator new(8), FILE_LLIST::FILE_LLIST), or 0 without
/// memory.
pub(crate) unsafe fn player_stats_new_file_list(path: usize, record_size: u32) -> usize {
    let p = exe::crt_operator_new(8);
    if p == 0 {
        return 0;
    }
    exe::new_file_llist(p, path, record_size)
}

/// Destroys a FILE_LLIST present (FILE_LLIST::~FILE_LLIST, then `operator delete`).
pub(crate) unsafe fn player_stats_drop_file_list(list: usize) {
    if list != 0 {
        let destroy: unsafe extern "thiscall" fn(usize) = core::mem::transmute(club_history_consts::FILE_LLIST_DESTRUCTOR);
        destroy(list);
        exe::crt_operator_delete(list);
    }
}

/// Utils: copies a file (src, dst), cdecl.
pub(crate) const FN_UTILS_COPY_FILE: usize = 0x90cc50;

/// Sums the person's appearances for one club over the career table (`build_career_history`), in 16 bits.
///
/// The original receives the PlayerStats in ecx and does not read it. Null person (line 0xabd) or club (0xac5): the
/// "Error" box and 0; id from `G_STAFF_COUNT` on, 0; without the player record (`.player()`), the error box (0xad7)
/// and 0. Otherwise the career table (`exe::playerstats_build_career_history` of `G_PLAYER_STATS`, six 0x2b-byte entries
/// per season and club) and the sum of byte +0xdd of each group whose club id (+0xd9, not negative) is the club's; the
/// table is freed (`exe::crt_free`, also when null).
/// Original: `player_stats_get_apps_for_club` (0x7c3a40, player_stats.cpp, thiscall, ret 8). In the DLL it stays with
/// the original; this port is hooked only in the standalone exe.
pub(crate) unsafe extern "thiscall" fn player_stats_get_apps_for_club(_this: usize, person: usize, club: usize) -> u16 {
    if person == 0 {
        show_error_at(0xa78310, 0xabd);
        return 0;
    }
    if club == 0 {
        show_error_at(0xa78310, 0xac5);
        return 0;
    }
    let person = Staff(person);
    if read_i32(person.addr()) >= read_i32(G_STAFF_COUNT) {
        return 0;
    }
    if person.player().is_null() {
        show_error_at(0xa78310, 0xad7);
        return 0;
    }
    let mut n = 0i32;
    let t = exe::playerstats_build_career_history(read_usize(G_PLAYER_STATS), person, &mut n);
    let mut s = 0u16;
    if t != 0 {
        let mut i = 0i32;
        let mut e = t + 0xd9;
        while i < n {
            let id = read_i32(e);
            if id >= 0 && id == read_i32(club) {
                s = s.wrapping_add(read_u8(e + 4) as u16);
            }
            i += 6;
            e += 0x102;
        }
    }
    exe::crt_free(t);
    s
}
