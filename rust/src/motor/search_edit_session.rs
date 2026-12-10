use super::*;

/// Builds a search edit session for the current human manager, copying his ten saved searches from the scout manager.
///
/// `SearchEditSession::SearchEditSession(list)` (thiscall, ret 4), from the search screen (0x8085a0): the two blocks of
/// 10 searches built (`exe::crt_vector_constructor_iterator` with `PLAYER_SEARCH::PLAYER_SEARCH`), the result list
/// (`LLIST::LLIST`); the current search is `list` (0..9) or else the manager's selected list (`get_selected_list` of
/// `G_SCOUT_MANAGER`); each working search k copied from the manager's search k (`session_saved_search`) and not
/// changed; nothing changed, no undo, the results not fresh. Returns the session.
/// Original: `SearchEditSession::SearchEditSession` (0x8041c0, search_edit_session.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn new_search_edit_session(this: usize, list: u32) -> usize {
    exe::crt_vector_constructor_iterator(this + SESSION_SEARCHES, 0x2b0, 10, FN_SEARCH_CONSTRUCT, FN_SEARCH_DESTRUCT);
    exe::crt_vector_constructor_iterator(this + SESSION_UNDO + 1, 0x2b0, 10, FN_SEARCH_CONSTRUCT, FN_SEARCH_DESTRUCT);
    exe::new_llist(this + SESSION_RESULTS);
    let k = list as i8;
    write_i8(this, if (0..10).contains(&k) { k } else { get_selected_list(read_usize(G_SCOUT_MANAGER), 0) as i8 }); // sx19b_8: the current search
    for k in 0..10 {
        search_assign(session_search(this, SESSION_SEARCHES, k), session_saved_search(k as i8));
        write_u32(this + SESSION_CHANGED + k * 4, 0);
    }
    write_u32(this + SESSION_ANY_CHANGED, 0);
    write_u32(this + SESSION_HAS_UNDO, 0);
    write_u32(this + SESSION_RESULTS_FRESH, 0);
    this
}

/// Comparer for `new_search_edit_session`: it builds the searches (allocating), so only the original runs; checked
/// afterwards: the current search, no changes, no undo, the results not fresh.
pub(crate) unsafe extern "thiscall" fn compare_new_search_edit_session(this: usize, list: u32) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_NEW_SEARCH_EDIT_SESSION)(this, list);
    let k = list as i8;
    let current = read_i8(this);
    let ok = r == this && (!(0..10).contains(&k) || current == k) && (0..10).all(|i| read_u32(this + SESSION_CHANGED + i * 4) == 0)
        && read_u32(this + SESSION_ANY_CHANGED) == 0 && read_u32(this + SESSION_HAS_UNDO) == 0 && read_u32(this + SESSION_RESULTS_FRESH) == 0;
    SCOREBOARD.record(ok, || format!("SearchEditSession::SearchEditSession (search screen, list {}): current {}", k, current));
    r
}

/// Saves the working criteria as an undo copy, then reloads the current search from the scout manager and recomputes
/// the changed flag.
///
/// `SearchEditSession::revert_current_slot()` (thiscall), from the search screen (0x80fda4, 0x811ef7): the undo snapshot
/// (`session_take_undo`); the current search copied back from the manager's search (`session_saved_search`) and not
/// changed; "anything changed" again from the 10 flags; the results not fresh. Returns 1.
/// Original: `SearchEditSession::revert_current_slot` (0x8042e0, search_edit_session.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn revert_current_slot(this: usize) -> u32 {
    session_take_undo(this);
    let current = read_i8(this);
    search_assign(session_current_search(this), session_saved_search(current));
    write_u32(this.wrapping_add(SESSION_CHANGED).wrapping_add((current as isize as usize).wrapping_mul(4)), 0);
    let any = (0..10).any(|k| read_u32(this + SESSION_CHANGED + k * 4) != 0);
    write_u32(this + SESSION_ANY_CHANGED, any as u32); // sx19b_8: anything still changed
    write_u32(this + SESSION_RESULTS_FRESH, 0);
    1
}

/// Comparer for `revert_current_slot`: only the original runs; checked afterwards: the current search not changed, the
/// undo taken, the results not fresh.
pub(crate) unsafe extern "thiscall" fn compare_revert_current_slot(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_REVERT_CURRENT_SLOT)(this);
    let k = read_i8(this) as isize as usize;
    let ok = r == 1 && read_u32(this.wrapping_add(SESSION_CHANGED).wrapping_add(k.wrapping_mul(4))) == 0
        && read_u32(this + SESSION_HAS_UNDO) == 1 && read_u32(this + SESSION_RESULTS_FRESH) == 0;
    SCOREBOARD.record(ok, || format!("SearchEditSession::revert_current_slot (search screen, search {})", k as i8));
    r
}

/// Copies the assigned scout of every saved scout list into the matching working and undo search of the session.
///
/// `SearchEditSession::refresh_scout_assignments()` (thiscall), from the scout manager (0x7f7403, `sync_scout_lists`):
/// for each of the manager's 10 searches of type 4 (scouts), its scout (`get_scout`) goes to working search k and undo
/// search k (`PLAYER_SEARCH::set_scout`). Returns 1.
/// Original: `SearchEditSession::refresh_scout_assignments` (0x8043c0, search_edit_session.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn refresh_scout_assignments(this: usize) -> u32 {
    for k in 0..10usize {
        if read_u8(session_saved_search(k as i8) + player_search_fields::LIST_TYPE) == 4 {
            covered!("sx19b_8 scout refreshed");
            set_scout(session_search(this, SESSION_SEARCHES, k), get_scout(session_saved_search(k as i8)));
            set_scout(session_search(this, SESSION_UNDO + 1, k), get_scout(session_saved_search(k as i8)));
        }
    }
    1
}

/// Comparer for `refresh_scout_assignments`: the original runs, then the copy runs again on the same session (setting
/// the same scouts again changes nothing) and the 20 scouts must stay as the original left them.
pub(crate) unsafe extern "thiscall" fn compare_refresh_scout_assignments(this: usize) -> u32 {
    let ro = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_REFRESH_SCOUT_ASSIGNMENTS)(this);
    let after = session_scouts(this);
    let rr = refresh_scout_assignments(this);
    let again = session_scouts(this);
    SCOREBOARD.record(ro == rr && after == again, || format!("SearchEditSession::refresh_scout_assignments (scout lists): original {:?} rust {:?}", after, again));
    ro
}

/// Stores the current list index as the manager's selected list, then writes all ten working searches back into the
/// scout manager.
///
/// `SearchEditSession::save_all_slots()` (thiscall), from the search screen (0x812dda, 0x8131d5): `set_selected_list`
/// with the current search, and each working search k copied onto the manager's search k. Returns 1.
/// Original: `SearchEditSession::save_all_slots` (0x804450, search_edit_session.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn save_all_slots(this: usize) -> u32 {
    set_selected_list(read_usize(G_SCOUT_MANAGER), read_u8(this) as u32, 0);
    for k in 0..10usize {
        search_assign(session_saved_search(k as i8), session_search(this, SESSION_SEARCHES, k)); // sx19b_8: back to the manager
    }
    1
}

/// Comparer for `save_all_slots`: only the original runs (the searches are copied once); checked afterwards: the
/// manager's selected list is the current search.
pub(crate) unsafe extern "thiscall" fn compare_save_all_slots(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_SAVE_ALL_SLOTS)(this);
    let selected = get_selected_list(read_usize(G_SCOUT_MANAGER), 0);
    SCOREBOARD.record(r == 1 && selected == read_u8(this), || format!("SearchEditSession::save_all_slots (search screen): selected {} current {}", selected, read_u8(this)));
    r
}

/// Selects one of the ten searches as current and clears the result cache flag, or raises an assert for an index
/// outside 0 to 9.
///
/// `SearchEditSession::set_current_search(k)` (thiscall, ret 4), from the search screen (0x81056c, 0x810586): k (a
/// signed byte) in 0..9 becomes the current search and the results are not fresh; 1. Otherwise the original ("Error"
/// box, 0).
/// Original: `SearchEditSession::set_current_search` (0x8044a0, search_edit_session.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn set_current_search(this: usize, k: u32) -> u32 {
    let k8 = k as i8;
    if !(0..10).contains(&k8) {
        return original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_SET_CURRENT_SEARCH)(this, k); // the box
    }
    write_i8(this, k8);
    write_u32(this + SESSION_RESULTS_FRESH, 0);
    1
}

/// Comparer for `set_current_search`: only the original runs; checked afterwards: the current search and the results
/// not fresh.
pub(crate) unsafe extern "thiscall" fn compare_set_current_search(this: usize, k: u32) -> u32 {
    let ro = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_SET_CURRENT_SEARCH)(this, k);
    if (0..10).contains(&(k as i8)) {
        let ok = ro == 1 && read_i8(this) == k as i8 && read_u32(this + SESSION_RESULTS_FRESH) == 0;
        SCOREBOARD.record(ok, || format!("SearchEditSession::set_current_search (search screen, search {}): current {}", k as i8, read_i8(this)));
    }
    ro
}

/// Finds the search slot of type short list and asks it whether the player is on the list.
///
/// `SearchEditSession::is_player_on_short_list(person)` (thiscall, ret 4), from the scout manager (0x7f7585,
/// `is_player_shortlisted`) and the screens (0x80d7c3): the first working search of type 1 answers
/// (`contains_player`); none: 0.
/// Original: `SearchEditSession::is_player_on_short_list` (0x804540, search_edit_session.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn is_player_on_short_list(this: usize, person: usize) -> u32 {
    match session_short_list(this) {
        Some(k) => contains_player(session_search(this, SESSION_SEARCHES, k), person),
        None => 0,
    }
}

/// Comparer for `is_player_on_short_list`: side by side.
pub(crate) unsafe extern "thiscall" fn compare_is_player_on_short_list(this: usize, person: usize) -> u32 {
    let ro = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_IS_PLAYER_ON_SHORT_LIST)(this, person);
    let rr = is_player_on_short_list(this, person);
    SCOREBOARD.record(ro == rr, || format!("SearchEditSession::is_player_on_short_list (person {}): original {} rust {}", read_i32(person), ro, rr));
    ro
}

/// Takes an undo snapshot, adds the player to the short list slot and marks that slot as changed.
///
/// `SearchEditSession::add_player_to_short_list(person)` (thiscall, ret 4), from the scout manager (0x7f76a8,
/// `add_to_shortlist`): the first working search of type 1 (none: 0): the undo snapshot, the player added
/// (`PLAYER_SEARCH::add_player`, the answer ignored), that search and the session changed, the results not fresh; 1.
/// Original: `SearchEditSession::add_player_to_short_list` (0x804590, search_edit_session.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn add_player_to_short_list(this: usize, person: usize) -> u32 {
    short_list_change(this, person, FN_PLAYER_SEARCH_ADD)
}

/// Comparer for `add_player_to_short_list`.
pub(crate) unsafe extern "thiscall" fn compare_add_player_to_short_list(this: usize, person: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_ADD_PLAYER_TO_SHORT_LIST)(this, person);
    compare_short_list_change(this, person, r, 1, "add_player_to_short_list");
    r
}

/// Takes an undo snapshot, removes the player from the short list slot and marks that slot as changed, or returns 0
/// when no short list slot exists.
///
/// `SearchEditSession::remove_player_from_short_list(person)` (thiscall, ret 4), from the scout manager (0x7f7ad8,
/// `remove_from_shortlist`): as `add_player_to_short_list`, with `PLAYER_SEARCH::remove_player`.
/// Original: `SearchEditSession::remove_player_from_short_list` (0x804670, search_edit_session.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn remove_player_from_short_list(this: usize, person: usize) -> u32 {
    short_list_change(this, person, FN_PLAYER_SEARCH_REMOVE)
}

/// Comparer for `remove_player_from_short_list`.
pub(crate) unsafe extern "thiscall" fn compare_remove_player_from_short_list(this: usize, person: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_REMOVE_PLAYER_FROM_SHORT_LIST)(this, person);
    compare_short_list_change(this, person, r, 0, "remove_player_from_short_list");
    r
}

/// Takes an undo snapshot and clears the lock password of the current search when one is set, then marks the search
/// as changed.
///
/// `SearchEditSession::unlock_current_search()` (thiscall), from the search screen (0x80f60f, 0x80f65a): with a
/// password (the first byte of the current search's +0x139), the undo snapshot, the password emptied, the current search
/// and the session changed. Returns 1.
/// Original: `SearchEditSession::unlock_current_search` (0x804750, search_edit_session.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn unlock_current_search(this: usize) -> u32 {
    if read_u8(session_current_search(this) + player_search_fields::PASSWORD) != 0 { // the search's password
        session_take_undo(this);
        write_u8(session_current_search(this) + player_search_fields::PASSWORD, 0);
        session_mark_changed(this, read_i8(this) as isize as usize);
    }
    1
}

/// Comparer for `unlock_current_search`: only the original runs; checked afterwards: no password left.
pub(crate) unsafe extern "thiscall" fn compare_unlock_current_search(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_UNLOCK_CURRENT_SEARCH)(this);
    let left = read_u8(session_current_search(this) + player_search_fields::PASSWORD);
    SCOREBOARD.record(r == 1 && left == 0, || format!("SearchEditSession::unlock_current_search (search screen): password byte {:#x}", left));
    r
}

/// Takes an undo snapshot and writes the current manager's password into the current search when it has none, then
/// marks it changed.
///
/// `SearchEditSession::lock_current_search()` (thiscall), from the search screen (0x80f616, 0x80f661): without a
/// password (the first byte of +0x139), the undo snapshot, `PLAYER_SEARCH::set_password` with 0 (the manager's own) and
/// the search and the session changed. Returns 1.
/// Original: `SearchEditSession::lock_current_search` (0x804810, search_edit_session.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn lock_current_search(this: usize) -> u32 {
    if read_u8(session_current_search(this) + player_search_fields::PASSWORD) == 0 { // the search's password
        change_current_search(this, false, || { current_search_call(this, FN_SEARCH_SET_PASSWORD, 0); });
    }
    1
}

/// Comparer for `lock_current_search`: only the original runs; checked afterwards: an unlocked search got its change
/// recorded.
pub(crate) unsafe extern "thiscall" fn compare_lock_current_search(this: usize) -> u32 {
    let unlocked = read_u8(session_current_search(this) + player_search_fields::PASSWORD) == 0;
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_LOCK_CURRENT_SEARCH)(this);
    if unlocked {
        compare_current_search_change(this, r, false, "lock_current_search");
    }
    r
}

/// Takes an undo snapshot, then points the current scout list at a nation, region, competition, youth or next
/// opposition target and marks it changed.
///
/// `SearchEditSession::set_search_scope(a, b, c, d, e)` (thiscall, ret 0x14), from the search screen (0x80ec4b,
/// 0x80ed86, 0x80edc9, 0x80edf8, 0x80ee37): the undo snapshot, `PLAYER_SEARCH::start_scout_assignment` with the five
/// arguments, the search and the session changed (the results stay as they are). Returns 1.
/// Original: `SearchEditSession::set_search_scope` (0x8048e0, search_edit_session.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn set_search_scope(this: usize, a: u32, b: u32, c: u32, d: u32, e: u32) -> u32 {
    change_current_search(this, false, || {
        let f: unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> u32 = core::mem::transmute(FN_SEARCH_START_SCOUT_ASSIGNMENT);
        f(session_current_search(this), a, b, c, d, e); // sx19b_9: the scout's target
    })
}

/// Comparer for `set_search_scope`.
pub(crate) unsafe extern "thiscall" fn compare_set_search_scope(this: usize, a: u32, b: u32, c: u32, d: u32, e: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> u32>(IDX_SET_SEARCH_SCOPE)(this, a, b, c, d, e);
    compare_current_search_change(this, r, false, "set_search_scope");
    r
}

/// Takes an undo snapshot, recalls the scout of the current search by clearing its scout assignment and marks that
/// search as changed.
///
/// `SearchEditSession::reset_scout_fields()` (thiscall), from the search screen (0x80ee5d): the undo snapshot,
/// `PLAYER_SEARCH::clear_scout_assignment`, the search and the session changed. Returns 1.
/// Original: `SearchEditSession::reset_scout_fields` (0x8049a0, search_edit_session.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn reset_scout_fields(this: usize) -> u32 {
    change_current_search(this, false, || {
        let f: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(FN_SEARCH_CLEAR_SCOUT_ASSIGNMENT);
        f(session_current_search(this));
    })
}

/// Comparer for `reset_scout_fields`.
pub(crate) unsafe extern "thiscall" fn compare_reset_scout_fields(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_RESET_SCOUT_FIELDS)(this);
    compare_current_search_change(this, r, false, "reset_scout_fields");
    r
}

/// Returns the result list of the current search and refreshes it once through the player search code when the cache
/// flag is clear.
///
/// `SearchEditSession::get_current_results(&list, &outside_own_squad, order)` (thiscall, ret 0xc), from the search
/// screen (0x808e47): the list is the session's (`SESSION_RESULTS`); when the results are not fresh, the current
/// search fills it (`PLAYER_SEARCH::get_result_list` with the list, the session's flag `SESSION_OUTSIDE_OWN_SQUAD` and
/// the order), the count it saw goes to `SESSION_RESULTS_SEEN` and the results are fresh. The flag is handed out and
/// the count returned.
/// Original: `SearchEditSession::get_current_results` (0x804a40, search_edit_session.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn get_current_results(this: usize, list: *mut usize, outside_own_squad: *mut u32, order: u32) -> u32 {
    *list = this + SESSION_RESULTS;
    if read_u32(this + SESSION_RESULTS_FRESH) == 0 {
        covered!("sx19b_9 results refreshed");
        let f: unsafe extern "thiscall" fn(usize, usize, usize, u32) -> u32 = core::mem::transmute(FN_SEARCH_GET_RESULT_LIST);
        write_u32(this + SESSION_RESULTS_SEEN, f(session_current_search(this), this + SESSION_RESULTS, this + SESSION_OUTSIDE_OWN_SQUAD, order));
        write_u32(this + SESSION_RESULTS_FRESH, 1);
    }
    *outside_own_squad = read_u32(this + SESSION_OUTSIDE_OWN_SQUAD);
    read_u32(this + SESSION_RESULTS_SEEN) // sx19b_9: the results seen
}

/// Comparer for `get_current_results`: with fresh results it only reads, so both run side by side; otherwise only the
/// original runs (the list is refilled once) and the results must be fresh afterwards.
pub(crate) unsafe extern "thiscall" fn compare_get_current_results(this: usize, list: *mut usize, outside_own_squad: *mut u32, order: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, *mut usize, *mut u32, u32) -> u32>(IDX_GET_CURRENT_RESULTS);
    let fresh = read_u32(this + SESSION_RESULTS_FRESH) != 0;
    let ro = o(this, list, outside_own_squad, order);
    let (lo, fo) = (*list, *outside_own_squad);
    if fresh {
        let (mut lr, mut fr) = (0usize, 0u32);
        let rr = get_current_results(this, &mut lr, &mut fr, order);
        SCOREBOARD.record(ro == rr && lo == lr && fo == fr, || format!("SearchEditSession::get_current_results (search screen): original {} {:#x} {} rust {} {:#x} {}", ro, lo, fo, rr, lr, fr));
    } else {
        SCOREBOARD.record(read_u32(this + SESSION_RESULTS_FRESH) == 1 && lo == this + SESSION_RESULTS, || format!("SearchEditSession::get_current_results (search screen): fresh {} list {:#x}", read_u32(this + SESSION_RESULTS_FRESH), lo));
    }
    ro
}

/// Takes an undo snapshot, removes the player from the current search's result list, marks it changed and clears the
/// result cache.
///
/// `SearchEditSession::remove_player_from_current_search(person)` (thiscall, ret 4), from the search screen (0x8100b4):
/// the undo snapshot, `PLAYER_SEARCH::remove_player`, the search and the session changed, the results not fresh.
/// Returns 1.
/// Original: `SearchEditSession::remove_player_from_current_search` (0x804ab0, search_edit_session.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn remove_player_from_current_search(this: usize, person: usize) -> u32 {
    change_current_search(this, true, || { current_search_call(this, FN_PLAYER_SEARCH_REMOVE, person); })
}

/// Comparer for `remove_player_from_current_search`.
pub(crate) unsafe extern "thiscall" fn compare_remove_player_from_current_search(this: usize, person: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_REMOVE_PLAYER_FROM_CURRENT_SEARCH)(this, person);
    compare_current_search_change(this, r, true, "remove_player_from_current_search");
    r
}

/// Takes an undo snapshot, empties the result list of the current search, marks it changed and clears the result
/// cache.
///
/// `SearchEditSession::clear_current_results(relink)` (thiscall, ret 4), from the search screen (0x80fdd2): the undo
/// snapshot, `PLAYER_SEARCH::clear_results` with the argument, the search and the session changed, the results not
/// fresh. Returns 1.
/// Original: `SearchEditSession::clear_current_results` (0x804b60, search_edit_session.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn clear_current_results(this: usize, relink: u32) -> u32 {
    change_current_search(this, true, || { current_search_call(this, FN_SEARCH_CLEAR_RESULTS, relink as usize); })
}

/// Comparer for `clear_current_results`: as the other changes, plus no results left.
pub(crate) unsafe extern "thiscall" fn compare_clear_current_results(this: usize, relink: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_CLEAR_CURRENT_RESULTS)(this, relink);
    compare_current_search_change(this, r, true, "clear_current_results");
    let left = read_u32(session_current_search(this) + player_search_fields::RESULT_COUNT);
    SCOREBOARD.record(left == 0, || format!("SearchEditSession::clear_current_results (search screen): {} results left", left));
    r
}

/// Takes an undo snapshot, copies a 0x99-byte filter block into the current search, clears its cached count and marks
/// it changed.
///
/// `SearchEditSession::set_current_filters(filters)` (thiscall, ret 4), from the search filter screen (0x8186df): the
/// undo snapshot, the 0x99 bytes of `filters` onto the current search's filters (+0x1fa), its cached count (+0x2a4) 0,
/// the search and the session changed, the results not fresh.
/// Original: `SearchEditSession::set_current_filters` (0x804c10, search_edit_session.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn set_current_filters(this: usize, filters: usize) {
    change_current_search(this, true, || {
        let s = session_current_search(this);
        core::ptr::copy(filters as *const u8, (s + search_filters_fields::FILTERS) as *mut u8, 0x99); // sx19b_9: the filters (+0x1fa)
        write_u32(s + player_search_fields::UNUSED_2A4, 0); // the cached count
    });
}

/// Comparer for `set_current_filters`: as the other changes, plus the filters equal to the block.
pub(crate) unsafe extern "thiscall" fn compare_set_current_filters(this: usize, filters: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_SET_CURRENT_FILTERS)(this, filters);
    compare_current_search_change(this, 1, true, "set_current_filters");
    let s = session_current_search(this);
    let same = (0..0x99).all(|k| read_u8(s + search_filters_fields::FILTERS + k) == read_u8(filters + k)) && read_u32(s + player_search_fields::UNUSED_2A4) == 0;
    SCOREBOARD.record(same, || "SearchEditSession::set_current_filters (search filter screen): the filters differ from the block".to_string());
}

/// Takes an undo snapshot and loads a search file into the current search, adding it to recent files, or restores the
/// snapshot when loading fails.
///
/// `SearchEditSession::load_search_file(file)` (thiscall, ret 4), from the search screen (0x80f214, 0x80ff28,
/// 0x8123fd): the undo snapshot; `PLAYER_SEARCH::load_from_file` (file, 1) answering: the search and the session
/// changed, the results not fresh, the file in the recent files (`HUMAN_MANAGER::add_recent_file`) and 1. Failing:
/// everything back from the undo block (current, searches, flags, "anything changed"), no undo, the results not fresh,
/// and 0.
/// Original: `SearchEditSession::load_search_file` (0x804cd0, search_edit_session.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn load_search_file(this: usize, file: usize) -> u32 {
    session_take_undo(this);
    let load: unsafe extern "thiscall" fn(usize, usize, u32) -> u32 = core::mem::transmute(FN_SEARCH_LOAD_FROM_FILE);
    if load(session_current_search(this), file, 1) != 0 {
        session_mark_changed(this, current_index(this));
        write_u32(this + SESSION_RESULTS_FRESH, 0);
        let recent: unsafe extern "thiscall" fn(usize, usize, u32, u32) = core::mem::transmute(FN_SESSION_ADD_RECENT_FILE);
        recent(read_usize(G_HUMAN_MANAGER), file, 0, 2);
        return 1;
    }
    covered!("sx19b_9 load undone");
    write_u8(this, read_u8(this + SESSION_UNDO));
    for k in 0..10 {
        search_assign(session_search(this, SESSION_SEARCHES, k), session_search(this, SESSION_UNDO + 1, k));
        write_u32(this + SESSION_CHANGED + k * 4, read_u32(this + SESSION_UNDO + SESSION_CHANGED + k * 4));
    }
    write_u32(this + SESSION_ANY_CHANGED, read_u32(this + SESSION_UNDO + SESSION_ANY_CHANGED));
    write_u32(this + SESSION_HAS_UNDO, 0); // sx19b_9: the undo spent
    write_u32(this + SESSION_RESULTS_FRESH, 0);
    0
}

/// Comparer for `load_search_file`: it reads the file once, so only the original runs; checked afterwards: loaded, the
/// change recorded; failed, no undo left.
pub(crate) unsafe extern "thiscall" fn compare_load_search_file(this: usize, file: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_LOAD_SEARCH_FILE)(this, file);
    if r != 0 {
        compare_current_search_change(this, r, true, "load_search_file");
    } else {
        SCOREBOARD.record(read_u32(this + SESSION_HAS_UNDO) == 0, || "SearchEditSession::load_search_file (search screen): failed and the undo is still held".to_string());
    }
    r
}

/// Saves the current search to a file, with an optional temporary lock owner, then clears the undo flag and adds the
/// file to recent files.
///
/// `SearchEditSession::save_current_search(file, owner)` (thiscall, ret 8), from the search screen (0x80f626,
/// 0x8116d6): the manager's name on the search (`PLAYER_SEARCH::set_manager_name` with 0); with an owner, his password
/// set for the save (`set_password`) and taken off after it (0); `PLAYER_SEARCH::save_to_file` (file, 1). Failing: 0.
/// Saved: no undo, the file in the recent files, 1.
/// Original: `SearchEditSession::save_current_search` (0x804e10, search_edit_session.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn save_current_search(this: usize, file: usize, owner: usize) -> u32 {
    current_search_call(this, FN_SEARCH_SET_MANAGER_NAME, 0);
    let save: unsafe extern "thiscall" fn(usize, usize, u32) -> u32 = core::mem::transmute(FN_SEARCH_SAVE_TO_FILE);
    let saved = if owner != 0 {
        current_search_call(this, FN_SEARCH_SET_PASSWORD, owner);
        let r = save(session_current_search(this), file, 1);
        current_search_call(this, FN_SEARCH_SET_PASSWORD, 0);
        r
    } else {
        save(session_current_search(this), file, 1)
    };
    if saved == 0 {
        return 0;
    }
    write_u32(this + SESSION_HAS_UNDO, 0);
    let recent: unsafe extern "thiscall" fn(usize, usize, u32, u32) = core::mem::transmute(FN_SESSION_ADD_RECENT_FILE);
    recent(read_usize(G_HUMAN_MANAGER), file, 0, 2);
    1
}

/// Comparer for `save_current_search`: it writes the file once, so only the original runs; checked afterwards: saved,
/// no undo left.
pub(crate) unsafe extern "thiscall" fn compare_save_current_search(this: usize, file: usize, owner: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_SAVE_CURRENT_SEARCH)(this, file, owner);
    SCOREBOARD.record(r == 0 || read_u32(this + SESSION_HAS_UNDO) == 0, || "SearchEditSession::save_current_search (search screen): saved and the undo is still held".to_string());
    r
}

/// Search k of a session block (the working one at `SESSION_SEARCHES`, the undo one at `SESSION_UNDO` + 1).
pub(crate) fn session_search(s: usize, block: usize, k: usize) -> usize {
    s + block + k * 0x2b0
}

/// The session's current search (the working search of the signed byte at +0).
pub(crate) unsafe fn session_current_search(s: usize) -> usize {
    s.wrapping_add(SESSION_SEARCHES).wrapping_add((read_i8(s) as isize as usize).wrapping_mul(0x2b0))
}

/// One search copied onto another (`PLAYER_SEARCH::operator=`).
pub(crate) unsafe fn search_assign(destination: usize, source: usize) {
    let f: unsafe extern "thiscall" fn(usize, usize) -> usize = core::mem::transmute(FN_PLAYER_SEARCH_ASSIGN);
    f(destination, source);
}

/// The scout manager's search k of the current human manager (`scout_record` of `G_SCOUT_MANAGER`).
pub(crate) unsafe fn session_saved_search(k: i8) -> usize {
    scout_record(read_usize(G_SCOUT_MANAGER), k, core::ptr::null())
}

/// Takes the undo snapshot: the current search, the 10 searches, their changed flags and the "anything changed" flag
/// copied to the undo block, which now holds one (`SESSION_HAS_UNDO` = 1).
pub(crate) unsafe fn session_take_undo(s: usize) {
    write_u8(s + SESSION_UNDO, read_u8(s));
    for k in 0..10 {
        search_assign(session_search(s, SESSION_UNDO + 1, k), session_search(s, SESSION_SEARCHES, k));
        write_u32(s + SESSION_UNDO + SESSION_CHANGED + k * 4, read_u32(s + SESSION_CHANGED + k * 4));
    }
    write_u32(s + SESSION_UNDO + SESSION_ANY_CHANGED, read_u32(s + SESSION_ANY_CHANGED));
    write_u32(s + SESSION_HAS_UNDO, 1);
}

/// Marks search k (default: the current one) as changed, and the session too.
pub(crate) unsafe fn session_mark_changed(s: usize, k: usize) {
    write_u32(s + SESSION_CHANGED + k * 4, 1);
    write_u32(s + SESSION_ANY_CHANGED, 1);
}

/// The first of the session's 10 searches of type 1 (the short list), as its index.
pub(crate) unsafe fn session_short_list(s: usize) -> Option<usize> {
    (0..10).find(|&k| read_u8(session_search(s, SESSION_SEARCHES, k) + player_search_fields::LIST_TYPE) == 1)
}

/// The scouts of the 10 working and undo searches (for the comparer).
pub(crate) unsafe fn session_scouts(s: usize) -> Vec<u32> {
    (0..10).flat_map(|k| [read_u32(session_search(s, SESSION_SEARCHES, k) + player_search_fields::SCOUT_ID),
        read_u32(session_search(s, SESSION_UNDO + 1, k) + player_search_fields::SCOUT_ID)]).collect()
}

/// The short list change shared by `add_player_to_short_list` and `remove_player_from_short_list`.
pub(crate) unsafe fn short_list_change(s: usize, person: usize, f: usize) -> u32 {
    let Some(k) = session_short_list(s) else {
        return 0;
    };
    session_take_undo(s);
    let f: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(f);
    f(session_search(s, SESSION_SEARCHES, k), person);
    session_mark_changed(s, k); // sx19b_8: the short list changed
    write_u32(s + SESSION_RESULTS_FRESH, 0);
    1
}

/// Comparer of a short list change: only the original runs; checked afterwards: the answer is whether there is a short
/// list, the change recorded and the player on (or off) the list.
pub(crate) unsafe fn compare_short_list_change(this: usize, person: usize, r: u32, on: u32, name: &str) {
    let ok = match session_short_list(this) {
        Some(k) => r == 1 && session_change_recorded(this, k) && is_player_on_short_list(this, person) == on,
        None => r == 0,
    };
    SCOREBOARD.record(ok, || format!("SearchEditSession::{} (person {}): answered {}", name, read_i32(person), r));
}

/// A thiscall exe routine on the session's current search with one argument (ret 4).
pub(crate) unsafe fn current_search_call(s: usize, f: usize, a: usize) -> u32 {
    let f: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(f);
    f(session_current_search(s), a)
}

/// The current search's index as a flag index.
pub(crate) unsafe fn current_index(s: usize) -> usize {
    read_i8(s) as isize as usize
}

/// A change of the current search: the undo snapshot, the change, the search and the session marked changed and, with
/// `stale`, the results not fresh. Returns 1.
pub(crate) unsafe fn change_current_search(s: usize, stale: bool, change: impl FnOnce()) -> u32 {
    session_take_undo(s);
    change();
    session_mark_changed(s, current_index(s));
    if stale {
        write_u32(s + SESSION_RESULTS_FRESH, 0);
    }
    1
}

/// Comparer of a change of the current search: only the original runs; checked afterwards: the change recorded (and,
/// with `stale`, the results not fresh).
pub(crate) unsafe fn compare_current_search_change(s: usize, r: u32, stale: bool, name: &str) {
    let ok = r == 1 && session_change_recorded(s, current_index(s)) && (!stale || read_u32(s + SESSION_RESULTS_FRESH) == 0);
    SCOREBOARD.record(ok, || format!("SearchEditSession::{} (search screen, search {}): answered {}", name, read_i8(s), r));
}

/// Whether a change left search k marked changed and the undo snapshot taken (for the comparers).
pub(crate) unsafe fn session_change_recorded(s: usize, k: usize) -> bool {
    read_u32(s + SESSION_CHANGED + k * 4) == 1 && read_u32(s + SESSION_ANY_CHANGED) == 1 && read_u32(s + SESSION_HAS_UNDO) == 1
}

/// The search edit session (0x3638 bytes): the current search (signed byte +0) and the 10 working searches from +1
/// (0x2b0 bytes each), their changed flags (+0x1ae1, 10 dwords) and the "anything changed" flag (+0x1b09); the undo
/// copy of all that from +0x1b0d (current, searches +0x1b0e, flags +0x35ee, anything +0x3616) and whether it holds one
/// (+0x361a); the result list (LLIST +0x361e), the count of results seen (+0x362c), the "outside the own squad" flag
/// (+0x3630) and whether the results are fresh (+0x3634).
pub(crate) const SESSION_SEARCHES: usize = 1;

pub(crate) const SESSION_CHANGED: usize = 0x1ae1;

pub(crate) const SESSION_ANY_CHANGED: usize = 0x1b09;

pub(crate) const SESSION_UNDO: usize = 0x1b0d;

pub(crate) const SESSION_HAS_UNDO: usize = 0x361a;

pub(crate) const SESSION_RESULTS: usize = 0x361e;

pub(crate) const SESSION_RESULTS_SEEN: usize = 0x362c;

pub(crate) const SESSION_OUTSIDE_OWN_SQUAD: usize = 0x3630;

pub(crate) const SESSION_RESULTS_FRESH: usize = 0x3634;

/// `PLAYER_SEARCH::operator=` (0x7b7690): thiscall(destination, source), ret 4.
pub(crate) const FN_PLAYER_SEARCH_ASSIGN: usize = 0x7b7690;

/// `PLAYER_SEARCH::add_player` (0x7af720) and `remove_player` (0x7b1260): thiscall(search, person), ret 4.
pub(crate) const FN_PLAYER_SEARCH_ADD: usize = 0x7af720;

pub(crate) const FN_PLAYER_SEARCH_REMOVE: usize = 0x7b1260;

/// `PLAYER_SEARCH::PLAYER_SEARCH` (0x7ae390) and `~PLAYER_SEARCH` (0x7ae4f0), for the vector constructor.
pub(crate) const FN_SEARCH_CONSTRUCT: usize = 0x7ae390;

pub(crate) const FN_SEARCH_DESTRUCT: usize = 0x7ae4f0;

/// `PLAYER_SEARCH` routines the session calls on its current search (thiscall): `set_password` (0x7ae7d0, ret 4),
/// `set_manager_name` (0x7ae780, ret 4), `start_scout_assignment` (0x7ae9c0, ret 0x14), `clear_scout_assignment`
/// (0x7aee80), `clear_results` (0x7b14a0, ret 4), `get_result_list` (0x7af160, ret 0xc), `load_from_file` (0x7b2bf0,
/// ret 8) and `save_to_file` (0x7b3660, ret 8).
pub(crate) const FN_SEARCH_SET_PASSWORD: usize = 0x7ae7d0;

pub(crate) const FN_SEARCH_SET_MANAGER_NAME: usize = 0x7ae780;

pub(crate) const FN_SEARCH_START_SCOUT_ASSIGNMENT: usize = 0x7ae9c0;

pub(crate) const FN_SEARCH_CLEAR_SCOUT_ASSIGNMENT: usize = 0x7aee80;

pub(crate) const FN_SEARCH_CLEAR_RESULTS: usize = 0x7b14a0;

pub(crate) const FN_SEARCH_GET_RESULT_LIST: usize = 0x7af160;

pub(crate) const FN_SEARCH_LOAD_FROM_FILE: usize = 0x7b2bf0;

pub(crate) const FN_SEARCH_SAVE_TO_FILE: usize = 0x7b3660;

/// `HUMAN_MANAGER::add_recent_file` (0x5fcb60): thiscall(`G_HUMAN_MANAGER`, file, 0, 2), ret 0xc.
pub(crate) const FN_SESSION_ADD_RECENT_FILE: usize = 0x5fcb60;
