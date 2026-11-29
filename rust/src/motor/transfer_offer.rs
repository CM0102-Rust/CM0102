use super::*;

/// whether the transfer offer is closed (by its state and, in state 0xf, by its phase)
/// Original: `transfer_offer_closed` (0x8d0d90, transfer_offer.cpp, stdcall).
pub(crate) unsafe extern "system" fn transfer_offer_closed(o: usize) -> u32 {
    let o = Offer(o);
    match o.status() {
        2 | 3 | 4 | 0x10 | 0x14 => 1,
        0xf => (o.response_round() >= 3) as u32,
        _ => 0,
    }
}

/// Resets an offer record for a loan of `staff` to `club`.
///
/// `TRANSFER_OFFER::init_loan_offer(staff, club)`. Without the person or the club, the game's error box (line 0x485)
/// and nothing more. Otherwise: not known to the player (`offer::PLAYER_AWARE` 0), no exchange list, job 11
/// (`offer::JOB_TYPE`), the buyer's id (`offer::BUYER_CLUB_ID`) and the person's (`offer::TARGET_STAFF_ID`), no fee,
/// the clauses empty with 10 games (`offer::APPEARANCE_GAMES`, `offer::INTERNATIONAL_GAMES`), serial and negotiation
/// −1, no sell-on or instalments, status 0, no terms, response round or pre-contract, a loan (`offer::OFFER_TYPE` 1),
/// the completion timing's low nibble cleared (+0 and the high nibble kept).
/// Original: `TRANSFER_OFFER::init_loan_offer` (0x8e7810, transfer_offer.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn init_loan_offer(this: usize, staff: usize, club: usize) {
    if staff == 0 || club == 0 {
        show_error_at(record_utils_consts::TRANSFER_OFFER_CPP, 0x485);
        return;
    }
    covered!("mwg_8 loan offer");
    write_u8(this + offer::PLAYER_AWARE, 0);
    write_u32(this, 0);
    write_u8(this + offer::JOB_TYPE, 0xb);
    write_usize(this + offer::EXCHANGE_PLAYERS, 0);
    write_u32(this + offer::BUYER_CLUB_ID, read_u32(club));
    write_u32(this + offer::FEE, 0);
    write_u8(this + offer::APPEARANCE_GAMES, 10); // mwg8: the appearance clause's games
    write_u8(this + offer::INTERNATIONAL_GAMES, 10);
    write_u32(this + offer::APPEARANCE_FEE, 0);
    write_i32(this + offer::NEGOTIATION_INDEX, -1);
    write_i32(this + offer::SERIAL, -1);
    write_u32(this + offer::INTERNATIONAL_FEE, 0);
    write_u8(this + offer::SELL_ON_PERCENT, 0);
    write_u8(this + offer::INSTALMENTS, 0);
    write_u8(this + offer::STATUS, 0);
    write_u8(this + offer::TERMS_STATE, 0);
    write_u8(this + offer::RESPONSE_ROUND, 0);
    write_u8(this + offer::PRE_CONTRACT, 0);
    write_u32(this + offer::TARGET_STAFF_ID, read_u32(staff));
    write_u8(this + offer::OFFER_TYPE, 1);
    write_u8(this + offer::COMPLETION_TIMING, read_u8(this + offer::COMPLETION_TIMING) & 0xf0);
}

/// Comparer for `init_loan_offer`: side by side over the offer's 0x41 bytes.
pub(crate) unsafe extern "thiscall" fn compare_init_loan_offer(this: usize, staff: usize, club: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_INIT_LOAN_OFFER);
    let regions = [(this, offer::INSTALMENTS + 1)];
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, staff, club), || init_loan_offer(this, staff, club));
    SCOREBOARD.record(equal, || format!("init_loan_offer(staff {:x}, club {:x}) original={:x?} rust={:x?}", staff, club, mo, mr));
}

/// Returns the default loan period of a nation's rules: from next month to the season end month of the club's nation,
/// this year if that month is still ahead of the start, otherwise next year.
///
/// `TRANSFER_RULES::get_loan_period(club, a2, start_month, start_year, end_month, end_year, player)`, the vtable slot
/// `transfer_rules_vtable::GET_LOAN_PERIOD` of the nations without their own (and called by
/// `england_rules_get_loan_period` after 19 June for players under 24), from `transfer_manager_get_loan_period`. The
/// start is today's month (`exe::date_get_month` of `G_CURRENT_DATE`) + 1 of this year (`G_CURRENT_DATE_YEAR`); past
/// December, January of the next year. The end month is the season end month of the club's nation
/// (`exe::contract_manager_season_end_month`: push club; mov ecx, `[G_CONTRACT_MANAGER]` -> thiscall, ret 4). Start
/// month below it: the end year is the start year; otherwise today's year + 1 (so a loan starting in the season end
/// month itself runs for a whole year). `a2` and `player` are not read.
/// Original: `TRANSFER_RULES::get_loan_period` (0x8e8bd0, transfer_rules.cpp, thiscall, ret 0x1c).
pub(crate) unsafe extern "thiscall" fn transfer_rules_get_loan_period(_this: usize, club: usize, _a2: u32, start_month: *mut i8, start_year: *mut i16, end_month: *mut i8, end_year: *mut i16, _player: usize) {
    *start_month = (exe::date_get_month(G_CURRENT_DATE) as i8).wrapping_add(1);
    *start_year = read_i16(G_CURRENT_DATE_YEAR);
    if *start_month > 0xb {
        *start_month = 0;
        *start_year = (*start_year).wrapping_add(1);
    }
    let end = exe::contract_manager_season_end_month(read_usize(G_CONTRACT_MANAGER), club) as i8;
    *end_month = end; // mkc1: the season end month
    covered!("mkc_1 base loan period");
    if *start_month < end {
        *end_year = *start_year;
    } else {
        *end_year = read_i16(G_CURRENT_DATE_YEAR).wrapping_add(1);
    }
}

pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_get_loan_period(this: usize, club: usize, a2: u32, start_month: *mut i8, start_year: *mut i16, end_month: *mut i8, end_year: *mut i16, player: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, *mut i8, *mut i16, *mut i8, *mut i16, usize)>(IDX_TRANSFER_RULES_GET_LOAN_PERIOD);
    let regions = [(start_month as usize, 1usize), (start_year as usize, 2), (end_month as usize, 1), (end_year as usize, 2)];
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, club, a2, start_month, start_year, end_month, end_year, player), || transfer_rules_get_loan_period(this, club, a2, start_month, start_year, end_month, end_year, player));
    SCOREBOARD.record(equal, || format!("transfer_rules_get_loan_period(rules {:#x}, club {:#x}) original={:x?} rust={:x?}", this, club, mo, mr));
}

/// Tells whether the date falls in a transfer window of the rules and gives that window: the first window (12 bytes
/// each, the table at +4, the count byte at +8) that contains the date (`exe::transfer_window_contains_date`); found:
/// the window in `out` (if given) and 1. None found: 0 when the rules have windows; rules without any window (Denmark,
/// for example) are always open: `out` = 0 and 1. The count is read again after each window.
///
/// `TRANSFER_RULES::find_open_window(date, out)`, from the nations' `can_loan_player`/`can_sign_player`/
/// `can_make_offer`/`can_end_loan` (England, Australia, Norway, Turkey, Finland, France, Ireland, Spain, Japan,
/// Portugal, Germany, Belgium, Argentina) and from `find_next_window_open_date` (each day of the next year).
/// Original: `TRANSFER_RULES::find_open_window` (0x8e8e50, transfer_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn transfer_rules_find_open_window(this: usize, date: usize, out: u32) -> u32 {
    let mut k: i8 = 0;
    let mut count = read_u8(this + 8) as i8;
    while k < count {
        let window = read_usize(this + 4) + k as i32 as usize * 12;
        if exe::transfer_window_contains_date(this, date, window) != 0 {
            if out != 0 {
                write_usize(out as usize, window);
            }
            return 1;
        }
        count = read_u8(this + 8) as i8;
        k += 1;
    }
    if count != 0 {
        covered!("mkc_1 no open window");
        return 0; // mkc1: windows, none open
    }
    if out != 0 {
        write_usize(out as usize, 0);
    }
    1
}

pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_find_open_window(this: usize, date: usize, out: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_TRANSFER_RULES_FIND_OPEN_WINDOW);
    let regions: Vec<(usize, usize)> = if out != 0 { vec![(out as usize, 4)] } else { Vec::new() };
    let (ro, rr, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, date, out), || transfer_rules_find_open_window(this, date, out));
    SCOREBOARD.record(equal && ro == rr, || format!("transfer_rules_find_open_window(rules {:#x}, date {:#x}) original={} {:x?} rust={} {:x?}", this, date, ro, mo, rr, mr));
    ro
}

/// Tells whether a date falls in a transfer window: the window's two 6-byte dates (+0 opens, +6 closes: weekday +2, day
/// +3, month `transfer_window::MONTH`) taken in the date's year (`exe::transfer_window_get_date`: push year; push out;
/// mov ecx, window date -> thiscall, ret 8). A window that wraps the new year (opening month above the closing month,
/// as England's June to March) is open from the opening to the end of the year and from the start of the year to the
/// closing: the opening before the date + 1 day (`exe::date_add_days`) or the closing after the date − 1 day
/// (`exe::date_sub_days`), both ends included. Otherwise the opening before the date + 1 and the closing after the date
/// − 1. The rules (`this`) are not read.
/// Original: `transfer_window_contains_date` (0x8e8c40, transfer_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn transfer_window_contains_date(_this: usize, date: usize, window: usize) -> u32 {
    let year = read_i16(date + cm_date::YEAR) as u16 as u32;
    let (mut t1, mut t2) = ([0u8; 8], [0u8; 8]);
    let open = exe::transfer_window_get_date(window, t1.as_mut_ptr() as usize, year);
    let (od, oy) = (read_i16(open), read_i16(open + cm_date::YEAR) as u16);
    let after = exe::date_add_days(date, t2.as_mut_ptr() as usize, 1);
    let opened = window_date_before(od, oy, after);
    if read_u8(window + transfer_window::MONTH) as i8 > read_u8(window + 6 + transfer_window::MONTH) as i8 {
        if opened {
            return 1;
        }
        covered!("mkc_1 wrapped window end");
        // mkc1: the wrapped window, from the start of the year to the closing
    } else if !opened {
        return 0;
    }
    let close = exe::transfer_window_get_date(window + 6, t1.as_mut_ptr() as usize, year);
    let (cd, cy) = (read_i16(close), read_i16(close + cm_date::YEAR) as u16);
    let before = exe::date_sub_days(date, t2.as_mut_ptr() as usize, 1);
    let (bd, by) = (read_i16(before), read_i16(before + cm_date::YEAR) as u16);
    (cy > by || (cy == by && cd > bd)) as u32
}

/// True if date `(day, year)` is before the date at `b` (year compared unsigned first, then the day signed), as the
/// window and loan routines compare their 8-byte dates.
pub(crate) unsafe fn window_date_before(day: i16, year: u16, b: usize) -> bool {
    let by = read_i16(b + cm_date::YEAR) as u16;
    year < by || (year == by && day < read_i16(b))
}

/// Reads a transfer offer from the saved game: the 0x41-byte record, its rival offer list and its exchange players.
///
/// `TRANSFER_OFFER::load(stream, offers)`. The record (`exe::zread`, 0x41 bytes) and a word count; then that many offer
/// slot indices: an index below this offer's own `offer::SLOT_INDEX` names an offer already loaded (`offers[index]`,
/// whose rival list this offer shares: +0 takes that list; a missing one shows the box, line 0x99); every index also
/// goes into a new list of its own (`exe::llist_add_tail`, 4 bytes), which becomes the rival list when none was shared
/// and is otherwise emptied and freed. A count with no `offers` shows the box (line 0x7a). Then another word count and
/// that many 7-byte exchange player nodes into a new `offer::EXCHANGE_PLAYERS` list (none: 0). A short read shows the
/// box (lines 0x69, 0x70, 0x8d, 0xbe, 0xd0) and stops there.
/// Original: `TRANSFER_OFFER::load` (0x8e5790, transfer_offer.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn transfer_offer_load(this: usize, stream: usize, offers: usize) {
    let this = Offer(this);
    const FILE: usize = 0xa9e318; // transfer_offer.cpp
    if exe::zread(this, 0x41, 1, stream) != 1 {
        show_error_at(FILE, 0x69);
        return;
    }
    let mut count = 0i16;
    if exe::zread(&mut count as *mut i16 as usize, 2, 1, stream) != 1 {
        show_error_at(FILE, 0x70);
        return;
    }
    if count != 0 {
        if offers == 0 {
            show_error_at(FILE, 0x7a);
            return;
        }
        write_u32(this.addr(), 0); // the rival offer list
        let list = transfer_offer_new_list();
        let mut k = 0i16;
        while k < count {
            let mut index = 0i32;
            if exe::zread(&mut index as *mut i32 as usize, 4, 1, stream) != 1 {
                show_error_at(FILE, 0x8d);
                return;
            }
            if index < this.slot_index() as i32 { // sx21b_5: an offer loaded before shares its list
                let earlier = read_usize(offers + index as usize * 4);
                if earlier == 0 {
                    show_error_at(FILE, 0x99);
                } else {
                    covered!("sx21b_5 shared rival list");
                    write_u32(this.addr(), read_u32(earlier));
                }
            }
            exe::llist_add_tail(list, &mut index as *mut i32 as usize, 4);
            k += 1;
        }
        if read_u32(this.addr()) == 0 {
            write_usize(this.addr(), list);
        } else {
            exe::llist_clear(list);
            if list != 0 {
                exe::drop_llist(list);
                exe::crt_operator_delete(list);
            }
        }
    }
    if exe::zread(&mut count as *mut i16 as usize, 2, 1, stream) != 1 {
        show_error_at(FILE, 0xbe);
        return;
    }
    if count == 0 {
        write_u32(this.addr() + offer::EXCHANGE_PLAYERS, 0);
        return;
    }
    let list = transfer_offer_new_list();
    write_usize(this.addr() + offer::EXCHANGE_PLAYERS, list);
    let mut k = 0i16;
    while k < count {
        let mut node = [0u8; 8];
        if exe::zread(node.as_mut_ptr() as usize, 7, 1, stream) != 1 {
            show_error_at(FILE, 0xd0);
            return;
        }
        covered!("sx21b_5 exchange player loaded");
        exe::llist_add_tail(this.exchange_players().addr(), node.as_mut_ptr() as usize, 7); // sx21b_5: 7-byte nodes
        k += 1;
    }
}

/// Comparer for `transfer_offer_load`: only the original (it reads the saved game's stream and allocates); the copy
/// is proven by loading the holiday save with and without the batch.
pub(crate) unsafe extern "thiscall" fn compare_transfer_offer_load(this: usize, stream: usize, offers: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_TRANSFER_OFFER_LOAD)(this, stream, offers)
}

/// Writes a transfer offer to the saved game: the 0x41-byte record, its rival offer list and its exchange players.
///
/// `TRANSFER_OFFER::save(stream)`: the record (`exe::zwrite`, 0x41 bytes); the rival list's count (a word, 0 without
/// a list) and each of its 4-byte entries; the exchange list's count and each of its 7-byte nodes. A short write shows
/// the box (lines 0xee, 0x102, 0x110, 0x125, 0x133) and stops there.
/// Original: `TRANSFER_OFFER::save` (0x8e5b30, transfer_offer.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn transfer_offer_save(this: usize, stream: usize) {
    let this = Offer(this);
    const FILE: usize = 0xa9e318; // transfer_offer.cpp
    if exe::zwrite(this, 0x41, 1, stream) != 1 {
        show_error_at(FILE, 0xee);
        return;
    }
    for (list, size, count_line, node_line) in [(read_usize(this.addr()), 4u32, 0x102, 0x110), (this.exchange_players().addr(), 7, 0x125, 0x133)] {
        let mut count = if list != 0 { read_u16(list) } else { 0 };
        if exe::zwrite(&mut count as *mut u16 as usize, 2, 1, stream) != 1 {
            show_error_at(FILE, count_line);
            return;
        }
        if list == 0 {
            continue;
        }
        let l = Llist(list);
        l.set_cursor(l.head());
        loop {
            let d = exe::llist_get_next(l);
            if d == 0 {
                break;
            }
            covered!("sx21b_5 list entry saved");
            if exe::zwrite(d, size, 1, stream) != 1 { // sx21b_5: one entry
                show_error_at(FILE, node_line);
                return;
            }
        }
    }
}

/// Comparer for `transfer_offer_save`: only the original (it writes into the saved game's stream); the copy is proven
/// by the saved game written with and without the batch.
pub(crate) unsafe extern "thiscall" fn compare_transfer_offer_save(this: usize, stream: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_TRANSFER_OFFER_SAVE)(this, stream)
}

/// A new empty list (`operator new(0xe)` and `LLIST::LLIST`), or 0 when the allocation fails.
pub(crate) unsafe fn transfer_offer_new_list() -> usize {
    let p = exe::crt_operator_new(0xe);
    if p != 0 { exe::new_llist(p) } else { 0 }
}

/// Builds the base transfer rules of a nation, a continent or the whole world.
///
/// `TRANSFER_RULES::TRANSFER_RULES(rule, nation, continent, _a4, _a5)`, from every country's constructor and from the
/// transfer manager's set-up. The vtable 0x970458, the rule number (+9, a byte). With a nation index (above -1): the
/// nation record (`G_NATION_TABLE` + index x `nation::SIZE`) in `transfer_rules::NATION_ID`, its continent
/// (`nation::CONTINENT`) in `transfer_rules::CONTINENT_ID` and `transfer_rules::SCOPE` 1. Otherwise, with a continent
/// index (above -1): no nation, the continent record (`G_CONTINENT_TABLE` + index x 0xc6) and scope 2. Otherwise
/// neither, scope 4. Always: the window table (+4) and `transfer_rules::SKIP_CONTRACT_TYPE_5_INELIGIBILITY` cleared,
/// `transfer_rules::FOREIGN_PLAYER_LIMIT` 50 and `transfer_rules::NON_EU_PLAYER_LIMIT` 30. The window count (+8) is left
/// for the country to set; the last two arguments are not read. Returns the object.
/// Original: `TRANSFER_RULES::TRANSFER_RULES` (0x8e84a0, transfer_offer.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_transfer_rules(this: usize, rule: u32, nation: i32, continent: i32, _a4: u32, _a5: u32) -> usize {
    covered!("sx21_1 base rules");
    write_u8(this + 9, rule as u8);
    write_u32(this, 0x970458); // the TRANSFER_RULES vtable
    let scope;
    if nation > -1 {
        let n = Nation(read_usize(G_NATION_TABLE).wrapping_add((nation as usize).wrapping_mul(nation::SIZE)));
        write_usize(this + transfer_rules::NATION_ID, n.addr());
        write_usize(this + transfer_rules::CONTINENT_ID, n.continent());
        scope = 1;
    } else {
        write_usize(this + transfer_rules::NATION_ID, 0);
        if continent > -1 {
            write_usize(this + transfer_rules::CONTINENT_ID, read_usize(G_CONTINENT_TABLE).wrapping_add((continent as usize).wrapping_mul(0xc6))); // the 198-byte continent record
            scope = 2;
        } else {
            write_usize(this + transfer_rules::CONTINENT_ID, 0);
            scope = 4;
        }
    }
    write_u32(this + 4, 0);
    write_u32(this + transfer_rules::SKIP_CONTRACT_TYPE_5_INELIGIBILITY, 0);
    write_u8(this + transfer_rules::SCOPE, scope);
    write_u8(this + transfer_rules::FOREIGN_PLAYER_LIMIT, 0x32); // sx21_1: 50 foreign players
    write_u8(this + transfer_rules::NON_EU_PLAYER_LIMIT, 0x1e);
    this
}

/// Comparer for `construct_transfer_rules` (`compare_transfer_rules_ctor`: the original on the object, the copy on a
/// copy of its first bytes).
pub(crate) unsafe extern "thiscall" fn compare_construct_transfer_rules(this: usize, rule: u32, nation: i32, continent: i32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, i32, i32, u32, u32) -> usize>(IDX_CONSTRUCT_TRANSFER_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_transfer_rules", this, || r = o(this, rule, nation, continent, a4, a5), |s| {
        construct_transfer_rules(s, rule, nation, continent, a4, a5);
    });
    r
}

/// Whether a club may sign a player: refuses a foreign player when the squad already holds the foreign limit (0x14), a
/// non-EU player in a European nation when it holds the non-EU limit (0x15), and any signing outside the windows (9).
///
/// `TRANSFER_RULES::can_sign_player(club, player, _a3, date, reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_SIGN_PLAYER`. The limits are `transfer_rules::FOREIGN_PLAYER_LIMIT` and
/// `transfer_rules::NON_EU_PLAYER_LIMIT`, with two exceptions by the club: a Turkish club (`KEY_NATION_TURKEY`) outside
/// the Turkish Premier Division (`KEY_CLUB_COMP_TURKISH_PREMIER_DIVISION`, or without a division) has a foreign limit
/// of 0; a Spanish club (`KEY_NATION_SPAIN`) has a non-EU limit of 4 in the First Division, 3 in the Second and 0
/// elsewhere. A player foreign to the club's nation (`exe::database_is_staff_foreign(player, nation, 1)`), with a limit
/// other than 0xff: when the squad's foreign players reach the limit (`squad_count_reaches`), reason 0x14 and 0. In a
/// rule set whose nation (`transfer_rules::NATION_ID`) is in Europe (`KEY_CONTINENT_EUROPE`), a foreign player who is
/// not an EU national (`exe::database_is_staff_eu_national(player, club nation)`), with a non-EU limit other than
/// 0xff: when the squad's foreign non-EU players reach it, reason 0x15 and 0. Then the windows
/// (`date_in_transfer_window`): outside them, reason 9 and 0; otherwise 1. `_a3` is not read.
/// Defect of the original: the squad count asks `database_is_staff_eu_national` with nation 0 instead of the club's
/// nation, unlike the check of the player being signed.
/// Original: `TRANSFER_RULES::can_sign_player` (0x8e8560, transfer_offer.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn transfer_rules_can_sign_player(this: usize, club: usize, player: usize, _a3: u32, date: usize, reason: *mut u16) -> u32 {
    let club = Club(club);
    let mut non_eu_limit = read_u8(this + transfer_rules::NON_EU_PLAYER_LIMIT) as i8;
    let mut foreign_limit = read_u8(this + transfer_rules::FOREIGN_PLAYER_LIMIT) as i8;
    let nation = read_u32(club.nation().addr());
    let division = club.division().addr();
    let in_division = |key: usize| division != 0 && read_u32(division) == read_u32(key);
    if nation == read_u32(KEY_NATION_TURKEY) && !in_division(KEY_CLUB_COMP_TURKISH_PREMIER_DIVISION) {
        foreign_limit = 0;
    } else if nation == read_u32(KEY_NATION_SPAIN) {
        non_eu_limit = if in_division(KEY_CLUB_COMP_SPANISH_FIRST_DIVISION) {
            4
        } else if in_division(KEY_CLUB_COMP_SPANISH_SECOND_DIVISION) {
            3
        } else {
            0
        };
    }
    let foreign = |p: usize| exe::database_is_staff_foreign(p, club.nation().addr(), 1) != 0;
    if player != 0 && foreign(player) && foreign_limit != -1 && squad_count_reaches(club, foreign_limit, foreign) {
        covered!("sx21_1 foreign limit");
        if !reason.is_null() {
            *reason = 0x14; // sx21_1: the foreign limit
        }
        return 0;
    }
    let rules_nation = Nation(read_usize(this + transfer_rules::NATION_ID));
    let continent = if !rules_nation.is_null() { rules_nation.continent() } else { 0 };
    if continent != 0 && read_u32(continent) == read_u32(KEY_CONTINENT_EUROPE) && player != 0 && foreign(player)
        && exe::database_is_staff_eu_national(player, club.nation().addr()) == 0 && non_eu_limit != -1
        && squad_count_reaches(club, non_eu_limit, |p| foreign(p) && exe::database_is_staff_eu_national(p, 0usize) == 0) {
        covered!("sx21_1 non-EU limit");
        if !reason.is_null() {
            *reason = 0x15;
        }
        return 0;
    }
    if date_in_transfer_window(this, date) {
        return 1;
    }
    covered!("sx21_1 sign outside the window");
    if !reason.is_null() {
        *reason = 9;
    }
    0
}

/// Comparer for `transfer_rules_can_sign_player`.
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_can_sign_player(this: usize, club: usize, player: usize, a3: u32, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, usize, *mut u16) -> u32>(IDX_TRANSFER_RULES_CAN_SIGN_PLAYER);
    compare_rule_check("transfer_rules_can_sign_player", reason, || o(this, club, player, a3, date, reason), || transfer_rules_can_sign_player(this, club, player, a3, date, reason), || format!("rules {:#x}, club {:#x}, player {:#x}", this, club, player))
}

/// Whether a club may take part in an offer: refuses when the move would leave the club with more foreign players than
/// the foreign limit (0x14), and a buying club outside the windows (9).
///
/// `TRANSFER_RULES::can_make_offer(offer, club, date, reason)`, the vtable slot `transfer_rules_vtable::CAN_MAKE_OFFER`.
/// The limit is `transfer_rules::FOREIGN_PLAYER_LIMIT`, 0 for a Turkish club (`KEY_NATION_TURKEY`) outside the Turkish
/// Premier Division. The players the move brings in, foreign to the club's nation (`exe::database_is_staff_foreign(p,
/// nation, 1)`): as the buyer (`offer.buyer_club_id()` = the club's id), the target (`offer.target_staff_id()`) counts 1,
/// and any foreign exchange player in the offer (`offer.exchange_players()`, walked with `exe::llist_get_next` from its
/// head) skips the check; as the seller, the foreign exchange players count, less 1 when the target is foreign, and
/// none skips the check. With a positive count, the squad (`club.squad()`, no id check) is counted on top of it, the
/// others starting at minus the count: as soon as the total passes the limit, reason 0x14 and 0; the scan stops when
/// the others pass 50 - limit. Then, for the buyer only, the windows (`date_in_transfer_window`): outside them,
/// reason 9 and 0; otherwise 1.
/// Original: `TRANSFER_RULES::can_make_offer` (0x8e8800, transfer_offer.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn transfer_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let club = Club(club);
    let offer = Offer(offer);
    let mut limit = read_u8(this + transfer_rules::FOREIGN_PLAYER_LIMIT) as i8;
    let division = club.division().addr();
    if read_u32(club.nation().addr()) == read_u32(KEY_NATION_TURKEY) && (division == 0 || read_u32(division) != read_u32(KEY_CLUB_COMP_TURKISH_PREMIER_DIVISION)) {
        limit = 0;
    }
    let foreign = |p: usize| exe::database_is_staff_foreign(p, club.nation().addr(), 1) != 0;
    let buyer = read_usize(club.addr()) == offer.buyer_club_id();
    let list = offer.exchange_players().addr();
    // the exchange players in the offer: Some(foreign) for each, from the head
    let next = || {
        let d = exe::llist_get_next(list);
        if d == 0 { None } else { Some(foreign(staff_at(read_i32(d) as isize).addr())) }
    };
    let mut count: i8 = 0;
    let mut check = true;
    if buyer {
        if foreign(staff_at(offer.target_staff_id() as isize).addr()) {
            count = 1;
        }
        if list != 0 {
            write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
            while let Some(f) = next() {
                if f {
                    check = false; // a foreign exchange player skips the limit
                    break;
                }
            }
        }
    } else if list == 0 {
        check = false;
    } else {
        write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
        while let Some(f) = next() {
            if f {
                count = count.wrapping_add(1);
            }
        }
        if count == 0 {
            check = false;
        } else if foreign(staff_at(offer.target_staff_id() as isize).addr()) {
            count = count.wrapping_sub(1);
        }
    }
    if check && count > 0 {
        let mut others = count.wrapping_neg();
        for k in 0..50usize {
            let p = club.squad(k);
            if p != 0 && foreign(p) {
                count = count.wrapping_add(1);
            } else {
                others = others.wrapping_add(1);
            }
            if count > limit || others as i32 > 0x32 - limit as i32 {
                break;
            }
        }
        if count > limit {
            covered!("sx21_1 offer over the foreign limit");
            if !reason.is_null() {
                *reason = 0x14; // sx21_1: offer over the foreign limit
            }
            return 0;
        }
    }
    if read_usize(club.addr()) != offer.buyer_club_id() || date_in_transfer_window(this, date) {
        return 1;
    }
    covered!("sx21_1 offer outside the window");
    if !reason.is_null() {
        *reason = 9;
    }
    0
}

/// Comparer for `transfer_rules_can_make_offer` (the walk of the exchange list moves only its cursor, reset first).
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_can_make_offer(this: usize, offer: usize, club: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, *mut u16) -> u32>(IDX_TRANSFER_RULES_CAN_MAKE_OFFER);
    compare_rule_check("transfer_rules_can_make_offer", reason, || o(this, offer, club, date, reason), || transfer_rules_can_make_offer(this, offer, club, date, reason), || format!("rules {:#x}, offer {:#x}, club {:#x}", this, offer, club))
}

/// Why a player may not play a match under the base rules, or 0: a contract of type 5 (3) and the loan restrictions
/// against the clubs of the match (10 and 11).
///
/// `TRANSFER_RULES::get_ineligibility_code(player, fixture)`, the vtable slot
/// `transfer_rules_vtable::GET_INELIGIBILITY_CODE`, and the base answer of the countries' own versions. Unless
/// `transfer_rules::SKIP_CONTRACT_TYPE_5_INELIGIBILITY` is set, a match that is neither reserve nor minor
/// (`exe::comp_is_reserve_or_minor_comp` on `G_RESERVE_COMP`) nor friendly (`exe::friendly_is_friendly_competition` on
/// `G_FRIENDLY`), with the fixture's `competition()`: a player whose contract (`exe::contract_manager_get_contract`)
/// has type 5 (`contract_type()` & 0x3f) gives 3. Then a player on loan (`exe::contract_manager_get_loan_contract`):
/// not in a national team's match (`exe::database_is_national_team` of the home club), and only when his current club
/// (`club_job()`) plays the match. When the loan's byte +0x1c is 0 [inference: may play in every competition], a
/// competition that is neither of the club's divisions (`division()`, `last_division()`) nor friendly nor reserve or
/// minor gives 10. When the loan's byte +0x1d is 0 [inference: may play against his own club], a match against the
/// club that owns him (the club of his contract, kept in `G_CONTRACT_LOOKUP_RESULT`) gives 11. Otherwise 0.
/// Original: `TRANSFER_RULES::get_ineligibility_code` (0x8e8a60, transfer_offer.cpp, thiscall, ret 8, al).
pub(crate) unsafe extern "thiscall" fn transfer_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let game = Fixture(fixture);
    let comp = || game.competition().addr();
    let reserve = |c: usize| exe::comp_is_reserve_or_minor_comp(read_usize(G_RESERVE_COMP), c) != 0;
    let friendly = |c: usize| exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), c) != 0;
    let contract = || exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), player);
    if read_u32(this + transfer_rules::SKIP_CONTRACT_TYPE_5_INELIGIBILITY) == 0 && !reserve(comp()) && !friendly(comp())
        && contract() != 0 && Contract(contract()).contract_type() & 0x3f == 5 {
        covered!("sx21_2 contract type 5");
        return 3; // sx21_2: contract type 5
    }
    let lc = exe::contract_manager_get_loan_contract(read_usize(G_CONTRACT_MANAGER), player);
    if lc == 0 || exe::database_is_national_team(game.home_club().addr()) != 0 {
        return 0;
    }
    let club = Staff(player).club_job();
    if club != game.home_club() && club != game.away_club() {
        return 0;
    }
    if read_u8(lc + 0x1c) == 0 { // the loan may not play in other competitions [inference]
        let c = comp();
        if c != club.division().addr() && c != club.last_division().addr() && !friendly(c) && !reserve(comp()) {
            covered!("sx21_2 loan outside the club's leagues");
            return 0xa;
        }
    }
    if read_u8(lc + 0x1d) != 0 { // the loan may play against his own club [inference]
        return 0;
    }
    if game.home_club().addr() == game_club_of_contract(game_get_contract_and_store(player)).addr()
        || game.away_club().addr() == game_club_of_contract(game_get_contract_and_store(player)).addr() {
        covered!("sx21_2 loan against his own club");
        return 0xb; // sx21_2: against the owning club
    }
    0
}

/// Comparer for `transfer_rules_get_ineligibility_code`: the code (al) and `G_CONTRACT_LOOKUP_RESULT`, side by side.
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_TRANSFER_RULES_GET_INELIGIBILITY_CODE);
    let (ro, rr, equal, mo, mr) = crate::comparison::side_by_side(&[(G_CONTRACT_LOOKUP_RESULT, 4)], || o(this, player, fixture), || transfer_rules_get_ineligibility_code(this, player, fixture));
    SCOREBOARD.record(equal && ro as u8 == rr as u8, || format!("transfer_rules_get_ineligibility_code(player {:#x}, fixture {:#x}) original={} {:x?} rust={} {:x?}", player, fixture, ro as u8, mo, rr as u8, mr));
    ro
}

/// Days from today to the close of the transfer window open today, or 365 when none is open.
///
/// `TRANSFER_RULES::get_days_until_window_closes()`, from the transfer window news of the transfer manager. The first
/// window of the table (+4, count +8) that holds today (`exe::transfer_window_contains_date` with `G_CURRENT_DATE`):
/// its closing date (the second 6-byte date of the window, `exe::transfer_window_get_date`) in this year
/// (`G_CURRENT_DATE_YEAR`); when that date is after yesterday (`exe::date_sub_days` of today by 1, compared by year,
/// then by day of the year), the closing date of this year, otherwise of next year; the days from today to it
/// (`exe::date_days_since` on the closing date). Without an open window, 365 (in ax).
/// Original: `TRANSFER_RULES::get_days_until_window_closes` (0x8e8ed0, transfer_offer.cpp, thiscall, ret 0, ax).
pub(crate) unsafe extern "thiscall" fn transfer_rules_get_days_until_window_closes(this: usize) -> u32 {
    let n = read_u8(this + 8) as i8;
    let window = (0..(n.max(0) as usize)).map(|k| read_usize(this + 4) + k * 12).find(|&w| exe::transfer_window_contains_date(this, G_CURRENT_DATE, w) != 0);
    let Some(w) = window else {
        return 0x16d; // sx21_2: no window open: 365
    };
    let year = read_u16(G_CURRENT_DATE_YEAR) as u32;
    let (mut close, mut yesterday, mut target) = ([0u8; 8], [0u8; 8], [0u8; 8]);
    let c = exe::transfer_window_get_date(w + 6, close.as_mut_ptr() as usize, year);
    let (close_day, close_year) = (read_i16(c), read_u16(c + 2));
    let y = exe::date_sub_days(G_CURRENT_DATE, yesterday.as_mut_ptr() as usize, 1);
    let after = close_year > read_u16(y + 2) || (close_year == read_u16(y + 2) && close_day > read_i16(y));
    covered!("sx21_2 days to the close");
    let d = exe::transfer_window_get_date(w + 6, target.as_mut_ptr() as usize, if after { year } else { year + 1 }); // sx21_2: next year's close
    exe::date_days_since(d, read_u32(G_CURRENT_DATE), read_u32(G_CURRENT_DATE_LEAP)) as u32
}

/// Comparer for `transfer_rules_get_days_until_window_closes`: the days (ax) of both.
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_get_days_until_window_closes(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_TRANSFER_RULES_GET_DAYS_UNTIL_WINDOW_CLOSES)(this);
    let c = transfer_rules_get_days_until_window_closes(this);
    SCOREBOARD.record(r as u16 == c as u16, || format!("transfer_rules_get_days_until_window_closes(rules {:#x}) original={} rust={}", this, r as u16, c as u16));
    r
}

/// Destroys a transfer rules object: the base vtable back and the window table freed.
///
/// `TRANSFER_RULES::~TRANSFER_RULES()`: the vtable 0x970458 and, when the window table (+4) exists, `exe::crt_free` of
/// it (the pointer is left as it was).
/// Original: `TRANSFER_RULES::~TRANSFER_RULES` (0x8e8540, transfer_offer.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn destroy_transfer_rules(this: usize) {
    covered!("sx21_2 rules destroyed");
    write_u32(this, 0x970458);
    let t = read_usize(this + 4);
    if t != 0 {
        exe::crt_free(t);
    }
}

/// Comparer for `destroy_transfer_rules`: only the original (it frees memory).
pub(crate) unsafe extern "thiscall" fn compare_destroy_transfer_rules(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DESTROY_TRANSFER_RULES)(this)
}

/// Posts the transfer deadline news item (0xfb2) of a window to the managers the rule set covers.
///
/// `TRANSFER_RULES::post_deadline_news(window, kind, year)`, the vtable slot `transfer_rules_vtable::POST_DEADLINE_NEWS`,
/// from the transfer manager's window news. The window's date in `year` (`exe::transfer_window_get_date`); a local news
/// item 0xfb2 (`news_item_fns`) with slot 0 the rule number (+9), 1 the kind (the deadline state: 0 passed, 1 today, 2
/// in a week, 3 lifted), 2 the window number (+1 of the window), 3 the date's day of the year, 4 its year, 5 the nation
/// id (-1 without a nation). Sent to the managers of the nation's clubs (`exe::news_send_to_nation_club_managers`),
/// else of the continent (`exe::news_send_to_continent_managers`, `transfer_rules::CONTINENT_ID`), else to all
/// managers (`exe::news_send_to_all_managers`).
/// Original: `TRANSFER_RULES::post_deadline_news` (0x8e9080, transfer_offer.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn transfer_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    covered!("sx21_3 deadline news");
    let mut date = [0u8; 8];
    exe::transfer_window_get_date(window, date.as_mut_ptr() as usize, year);
    let (build, set) = news_item_fns();
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    build(n, 0xfb2, 0);
    set(n, 0, read_u8(this + 9) as i8 as u32);
    set(n, 1, kind as u8 as i8 as u32);
    set(n, 2, read_u8(window + 1) as i8 as u32);
    set(n, 3, read_i16(date.as_ptr() as usize) as u32);
    set(n, 4, read_u16(date.as_ptr() as usize + 2) as u32);
    let nation = read_usize(this + transfer_rules::NATION_ID);
    set(n, 5, if nation != 0 { read_u32(nation) } else { u32::MAX });
    send_rules_news(this, n);
}

/// Comparer for `transfer_rules_post_deadline_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_TRANSFER_RULES_POST_DEADLINE_NEWS)(this, window, kind, year)
}

/// Writes the transfer deadline headline, or with `story` the story naming the nation's clubs, into a news text.
///
/// `TRANSFER_RULES::write_deadline_news_text(news, story, text)`, the vtable slot
/// `transfer_rules_vtable::WRITE_DEADLINE_NEWS_TEXT`, and the base text of the countries' own versions. The deadline
/// state is the news item's slot 1 (`exe::newsitem_get_slot`). The story (`story` set): the format for the state (0
/// 0x98a020 passed, 1 0x989f20 today, 2 0x989e70 in a week, 3 0x98a148 lifted) with the nationality adjective of the
/// nation in slot 5 (`format_with_nationality`). The headline: "Transfer deadline" (0xa9e3a0), "Transfer deadline
/// today" (0xa9e388), "Transfer deadline in one week" (0xa9e368) or "Transfer deadline lifted" (0xa9e34c). Either goes
/// from the shared buffer into the text (`exe::text_set_string`); another state writes nothing. The rule set is not
/// read.
/// Original: `TRANSFER_RULES::write_deadline_news_text` (0x8e91b0, transfer_offer.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn transfer_rules_write_deadline_news_text(_this: usize, news: usize, story: u32, text: usize) {
    let state = exe::newsitem_get_slot(news, 1) as u8;
    if story != 0 {
        let nation = exe::newsitem_get_slot(news, 5);
        let fmt = match state {
            0 => 0x98a020,
            1 => 0x989f20,
            2 => 0x989e70, // sx21_3: the story a week before
            3 => 0x98a148,
            _ => return,
        };
        covered!("sx21_3 deadline story");
        format_with_nationality(fmt, nation);
    } else {
        let fmt = match state {
            0 => 0xa9e3a0,
            1 => 0xa9e388,
            2 => 0xa9e368, // sx21_3: the headline a week before
            3 => 0xa9e34c,
            _ => return,
        };
        covered!("sx21_3 deadline headline");
        let sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
        sprintf(BACKGROUND_TEXT, fmt);
    }
    exe::text_set_string(text, BACKGROUND_TEXT as *const u8);
}

/// Comparer for `transfer_rules_write_deadline_news_text` (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_transfer_rules_write_deadline_news_text(this: usize, news: usize, story: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_TRANSFER_RULES_WRITE_DEADLINE_NEWS_TEXT);
    compare_text_writer(text, || o(this, news, story, text), |t| transfer_rules_write_deadline_news_text(this, news, story, t), || format!("transfer_rules_write_deadline_news_text(rules {:#x}, story {})", this, story));
}

/// Builds an empty transfer offer: its due date and no lists.
///
/// `TRANSFER_OFFER::TRANSFER_OFFER()`: the Date at `offer::DUE_DATE` (`exe::date_date_54a110`), then the rival offer list
/// (+0) and `offer::EXCHANGE_PLAYERS` (+4) at 0. Returns the offer.
/// Original: `TRANSFER_OFFER::TRANSFER_OFFER` (0x8e5680, transfer_offer.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn construct_transfer_offer(this: usize) -> usize {
    let this = Offer(this);
    covered!("sx21_33 empty offer");
    exe::date_date_54a110(this.addr() + offer::DUE_DATE); // sx21_33: the due date
    write_u32(this.addr(), 0); // the rival offer list
    write_u32(this.addr() + offer::EXCHANGE_PLAYERS, 0); // sx21_33: no exchange players
    this.addr()
}

/// Comparer for `construct_transfer_offer`: side by side over the lists and the due date.
pub(crate) unsafe extern "thiscall" fn compare_construct_transfer_offer(this: usize) -> usize {
    let this = Offer(this);
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_CONSTRUCT_TRANSFER_OFFER);
    let (ro, rr, equal, mo, mr) = crate::comparison::side_by_side(&[(this.addr(), 8), (this.addr() + offer::DUE_DATE, 8)], || o(this.addr()), || construct_transfer_offer(this.addr()));
    SCOREBOARD.record(equal && ro == rr, || format!("construct_transfer_offer(offer {:#x}) original={:x?} rust={:x?}", this.addr(), mo, mr));
    ro
}

/// The sum of an offer's two clause amounts, counting only positive ones.
///
/// `TRANSFER_OFFER::get_clause_total()`: `offer.appearance_fee()` when above 0 plus `offer.international_fee()` when above
/// 0.
/// Original: `TRANSFER_OFFER::get_clause_total` (0x8e7ef0, transfer_offer.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn transfer_offer_get_clause_total(this: usize) -> i32 {
    covered!("sx21_33 clause total");
    let o = Offer(this);
    let (a, b) = (o.appearance_fee() as i32, o.international_fee() as i32);
    (if a > 0 { a } else { 0 }) + if b > 0 { b } else { 0 } // sx21_33: only positive clauses
}

/// Comparer for `transfer_offer_get_clause_total`: the value of both.
pub(crate) unsafe extern "thiscall" fn compare_transfer_offer_get_clause_total(this: usize) -> i32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_TRANSFER_OFFER_GET_CLAUSE_TOTAL)(this);
    let c = transfer_offer_get_clause_total(this);
    SCOREBOARD.record(r == c, || format!("transfer_offer_get_clause_total(offer {:#x}) original={} rust={}", this, r, c));
    r
}

/// The contract talks status of a player in an offer: the target's, or an exchange player's; 4 when he is not in it.
///
/// `TRANSFER_OFFER::get_player_talks_status(player_id)`: the target (`offer.target_staff_id()`): when the offer is
/// withdrawn (`offer.status()` 3), `offer::TERMS_STATE` becomes 4 (collapsed) first; returns `offer.terms_state()`.
/// Otherwise the exchange player with that id (`offer.exchange_players()`, walked with `exe::llist_get_next` from the
/// head): his `exchange_player::TERMS_STATE`; none: 4.
/// Original: `TRANSFER_OFFER::get_player_talks_status` (0x8e7f10, transfer_offer.cpp, thiscall, ret 4, al).
pub(crate) unsafe extern "thiscall" fn transfer_offer_get_player_talks_status(this: usize, player: u32) -> u32 {
    let o = Offer(this);
    if player as usize == o.target_staff_id() {
        if o.status() == 3 {
            covered!("sx21_33 withdrawn offer talks collapse");
            o.set_terms_state(4); // sx21_33: the talks collapse
        }
        return o.terms_state() as u32;
    }
    let list = o.exchange_players().addr();
    if list != 0 {
        write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
        loop {
            let d = exe::llist_get_next(list);
            if d == 0 {
                break;
            }
            if read_u32(d) == player {
                return read_u8(d + exchange_player::TERMS_STATE) as u32;
            }
        }
    }
    4
}

/// Comparer for `transfer_offer_get_player_talks_status`: the status (al) and the terms byte, side by side.
pub(crate) unsafe extern "thiscall" fn compare_transfer_offer_get_player_talks_status(this: usize, player: u32) -> u32 {
    let this = Offer(this);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_TRANSFER_OFFER_GET_PLAYER_TALKS_STATUS);
    let (ro, rr, equal, mo, mr) = crate::comparison::side_by_side(&[(this.addr() + offer::TERMS_STATE, 1)], || o(this.addr(), player), || transfer_offer_get_player_talks_status(this.addr(), player));
    SCOREBOARD.record(equal && ro as u8 == rr as u8, || format!("transfer_offer_get_player_talks_status(offer {:#x}, player {}) original={} {:x?} rust={} {:x?}", this.addr(), player, ro as u8, mo, rr as u8, mr));
    ro
}

/// The exchange list entry of an offer for a player, or 0 when he is not part of it.
///
/// `TRANSFER_OFFER::find_exchange_player(player)`: the entries of `offer.exchange_players()` (walked with
/// `exe::llist_get_next` from the head) whose id (+0) is the player's (`[player]`); none or no list: 0.
/// Original: `TRANSFER_OFFER::find_exchange_player` (0x8e82f0, transfer_offer.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn transfer_offer_find_exchange_player(this: usize, player: usize) -> usize {
    let list = Offer(this).exchange_players().addr();
    if list == 0 {
        return 0;
    }
    write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
    loop {
        let d = exe::llist_get_next(list);
        if d == 0 {
            return 0;
        }
        if read_u32(d) == read_u32(player) { // sx21_34: the entry of this player
            covered!("sx21_34 exchange player found");
            return d;
        }
    }
}

/// Comparer for `transfer_offer_find_exchange_player`: the entry of both.
pub(crate) unsafe extern "thiscall" fn compare_transfer_offer_find_exchange_player(this: usize, player: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_TRANSFER_OFFER_FIND_EXCHANGE_PLAYER)(this, player);
    let c = transfer_offer_find_exchange_player(this, player);
    SCOREBOARD.record(r == c, || format!("transfer_offer_find_exchange_player(offer {:#x}, player {:#x}) original={:#x} rust={:#x}", this, player, r, c));
    r
}

/// An offer's total worth: the fee, the clauses, the sell-on share and the exchange players.
///
/// `TRANSFER_OFFER::get_total_value(fee_only, no_exchange, valued, with_sell_on)`: the fee (`offer.fee()`); without
/// `fee_only`, the positive clauses (`offer.appearance_fee()`, `offer.international_fee()`) and, with `with_sell_on` and a
/// positive `offer.sell_on_percent()`, that share of the target's `staff::VALUE` (divided by 100, toward zero). Without
/// `no_exchange`, each exchange player (`offer.exchange_players()`, from the head): with `valued`, the contract manager's
/// valuation (`exe::contract_manager_calc_player_value(.., target, 0, 0, -1, 0)`); otherwise his `staff::VALUE`.
/// Defect of the original: with `valued`, each exchange player adds the valuation of the target, not his own.
/// Original: `TRANSFER_OFFER::get_total_value` (0x8e7a70, transfer_offer.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn transfer_offer_get_total_value(this: usize, fee_only: u32, no_exchange: u32, valued: u32, with_sell_on: u32) -> i32 {
    let o = Offer(this);
    let target = staff_at(o.target_staff_id() as isize);
    let mut total = o.fee() as i32;
    if fee_only == 0 {
        let (a, b) = (o.appearance_fee() as i32, o.international_fee() as i32);
        if a > 0 {
            total = total.wrapping_add(a);
        }
        if b > 0 {
            total = total.wrapping_add(b);
        }
        let share = o.sell_on_percent() as i8;
        if share > 0 && with_sell_on != 0 {
            covered!("sx21_34 sell-on share");
            total = total.wrapping_add((target.value() as i32).wrapping_mul(share as i32) / 100); // sx21_34: the sell-on share
        }
    }
    let list = o.exchange_players().addr();
    if list != 0 && no_exchange == 0 {
        write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
        loop {
            let d = exe::llist_get_next(list);
            if d == 0 {
                break;
            }
            covered!("sx21_34 exchange player worth");
            total = total.wrapping_add(if valued != 0 {
                exe::contract_manager_calc_player_value(read_usize(G_CONTRACT_MANAGER), target, 0usize, 0, -1, 0)
            } else {
                read_i32(staff_at(read_i32(d) as isize).addr() + staff::VALUE)
            });
        }
    }
    total
}

/// Comparer for `transfer_offer_get_total_value`: the value of both.
pub(crate) unsafe extern "thiscall" fn compare_transfer_offer_get_total_value(this: usize, fee_only: u32, no_exchange: u32, valued: u32, with_sell_on: u32) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32) -> i32>(IDX_TRANSFER_OFFER_GET_TOTAL_VALUE);
    let (r, c, _, _, _) = crate::comparison::side_by_side(&crate::rng::STATE_REGIONS, || o(this, fee_only, no_exchange, valued, with_sell_on), || transfer_offer_get_total_value(this, fee_only, no_exchange, valued, with_sell_on));
    SCOREBOARD.record(r == c, || format!("transfer_offer_get_total_value(offer {:#x}, {}, {}, {}, {}) original={} rust={}", this, fee_only, no_exchange, valued, with_sell_on, r, c));
    r
}

/// Destroys a transfer offer: it leaves the rival offer list shared by the player's offers (freeing it when it was the
/// last one) and frees its exchange player list.
///
/// `TRANSFER_OFFER::~TRANSFER_OFFER()`: the rival list (+0): with one entry, emptied (`exe::llist_clear`) and freed
/// (`exe::crt_operator_delete`); otherwise the offer's slot (`offer::SLOT_INDEX`) is taken out of it
/// (`exe::llist_remove`). Then `offer.exchange_players()`, when present, emptied and freed.
/// Original: `TRANSFER_OFFER::~TRANSFER_OFFER` (0x8e5710, transfer_offer.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn destroy_transfer_offer(this: usize) {
    let this = Offer(this);
    covered!("sx21_34 offer destroyed");
    let rivals = read_usize(this.addr());
    if rivals != 0 {
        if read_u16(rivals + llist::COUNT) == 1 {
            exe::llist_clear(rivals);
            exe::crt_operator_delete(rivals);
        } else {
            exe::llist_remove(rivals, this.addr() + offer::SLOT_INDEX);
        }
    }
    let list = this.exchange_players().addr();
    if list != 0 {
        exe::llist_clear(list);
        exe::crt_operator_delete(list);
    }
}

/// Comparer for `destroy_transfer_offer`: only the original (it frees memory).
pub(crate) unsafe extern "thiscall" fn compare_destroy_transfer_offer(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DESTROY_TRANSFER_OFFER)(this)
}

/// Resets an offer as a cash bid of `fee` by `club` for `player`; between clubs of the same division, a famous player
/// may hear of it (one chance in 20).
///
/// `TRANSFER_OFFER::init_transfer_offer(player, club, fee)`. Without a player or a club: the transfer_offer.cpp line
/// 0x4b1 box and nothing else. `offer::PLAYER_AWARE`: 1 when the player's club (the club of his contract, kept in
/// `G_CONTRACT_LOOKUP_RESULT`) is in the bidding club's `division()`, `exe::utils_random(20)` draws 0 and his
/// `current_reputation()` is above 7000; otherwise 0. Then: no lists (+0, `offer::EXCHANGE_PLAYERS`), the buyer
/// (`offer::BUYER_CLUB_ID`) and target (`offer::TARGET_STAFF_ID`) ids, `offer::APPEARANCE_GAMES` and
/// `offer::INTERNATIONAL_GAMES` 10, `offer::JOB_TYPE` 0xb, `offer::NEGOTIATION_INDEX` and `offer::SERIAL` -1,
/// `offer::FEE`, the low nibble of `offer::COMPLETION_TIMING` cleared, and `offer::OFFER_TYPE`, both clause amounts,
/// `offer::SELL_ON_PERCENT`, `offer::INSTALMENTS`, `offer::STATUS`, `offer::TERMS_STATE`, `offer::RESPONSE_ROUND` and
/// `offer::PRE_CONTRACT` at 0.
/// Original: `TRANSFER_OFFER::init_transfer_offer` (0x8e78f0, transfer_offer.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn init_transfer_offer(this: usize, player: usize, club: usize, fee: u32) {
    let this = Offer(this);
    if player == 0 || club == 0 {
        show_error_at(0xa9e318, 0x4b1);
        return;
    }
    let o = this;
    let seller = game_club_of_contract(game_get_contract_and_store(player));
    let mut aware = 0;
    if seller.addr() != 0 && game_club_of_contract(game_get_contract_and_store(player)).division().addr() == Club(club).division().addr()
        && exe::utils_random(0x14) == 0 && Staff(player).player().current_reputation() > 0x1b58 { // sx21_35: a famous player
        covered!("sx21_35 the player hears of the bid");
        aware = 1;
    }
    o.set_player_aware(aware);
    write_u32(this.addr(), 0); // the rival offer list
    write_u32(this.addr() + offer::EXCHANGE_PLAYERS, 0);
    o.set_buyer_club_id(read_usize(club));
    o.set_target_staff_id(read_usize(player));
    o.set_appearance_games(0xa);
    o.set_international_games(0xa); // sx21_35: ten games for each clause
    o.set_job_type(0xb);
    o.set_negotiation_index(usize::MAX);
    o.set_serial(usize::MAX);
    o.set_fee(fee as usize);
    o.set_offer_type(0);
    o.set_appearance_fee(0);
    o.set_international_fee(0);
    o.set_sell_on_percent(0);
    o.set_instalments(0);
    o.set_status(0);
    o.set_terms_state(0);
    o.set_response_round(0);
    o.set_pre_contract(0);
    o.set_completion_timing(o.completion_timing() & 0xf0);
}

/// Comparer for `init_transfer_offer`: side by side over the 0x41-byte offer, `G_CONTRACT_LOOKUP_RESULT` and the random
/// generator.
pub(crate) unsafe extern "thiscall" fn compare_init_transfer_offer(this: usize, player: usize, club: usize, fee: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32)>(IDX_INIT_TRANSFER_OFFER);
    let mut regions = vec![(this, 0x41usize), (G_CONTRACT_LOOKUP_RESULT, 4)];
    regions.extend_from_slice(&crate::rng::STATE_REGIONS);
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, player, club, fee), || init_transfer_offer(this, player, club, fee));
    SCOREBOARD.record(equal, || format!("init_transfer_offer(offer {:#x}, player {:#x}, club {:#x}, fee {}) original={:x?} rust={:x?}", this, player, club, fee, mo, mr));
}

/// Whether `date` falls inside one of the rule set's transfer windows (`exe::transfer_window_contains_date` on each
/// 12-byte window of the table at +4, count at +8). A rule set without windows (count 0) allows any date; a negative
/// count (never seen) refuses.
pub(crate) unsafe fn date_in_transfer_window(this: usize, date: usize) -> bool {
    let n = read_u8(this + 8) as i8;
    for k in 0..(n.max(0) as usize) {
        if exe::transfer_window_contains_date(this, date, read_usize(this + 4) + k * 12) != 0 {
            return true;
        }
    }
    n == 0
}

/// Counts the squad (the 50 slots of `club.squad()`) for `can_sign_player`: a player with an id below `G_STAFF_COUNT`
/// for whom `counted` holds adds to the count, anyone else to the others. True as soon as the count reaches `limit`;
/// the scan stops once the others pass 50 - `limit`.
pub(crate) unsafe fn squad_count_reaches(club: Club, limit: i8, counted: impl Fn(usize) -> bool) -> bool {
    let (mut count, mut others) = (0i8, 0i8);
    for k in 0..50usize {
        let p = club.squad(k);
        if p != 0 && read_i32(p) < read_i32(G_STAFF_COUNT) && counted(p) {
            count = count.wrapping_add(1);
        } else {
            others = others.wrapping_add(1);
        }
        if count == limit {
            return true;
        }
        if others as i32 > 0x32 - limit as i32 {
            break;
        }
    }
    count == limit
}

/// Side-by-side comparer of a transfer rule check with a reason (`can_sign_player`, `can_make_offer`): the return,
/// the reason word and `G_CONTRACT_LOOKUP_RESULT`.
pub(crate) unsafe fn compare_rule_check(name: &str, reason: *mut u16, o: impl FnOnce() -> u32, r: impl FnOnce() -> u32, what: impl Fn() -> String) -> u32 {
    let mut regions = vec![(G_CONTRACT_LOOKUP_RESULT, 4usize)];
    if !reason.is_null() {
        regions.push((reason as usize, 2));
    }
    let (ro, rr, equal, mo, mr) = crate::comparison::side_by_side(&regions, o, r);
    SCOREBOARD.record(equal && ro == rr, || format!("{}({}) original={} {:x?} rust={} {:x?}", name, what(), ro, mo, rr, mr));
    ro
}

/// Sends a rule set's news item: to the managers of its nation's clubs, else of its continent, else to all.
pub(crate) unsafe fn send_rules_news(this: usize, n: usize) {
    let nation = read_usize(this + transfer_rules::NATION_ID);
    let continent = read_usize(this + transfer_rules::CONTINENT_ID);
    if nation != 0 {
        exe::news_send_to_nation_club_managers(read_usize(G_NEWS), n, nation);
    } else if continent != 0 {
        exe::news_send_to_continent_managers(read_usize(G_NEWS), n, continent);
    } else {
        exe::news_send_to_all_managers(read_usize(G_NEWS), n);
    }
}

/// Writes into the shared buffer (0xde1f64) the format `fmt` with the nationality adjective (form 2, 100 bytes,
/// `exe::nation_get_nationality_adjective`) of the nation with index `nation` (`G_NATION_TABLE`).
pub(crate) unsafe fn format_with_nationality(fmt: usize, nation: u32) {
    let text: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let mut adjective = [0u8; 100];
    let record = read_usize(G_NATION_TABLE).wrapping_add((nation as usize).wrapping_mul(nation::SIZE));
    exe::nation_get_nationality_adjective(record, adjective.as_mut_ptr() as usize, 100, 2);
    text(BACKGROUND_TEXT, fmt, 100, 100, adjective.as_ptr());
}
