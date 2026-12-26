use super::*;

/// Returns dword d with its low 16 bits replaced by a (mimics the original's `mov ax, word` on a full register).
pub(crate) fn replace_low_word(d: usize, a: i16) -> u32 {
    ((d as u32) & 0xffff_0000) | a as u16 as u32
}

/// `this.on_friendly_fixture_cancelled(game, who)` (SEH frame for the local news item), called by the calendar
/// (`add_fixture`) and by the club screen: handles a cancelled friendly fixture.
///
/// A friendly of this competition (`.competition()` = +4): news item 8 (`exe::new_newsitem`) with `.home_club_id()`,
/// `.away_club_id()`, the day and the year, to the managers of the home and away clubs that did not cancel
/// (`exe::news_send_to_club_manager`); of another competition: that competition's tournament among those at
/// `friendly::TOURNAMENT_SLOTS` (0x69 bytes; index = competition byte − `friendly::FIRST_TOURNAMENT_COMP_ID`), if
/// flagged, is cancelled (`exe::friendly_cancel_tournament` with 0). A friendly of this competition with the slot list
/// (`friendly::SCHEDULED_SLOT_LIST`): the fixture's slot (`exe::friendly_find_scheduled_friendly_slot`) is freed
/// (`scheduled_friendly_slot::OPPONENT` = 0, `scheduled_friendly_slot::STATUS` = 0). A fixture without a round
/// (`.home_goals()` = 0xff): the national team one (`exe::database_is_national_team`) goes through
/// `exe::friendly_remove_national_fixture`, the club one only leaves the calendar
/// (`exe::fixture_manager_remove_fixture`).
/// Original: `Friendly::on_friendly_fixture_cancelled` (0x5c6570, friendly.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn on_friendly_fixture_cancelled(this: usize, game: usize, who: usize) {
    let game = Fixture(game);
    let comp = game.competition();
    if comp == Competition(read_usize(this + 4)) {
        covered!("cqg_10 cancelled friendly news");
        // 0x77bbe0: push 0; push 8; lea ecx -> thiscall; 0x785790: push v; push k; lea ecx -> thiscall, ret 8; 0x7861e0:
        // push club; push &news; mov ecx, [0xb7431c] -> thiscall, ret 8
        let mut news = [0u32; 0x38];
        let nt = news.as_mut_ptr() as usize;
        exe::new_newsitem(nt, 8, 0);
        exe::newsitem_set_slot(nt, (0) as u32 as i8, game.home_club_id() as u32);
        exe::newsitem_set_slot(nt, (1) as u32 as i8, game.away_club_id() as u32);
        exe::newsitem_set_slot(nt, (2) as u32 as i8, game.day() as u32);
        exe::newsitem_set_slot(nt, (3) as u32 as i8, game.year() as u32);
        let m = game.home_club();
        if who != m.addr() {
            exe::news_send_to_club_manager(read_usize(G_NEWS), nt, m);
        }
        let v = game.away_club();
        if who != v.addr() {
            exe::news_send_to_club_manager(read_usize(G_NEWS), nt, v);
        }
    } else if this.wrapping_add(0xb1) != 0 {
        let k = read_u8(comp.addr()).wrapping_sub(read_u8(this + friendly::FIRST_TOURNAMENT_COMP_ID)) as i8 as isize;
        let tournament = (this + friendly::TOURNAMENT_SLOTS).wrapping_add((k * 0x69) as usize);
        if read_usize(tournament) != 0 && tournament != 0 {
            covered!("cqg_10 tournament cancelled");
            // 0x5c8260: push 0; push torneio; mov ecx, this -> thiscall, ret 8
            exe::friendly_cancel_tournament(this, tournament, 0);
        }
    }
    if game.competition() == Competition(read_usize(this + 4)) && read_usize(this + friendly::SCHEDULED_SLOT_LIST) != 0 {
        // 0x5c6740: push +0x1c; push +0x20; push (dx = +0x28); push (ax = +0x2a); mov ecx, this -> thiscall, ret 0x10;
        // the registers carry in the high words what they already had (the pointer +0x14 and the +0x1c)
        let v = exe::friendly_find_scheduled_friendly_slot(this, replace_low_word(game.home_club().addr(), game.day() as i16), replace_low_word(game.competition().addr(), game.year() as i16), (game.away_club().addr() as u32) as usize, (game.home_club().addr() as u32) as usize);
        if v != 0 {
            covered!("cqg_10 friendly slot free");
            write_u32(v + scheduled_friendly_slot::OPPONENT, 0); // cqg10: the place stays free
            write_u8(v + scheduled_friendly_slot::STATUS, 0);
        }
    }
    if (game.home_goals() as u8) == 0xff { // cqg10: match without a round
        // 0x53b900: push; add esp, 4 -> cdecl; 0x5cb9e0: push jogo; mov ecx, this -> thiscall, ret 4; 0x5abc30: push
        // match; mov ecx, [0xae2a58] -> thiscall, ret 4
        if exe::database_is_national_team(game.home_club()) != 0 {
            exe::friendly_remove_national_fixture(this, game);
        } else {
            covered!("cqg_10 friendly outside the calendar");
            exe::fixture_manager_remove_fixture(read_usize(G_FIXTURE_MANAGER), game); // cqg10: the friendly leaves the calendar
        }
    }
}

/// Cancels a national team friendly (from `on_friendly_fixture_cancelled`; SEH frame for the local list and dates): the
/// national team's fixture on the previous day leaves the calendar, then the fixture itself leaves.
///
/// By the fixture flag (`.squad_rules()` & 0x300): 0x100 the national team is the home side (`.home_club()`), 0x200 the
/// first national team of its nation (`exe::database_get_national_u21_team`); with a valid id, its fixture on the
/// previous day (`exe::new_date`, `exe::date_sub_days` with 1, `exe::date_operator_3d`;
/// `exe::fixture_manager_find_fixtures` with the previous day at both ends) leaves the calendar
/// (`exe::fixture_manager_remove_fixture`). Then the fixture itself leaves.
/// Original: `friendly_cancel_national_fixture` (0x5cb9e0, friendly.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn friendly_cancel_national_fixture(this: usize, game: usize) {
    let game = Fixture(game);
    let _ = this;
    // 0x68d020 / 0x68d040 / 0x68d1b0: lea ecx, local -> thiscall; 0x5abc30: push match; mov ecx, [0xae2a58] -> thiscall,
    // ret 4; 0x53b4f0: push nation; add esp, 4 -> cdecl; 0x549ef0: push +0x28; push +0x2a; lea ecx -> thiscall, ret 8;
    // 0x54c8e0: push 1; push &output; lea ecx -> thiscall, ret 8; 0x417c10: push source; push &output; lea ecx ->
    // thiscall, ret 8; 0x5acbe0: 9 pushes; mov ecx, [0xae2a58] -> thiscall, ret 0x24
    let mut list = [0u8; 16];
    let l = Llist(list.as_mut_ptr() as usize);
    exe::new_llist(l);
    let mark = (game.squad_rules() as i16) as u16 & 0x300;
    let who = if mark == 0x100 {
        game.home_club()
    } else { Club(if mark == 0x200 {
        exe::database_get_national_u21_team(game.home_club().nation().addr())
    } else {
        0
    }) };
    if !who.is_null() && read_usize(who.addr()) as i32 != -1 {
        covered!("cqg_10 national team match the day before");
        let id = read_usize(who.addr()) as u32;
        let (mut d0, mut d1, mut d2) = ([0u8; 8], [0u8; 8], [0u8; 8]);
        let (p0, p1, p2) = (d0.as_mut_ptr() as usize, d1.as_mut_ptr() as usize, d2.as_mut_ptr() as usize);
        exe::new_date(p0, game.day() as u32, game.year() as u32);
        let v = exe::date_sub_days(p0, p1, 1); // cqg10: a véspera
        exe::date_operator_3d(p0, p2, v);
        let a = read_usize(p0) as u32;
        let b = read_u32(p0 + 2);
        ((exe::fixture_manager_find_fixtures(read_usize(G_FIXTURE_MANAGER), a, b, a, b, id, l, (-1) as i32 as u32, (-2) as i32 as u32, (-1) as i32 as u32) as u32) as i16);
        l.set_cursor(l.head());
        let item = exe::llist_get_next(l);
        if item != 0 {
            exe::fixture_manager_remove_fixture(read_usize(G_FIXTURE_MANAGER), item);
        }
    }
    exe::fixture_manager_remove_fixture(read_usize(G_FIXTURE_MANAGER), game);
    exe::drop_llist(l);
}

/// `this.cancel_tournament(tournament, without_owner)` (SEH frame for the local news item, dates and list), called by
/// the cancelled friendly (`on_friendly_fixture_cancelled`) and by the friendlies' day: cancels a friendly tournament.
///
/// Without a tournament, the box of line 0x10ad. If the tournament starts after a week ago (`exe::date_sub_days` with
/// 7), news item 0xb (the owner, the start day and year `tournament_slot::START_DATE`/+6) goes to the invited clubs
/// (`tournament_slot::INVITED_CLUBS`, 4) that did not refuse (`tournament_slot::INVITE_PENDING` = 1, except the owner)
/// and to the owner if `without_owner` is 0. The tournament leaves the pending list (`.pending_tournament_list()`,
/// `exe::llist_remove`). With the competition created (`tournament_slot::COMPETITION`): its fixtures from a week before
/// to 10 days after the start (`exe::fixture_manager_find_fixtures`): today's one becomes a friendly again
/// (`exe::fixture_manager_find_stored_fixture`: `.set_stage_index(stage_index::MAIN)`, `.set_competition` = the
/// friendlies competition, +0 = `KEY_CLUB_COMP_FRIENDLY`); the others leave the calendar
/// (`exe::fixture_manager_remove_fixture`) and, those with a round, come back as friendlies
/// (`exe::fixture_manager_insert_fixture`). The competition is destroyed (virtual +0 with 1) and
/// `tournament_slot::COMPETITION` = 0. The slot in the competitions table (`G_COMP_OBJECT_TABLE`,
/// `.first_tournament_comp_id()` + byte `tournament_slot::SLOT_INDEX`) and the owner (+0) are zeroed.
/// Original: `Friendly::cancel_tournament` (0x5c8260, friendly.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn cancel_tournament(this: usize, tournament: usize, without_owner: u32) {
    let this = Friendly(this);
    if tournament == 0 {
        show_error_at(0x9cd0a0, 0x10ad);
        return;
    }
    // 0x54c8e0 / 0x54c5b0: push n; push &output; mov ecx, date -> thiscall, ret 8; 0x68d020 / 0x68d040 / 0x68d1b0: lea ecx
    // (ou mov ecx, lista) -> thiscall; 0x68d1f0: push item; mov ecx, [this+0x34d0] -> thiscall, ret 4
    let mut d7 = [0u32; 2];
    let week = exe::date_sub_days(G_CURRENT_DATE, d7.as_mut_ptr() as usize, 7);
    let (dia7, ano7) = (read_i16(week), read_i16(week + 2) as u16);
    let start = tournament + tournament_slot::START_DATE;
    let (dia_i, ano_i) = (read_i16(start), read_i16(tournament + 6) as u16);
    if ano7 < ano_i || (ano7 == ano_i && dia7 < dia_i) {
        covered!("cqg_10 cancelled tournament news");
        // 0x77bbe0: push 0; push 0xb; lea ecx -> thiscall; 0x785790: push v; push k; lea ecx -> thiscall, ret 8;
        // 0x7861e0: push club; push &news; mov ecx, [0xb7431c] -> thiscall, ret 8
        let mut news = [0u32; 0x38];
        let nt = news.as_mut_ptr() as usize;
        exe::new_newsitem(nt, 0xb, 0);
        let owner = read_usize(tournament);
        exe::newsitem_set_slot(nt, (0) as u32 as i8, read_usize(owner) as u32);
        exe::newsitem_set_slot(nt, (1) as u32 as i8, read_i16(start) as i32 as u32);
        exe::newsitem_set_slot(nt, (2) as u32 as i8, read_u16(tournament + 6) as u32);
        for k in 0..4usize {
            let c = read_usize(tournament + tournament_slot::INVITED_CLUBS + k * 4);
            if c == 0 {
                continue;
            }
            if c == owner && without_owner != 0 {
                continue;
            }
            if read_u8(tournament + tournament_slot::INVITE_PENDING + k) == 1 && c != owner {
                continue;
            }
            exe::news_send_to_club_manager(read_usize(G_NEWS), nt, c);
        }
    }
    let pendentes = this.pending_tournament_list();
    if !pendentes.is_null() {
        pendentes.set_cursor(pendentes.head());
        let mut item = exe::llist_get_next(this.pending_tournament_list());
        while item != 0 {
            if tournament == read_usize(item) {
                exe::llist_remove(this.pending_tournament_list(), item);
                let p = this.pending_tournament_list();
                p.set_cursor(p.head());
            }
            item = exe::llist_get_next(this.pending_tournament_list());
        }
    }
    let (mut da, mut db) = ([0u8; 8], [0u8; 8]);
    let (pa, pb) = (da.as_mut_ptr() as usize, db.as_mut_ptr() as usize);
    exe::date_sub_days(start, pa, 7);
    exe::date_add_days(start, pb, 0xa);
    let mut list = [0u8; 16];
    let l = Llist(list.as_mut_ptr() as usize);
    exe::new_llist(l);
    let competition = read_usize(tournament + tournament_slot::COMPETITION);
    if competition != 0 {
        covered!("cqg_10 tournament competition undone");
        // 0x5acbe0: 9 pushes; mov ecx, [0xae2a58] -> thiscall, ret 0x24; 0x549ef0: push +0x28; push +0x2a; lea ecx ->
        // thiscall, ret 8; 0x5ac7a0 / 0x5abc30 / 0x5ab230: push match; mov ecx, [0xae2a58] -> thiscall, ret 4
        let id_comp = read_usize(read_usize(competition + 4)) as u32;
        ((exe::fixture_manager_find_fixtures(read_usize(G_FIXTURE_MANAGER), read_usize(pa) as u32, read_u32(pa + 2), read_usize(pb) as u32, read_u32(pb + 2), (-1) as i32 as u32, l, id_comp, (-2) as i32 as u32, (-1) as i32 as u32) as u32) as i16);
        l.set_cursor(l.head());
        let mut j = exe::llist_get_next(l);
        while j != 0 {
            let mut d = [0u8; 8];
            let pd = d.as_mut_ptr() as usize;
            exe::new_date(pd, read_u16(j + fixture::DAY) as u32, read_u16(j + fixture::YEAR) as u32);
            if read_i16(G_CURRENT_DATE_YEAR) == read_i16(pd + 2) && read_i16(G_CURRENT_DATE) == read_i16(pd) {
                let r = Fixture(exe::fixture_manager_find_stored_fixture(read_usize(G_FIXTURE_MANAGER), j));
                if !r.is_null() {
                    r.set_stage_index(stage_index::MAIN);
                    r.set_competition(Competition(read_usize(this.addr() + 4)));
                    write_usize(r.addr(), read_usize(KEY_CLUB_COMP_FRIENDLY));
                }
            } else {
                exe::fixture_manager_remove_fixture(read_usize(G_FIXTURE_MANAGER), j);
                if read_u8(j + fixture::HOME_GOALS) != 0xff {
                    write_u8(j + fixture::STAGE_INDEX, 0xff);
                    write_usize(j + fixture::COMPETITION, read_usize(this.addr() + 4));
                    write_usize(j, read_usize(KEY_CLUB_COMP_FRIENDLY));
                    exe::fixture_manager_insert_fixture(read_usize(G_FIXTURE_MANAGER), j);
                }
            }
            j = exe::llist_get_next(l);
        }
        let c = read_usize(tournament + tournament_slot::COMPETITION);
        if c != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(read_usize(read_usize(c)));
            // the virtual destructor (vtable +0): push 1; mov ecx, competition -> thiscall, ret 4
            destroy(c, 1);
        }
        write_usize(tournament + tournament_slot::COMPETITION, 0);
    }
    let k = (this.first_tournament_comp_id() as i32 + read_u8(tournament + tournament_slot::SLOT_INDEX) as i8 as i32) as usize;
    write_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add(k.wrapping_mul(4)), 0);
    write_usize(tournament, 0);
    exe::drop_llist(l);
}

/// The Friendly object's nation list q (array of lists at +0x34f6, indexed by nation id or sorted position).
pub(crate) unsafe fn nation_friendly_list(this: Friendly, q: usize) -> usize {
    read_usize(this.nation_lists().wrapping_add(q.wrapping_mul(4)))
}

/// The 4-byte values pointed to by each node of a LLIST, walking nodes without moving the cursor.
pub(crate) unsafe fn list_item_ids(list: usize) -> Vec<u32> {
    let mut v = Vec::new();
    if list == 0 {
        return v;
    }
    let mut in_the = read_usize(list + 2);
    while in_the != 0 {
        v.push(read_usize(read_usize(in_the)) as u32);
        in_the = read_usize(in_the + 6);
    }
    v
}

/// The comparer's dry run of `arrange_international_friendlies`: the nations used (the original routine's local vector), the lists before, and
/// what the copy would add to each one (list index, item).
#[derive(Clone)]
pub(crate) struct FriendlyComparerTrial {
    pub(crate) usadas: Vec<u8>,
    pub(crate) before: std::rc::Rc<Vec<Vec<u32>>>,
    pub(crate) new: Vec<Vec<u32>>,
}

/// The dry run's tape: the random draws the original routine made (n, answer), the next one, and whether an n did not
/// match.
///
/// It also holds the random draws from inside the routines the original calls in the friendly (`exe::database_get_national_team`, `add_friendly_match`,
/// `process_friendly_reply`), which the dry run skips.
pub(crate) static mut FRIENDLY_TAPE: (Vec<(i32, i32)>, usize, bool) = (Vec::new(), 0, false);

/// Dry-run RNG replacement: returns the next taped result if its n matches, else marks the tape broken and returns 0.
pub(crate) unsafe extern "C" fn tape_random(n: i32) -> i32 {
    let f = &mut *core::ptr::addr_of_mut!(FRIENDLY_TAPE);
    match f.0.get(f.1) {
        Some(&(m, r)) if m == n && !f.2 => {
            f.1 += 1;
            r
        }
        _ => {
            f.2 = true;
            0
        }
    }
}

/// True if the dry-run RNG tape was consumed exactly to its end without a mismatch.
pub(crate) unsafe fn tape_fully_consumed() -> bool {
    let f = &*core::ptr::addr_of!(FRIENDLY_TAPE);
    !f.2 && f.1 == f.0.len()
}

impl FriendlyComparerTrial {
    pub(crate) fn used(&self, id: usize) -> bool {
        self.usadas.get(id).is_some_and(|&b| b != 0)
    }
    pub(crate) fn usar(&mut self, id: usize) {
        if id >= self.usadas.len() {
            self.usadas.resize(id + 1, 0);
        }
        self.usadas[id] = 1;
    }
    pub(crate) fn por(&mut self, q: usize, item: u32) {
        if q >= self.new.len() {
            self.new.resize(q + 1, Vec::new());
        }
        self.new[q].push(item);
    }
    pub(crate) fn tem(&self, q: usize, item: u32) -> bool {
        self.before.get(q).is_some_and(|v| v.contains(&item)) || self.new.get(q).is_some_and(|v| v.contains(&item))
    }
}

/// For a fixture whose two clubs (+0x1c, +0x20) both have nations: marks both nations as used and adds each to the
/// other's friendly list (dry run: records only).
pub(crate) unsafe fn link_fixture_nations(this: usize, p: Fixture, usadas: usize, ens: Option<&mut FriendlyComparerTrial>) {
    let na = p.home_club().nation().addr();
    if na == 0 {
        return;
    }
    let a = read_usize(na) as u32;
    let nb = p.away_club().nation().addr();
    if nb == 0 {
        return;
    }
    let b = read_usize(nb) as u32;
    match ens {
        Some(e) => {
            e.usar(a as usize);
            e.usar(b as usize);
            e.por(a as usize, b);
            e.por(b as usize, a);
        }
        None => {
            write_u8(usadas.wrapping_add(a as usize), 1);
            covered!("cqc_11 nations with a match");
            write_u8(usadas.wrapping_add(b as usize), 1); // cqc11: the nations with a match near the date
            let (va, vb) = (a, b);
            exe::llist_add_tail(nation_friendly_list(Friendly(this), a as usize), &vb as *const u32 as usize, 4);
            exe::llist_add_tail(nation_friendly_list(Friendly(this), b as usize), &va as *const u32 as usize, 4);
        }
    }
}

/// The first part of `0x5cbdf0`: links the nations of the two clubs of every fixture around the date.
///
/// From 4 days before to 4 days after the date (`+3` of the date record; `0x54c8e0`, `0x54c5b0` and `0x417c10`), in the
/// 3 slices and the 2 groups of each day (`0x5ae6a0`), each fixture with a nation on both clubs (`+0x1c`, `+0x20`;
/// `+0x53`, the id at `+0`) marks both nations as used and each goes into the other's list (by id: the home one
/// receives the away one, then the reverse; `0x68d0d0` with 4).
///
/// In the dry run, nothing is written outside the static dates (the cursor of the calendar lists does not move).
pub(crate) unsafe fn link_nations_near_date(this: usize, datas: usize, usadas: usize, mut ens: Option<&mut FriendlyComparerTrial>) {
    let list_of: unsafe extern "stdcall" fn(usize, u32, u32) -> usize = core::mem::transmute(FN_FIX_MAN_GET_FIXTURE_LIST_FOR_DATE);
    let (mut x, mut y, mut t, mut u) = ([0u8; 8], [0u8; 8], [0u8; 8], [0u8; 8]);
    let (px, py, pt, pu) = (x.as_mut_ptr() as usize, y.as_mut_ptr() as usize, t.as_mut_ptr() as usize, u.as_mut_ptr() as usize);
    let data = datas + 3;
    exe::date_operator_3d(px, pu, exe::date_sub_days(data, pt, 4)); // the first date: 4 days before
    exe::date_operator_3d(py, pu, exe::date_add_days(data, pt, 4)); // the last one: 4 days later
    while read_u16(py + 2) > read_u16(px + 2) || (read_u16(py + 2) == read_u16(px + 2) && read_i16(py) >= read_i16(px)) {
        for fatia in 0u32..3 {
            for group in 0u32..2 {
                // simplification: the original pushes the two bytes with stack leftovers on top; 0x5abf10 only reads the byte
                let l = Llist(list_of(px, fatia, group));
                if let Some(e) = ens.as_deref_mut() {
                    let mut in_the = l.head();
                    while in_the != 0 {
                        link_fixture_nations(this, Fixture(read_usize(in_the)), usadas, Some(&mut *e));
                        in_the = read_usize(in_the + 6);
                    }
                } else {
                    l.set_cursor(l.head());
                    let mut p = exe::llist_get_next(l);
                    while p != 0 {
                        link_fixture_nations(this, Fixture(p), usadas, None);
                        p = exe::llist_get_next(l);
                    }
                }
            }
        }
        exe::date_operator_3d(px, pu, exe::date_add_days(px, pt, 1)); // o dia seguinte
    }
}

/// True if the nation's continent (+0x71) matches (or -1 wildcard) one of the `quantas` 20-byte confederation entries
/// of the friendly date.
pub(crate) unsafe fn nation_in_date_confederations(datas: usize, how_many: i32, n: Nation) -> bool {
    let mut k = 0;
    while k < how_many {
        let c = read_usize(datas + intl_date_entry::CONTINENT_ID + k as usize * 0x14) as i32;
        if c == -1 || read_usize(n.continent()) as i32 == c {
            return true;
        }
        k += 1;
    }
    false
}

/// True on an Africa-only friendly date (+2 = 1) for a nation whose continent is KEY_CONTINENT_AFRICA.
pub(crate) unsafe fn is_african_excluded(datas: usize, n: Nation) -> bool {
    read_u8(datas + 2) == 1 && n.continent() != 0 && read_usize(n.continent()) == read_usize(KEY_CONTINENT_AFRICA)
}

/// Second part of `arrange_international_friendlies`: for each free nation in the sorted list, finds the first suitable later free nation and
/// creates the international friendly; the rehearsal replays taped draws.
///
/// Each nation `a` of the sorted list (+0x34fa, count +0x34fe re-read on every pass) that is still free, belongs to one
/// of the date's confederations and is not African on the African date, searches among the following free nations `b`
/// for the first one that fits: a random draw out of 500 (`exe::utils_random`, before the filters on `b`), `b` on the date and not
/// African, one of the two with +0x88 ≥ 5, the pair not banned (`is_banned_nation_pair`), one more draw out of 1000 if the continent
/// (+0x71) is the same, the sum above 400 and `b` not yet in the list of `a`'s position (+0x34f6, by position; the
/// cursor goes back to the start).
///
/// Once found: the venue drawn at random (`exe::utils_random` out of 2), the senior national teams (`exe::database_get_national_team`, `b` first) and the
/// friendly (`add_friendly_match` with the date +3); once created, the forced answer (`process_friendly_reply` with 1), both marked and each one in
/// the list of the other's position (`b` in `a`'s, then `a` in `b`'s; the 4 bytes of the record, the id). Created or
/// not, the next `a`.
///
/// In the rehearsal the friendly is not created: what the original routine did counts (the id of `b` appeared in the
/// list of `a`'s position), the draws come from the tape and, after the venue, the rest continues (from the next `a`)
/// at the first draw out of 500 on the tape (or at the end) that fits: the draws inside the friendly's routines are
/// left behind.
///
/// Starts at nation `i0`.
pub(crate) unsafe fn pair_nations_for_friendlies(this: usize, datas: usize, n: u32, usadas: usize, mut ens: Option<&mut FriendlyComparerTrial>, i0: i32) {
    let sortear: unsafe extern "C" fn(i32) -> i32 =
        if ens.is_some() { tape_random } else { core::mem::transmute(FN_UTILS_RANDOM) };
    // the random rolls: push n; add esp, 4 -> cdecl; 0x53b3d0: push; add esp, 4 -> cdecl; 0x5cc3e0, 0x5c6f00, 0x5c5f40 and
    // 0x68d0d0: mov ecx, esi (ou a lista) -> thiscall
    let how_many = n as i16 as i32;
    let total = |this: usize| read_usize(this + friendly::SORTED_NATION_COUNT) as i32;
    let nation = |this: usize, k: i32| read_usize(read_usize(this + friendly::SORTED_NATIONS).wrapping_add(k as usize * 4));
    let mut i: i32 = i0;
    while i < total(this) {
        let a = Nation(nation(this, i));
        let first_leg = read_usize(a.addr());
        let free = match ens.as_deref() {
            Some(e) => !e.used(first_leg),
            None => read_u8(usadas.wrapping_add(first_leg)) == 0,
        };
        if free && how_many > 0 && nation_in_date_confederations(datas, how_many, a) && !is_african_excluded(datas, a) {
            let mut j = i + 1;
            while j < total(this) {
                if ens.is_some() && (*core::ptr::addr_of!(FRIENDLY_TAPE)).2 {
                    return; // the tape no longer matches
                }
                let b = Nation(nation(this, j));
                let idb = read_usize(b.addr());
                let free_b = match ens.as_deref() {
                    Some(e) => !e.used(idb),
                    None => read_u8(usadas.wrapping_add(idb)) == 0,
                };
                if free_b {
                    let mut v = sortear(500);
                    if nation_in_date_confederations(datas, how_many, b) && !is_african_excluded(datas, b)
                        && ((a.number_staff() as usize) as i32 >= 5 || (b.number_staff() as usize) as i32 >= 5)
                        && exe::friendly_is_banned_nation_pair(this, first_leg as i32, idb as i32) == 0
                    {
                        if a.continent() == b.continent() {
                            v = v.wrapping_add(sortear(1000)); // cqc11: o mesmo continente
                        }
                        if v > 400 { // cqc11: the sum above 400
                            let ja = match ens.as_deref() {
                                Some(e) => e.tem(i as usize, idb as u32),
                                None => {
                                    let l = Llist(nation_friendly_list(Friendly(this), i as usize));
                                    l.set_cursor(l.head());
                                    let mut found = false;
                                    let mut p = exe::llist_get_next(l);
                                    while p != 0 {
                                        if read_usize(p) == idb {
                                            found = true;
                                            break;
                                        }
                                        p = exe::llist_get_next(nation_friendly_list(Friendly(this), i as usize));
                                    }
                                    found
                                }
                            };
                            if !ja {
                                covered!("cqc_11 friendly between national teams");
                                let home = sortear(2) as u32; // cqc11: o mando sorteado
                                match ens.as_deref_mut() {
                                    Some(e) => {
                                        if list_item_ids(nation_friendly_list(Friendly(this), i as usize)).contains(&(idb as u32)) {
                                            e.usar(idb);
                                            e.usar(first_leg);
                                            e.por(i as usize, idb as u32);
                                            e.por(j as usize, first_leg as u32);
                                        }
                                        let f = core::ptr::addr_of_mut!(FRIENDLY_TAPE);
                                        if (*f).2 {
                                            return;
                                        }
                                        let base = e.clone();
                                        let points: Vec<usize> = {
                                            let v = &(*f).0;
                                            ((*f).1..=v.len()).filter(|&p| p == v.len() || v[p].0 == 500).collect()
                                        };
                                        for p in points {
                                            (*f).1 = p;
                                            *e = base.clone();
                                            pair_nations_for_friendlies(this, datas, n, 0, Some(&mut *e), i + 1);
                                            if tape_fully_consumed() {
                                                return;
                                            }
                                            (*f).2 = false;
                                        }
                                        (*f).2 = true; // no point closes
                                        return;
                                    }
                                    None => {
                                        let signed_byte_at = exe::database_get_national_team(b);
                                        let sa = exe::database_get_national_team(a);
                                        let m = exe::friendly_add_friendly_match(this, sa, datas + 3, signed_byte_at, home);
                                        if m != 0 {
                                            exe::friendly_process_friendly_reply(this, m, 1);
                                            write_u8(usadas.wrapping_add(idb), 1);
                                            write_u8(usadas.wrapping_add(first_leg), 1); // cqc11: as duas usadas
                                            exe::llist_add_tail(nation_friendly_list(Friendly(this), i as usize), b, 4);
                                            exe::llist_add_tail(nation_friendly_list(Friendly(this), j as usize), a, 4);
                                        }
                                    }
                                }
                                break;
                            }
                        }
                    }
                }
                j += 1;
            }
        }
        i += 1;
    }
}

/// the national team friendlies on an international date: the nations with a match from 4 days before to 4 after become
/// used (and each goes to the other one's list); then each free nation of the sorted list, in the date's confederation,
/// looks for the first following free one that fits (a draw of 500, plus 1000 on the same continent, above 400, one of
/// the two with `.number_staff()` >= 5, the pair not banned and no match between them in the year) and the friendly is
/// added with a drawn home side
/// Original: `Friendly::arrange_international_friendlies` (0x5cbdf0, friendly.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn arrange_international_friendlies(this: usize, datas: usize, n: u32) {
    // calloc: push 1; push [0xae2350]; add esp, 8 -> cdecl (n, 1); free: push; add esp, 4 -> cdecl
    let usadas = exe::crt_calloc(read_usize(G_NATION_COUNT) as u32, 1);
    if usadas == 0 {
        show_error_at(0x9cd0a0, 0x1738);
        return;
    }
    link_nations_near_date(this, datas, usadas, None);
    pair_nations_for_friendlies(this, datas, n, usadas, None, 0);
    exe::crt_free(usadas);
}

/// `friendly_check_match_invitation(a, b, club, day, year, data, text, size)` (SEH frame for the local LLIST
/// `exe::new_llist`/`exe::drop_llist`), called by the invitation news item (0x77bc80,
/// `exe::newsitem_get_action_button`): tells whether the friendly invitation still holds.
///
/// With a text and a size (word) below 100: the box of line 0x1527 and 1. Without the date (`data`):
/// with a text, club `a`'s fixtures (+0 id) on the day (day, year; `FN_FIXTURE_MANAGER_FIND_FIXTURES` into a local
/// list) say whether the friendly was arranged (the first fixture is `a` against `b`) or cancelled
/// (`FN_LANGLIB_SPRINTF` into the text); returns 0. With the date: before today + 2 days (`exe::date_add_days`),
/// cancelled (with text) and 0; the club free on the date (`FN_FRIENDLY_IS_CLUB_FREE_ON_DATE` with type 0): 1;
/// otherwise, with text, "{} ... are unavailable" (byte `.short_gender_name()` twice and the name `club::SHORT_NAME`)
/// and 0.
/// Original: `friendly_check_match_invitation` (0x5ca090, friendly.cpp, thiscall).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn friendly_check_match_invitation(_this: usize, a: usize, b: usize, club: usize, day: u32, year: u32,
    data: usize, text: usize, size: u32) -> u32 {
    let club = Club(club);
    if text != 0 && (size as i16) < 100 {
        show_error_at(0x9cd0a0, 0x1527);
        return 1;
    }
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    // 0x66f4e0: add esp, 8 / 0x14 afterwards -> cdecl (variadic)
    if data == 0 {
        if text != 0 {
            let games: unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, usize, u32, u32, u32) -> u32 =
                core::mem::transmute(FN_FIXTURE_MANAGER_FIND_FIXTURES);
            // 0x5acbe0: 9 pushes; mov ecx, [0xae2a58] -> thiscall, ret 0x24
            let mut l = [0u8; 0x10];
            let list = Llist(l.as_mut_ptr() as usize);
            exe::new_llist(list);
            games(read_usize(G_FIXTURE_MANAGER), day, year, day, year, read_usize(a) as u32, list.addr(), u32::MAX, 0xffff_fffe, u32::MAX);
            list.set_cursor(list.head());
            let p = Fixture(exe::llist_get_next(list));
            let msg = if !p.is_null() && p.home_club() == Club(a) && p.away_club() == Club(b) {
                0x9cd168 // "This match has been arranged."
            } else {
                0x9cd148 // "This match has been cancelled."
            };
            format(text, msg);
            exe::drop_llist(list);
        }
        return 0;
    }
    let mut t = [0u8; 8];
    let r = exe::date_add_days(G_CURRENT_DATE, t.as_mut_ptr() as usize, 2);
    let (tano, tdia) = (read_u16(r + 2), read_i16(r));
    if tano > read_u16(data + 2) || (tano == read_u16(data + 2) && tdia > read_i16(data)) {
        if text != 0 {
            format(text, 0x9cd148usize);
        }
        return 0;
    }
    let free: unsafe extern "stdcall" fn(usize, usize, u32) -> u32 = core::mem::transmute(FN_FRIENDLY_IS_CLUB_FREE_ON_DATE);
    // 0x5c6b70: 3 pushes without add esp -> stdcall (the original’s mov ecx is left over)
    if free(data, club.addr(), 0) != 0 {
        return 1;
    }
    if text != 0 {
        let k = (club.short_gender_name() as i8) as i32;
        format(text, 0x9cd104usize, k, k, club.addr() + club::SHORT_NAME); // "{}<%s - Club Name...>{} are unavailable for this match."
    }
    0
}

/// Region of the news text (up to the given length, max 0x200 bytes), or none for a null text.
pub(crate) fn news_text_regions(text: usize, size: u32) -> Vec<(usize, usize)> {
    if text == 0 {
        Vec::new()
    } else {
        vec![(text, ((size as i16).max(0) as usize).min(0x200))]
    }
}

/// `friendly_check_tournament_invitation(club, tournament, text, size)`, called by the tournament invitation news item:
/// tells whether the tournament invitation still holds.
///
/// With a text and a size below 100: the box of line 0x1575 and 1. Without a tournament or with its date
/// (`tournament_slot::START_DATE`) before today + 2 days: "This competition has been cancelled" (with text) and 0. The
/// club free on the date (`FN_FRIENDLY_IS_CLUB_FREE_ON_DATE` with type `tournament_slot::KIND`): 1; otherwise, with
/// text, "{} ... are unavailable for this competition." and 0.
/// Original: `friendly_check_tournament_invitation` (0x5ca290, friendly.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn friendly_check_tournament_invitation(_this: usize, club: usize, tournament: usize, text: usize, size: u32) -> u32 {
    let club = Club(club);
    if text != 0 && (size as i16) < 100 {
        show_error_at(0x9cd0a0, 0x1575);
        return 1;
    }
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let mut cancelled = tournament == 0;
    if !cancelled {
        let mut t = [0u8; 8];
        let r = exe::date_add_days(G_CURRENT_DATE, t.as_mut_ptr() as usize, 2);
        let (tano, tdia) = (read_u16(r + 2), read_i16(r));
        let d = tournament + tournament_slot::START_DATE;
        cancelled = tano > read_u16(d + 2) || (tano == read_u16(d + 2) && tdia > read_i16(d));
    }
    if cancelled {
        if text != 0 {
            format(text, 0x9cd1d4usize); // "This competition has been cancelled"
        }
        return 0;
    }
    let free: unsafe extern "stdcall" fn(usize, usize, u32) -> u32 = core::mem::transmute(FN_FRIENDLY_IS_CLUB_FREE_ON_DATE);
    // simplification: the original pushes the type (byte +0xc) with the rest of ecx above; 0x5c6b70 only reads the byte
    if free(tournament + tournament_slot::START_DATE, club.addr(), read_u8(tournament + tournament_slot::KIND) as u32) != 0 {
        return 1;
    }
    if text != 0 {
        let k = (club.short_gender_name() as i8) as i32;
        format(text, 0x9cd188usize, k, k, club.addr() + club::SHORT_NAME); // "... are unavailable for this competition."
    }
    0
}

/// The 110 international dates of `build_international_date_table`, in the order the original routine writes them: (+0 the weekday, +1 the day,
/// +2 the month from 0, +0xb the year to add to the World Cup's, the continent global at +0xc, the competition global
/// at +0x10, or 0 for −1).
///
/// Extracted from the disassembly (0x5ca588..0x5cb8e6); the last 5 go through `friendly_international_date_set`.
pub(crate) const INTERNATIONAL_DATES: [(u8, u8, u8, u8, usize, usize); 110] = [
    (5, 10, 9, 0, KEY_CONTINENT_AFRICA, 0),
    (2, 18, 10, 0, KEY_CONTINENT_AFRICA, 0),
    (6, 15, 11, 0, KEY_CONTINENT_AFRICA, 0),
    (6, 12, 0, 1, KEY_CONTINENT_AFRICA, 0),
    (6, 24, 1, 1, KEY_CONTINENT_AFRICA, 0),
    (2, 24, 2, 1, KEY_CONTINENT_AFRICA, 0),
    (2, 28, 3, 1, KEY_CONTINENT_AFRICA, 0),
    (2, 9, 5, 1, KEY_CONTINENT_AFRICA, 0),
    (6, 24, 6, 1, KEY_CONTINENT_AFRICA, 0),
    (2, 18, 7, 1, KEY_CONTINENT_AFRICA, 0),
    (5, 9, 9, 1, KEY_CONTINENT_AFRICA, 0),
    (5, 1, 5, 2, KEY_CONTINENT_AFRICA, KEY_CLUB_COMP_WORLD_CUP_AFRICAN_QUALIFYING_SECTION),
    (5, 15, 5, 2, KEY_CONTINENT_AFRICA, KEY_CLUB_COMP_WORLD_CUP_AFRICAN_QUALIFYING_SECTION),
    (6, 1, 9, 2, KEY_CONTINENT_AFRICA, KEY_CLUB_COMP_WORLD_CUP_AFRICAN_QUALIFYING_SECTION),
    (6, 10, 10, 2, KEY_CONTINENT_AFRICA, KEY_CLUB_COMP_WORLD_CUP_AFRICAN_QUALIFYING_SECTION),
    (6, 12, 0, 3, KEY_CONTINENT_AFRICA, KEY_CLUB_COMP_WORLD_CUP_AFRICAN_QUALIFYING_SECTION),
    (6, 24, 1, 3, KEY_CONTINENT_AFRICA, KEY_CLUB_COMP_WORLD_CUP_AFRICAN_QUALIFYING_SECTION),
    (5, 5, 3, 3, KEY_CONTINENT_AFRICA, KEY_CLUB_COMP_WORLD_CUP_AFRICAN_QUALIFYING_SECTION),
    (6, 27, 3, 3, KEY_CONTINENT_AFRICA, KEY_CLUB_COMP_WORLD_CUP_AFRICAN_QUALIFYING_SECTION),
    (5, 7, 5, 3, KEY_CONTINENT_AFRICA, KEY_CLUB_COMP_WORLD_CUP_AFRICAN_QUALIFYING_SECTION),
    (6, 24, 6, 3, KEY_CONTINENT_AFRICA, KEY_CLUB_COMP_WORLD_CUP_AFRICAN_QUALIFYING_SECTION),
    (6, 17, 7, 3, KEY_CONTINENT_AFRICA, KEY_CLUB_COMP_WORLD_CUP_AFRICAN_QUALIFYING_SECTION),
    (6, 28, 8, 3, KEY_CONTINENT_AFRICA, KEY_CLUB_COMP_WORLD_CUP_AFRICAN_QUALIFYING_SECTION),
    (5, 20, 9, 3, KEY_CONTINENT_AFRICA, KEY_CLUB_COMP_WORLD_CUP_AFRICAN_QUALIFYING_SECTION),
    (2, 16, 7, 0, KEY_CONTINENT_SOUTH_AMERICA, 0),
    (2, 6, 8, 0, KEY_CONTINENT_SOUTH_AMERICA, 0),
    (2, 7, 9, 0, KEY_CONTINENT_SOUTH_AMERICA, 0),
    (2, 15, 10, 0, KEY_CONTINENT_SOUTH_AMERICA, 0),
    (2, 29, 2, 1, KEY_CONTINENT_SOUTH_AMERICA, 0),
    (2, 26, 3, 1, KEY_CONTINENT_SOUTH_AMERICA, 0),
    (2, 16, 7, 1, KEY_CONTINENT_SOUTH_AMERICA, 0),
    (2, 6, 8, 1, KEY_CONTINENT_SOUTH_AMERICA, 0),
    (2, 7, 9, 1, KEY_CONTINENT_SOUTH_AMERICA, 0),
    (2, 26, 3, 2, KEY_CONTINENT_SOUTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT),
    (6, 26, 6, 2, KEY_CONTINENT_SOUTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT),
    (2, 6, 8, 2, KEY_CONTINENT_SOUTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT),
    (5, 7, 9, 2, KEY_CONTINENT_SOUTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT),
    (2, 15, 10, 2, KEY_CONTINENT_SOUTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT),
    (2, 26, 3, 3, KEY_CONTINENT_SOUTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT),
    (6, 4, 5, 3, KEY_CONTINENT_SOUTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT),
    (6, 26, 6, 3, KEY_CONTINENT_SOUTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT),
    (2, 16, 7, 3, KEY_CONTINENT_SOUTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT),
    (2, 6, 8, 3, KEY_CONTINENT_SOUTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT),
    (2, 7, 9, 3, KEY_CONTINENT_SOUTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT),
    (2, 15, 10, 3, KEY_CONTINENT_SOUTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT),
    (5, 10, 9, 0, KEY_CONTINENT_OCEANIA, 0),
    (2, 18, 10, 0, KEY_CONTINENT_OCEANIA, 0),
    (6, 15, 11, 0, KEY_CONTINENT_OCEANIA, 0),
    (6, 10, 0, 1, KEY_CONTINENT_OCEANIA, 0),
    (2, 24, 2, 1, KEY_CONTINENT_OCEANIA, 0),
    (6, 25, 6, 1, KEY_CONTINENT_OCEANIA, 0),
    (1, 7, 8, 1, KEY_CONTINENT_OCEANIA, 0),
    (5, 9, 9, 1, KEY_CONTINENT_OCEANIA, 0),
    (2, 17, 10, 1, KEY_CONTINENT_OCEANIA, 0),
    (6, 10, 11, 2, KEY_CONTINENT_OCEANIA, KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION),
    (6, 1, 1, 3, KEY_CONTINENT_OCEANIA, KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION),
    (5, 10, 3, 3, KEY_CONTINENT_OCEANIA, KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION),
    (5, 15, 3, 3, KEY_CONTINENT_OCEANIA, KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION),
    (5, 10, 6, 3, KEY_CONTINENT_OCEANIA, KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION),
    (5, 17, 8, 3, KEY_CONTINENT_OCEANIA, KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION),
    (5, 29, 9, 3, KEY_CONTINENT_OCEANIA, KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION),
    (5, 29, 10, 3, KEY_CONTINENT_OCEANIA, KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION),
    (5, 24, 2, 0, KEY_CONTINENT_EUROPE, 0),
    (2, 25, 3, 0, KEY_CONTINENT_EUROPE, 0),
    (5, 2, 8, 0, KEY_CONTINENT_EUROPE, KEY_CLUB_COMP_EUROPEAN_CHAMPIONSHIP_QUALIFYING),
    (2, 15, 10, 0, KEY_CONTINENT_EUROPE, 0),
    (5, 7, 9, 0, KEY_CONTINENT_EUROPE, KEY_CLUB_COMP_EUROPEAN_CHAMPIONSHIP_QUALIFYING),
    (2, 15, 10, 1, KEY_CONTINENT_EUROPE, 0),
    (5, 24, 2, 1, KEY_CONTINENT_EUROPE, KEY_CLUB_COMP_EUROPEAN_CHAMPIONSHIP_QUALIFYING),
    (2, 25, 3, 1, KEY_CONTINENT_EUROPE, KEY_CLUB_COMP_EUROPEAN_CHAMPIONSHIP_QUALIFYING),
    (2, 6, 5, 1, KEY_CONTINENT_EUROPE, KEY_CLUB_COMP_EUROPEAN_CHAMPIONSHIP_QUALIFYING),
    (5, 2, 8, 1, KEY_CONTINENT_EUROPE, KEY_CLUB_COMP_EUROPEAN_CHAMPIONSHIP_QUALIFYING),
    (2, 6, 8, 1, KEY_CONTINENT_EUROPE, KEY_CLUB_COMP_EUROPEAN_CHAMPIONSHIP_QUALIFYING),
    (5, 24, 2, 2, KEY_CONTINENT_EUROPE, 0),
    (2, 25, 3, 2, KEY_CONTINENT_EUROPE, 0),
    (5, 7, 9, 2, KEY_CONTINENT_EUROPE, KEY_CLUB_COMP_EUROPEAN_CHAMPIONSHIP_QUALIFYING),
    (2, 15, 10, 2, KEY_CONTINENT_EUROPE, 0),
    (2, 15, 10, 3, KEY_CONTINENT_EUROPE, 0),
    (5, 7, 9, 2, KEY_CONTINENT_EUROPE, KEY_CLUB_COMP_WORLD_CUP_EUROPEAN_QUALIFYING_SECTION),
    (5, 24, 2, 3, KEY_CONTINENT_EUROPE, KEY_CLUB_COMP_WORLD_CUP_EUROPEAN_QUALIFYING_SECTION),
    (2, 25, 3, 3, KEY_CONTINENT_EUROPE, KEY_CLUB_COMP_WORLD_CUP_EUROPEAN_QUALIFYING_SECTION),
    (2, 6, 5, 3, KEY_CONTINENT_EUROPE, KEY_CLUB_COMP_WORLD_CUP_EUROPEAN_QUALIFYING_SECTION),
    (5, 2, 8, 3, KEY_CONTINENT_EUROPE, KEY_CLUB_COMP_WORLD_CUP_EUROPEAN_QUALIFYING_SECTION),
    (2, 6, 8, 3, KEY_CONTINENT_EUROPE, KEY_CLUB_COMP_WORLD_CUP_EUROPEAN_QUALIFYING_SECTION),
    (5, 7, 9, 3, KEY_CONTINENT_EUROPE, KEY_CLUB_COMP_WORLD_CUP_EUROPEAN_QUALIFYING_SECTION),
    (5, 25, 7, 0, KEY_CONTINENT_NORTH_AMERICA, 0),
    (2, 18, 10, 0, KEY_CONTINENT_NORTH_AMERICA, 0),
    (6, 15, 11, 0, KEY_CONTINENT_NORTH_AMERICA, 0),
    (6, 10, 0, 1, KEY_CONTINENT_NORTH_AMERICA, 0),
    (6, 23, 1, 1, KEY_CONTINENT_NORTH_AMERICA, 0),
    (2, 24, 2, 1, KEY_CONTINENT_NORTH_AMERICA, 0),
    (2, 28, 3, 1, KEY_CONTINENT_NORTH_AMERICA, 0),
    (1, 7, 8, 1, KEY_CONTINENT_NORTH_AMERICA, 0),
    (5, 9, 9, 1, KEY_CONTINENT_NORTH_AMERICA, 0),
    (5, 25, 6, 2, KEY_CONTINENT_NORTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_CONCACAF_QUALIFYING_SECTION),
    (5, 25, 7, 2, KEY_CONTINENT_NORTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_CONCACAF_QUALIFYING_SECTION),
    (6, 17, 10, 2, KEY_CONTINENT_NORTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_CONCACAF_QUALIFYING_SECTION),
    (6, 26, 0, 3, KEY_CONTINENT_NORTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_CONCACAF_QUALIFYING_SECTION),
    (6, 23, 1, 3, KEY_CONTINENT_NORTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_CONCACAF_QUALIFYING_SECTION),
    (6, 2, 2, 3, KEY_CONTINENT_NORTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_CONCACAF_QUALIFYING_SECTION),
    (5, 15, 2, 3, KEY_CONTINENT_NORTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_CONCACAF_QUALIFYING_SECTION),
    (6, 20, 3, 3, KEY_CONTINENT_NORTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_CONCACAF_QUALIFYING_SECTION),
    (6, 29, 5, 3, KEY_CONTINENT_NORTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_CONCACAF_QUALIFYING_SECTION),
    (2, 9, 8, 3, KEY_CONTINENT_NORTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_CONCACAF_QUALIFYING_SECTION),
    (2, 1, 9, 3, KEY_CONTINENT_NORTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_CONCACAF_QUALIFYING_SECTION),
    (6, 16, 10, 3, KEY_CONTINENT_NORTH_AMERICA, KEY_CLUB_COMP_WORLD_CUP_CONCACAF_QUALIFYING_SECTION),
    (2, 9, 5, 1, KEY_CONTINENT_ASIA, 0),
    (1, 7, 8, 1, KEY_CONTINENT_ASIA, 0),
    (2, 4, 5, 3, KEY_CONTINENT_ASIA, KEY_CLUB_COMP_WORLD_CUP_ASIAN_QUALIFYING_SECTION),
    (5, 13, 8, 3, KEY_CONTINENT_ASIA, KEY_CLUB_COMP_WORLD_CUP_ASIAN_QUALIFYING_SECTION),
];

/// `Friendly::build_international_date_table()`, called by the friendlies competition constructor (0x5c1f80, at game
/// creation): builds the table of the 110 international dates.
///
/// Count 0xc8 in `.intl_date_count()` and the 0xfa0-byte table (malloc `exe::crt_malloc`: push n; add esp, 4 -> cdecl)
/// in `.intl_date_table()` (without memory: the box of line 0x15d5 and count 0); writes the 110 dates of 20
/// bytes (weekday, day, month, year offset from the World Cup year, confederation and qualifying competition; the first
/// 105 directly, the last 5 through `exe::friendly_international_date_set`: mov ecx, entry; 6 pushes; no add esp ->
/// thiscall, ret 0x18); with the count below 110 (never: it is the 0xc8 above) the box of line 0x15d8; count 110, the
/// table shrunk to 0x898 bytes (realloc `exe::crt_realloc`: 2 pushes; add esp, 8 -> cdecl), the dates resolved in the
/// World Cup cycle (`exe::friendly_resolve_international_dates`: mov ecx, esi; no push -> thiscall) and the last day
/// done (`.intl_last_day_done()`) = 400.
/// Original: `Friendly::build_international_date_table` (0x5ca4f0, friendly.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn build_international_date_table(this: usize) {
    let this = Friendly(this);
    this.set_intl_date_count(0xc8);
    let t = exe::crt_malloc(0xfa0);
    this.set_intl_date_table(t);
    if t == 0 {
        show_error_at(0x9cd0a0, 0x15d5);
        this.set_intl_date_count(0);
        return;
    }
    for (k, &(semana, day, mes, ano, continente, competicao)) in INTERNATIONAL_DATES.iter().enumerate() {
        let e = this.intl_date_table() + k * 0x14;
        let comp = if competicao == 0 { -1 } else { read_i32(competicao) };
        if k >= 105 {
            // simplification: the original pushes whole registers (ecx, edx, ebx) with the right byte at the bottom; 0x5cb9b0
            // only reads the bytes: here, the clean bytes
            exe::friendly_international_date_set(e, semana as u32, day as u32, mes as u32, ano as u32, read_i32(continente) as u32, comp as u32);
            continue;
        }
        write_u8(e, semana);
        write_u8(e + intl_date_entry::DAY, day);
        write_u8(e + intl_date_entry::MONTH, mes);
        write_u8(e + intl_date_entry::YEAR_OFFSET, ano); // cqb3: the year to add to the Cup’s
        write_i32(e + intl_date_entry::CONTINENT_ID, read_i32(continente));
        write_i32(e + intl_date_entry::COMP_ID, comp);
    }
    if this.intl_date_count() < 0x6e {
        return; // simplification: unreachable (the count is the 0xc8 written above); the original shows the box of line 0x15d8
    }
    covered!("cqb_3 fixture list built");
    this.set_intl_date_count(0x6e);
    this.set_intl_date_table(exe::crt_realloc(this.intl_date_table(), 0x898));
    exe::friendly_resolve_international_dates(this);
    this.set_intl_last_day_done(0x190);
}

/// `Friendly::resolve_international_dates()`, called by the table builder (`build_international_date_table`): gives
/// each entry its date in the World Cup cycle and sorts the table by date.
///
/// The World Cup year: the first one from today's year (`G_CURRENT_DATE_YEAR`) on with (year − 2) a multiple of 4. Each
/// date (`.intl_date_table()`, count `.intl_date_count()`) gets its date at `intl_date_entry::DATE` through
/// `exe::date_set` (lea ecx, entry + 3; 4 pushes; no add esp -> thiscall(date, day, month, year, weekday), ret 0x10)
/// with the day (+1) and the weekday (+0) as signed bytes, the month (`intl_date_entry::MONTH`) and the World Cup year
/// plus `intl_date_entry::YEAR_OFFSET` (signed), less 4 if it is more than 3 years ahead of today (words). Then the
/// qsort by date (`exe::crt_qsort`: 4 pushes; add esp, 0x10 -> cdecl(table, count, 0x14,
/// `compare_fixture_records_by_date`)).
/// Original: `Friendly::resolve_international_dates` (0x5cc510, friendly.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn resolve_international_dates(this: usize) {
    let this = Friendly(this);
    let today = read_u16(G_CURRENT_DATE_YEAR);
    let mut ciclo = today as u32;
    while ((ciclo & 0xffff) as i32 - 2) % 4 != 0 {
        covered!("cqb_3 cup year ahead");
        ciclo = ciclo.wrapping_add(1); // cqb3: the Cup year
    }
    let mut k = 0i32;
    while k < this.intl_date_count() {
        let e = this.intl_date_table().wrapping_add((k as usize).wrapping_mul(0x14));
        let mut year = (read_u8(e + intl_date_entry::YEAR_OFFSET) as i8 as i16 as u16).wrapping_add(ciclo as u16);
        if year as i32 - today as i32 > 3 {
            covered!("cqb_3 year backwards");
            year = year.wrapping_add(0xfffc); // cqb3: minus 4 if more than 3 years ahead
        }
        let with_sign = |o: usize| read_u8(e + o) as i8 as i16 as u16 as u32;
        // simplification: the day and the weekday go over an edx with a zeroed high half (like the original); the month and the year go
        // over eax, with a garbage high half, and 0x54a130 only reads the month byte and the year word: here, clean
        (exe::date_set(e + intl_date_entry::DATE, with_sign(1), read_u8(e + intl_date_entry::MONTH) as u32, year as u32, (with_sign(0)) as i32) as u32);
        k += 1;
    }
    exe::crt_qsort(this.intl_date_table(), (this.intl_date_count()) as u32, 0x14, 0x5cc610);
}

/// `Friendly::find_human_club_tournament()`, called by the friendlies screens: returns the tournament in use that the
/// current human manager's club hosts, or 0.
///
/// The club (`.club_job()`) of the current human manager (`G_SCREEN_RECORDS_MANAGER` + 0x300 ×
/// `G_SCREEN_MANAGER_CURRENT_SLOT`); among the 127 tournaments (0x69 bytes from `friendly::TOURNAMENT_SLOTS`), the
/// first with that host (+0) and in use (`tournament_slot::IN_USE` ≠ 0): its pointer; otherwise 0.
/// Original: `Friendly::find_human_club_tournament` (0x5c6830, friendly.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn find_human_club_tournament(this: usize) -> usize {
    let manager = Staff(read_usize(G_SCREEN_RECORDS_MANAGER.wrapping_add((read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300))));
    if manager.is_null() {
        return 0;
    }
    let club = manager.club_job();
    if club.is_null() {
        return 0;
    }
    for i in 0..0x7fusize {
        let t = this + 0x69 * i + friendly::TOURNAMENT_SLOTS;
        let host = read_usize(t);
        if host != 0 && host == club.addr() && read_usize(t + tournament_slot::IN_USE) != 0 {
            return t;
        }
    }
    0
}

compare_value!(compare_find_human_club_tournament, find_human_club_tournament, IDX_FIND_HUMAN_CLUB_TOURNAMENT, () -> usize);

/// True if the 8-byte date at `a` is before the current game date (G_CURRENT_DATE / G_CURRENT_DATE_YEAR).
pub(crate) unsafe fn is_before_today(a: usize) -> bool {
    let (year, hoje) = (read_i16(G_CURRENT_DATE_YEAR) as u16, read_i16(G_CURRENT_DATE));
    let y = read_i16(a + 2) as u16;
    y < year || (y == year && read_i16(a) < hoje)
}

/// True if the 8-byte date at `a` is after the current game date.
pub(crate) unsafe fn is_after_today(a: usize) -> bool {
    let (year, hoje) = (read_i16(G_CURRENT_DATE_YEAR) as u16, read_i16(G_CURRENT_DATE));
    let y = read_i16(a + 2) as u16;
    y > year || (y == year && read_i16(a) > hoje)
}

/// `this.plan_club_friendlies(entries, ordenados, count)`, called by the AI pre-season plan
/// (`plan_ai_preseason_friendlies`): rebuilds the friendly plan (`.planned_friendlies()`), giving the AI clubs of each
/// league in pre-season friendlies on free dates; at the end the plan is sorted by date.
///
/// Frees the old plan (`.planned_friendlies()`; free `exe::crt_free`, cdecl), allocates the new one (malloc
/// `exe::crt_malloc` of 2000 bytes, cdecl; without memory the box of line 0x6f1), capacity `.planned_capacity()` = 100,
/// count `.planned_count()` and `.planned_next_index()` zeroed. For each of the 35 active leagues (`G_LEAGUE_TABLE`,
/// 0x48 bytes) of a nation with `.league_selected()`, whose season (`key_nation_record::START_DATE`) has not started
/// and whose date `key_nation_record::END_DATE` minus 0x34 (`exe::date_sub_weeks`: lea ecx, [league + 0x39]; 2 pushes;
/// no add esp -> thiscall) has already arrived: the nation's candidates (bsearch `exe::crt_bsearch`: 5 pushes; add esp,
/// 0x14 -> cdecl, through `compare_friendly_candidate_ptrs_by_nation`; it steps back to the nation's first one; the
/// last one in the list never gets in) up to the first one of another nation. Each club that is not human
/// (`FN_HUMAN_MANAGER_IS_HUMAN_CLUB`: 5 pushes; add esp, 0x14 -> cdecl(club, 1, 1, 0, 0)), is not the one with
/// `.continental_comp_id()` = `KEY_CLUB_COMP_INTER_TOTO_CUP` and has a league (`.division()`) registered in
/// `G_COMP_OBJECT_TABLE`: band = `.reputation()` / 500 + (draw(3) + 1, where 3 becomes 2 when draw(4) is zero); up to
/// draw(3) + 4 friendlies (by the candidate's count +4): the opponent (`exe::friendly_find_friendly_opponent`: 5
/// pushes; ecx = this -> thiscall) and, when found, the friendly on a free date
/// (`exe::friendly_plan_friendly_on_free_date`: 3 pushes; ecx = this -> thiscall) with the one of higher band (+5) as
/// host and home side; with no opponent or with the friendly booked, the band × 0.8 (`rdata::F64_0_8`; at least 1). At
/// the end, the qsort of the plan by date (`exe::crt_qsort`: 4 pushes; add esp, 0x10 -> cdecl, through
/// `compare_call_up_records_by_date`).
/// Original: `Friendly::plan_club_friendlies` (0x5c4770, friendly.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn plan_club_friendlies(this: usize, entries: usize, ordenados: usize, count: u32) {
    let this = Friendly(this);
    if this.planned_friendlies() != 0 {
        exe::crt_free(this.planned_friendlies());
    }
    this.set_planned_capacity((100) as usize);
    this.set_planned_count((0) as usize);
    this.set_planned_next_index((0) as usize);
    let p = exe::crt_malloc(0x7d0);
    this.set_planned_friendlies(p);
    if p == 0 {
        show_error_at(0x9cd0a0, 0x6f1);
        return;
    }
    for k in 0..0x23usize {
        let league = G_LEAGUE_TABLE + k * 0x48;
        let nation = Nation(read_usize(league));
        if nation.is_null() || nation.league_selected() == 0 {
            continue;
        }
        if is_before_today(league + key_nation_record::START_DATE) {
            continue;
        }
        let mut d = [0u8; 8];
        let r = exe::date_sub_weeks(league + key_nation_record::END_DATE, &mut d, 0x34);
        if is_after_today(r) {
            continue;
        }
        // the search key: a 0x16-byte candidate with the nation (+6) and the range 0xff (+5)
        let mut key = [0u8; 0x16];
        key[5] = 0xff;
        key[6..10].copy_from_slice(&read_i32(nation.addr()).to_le_bytes());
        let pchave = key.as_ptr() as usize;
        let mut q = exe::crt_bsearch((&pchave) as *const usize as usize, ordenados, count, 4, 0x5c5290);
        if q == 0 {
            continue;
        }
        let id = read_i32(read_usize(league));
        while q > ordenados {
            if read_i32(read_usize(q - 4) + 6) != id {
                break;
            }
            q -= 4;
        }
        let last = ordenados.wrapping_add((count as usize).wrapping_mul(4)).wrapping_sub(4);
        while q < last {
            let cand = read_usize(q);
            let club = month_award_club_by_id(read_i32(cand));
            if club.nation().addr() != read_usize(league) {
                break;
            }
            q += 4;
            if exe::human_manager_is_human_club(club, 1, (1) as u8 as u32, (0) as usize as u32, 0) != 0 {
                continue;
            }
            if (club.continental_comp_id() as i32) == read_i32(KEY_CLUB_COMP_INTER_TOTO_CUP) {
                continue;
            }
            let lg = club.division().addr();
            if lg == 0 || read_usize(read_usize(G_COMP_OBJECT_TABLE) + (read_i32(lg) as usize).wrapping_mul(4)) == 0 {
                continue;
            }
            covered!("cqb_4 planned club");
            let mut b = (friendly_random(3) as u8).wrapping_add(1); // cqb4: the band increment
            if b == 3 && friendly_random(4) == 0 {
                b = 2;
            }
            let mut band = ((club.reputation() as i32 / 500) as u8).wrapping_add(b);
            let how_many = (friendly_random(3) as u8).wrapping_add(4) as i8; // cqb4: quantos amistosos
            let mut j = 0i8;
            while read_i8(cand + 4) < how_many && j < how_many {
                // simplification: the original pushes the dword of the band’s local (the high bytes are leftovers); 0x5c4cb0 only reads the byte
                let opp = exe::friendly_find_friendly_opponent(this, cand, entries, count, band as u32, 0);
                let marked = if opp != 0 {
                    covered!("cqb_4 opponent found");
                    if read_i8(cand + 5) > read_i8(opp + 5) { // cqb4: the one with the higher band at home
                        exe::friendly_plan_friendly_on_free_date(this, cand, opp, cand)
                    } else {
                        exe::friendly_plan_friendly_on_free_date(this, cand, cand, opp)
                    }
                } else {
                    1
                };
                if marked != 0 {
                    let f = ftol(band as i8 as i32 as f64 * read_f64(rdata::F64_0_8)) as u8;
                    band = if (f as i8) < 1 { 1 } else { f };
                }
                j = j.wrapping_add(1);
            }
        }
    }
    exe::crt_qsort(this.planned_friendlies(), ((this.planned_count() as i32)) as i32 as u32, 0x14, 0x778e90);
}

/// First of the 127 tournament slots (0x69 bytes from +0xb1) with no host (+0), or 0.
pub(crate) unsafe fn free_tournament_slot(this: usize) -> usize {
    (0..0x7fusize).map(|i| this + 0x69 * i + friendly::TOURNAMENT_SLOTS).find(|&t| read_usize(t) == 0).unwrap_or(0)
}

/// `this.add_tournament(host, kind, start, a, b, c, d, e, convidados, name)`, called by the AI tournament (0x5c3be0)
/// and by the club screens (0x4701f0): fills the first free tournament of the 127, or returns 0 with no free slot.
///
/// The tournament gets the host (+0), the type (`tournament_slot::KIND`), bytes a and b (+0xd, +0xe), the start date
/// (`tournament_slot::START_DATE`, through `exe::date_operator_3d`: lea ecx, [t + 4]; 2 pushes; no add esp ->
/// thiscall), words c, d, e (`tournament_slot::COMP_FLAGS_A`, `tournament_slot::COMP_FLAGS_B`,
/// `tournament_slot::TEAM_COUNT`), `tournament_slot::IN_USE`, +0x2d and `tournament_slot::COMPETITION` zeroed, the name
/// (`tournament_slot::NAME`, with the terminating zero) and the 4 invited clubs (`tournament_slot::INVITED_CLUBS`,
/// dwords) with the flags `tournament_slot::INVITE_PENDING` (+0x25..+0x28) set to 1.
/// Original: `Friendly::add_tournament` (0x5c6e00, friendly.cpp, thiscall, ret 0x28).
pub(crate) unsafe extern "thiscall" fn add_tournament(this: usize, host: usize, kind: u32, start: usize, a: u32, b: u32, c: u32, d: u32, e: u32, convidados: usize, name: usize) -> usize {
    let t = free_tournament_slot(this);
    if t == 0 {
        return 0;
    }
    write_u8(t + tournament_slot::KIND, kind as u8);
    write_u8(t + tournament_slot::WIN_POINTS, a as u8);
    write_usize(t, host);
    write_u8(t + tournament_slot::FIRST_TIEBREAK, b as u8);
    let mut tmp = [0u8; 8];
    exe::date_operator_3d(t + tournament_slot::START_DATE, (&mut tmp) as *mut [u8; 8] as usize, start);
    write_u16(t + tournament_slot::COMP_FLAGS_B, d as u16);
    write_u16(t + tournament_slot::TEAM_COUNT, e as u16);
    write_u32(t + tournament_slot::COMPETITION, 0);
    write_u32(t + tournament_slot::IN_USE, 0);
    write_u32(t + tournament_slot::INVITE_SCREEN_ARG, 0);
    write_u16(t + tournament_slot::COMP_FLAGS_A, c as u16);
    let mut k = 0usize;
    loop {
        let x = read_u8(name + k);
        write_u8(t + tournament_slot::NAME + k, x);
        if x == 0 {
            break;
        }
        k += 1;
    }
    covered!("cqb_4 tournament added");
    for k in 0..4usize {
        write_u32(t + tournament_slot::INVITED_CLUBS + 4 * k, read_usize(convidados + 4 * k) as u32);
        write_u8(t + tournament_slot::INVITE_PENDING + k, 1);
    }
    t
}

/// `Friendly::find_human_club_open_invitation()`, called by the friendlies screens: returns the friendly in the list
/// (`.friendly_match_list()`) that the current human manager's club requested and that still waits for an opponent, or
/// 0.
///
/// With the friendlies list (`.friendly_match_list()`) and the club (`.club_job()`) of the current human manager
/// (`G_SCREEN_RECORDS_MANAGER` + 0x300 × `G_SCREEN_MANAGER_CURRENT_SLOT`): the list cursor (`.set_cursor`) goes back to
/// the start (`.head()`) and, walking with `exe::llist_get_next` (ecx = the list; no push -> thiscall), the first
/// friendly of that club (`friendly_match::REQUESTING_CLUB`) still without a date (+8 ≠ 0); otherwise 0.
/// Original: `Friendly::find_human_club_open_invitation` (0x5c68b0, friendly.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn find_human_club_open_invitation(this: usize) -> usize {
    let this = Friendly(this);
    let list = this.friendly_match_list();
    if list.is_null() {
        return 0;
    }
    let manager = Staff(read_usize(G_SCREEN_RECORDS_MANAGER.wrapping_add((read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300))));
    if manager.is_null() {
        return 0;
    }
    let club = manager.club_job();
    if club.is_null() {
        return 0;
    }
    list.set_cursor(list.head());
    loop {
        let m = exe::llist_get_next(this.friendly_match_list());
        if m == 0 {
            return 0;
        }
        if read_usize(m + friendly_match::REQUESTING_CLUB) == club.addr() && read_usize(m + 8) != 0 {
            return m;
        }
    }
}

/// The other club of a friendly request (0x19-byte record): +0x10, or +0x14 when +0x10 is the requesting club (+0xc).
pub(crate) unsafe fn other_friendly_club(m: usize) -> Club {
    if read_usize(m + friendly_match::REQUESTING_CLUB) == read_usize(m + friendly_match::HOME_CLUB) {
        Club(read_usize(m + friendly_match::AWAY_CLUB))
    } else {
        Club(read_usize(m + friendly_match::HOME_CLUB))
    }
}

/// True if the club is run by a human manager (NEWS club_has_human_manager `news_club_has_human_manager`).
pub(crate) unsafe fn club_has_human_manager(club: usize) -> bool {
    let f: unsafe extern "stdcall" fn(usize) -> u32 = core::mem::transmute(FN_NEWS_CLUB_HAS_HUMAN_MANAGER);
    f(club) != 0
}

/// Builds the friendly news item (`tipo` 6 or 7) in a local of 0xe0 bytes and sends it to the manager of `para`.
///
/// `construct_news_item` (push 0; push type; ecx = the local; no add esp -> thiscall, ret 8) with the data `set_news_field` (push value;
/// push k; ecx = the local -> thiscall, ret 8): 0 and 1 = the ids of the match's clubs (+0x10, +0x14), 2 = the id of
/// the requester (+0xc), 3 = the day (signed), 4 = the year (unsigned), 5 = the status.
///
/// Delivered to the manager of `para` (`send_to_club_manager`: push para; push &local; ecx = [0xb7431c]; no add esp -> thiscall, ret
/// 8).
pub(crate) unsafe fn send_friendly_news(m: usize, kind: u32, status: u32, para: usize) {
    let mut local = [0u32; 0x38];
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, kind, 0);
    exe::newsitem_set_slot(n, 0, read_usize(read_usize(m + friendly_match::HOME_CLUB)) as u32);
    exe::newsitem_set_slot(n, 1, read_usize(read_usize(m + friendly_match::AWAY_CLUB)) as u32);
    exe::newsitem_set_slot(n, 2, read_usize(read_usize(m + friendly_match::REQUESTING_CLUB)) as u32);
    exe::newsitem_set_slot(n, 3, read_i16(m) as i32 as u32);
    exe::newsitem_set_slot(n, 4, read_u16(m + 2) as u32);
    exe::newsitem_set_slot(n, 5, status);
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, para);
}

/// True if `process_friendly_reply` decides the request: the other club exists, status is 1 and it is not human-managed (or `forcar`).
pub(crate) unsafe fn friendly_needs_decision(m: usize, force: u32) -> bool {
    let o = other_friendly_club(m);
    if o.is_null() || read_u8(m + friendly_match::STATUS) != 1 {
        return false;
    }
    exe::human_manager_is_human_club(o, 0, (1) as u32, (0) as u32, 0) == 0 || force != 0
}

/// The invited club's decision on a friendly (after friendly_needs_decision): 3 accepts, 4 refuses.
///
/// The factor: 1.65 (1.32 when the other club is `+0x10`), × 0.925 with different nations (`+0x53`), × 0.85 with
/// different regions (`+0x76`), × 0.85 with different continents (`+0x71`); when the other is `+0x10` and both have a
/// stadium city (`+0x69` → `+0x38`), × (1 + `+0x77` of the requester / ((distance of the coordinates `+0x23`/`+0x2b` ×
/// 0.55 + 1) × 40000)).
///
/// It accepts if the requester's reputation (`+0x80`) is at least the other's / factor, or if the difference in
/// reputations does not exceed factor × 600.
pub(crate) unsafe fn friendly_reply(m: usize, count: bool) -> u8 {
    let a = Club(read_usize(m + friendly_match::REQUESTING_CLUB));
    let o = Club((other_friendly_club(m)).addr());
    let (na, no) = (a.nation().addr(), o.nation().addr());
    let second = o.addr() == read_usize(m + friendly_match::HOME_CLUB);
    let mut f = if second { read_f64(rdata::F64_1_32) } else { read_f64(rdata::F64_1_65) };
    if no != na {
        f *= read_f64(rdata::F64_0_925);
    }
    if read_u8(no + nation::ACTUAL_REGION) != read_u8(na + nation::ACTUAL_REGION) {
        f *= read_f64(rdata::F64_0_85);
    }
    if read_i32(no + nation::CONTINENT) != read_i32(na + nation::CONTINENT) {
        f *= read_f64(rdata::F64_0_85);
    }
    if second {
        let (fa, fo) = (a.stadium().addr(), o.stadium().addr());
        let sa = if fa != 0 { read_usize(fa + stadium::CITY) } else { 0 };
        let so = if sa != 0 && fo != 0 { read_usize(fo + stadium::CITY) } else { 0 };
        if sa != 0 && so != 0 {
            if count {
                covered!("cqa_2 friendly distance");
            }
            let dx = read_f64(sa + city::LONGITUDE) - read_f64(so + city::LONGITUDE);
            let dy = read_f64(sa + city::LATITUDE) - read_f64(so + city::LATITUDE);
            let i = a.min_attendance() as f64;
            let v = i / (((dy * dy + dx * dx).sqrt() * read_f64(rdata::F64_0_55) + read_f64(rdata::F64_1)) * read_f64(rdata::F64_40000)) + read_f64(rdata::F64_1);
            f *= v; // cqa2: the distance factor
        }
    }
    let (ro, ra) = (o.reputation() as i32, a.reputation() as i32);
    if count {
        covered!("cqa_2 friendly decision");
    }
    // fcompp/test ah, 1: C0 holds for ”less” and for ”unordered” (NaN): the >= below take the same path
    let accepted = ra as f64 >= ro as f64 / f || f * read_f64(rdata::F64_600) >= ro.wrapping_sub(ra) as f64; // cqa2: accepts by reputation;
    if accepted { 3 } else { 4 }
}

/// `this.process_friendly_reply(m, force)` (SEH frame with no destructor on the normal path): the invited club decides
/// on a friendly request and the requester is told.
///
/// Without a requester (`friendly_match::REQUESTING_CLUB`): nothing. With the other club (`friendly_match::HOME_CLUB`,
/// or `friendly_match::AWAY_CLUB` if `friendly_match::HOME_CLUB` is the requester) in status 1 and without a human
/// manager (`exe::human_manager_is_human_club`), or with `force`: if either has no nation, status 4 (overwritten right
/// after); the decision (`friendly_reply`: by reputation, with the nation, region, continent and stadium city distance
/// factor) writes 3 or 4 into `friendly_match::STATUS` and news item 7 goes to the requester. Accepted (3): the
/// friendly's match in a 0x4f-byte local (the competition [+4] and its id, the stadium of club
/// `friendly_match::HOME_CLUB` (`club::STADIUM`) and its id, clubs `friendly_match::HOME_CLUB` and
/// `friendly_match::AWAY_CLUB` and their ids, the request date, today's year, 9 for a national side
/// (`exe::database_is_national_team`) or 1, kick-off time 1 on Saturday and Sunday (`exe::date_get_weekday` = 5 or 6)
/// or 2, the flags, −1 in the scores) goes to the calendar (`exe::fixture_manager_add_fixture`: push 1; push &local;
/// ecx = `G_FIXTURE_MANAGER` -> thiscall, ret 8). With 3 or 4: the booked friendly's slot
/// (`exe::friendly_find_scheduled_friendly_slot`) gets `scheduled_friendly_slot::STATUS` = 3, or
/// `scheduled_friendly_slot::OPPONENT` = 0 and `scheduled_friendly_slot::STATUS` = 0, and the request is removed
/// (`FN_FRIENDLY_REMOVE_FRIENDLY_MATCH` with 0). In any other status, the request only leaves the reply list
/// (`.request_reply_list()`; `FN_LLIST_REMOVE`, with the cursor `llist::CURSOR` reset to the start `llist::HEAD`
/// before, after each one and at the end).
/// Original: `Friendly::process_friendly_reply` (0x5c5f40, friendly.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn process_friendly_reply(this: usize, m: usize, force: u32) {
    let this = Friendly(this);
    let a = Club(read_usize(m + friendly_match::REQUESTING_CLUB));
    if a.is_null() {
        return;
    }
    let o = Club((other_friendly_club(m)).addr());
    if friendly_needs_decision(m, force) {
        if a.nation().addr() == 0 || o.nation().addr() == 0 {
            write_u8(m + friendly_match::STATUS, 4); // like the original (which crashes right after, reading the null nation)
        }
        let s = friendly_reply(m, true);
        write_u8(m + friendly_match::STATUS, s);
        send_friendly_news(m, 7, s as u32, a.addr());
    }
    let s = read_u8(m + friendly_match::STATUS);
    if s == 3 {
        covered!("cqa_2 friendly accepted");
        let mut p = [0u8; 0x50];
        let pp = Fixture(p.as_mut_ptr() as usize);
        let comp = read_usize(this.addr() + 4);
        let (c2, c3) = (read_usize(m + friendly_match::HOME_CLUB), read_usize(m + friendly_match::AWAY_CLUB));
        let stadium = read_usize(c2 + club::STADIUM);
        write_usize(pp.addr(), read_usize(comp));
        pp.set_competition(Competition(comp));
        pp.set_stadium(stadium);
        pp.set_stadium_id(if stadium != 0 { read_usize(stadium) } else { usize::MAX });
        let sel = exe::database_is_national_team(c2); // push c2; add esp, 4 -> cdecl
        p[0x2c..0x2e].copy_from_slice(&read_u16(G_CURRENT_DATE_YEAR).to_le_bytes());
        p[0x3a] = if sel != 0 { 9 } else { 1 };
        p[0x40] = 1;
        p[0x41] = 1;
        for k in [0x43usize, 0x44, 0x4b, 0x4c, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x3b, 0x42] {
            p[k] = 0xff;
        }
        pp.set_match_stats_slot(usize::MAX);
        pp.set_home_club(Club(c2)); // cqa2: the friendly’s home side
        pp.set_home_club_id(read_usize(c2));
        pp.set_away_club(Club(c3));
        pp.set_away_club_id(read_usize(c3));
        p[0x2a..0x2c].copy_from_slice(&read_u16(m).to_le_bytes());
        p[0x28..0x2a].copy_from_slice(&read_u16(m + 2).to_le_bytes());
        p[0x3f] = if exe::date_get_weekday(m) as i16 == 5 || exe::date_get_weekday(m) as i16 == 6 { 1 } else { 2 };
        // simplification: the original does and 0xf8ff and then and 0xff99 / or 0x99 on word +0x4d of a local with no value (the
        // bits 11..15 keep the stack leftover) and does not write +0x24..+0x27, +0x2e, +0x2f, +0x3c: here, zero.
        p[0x4d] = 0x99;
        p[0x3d] = 0;
        p[0x3e] = 0;
        exe::fixture_manager_add_fixture(read_usize(G_FIXTURE_MANAGER), pp, 1);
    }
    let s = read_u8(m + friendly_match::STATUS);
    if s == 3 || s == 4 {
        // push +0x10; push +0x14; push ano; push dia; ecx = this; sem add esp -> thiscall, ret 0x10
        // simplification: the day and the year go in registers with garbage in the high 16 bits; 0x5c6740 only reads the words
        let v = exe::friendly_find_scheduled_friendly_slot(this, read_i16(m) as u16 as u32, read_i16(m + 2) as u16 as u32, read_usize(m + friendly_match::AWAY_CLUB), read_usize(m + friendly_match::HOME_CLUB));
        if v != 0 {
            if s == 3 {
                write_u8(v + scheduled_friendly_slot::STATUS, 3);
            } else {
                write_usize(v + scheduled_friendly_slot::OPPONENT, 0);
                write_u8(v + scheduled_friendly_slot::STATUS, 0);
            }
        }
        let remove: unsafe extern "thiscall" fn(usize, usize, u32) -> u32 = core::mem::transmute(FN_FRIENDLY_REMOVE_FRIENDLY_MATCH);
        remove(this.addr(), m, 0); // push 0; push m; ecx = this -> thiscall, ret 8
        return;
    }
    let l = this.request_reply_list();
    if l == 0 {
        return;
    }
    let remove: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_LLIST_REMOVE);
    write_usize(l + llist::CURSOR, read_usize(l + llist::HEAD));
    let mut item = exe::llist_get_next(this.request_reply_list());
    while item != 0 {
        if read_usize(item) == m {
            remove(this.request_reply_list(), item); // push item; ecx = a lista -> thiscall, ret 4
            let l = this.request_reply_list();
            write_usize(l + llist::CURSOR, read_usize(l + llist::HEAD));
        }
        item = exe::llist_get_next(this.request_reply_list());
    }
    let l = this.request_reply_list();
    write_usize(l + llist::CURSOR, read_usize(l + llist::HEAD));
}

/// True if some node of the LLIST points to a record whose first dword is m (cursor untouched).
pub(crate) unsafe fn list_holds(l: usize, m: usize) -> bool {
    if l == 0 {
        return false;
    }
    let mut in_the = read_usize(l + 2);
    let mut guarda = 0;
    while in_the != 0 && guarda < 100_000 {
        if read_usize(in_the) != 0 && read_usize(read_usize(in_the)) == m {
            return true;
        }
        in_the = read_usize(in_the + 6);
        guarda += 1;
    }
    false
}

/// `this.send_friendly_request(m)` (SEH frame with no destructor on the normal path): stores the request on the reply
/// list and notifies a human invited club.
///
/// Without the reply list (`.request_reply_list()`), creates it (`exe::crt_operator_new`(0xe): push 0xe; add esp, 4 ->
/// cdecl; `exe::new_llist`: ecx = the block -> thiscall, ret 0); without memory, the box (line 0x982) and nothing more.
/// Stores the request pointer in the list (`exe::llist_add_tail`: push 4; push &request; ecx = the list -> thiscall,
/// ret 8). With the other club in status 1 (`friendly_match::STATUS`) and with a human manager: status 2 and, if
/// `friendly_match::HOME_CLUB` or `friendly_match::AWAY_CLUB` has a human manager, news item 6 to the other one.
/// Original: `Friendly::send_friendly_request` (0x5c5570, friendly.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn send_friendly_request(this: usize, m: usize) {
    let this = Friendly(this);
    let o = other_friendly_club(m);
    if this.request_reply_list() == 0 {
        let block = exe::crt_operator_new(0xe);
        let l = if block != 0 {
            exe::new_llist(block)
        } else {
            0
        };
        this.set_request_reply_list(l);
        if l == 0 {
            return show_error_at(0x9cd0a0, 0x982);
        }
    }
    let copy = m;
    exe::llist_add_tail(this.request_reply_list(), (&copy) as *const usize as usize, 4);
    if o.is_null() || read_u8(m + friendly_match::STATUS) != 1 || !club_has_human_manager(o.addr()) {
        return;
    }
    covered!("cqa_2 request to the human");
    write_u8(m + friendly_match::STATUS, 2);
    if !club_has_human_manager(read_usize(m + friendly_match::HOME_CLUB)) && !club_has_human_manager(read_usize(m + friendly_match::AWAY_CLUB)) {
        return;
    }
    send_friendly_news(m, 6, 2, o.addr());
}

/// Number of nodes in a LLIST (cursor untouched).
pub(crate) unsafe fn list_len(l: usize) -> usize {
    let mut n = 0;
    let mut in_the = if l != 0 { read_usize(l + 2) } else { 0 };
    while in_the != 0 && n < 100_000 {
        n += 1;
        in_the = read_usize(in_the + 6);
    }
    n
}

/// O último pedido que passou pelo comparador da `process_friendly_reply` (a resposta).
pub(crate) static LAST_FRIENDLY_REPLY: AtomicUsize = AtomicUsize::new(0);

/// Nations in the nation table that have a continent (+0x71), in table order.
pub(crate) unsafe fn nations_with_continent() -> Vec<usize> {
    let mut v = Vec::new();
    let t = read_usize(G_NATION_TABLE);
    let mut i = 0;
    while i < read_i32(G_NATION_COUNT) {
        let n = Nation(t.wrapping_add(i as usize * 0x122));
        if n.continent() != 0 {
            v.push(n.addr());
        }
        i += 1;
    }
    v
}

/// CRT qsort of n pointers with comparator `compare_nations_by_reputation_desc` (highest reputation first).
pub(crate) unsafe fn sort_by_reputation(base: usize, n: u32) {
    exe::crt_qsort(base, n, 4, 0x5cc5f0);
}

/// `Friendly::build_nation_list()`: builds the list (`.sorted_nations()`) of nations with a continent, sorted by
/// reputation.
///
/// `.sorted_nation_count()` = 0; allocates `G_NATION_COUNT` × 4 bytes (`exe::crt_malloc`: push n; add esp, 4 -> cdecl)
/// at `.sorted_nations()` (without memory, the box, line 0x15af); puts into it the nations with a continent
/// (`.continent()`), counting in `.sorted_nation_count()`, and sorts them by reputation (`exe::crt_qsort` with
/// `compare_nations_by_reputation_desc`).
/// Original: `Friendly::build_nation_list` (0x5ca3e0, friendly.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn build_nation_list(this: usize) {
    let this = Friendly(this);
    this.set_sorted_nation_count(0);
    let p = exe::crt_malloc((read_i32(G_NATION_COUNT) as u32).wrapping_mul(4));
    this.set_sorted_nations(p);
    if p == 0 {
        return show_error_at(0x9cd0a0, 0x15af);
    }
    for n in nations_with_continent() {
        let k = this.sorted_nation_count();
        write_usize(this.sorted_nations().wrapping_add((k as isize * 4) as usize), n);
        this.set_sorted_nation_count(k + 1);
    }
    sort_by_reputation(this.sorted_nations(), this.sorted_nation_count() as u32);
}

/// Club of the player's contract (stored in G_CONTRACT_LOOKUP_RESULT), or 0 without contract or for contract type 5
/// (+0x35 & 0x3f).
pub(crate) unsafe fn contract_club_except_type5(p: Staff) -> usize {
    let c = Contract(exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), p));
    write_usize(G_CONTRACT_LOOKUP_RESULT, c.addr());
    if c.is_null() || c.contract_type() & 0x3f == 5 {
        0
    } else {
        read_usize(G_CLUB_TABLE).wrapping_add(c.club().wrapping_mul(club::SIZE))
    }
}

/// Body of Staff_Records::add_month_award_record (`add_month_award_record`): history entry 0x33, award count for a manager, contract
/// renewal and thank-you news for a player; `gravar` false skips the history file entry (comparison copy).
pub(crate) unsafe fn add_month_award_record_body(this: usize, p: Staff, club: usize, prize: usize, a4: u32, a5: u32, write: bool) {
    let mut e = history_entry();
    stamp_game_date(e.as_mut_ptr());
    e[0xc] = 0x33;
    put_i32(&mut e, 8, if club != 0 { read_usize(club) as i32 } else { -1 });
    put_i32(&mut e, 0xd, read_usize(prize) as i32);
    put_i32(&mut e, 0x11, (a4 & 0xff) as i32);
    put_i32(&mut e, 0x15, (a5 & 0xffff) as i32);
    append_person_history_by_id(write, this, read_usize(p.addr()), &e);
    let (t3d, t28) = (p.job_for_club(), p.job_for_nation());
    if t3d == 5 || t3d == 0xc || t28 == 5 || t28 == 0xc {
        let r = ManagerRecord(staff_records_manager_record(this, p));
        if !r.is_null() {
            covered!("cpv_13 manager award");
            let a = (r.addr() + manager_record::AWARDS) as *mut u16;
            core::ptr::write_unaligned(a, core::ptr::read_unaligned(a).wrapping_add(1)); // cpv13: counts the prize
        }
        return;
    }
    if p.player().is_null() {
        return;
    }
    let c = Contract(exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), p));
    write_usize(G_CONTRACT_LOOKUP_RESULT, c.addr());
    if c.is_null() || c.contract_type() & 0x3f == 5 {
        return;
    }
    if read_usize(G_CLUB_TABLE).wrapping_add(c.club().wrapping_mul(club::SIZE)) == 0 {
        return;
    }
    let k = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), p, contract_club_except_type5(p)));
    if k.is_null() {
        return;
    }
    let gt = read_usize(G_TRANSFER_MANAGER);
    if gt != 0 {
        if exe::date_days_since(G_CURRENT_DATE, (k.date_started()) as u32, read_usize(k.addr() + contract::DATE_STARTED + 4) as u32) > 0x12c {
            let x = ShortlistSlot(exe::shortlist_manager_find_club_shortlist_entry(read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SHORTLIST_MANAGER), contract_club_except_type5(p), p, 0, 0));
            if !x.is_null() && x.target_staff_id() == read_usize(p.addr()) {
                covered!("cpv_13 renewal");
                offer_renewal(p.addr());
            }
        }
    }
    if (k.grievances() as usize) != 0 {
        return;
    }
    let v59 = (p.loyalty() as u8) as i8;
    if v59 <= 0xf { // cpv13: o +0x59
        return;
    }
    if (p.professionalism() as u8) as i8 <= 0xa { // cpv13: o +0x5b
        return;
    }
    covered!("cpv_13 thanks draw");
    if exe::utils_random(v59 as i32) <= 5 {
        return;
    }
    exe::news_post_player_credits_manager_for_award(p, club, prize);
}

/// the club's reputation tier 1..5 (2000, 4000, 6000 and 8000)
/// Original: `friendly_club_reputation_tier` (0x5c52d0, friendly.cpp, stdcall, ret 4).
pub(crate) unsafe extern "stdcall" fn friendly_club_reputation_tier(club: usize) -> u8 {
    let club = Club(club);
    let r = club.reputation();
    if r >= 0x1f40 {
        5
    } else if r >= 0x1770 {
        4
    } else if r >= 0xfa0 {
        3
    } else {
        1 + (r >= 0x7d0) as u8
    }
}

/// the rest days around a friendly by kind: 2 for kinds 1 and 10, 3 for kind 2, 1 for 0, 3, 4 and 11; any other kind,
/// the error box (friendly.cpp, line 0xf18) and 1
/// Original: `friendly_get_rest_days_for_kind` (0x5c74d0, friendly.cpp, stdcall, ret 4).
pub(crate) unsafe extern "stdcall" fn friendly_get_rest_days_for_kind(kind: u32) -> u8 {
    match kind as u8 as i8 {
        1 | 10 => 2,
        2 => 3,
        0 | 3 | 4 | 11 => 1,
        _ => {
            show_error_at(0x9cd0a0, 0xf18);
            1
        }
    }
}

/// True if date a is after date b (year unsigned, then day signed).
pub(crate) unsafe fn friendly_date_after(a: usize, b: usize) -> bool {
    let (aa, ab) = (read_u16(a + 2), read_u16(b + 2));
    aa > ab || (aa == ab && read_u16(a) as i16 > read_u16(b) as i16)
}

/// `today.update_for_date(active)`: the friendlies' day: on the pre-season days plans the AI friendlies and cancels old
/// tournaments; every day creates the planned friendlies, answers requests and expires tournaments, requests and
/// invitations.
///
/// With `active`, on the two pre-season days (`.preseason_plan_day_b()`, `.preseason_plan_day_a()`) and with the game
/// start `G_GAME_START_DATE` up to today + 8 weeks (`FN_DATE_ADD_WEEKS`; after that, nothing more on the day): stores
/// today in `friendly::PRESEASON_BASE_DATE`, plans the AI pre-season (`exe::friendly_plan_ai_preseason_friendlies`) and
/// cancels (`exe::friendly_cancel_tournament`) the tournaments in use (`tournament_slot::COMPETITION`) dated more than
/// a year ago (`exe::date_sub_weeks`, `exe::date_operator_3c`). Every day: creates the planned friendlies
/// (`exe::friendly_create_due_planned_friendlies`), updates the national teams' friendlies
/// (`exe::friendly_update_international_friendlies`), takes out and answers the tournament replies
/// (`.pending_tournament_list()`, `exe::friendly_process_tournament_replies`) and answers the friendly replies
/// (`.request_reply_list()`, `exe::friendly_process_friendly_reply`), removes the requests without clubs or expired
/// (`.friendly_match_list()`), cancels the tournaments not in use whose date − 2 days (`exe::date_sub_days`) has passed
/// and zeroes the expired invitations (`.scheduled_slot_list()`, 10 items of 0x19 bytes, the date at +9, the flag at
/// +0x15). Returns 1.
/// Original: `Friendly::update_for_date` (0x5c2460, friendly.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn friendly_update_for_date(this: usize, today: usize, active: u32) -> u32 {
    let this = Friendly(this);
    if active == 0 {
        return 1;
    }
    let weeks: unsafe extern "thiscall" fn(usize, *mut [u8; 8], u32) -> usize = core::mem::transmute(FN_DATE_ADD_WEEKS);
    let day = read_u16(today) as i16 as i32;
    if day == this.preseason_plan_day_b() as i32 || day == this.preseason_plan_day_a() as i32 {
        let mut t = [0u8; 8];
        let limit = weeks(today, &mut t, 8);
        if friendly_date_after(G_GAME_START_DATE, limit) {
            return 1;
        }
        exe::date_operator_3d(this.addr() + friendly::PRESEASON_BASE_DATE, (&mut t) as *mut [u8; 8] as usize, today);
        covered!("cpt_11 planned the pre-season");
        exe::friendly_plan_ai_preseason_friendlies(this); // cpt11: planejar
        let mut ha_one_year = [0u8; 8];
        exe::date_sub_weeks(G_CURRENT_DATE, &mut ha_one_year, 0x34);
        let lo = u32::from_le_bytes([ha_one_year[0], ha_one_year[1], ha_one_year[2], ha_one_year[3]]);
        let hi = u32::from_le_bytes([ha_one_year[4], ha_one_year[5], ha_one_year[6], ha_one_year[7]]);
        for k in 0..0x7f {
            let e = this.addr() + friendly::TOURNAMENT_SLOTS + k * 0x69;
            if read_usize(e) != 0 && exe::date_operator_3c(e + tournament_slot::START_DATE, lo, hi) != 0 && read_usize(e + tournament_slot::COMPETITION) != 0 {
                exe::friendly_cancel_tournament(this, e, 0);
            }
        }
    }
    exe::friendly_create_due_planned_friendlies(this);
    exe::friendly_update_international_friendlies(this);
    let l = this.pending_tournament_list();
    if !l.is_null() {
        let count = read_u16(l.addr()) as i16;
        l.set_cursor(l.head());
        if count > 0 {
            let mut n = count as i32;
            loop {
                let item = exe::llist_get_next(this.pending_tournament_list());
                if item != 0 {
                    let r = read_usize(item);
                    exe::llist_remove(this.pending_tournament_list(), item);
                    exe::friendly_process_tournament_replies(this, r, 1, 0);
                }
                let l = this.pending_tournament_list();
                n -= 1;
                l.set_cursor(l.head());
                if n == 0 {
                    break;
                }
            }
        }
    }
    let l = this.request_reply_list();
    if l != 0 {
        write_usize(l + llist::CURSOR, read_usize(l + llist::HEAD));
        let mut item = exe::llist_get_next(this.request_reply_list());
        while item != 0 {
            exe::friendly_process_friendly_reply(this, read_usize(item), 0);
            item = exe::llist_get_next(this.request_reply_list());
        }
    }
    let l = this.friendly_match_list();
    if !l.is_null() {
        l.set_cursor(l.head());
        let mut p = exe::llist_get_next(this.friendly_match_list());
        while p != 0 {
            if read_usize(p + friendly_match::HOME_CLUB) == 0 || read_usize(p + friendly_match::AWAY_CLUB) == 0 {
                exe::llist_remove(this.friendly_match_list(), p);
            }
            // simplification: like the original, the request date is looked at even after removing it (the block already removed)
            if friendly_date_after(today, p) {
                exe::llist_remove(this.friendly_match_list(), p);
            }
            p = exe::llist_get_next(this.friendly_match_list());
        }
    }
    for k in 0..0x7f {
        let e = this.addr() + friendly::TOURNAMENT_SLOTS + k * 0x69;
        if read_usize(e) != 0 && read_usize(e + tournament_slot::COMPETITION) == 0 {
            let mut t = [0u8; 8];
            let end = exe::date_sub_days(e + tournament_slot::START_DATE, (&mut t) as *mut [u8; 8] as usize, 2);
            if friendly_date_after(today, end) {
                exe::friendly_cancel_tournament(this, e, 0);
            }
        }
    }
    let l = this.scheduled_slot_list();
    if l != 0 {
        write_usize(l + llist::CURSOR, read_usize(l + llist::HEAD));
        let mut item = exe::llist_get_next(this.scheduled_slot_list());
        while item != 0 {
            for k in 0..10 {
                let s = item + 0x15 + k * 0x19;
                let mut t = [0u8; 8];
                let end = exe::date_sub_days(s - 0xc, (&mut t) as *mut [u8; 8] as usize, 2);
                if friendly_date_after(today, end) {
                    write_usize(s, 0);
                }
            }
            item = exe::llist_get_next(this.scheduled_slot_list());
        }
    }
    // simplification: the original does `mov al, 1` and leaves leftovers above; the caller tests the byte
    1
}

/// `Friendly::plan_ai_preseason_friendlies()`: builds one candidate per club with a nation, sorts them, sets the
/// windows and plans tournaments, tours and friendlies.
///
/// Builds a 0x16-byte candidate (+0 the club id, +4 zero, `preseason_candidate::REPUTATION_BAND` the band = reputation
/// `club::REPUTATION` / 500, `preseason_candidate::NATION_ID` the nation id, `preseason_candidate::OPPONENTS` and
/// `preseason_candidate::PLANNED_DATES` null lists,
/// `preseason_candidate::WINDOW_START`/`preseason_candidate::WINDOW_END` the window −1) for each club (`G_CLUB_TABLE`,
/// `club::SIZE` bytes, `G_CLUB_COUNT` of them) that is not a national side (`exe::database_is_national_team`) and has a
/// nation (`club::NATION`); sorts the candidates by band (qsort `exe::crt_qsort` with
/// `compare_friendly_candidates_by_band`) and a pointer vector by nation and band
/// (`compare_friendly_candidate_ptrs_by_nation`); sets the windows (`exe::friendly_set_preseason_windows`), plans
/// tournaments and tours (`exe::friendly_plan_preseason_tournaments_and_tours`) and the friendlies
/// (`exe::friendly_plan_club_friendlies`); frees the candidates' lists (`exe::drop_llist` + `exe::crt_operator_delete`)
/// and the two vectors (`exe::crt_free`). Without memory for the candidates: the box (line 0x18a).
/// Original: `Friendly::plan_ai_preseason_friendlies` (0x5c27a0, friendly.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn plan_ai_preseason_friendlies(this: usize) {
    let v = exe::crt_malloc((read_usize(G_CLUB_COUNT) as u32).wrapping_mul(0x16));
    if v == 0 {
        return show_error_at(0x9cd0a0, 0x18a);
    }
    let mut n: i16 = 0;
    let mut club = read_usize(G_CLUB_TABLE);
    let mut i: i32 = 0;
    if read_usize(G_CLUB_COUNT) as i32 > 0 {
        loop {
            if exe::database_is_national_team(club) == 0 && read_usize(club + club::NATION) != 0 {
                let r = v + n as usize * 0x16;
                let rep = read_u16(club + club::REPUTATION) as i16 as i32;
                covered!("cpt_11 pre-season candidate");
                let band = (rep / 500) as u8; // cpt11: a faixa
                write_usize(r, read_usize(club));
                write_u8(r + 4, 0);
                write_u8(r + preseason_candidate::REPUTATION_BAND, band);
                write_usize(r + preseason_candidate::NATION_ID, read_usize(read_usize(club + club::NATION)));
                write_usize(r + preseason_candidate::OPPONENTS, 0);
                write_usize(r + preseason_candidate::PLANNED_DATES, 0);
                write_u16(r + preseason_candidate::WINDOW_START, 0xffff);
                write_u16(r + preseason_candidate::WINDOW_END, 0xffff);
                n += 1;
            }
            club += club::SIZE;
            i += 1;
            if i as i16 as i32 >= read_usize(G_CLUB_COUNT) as i32 {
                break;
            }
        }
    }
    let ns = n as i32;
    exe::crt_qsort(v, ns as u32, 0x16, 0x5c5270);
    let p = exe::crt_malloc((ns as u32).wrapping_mul(4)); // the original does not check
    for k in 0..ns.max(0) as usize {
        write_usize(p + k * 4, v + k * 0x16);
    }
    exe::crt_qsort(p, ns as u32, 4, 0x5c5290);
    exe::friendly_set_preseason_windows(this, p, ns);
    exe::friendly_plan_preseason_tournaments_and_tours(this, v, p, ns);
    exe::friendly_plan_club_friendlies(this, v, p, ns);
    for k in 0..ns.max(0) as usize {
        for l in [read_usize(v + k * 0x16 + preseason_candidate::OPPONENTS), read_usize(v + k * 0x16 + preseason_candidate::PLANNED_DATES)] {
            if l != 0 {
                exe::drop_llist(l);
                exe::crt_operator_delete(l);
            }
        }
    }
    exe::crt_free(v);
    exe::crt_free(p);
}

/// Work of `set_preseason_windows` over the `n` candidate pointers `ptrs` (sorted by nation and band): for each in-use league nation,
/// computes the pre-season friendly window and writes it on that nation's candidates.
///
/// For each of the 35 entries of [0xb63d60] (0x48 bytes: +0 the nation, +0x26 the league, +0x2a the start) whose nation
/// is in use (+0x11c): the end of the window is the start − 1 week (`exe::date_sub_weeks`), in days from today, and the beginning is
/// 18 days earlier (at least 3). It finds (bsearch `exe::crt_bsearch` with `compare_friendly_candidate_ptrs_by_nation`) the nation's first candidate and writes the
/// window (+0xe, +0x10) on the following ones while the club belongs to the nation (excluding the last one of the
/// array, as in the original); the first and the last club of the league table (+0xa7 of the type-1 competition) get a
/// new list (`exe::crt_operator_new` + `exe::new_llist`) at +0x12.
///
/// With `gravar` false it only builds the list (candidate, beginning, end, new list). The original computes the league
/// start date (e + days, type 2) and does not use it.
pub(crate) unsafe fn set_friendly_windows(ptrs: usize, n: i32, write: bool) -> Vec<(usize, i16, i16, bool)> {
    let mut plan = Vec::new();
    for k in 0..0x23 {
        let ent = G_LEAGUE_TABLE + k * 0x48;
        let nation = Nation(read_usize(ent));
        if nation.is_null() || nation.league_selected() == 0 {
            continue;
        }
        let (mut prim, mut ult) = (u32::MAX as usize, u32::MAX as usize);
        let lg = read_usize(ent + key_nation_record::LEAGUE_COMP);
        let comp = Cup(if lg != 0 { read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_usize(lg) * 4) } else { 0 });
        if !comp.is_null() && comp.comp_type() == comp_type::CUP {
            if write {
                // the league start dates that the original builds and does not use (locals only)
                let (mut t1, mut t2, mut t3, mut t4, mut t5, mut t6) = ([0u8; 8], [0u8; 8], [0u8; 8], [0u8; 8], [0u8; 8], [0u8; 8]);
                let x = CupRound(comp.round_table());
                let year = (x.year_offset() as i8) as i16 as u16 as u32;
                let r = exe::new_date((&mut t1) as *mut [u8; 8] as usize, (x.day() as u16) as u32, year);
                exe::date_operator_3d((&mut t2) as *mut [u8; 8] as usize, (&mut t3) as *mut [u8; 8] as usize, r);
                if x.legs() == 2 {
                    let r = exe::new_date((&mut t4) as *mut [u8; 8] as usize, (x.day() as u16) as u32, year);
                    let r = exe::date_add_days(r, (&mut t5) as *mut [u8; 8] as usize, (x.leg_gap_days() as i8) as i16 as u16 as u32);
                    exe::date_operator_3d((&mut t6) as *mut [u8; 8] as usize, (&mut t3) as *mut [u8; 8] as usize, r);
                }
            }
            let t = comp.team_table();
            let a = read_usize(t);
            prim = if a != 0 { read_usize(a) } else { u32::MAX as usize };
            let b = read_usize(t + 6);
            ult = if b != 0 { read_usize(b) } else { u32::MAX as usize };
        }
        let mut l = [0u8; 8];
        exe::date_sub_weeks(ent + key_nation_record::START_DATE, &mut l, 1);
        let dano = u16::from_le_bytes([l[2], l[3]]).wrapping_sub(read_u16(G_CURRENT_DATE_YEAR));
        let end = (dano as u32).wrapping_mul(365).wrapping_sub(read_usize(G_CURRENT_DATE) as u32)
            .wrapping_add(u32::from_le_bytes([l[0], l[1], l[2], l[3]])) as u16 as i16;
        let mut start = end.wrapping_sub(18); // cpt11: the window start
        if start < 3 {
            start = 3;
        }
        let mut key = [0u8; 0x16];
        key[5] = 0xff;
        key[6..10].copy_from_slice(&(read_usize(nation.addr()) as u32).to_le_bytes());
        let pchave = key.as_ptr() as usize;
        let mut q = exe::crt_bsearch((&pchave) as *const usize as usize, ptrs, n as u32, 4, 0x5c5290);
        if q == 0 {
            continue;
        }
        while q > ptrs {
            q -= 4;
            if read_usize(read_usize(q) + 6) != read_usize(nation.addr()) {
                q += 4;
                break;
            }
        }
        let ate = ptrs.wrapping_add((n as usize).wrapping_mul(4)).wrapping_sub(4);
        while q < ate {
            let c = read_usize(q);
            let id = read_usize(c);
            if read_usize(read_usize(G_CLUB_TABLE) + id * club::SIZE + club::NATION) != nation.addr() {
                break;
            }
            let nova = id == prim || id == ult;
            if write {
                if nova {
                    let m = exe::crt_operator_new(0xe);
                    write_usize(c + preseason_candidate::PLANNED_DATES, if m != 0 { exe::new_llist(m) } else { 0 });
                }
                covered!("cpt_11 window recorded");
                write_i16(c + preseason_candidate::WINDOW_START, start);
                write_i16(c + preseason_candidate::WINDOW_END, end);
            }
            plan.push((c, start, end, nova));
            q += 4;
        }
    }
    plan
}

/// for each nation in use, writes to its candidates the window up to the season start − 1 week (18 days before, at
/// least 3) and gives a date list to the league's first and last club
/// Original: `Friendly::set_preseason_windows` (0x5c2d40, friendly.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn set_preseason_windows(_this: usize, ptrs: usize, n: i32) {
    set_friendly_windows(ptrs, n, true);
}

/// Compares dates a and b: -1, 0 or 1 (year unsigned, then day signed).
pub(crate) unsafe fn compare_dates(a: usize, b: usize) -> i32 {
    let (aa, ab) = (read_u16(a + 2), read_u16(b + 2));
    if aa != ab {
        return if aa < ab { -1 } else { 1 };
    }
    let (da, db) = (read_u16(a) as i16, read_u16(b) as i16);
    if da < db { -1 } else if da > db { 1 } else { 0 }
}

/// Allocates and constructs a new 0xe-byte LLIST, or 0 on out of memory.
pub(crate) unsafe fn alloc_list() -> usize {
    let m = exe::crt_operator_new(0xe);
    if m != 0 { exe::new_llist(m) } else { 0 }
}

/// `this.schedule_tour_matches(cand, adv, n)`: schedules a tour: trims the window, draws the start (up to 5 tries) and
/// books one friendly per opponent, 2 days apart, storing the dates in both lists.
///
/// The window is the candidate's (`preseason_candidate::WINDOW_START`..`preseason_candidate::WINDOW_END`) cut by the
/// first opponent's (if he has one) and shortened by 2n + 1 days; without room, 0. Up to 5 tries: the start moves by a
/// draw (`exe::utils_random`) of the width (the start stays moved between tries, as in the original), the first match
/// is the season start (`friendly::PRESEASON_BASE_DATE`) + start and the last one that + 2n + 1 (`exe::date_add_days`);
/// a date already stored in the candidate's list (`preseason_candidate::PLANNED_DATES`) after the first − 2 days or
/// before the last + 2 spoils the try (with any date stored, all of them fail; on the fifth it goes on anyway). Then,
/// for each opponent, with the date free for him (`exe::friendly_is_club_free_on_date`) and the friendly built
/// (`exe::friendly_add_friendly_match`, the club at home), it sends the request (`exe::friendly_send_friendly_request`)
/// and stores the date in both lists (created when missing; `exe::llist_add_tail`); the date moves 2 days per opponent.
/// Returns 1.
/// Original: `Friendly::schedule_tour_matches` (0x5c4040, friendly.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn schedule_tour_matches(this: usize, cand: usize, adv: usize, n: u32) -> u32 {
    let this = Friendly(this);
    let n = n as u8 as i8;
    let mut start = read_u16(cand + preseason_candidate::WINDOW_START) as i16;
    let mut end = read_u16(cand + preseason_candidate::WINDOW_END) as i16;
    let a0 = read_usize(adv);
    let x = read_u16(a0 + preseason_candidate::WINDOW_START) as i16;
    if x != -1 {
        if x > start {
            start = x;
        }
        let y = read_u16(a0 + preseason_candidate::WINDOW_END) as i16;
        if y < end {
            end = y;
        }
    }
    let width = (n as u8).wrapping_mul(2).wrapping_add(1) as i8 as i16; // cpt12: the tour width
    end = end.wrapping_sub(width);
    if start >= end {
        return 0;
    }
    covered!("cpt_12 tour window");
    let (mut d1, mut d2, mut t, mut u) = ([0u8; 8], [0u8; 8], [0u8; 8], [0u8; 8]);
    exe::date_date_54a110((&mut d1) as *mut [u8; 8] as usize);
    exe::date_date_54a110((&mut d2) as *mut [u8; 8] as usize);
    let mut attempts: i8 = 0;
    while attempts < 5 {
        let mut ok = true;
        start = start.wrapping_add(exe::utils_random(end as i32 - start as i32) as i16);
        let r = exe::date_add_days(this.addr() + friendly::PRESEASON_BASE_DATE, (&mut t) as *mut [u8; 8] as usize, start as u16 as u32);
        exe::date_operator_3d((&mut d1) as *mut [u8; 8] as usize, (&mut u) as *mut [u8; 8] as usize, r);
        let r = exe::date_add_days(d1.as_ptr() as usize, (&mut t) as *mut [u8; 8] as usize, width as u16 as u32);
        exe::date_operator_3d((&mut d2) as *mut [u8; 8] as usize, (&mut u) as *mut [u8; 8] as usize, r);
        let l = read_usize(cand + preseason_candidate::PLANNED_DATES);
        if l == 0 {
            break;
        }
        write_u32(l + llist::CURSOR, read_usize(l + llist::HEAD) as u32);
        let mut item = exe::llist_get_next(read_usize(cand + preseason_candidate::PLANNED_DATES));
        while item != 0 {
            let before = exe::date_sub_days(d1.as_ptr() as usize, (&mut t) as *mut [u8; 8] as usize, 2);
            let estraga = if compare_dates(before, item) < 0 {
                true
            } else {
                let after = exe::date_add_days(d2.as_ptr() as usize, (&mut u) as *mut [u8; 8] as usize, 2);
                compare_dates(after, item) > 0
            };
            if estraga {
                ok = false;
                break;
            }
            item = exe::llist_get_next(read_usize(cand + preseason_candidate::PLANNED_DATES));
        }
        attempts += 1;
        if ok {
            break;
        }
    }
    let club = read_usize(G_CLUB_TABLE) + read_usize(cand) * club::SIZE;
    let mut p = adv;
    for k in 0..(n as i32).max(0) {
        let other = read_usize(G_CLUB_TABLE) + read_usize(read_usize(p)) * club::SIZE;
        if (exe::friendly_is_club_free_on_date(this, &mut d1, other, 0) as usize) != 0 {
            let m = exe::friendly_add_friendly_match(this, club, (&mut d1) as *mut [u8; 8] as usize, other, 0); // cpt12: the home club
            if m != 0 {
                covered!("cpt_12 tour match scheduled");
                exe::friendly_send_friendly_request(this, m);
                if read_usize(cand + preseason_candidate::PLANNED_DATES) == 0 {
                    let l = alloc_list();
                    write_u32(cand + preseason_candidate::PLANNED_DATES, l as u32);
                }
                if read_usize(read_usize(p) + preseason_candidate::PLANNED_DATES) == 0 {
                    let l = alloc_list();
                    write_u32(read_usize(p) + preseason_candidate::PLANNED_DATES, l as u32);
                }
                exe::llist_add_tail(read_usize(cand + preseason_candidate::PLANNED_DATES), (&mut d1) as *mut [u8; 8] as usize, 8);
                exe::llist_add_tail(read_usize(read_usize(p) + preseason_candidate::PLANNED_DATES), (&mut d1) as *mut [u8; 8] as usize, 8);
            }
        }
        p += 4;
        if k + 1 < n as i32 {
            covered!("cpt_12 next match date");
        }
        let r = exe::date_add_days(d1.as_ptr() as usize, (&mut t) as *mut [u8; 8] as usize, 2); // cpt12: the next match
        exe::date_operator_3d((&mut d1) as *mut [u8; 8] as usize, (&mut u) as *mut [u8; 8] as usize, r);
    }
    1
}

/// candidate comparator by band (+5), highest first
/// Original: `compare_friendly_candidates_by_band` (0x5c5270, friendly.cpp, cdecl).
pub(crate) unsafe extern "C" fn compare_friendly_candidates_by_band(a: usize, b: usize) -> i32 {
    read_i8(b + 5) as i32 - read_i8(a + 5) as i32
}

/// comparator of candidate pointers by nation (+6) and, within a nation, by band (except 0xff)
/// Original: `compare_friendly_candidate_ptrs_by_nation` (0x5c5290, friendly.cpp, cdecl).
pub(crate) unsafe extern "C" fn compare_friendly_candidate_ptrs_by_nation(a: usize, b: usize) -> i32 {
    let (ca, cb) = (read_usize(a), read_usize(b));
    let dif = (read_usize(ca + 6) as u32).wrapping_sub(read_usize(cb + 6) as u32) as i32;
    if dif != 0 {
        return dif;
    }
    let (fa, fb) = (read_u8(ca + 5), read_u8(cb + 5));
    if fa == 0xff || fb == 0xff {
        return 0;
    }
    fb as i8 as i32 - fa as i8 as i32
}

/// Allocates and constructs a new 0xe-byte LLIST; 0 on out of memory.
pub(crate) unsafe fn alloc_empty_list() -> usize {
    let p = exe::crt_operator_new((0xe) as u32);
    if p != 0 { exe::new_llist(p) } else { 0 }
}

/// Appends a copy of n bytes at p to list l (0x68d0d0); returns the copy or 0.
pub(crate) unsafe fn list_append_copy(l: usize, p: usize, n: u32) -> usize {
    exe::llist_add_tail(l, p, n)
}

/// Friendly::get_club_date_status (0x5c75a0) of a date for the club, checking the stadium; 1 = free.
pub(crate) unsafe fn club_date_status(this: Friendly, club: usize, data: usize) -> u8 {
    let status: unsafe extern "thiscall" fn(usize, usize, usize, *mut u32, *mut u32, *mut u32, u32, u32, u32, u32) -> u8 =
        core::mem::transmute(FN_FRIENDLY_GET_CLUB_DATE_STATUS);
    let (mut t, mut m, mut q) = (0u32, 0u32, 0u32);
    status(this.addr(), club, data, &mut t, &mut m, &mut q, 0, 0, 0, 1)
}

/// `Friendly::create_due_planned_friendlies()`: walks the AI friendly plan up to today + 1 week, creating the
/// friendlies that are due and sending the requests; when the plan is used up, frees the array.
///
/// With the AI friendly plan (`.planned_friendlies()`, 20-byte entries: +0 the date, `planned_friendly::HOST_CLUB_ID`
/// club A, `planned_friendly::HOME_CLUB_ID` B, `planned_friendly::AWAY_CLUB_ID` C; the index at `.planned_next_index()`
/// and the count at `.planned_count()`), it advances the index: an entry dated before today + 1 week
/// (`exe::date_add_weeks`) is skipped; a later date stops; on the date, with A, B and C valid and B and C free on the
/// date (`club_date_status` = 1), it creates the friendly (`exe::friendly_add_friendly_match`: A against C at home if A
/// = B; otherwise A against B away) and sends the request (`exe::friendly_send_friendly_request`). Plan used up: frees
/// the array (`exe::crt_free`) and zeroes `.planned_friendlies()`, `.planned_count()` and `.planned_capacity()`.
/// Original: `Friendly::create_due_planned_friendlies` (0x5c2ae0, friendly.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn create_due_planned_friendlies(this: usize) {
    let this = Friendly(this);
    let mut target = [0u8; 8];
    exe::date_add_weeks(G_CURRENT_DATE, &mut target, 1);
    if this.planned_friendlies() == 0 {
        return;
    }
    let (dia, ano) = (u16::from_le_bytes([target[0], target[1]]), u16::from_le_bytes([target[2], target[3]]));
    while (this.planned_next_index() as i32) < this.planned_count() as i32 {
        let i = this.planned_next_index();
        let e = this.planned_friendlies().wrapping_add(i.wrapping_mul(20));
        let (edia, eano) = (read_u16(e), read_u16(e + 2));
        if eano == ano && edia == dia {
            let (a, b, c) = (read_usize(e + planned_friendly::HOST_CLUB_ID), read_usize(e + planned_friendly::HOME_CLUB_ID), read_usize(e + planned_friendly::AWAY_CLUB_ID));
            if a == u32::MAX as usize || c == u32::MAX as usize || b == u32::MAX as usize {
                this.set_planned_next_index(i.wrapping_add(1));
                continue;
            }
            let mut data = [0u8; 8]; // copy of the entry date
            core::ptr::copy_nonoverlapping(e as *const u8, data.as_mut_ptr(), 8);
            let pdata = data.as_mut_ptr() as usize;
            if club_date_status(this, usa_mls_all_stars_club_by_index(b), pdata) == 1 && club_date_status(this, usa_mls_all_stars_club_by_index(c), pdata) == 1 {
                let e = this.planned_friendlies().wrapping_add(this.planned_next_index().wrapping_mul(20));
                covered!("cps_12 planned friendly");
                let m = if a == b { exe::friendly_add_friendly_match(this, usa_mls_all_stars_club_by_index(a), e, usa_mls_all_stars_club_by_index(c), 1) } else { exe::friendly_add_friendly_match(this, usa_mls_all_stars_club_by_index(a), e, usa_mls_all_stars_club_by_index(b), 0) }; // cps12: criar
                if m != 0 {
                    exe::friendly_send_friendly_request(this, m);
                }
            }
            this.set_planned_next_index(this.planned_next_index().wrapping_add(1));
            continue;
        }
        // dates: unsigned year, signed day
        if ano < eano || (ano == eano && (dia as i16) < edia as i16) {
            return; // the entry is from later
        }
        if ano > eano || (dia as i16) > edia as i16 {
            this.set_planned_next_index(i.wrapping_add(1)); // fell behind
        }
    }
    exe::crt_free(this.planned_friendlies());
    this.set_planned_friendlies(0);
    this.set_planned_count(0);
    this.set_planned_capacity(0);
}

/// True if the club's stadium (+0x69) already has a match on the date in any slice (`is_stadium_in_use`); false without stadium.
pub(crate) unsafe fn stadium_busy_on(club: Club, data: usize) -> bool {
    let stadium = club.stadium().addr();
    if stadium == 0 {
        return false;
    }
    // simplification: the original pushes the day and the year (words) with register leftovers on top; 0x5ae870 reads the words
    exe::fixture_manager_is_stadium_in_use(read_usize(G_FIXTURE_MANAGER), stadium, read_u16(data) as u32, read_u16(data + 2) as u32, u32::MAX) != 0
}

/// True if the stadium of the home side (the club when em_casa, else the opponent) is busy on the date.
pub(crate) unsafe fn home_stadium_busy_on(club: usize, data: usize, opponent: usize, in_home: u32) -> bool {
    if in_home != 0 {
        stadium_busy_on(Club(club), data)
    } else {
        opponent != 0 && stadium_busy_on(Club(opponent), data)
    }
}

/// `this.add_friendly_match(club, data, opponent, in_home)`: reuses the club's open invitation or builds a new
/// friendly; with the home side's stadium free, stores the date, the clubs and the venue and puts it in the list.
///
/// Reuses the club's open invitation (`exe::friendly_find_friendly_match` without a date) or builds a new 0x19-byte
/// friendly (`exe::crt_operator_new`; `exe::date_date_54a110`; without memory: the box, line 0xe6b, and 0). If the
/// stadium of the home side is busy on the date (`home_stadium_busy_on`): 0 (the new one is not freed, as in the
/// original). Stores the date (`exe::date_operator_3d`), `friendly_match::REQUESTING_CLUB` the club,
/// `friendly_match::STATUS` = 1, +8 = 0 and the home (`friendly_match::HOME_CLUB`) and away
/// (`friendly_match::AWAY_CLUB`) sides. Without the friendlies list (`.friendly_match_list()`), creates it
/// (`alloc_empty_list`; without memory: the box, line 0xe9f, frees the friendly and 0). The reused one is returned; the
/// new one goes as a copy into the list (`list_append_copy`; on failure: the box, line 0xeac, and 0), is freed
/// (`exe::crt_operator_delete`) and the copy is returned.
/// Original: `Friendly::add_friendly_match` (0x5c6f00, friendly.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn add_friendly_match(this: usize, club: usize, data: usize, opponent: usize, in_home: u32) -> usize {
    let this = Friendly(this);
    let mut reused = false;
    let mut m = exe::friendly_find_friendly_match(this, 0, club);
    if m != 0 {
        reused = true;
    } else {
        let p = exe::crt_operator_new(0x19 as u32);
        m = if p != 0 { exe::date_date_54a110(p); p } else { 0 };
        if m == 0 {
            show_error_at(0x9cd0a0, 0xe6b);
            return 0;
        }
    }
    if home_stadium_busy_on(club, data, opponent, in_home) {
        return 0;
    }
    let mut copy = [0u8; 8];
    write_usize(m + friendly_match::REQUESTING_CLUB, club);
    exe::date_operator_3d(m, (&mut copy) as *mut [u8; 8] as usize, data);
    write_u8(m + friendly_match::STATUS, 1);
    write_usize(m + 8, 0);
    let (mandante, visitante) = if in_home != 0 {
        covered!("cps_12 home friendly");
        (club, opponent) // cps12: the home club
    } else {
        (opponent, club)
    };
    write_usize(m + friendly_match::HOME_CLUB, mandante);
    write_usize(m + friendly_match::AWAY_CLUB, visitante);
    if this.friendly_match_list().is_null() {
        let l = alloc_empty_list();
        this.set_friendly_match_list(Llist(l));
        if l == 0 {
            show_error_at(0x9cd0a0, 0xe9f);
            exe::crt_operator_delete(m);
            return 0;
        }
    }
    if reused {
        return m;
    }
    let c = list_append_copy(this.friendly_match_list().addr(), m, 0x19);
    if c == 0 {
        show_error_at(0x9cd0a0, 0xeac);
        exe::crt_operator_delete(m);
        return 0;
    }
    exe::crt_operator_delete(m);
    c
}

/// `this.plan_friendly_on_free_date(host, home, away)`: draws a date in both clubs' window and, with both free, books
/// the friendly and links both clubs' dates and opponents.
///
/// The window is the home club's (`preseason_candidate::WINDOW_START`..`preseason_candidate::WINDOW_END`, signed words)
/// cut by the away club's (if `preseason_candidate::WINDOW_START` ≠ −1); empty: 0. Draws an offset
/// (`exe::utils_random`) and the date = season start (`friendly::PRESEASON_BASE_DATE`) + window start + draw
/// (`exe::date_add_days`). Up to 5 times, both being free on the date (`exe::friendly_candidate_has_nearby_date` = 0
/// for both) marks it found; the flag starts in the slot of the away argument, which the original zeroes beforehand.
/// Not found: 0. Found: the friendly goes in (`exe::friendly_add_planned_friendly`), the date goes into both clubs'
/// date lists (`preseason_candidate::PLANNED_DATES`, created when missing; 8 bytes), each one goes into the other's
/// opponent list (`preseason_candidate::OPPONENTS`; the first 4 bytes of the candidate) and the counts (+4) go up.
/// Returns 1.
/// Original: `Friendly::plan_friendly_on_free_date` (0x5c4380, friendly.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn plan_friendly_on_free_date(this: usize, host: usize, home: usize, away: usize) -> u32 {
    let this = Friendly(this);
    let mut start = read_i16(home + preseason_candidate::WINDOW_START);
    let mut end = read_i16(home + preseason_candidate::WINDOW_END);
    let fini = read_i16(away + preseason_candidate::WINDOW_START);
    if fini != -1 {
        if fini > start {
            start = fini;
        }
        let ffim = read_i16(away + preseason_candidate::WINDOW_END);
        if ffim < end {
            end = ffim;
        }
    }
    if start >= end {
        return 0;
    }
    let n = (start as i32).wrapping_add(exe::utils_random(end as i32 - start as i32)); // cps12: the drawn day
    let mut data = [0u8; 8];
    // simplification: the original pushes the whole esi (the low word is the sum, on top a register leftover); 0x54c5b0 reads
    // a palavra
    exe::date_add_days(this.addr() + friendly::PRESEASON_BASE_DATE, (&mut data) as *mut [u8; 8] as usize, n as u16 as u32);
    let pdata = data.as_mut_ptr() as usize;
    let mut found = false;
    let mut k = 0u8;
    loop {
        if k == 5 {
            if !found {
                return 0;
            }
            break;
        }
        if exe::friendly_candidate_has_nearby_date(this, home, pdata) == 0 && exe::friendly_candidate_has_nearby_date(this, away, pdata) == 0 {
            found = true;
        }
        k += 1;
        if found {
            break;
        }
    }
    covered!("cps_12 free date");
    exe::friendly_add_planned_friendly(this, host, home, away, pdata);
    if read_usize(home + preseason_candidate::PLANNED_DATES) == 0 {
        write_usize(home + preseason_candidate::PLANNED_DATES, alloc_empty_list());
    }
    if read_usize(away + preseason_candidate::PLANNED_DATES) == 0 {
        write_usize(away + preseason_candidate::PLANNED_DATES, alloc_empty_list());
    }
    list_append_copy(read_usize(home + preseason_candidate::PLANNED_DATES), pdata, 8);
    list_append_copy(read_usize(away + preseason_candidate::PLANNED_DATES), pdata, 8);
    if read_usize(home + preseason_candidate::OPPONENTS) == 0 {
        write_usize(home + preseason_candidate::OPPONENTS, alloc_empty_list());
    }
    list_append_copy(read_usize(home + preseason_candidate::OPPONENTS), away, 4);
    if read_usize(away + preseason_candidate::OPPONENTS) == 0 {
        write_usize(away + preseason_candidate::OPPONENTS, alloc_empty_list());
    }
    list_append_copy(read_usize(away + preseason_candidate::OPPONENTS), home, 4);
    write_u8(home + 4, read_u8(home + 4).wrapping_add(1));
    write_u8(away + 4, read_u8(away + 4).wrapping_add(1));
    1
}

// simplification: creates friendlies (allocates), sends the requests and frees the plan: it does not run twice. Original only; the copy takes the
// branch (AI preseason, 515 calls up to 2002-06-01).

// simplification: rolls the date and appends to the lists: it does not run twice. Original only; the copy takes the branch.

/// `friendly_is_club_free_on_date(data, club, kind)` (stdcall, ret 0xc; from the friendly scheduling: tours,
/// tournaments, invitation replies and the club's dates status): tells whether the club is free for a friendly on the
/// date: no fixture from the day before to the kind's rest days and, outside national sides, outside the key nation's
/// season.
///
/// The window goes from the day before (`exe::date_sub_days`) to `rest` days later (`exe::date_add_days`; rest 2 for
/// types 1 and 10, 3 for type 2, 1 for types 0, 3, 4 and 11; any other type: the box, line 0xf18, and rest 1). With
/// type ≠ 0, a club that is not a national side and an active key nation (`.league_selected()`), a window falling in
/// the nation's season (start at `G_LEAGUE_WORLD_CUP_START_DATE`, end at `G_LEAGUE_WORLD_CUP_END_DATE`, the 72-byte
/// record from `exe::key_nation_index_of_nation`) does not do. Otherwise, free if `FN_FIXTURE_MANAGER_FIND_FIXTURES`
/// finds no fixture of the club (+0 id) in the window (with a temporary list, destroyed at the end). A null club or
/// date: 0.
/// Original: `friendly_is_club_free_on_date` (0x5c6b70, friendly.cpp, stdcall, ret 0xc).
pub(crate) unsafe extern "stdcall" fn friendly_is_club_free_on_date(data: usize, club: usize, kind: u32) -> u32 {
    let club = Club(club);
    let (mut a, mut b, mut t0, mut t1) = ([0u8; 8], [0u8; 8], [0u8; 8], [0u8; 8]);
    let mut list = [0u8; 0x10];
    let (pa, pb, p0, p1, pl) = (a.as_mut_ptr() as usize, b.as_mut_ptr() as usize, t0.as_mut_ptr() as usize,
        t1.as_mut_ptr() as usize, list.as_mut_ptr() as usize);
    exe::date_date_54a110(pa);
    exe::date_date_54a110(pb);
    exe::new_llist(pl);
    let sai = |r: u32| -> u32 {
        exe::drop_llist(pl);
        r
    };
    if club.is_null() || data == 0 {
        return sai(0);
    }
    let k = kind as u8 as i8;
    let folga: u8 = match k {
        1 | 10 => 2,
        2 => 3,
        0 | 3 | 4 | 11 => 1,
        _ => {
            show_error_at(0x9cd0a0, 0xf18);
            1
        }
    };
    covered!("cpr_13 free club");
    let r = exe::date_sub_days(data, p0, 1); // the day before
    exe::date_operator_3d(pa, p1, r);
    // simplification: the original pushes the slack with the high 16 bits of the pointer that 0x417c10 returned; 0x54c5b0 only reads
    // a palavra
    let r = exe::date_add_days(data, p1, folga as u32);
    exe::date_operator_3d(pb, p0, r);
    let nation = Nation((club.nation().addr() as u32) as usize);
    if k != 0 && exe::database_is_national_team(club) == 0 && !nation.is_null() && nation.league_selected() != 0 {
        let reg = ((exe::key_nation_index_of_nation(nation) as u32) as u8 as i8 as isize * 72) as usize;
        let start = G_LEAGUE_WORLD_CUP_START_DATE.wrapping_add(reg); // the key nation’s season
        let (iano, idia) = (read_u16(start + 2), read_u16(start + 0) as i16);
        if iano < read_u16(pb + 2) || (iano == read_u16(pb + 2) && idia < read_u16(pb + 0) as i16) {
            let end = G_LEAGUE_WORLD_CUP_END_DATE.wrapping_add(reg);
            let (fano, fdia) = (read_u16(end + 2), read_u16(end + 0) as i16);
            if fano > read_u16(pa + 2) || (fano == read_u16(pa + 2) && fdia > read_u16(pa + 0) as i16) {
                return sai(0); // the window falls within the season
            }
        }
    }
    // days and years are passed as the original’s dwords (the word and the 2 following bytes of the date)
    let games: unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, usize, u32, u32, u32) -> u32 =
        core::mem::transmute(FN_FIXTURE_MANAGER_FIND_FIXTURES);
    let n = games(read_u32(G_FIXTURE_MANAGER) as usize, read_u32(pa), read_u32(pa + 2), read_u32(pb), read_u32(pb + 2), read_u32(club.addr()),
        pl, u32::MAX, 0xffff_fffe, u32::MAX);
    if n as u16 != 0 {
        covered!("cpr_13 busy");
        return sai(0); // there is a match in the window
    }
    sai(1)
}

/// `this.is_banned_nation_pair(a, b)`: returns 1 when (a, b), (a, −1) or (−1, b) is among the banned pairs, else 0.
///
/// It walks the banned pairs (8-byte vector at `.banned_nation_pairs()`, count as a signed byte at
/// `.banned_pair_count()`). Otherwise 0: the rest of the original (Australia, New Zealand and Oceania,
/// 0x9cf224/0x9cf3f4/0x9cfa18, through the nations table) only reads and always falls into the `xor eax, eax`.
/// Original: `Friendly::is_banned_nation_pair` (0x5cc3e0, friendly.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn is_banned_nation_pair(this: usize, a: i32, b: i32) -> u32 {
    let this = Friendly(this);
    let n = this.banned_pair_count() as i8;
    let mut k: i8 = 0;
    while k < n {
        let p = this.banned_nation_pairs().wrapping_add(k as isize as usize * 8);
        let (x, y) = (read_i32(p), read_i32(p + 4));
        if (x == a && (y == b || y == -1)) || (x == -1 && y == b) {
            covered!("cpp_11 forbidden pair");
            return 1; // o par proibido
        }
        k = k.wrapping_add(1);
    }
    // simplification: the Oceania reads do not change the return (always 0); the copy does not repeat them.
    0
}

/// qsort comparator of nation pointers by reputation (`nation::REPUTATION`), highest first
/// Original: `compare_nations_by_reputation_desc` (0x5cc5f0, friendly.cpp, cdecl).
pub(crate) unsafe extern "C" fn compare_nations_by_reputation_desc(a: usize, b: usize) -> i32 {
    let ra = read_i16(read_usize(a) + nation::REPUTATION) as i32;
    let rb = read_i16(read_usize(b) + nation::REPUTATION) as i32;
    rb - ra // the highest reputation first
}

/// qsort comparator of friendly records by the date at +3 (`exe::date_operator_3c`/`exe::date_operator_3e`), earliest first
/// Original: `compare_fixture_records_by_date` (0x5cc610, friendly.cpp, cdecl).
pub(crate) unsafe extern "C" fn compare_fixture_records_by_date(a: usize, b: usize) -> i32 {
    let (d0, d1) = (read_usize(b + 3) as u32, read_usize(b + 7) as u32);
    let r = if exe::date_operator_3c(a + 3, d0, d1) != 0 { -1 } else { (exe::date_operator_3e(a + 3, d0, d1) != 0) as i32 };
    r // the earliest date first
}

/// `this.remove_friendly_match(game, clear_slot)`: removes the fixture's items from the `.request_reply_list()` list,
/// clears the booked slot and removes the fixture from the `.friendly_match_list()` list.
///
/// Removes from the `.request_reply_list()` list each item pointing to `game` (`exe::llist_remove`; the cursor goes
/// back to the start (`.set_cursor(.head())`) before, after each one and at the end); with `clear_slot` it zeroes the
/// booked friendly's slot (`exe::friendly_find_scheduled_friendly_slot` by the fixture's day +0, year +2, club
/// `friendly_match::AWAY_CLUB` and opponent `friendly_match::HOME_CLUB`: `scheduled_friendly_slot::OPPONENT` = 0 and
/// `scheduled_friendly_slot::STATUS` = 0) and removes the fixture from the `.friendly_match_list()` list
/// (`exe::llist_remove`, which frees it). A null fixture or no `.friendly_match_list()` list: the error box (line
/// 0x1165) and nothing else.
/// Original: `Friendly::remove_friendly_match` (0x5c87b0, friendly.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn remove_friendly_match(this: usize, game: usize, clear_slot: u32) -> u32 {
    let this = Friendly(this);
    if game == 0 || this.friendly_match_list().is_null() {
        show_error_at(0x9cd0a0, 0x1165);
        return 0; // ponytail: the original leaves the box's eax; no caller reads it
    }
    let recomecar = || {
        let l = Llist(this.request_reply_list());
        l.set_cursor(l.head());
    };
    if this.request_reply_list() != 0 {
        recomecar();
        let mut e = exe::llist_get_next(this.request_reply_list());
        while e != 0 {
            if read_usize(e) == game {
                exe::llist_remove(this.request_reply_list(), e);
                recomecar();
            }
            e = exe::llist_get_next(this.request_reply_list());
        }
        recomecar();
    }
    if clear_slot != 0 {
        // simplification: the original pushes day and year in registers with the high 16 bits of other values; 0x5c6740 only
        // reads the low 16 bits
        let v = exe::friendly_find_scheduled_friendly_slot(this, read_u16(game) as u32, read_u16(game + 2) as u32, read_usize(game + friendly_match::AWAY_CLUB), read_usize(game + friendly_match::HOME_CLUB));
        if v != 0 {
            write_usize(v + scheduled_friendly_slot::OPPONENT, 0);
            write_u8(v + scheduled_friendly_slot::STATUS, 0);
        }
    }
    covered!("cpn_7 remove the friendly");
    exe::llist_remove(this.friendly_match_list(), game) // removes the match from the friendlies list
}

/// `Friendly::init_banned_nation_pairs()`: allocates the 4 nation pairs that play no friendlies with each other.
///
/// `.banned_pair_count()` = 4 pairs and `.banned_nation_pairs()` a new 0x20-byte vector (malloc `exe::crt_malloc`) with
/// the pairs of nations that do not play friendlies with each other: Iran and USA, Iraq and anyone (−1), Vietnam and
/// USA, the two Koreas (keys `KEY_NATION_IRAN`, `KEY_NATION_UNITED_STATES`, `KEY_NATION_IRAQ`, `KEY_NATION_VIETNAM`,
/// `KEY_NATION_NORTH_KOREA`, `KEY_NATION_SOUTH_KOREA`). Without memory: the "Error" box (line 0x1800) and
/// `.banned_pair_count()` = 0.
/// Original: `Friendly::init_banned_nation_pairs` (0x5cc2d0, friendly.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn init_banned_nation_pairs(this: usize) {
    let this = Friendly(this);
    this.set_banned_pair_count(4);
    let v = exe::crt_malloc(0x20);
    this.set_banned_nation_pairs(v);
    if v == 0 {
        show_error_at(0x9cd0a0, 0x1800);
        this.set_banned_pair_count(0);
        return;
    }
    for (k, chave) in [KEY_NATION_IRAN, KEY_NATION_UNITED_STATES, KEY_NATION_IRAQ, 0, KEY_NATION_VIETNAM, KEY_NATION_UNITED_STATES, KEY_NATION_NORTH_KOREA, KEY_NATION_SOUTH_KOREA].into_iter().enumerate() {
        write_usize(this.banned_nation_pairs() + 4 * k, if chave == 0 { usize::MAX } else { read_usize(chave) });
    }
}

/// (day signed, year unsigned) of a date.
pub(crate) unsafe fn friendly_date_day_year(a: usize) -> (i16, u16) {
    (read_i16(a), read_u16(a + 2))
}

/// `this.is_comp_current_on_date(comp, data)`: returns 1 for an ordinary competition; for a friendly tournament, only
/// when the date is within 7 days of the slot date.
///
/// A competition that is not the friendlies one ([this+4]) and with an id below `G_CLUB_COMP_COUNT` − 0x7f: 1.
/// Otherwise, the tournament slot (this + 0x69 × (id byte − byte `friendly::FIRST_TOURNAMENT_COMP_ID`),
/// `friendly::TOURNAMENT_SLOTS` occupied, `friendly::TOURNAMENT_SLOTS` + 4 the date): 1 if `data` is after the slot
/// date − 7 days (`exe::date_sub_days`) and before it + 7 (`exe::date_add_days`), by the year (unsigned) and then the
/// day (signed); empty slot: 0. The SEH frame only guards the local dates (the destructors are empty).
/// Original: `Friendly::is_comp_current_on_date` (0x5c29b0, friendly.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn is_comp_current_on_date(this: usize, comp: usize, data: usize) -> u32 {
    if comp != read_usize(this + 4) && (read_usize(comp) as i32) < (read_usize(G_CLUB_COMP_COUNT) as i32).wrapping_sub(0x7f) {
        return 1;
    }
    let k = read_u8(comp).wrapping_sub(read_u8(this + friendly::FIRST_TOURNAMENT_COMP_ID)) as i8 as isize;
    let e = this.wrapping_add((k * 0x69) as usize);
    if read_usize(e + friendly::TOURNAMENT_SLOTS) == 0 {
        return 0;
    }
    let (day, year) = friendly_date_day_year(data);
    let mut a = [0u8; 8];
    let (adia, aano) = friendly_date_day_year(exe::date_sub_days(e + friendly::TOURNAMENT_SLOTS + 4, (&mut a) as *mut [u8; 8] as usize, 7));
    if year < aano || (year == aano && day <= adia) {
        return 0;
    }
    let (day, year) = friendly_date_day_year(data);
    let mut b = [0u8; 8];
    let (bdia, bano) = friendly_date_day_year(exe::date_add_days(e + friendly::TOURNAMENT_SLOTS + 4, (&mut b) as *mut [u8; 8] as usize, 7));
    (year < bano || (year == bano && day < bdia)) as u32
}

/// `candidate_has_nearby_date(club, data)` (thiscall without using `this`): returns 1 when the candidate's list of
/// planned friendlies (`preseason_candidate::PLANNED_DATES`; items with day +0 and year +2) has the `data` date, the
/// day before (`exe::date_sub_days`) or the day after (`exe::date_add_days`).
///
/// It walks from the start (`.set_cursor(.head())`; `exe::llist_get_next`). Without a list: 0. The local dates come
/// first (as in the original); the SEH frame is theirs (empty destructors).
/// Original: `Friendly::candidate_has_nearby_date` (0x5c45a0, friendly.cpp, thiscall (this sem uso), ret 8).
pub(crate) unsafe extern "thiscall" fn candidate_has_nearby_date(_this: usize, club: usize, data: usize) -> u32 {
    let (mut before, mut after) = ([0u8; 8], [0u8; 8]);
    exe::date_sub_days(data, (&mut before) as *mut [u8; 8] as usize, 1);
    exe::date_add_days(data, (&mut after) as *mut [u8; 8] as usize, 1);
    let l = Llist(read_usize(club + preseason_candidate::PLANNED_DATES));
    if l.is_null() {
        return 0;
    }
    l.set_cursor(l.head());
    let before = friendly_date_day_year(before.as_ptr() as usize);
    let after = friendly_date_day_year(after.as_ptr() as usize);
    let mut e = exe::llist_get_next(l);
    while e != 0 {
        let item = friendly_date_day_year(e);
        if item == friendly_date_day_year(data) {
            return 1;
        }
        if item == before {
            covered!("cpm_7 friendly the day before");
            return 1;
        }
        if item == after {
            covered!("cpm_7 friendly the day after");
            return 1;
        }
        e = exe::llist_get_next(l);
    }
    0
}

/// `this.add_planned_friendly(host, home, away, data)`: appends the friendly to the 0x14-byte array
/// `.planned_friendlies()`, which grows by 100.
///
/// Count `.planned_count()`, capacity `.planned_capacity()`; when full it grows by 100 at a time (realloc
/// `exe::crt_realloc`; without memory, the "Error" box 0x797 and it returns). The friendly: the date at +0
/// (`exe::date_operator_3d`, the returned copy stays on the stack) and the ids (the dword pointed to by each argument)
/// at `planned_friendly::HOST_CLUB_ID`, `planned_friendly::HOME_CLUB_ID` and `planned_friendly::AWAY_CLUB_ID`; the
/// count goes up.
/// Original: `Friendly::add_planned_friendly` (0x5c4b60, friendly.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn add_planned_friendly(this: usize, host: usize, home: usize, away: usize, data: usize) {
    let this = Friendly(this);
    if this.planned_count() == this.planned_capacity() {
        covered!("cpm_7 friendlies grow");
        let cap = this.planned_capacity().wrapping_add(100);
        this.set_planned_capacity(cap);
        let p = exe::crt_realloc(this.planned_friendlies(), cap.wrapping_mul(0x14) as u32);
        this.set_planned_friendlies(p);
        if p == 0 {
            show_error_at(0x9cd0a0, 0x797);
            return;
        }
    }
    covered!("cpm_7 planned friendly");
    let n = this.planned_count();
    let item = this.planned_friendlies().wrapping_add(n.wrapping_mul(0x14));
    write_usize(item + planned_friendly::HOST_CLUB_ID, read_usize(host));
    write_usize(item + planned_friendly::HOME_CLUB_ID, read_usize(home)); // o mandante
    write_usize(item + planned_friendly::AWAY_CLUB_ID, read_usize(away)); // o visitante
    let mut copy = [0u8; 8];
    exe::date_operator_3d(item, (&mut copy) as *mut [u8; 8] as usize, data);
    this.set_planned_count(n.wrapping_add(1)); // mais um amistoso
}

/// Club record with the given id in the club table (0x245 bytes each).
pub(crate) unsafe fn friendly_club_by_id(id: usize) -> Club {
    Club(read_usize(G_CLUB_TABLE).wrapping_add(id.wrapping_mul(club::SIZE)))
}

/// True if candidate c already has the club (by id) in its opponents list (+0xa); rewinds and walks the list.
pub(crate) unsafe fn already_opponent(c: usize, club: usize) -> bool {
    let l = Llist(read_usize(c + preseason_candidate::OPPONENTS));
    if l.is_null() {
        return false;
    }
    l.set_cursor(l.head());
    loop {
        let x = exe::llist_get_next(read_usize(c + preseason_candidate::OPPONENTS));
        if x == 0 {
            return false;
        }
        if read_usize(x) == read_usize(club) {
            return true;
        }
    }
}

/// True in the friendly's year (+0x34e8) for a club whose euro competition (+0x1db) is the Intertoto Cup
/// (KEY_CLUB_COMP_INTER_TOTO_CUP).
pub(crate) unsafe fn excluded_by_intertoto(this: Friendly, op: Club) -> bool {
    read_i16(G_CURRENT_DATE) as i32 == this.preseason_plan_day_a() as i32
        && (op.continental_comp_id() as usize) as u32 == read_u32(KEY_CLUB_COMP_INTER_TOTO_CUP)
}

/// True if the clubs are rivals (+0xb3/+0xb7/+0xbb, either direction).
pub(crate) unsafe fn are_rival_clubs(a: Club, b: Club) -> bool {
    [0xb3usize, 0xb7, 0xbb].iter().any(|&o| a.addr() == read_usize(b.addr() + o) || b.addr() == read_usize(a.addr() + o))
}

/// True if the clubs' nations (+0x53) are rivals (+0x110/+0x114/+0x118, either direction).
pub(crate) unsafe fn are_rival_nations(a: Club, b: Club) -> bool {
    let (na, nb) = (a.nation().addr(), b.nation().addr());
    [0x110usize, 0x114, 0x118].iter().any(|&o| na == read_usize(nb + o) || nb == read_usize(na + o))
}

/// Utils random(n).
pub(crate) unsafe fn friendly_random(n: i32) -> i32 {
    exe::utils_random(n)
}

/// `this.find_friendly_opponent(club, list, n, band, excluir)`: finds a friendly opponent among the candidates of the
/// band, or 0.
///
/// The band (signed byte) is clamped to 1..=20; it searches (bsearch `exe::crt_bsearch` with
/// `compare_friendly_candidates_by_band`, by byte +5) the candidate list (0x16 bytes, `n` of them) for one of the band,
/// raising the band until found (from 20 on: the start of the list). From there up to the second-to-last candidate (the
/// last one is left out, as in the original), it skips: the club itself, those in the `excluir` vector (4 pointers, by
/// id), those that already have the club in their list (`preseason_candidate::OPPONENTS`, the cursor goes back to the
/// start; `already_opponent`), those out by date, those of crossed bands
/// (`preseason_candidate::WINDOW_START`/`preseason_candidate::WINDOW_END`, −1 = any), the rivals, those of rival
/// nations (half the time: draw(2) = 0), those of the same division (`.division()`) and those above the drawn band (+4
/// > draw(3) + 3). By the club's reputation (`.reputation()`): below 2000 the same nation (`.nation()`); from 2000 to
/// 3999 the same nation `nation::REGION`; from 4000 to 7999 the same `nation::CONTINENT`; with the club's +4 above
/// draw(2), the same nation. It keeps the candidate when draw(5) = 1; none: 0. No SEH, no box.
/// Original: `Friendly::find_friendly_opponent` (0x5c4cb0, friendly.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn find_friendly_opponent(this: usize, club: usize, list: usize, n: u32, band: u32, excluir: usize) -> usize {
    let mut band = band as i8;
    if band < 1 {
        band = 1;
    } else if band > 0x14 {
        band = 0x14;
    }
    let cp = friendly_club_by_id(read_usize(club));
    let mut key = [0u8; 0x16];
    key[5] = band as u8;
    let mut c;
    loop {
        c = exe::crt_bsearch(key.as_ptr() as usize, list, n, 0x16, 0x5c5270);
        if key[5] as i8 >= 0x14 {
            c = list;
        }
        key[5] = key[5].wrapping_add(1);
        if c != 0 {
            break;
        }
    }
    let last = list.wrapping_add((n as usize).wrapping_mul(0x16)).wrapping_sub(0x16);
    while c < last {
        'proximo: {
            let id = read_usize(c);
            let op = friendly_club_by_id(id);
            if cp == op {
                break 'proximo;
            }
            if excluir != 0 {
                for k in 0..4usize {
                    let e = read_usize(excluir + 4 * k);
                    if e != 0 && id == read_usize(e) {
                        break 'proximo;
                    }
                }
            }
            if already_opponent(c, club) || excluded_by_intertoto(Friendly(this), op) {
                break 'proximo;
            }
            let (fc, fcl) = (read_i16(c + preseason_candidate::WINDOW_START), read_i16(club + preseason_candidate::WINDOW_START));
            if fc != -1 && fcl != -1 && (fc > read_i16(club + preseason_candidate::WINDOW_END) || fcl > read_i16(c + preseason_candidate::WINDOW_END)) {
                break 'proximo;
            }
            if are_rival_clubs(cp, op) || (are_rival_nations(cp, op) && friendly_random(2) == 0) {
                break 'proximo;
            }
            if cp.division() == op.division() {
                break 'proximo;
            }
            if read_i8(c + 4) > (friendly_random(3) as i8).wrapping_add(3) {
                break 'proximo;
            }
            let rep = cp.reputation();
            let (nc, no) = (cp.nation().addr(), op.nation().addr());
            let far = if rep < 2000 {
                no != nc
            } else if rep < 4000 {
                read_i8(no + nation::REGION) != read_i8(nc + nation::REGION)
            } else if rep < 8000 {
                read_usize(no + nation::CONTINENT) != read_usize(nc + nation::CONTINENT)
            } else {
                false
            };
            if far {
                break 'proximo;
            }
            if read_i8(club + 4) as i32 > friendly_random(2) && no != nc {
                break 'proximo;
            }
            if friendly_random(5) == 1 { // the friendly’s opponent
                return c;
            }
        }
        c = c.wrapping_add(0x16);
    }
    0
}

/// Regions compared for both routines: RNG state plus the cursor (+0xa) of each candidate's list.
pub(crate) unsafe fn candidate_regions(candidates: impl Iterator<Item = usize>) -> Vec<(usize, usize)> {
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    for c in candidates.filter(|&c| c != 0) {
        let l = Llist(read_usize(c + preseason_candidate::OPPONENTS));
        if !l.is_null() {
            reg.push((l.addr() + llist::CURSOR, 4));
        }
    }
    reg
}

/// `this.find_tour_opponent(club, ordenados, n, band_max, nation)`: finds a tour opponent among the candidates of the
/// tour nation, or 0.
///
/// It searches (bsearch `exe::crt_bsearch` with `compare_friendly_candidate_ptrs_by_nation`, by +6) the vector of `n`
/// pointers to candidates, sorted by nation, for one of the nation (the id, [nation]) and steps back to its first one.
/// From there up to the second-to-last: the first whose club (`.nation()`) is not of the nation ends the search (0); it
/// skips those above the band (+5 > `band_max`), those out by date, the club itself, those that already have the club
/// in their list (`preseason_candidate::OPPONENTS`, `already_opponent`), the rivals, those of rival nations (draw(2) =
/// 0), those of the same division (`.division()`) and those above the drawn band (+4 > draw(3) + 3); it keeps the
/// candidate when draw(2) = 1. None: 0. No SEH, no box.
/// Original: `Friendly::find_tour_opponent` (0x5c5040, friendly.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn find_tour_opponent(this: usize, club: usize, ordenados: usize, n: u32, band_max: u32, nation: usize) -> usize {
    let cp = friendly_club_by_id(read_usize(club));
    let mut key = [0u8; 0x16];
    key[5] = 0xff;
    core::ptr::write_unaligned(key.as_mut_ptr().add(6) as *mut usize, read_usize(nation));
    let pchave = key.as_ptr() as usize;
    let mut s = exe::crt_bsearch(&pchave as *const usize as usize, ordenados, n, 4, 0x5c5290);
    if s == 0 {
        return 0;
    }
    if s > ordenados {
        loop {
            let previous = read_usize(s - 4);
            s -= 4;
            if read_usize(previous + 6) != read_usize(nation) {
                s += 4;
                break;
            }
            if s <= ordenados {
                break;
            }
        }
    }
    let last = ordenados.wrapping_add((n as usize).wrapping_mul(4)).wrapping_sub(4);
    while s < last {
        let c = read_usize(s);
        let op = friendly_club_by_id(read_usize(c));
        if op.nation().addr() != nation {
            return 0;
        }
        'proximo: {
            if read_i8(c + 5) > band_max as i8 || excluded_by_intertoto(Friendly(this), op) || cp == op || already_opponent(c, club) {
                break 'proximo;
            }
            if are_rival_clubs(cp, op) || (are_rival_nations(cp, op) && friendly_random(2) == 0) {
                break 'proximo;
            }
            if cp.division() == op.division() {
                break 'proximo;
            }
            if read_i8(c + 4) > (friendly_random(3) as i8).wrapping_add(3) {
                break 'proximo;
            }
            if friendly_random(2) == 1 { // the tour opponent
                return c;
            }
        }
        s += 4;
    }
    0
}

/// `find_friendly_match(data, club)`: returns the club's friendly in the friendlies list (`.friendly_match_list()`;
/// null: 0), walking from the start (`.set_cursor(.head())`).
///
/// With `data`: those on the same date (`exe::date_operator_3d_3d` with its two dwords) and of the club
/// (`friendly_match::REQUESTING_CLUB`); the first with `friendly_match::HOME_CLUB` and `friendly_match::AWAY_CLUB` both
/// non-null is returned at once, the others are kept (the last one) and a second one found is returned at once; at the
/// end, the kept one (or 0). Without `data`: the first of the club with `friendly_match::HOME_CLUB` or
/// `friendly_match::AWAY_CLUB` null and +8 non-null. The list is reread from the manager at every step, as in the
/// original. Used by the friendly scheduling and screens (0x5c6f32, 0x5c86de, 0x5c9139), by the media (0x77ce23,
/// 0x782d9e, 0x784314) and at 0x4741f9. No SEH, no box, no locals.
/// Original: `find_friendly_match` (0x5c88f0, friendly.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn find_friendly_match(this: usize, data: usize, club: usize) -> usize {
    let this = Friendly(this);
    let u = |a: usize| read_usize(a);
    let l = this.friendly_match_list();
    if l.is_null() {
        return 0;
    }
    l.set_cursor(l.head());
    let mut stored = 0;
    let mut a = exe::llist_get_next(l);
    while a != 0 {
        let of_club = read_usize(a + friendly_match::REQUESTING_CLUB) == club; // the friendly’s club
        if data != 0 {
            if exe::date_operator_3d_3d(a, u(data) as u32, u(data + 4) as u32) != 0 && of_club {
                if stored != 0 || (read_usize(a + friendly_match::HOME_CLUB) != 0 && read_usize(a + friendly_match::AWAY_CLUB) != 0) {
                    return a;
                }
                stored = a;
            }
        } else if of_club && (read_usize(a + friendly_match::HOME_CLUB) == 0 || read_usize(a + friendly_match::AWAY_CLUB) == 0) && u(a + 8) != 0 {
            return a;
        }
        a = exe::llist_get_next(this.friendly_match_list());
    }
    stored
}

compare_value!(compare_find_friendly_match, find_friendly_match, IDX_FIND_FRIENDLY_MATCH, (data: usize, clube: usize) -> usize);

/// tells whether the competition is the friendlies one
/// Original: `Friendly::is_own_comp_record` (0x5c2990, friendly.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn is_own_comp_record(friendly: usize, competition: usize) -> u32 {
    (competition == read_usize(friendly + 4)) as u32
}

/// fills an international date: weekday, day, month, year offset, continent and competition
/// Original: `friendly_international_date_set` (0x5cb9b0, friendly.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn friendly_international_date_set(data: usize, day: u8, month: u8, duration: u8, year: u8, continent: u32, competition: u32) {
    let b = data as *mut u8;
    *b = day;
    *b.add(1) = month;
    *b.add(2) = duration;
    *b.add(0xb) = year;
    core::ptr::write_unaligned(b.add(0xc) as *mut u32, continent);
    core::ptr::write_unaligned(b.add(0x10) as *mut u32, competition);
}

/// The 210-byte manager record of entry *id ([registros+8] + id x 210).
pub(crate) unsafe fn friendly_manager_record(records: usize, id: *const i32) -> usize {
    (read_usize(records + 8) as isize + *id as isize * 210) as usize
}

/// `schedule.schedule_assign_opponent(opponent)` (`this` is not read): stores the opponent in the first
/// empty slot of the club's friendly schedule and marks the request.
///
/// In the first of the `[schedule+8]` (signed byte) 25-byte slots (from +0x19) without an opponent (dword +0), it
/// writes the opponent and marks the request (+0x21 of the previous slot, that is schedule + 25·i + 0x21).
/// Original: `Friendly::schedule_assign_opponent` (0x5c57d0, friendly.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn schedule_assign_opponent(_this: usize, agenda: usize, opponent: usize) {
    let n = read_u8(agenda + 8) as i8;
    let mut i: i8 = 0;
    while i < n {
        let slot = agenda + 25 * (i as usize + 1);
        if read_usize(slot) == 0 {
            write_usize(slot, opponent);
            write_u8(agenda + 25 * i as usize + 0x21, 1);
            return;
        }
        i += 1;
    }
}

/// Stores the friendly and tournament objects in the competition table (`G_COMP_OBJECT_TABLE`).
///
/// The friendlies object (`G_FRIENDLY`) goes under key `KEY_CLUB_COMP_FRIENDLY`, and the friendly's tournaments (127
/// slots of 0x69 bytes from `friendly::TOURNAMENT_SLOTS`; with `friendly::TOURNAMENT_SLOTS` and
/// `friendly::TOURNAMENT_SLOTS` + 0x65 non-null, `friendly::TOURNAMENT_SLOTS` + 0x65 goes under key
/// `.first_tournament_comp_id()` + slot).
/// Original: `Friendly::register_comp_objects` (0x5ca030, friendly.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn register_comp_objects(friendly: usize) {
    let friendly = Friendly(friendly);
    let table = || *(G_COMP_OBJECT_TABLE as *const usize) as isize;
    *((table() + *(KEY_CLUB_COMP_FRIENDLY as *const i32) as isize * 4) as *mut usize) = *(G_FRIENDLY as *const usize);
    for i in 0..0x7fusize {
        let p = friendly.addr() + friendly::TOURNAMENT_SLOTS + tournament_slot::COMPETITION + i * 0x69;
        let object = core::ptr::read_unaligned(p as *const usize);
        if core::ptr::read_unaligned((p - 0x65) as *const usize) != 0 && object != 0 {
            let key = friendly.first_tournament_comp_id() as isize + i as isize;
            *((table() + key * 4) as *mut usize) = object;
        }
    }
}

/// `Friendly::update_international_friendlies()` (SEH frame for the local date, empty destructor), called by the
/// friendlies' day (`friendly_update_for_date`, already in Rust): yearly reset of the nation lists and international
/// dates, then the daily arranging of international friendlies.
///
/// On the first day of the year: the nation lists (`.nation_lists()`, `G_NATION_COUNT` of them) are emptied
/// (`exe::llist_clear`), the list at `.sorted_nations()` (count `.sorted_nation_count()`) is sorted by reputation
/// (`compare_nations_by_reputation_desc`) and each international date (`.intl_date_table()`, 20 bytes, count
/// `.intl_date_count()`) gets its year by the World Cup cycle ((year − 2) a multiple of 4, plus the offset
/// `intl_date_entry::YEAR_OFFSET`, less 4 if it is more than 3 years ahead;
/// `exe::friendly_international_date_resolve`), and they are re-sorted by date (`compare_fixture_records_by_date`).
/// Then, if the date of `G_GAME_START_DATE` is not after today + 12 weeks (`exe::date_add_weeks`) and the day has not
/// been done (`.intl_last_day_done()`), the entries dated today + 12 weeks (bsearch and the equal neighbours) go to
/// `arrange_international_friendlies` and the day is marked.
/// Original: `Friendly::update_international_friendlies` (0x5cbb00, friendly.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn update_international_friendlies(this: usize) {
    update_friendlies_body(Friendly(this), false);
}

/// `this.find_scheduled_friendly_slot(day, year, club, opponent)`: returns the club's 25-byte slot in the friendlies
/// list with the requested day, year and opponent, or 0.
///
/// In the friendlies list (`.scheduled_slot_list()`; the cursor goes back to the start), the first record of the club
/// (+0) with a slot (25 bytes from +9, [+8] of them, signed) of the day (+0), year (`scheduled_friendly_slot::YEAR`)
/// and opponent (`scheduled_friendly_slot::OPPONENT`): that slot. Otherwise 0.
/// Original: `Friendly::find_scheduled_friendly_slot` (0x5c6740, friendly.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn find_scheduled_friendly_slot(this: usize, day: u32, year: u32, club: usize, opponent: usize) -> usize {
    let this = Friendly(this);
    // simplification: the original’s local Date (0x549ef0) keeps only the day and year in 16 bits (the leap year is not read)
    let (day, year) = (day as u16, year as u16);
    let l = Llist(this.scheduled_slot_list());
    if l.is_null() {
        return 0;
    }
    l.set_cursor(l.head());
    let mut e = exe::llist_get_next(l);
    while e != 0 {
        if read_usize(e) == club {
            for i in 0..read_i8(e + 8).max(0) as usize {
                let v = e + 25 * i + 9;
                if read_u16(v + scheduled_friendly_slot::YEAR) == year && *(v as *const u16) == day && read_usize(v + scheduled_friendly_slot::OPPONENT) == opponent {
                    covered!("cpk_4 friendly slot");
                    return e + 25 * i + 9; // place i
                }
            }
        }
        e = exe::llist_get_next(l);
    }
    0
}

/// removes the club from the planned AI friendlies and from the friendly lists
/// Original: `Friendly::remove_club_from_ai_plans` (0x5c64e0, friendly.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn remove_club_from_ai_plans(amistosos: usize, club: usize) {
    let amistosos = Friendly(amistosos);
    let array = (amistosos.addr() + friendly::PLANNED_FRIENDLIES) as *const usize;
    let n = (amistosos.addr() + friendly::PLANNED_COUNT) as *const i32;
    if *array != 0 {
        let mut i = 0;
        while i < *n {
            let id = (*array + 8 + 0x14 * i as usize) as *mut u32;
            if *id == read_u32(club) {
                *id = 0xffff_ffff;
            }
            i += 1;
        }
    }
    let list = (amistosos.addr() + friendly::FRIENDLY_MATCH_LIST) as *const usize;
    if *list == 0 {
        return;
    }
    write_u32(*list + llist::CURSOR, read_u32(*list + 2));
    loop {
        let e = exe::llist_get_next(*list);
        if e == 0 {
            return;
        }
        if read_usize(e + friendly_match::REQUESTING_CLUB) == club {
            write_usize(e + friendly_match::REQUESTING_CLUB, 0); // leaves the list
        }
    }
}

/// Draws the nation for a club tour, nearer the lower the reputation.
///
/// By the reputation (`.reputation()`), the reach: ≥ 8000 any country, ≥ 6000 and ≥ 4000 the same continent
/// (`nation::CONTINENT`), ≥ 2000 the same continent and the same region (`nation::REGION`); below that, none (0).
/// Candidates: the other countries (list `G_NATION_TABLE`, 0x122 bytes, `G_NATION_COUNT` countries) with
/// `nation::NUMBER_CLUBS` ≥ 20, `nation::STATE_OF_DEVELOPMENT` = 1, `nation::GAME_IMPORTANCE` ≤ 2 and
/// `nation::REPUTATION` ≥ 5; each one draws `exe::utils_random`(100) and the highest is kept (strictly, compared as a
/// signed byte).
/// Original: `Friendly::pick_tour_nation` (0x5c4680, friendly.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn pick_tour_nation(_this: usize, club: usize) -> usize {
    let club = Club(club);
    let own = club.nation();
    let reach: i8 = match club.reputation() {
        8000.. => 5,
        6000.. => 4,
        4000.. => 3,
        2000.. => 2,
        _ => return 0,
    };
    let mut chosen = 0usize;
    let mut best: i8 = -1;
    if read_i32(G_NATION_COUNT) <= 0 {
        return 0;
    }
    let mut p = read_usize(G_NATION_TABLE);
    let mut i: i16 = 0;
    loop {
        let candidate = p != own.addr()
            && *((p + nation::NUMBER_CLUBS) as *const i16) >= 0x14
            && *((p + nation::STATE_OF_DEVELOPMENT) as *const u8) == 1
            && *((p + nation::GAME_IMPORTANCE) as *const i8) <= 2
            && *((p + nation::REPUTATION) as *const i16) >= 5;
        if candidate {
            let continent = || read_u32(p + nation::CONTINENT) == (own.continent() as u32);
            let near = match reach {
                2 => read_u8(p + nation::REGION) == own.region() && continent(),
                5.. => true,
                _ => continent(),
            };
            if near {
                let r = exe::utils_random(100) as i8;
                if r > best {
                    best = r;
                    chosen = p;
                }
            }
        }
        i = i.wrapping_add(1);
        p += 0x122;
        if i as i32 >= read_i32(G_NATION_COUNT) {
            return chosen;
        }
    }
}

/// `friendly_international_date_resolve(year)`: sets the date (+3) of the international date entry `this` through
/// `exe::date_set` (Date.cpp: day, month, year, weekday) from the day (+1) and the weekday (+0) as signed bytes, the month
/// (+2) and the given year.
///
/// The original builds the arguments over the incoming eax and edx: edx is the year (high half of the day), and eax is
/// also the year in the only caller (0x5cbc18, `push eax; call`; high half of the month and of the weekday). The
/// returned eax is garbage: the stack address of the temporary that `exe::date_operator_3d` copies at the end of `exe::date_get_nearest_weekday` (it changes
/// with stack depth), and the caller discards it (0x5cbc1d `mov eax, [esp+14h]`); only the date (+3..+0xb) matters.
/// Original: `friendly_international_date_resolve` (0x5cbdd0, friendly.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn friendly_international_date_resolve(this: usize, year: u32) -> u32 {
    let b = |o: usize| read_i8(this + o) as i16 as u16 as u32;
    let high = year & 0xffff_0000;
    let week = high | b(0);
    let month = high | (b(0) & 0xff00) | read_u8(this + 2) as u32;
    exe::date_set(this + 3, high | b(1), month, year, (week) as i32) as u32  // the date with the given year
}

/// Rule: in each pre-season (from 2002 on) every league nation may get one AI tournament: the AI club that draws the
/// highest number from its reputation band hosts three other clubs, in a cup or a mini league; then the AI clubs of each
/// league may go on a tour abroad against 2 to 4 clubs of another nation.
///
/// `this.plan_preseason_tournaments_and_tours(entries, sorted, count)`, called by the AI pre-season plan
/// (`plan_ai_preseason_friendlies`) with the `count` 0x16-byte candidates `entries` and the pointer vector `sorted` (by
/// nation and band).
///
/// Tournaments (skipped while the current year `G_CURRENT_DATE_YEAR` is 2001): for each of the 35 league entries of
/// `G_LEAGUE_TABLE` that pass `preseason_league_open`, from the nation's first candidate (`first_candidate_of_nation`)
/// up to the second-to-last pointer (the last one never gets in) and while the candidate's club is of the nation
/// (`.nation()`) and a byte counter is below the low byte of the nation's reputation (`nation::REPUTATION`, read as a
/// signed byte): each club that is not human (`exe::human_manager_is_human_club`(club, 1, 1, 0, 0), cdecl), has no
/// date list (`preseason_candidate::PLANNED_DATES`) and is not excluded by the Intertoto (`excluded_by_intertoto`: on
/// `.preseason_plan_day_a()` the club entered in `KEY_CLUB_COMP_INTER_TOTO_CUP`) draws `exe::utils_random`(band
/// `preseason_candidate::REPUTATION_BAND`); the first one with the highest draw (as a signed byte, above −1) hosts. No
/// host, or draw(10) = 0: no tournament for that league. Otherwise the group is [host, 0, 0, 0] and each of the other
/// three slots takes `exe::friendly_find_friendly_opponent`(host, entries, count, host band + 1, group) (5 pushes; ecx =
/// this -> thiscall), up to 50 calls, until the answer has no date list; after slot 1 the host and slot 1 enter each
/// other's opponents list (`add_preseason_opponent`), after slot 2 the pairs (0, 2) and (1, 2). After slot 3 the
/// repeats go (every ordered pair a ≠ b with group[a] = group[b] zeroes group[b]) and the counter becomes 4; with
/// slot 1, 2 or 3 empty, nothing more (the lists stay as they are); otherwise the pairs (0, 3), (1, 3), (2, 3) and
/// `Friendly::create_ai_tournament`(group, 4, kind) (0x5c3be0: 3 pushes; ecx = this -> thiscall, ret 0xc) with kind 2
/// when draw(2) = 0, else 1. Defects of the original: the counter is never initialised before the first tournament (a
/// stack leftover in the original; the copy starts it at 0) and the bound is the low byte of a reputation, so a nation
/// whose reputation has a low byte ≤ 0 (or ≤ 4 after the first tournament) never gets one; with no opponent after 50
/// calls the null slot is added to the lists and the game crashes (fixed: there is no tournament).
///
/// Tours (every year): for each of the 35 entries that pass `preseason_league_open`, from the nation's first candidate
/// up to the second-to-last pointer and while the club is of the nation: each club that is not human, not excluded by
/// the Intertoto, without an opponents list yet, with a league (`.division()`) registered in `G_COMP_OBJECT_TABLE`, with
/// at most 4 friendlies (candidate +4, signed), that passes draw(3) ≠ 0 and gets a tour nation
/// (`Friendly::pick_tour_nation` 0x5c4680: 1 push; ecx = this -> thiscall): band = `.reputation()` / 500 + draw(2) + 1
/// and up to draw(2) + 3 friendlies: while the candidate's count (+4) is below it,
/// `Friendly::find_tour_opponent`(candidate, sorted, count, band, tour nation) (0x5c5040: 5 pushes; ecx = this ->
/// thiscall); none ends the tour; otherwise the opponent joins the tour (up to 6 slots), both enter each other's list,
/// both counts + 1 and band = band × 0.8 (`rdata::F64_0_8`, _ftol), 10 when below 1. With more than one opponent,
/// `Friendly::schedule_tour_matches`(candidate, tour, n) (0x5c4040: 3 pushes; ecx = this -> thiscall, ret 0xc).
/// Original: `Friendly::plan_preseason_tournaments_and_tours` (0x5c3040, friendly.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn plan_preseason_tournaments_and_tours(this: usize, entries: usize, sorted: usize, count: i32) {
    let n = count as u32;
    let last = sorted.wrapping_add((count as usize).wrapping_mul(4)).wrapping_sub(4);
    if read_u16(G_CURRENT_DATE_YEAR) != 0x7d1 {
        // simplification: the original never initialises this byte before the first tournament (stack leftover); the copy starts at 0
        let mut counter: i8 = 0;
        for k in 0..0x23usize {
            let ent = G_LEAGUE_TABLE + k * 0x48;
            if !preseason_league_open(ent) {
                continue;
            }
            let nation = Nation(read_usize(ent));
            let q = first_candidate_of_nation(sorted, n, nation);
            if q == 0 {
                continue;
            }
            let bound = (nation.reputation() as u8) as i8; // the original's bound: the reputation's low byte
            let (mut host, mut best) = (0usize, -1i8);
            let mut p = q;
            while p < last {
                let cand = read_usize(p);
                let club = friendly_club_by_id(read_usize(cand));
                if club.nation() != nation || counter >= bound {
                    break;
                }
                if exe::human_manager_is_human_club(club, 1, 1, 0, 0) == 0
                    && read_usize(cand + preseason_candidate::PLANNED_DATES) == 0
                    && !excluded_by_intertoto(Friendly(this), club)
                {
                    let r = friendly_random(read_i8(cand + preseason_candidate::REPUTATION_BAND) as i32) as i8;
                    if r > best { // gra21: the highest draw hosts
                        host = cand;
                        best = r;
                    }
                }
                p += 4;
            }
            if host == 0 || friendly_random(10) == 0 {
                continue;
            }
            covered!("gra_21 tournament host");
            let mut group = [host, 0usize, 0, 0];
            let band = (read_u8(host + preseason_candidate::REPUTATION_BAND).wrapping_add(1)) as u32;
            let fill = |group: &mut [usize; 4], slot: usize| {
                let mut tries = 0i8;
                loop {
                    let r = group[slot];
                    if r != 0 && read_usize(r + preseason_candidate::PLANNED_DATES) == 0 {
                        break;
                    }
                    group[slot] = exe::friendly_find_friendly_opponent(this, host, entries, n, band, group.as_ptr() as usize);
                    tries += 1;
                    if tries >= 0x32 {
                        break;
                    }
                }
            };
            let link = |a: usize, b: usize| {
                add_preseason_opponent(a, b);
                add_preseason_opponent(b, a);
            };
            // fix (DEFEITOS_DO_ORIGINAL 0x5c3319): the first two opponents are looked at before they are linked, as the third
            // is; with none in the band (a country of today's database) the original writes through a null record and closes
            fill(&mut group, 1);
            if group[1] != 0 {
                link(group[0], group[1]);
                fill(&mut group, 2);
            }
            if group[2] != 0 {
                link(group[0], group[2]);
                link(group[1], group[2]);
                fill(&mut group, 3);
            } else {
                fixed!("0x5c3319", "no opponents for a pre-season tournament of {}: there is none", String::from_utf8_lossy(&c_string_bytes(friendly_club_by_id(read_usize(host)).addr() + club::NAME)));
            }
            for a in 0..4 {
                for b in 0..4 {
                    if a != b && group[a] == group[b] {
                        group[b] = 0;
                    }
                }
            }
            counter = 4;
            if group[1] == 0 || group[2] == 0 || group[3] == 0 {
                continue;
            }
            link(group[0], group[3]);
            link(group[1], group[3]);
            link(group[2], group[3]);
            let kind = if friendly_random(2) == 0 { 2 } else { 1 }; // gra21: cup or mini league
            covered!("gra_21 tournament created");
            exe::friendly_create_ai_tournament(this, group.as_ptr() as usize, 4, kind);
        }
    }
    for k in 0..0x23usize {
        let ent = G_LEAGUE_TABLE + k * 0x48;
        if !preseason_league_open(ent) {
            continue;
        }
        let nation = Nation(read_usize(ent));
        let q = first_candidate_of_nation(sorted, n, nation);
        if q == 0 {
            continue;
        }
        let mut p = q;
        while p < last {
            let cand = read_usize(p);
            p += 4;
            let club = friendly_club_by_id(read_usize(cand));
            if club.nation() != nation {
                break;
            }
            if exe::human_manager_is_human_club(club, 1, 1, 0, 0) != 0 || excluded_by_intertoto(Friendly(this), club) {
                continue;
            }
            if read_usize(cand + preseason_candidate::OPPONENTS) != 0 {
                continue;
            }
            let lg = club.division().addr();
            if lg == 0 || read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_usize(lg).wrapping_mul(4)) == 0 {
                continue;
            }
            if read_i8(cand + 4) > 4 || friendly_random(3) == 0 { // gra21: one in three stays home
                continue;
            }
            let tour_nation = exe::friendly_pick_tour_nation(this, club);
            if tour_nation == 0 {
                continue;
            }
            let r = friendly_random(2) as u8;
            let mut band = (((club.reputation() as u16) as i16 as i32 / 500) as u8).wrapping_add(r.wrapping_add(1));
            let how_many = (friendly_random(2) as u8).wrapping_add(3) as i8; // gra21: up to 3 or 4 friendlies
            if read_i8(cand + 4) >= how_many {
                continue;
            }
            covered!("gra_21 tour planned");
            let mut tour = [0usize; 6];
            let mut m: i8 = 0;
            loop {
                let opp = exe::friendly_find_tour_opponent(this, cand, sorted, n, band as u32, tour_nation);
                if opp == 0 {
                    break;
                }
                tour[m as usize] = opp;
                m += 1;
                add_preseason_opponent(cand, opp);
                add_preseason_opponent(opp, cand);
                write_i8(cand + 4, read_i8(cand + 4).wrapping_add(1));
                write_i8(opp + 4, read_i8(opp + 4).wrapping_add(1));
                let f = ftol(band as i8 as i32 as f64 * read_f64(rdata::F64_0_8)) as u8;
                band = if (f as i8) < 1 { 10 } else { f }; // gra21: the next opponent's band
                if read_i8(cand + 4) >= how_many {
                    break;
                }
            }
            if m > 1 { // gra21: a tour needs two opponents
                covered!("gra_21 tour scheduled");
                exe::friendly_schedule_tour_matches(this, cand, tour.as_ptr() as usize, m as u32);
            }
        }
    }
}

/// Comparer for `plan_preseason_tournaments_and_tours`: it draws, allocates lists and creates tournaments and tour
/// friendlies, so it cannot run twice: only the original runs and the result is checked afterwards. Every candidate's
/// opponents must be candidates that have it back in their own list (the links are always made in pairs, and before
/// the routine no candidate has a list), and every friendly count (+4) must stay between 0 and 10.
pub(crate) unsafe extern "thiscall" fn compare_plan_preseason_tournaments_and_tours(this: usize, entries: usize, sorted: usize, count: i32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, i32)>(IDX_PLAN_PRESEASON_TOURNAMENTS_AND_TOURS)(this, entries, sorted, count);
    let n = count.max(0) as usize;
    let mut ids: Vec<(u32, usize)> = (0..n).map(|k| (read_u32(entries + k * 0x16), entries + k * 0x16)).collect();
    ids.sort();
    let mut bad: Option<(u32, u32)> = None;
    let mut links = 0usize;
    for k in 0..n {
        let c = entries + k * 0x16;
        let me = read_u32(c);
        let count4 = read_i8(c + 4);
        if !(0..=10).contains(&count4) {
            bad = Some((me, count4 as u8 as u32));
            break;
        }
        for id in preseason_opponent_ids(c) {
            links += 1;
            let back = match ids.binary_search_by(|e| e.0.cmp(&id)) {
                Ok(j) => preseason_opponent_ids(ids[j].1).contains(&me),
                Err(_) => false,
            };
            if !back {
                bad = Some((me, id));
                break;
            }
        }
        if bad.is_some() {
            break;
        }
    }
    SCOREBOARD.record(bad.is_none(), || format!("plan_preseason_tournaments_and_tours: {} candidates, {} links, first fault {:x?}", n, links, bad));
}

/// Adds candidate `item`'s club id (the first dword of the candidate, which `exe::llist_add_tail` copies: push 4; push
/// item; ecx = the list -> thiscall) to the opponents list (`preseason_candidate::OPPONENTS`) of candidate `cand`,
/// making the list first when it has none (`exe::crt_operator_new`(0xe), cdecl, and `exe::new_llist`, thiscall; out of
/// memory the list stays null and the add crashes, as in the original).
pub(crate) unsafe fn add_preseason_opponent(cand: usize, item: usize) {
    if read_usize(cand + preseason_candidate::OPPONENTS) == 0 {
        let m = exe::crt_operator_new(0xe);
        write_usize(cand + preseason_candidate::OPPONENTS, if m != 0 { exe::new_llist(m) } else { 0 });
    }
    exe::llist_add_tail(read_usize(cand + preseason_candidate::OPPONENTS), item, 4);
}

/// The first of the `count` candidate pointers `sorted` (sorted by nation and band) whose candidate has the nation's id
/// (`preseason_candidate::NATION_ID`), or 0: bsearch (`exe::crt_bsearch`: 5 pushes; add esp, 0x14 -> cdecl, through
/// `compare_friendly_candidate_ptrs_by_nation` 0x5c5290) with a 0x16-byte key that has 0xff at +5 and the nation id at
/// +6 (the rest zero), then back while the previous pointer is of the same nation.
pub(crate) unsafe fn first_candidate_of_nation(sorted: usize, count: u32, nation: Nation) -> usize {
    let mut key = [0u8; 0x16];
    key[5] = 0xff;
    key[6..10].copy_from_slice(&read_u32(nation.addr()).to_le_bytes());
    let pkey = key.as_ptr() as usize;
    let mut q = exe::crt_bsearch(&pkey as *const usize as usize, sorted, count, 4, 0x5c5290);
    if q == 0 {
        return 0;
    }
    while q > sorted {
        if read_u32(read_usize(q - 4) + preseason_candidate::NATION_ID) != read_u32(nation.addr()) {
            break;
        }
        q -= 4;
    }
    q
}

/// The pre-season planning gate shared by both halves: the league entry `ent` of `G_LEAGUE_TABLE` (0x48 bytes) has a
/// nation with `.league_selected()`, its season (`key_nation_record::START_DATE`) has not started (year unsigned, day
/// signed) and its date `key_nation_record::END_DATE` minus 0x34 weeks (`exe::date_sub_weeks`: lea ecx, [entry + 0x39];
/// 2 pushes -> thiscall) has already arrived.
pub(crate) unsafe fn preseason_league_open(ent: usize) -> bool {
    let nation = Nation(read_usize(ent));
    if nation.is_null() || nation.league_selected() == 0 || is_before_today(ent + key_nation_record::START_DATE) {
        return false;
    }
    let mut d = [0u8; 8];
    !is_after_today(exe::date_sub_weeks(ent + key_nation_record::END_DATE, &mut d, 0x34))
}

/// The opponent club ids in candidate `c`'s list (`preseason_candidate::OPPONENTS`), walked by the nodes
/// (`llist::HEAD`, `llist_node::NEXT`, the id at `llist_node::DATA`) without touching the list's cursor.
pub(crate) unsafe fn preseason_opponent_ids(c: usize) -> Vec<u32> {
    let l = read_usize(c + preseason_candidate::OPPONENTS);
    let mut v = Vec::new();
    if l == 0 {
        return v;
    }
    let mut node = read_usize(l + llist::HEAD);
    while node != 0 && v.len() < 0x1000 {
        v.push(read_u32(read_usize(node + llist_node::DATA)));
        node = read_usize(node + llist_node::NEXT);
    }
    v
}

/// Processes the replies to a friendly tournament's invitations and, when every invited club has accepted, creates the
/// tournament's competition.
///
/// For each invited place k (1 up to `tournament_slot::TEAM_COUNT`, a signed byte) with a club and a pending invitation
/// (`tournament_slot::INVITE_PENDING` 1) that answers now (`friendly_club_answers_now`). The answer (`friendly_tournament_reply_accepted`): yes marks the place 3;
/// no empties it (club and mark 0) and, when the host is not human, a replacement is picked (Friendly::pick_replacement_invitee
/// 0x5c6350(tournament, k)) and the invitations go out again (Friendly::send_tournament_invitations 0x5c5310). Either
/// way the host's manager gets news 10 (`exe::new_newsitem`(10, 0)): the host's id, the club's id, the start day and
/// year (`tournament_slot::START_DATE`), 3 (yes) or 4 (no) and the slot index (`tournament_slot::SLOT_INDEX`).
///
/// With every place accepted and no competition yet (`tournament_slot::COMPETITION`), each place (the host's too) whose
/// club is there twice is emptied, and so is each one whose club is no longer free on the dates. If still all accepted:
/// the competition record (id = the Friendly's `friendly::FIRST_TOURNAMENT_COMP_ID` + the slot index) gets the name in
/// `competition::NAME` and `competition::SHORT_NAME`, the tag "Fr" at +0x53, the id, the host nation's continent, the
/// host's nation when every invited club shares it (otherwise none), the host's colours and reputation 0. Kind 1 builds
/// a MiniCup (operator new 0xbc; MiniCup::MiniCup(places, record, start date, year, sides, flags)); any other a MiniLeague
/// (0xf6; MiniLeague::MiniLeague(count, places, record, start date, the +0xd byte, 1, tie-breaks {+0xe byte, 1, 2, 3},
/// four zero promotion bytes, year, sides, flags)); sides 1 with a common nation, 2 with only a continent, 4 otherwise;
/// flags `tournament_slot::COMP_FLAGS_A` | `COMP_FLAGS_B`, with 2 added when A is 0x80. None: the error box of
/// friendly.cpp (0x9cd0a0) line 0xac0 (cup) or 0xaeb (league). The competition goes into `tournament_slot::COMPETITION`
/// and [`G_COMP_OBJECT_TABLE`]; a cup has its first round set up (`exe::cup_set_up_round`(cup, 0), even when null).
/// Original: `Friendly::process_tournament_replies` (0x5c5820, friendly.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn friendly_process_tournament_replies(this: usize, tournament: usize, force: u32, club: usize) {
    let t = tournament;
    let host = Club(read_usize(t + tournament_slot::HOST));
    let host_nation = host.nation();
    let continent = if !host_nation.is_null() { host_nation.continent() } else { 0 };
    let place = |k: i8| t + tournament_slot::INVITED_CLUBS + k as usize * 4;
    let mark = |k: i8| t + tournament_slot::INVITE_PENDING + k as usize;
    let count = || read_i16(t + tournament_slot::TEAM_COUNT);
    let mut accepted = 0i8;
    let mut k = 1i8;
    while (k as i16) < count() {
        let c = read_usize(place(k));
        if c != 0 && read_u8(mark(k)) == 1 {
            if !friendly_club_answers_now(c, force, club) {
                k = k.wrapping_add(1);
                continue;
            }
            covered!("sbG_4 tournament reply");
            let code: u8 = if friendly_tournament_reply_accepted(this, t, host.addr(), c) {
                write_u8(mark(k), 3); // sbG_4: accepted
                3
            } else {
                write_usize(place(k), 0);
                write_u8(mark(k), 0);
                if exe::human_manager_is_human_club(host, 0, 1, 0, 0) == 0 {
                    let pick: unsafe extern "thiscall" fn(usize, usize, u32) = core::mem::transmute(FN_FRIENDLY_PICK_REPLACEMENT_AT);
                    pick(this, t, k as u8 as u32);
                    let invite: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(FN_FRIENDLY_SEND_INVITATIONS_AT);
                    invite(this, t);
                }
                4
            };
            let mut news = [0u32; 0x38];
            let n = news.as_mut_ptr() as usize;
            exe::new_newsitem(n, 0xa, 0);
            exe::newsitem_set_slot(n, 0, read_u32(host.addr()));
            exe::newsitem_set_slot(n, 1, read_u32(c));
            exe::newsitem_set_slot(n, 2, read_i16(t + tournament_slot::START_DATE) as i32 as u32);
            exe::newsitem_set_slot(n, 3, read_u16(t + tournament_slot::START_DATE + 2) as u32);
            exe::newsitem_set_slot(n, 4, code as u32);
            exe::newsitem_set_slot(n, 5, read_u8(t + tournament_slot::SLOT_INDEX) as i8 as u32);
            exe::news_send_to_club_manager(read_usize(G_NEWS), n, host);
        }
        if read_usize(place(k)) != 0 && read_u8(mark(k)) == 3 {
            accepted = accepted.wrapping_add(1);
        }
        k = k.wrapping_add(1);
    }
    let all_in = |accepted: i8| accepted as i32 == count() as i32 - 1 && read_usize(t + tournament_slot::COMPETITION) == 0;
    if all_in(accepted) && count() > 0 {
        let mut k = 0i8;
        while (k as i16) < count() {
            let n = count();
            if (0..n).any(|j| j as i8 != k && read_usize(place(k)) == read_usize(place(j as i8))) {
                write_usize(place(k), 0);
                write_u8(mark(k), 0);
                accepted = accepted.wrapping_sub(1);
            }
            let c = read_usize(place(k));
            if c != 0 && exe::friendly_is_club_free_on_date(this, (t + tournament_slot::START_DATE) as *mut [u8; 8], c, read_u8(t + tournament_slot::KIND) as u32) == 0 {
                write_usize(place(k), 0);
                write_u8(mark(k), 0);
                accepted = accepted.wrapping_sub(1);
            }
            k = k.wrapping_add(1);
        }
    }
    if all_in(accepted) {
        covered!("sbG_4 tournament created");
        create_friendly_tournament_comp(this, t, host.addr(), host_nation.addr(), continent);
    }
}

/// Comparer for `friendly_process_tournament_replies`: it sends news, picks replacements and builds a competition, so
/// only the original runs; then the plan, with the answers computed before it (`friendly_tournament_reply_accepted` on
/// each pending place that answers): a yes leaves the club in its place marked 3 (or the place emptied by the final
/// check), a no does not.
pub(crate) unsafe extern "thiscall" fn compare_friendly_process_tournament_replies(this: usize, tournament: usize, force: u32, club: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_FRIENDLY_PROCESS_TOURNAMENT_REPLIES);
    let t = tournament;
    let host = read_usize(t + tournament_slot::HOST);
    let n = read_i16(t + tournament_slot::TEAM_COUNT).clamp(0, 4) as usize;
    let plan: Vec<(usize, usize, bool)> = (1..n)
        .filter_map(|k| {
            let c = read_usize(t + tournament_slot::INVITED_CLUBS + k * 4);
            if c == 0 || read_u8(t + tournament_slot::INVITE_PENDING + k) != 1 || !friendly_club_answers_now(c, force, club) {
                return None;
            }
            Some((k, c, friendly_tournament_reply_accepted(this, t, host, c)))
        })
        .collect();
    o(this, tournament, force, club);
    let wrong: Vec<(usize, usize, bool)> = plan.iter().copied()
        .filter(|&(k, c, yes)| {
            let (now, marked) = (read_usize(t + tournament_slot::INVITED_CLUBS + k * 4), read_u8(t + tournament_slot::INVITE_PENDING + k) == 3);
            // a yes may still be emptied by the final check (the club twice, or no longer free)
            if yes { !(now == c && marked || now == 0) } else { now == c && marked }
        })
        .collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("friendly_process_tournament_replies({:#x}): the answers differ (place, club, rust yes) {:x?}", t, wrong));
}

/// Rule: a date is open to a club for a friendly only if it is not one of the dates already chosen (4), not within
/// a tournament it plays (2, or 3 while the tournament is not set up yet) nor close to one, not within a day of a
/// friendly it plays (5 on the day itself) or of a scheduled request (6 on the day itself), the club has no match
/// there, its stadium is free (for kinds 0 to 2, when asked) and the date is at least a week ahead; a request for dates
/// (kind 11) also needs the days up to the chosen block free and the date near it. A friendly whose opponent is no
/// longer free on its day is cancelled and the question asked again.
///
/// `Friendly::get_club_date_status(club, date, &tournament, &friendly, &request, chosen, n, kind, check_stadium)`: the
/// three outputs zeroed; `club_date_status_plan`: the `n` chosen dates (8 bytes each, a signed byte index), then
/// `tournament_status`, `friendly_status`, `request_status`; a request for dates (`KIND_DATE_REQUEST`) with chosen
/// dates `date_request_status`, without them the club free on the date (kind 0); any other kind the club free on the
/// date for `kind` and, with `check_stadium` and kind 0 to 2, its stadium (`club::STADIUM`) not in use that day
/// (`exe::fixture_manager_is_stadium_in_use`([`G_FIXTURE_MANAGER`], stadium, day, year, −1)); then 2 when less than a
/// week ahead (`sooner_than_a_week`), else 1. A retry takes the friendly out of its list (`exe::llist_remove`) and
/// returns the answer of Friendly::get_club_date_status on [`G_FRIENDLY`] (not on `this`) with the same arguments and
/// `check_stadium` 1. The rest days of a bad tournament kind show the box of line 0xf18 (and count 1).
/// Original: `Friendly::get_club_date_status` (0x5c75a0, friendly.cpp, thiscall, ret 0x24).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn friendly_get_club_date_status(this: usize, club: usize, date: usize, tournament: *mut usize, friendly: *mut usize,
    request: *mut usize, chosen: usize, n: u32, kind: u32, check_stadium: u32) -> u8 {
    for out in [tournament, friendly, request] {
        *out = 0;
    }
    let s = club_date_status_plan(Friendly(this), club, date, chosen, n as i16, kind, check_stadium);
    if s.retry != 0 {
        exe::llist_remove(Friendly(this).friendly_match_list(), s.retry);
        let again: unsafe extern "thiscall" fn(usize, usize, usize, *mut usize, *mut usize, *mut usize, usize, u32, u32, u32) -> u8 =
            core::mem::transmute(FN_FRIENDLY_GET_CLUB_DATE_STATUS);
        return again(read_usize(G_FRIENDLY), club, date, tournament, friendly, request, chosen, n, kind, 1);
    }
    *tournament = s.tournament;
    *friendly = s.friendly;
    *request = s.request;
    s.value
}

/// Comparer for `friendly_get_club_date_status`: the copy's answer is worked out first (it only moves the list
/// cursors, which the original rewinds); when it would take a friendly out and ask again, only the original runs;
/// otherwise the value and the three outputs must match.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_friendly_get_club_date_status(this: usize, club: usize, date: usize, tournament: *mut usize, friendly: *mut usize,
    request: *mut usize, chosen: usize, n: u32, kind: u32, check_stadium: u32) -> u8 {
    let plan = club_date_status_plan(Friendly(this), club, date, chosen, n as i16, kind, check_stadium);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, *mut usize, *mut usize, *mut usize, usize, u32, u32, u32) -> u8>(IDX_FRIENDLY_GET_CLUB_DATE_STATUS)(
        this, club, date, tournament, friendly, request, chosen, n, kind, check_stadium);
    if plan.retry != 0 {
        return r;
    }
    let got = (r, *tournament, *friendly, *request);
    SCOREBOARD.record(got == (plan.value, plan.tournament, plan.friendly, plan.request),
        || format!("friendly_get_club_date_status({:#x}, club {:#x}, date {:#x}, n {}, kind {}, check {}): original {:x?} copy {:x?}", this, club, read_u32(date), n as i16, kind as u8, check_stadium,
            got, (plan.value, plan.tournament, plan.friendly, plan.request)));
    r
}

/// Whether an invited club with a pending invitation answers now: a human club (`exe::human_manager_is_human_club`(club,
/// 0, 1, 0, 0)) only when it is the `club` asked about; an AI club when it is that club or with `force`.
pub(crate) unsafe fn friendly_club_answers_now(c: usize, force: u32, club: usize) -> bool {
    if exe::human_manager_is_human_club(c, 0, 1, 0, 0) != 0 { c == club } else { force != 0 || c == club }
}

/// What an invited club `club` answers to a tournament hosted by `host`: no if it is not free on the tournament's dates
/// (`exe::friendly_is_club_free_on_date`(this, start date, club, `tournament_slot::KIND`)) or either club has no nation.
/// Otherwise the pull of the trip: 1.65 within the same nation, 1.52625 abroad, times 0.85 for a different region
/// (`nation::ACTUAL_REGION`) and again for a different continent (`nation::CONTINENT`); when both clubs' stadiums have a
/// city, times (the invited club's `club::MIN_ATTENDANCE` / ((the distance in degrees × 0.55 + 1) × 60000) + 1). The club
/// says no only when the host's reputation (`club::REPUTATION`, signed) is below the invited club's divided by the pull
/// and the gap between them is above the pull × 600 (x87 compares: an unordered result counts as "below").
pub(crate) unsafe fn friendly_tournament_reply_accepted(this: usize, tournament: usize, host: usize, club: usize) -> bool {
    let host = Club(host);
    let club = Club(club);
    if exe::friendly_is_club_free_on_date(this, (tournament + tournament_slot::START_DATE) as *mut [u8; 8], club, read_u8(tournament + tournament_slot::KIND) as u32) == 0 {
        return false;
    }
    let (theirs, ours) = (club.nation().addr(), host.nation().addr());
    if theirs == 0 || ours == 0 {
        return false;
    }
    let mut pull = if theirs == ours { read_f64(rdata::F64_1_65) } else { read_f64(rdata::F64_1_52625) }; // sbG_4: 1.52625 abroad
    if read_u8(theirs + nation::ACTUAL_REGION) != read_u8(ours + nation::ACTUAL_REGION) {
        pull *= read_f64(rdata::F64_0_85);
    }
    if read_usize(theirs + nation::CONTINENT) != read_usize(ours + nation::CONTINENT) {
        pull *= read_f64(rdata::F64_0_85);
    }
    let city = |c: usize| if Club(c).stadium().0 != 0 { Club(c).stadium().city() } else { 0 };
    let (far, near) = (city(club.addr()), city(host.addr()));
    if far != 0 && near != 0 {
        let d_lon = City(far).longitude() - City(near).longitude();
        let d_lat = City(far).latitude() - City(near).latitude();
        let distance = (d_lat * d_lat + d_lon * d_lon).sqrt();
        let one = read_f64(rdata::F64_1);
        pull *= club.min_attendance() as f64 / ((distance * read_f64(rdata::F64_0_55) + one) * read_f64(rdata::F64_60000)) + one; // 60000
    }
    let (theirs, ours) = (club.reputation() as i32, host.reputation() as i32);
    let refuses = !(ours as f64 >= theirs as f64 / pull) && !(pull * read_f64(rdata::F64_600) >= theirs.wrapping_sub(ours) as f64);
    !refuses
}

/// The competition of a friendly tournament whose invitations were all accepted (the second half of
/// `friendly_process_tournament_replies`): its record filled, the MiniCup or MiniLeague built and registered.
pub(crate) unsafe fn create_friendly_tournament_comp(this: usize, t: usize, host: usize, host_nation: usize, continent: usize) {
    let host = Club(host);
    let count = read_i16(t + tournament_slot::TEAM_COUNT);
    let mut k = 1i8;
    let mut common = host_nation;
    while (k as i16) < count {
        if read_usize(read_usize(t + tournament_slot::INVITED_CLUBS + k as usize * 4) + club::NATION) != host_nation {
            common = 0;
        }
        k = k.wrapping_add(1);
    }
    let id = (read_i16(this + friendly::FIRST_TOURNAMENT_COMP_ID) as i32).wrapping_add(read_u8(t + tournament_slot::SLOT_INDEX) as i8 as i32);
    let record = read_usize(G_CLUB_COMP_TABLE).wrapping_add((id as usize).wrapping_mul(0x6b));
    copy_c_string(record + competition::NAME, t + tournament_slot::NAME);
    copy_c_string(record + competition::SHORT_NAME, t + tournament_slot::NAME);
    copy_c_string(record + competition::THREE_LETTER_NAME, FRIENDLY_TOURNAMENT_TAG); // the short tag
    write_i32(record, id);
    write_usize(record + competition::CONTINENT, continent);
    write_usize(record + competition::NATION, common);
    write_u32(record + competition::FOREGROUND_COLOUR, host.fore_colour1() as u32);
    write_u32(record + competition::BACKGROUND_COLOUR, host.back_colour1() as u32);
    write_i16(record + competition::REPUTATION, 0);
    let a = read_u16(t + tournament_slot::COMP_FLAGS_A);
    let flags = (a | read_u16(t + tournament_slot::COMP_FLAGS_B)) as u32 | if a == 0x80 { 2 } else { 0 };
    let sides: u32 = if common != 0 { 1 } else if continent != 0 { 2 } else { 4 }; // sbG_4: the sides byte
    // simplification: the original pushes the sides byte, the year word and the flags word in dwords with stack and
    // register leftovers above them; the constructors read only the low byte or word
    let (year, start, places) = (read_u16(t + tournament_slot::START_DATE + 2) as u32, t + tournament_slot::START_DATE, t + tournament_slot::INVITED_CLUBS);
    let comp = if read_u8(t + tournament_slot::KIND) == 1 {
        let p = exe::crt_operator_new(0xbc);
        let r = if p != 0 {
            let build: unsafe extern "thiscall" fn(usize, usize, usize, usize, u32, u32, u32) -> usize = core::mem::transmute(FN_MINI_CUP_AT);
            build(p, places, record, start, year, sides, flags)
        } else {
            0
        };
        write_usize(t + tournament_slot::COMPETITION, r);
        if r == 0 {
            show_error_at(0x9cd0a0, 0xac0);
        }
        r
    } else {
        let tiebreaks = [read_u8(t + tournament_slot::FIRST_TIEBREAK), 1, 2, 3]; // +0xe: the first tie-break code
        let promotion = [0u8; 4];
        let p = exe::crt_operator_new(0xf6);
        let r = if p != 0 {
            let build: unsafe extern "thiscall" fn(usize, u32, usize, usize, usize, u32, u32, usize, usize, u32, u32, u32) -> usize = core::mem::transmute(FN_MINI_LEAGUE_AT);
            build(p, count as u16 as u32, places, record, start, read_u8(t + tournament_slot::WIN_POINTS) as u32, 1, tiebreaks.as_ptr() as usize, promotion.as_ptr() as usize, year, sides, flags) // +0xd: the win points
        } else {
            0
        };
        write_usize(t + tournament_slot::COMPETITION, r);
        if r == 0 {
            show_error_at(0x9cd0a0, 0xaeb);
        }
        r
    };
    write_usize(read_usize(G_COMP_OBJECT_TABLE) + id as usize * 4, comp);
    if read_u8(t + tournament_slot::KIND) == 1 {
        exe::cup_set_up_round(comp, 0);
    }
}

/// True if `date` is less than a week ahead: today (`G_CURRENT_DATE`) after `date` − 7 days.
pub(crate) unsafe fn sooner_than_a_week(date: usize) -> bool {
    compare_dates(G_CURRENT_DATE, at(&days_before(date, 7))) > 0
}

/// The tournaments: first a tournament whose window (its start date − 1 to the start + its kind's rest days) holds the
/// date strictly: the slot, and 2 if its competition exists (`tournament_slot::COMPETITION`), 3 if not. Then the wider
/// windows (the start − the rest days of `kind` − 1 to the start + its kind's rest days + 1, strictly): 2.
pub(crate) unsafe fn tournament_status(this: Friendly, club: usize, date: usize, kind: u32) -> Option<ClubDateStatus> {
    for slot in club_tournament_slots(this, club) {
        let rest = rest_days(read_u8(slot + tournament_slot::KIND));
        let start = days_before(slot + tournament_slot::START_DATE, 1);
        let end = days_after(slot + tournament_slot::START_DATE, rest);
        if strictly_between(date, &start, &end) {
            covered!("sbH_3 date in a tournament");
            let created = read_usize(slot + tournament_slot::COMPETITION) != 0;
            return Some(ClubDateStatus { tournament: slot, ..ClubDateStatus::answer(if created { DATE_TAKEN } else { DATE_TAKEN + 1 }) });
        }
    }
    for slot in club_tournament_slots(this, club) {
        let rest = rest_days(read_u8(slot + tournament_slot::KIND));
        let before = rest_days(kind as u8);
        let start = days_before(slot + tournament_slot::START_DATE, before + 1);
        let end = days_after(slot + tournament_slot::START_DATE, rest + 1);
        if strictly_between(date, &start, &end) {
            return Some(ClubDateStatus::answer(DATE_TAKEN));
        }
    }
    None
}

/// The friendlies (`friendly::FRIENDLY_MATCH_LIST`, its cursor rewound, `exe::llist_get_next`): the first one between
/// two clubs (`friendly_match::HOME_CLUB`, `friendly_match::AWAY_CLUB`) with `club` in it and its date within a day of
/// `date` (inclusive). On its very day, if the other club is not free then
/// (`exe::friendly_is_club_free_on_date`(date, other, 0)) the match is to be taken out and the question asked again;
/// the day before or after: 2; its day: the match and 5.
pub(crate) unsafe fn friendly_status(this: Friendly, club: usize, date: usize) -> Option<ClubDateStatus> {
    let list = this.friendly_match_list();
    if list.is_null() {
        return None;
    }
    list.set_cursor(list.head());
    loop {
        let m = exe::llist_get_next(this.friendly_match_list());
        if m == 0 {
            return None;
        }
        let (home, away) = (read_usize(m + friendly_match::HOME_CLUB), read_usize(m + friendly_match::AWAY_CLUB));
        if home == 0 || away == 0 {
            continue;
        }
        let other = if home == club { away } else if away == club { home } else { continue };
        let start = days_before(m + friendly_match::DATE, 1);
        let end = days_after(m + friendly_match::DATE, 1);
        if compare_dates(date, at(&start)) < 0 || compare_dates(date, at(&end)) > 0 {
            continue;
        }
        covered!("sbH_3 date near a friendly");
        if same_date(m + friendly_match::DATE, date) && exe::friendly_is_club_free_on_date(this, date as *mut [u8; 8], other, 0) == 0 {
            covered!("sbH_3 friendly with a busy opponent");
            return Some(ClubDateStatus { retry: m, ..ClubDateStatus::answer(0) });
        }
        if same_date(date, at(&start)) || same_date(date, at(&end)) {
            return Some(ClubDateStatus::answer(DATE_TAKEN));
        }
        return Some(ClubDateStatus { friendly: m, ..ClubDateStatus::answer(DATE_FRIENDLY) });
    }
}

/// The scheduled requests (`friendly::SCHEDULED_SLOT_LIST`, its cursor rewound): the first node of `club` with a slot
/// in use (its requesting club) dated within a day of `date`, the days looked at in order from the day before: on the
/// day itself the node and 6, the day before or after 2.
pub(crate) unsafe fn request_status(this: Friendly, club: usize, date: usize) -> Option<ClubDateStatus> {
    let list = Llist(this.scheduled_slot_list());
    if list.is_null() {
        return None;
    }
    list.set_cursor(list.head());
    loop {
        let node = exe::llist_get_next(this.scheduled_slot_list());
        if node == 0 {
            return None;
        }
        if read_usize(node) != club {
            continue;
        }
        let mut day = days_before(date, 1);
        let last = days_after(date, 1);
        while compare_dates(at(&last), at(&day)) >= 0 {
            let count = read_i8(node + SCHEDULED_SLOT_COUNT);
            let mut c: i8 = 0;
            while c < count {
                let slot = node + SCHEDULED_SLOTS + (c as isize as usize).wrapping_mul(SCHEDULED_SLOT_SIZE);
                if read_usize(slot + friendly_match::REQUESTING_CLUB) != 0 && same_date(slot, at(&day)) {
                    if same_date(date, at(&day)) {
                        return Some(ClubDateStatus { request: node, ..ClubDateStatus::answer(DATE_REQUEST) });
                    }
                    return Some(ClubDateStatus::answer(DATE_TAKEN));
                }
                c += 1;
            }
            day = days_after(at(&day), 1);
        }
    }
}

/// A request for dates (`kind` 0xb) with `n` chosen dates: the days between the date and the chosen block (from the
/// date to the first chosen − 1 when the date is before it; from the last chosen + 1 to the date + 1 when after),
/// strictly before the end, must all be free for the club (`exe::friendly_is_club_free_on_date`(day, club, 0)), or 2;
/// a chosen date the day before or after the date: 2 (on it: 4); more than three days before the first chosen date or
/// after the last: 2; less than a week ahead: 2; otherwise 1.
pub(crate) unsafe fn date_request_status(this: Friendly, club: usize, date: usize, chosen: usize, n: i16) -> u8 {
    let (first, last) = (chosen_date(chosen, 0), chosen_date(chosen, n as i32 - 1));
    let window = if compare_dates(first, date) > 0 {
        let mut start = [0u8; 8];
        core::ptr::copy_nonoverlapping(date as *const u8, start.as_mut_ptr(), 8);
        Some((start, days_before(first, 1)))
    } else if compare_dates(last, date) < 0 {
        Some((days_after(last, 1), days_after(date, 1)))
    } else {
        None
    };
    if let Some((mut day, end)) = window {
        while compare_dates(at(&end), at(&day)) > 0 {
            if exe::friendly_is_club_free_on_date(this, day.as_mut_ptr() as *mut [u8; 8], club, 0) == 0 {
                covered!("sbH_3 request for dates with a busy day");
                return DATE_TAKEN;
            }
            day = days_after(at(&day), 1);
        }
    }
    let (before, after) = (days_before(date, 1), days_after(date, 1));
    let mut k: i8 = 0;
    while (k as i16) < n {
        let c = chosen_date(chosen, k as i32);
        if same_date(c, at(&before)) || same_date(c, at(&after)) {
            return DATE_TAKEN;
        }
        if same_date(c, date) {
            return DATE_CHOSEN;
        }
        k = k.wrapping_add(1);
    }
    if compare_dates(at(&days_before(first, 3)), date) > 0 || compare_dates(at(&days_after(last, 3)), date) < 0 {
        return DATE_TAKEN;
    }
    if sooner_than_a_week(date) { DATE_TAKEN } else { DATE_FREE }
}

/// The whole answer of `friendly_get_club_date_status` (see there), the retry included.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn club_date_status_plan(this: Friendly, club: usize, date: usize, chosen: usize, n: i16, kind: u32, check_stadium: u32) -> ClubDateStatus {
    let mut k: i8 = 0;
    while (k as i16) < n {
        if same_date(chosen_date(chosen, k as i32), date) {
            return ClubDateStatus::answer(DATE_CHOSEN);
        }
        k = k.wrapping_add(1);
    }
    if let Some(s) = tournament_status(this, club, date, kind).or_else(|| friendly_status(this, club, date)).or_else(|| request_status(this, club, date)) {
        return s;
    }
    if kind as u8 == KIND_DATE_REQUEST {
        if n != 0 {
            return ClubDateStatus::answer(date_request_status(this, club, date, chosen, n));
        }
        if exe::friendly_is_club_free_on_date(this, date as *mut [u8; 8], club, 0) == 0 {
            return ClubDateStatus::answer(DATE_TAKEN);
        }
    } else {
        if exe::friendly_is_club_free_on_date(this, date as *mut [u8; 8], club, kind) == 0 {
            return ClubDateStatus::answer(DATE_TAKEN);
        }
        // the original pushes the day and the year words with the high halves of its registers: the year's are those
        // of `check_stadium` (1 in every caller), the day's are a leftover the callee does not read
        if check_stadium != 0 && matches!(kind as u8, 0..=2)
            && exe::fixture_manager_is_stadium_in_use(read_usize(G_FIXTURE_MANAGER), Club(club).stadium().addr(), read_u16(date) as u32,
                (check_stadium & 0xffff_0000) | read_u16(date + 2) as u32, 0xffff_ffff) != 0
        {
            covered!("sbH_3 stadium in use");
            return ClubDateStatus::answer(DATE_TAKEN);
        }
    }
    if sooner_than_a_week(date) {
        return ClubDateStatus::answer(DATE_TAKEN);
    }
    covered!("sbH_3 date free");
    ClubDateStatus::answer(DATE_FREE)
}

/// `date` moved `days` back (Date::sub_days `exe::date_sub_days`, into a new date).
pub(crate) unsafe fn days_before(date: usize, days: u32) -> [u8; 8] {
    let mut out = [0u8; 8];
    exe::date_sub_days(date, out.as_mut_ptr() as usize, days);
    out
}

/// `date` moved `days` on (Date::add_days `exe::date_add_days`, into a new date).
pub(crate) unsafe fn days_after(date: usize, days: u32) -> [u8; 8] {
    let mut out = [0u8; 8];
    exe::date_add_days(date, out.as_mut_ptr() as usize, days);
    out
}

/// True if `date` lies strictly between `start` and `end` (`compare_dates`: the year unsigned, then the day signed).
pub(crate) unsafe fn strictly_between(date: usize, start: &[u8; 8], end: &[u8; 8]) -> bool {
    compare_dates(at(start), date) < 0 && compare_dates(at(end), date) > 0
}

/// The 8-byte date `k` of the chosen dates `chosen`.
pub(crate) fn chosen_date(chosen: usize, k: i32) -> usize {
    chosen.wrapping_add((k as usize).wrapping_mul(8))
}

/// The tournament slots (`friendly::TOURNAMENT_SLOTS`, 127 of `tournament_slot::SIZE`) in use (`tournament_slot::HOST`)
/// with `club` among their four invited clubs (`tournament_slot::INVITED_CLUBS`).
pub(crate) unsafe fn club_tournament_slots(this: Friendly, club: usize) -> impl Iterator<Item = usize> {
    (0..0x7f).map(move |i| this.addr() + friendly::TOURNAMENT_SLOTS + i * 0x69).filter(move |&slot| {
        read_usize(slot + tournament_slot::HOST) != 0 && (0..4).any(|j| read_usize(slot + tournament_slot::INVITED_CLUBS + 4 * j) == club)
    })
}

/// The rest days of a tournament kind byte (`friendly_get_rest_days_for_kind`: 2 for kinds 1 and 10, 3 for kind 2, 1
/// for kinds 0, 3, 4 and 11; any other: the friendly.cpp box of line 0xf18 and 1).
pub(crate) unsafe fn rest_days(kind: u8) -> u32 {
    friendly_get_rest_days_for_kind(kind as u32) as u32
}

/// Friendly::send_tournament_invitations (thiscall(tournament), ret 4) and Friendly::pick_replacement_invitee
/// (thiscall(tournament, place), ret 8), called by their addresses (both in the cx05_21 item).
pub(crate) const FN_FRIENDLY_SEND_INVITATIONS_AT: usize = 0x5c5310;

pub(crate) const FN_FRIENDLY_PICK_REPLACEMENT_AT: usize = 0x5c6350;

/// MiniCup::MiniCup (thiscall, ret 0x18) and MiniLeague::MiniLeague (thiscall, ret 0x2c), called by their addresses
/// (cx05_12 and cx05_13).
pub(crate) const FN_MINI_CUP_AT: usize = 0x765bf0;

pub(crate) const FN_MINI_LEAGUE_AT: usize = 0x766500;

/// The short-name tag every friendly tournament's competition record gets ("Fr", .data 0x9cd0f0).
pub(crate) const FRIENDLY_TOURNAMENT_TAG: usize = 0x9cd0f0;

/// The answers of Friendly::get_club_date_status: the date is free, taken (or too close to something), in a
/// tournament already created (2) or not yet (3), one of the chosen dates, the day of a friendly, or the day of a
/// scheduled request.
pub(crate) const DATE_FREE: u8 = 1;

pub(crate) const DATE_TAKEN: u8 = 2;

pub(crate) const DATE_CHOSEN: u8 = 4;

pub(crate) const DATE_FRIENDLY: u8 = 5;

pub(crate) const DATE_REQUEST: u8 = 6;

/// The tournament kind of a request for dates (`kind` 0xb): the chosen dates are checked instead of the club's own.
pub(crate) const KIND_DATE_REQUEST: u8 = 0xb;

/// A node of the scheduled slot list (`friendly::SCHEDULED_SLOT_LIST`): the club +0, the slot count +8 (a signed byte)
/// and the slots from +9, 0x19 bytes each (a date +0 and the requesting club +0xc, as a friendly match record).
pub(crate) const SCHEDULED_SLOT_COUNT: usize = 0x8;

pub(crate) const SCHEDULED_SLOTS: usize = 0x9;

pub(crate) const SCHEDULED_SLOT_SIZE: usize = 0x19;

/// What `friendly_get_club_date_status` answers, worked out without side effects but for the list cursors: the value
/// and the three outputs, or the friendly match to take out of the list before asking again (`retry`).
pub(crate) struct ClubDateStatus {
    pub(crate) value: u8,
    pub(crate) tournament: usize,
    pub(crate) friendly: usize,
    pub(crate) request: usize,
    pub(crate) retry: usize,
}

impl ClubDateStatus {
    pub(crate) fn answer(value: u8) -> Self {
        ClubDateStatus { value, tournament: 0, friendly: 0, request: 0, retry: 0 }
    }
}

/// Destroys the friendlies competition: its vtable back; each of the 127 tournament slots (`friendly::TOURNAMENT_SLOTS`,
/// 0x69 bytes) with a host and a competition destroys the competition (virtual 0 with 1); the planned friendlies freed;
/// the four lists (friendly matches, dates requests, pending tournaments, requests awaiting a reply) destroyed; the
/// international date table and the sorted nations freed; each nation's list (`G_NATION_COUNT` of them) destroyed and
/// the array freed; the banned nation pairs freed; then `Comp::~Comp`. The pointers are left as they are.
/// Original: `Friendly::~Friendly` (0x5c22d0, friendly.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_friendly(this: usize) {
    covered!("cx05_1 friendlies destroyed");
    let f = Friendly(this);
    write_usize(this, FRIENDLY_VTABLE);
    for k in 0..0x7fusize {
        let slot = this + friendly::TOURNAMENT_SLOTS + k * 0x69;
        let competition = read_usize(slot + tournament_slot::COMPETITION);
        if read_usize(slot + tournament_slot::HOST) != 0 && competition != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(read_usize(read_usize(competition) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
            destroy(competition, 1);
        }
    }
    if f.planned_friendlies() != 0 {
        exe::crt_free(f.planned_friendlies());
    }
    delete_llist_if_any(f.friendly_match_list().addr());
    delete_llist_if_any(f.scheduled_slot_list());
    delete_llist_if_any(f.pending_tournament_list().addr());
    delete_llist_if_any(f.request_reply_list());
    if f.intl_date_table() != 0 {
        exe::crt_free(f.intl_date_table());
    }
    if f.sorted_nations() != 0 {
        exe::crt_free(f.sorted_nations());
    }
    if f.nation_lists() != 0 {
        let mut k = 0i32;
        while k < read_i32(G_NATION_COUNT) {
            delete_llist_if_any(read_usize(f.nation_lists() + k as usize * 4));
            k += 1;
        }
        exe::crt_free(f.nation_lists());
    }
    if f.banned_nation_pairs() != 0 {
        exe::crt_free(f.banned_nation_pairs());
    }
    // ponytail: the original then runs the C runtime's vector destructor over the 127 slots with the slot destructor
    // 0x5a53c0, an empty body: nothing to undo, so the copy skips it.
    exe::drop_comp(this);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_friendly(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_FRIENDLY)(this)
}

/// The tournament slot `index` (signed byte) of the friendlies (`friendly::TOURNAMENT_SLOTS`, 0x69 bytes each) when it
/// has a host (+0) and, if `date` is given, its start date equals it (Date::operator== `exe::date_operator_3d_3d` with
/// the date's two dwords); otherwise 0.
/// Original: `Friendly::get_tournament` (0x5c89a0, friendly.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn friendly_get_tournament(this: usize, index: u32, date: usize) -> usize {
    let slot = this + friendly::TOURNAMENT_SLOTS + (index as u8 as i8 as isize as usize).wrapping_mul(0x69);
    if date != 0 && exe::date_operator_3d_3d(slot + tournament_slot::START_DATE, read_u32(date), read_u32(date + 4)) == 0 {
        return 0;
    }
    if read_usize(slot + tournament_slot::HOST) == 0 { // cx05_20: a free slot is no tournament
        return 0;
    }
    slot
}

/// Comparer for `friendly_get_tournament`: both run (they only read) and return the same.
pub(crate) unsafe extern "thiscall" fn compare_friendly_get_tournament(this: usize, index: u32, date: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_FRIENDLY_GET_TOURNAMENT)(this, index, date);
    let n = friendly_get_tournament(this, index, date);
    SCOREBOARD.record(r == n, || format!("friendly_get_tournament({}) original={:#x} rust={:#x}", index as u8 as i8, r, n));
    r
}

/// The friendly dates request (`friendly::SCHEDULED_SLOT_LIST`, 0x107-byte records) of the current human manager's
/// club that still waits for opponents (+0x103 not 0); otherwise 0. The list's cursor goes back to its head first.
/// Original: `Friendly::find_human_club_open_dates_request` (0x5c6920, friendly.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn find_human_club_open_dates_request(this: usize) -> usize {
    let list = Friendly(this).scheduled_slot_list();
    if list == 0 {
        return 0;
    }
    let club = screen_manager_club();
    if club == 0 {
        return 0;
    }
    let l = Llist(list);
    l.set_cursor(l.head());
    loop {
        let request = exe::llist_get_next(Friendly(this).scheduled_slot_list());
        if request == 0 {
            return 0;
        }
        if read_usize(request) == club && read_usize(request + friendly_dates_request::AWAITING_OPPONENTS) != 0 { // cx05_20: the request still open
            return request;
        }
    }
}

/// Comparer for `find_human_club_open_dates_request`: both run (they only read; the list cursor ends where it ends)
/// and return the same.
pub(crate) unsafe extern "thiscall" fn compare_find_human_club_open_dates_request(this: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_FIND_HUMAN_CLUB_OPEN_DATES_REQUEST)(this);
    let n = find_human_club_open_dates_request(this);
    SCOREBOARD.record(r == n, || format!("find_human_club_open_dates_request original={:#x} rust={:#x}", r, n));
    r
}

/// Adds (`add` not 0) or removes `club` among the four invited clubs of the tournament the current human manager's
/// club hosts and has in use (the first such slot; none: the box at line 0xd95 and nothing more). Adding: a club
/// already invited gives the box at line 0xda2 and nothing more; otherwise it goes into the first empty place, marked
/// pending (`tournament_slot::INVITE_PENDING`), or nowhere when the four are taken. Removing: its place is emptied.
/// Then the invitations go out (`Friendly::send_tournament_invitations`).
/// Original: `Friendly::set_tournament_invite` (0x5c6990, friendly.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn set_tournament_invite(this: usize, club: usize, add: u32) {
    let host = screen_manager_club();
    let tournament = if host == 0 { 0 } else {
        (0..0x7fusize).map(|i| this + friendly::TOURNAMENT_SLOTS + i * 0x69)
            .find(|&t| read_usize(t + tournament_slot::HOST) != 0 && read_usize(t + tournament_slot::HOST) == host && read_usize(t + tournament_slot::IN_USE) != 0)
            .unwrap_or(0)
    };
    if tournament == 0 {
        return show_error_at(0x9cd0a0, 0xd95);
    }
    let invited = |k: usize| tournament + tournament_slot::INVITED_CLUBS + k * 4;
    if add != 0 {
        let mut free = -1i8;
        for k in 0..4usize {
            let c = read_usize(invited(k));
            if c == club {
                return show_error_at(0x9cd0a0, 0xda2);
            }
            if free == -1 && c == 0 {
                free = k as i8; // cx05_20: the first empty place
            }
        }
        if free != -1 {
            covered!("cx05_20 tournament invite added");
            write_usize(invited(free as usize), club);
            write_u8(tournament + tournament_slot::INVITE_PENDING + free as usize, 1);
        }
    } else if let Some(k) = (0..4usize).find(|&k| read_usize(invited(k)) == club) {
        write_usize(invited(k), 0);
    }
    exe::friendly_send_tournament_invitations(this, tournament);
}

/// Comparer for `set_tournament_invite`: the invitations go out as news (they cannot run twice); only the original.
pub(crate) unsafe extern "thiscall" fn compare_set_tournament_invite(this: usize, club: usize, add: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_SET_TOURNAMENT_INVITE)(this, club, add)
}

/// Builds a request of `count` open friendly dates for `club` and appends a copy to the dates requests list.
///
/// A request (`exe::crt_operator_new`(0x107); its ten date slots constructed by the C runtime's vector constructor
/// with FixedFixture::FixedFixture; out of memory: the box at line 0xed0 and 0): the club, `value` at +4, the count at
/// +8, +0x103 = 0; date slot k (k below `count`, signed) gets date k of `dates` (8 bytes each, Date::operator=), +8 and
/// +0x10 cleared, the club at +0xc and +0x14 and the byte +0x18 = 1. Without the list (`friendly::SCHEDULED_SLOT_LIST`)
/// a new one (`alloc_empty_list`; out of memory: the box at line 0xeeb, the request destroyed and 0). A copy of the
/// 0x107 bytes goes to the end of the list (`exe::llist_add_tail`; none: the box at line 0xef5, the request destroyed
/// and 0); the request is destroyed (the slots' empty destructor through the C runtime's vector destructor, then the
/// operator delete) and the list's copy is returned.
/// Original: `Friendly::add_friendly_dates_request` (0x5c71f0, friendly.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn add_friendly_dates_request(this: usize, club: usize, value: u32, count: u32, dates: usize) -> usize {
    let request = exe::crt_operator_new(FRIENDLY_DATES_REQUEST_SIZE);
    if request == 0 {
        show_error_at(0x9cd0a0, 0xed0);
        return 0;
    }
    exe::crt_vector_constructor_iterator(request + 9, 0x19, 0xa, FN_FIXEDFIXTURE_FIXEDFIXTURE, 0x5a53c0);
    let destroy_request = || {
        exe::crt_vector_destructor_iterator(request + 9, 0x19, 0xa, 0x5a53c0);
        exe::crt_operator_delete(request);
    };
    let n = count as u8 as i8;
    write_usize(request, club);
    write_u32(request + 4, value);
    write_u8(request + 8, n as u8);
    write_u32(request + friendly_dates_request::AWAITING_OPPONENTS, 0); // cx05_20: the request starts closed
    for k in 0..n.max(0) as usize {
        let slot = request + 9 + k * 0x19;
        let mut copy = [0u32; 2];
        exe::date_operator_3d(slot, copy.as_mut_ptr() as usize, dates + k * 8);
        write_u32(slot + 8, 0);
        write_usize(slot + scheduled_friendly_slot::REQUESTING_CLUB, club);
        write_u32(slot + scheduled_friendly_slot::OPPONENT, 0);
        write_usize(slot + scheduled_friendly_slot::CLUB, club);
        write_u8(slot + scheduled_friendly_slot::STATUS, 1);
    }
    if Friendly(this).scheduled_slot_list() == 0 {
        let list = alloc_empty_list();
        write_usize(this + friendly::SCHEDULED_SLOT_LIST, list);
        if list == 0 {
            show_error_at(0x9cd0a0, 0xeeb);
            destroy_request();
            return 0;
        }
    }
    let node = exe::llist_add_tail(Friendly(this).scheduled_slot_list(), request, FRIENDLY_DATES_REQUEST_SIZE);
    if node == 0 {
        show_error_at(0x9cd0a0, 0xef5);
        destroy_request();
        return 0;
    }
    covered!("cx05_20 dates request added");
    destroy_request();
    node
}

/// Comparer for `add_friendly_dates_request`: it allocates and appends to the list (it cannot run twice); only the
/// original, then the plan: the copy in the list with the club, the count and the request closed.
pub(crate) unsafe extern "thiscall" fn compare_add_friendly_dates_request(this: usize, club: usize, value: u32, count: u32, dates: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, usize) -> usize>(IDX_ADD_FRIENDLY_DATES_REQUEST)(this, club, value, count, dates);
    if r != 0 {
        let ok = read_usize(r) == club && read_u32(r + 4) == value && read_u8(r + 8) == count as u8 && read_u32(r + friendly_dates_request::AWAITING_OPPONENTS) == 0;
        SCOREBOARD.record(ok, || format!("add_friendly_dates_request({:#x}): the request in the list does not match", club));
    }
    r
}

/// Cancels a friendly dates request: without the request or the dates requests list, the box at line 0x112c and
/// nothing more. For each of its dates (+8 of them, signed): the club's fixtures on that day
/// (`exe::fixture_manager_find_fixtures` into a local list: the day, the requesting club, any competition): each
/// unplayed friendly (`fixture::HOME_GOALS` 0xff, competition [`KEY_CLUB_COMP_FRIENDLY`]) not on today's date leaves
/// the calendar (`exe::fixture_manager_remove_fixture`); the club's friendly on that date
/// (`exe::friendly_find_friendly_match`) is removed (`exe::friendly_remove_friendly_match`(match, 0)). Then the
/// request leaves the list (`exe::llist_remove`).
/// Original: `Friendly::cancel_friendly_dates_request` (0x5c85d0, friendly.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn cancel_friendly_dates_request(this: usize, request: usize) {
    if request == 0 || Friendly(this).scheduled_slot_list() == 0 {
        return show_error_at(0x9cd0a0, 0x112c);
    }
    let mut k = 0i8;
    while k < read_i8(request + 8) {
        let slot = request + 9 + k as usize * 0x19;
        let date = [read_u32(slot), read_u32(slot + 4)];
        let d = date.as_ptr() as usize;
        let mut list = [0u8; 0x10];
        let l = list.as_mut_ptr() as usize;
        exe::new_llist(l);
        let club_id = read_u32(read_usize(request));
        // the original pushes the dword at +2 of the date (the year and the low word of the leap flag): the callee reads the word
        exe::fixture_manager_find_fixtures(read_usize(G_FIXTURE_MANAGER), date[0], read_u32(d + 2), date[0], read_u32(d + 2), club_id, l, u32::MAX, (-2i32) as u32, u32::MAX);
        let ll = Llist(l);
        ll.set_cursor(ll.head());
        loop {
            let j = Fixture(exe::llist_get_next(l));
            if j.is_null() {
                break;
            }
            let today = j.day() as i32 == read_i16(G_CURRENT_DATE) as i32 && j.year() == read_u16(G_CURRENT_DATE_YEAR);
            if !today && (j.home_goals() as u8) == 0xff && read_u32(j.addr()) == read_u32(KEY_CLUB_COMP_FRIENDLY) { // cx05_20: the unplayed friendlies
                exe::fixture_manager_remove_fixture(read_usize(G_FIXTURE_MANAGER), j);
            }
        }
        let friendly_match = exe::friendly_find_friendly_match(this, d, read_usize(request));
        if friendly_match != 0 {
            exe::friendly_remove_friendly_match(this, friendly_match, 0);
        }
        exe::drop_llist(l);
        k = k.wrapping_add(1);
    }
    covered!("cx05_20 dates request cancelled");
    exe::llist_remove(Friendly(this).scheduled_slot_list(), request);
}

/// Comparer for `cancel_friendly_dates_request`: the fixtures and the friendlies leave the calendar (it cannot run
/// twice); only the original, then the plan: the request is no longer in the list.
pub(crate) unsafe extern "thiscall" fn compare_cancel_friendly_dates_request(this: usize, request: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_CANCEL_FRIENDLY_DATES_REQUEST)(this, request);
    let list = Friendly(this).scheduled_slot_list();
    if list != 0 && request != 0 {
        let mut node = read_usize(list + 2);
        let mut found = false;
        while node != 0 {
            found |= read_usize(node) == request;
            node = read_usize(node + 6);
        }
        SCOREBOARD.record(!found, || format!("cancel_friendly_dates_request({:#x}): the request is still in the list", request));
    }
}

/// The scalar deleting destructor of the friendlies competition: `Friendly::~Friendly` (0x5c22d0),
/// called through its detour, and, with bit 0 of `flags`, the object (`delete_through`). Returns the object.
/// Original: `Friendly::scalar_deleting_destructor` (0x5c22a0, friendly.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_friendly(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x5c22d0)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_friendly(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_FRIENDLY)(this, flags)
}

/// Destroys a linked list owned by the friendlies (`LLIST::~LLIST` and the operator delete) when there is one.
pub(crate) unsafe fn delete_llist_if_any(list: usize) {
    if list != 0 {
        exe::drop_llist(list);
        exe::crt_operator_delete(list);
    }
}

/// The club of the current human manager (`G_SCREEN_RECORDS_MANAGER` + 0x300 × `G_SCREEN_MANAGER_CURRENT_SLOT`, its
/// `.club_job()`), or null.
pub(crate) unsafe fn screen_manager_club() -> usize {
    let manager = Staff(read_usize(G_SCREEN_RECORDS_MANAGER.wrapping_add((read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300))));
    if manager.is_null() {
        return 0;
    }
    manager.club_job().addr()
}

pub(crate) const FRIENDLY_VTABLE: usize = 0x96ae7c;

/// The size of a friendly dates request (`friendly::SCHEDULED_SLOT_LIST` items): the club, a dword, the count, ten
/// date slots of 0x19 bytes from +9 and the open flag at +0x103.
pub(crate) const FRIENDLY_DATES_REQUEST_SIZE: u32 = 0x107;

/// Constructs one friendly tournament slot: the start date (`tournament_slot::START_DATE`) constructed
/// (`exe::date_date_54a110`). Returns the slot. Called by the C runtime's vector constructor over the 127 slots of the
/// friendlies.
/// Original: `friendly_tournament_slot_construct` (0x5c22c0, friendly.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn friendly_tournament_slot_construct(this: usize) -> usize {
    exe::date_date_54a110(this + tournament_slot::START_DATE); // cx05_17: the slot's start date
    this
}

/// Comparer for `friendly_tournament_slot_construct`: side by side on the slot's date (the Date constructor only writes
/// it).
pub(crate) unsafe extern "thiscall" fn compare_friendly_tournament_slot_construct(this: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_FRIENDLY_TOURNAMENT_SLOT_CONSTRUCT);
    let (r, c, same, mo, mr) = crate::comparison::side_by_side_light(&[(this, 0x10)], || o(this), || friendly_tournament_slot_construct(this));
    SCOREBOARD.record(same && r == c, || format!("friendly_tournament_slot_construct({:#x}) original={:x?} rust={:x?}", this, mo, mr));
    r
}

/// Queues a friendly tournament on the pending list and sends its invitations.
///
/// Without the pending list (`friendly::PENDING_TOURNAMENT_LIST`) a new one (`alloc_empty_list`; out of memory: the box
/// at line 0x944 and nothing more). The tournament pointer is taken off the list (`exe::llist_remove` with a pointer to
/// it) and added at its end (`exe::llist_add_tail`, 4 bytes). Then each invited club of places 1 to
/// `tournament_slot::TEAM_COUNT` − 1 (place 0 is the host) still pending (`tournament_slot::INVITE_PENDING` 1) and run
/// by a human manager (`club_has_human_manager`) gets the pending mark 2 and the invitation news (`exe::new_newsitem`
/// type 9; slots 0 the host's id, 1 the club's id, 2 the slot index (`tournament_slot::SLOT_INDEX`, signed), 3 the
/// pending mark, 5 the start day (signed), 6 the start year; `exe::news_send_to_club_manager` to the club).
/// Original: `Friendly::send_tournament_invitations` (0x5c5310, friendly.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn send_tournament_invitations(this: usize, tournament: usize) {
    let friendly = Friendly(this);
    if friendly.pending_tournament_list().is_null() {
        let list = alloc_empty_list();
        write_usize(this + friendly::PENDING_TOURNAMENT_LIST, list);
        if list == 0 {
            return show_error_at(0x9cd0a0, 0x944);
        }
    }
    let pointer = tournament;
    exe::llist_remove(friendly.pending_tournament_list(), (&pointer) as *const usize as usize);
    exe::llist_add_tail(friendly.pending_tournament_list(), (&pointer) as *const usize as usize, 4);
    let mut k = 1i8;
    while (k as i16) < read_i16(tournament + tournament_slot::TEAM_COUNT) {
        let place = k as usize;
        let club = read_usize(tournament + tournament_slot::INVITED_CLUBS + place * 4);
        if club != 0 && read_u8(tournament + tournament_slot::INVITE_PENDING + place) == 1 && club_has_human_manager(club) {
            covered!("cx05_21 tournament invitation sent");
            write_u8(tournament + tournament_slot::INVITE_PENDING + place, 2); // cx05_21: the invitation is out
            let mut news = [0u32; 0x38];
            let n = news.as_mut_ptr() as usize;
            exe::new_newsitem(n, 9, 0);
            exe::newsitem_set_slot(n, 0, read_u32(read_usize(tournament + tournament_slot::HOST)));
            exe::newsitem_set_slot(n, 1, read_u32(club));
            exe::newsitem_set_slot(n, 2, read_i8(tournament + tournament_slot::SLOT_INDEX) as i32 as u32);
            exe::newsitem_set_slot(n, 3, read_i8(tournament + tournament_slot::INVITE_PENDING + place) as i32 as u32);
            exe::newsitem_set_slot(n, 5, read_i16(tournament + tournament_slot::START_DATE) as i32 as u32);
            exe::newsitem_set_slot(n, 6, read_u16(tournament + tournament_slot::START_DATE + 2) as u32);
            exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
        }
        k = k.wrapping_add(1);
    }
}

/// Comparer for `send_tournament_invitations`: the list moves and the news go out (they cannot run twice); only the
/// original, then the plan: the tournament is on the pending list and no human-run invitee is left with mark 1.
pub(crate) unsafe extern "thiscall" fn compare_send_tournament_invitations(this: usize, tournament: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_SEND_TOURNAMENT_INVITATIONS)(this, tournament);
    let list = Friendly(this).pending_tournament_list();
    let queued = list_item_ids(list.addr()).contains(&(tournament as u32));
    let n = read_i16(tournament + tournament_slot::TEAM_COUNT).clamp(0, 5) as usize;
    let left = (1..n).any(|k| {
        let club = read_usize(tournament + tournament_slot::INVITED_CLUBS + k * 4);
        club != 0 && read_u8(tournament + tournament_slot::INVITE_PENDING + k) == 1 && club_has_human_manager(club)
    });
    SCOREBOARD.record(queued && !left, || format!("send_tournament_invitations({:#x}): queued {}, human invitee left pending {}", tournament, queued, left));
}

/// Picks the replacement for place `place` of `tournament` (its invited clubs) after a refusal.
///
/// With a national team as host (`exe::database_is_national_team`): among the nations of the host nation's region
/// (`nation::CONTINENT` of the host's `club::NATION`) whose reputation (`nation::REPUTATION`) is not above the host's
/// band (its reputation / 500 + 1), each one's score is a random 0 to 4 (`exe::utils_random`(5)) plus its reputation
/// − 2 (bytes); the best score so far takes the place (its national team, `exe::database_get_national_team`), and the
/// search ends once the best score is above the host's band − 4. With a club as host: among the clubs of the host's
/// nation, each one's score is a random 0 to 4 plus its own band (its reputation / 500) − 2; a score not above the
/// host's band and above the best so far takes the place, the best becoming the club's band (not the score), with the
/// same early end. With a candidate, it goes into `tournament_slot::INVITED_CLUBS`[place]; otherwise nothing changes.
/// Original: `Friendly::pick_replacement_invitee` (0x5c6350, friendly.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn pick_replacement_invitee(_this: usize, tournament: usize, place: u32) {
    let host = Club(read_usize(tournament + tournament_slot::HOST));
    let host_band = (reputation_band(host.reputation()) + 1) as i8;
    let (mut best, mut best_band) = (0usize, 0i8);
    if exe::database_is_national_team(host) != 0 {
        let region = host.nation().continent();
        let mut i = 0i16;
        while (i as i32) < read_i32(G_NATION_COUNT) {
            let nation = Nation(read_usize(G_NATION_TABLE) + i as isize as usize * nation::SIZE);
            if nation.continent() == region && nation.reputation() <= host_band as i16 {
                let score = (exe::utils_random(5) as u8).wrapping_add((nation.reputation() as u8).wrapping_sub(2)) as i8; // cx05_21: the nation's draw
                if score > best_band {
                    best = exe::database_get_national_team(nation);
                    best_band = score;
                }
                if best_band as i32 > host_band as i32 - 4 {
                    break;
                }
            }
            i = i.wrapping_add(1);
        }
    } else {
        let nation = host.nation().addr();
        let mut i = 0i16;
        while (i as i32) < read_i32(G_CLUB_COUNT) {
            let club = club_at(i as isize);
            if club.nation().addr() == nation {
                let band = reputation_band(club.reputation()) as u8;
                let score = (exe::utils_random(5) as u8).wrapping_add(band.wrapping_sub(2)) as i8;
                if score <= host_band {
                    if score > best_band {
                        best = club.addr();
                        best_band = band as i8; // cx05_21: the club's band, not its score
                    }
                    if best_band as i32 > host_band as i32 - 4 {
                        break;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
    if best != 0 {
        covered!("cx05_21 replacement invitee");
        write_usize(tournament + tournament_slot::INVITED_CLUBS + (place as u8 as i8 as isize as usize) * 4, best);
    }
}

/// Comparer for `pick_replacement_invitee`: it draws at random, so only the original runs; then the plan: the place
/// holds a club or national team that is not the host.
pub(crate) unsafe extern "thiscall" fn compare_pick_replacement_invitee(this: usize, tournament: usize, place: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_PICK_REPLACEMENT_INVITEE)(this, tournament, place);
    let picked = read_usize(tournament + tournament_slot::INVITED_CLUBS + (place as u8 as i8 as isize as usize) * 4);
    SCOREBOARD.record(picked != read_usize(tournament + tournament_slot::HOST) || picked == 0, || format!("pick_replacement_invitee({:#x}, {}): the host invited itself", tournament, place as u8));
}

/// Builds the friendlies competition, for a new game or from Friendly.tmp.
///
/// - The Comp base (`exe::new_comp`), `preseason_base_date_addr()` an empty date (`exe::date_date_54a110`), the 127
/// tournament slots (`friendly::TOURNAMENT_SLOTS`, 0x69 bytes each; `exe::crt_vector_constructor_iterator` with the
/// slot constructor 0x5c22c0 and the empty destructor 0x5a53c0), the Friendly vtable (0x96ae7c) and
/// `league::STAGE_INDEX` 0xff (the main competition).
/// - The CD check (`find_game_cd`, the no-CD patch read at 0x5c2026 and 0x5c2068).
/// - `league::COMPETITION` = the friendlies record (`KEY_CLUB_COMP_FRIENDLY` in `G_CLUB_COMP_TABLE`, 0x6b bytes each);
/// `first_tournament_comp_id()` = `G_CLUB_COMP_COUNT` − 127.
/// - `friendly::PRESEASON_PLAN_DAY_A` = the day of 24 June 1998 and `friendly::PRESEASON_PLAN_DAY_B` the day of 3
/// January 1998 (`exe::date_date_549f70`, months from 0).
/// - The friendly, scheduled slot, pending tournament and request reply lists, the planned friendlies, their count and
/// capacity 0 (`planned_next_index()` is not touched).
/// - The international date table (`build_international_date_table`), the sorted nation list (`build_nation_list`) and
/// the banned nation pairs (`init_banned_nation_pairs`).
/// - `friendly::NATION_LISTS` = malloc of 4 × `G_NATION_COUNT`; none: the "Error" box (friendly.cpp line 0x69) and stop.
/// - When `Friendly::load_from_temp_file` (with 1) reads the temporary file, nothing else. Otherwise each tournament
/// slot is emptied (owner 0, its index at +0x64, created competition +0x65 0) and each nation gets a new empty list
/// (`exe::crt_operator_new` of 0xe bytes, `exe::new_llist`; 0 when the allocation fails).
///
/// Returns this.
/// Original: `Friendly::Friendly` (0x5c1f80, friendly.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn new_friendly(this: usize) -> usize {
    let this = League(this);
    let fr = Friendly(this.addr());
    exe::new_comp(this);
    exe::date_date_54a110(fr.preseason_base_date_addr());
    exe::crt_vector_constructor_iterator(this.addr() + friendly::TOURNAMENT_SLOTS, 0x69, 0x7f, 0x5c22c0usize, 0x5a53c0usize); // the slot constructor, the empty destructor
    write_usize(this.addr(), 0x96ae7c); // the Friendly vtable
    this.set_stage_index(0xff);
    find_game_cd(0x5c2026, 0x5c2068);
    write_usize(this.addr() + league::COMPETITION, read_usize(G_CLUB_COMP_TABLE) + read_usize(KEY_CLUB_COMP_FRIENDLY) * 0x6b);
    fr.set_first_tournament_comp_id(read_i32(G_CLUB_COMP_COUNT).wrapping_sub(0x7f) as i16);
    let (mut june, mut january) = ([0u16; 4], [0u16; 4]);
    exe::date_date_549f70(&mut june, 0x18, 5, 0x7ce, u32::MAX); // sbI_2: 24 June 1998
    exe::date_date_549f70(&mut january, 3, 0, 0x7ce, u32::MAX); // 3 January 1998
    write_u16(this.addr() + friendly::PRESEASON_PLAN_DAY_A, june[0]);
    write_u16(this.addr() + friendly::PRESEASON_PLAN_DAY_B, january[0]);
    for field in [friendly::FRIENDLY_MATCH_LIST, friendly::SCHEDULED_SLOT_LIST, friendly::PENDING_TOURNAMENT_LIST,
                  friendly::REQUEST_REPLY_LIST, friendly::PLANNED_FRIENDLIES, friendly::PLANNED_COUNT, friendly::PLANNED_CAPACITY] {
        write_u32(this.addr() + field, 0);
    }
    build_international_date_table(this.addr());
    build_nation_list(this.addr());
    init_banned_nation_pairs(this.addr());
    let lists = exe::crt_malloc(read_u32(G_NATION_COUNT).wrapping_mul(4));
    write_usize(this.addr() + friendly::NATION_LISTS, lists);
    if lists == 0 {
        show_error_box(0x9cd0a0, 0x69); // friendly.cpp
        return this.addr();
    }
    let load: unsafe extern "thiscall" fn(usize, u32) -> u32 = core::mem::transmute(FN_FRIENDLY_LOAD_FROM_TEMP_FILE_SBI);
    if load(this.addr(), 1) != 0 {
        covered!("sbI_2 friendlies from the temporary file");
        return this.addr();
    }
    covered!("sbI_2 new friendlies");
    for k in 0..0x7f {
        let slot = this.addr() + friendly::TOURNAMENT_SLOTS + k * 0x69;
        write_u32(slot, 0); // +0: the owner
        write_u8(slot + tournament_slot::SLOT_INDEX, k as u8); // +0x64: the slot index
        write_u32(slot + tournament_slot::COMPETITION, 0); // +0x65: the created competition
    }
    let mut k = 0usize;
    while (k as i32) < read_i32(G_NATION_COUNT) {
        let mut list = exe::crt_operator_new(0xe);
        if list != 0 {
            list = exe::new_llist(list);
        }
        write_usize(read_usize(this.addr() + friendly::NATION_LISTS) + 4 * k, list);
        k += 1;
    }
    this.addr()
}

/// Comparer for `new_friendly`: only the original runs (it builds the Comp base and the lists, which cannot be built
/// twice). It checks what the constructor sets whatever the path: the vtable, the competition record, the first
/// tournament id, both planning days and the per-nation list array.
pub(crate) unsafe extern "thiscall" fn compare_new_friendly(this: usize) -> usize {
    let this = League(this);
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_NEW_FRIENDLY)(this.addr());
    let fr = Friendly(this.addr());
    let (mut june, mut january) = ([0u16; 4], [0u16; 4]);
    exe::date_date_549f70(&mut june, 0x18, 5, 0x7ce, u32::MAX);
    exe::date_date_549f70(&mut january, 3, 0, 0x7ce, u32::MAX);
    let competition = read_usize(G_CLUB_COMP_TABLE) + read_usize(KEY_CLUB_COMP_FRIENDLY) * 0x6b;
    SCOREBOARD.record(r == this.addr() && read_usize(this.addr()) == 0x96ae7c && this.competition().addr() == competition
        && fr.first_tournament_comp_id() == read_i32(G_CLUB_COMP_COUNT).wrapping_sub(0x7f) as i16
        && read_u16(this.addr() + friendly::PRESEASON_PLAN_DAY_A) == june[0] && read_u16(this.addr() + friendly::PRESEASON_PLAN_DAY_B) == january[0]
        && read_usize(this.addr() + friendly::NATION_LISTS) != 0,
        || format!("new_friendly: vtable {:#x}, competition {:#x} (plan {:#x}), first tournament {}, days {}/{} (plan {}/{}), nation lists {:#x}",
            read_usize(this.addr()), this.competition().addr(), competition, fr.first_tournament_comp_id(),
            read_u16(this.addr() + friendly::PRESEASON_PLAN_DAY_A), read_u16(this.addr() + friendly::PRESEASON_PLAN_DAY_B), june[0], january[0],
            read_usize(this.addr() + friendly::NATION_LISTS)));
    r
}

/// A club's reputation band for the friendly tournaments: the reputation (`club::REPUTATION`, signed) / 500.
pub(crate) fn reputation_band(reputation: i16) -> i32 {
    reputation as i32 / 500
}

pub(crate) const FN_FRIENDLY_LOAD_FROM_TEMP_FILE_SBI: usize = 0x5c8a00; // Friendly::load_from_temp_file thiscall(this, unused) ret 4 -> 1/0

/// Rule: saving a game writes the friendlies: the pre-season base date and the first tournament id, the AI friendly
/// plan, the 127 tournament slots (and each tournament's competition), the arranged friendlies, the pending
/// tournaments, the requests awaiting a reply, the scheduled slots, the last day of the international friendlies and,
/// per nation, its list of international friendlies; the clubs and nations go as their ids.
///
/// `Friendly::save_to_temp_file(unused)`: CM3_TEMP\Friendly.tmp (`open_temp_file_for_write`; none: the friendly.cpp box
/// of line 0x135b and nothing else). With fwrite (`exe::crt_fwrite`, cdecl): `friendly::PRESEASON_BASE_DATE` (8),
/// `friendly::FIRST_TOURNAMENT_COMP_ID` (2), `friendly::PLANNED_NEXT_INDEX`, `PLANNED_COUNT` and `PLANNED_CAPACITY` (4
/// each) and, with a count and the array, the plan (`friendly::PLANNED_FRIENDLIES`, 0x14 bytes each);
/// `save_tournament_slots`; the lists by `save_counted_list`: the friendlies (`friendly::FRIENDLY_MATCH_LIST`, 0x19
/// bytes each with its three clubs as ids; boxes 0x13b6 and 0x13ee), the pending tournaments (the slot's
/// `tournament_slot::SLOT_INDEX` byte; 0x1401 and 0x141c), the requests awaiting a reply (the record's date, 8 bytes,
/// then its requesting club as an id; 0x142f and 0x1457) and the scheduled slots (`SCHEDULED_NODE_SIZE` bytes as
/// `scheduled_node_ids`; 0x146a and 0x14c6), each record's ids turned back after it is written; then
/// `friendly::INTL_LAST_DAY_DONE` (2; box 0x14d2) and, for each of the `G_NATION_COUNT` nation lists
/// (`friendly::NATION_LISTS`), its count word (box 0x14de) and its items, 4 bytes each (box 0x14ea). The file closed
/// (`exe::crt_fclose`). A box closes the file and stops (the ids of the records already turned back stay right).
/// Original: `Friendly::save_to_temp_file` (0x5c9650, friendly.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn friendly_save_to_temp_file(this: usize, _unused: u32) {
    let this = Friendly(this);
    let a = this.addr();
    let f = open_temp_file_for_write(FRIENDLY_TEMP_FILE);
    if f == 0 {
        return show_error_at(FRIENDLY_SOURCE, 0x135b);
    }
    exe::crt_fwrite(a + friendly::PRESEASON_BASE_DATE, 8, 1, f);
    exe::crt_fwrite(a + friendly::FIRST_TOURNAMENT_COMP_ID, 2, 1, f);
    for field in [friendly::PLANNED_NEXT_INDEX, friendly::PLANNED_COUNT, friendly::PLANNED_CAPACITY] {
        exe::crt_fwrite(a + field, 4, 1, f);
    }
    if this.planned_count() != 0 && this.planned_friendlies() != 0 {
        exe::crt_fwrite(this.planned_friendlies(), 0x14, this.planned_count() as u32, f);
    }
    save_tournament_slots(this, f);
    let friendlies = save_counted_list(f, this.friendly_match_list().addr(), (0x13b6, 0x13ee), |m| {
        friendly_match_clubs(m, club_to_id);
        exe::crt_fwrite(m, 0x19, 1, f);
        friendly_match_clubs(m, id_to_club);
    });
    if !friendlies
        || !save_counted_list(f, this.pending_tournament_list().addr(), (0x1401, 0x141c), |item| {
            exe::crt_fwrite(read_usize(item) + tournament_slot::SLOT_INDEX, 1, 1, f);
        })
        || !save_counted_list(f, this.request_reply_list(), (0x142f, 0x1457), |item| {
            let m = read_usize(item);
            club_to_id(m + friendly_match::REQUESTING_CLUB);
            exe::crt_fwrite(m + friendly_match::DATE, 8, 1, f);
            exe::crt_fwrite(m + friendly_match::REQUESTING_CLUB, 4, 1, f);
            id_to_club(m + friendly_match::REQUESTING_CLUB);
        })
        || !save_counted_list(f, this.scheduled_slot_list(), (0x146a, 0x14c6), |node| {
            scheduled_node_ids(node, true);
            exe::crt_fwrite(node, SCHEDULED_NODE_SIZE, 1, f);
            scheduled_node_ids(node, false);
        })
    {
        return;
    }
    if exe::crt_fwrite(a + friendly::INTL_LAST_DAY_DONE, 2, 1, f) != 1 {
        friendly_save_failed(f, 0x14d2);
        return;
    }
    for i in 0..read_i32(G_NATION_COUNT).max(0) as usize {
        let list = read_usize(this.nation_lists() + 4 * i);
        let mut count = read_u16(list + llist::COUNT);
        if exe::crt_fwrite(&mut count as *mut u16 as usize, 2, 1, f) != 1 {
            friendly_save_failed(f, 0x14de);
            return;
        }
        let mut failed = false;
        Llist(list).set_cursor(Llist(list).head());
        loop {
            let item = exe::llist_get_next(list);
            if item == 0 {
                break;
            }
            if exe::crt_fwrite(item, 4, 1, f) != 1 {
                failed = true;
                break;
            }
        }
        if failed {
            friendly_save_failed(f, 0x14ea);
            return;
        }
    }
    covered!("sbH_4 friendlies saved");
    exe::crt_fclose(f);
}

/// Comparer for `friendly_save_to_temp_file`: only the original (it writes CM3_TEMP\Friendly.tmp, which cannot be
/// written twice); the copy is proven by the save proof.
pub(crate) unsafe extern "thiscall" fn compare_friendly_save_to_temp_file(this: usize, unused: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_FRIENDLY_SAVE_TO_TEMP_FILE)(this, unused)
}

/// Rule: loading a saved game reads the friendlies back in the order they were saved, rebuilds each tournament's
/// competition and the lists, turning the ids back into clubs and nations.
///
/// `Friendly::load_from_temp_file(unused)` -> 1, or 0: CM3_TEMP\Friendly.tmp (`temp_file_open_for_read`; none: 0, no
/// box). With fread (`exe::crt_fread`, cdecl): `friendly::PRESEASON_BASE_DATE` (8), `FIRST_TOURNAMENT_COMP_ID` (2),
/// `PLANNED_NEXT_INDEX`, `PLANNED_COUNT`, `PLANNED_CAPACITY` (4 each, unchecked); with a capacity above 0, the plan
/// array (`exe::crt_malloc`(capacity × 0x14); none: the friendly.cpp box of line 0x121a and 0) and `PLANNED_COUNT`
/// entries of 0x14 bytes into it; the slots (0x7f of 0x69 bytes, `load_tournament_slots`); the lists by
/// `load_counted_list`: the friendlies (0x19 bytes each, the three clubs from their ids, LLIST::add_tail
/// `exe::llist_add_tail`; box 0x1257), the pending tournaments (a slot index byte: the slot if in use, else none, as a
/// 4-byte item; box 0x1287), the requests awaiting a reply (a date and a club id: the friendly match found by
/// Friendly::find_friendly_match `exe::friendly_find_friendly_match`(date, club), as a 4-byte item; box 0x12ad) and the
/// scheduled slots (`SCHEDULED_NODE_SIZE` bytes, `scheduled_node_ids` back; box 0x12db); `friendly::INTL_LAST_DAY_DONE`
/// (2; box 0x131b); for each of the `G_NATION_COUNT` nations a new list into `friendly::NATION_LISTS` (the old ones are
/// not freed), its count word (box 0x1329) and its 4-byte items (box 0x1334). The file closed (`exe::crt_fclose`) and 1.
/// Defects of the original: after the boxes of lines 0x121a, 0x1257, 0x1287, 0x12ad and 0x12db the file stays open (the
/// handle leaks; the last three boxes close it); the record reads inside the lists are not checked.
/// The original builds the 10 slots of its local scheduled node with a constructor (0x645800) and an empty destructor
/// (0x5a53c0); every byte of the node is read from the file before use, so the copy uses a plain buffer.
/// Original: `Friendly::load_from_temp_file` (0x5c8a00, friendly.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn friendly_load_from_temp_file(this: usize, _unused: u32) -> u32 {
    let this = Friendly(this);
    let a = this.addr();
    let f = temp_file_open_for_read(FRIENDLY_TEMP_FILE);
    if f == 0 {
        covered!("sbH_4 friendlies without the file");
        return 0;
    }
    read_items(a + friendly::PRESEASON_BASE_DATE, 8, 1, f);
    read_items(a + friendly::FIRST_TOURNAMENT_COMP_ID, 2, 1, f);
    for field in [friendly::PLANNED_NEXT_INDEX, friendly::PLANNED_COUNT, friendly::PLANNED_CAPACITY] {
        read_items(a + field, 4, 1, f);
    }
    let capacity = this.planned_capacity() as i32;
    if capacity > 0 {
        let plan = exe::crt_malloc((capacity as u32).wrapping_mul(0x14));
        this.set_planned_friendlies(plan);
        if plan == 0 {
            show_error_at(FRIENDLY_SOURCE, 0x121a);
            return 0;
        }
        read_items(plan, 0x14, this.planned_count() as u32, f);
    }
    read_items(a + friendly::TOURNAMENT_SLOTS, 0x69, 0x7f, f);
    load_tournament_slots(this);
    let mut m = [0u8; 0x19];
    let mut node = [0u8; SCHEDULED_NODE_SIZE as usize];
    let ok = load_counted_list(f, a + friendly::FRIENDLY_MATCH_LIST, 0x1257, |list| {
        read_items(m.as_mut_ptr() as usize, 0x19, 1, f);
        friendly_match_clubs(m.as_mut_ptr() as usize, id_to_club);
        exe::llist_add_tail(list, m.as_mut_ptr() as usize, 0x19);
    }) && load_counted_list(f, a + friendly::PENDING_TOURNAMENT_LIST, 0x1287, |list| {
        let mut index = 0i8;
        read_items(&mut index as *mut i8 as usize, 1, 1, f);
        let slot = a + friendly::TOURNAMENT_SLOTS + (index as isize as usize).wrapping_mul(0x69);
        let mut item = if read_usize(slot + tournament_slot::HOST) != 0 { slot } else { 0 };
        exe::llist_add_tail(list, &mut item as *mut usize as usize, 4);
    }) && load_counted_list(f, a + friendly::REQUEST_REPLY_LIST, 0x12ad, |list| {
        let (mut date, mut club) = ([0u8; 8], 0usize);
        read_items(date.as_mut_ptr() as usize, 8, 1, f);
        read_items(&mut club as *mut usize as usize, 4, 1, f);
        id_to_club(&mut club as *mut usize as usize);
        let mut item = exe::friendly_find_friendly_match(a, date.as_mut_ptr() as usize, club);
        exe::llist_add_tail(list, &mut item as *mut usize as usize, 4);
    }) && load_counted_list(f, a + friendly::SCHEDULED_SLOT_LIST, 0x12db, |list| {
        read_items(node.as_mut_ptr() as usize, SCHEDULED_NODE_SIZE, 1, f);
        scheduled_node_ids(node.as_mut_ptr() as usize, false);
        exe::llist_add_tail(list, node.as_mut_ptr() as usize, SCHEDULED_NODE_SIZE);
    });
    if !ok {
        return 0;
    }
    let failed = |line: u32| -> u32 {
        show_error_at(FRIENDLY_SOURCE, line);
        exe::crt_fclose(f);
        0
    };
    if !read_items(a + friendly::INTL_LAST_DAY_DONE, 2, 1, f) {
        return failed(0x131b);
    }
    for i in 0..read_i32(G_NATION_COUNT).max(0) as usize {
        write_usize(this.nation_lists() + 4 * i, alloc_list());
        let mut count = 0i16;
        if !read_items(&mut count as *mut i16 as usize, 2, 1, f) {
            return failed(0x1329);
        }
        for _ in 0..count.max(0) {
            let mut item = 0u32;
            if !read_items(&mut item as *mut u32 as usize, 4, 1, f) {
                return failed(0x1334);
            }
            exe::llist_add_tail(read_usize(this.nation_lists() + 4 * i), &mut item as *mut u32 as usize, 4);
        }
    }
    covered!("sbH_4 friendlies loaded");
    exe::crt_fclose(f);
    1
}

/// Comparer for `friendly_load_from_temp_file`: only the original (it frees and builds the lists and the tournaments'
/// competitions); the copy is proven by the load proof of the save.
pub(crate) unsafe extern "thiscall" fn compare_friendly_load_from_temp_file(this: usize, unused: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_FRIENDLY_LOAD_FROM_TEMP_FILE)(this, unused)
}

/// A club pointer as the club id for the file (−1 for none), in place.
pub(crate) unsafe fn club_to_id(at: usize) {
    let club = read_usize(at);
    write_u32(at, if club != 0 { read_u32(club) } else { u32::MAX });
}

/// Back from the file: id −1 → none, otherwise the club of the id (`club_at`), in place.
pub(crate) unsafe fn id_to_club(at: usize) {
    let id = read_i32(at);
    write_usize(at, if id == -1 { 0 } else { club_at(id as isize).addr() });
}

/// The error box of line `line` and the file closed (`exe::crt_fclose`); false.
pub(crate) unsafe fn friendly_save_failed(f: usize, line: u32) -> bool {
    show_error_at(FRIENDLY_SOURCE, line);
    exe::crt_fclose(f);
    false
}

/// One of the friendlies' lists with its count first: the count's place (`exe::crt_ftell`) and a 0 written there
/// (short: the box of line `lines.0`); with the list, its items (`write_item`, counted) and the count written over it
/// (`exe::crt_fseek`(place, 0); short: the box of line `lines.1`); then on to the end (`exe::crt_fseek`(0, 2)). False
/// after a box (the file closed).
pub(crate) unsafe fn save_counted_list(f: usize, list: usize, lines: (u32, u32), mut write_item: impl FnMut(usize)) -> bool {
    let place = exe::crt_ftell(f);
    let mut count = 0u32;
    if exe::crt_fwrite(&mut count as *mut u32 as usize, 4, 1, f) != 1 {
        return friendly_save_failed(f, lines.0);
    }
    if list != 0 {
        for_each_list_item(list, |item| {
            count += 1;
            write_item(item);
        });
        exe::crt_fseek(f, place, 0);
        if exe::crt_fwrite(&mut count as *mut u32 as usize, 4, 1, f) != 1 {
            return friendly_save_failed(f, lines.1);
        }
    }
    exe::crt_fseek(f, 0, 2);
    true
}

/// The 127 tournament slots (`friendly::TOURNAMENT_SLOTS`) written at once with their clubs as ids: a slot in use
/// (`tournament_slot::HOST`) gets its host and its four invited clubs (`tournament_slot::INVITED_CLUBS`) as ids, a free
/// one host −1 (its invited clubs as they are); after the write the clubs back and each slot's competition
/// (`tournament_slot::COMPETITION`) saved by its virtual `comp_vtable::SAVE_TO_TEMP_FILE`(1).
pub(crate) unsafe fn save_tournament_slots(this: Friendly, f: usize) {
    let slots = || (0..0x7f).map(|i| this.addr() + friendly::TOURNAMENT_SLOTS + i * 0x69);
    for slot in slots() {
        let in_use = read_usize(slot + tournament_slot::HOST) != 0;
        club_to_id(slot + tournament_slot::HOST);
        if in_use {
            for j in 0..4 {
                club_to_id(slot + tournament_slot::INVITED_CLUBS + 4 * j);
            }
        }
    }
    exe::crt_fwrite(this.addr() + friendly::TOURNAMENT_SLOTS, 0x69, 0x7f, f);
    for slot in slots() {
        id_to_club(slot + tournament_slot::HOST);
        if read_usize(slot + tournament_slot::HOST) == 0 {
            continue;
        }
        for j in 0..4 {
            id_to_club(slot + tournament_slot::INVITED_CLUBS + 4 * j);
        }
        let comp = read_usize(slot + tournament_slot::COMPETITION);
        if comp != 0 {
            let save: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(read_usize(read_usize(comp) + comp_vtable::SAVE_TO_TEMP_FILE));
            save(comp, 1);
        }
    }
}

/// The three clubs of a friendly match record (`friendly_match::REQUESTING_CLUB`, `HOME_CLUB`, `AWAY_CLUB`) as ids, or
/// back.
pub(crate) unsafe fn friendly_match_clubs(m: usize, convert: unsafe fn(usize)) {
    for field in [friendly_match::REQUESTING_CLUB, friendly_match::HOME_CLUB, friendly_match::AWAY_CLUB] {
        convert(m + field);
    }
}

/// A node of the scheduled slot list as ids (`to_ids`) or back: the club +0, the nation +4 (its id at +0; back,
/// [`G_NATION_TABLE`] + `nation::SIZE` × id; −1 none) and the three clubs of each slot (the count a signed byte at +8).
pub(crate) unsafe fn scheduled_node_ids(node: usize, to_ids: bool) {
    let nation = node + SCHEDULED_SLOTS_NATION;
    if to_ids {
        club_to_id(node);
        let p = read_usize(nation);
        write_u32(nation, if p != 0 { read_u32(p) } else { u32::MAX });
    } else {
        id_to_club(node);
        let id = read_i32(nation);
        write_usize(nation, if id == -1 { 0 } else { read_usize(G_NATION_TABLE).wrapping_add((id as usize).wrapping_mul(nation::SIZE)) });
    }
    let mut c: i8 = 0;
    while c < read_i8(node + SCHEDULED_SLOT_COUNT) {
        let slot = node + SCHEDULED_SLOTS + (c as isize as usize).wrapping_mul(SCHEDULED_SLOT_SIZE);
        friendly_match_clubs(slot, if to_ids { club_to_id } else { id_to_club });
        c += 1;
    }
}

/// Reads `count` items of `size` bytes into `at` (`exe::crt_fread`, cdecl); true when all `count` came.
pub(crate) unsafe fn read_items(at: usize, size: u32, count: u32, f: usize) -> bool {
    exe::crt_fread(at, size, count, f) == count
}

/// The tournament slots back from the file: each host and, for a slot in use, its four invited clubs from their ids;
/// a slot whose saved competition pointer is not null gets its competition rebuilt from the competition record of its
/// id ([`G_CLUB_COMP_TABLE`] + 0x6b × (`friendly::FIRST_TOURNAMENT_COMP_ID` + slot)): kind 2 a MiniLeague, kind 1 a
/// MiniCup (`exe::crt_operator_new`; none: 0); any other kind keeps the stale pointer (a defect of the original).
pub(crate) unsafe fn load_tournament_slots(this: Friendly) {
    for i in 0..0x7f {
        let slot = this.addr() + friendly::TOURNAMENT_SLOTS + i * 0x69;
        id_to_club(slot + tournament_slot::HOST);
        if read_usize(slot + tournament_slot::HOST) == 0 {
            continue;
        }
        for j in 0..4 {
            id_to_club(slot + tournament_slot::INVITED_CLUBS + 4 * j);
        }
        if read_usize(slot + tournament_slot::COMPETITION) == 0 {
            continue;
        }
        let (size, build) = match read_u8(slot + tournament_slot::KIND) {
            2 => (0xf6, FN_MINI_LEAGUE_FROM_RECORD),
            1 => (0xbc, FN_MINI_CUP_FROM_RECORD),
            _ => continue,
        };
        let id = (this.first_tournament_comp_id() as i32).wrapping_add(i as i32);
        let record = read_usize(G_CLUB_COMP_TABLE).wrapping_add((id as usize).wrapping_mul(0x6b));
        let p = exe::crt_operator_new(size);
        let comp = if p != 0 {
            let construct: unsafe extern "thiscall" fn(usize, usize) -> usize = core::mem::transmute(build);
            construct(p, record)
        } else {
            0
        };
        write_usize(slot + tournament_slot::COMPETITION, comp);
    }
}

/// One of the friendlies' lists from the file: its count (4 bytes; short: the box of line `line` and false), the old
/// list freed (`free_friendly_list`) and, with a count, a new one (`alloc_list`) given `read_item` that many times.
pub(crate) unsafe fn load_counted_list(f: usize, at: usize, line: u32, mut read_item: impl FnMut(usize)) -> bool {
    let mut count = 0i32;
    if !read_items(&mut count as *mut i32 as usize, 4, 1, f) {
        show_error_at(FRIENDLY_SOURCE, line);
        return false;
    }
    free_friendly_list(at);
    if count != 0 {
        write_usize(at, alloc_list());
        for _ in 0..count.max(0) {
            read_item(read_usize(at));
        }
    }
    true
}

/// The items of an LLIST in order, its cursor rewound (`exe::llist_get_next`, one at a time as the original).
pub(crate) unsafe fn for_each_list_item(list: usize, mut each: impl FnMut(usize)) {
    Llist(list).set_cursor(Llist(list).head());
    loop {
        let item = exe::llist_get_next(list);
        if item == 0 {
            return;
        }
        each(item);
    }
}

/// Frees one of the friendlies' lists (LLIST::~LLIST `exe::drop_llist` and `exe::crt_operator_delete`) and clears its
/// place.
pub(crate) unsafe fn free_friendly_list(at: usize) {
    let list = read_usize(at);
    if list != 0 {
        exe::drop_llist(list);
        exe::crt_operator_delete(list);
        write_usize(at, 0);
    }
}

/// friendly.cpp, for the error boxes.
pub(crate) const FRIENDLY_SOURCE: usize = 0x9cd0a0;

/// "Friendly.tmp", the friendlies' file in CM3_TEMP.
pub(crate) const FRIENDLY_TEMP_FILE: usize = 0x9cd0f4;

/// The nation of a node of the scheduled slot list (`friendly::SCHEDULED_SLOT_LIST`), a pointer at +4.
pub(crate) const SCHEDULED_SLOTS_NATION: usize = 0x4;

/// The size of a node of the scheduled slot list (`friendly::SCHEDULED_SLOT_LIST`): the club +0, a nation +4, the slot
/// count +8 and ten slots of 0x19 bytes from +9.
pub(crate) const SCHEDULED_NODE_SIZE: u32 = 0x107;

/// The constructors that rebuild a friendly tournament's competition from its competition record on loading: a
/// MiniLeague (operator new 0xf6) and a MiniCup (0xbc), thiscall(record), ret 4 [inference: the load constructors, one
/// argument, next to the ones of Friendly::process_tournament_replies].
pub(crate) const FN_MINI_LEAGUE_FROM_RECORD: usize = 0x766800;

pub(crate) const FN_MINI_CUP_FROM_RECORD: usize = 0x765e30;

/// Rule: an AI preseason tournament for a group of clubs: it starts on the last day of the clubs' common friendly
/// window that still leaves room for the tournament (a friendly cup takes 2 days, a friendly league 3), moved back to a
/// Saturday [inference: weekday 5] when the window is wider than a week; no room: no tournament. The host is the first
/// club; the tournament is named "Friendly Cup" (kind 1) or "Friendly League" (the others), the invitations go out, and
/// every club gets its tournament days in its planned dates and 2 (cup) or 3 (league) more friendlies.
///
/// `Friendly::create_ai_tournament(group, n, kind)`: over the `n` candidates of `group` (signed byte count), the latest
/// `preseason_candidate::WINDOW_START` and the earliest `preseason_candidate::WINDOW_END` (from 0x16d) of those with a
/// window (start ≠ −1), 16-bit signed; the end goes back by the tournament days (`friendly_tournament_days`, the kind a
/// signed byte); start ≥ end: 0. Otherwise the start date = `friendly::PRESEASON_BASE_DATE` + end days
/// (`exe::date_add_days`; the original pushes the day count with the high 16 bits of a pointer, Date::add_days reads
/// the word); when end − start > 6, one day back (`exe::date_sub_days`, `exe::date_operator_3d`) until
/// `exe::date_get_weekday` = 5. The host and the invited clubs are the clubs of the candidates
/// (`preseason_candidate::CLUB_ID`, `club_at`). The name into the text buffer (`FN_LANGLIB_SPRINTF`, cdecl) with byte
/// +0x18 zeroed; `add_tournament`(host, 1, start, 0, 1, 0, 1, n, invited, name) for a cup, (host, kind, start, 3, 1, 0,
/// 0, n, invited, name) for a league; Friendly::send_tournament_invitations of the slot it returns (thiscall, ret 4,
/// even when 0). Then each candidate gets a date list when it has none (`exe::crt_operator_new`(0xe) and LLIST::LLIST;
/// 0 without memory) and its count +4 up by 2 or 3; and, from the start up to the start + the tournament days
/// (exclusive), every day is appended to each candidate's list (`exe::llist_add_tail`(list, day, 8)). Returns 1.
/// Original: `Friendly::create_ai_tournament` (0x5c3be0, friendly.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn friendly_create_ai_tournament(this: usize, group: usize, n: u32, kind: u32) -> u32 {
    let n = n as u8 as i8;
    let kind = kind as u8 as i8;
    let candidate = |k: usize| read_usize(group + 4 * k);
    let (mut start, mut end) = (0i16, 0x16di16);
    for k in 0..n.max(0) as usize {
        let c = candidate(k);
        let s = read_i16(c + preseason_candidate::WINDOW_START);
        if s != -1 {
            start = start.max(s);
            end = end.min(read_i16(c + preseason_candidate::WINDOW_END));
        }
    }
    let end = end.wrapping_sub(friendly_tournament_days(kind) as i16); // sbF11: room for the tournament
    if start >= end {
        return 0;
    }
    covered!("sbF_11 ai tournament");
    let (mut first, mut t0, mut t1) = ([0u8; 8], [0u8; 8], [0u8; 8]);
    let (pd, p0, p1) = (first.as_mut_ptr() as usize, t0.as_mut_ptr() as usize, t1.as_mut_ptr() as usize);
    exe::date_add_days(this + friendly::PRESEASON_BASE_DATE, pd, end as u16 as u32);
    if end as i32 - start as i32 > 6 {
        while exe::date_get_weekday(pd) as i16 != 5 { // sbF11: back to the weekday 5
            let r = exe::date_sub_days(pd, p0, 1);
            exe::date_operator_3d(pd, p1, r);
        }
    }
    let host = club_at(read_i32(candidate(0) + preseason_candidate::CLUB_ID) as isize).addr();
    // simplification: the original's list of four is the stack, written only for the n candidates; add_tournament
    // copies four (the callers pass n = 4)
    let mut invited = [0usize; 4];
    for (k, slot) in invited.iter_mut().enumerate().take(n.max(0) as usize) {
        *slot = club_at(read_i32(candidate(k) + preseason_candidate::CLUB_ID) as isize).addr();
    }
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let cup = kind == 1;
    format(TS_TEXT, if cup { 0x9cd0e0 } else { 0x9cd0d0 }); // "Friendly Cup" / "Friendly League"
    write_u8(TS_TEXT + 0x18, 0);
    let count = n as i16 as u16 as u32;
    let slot = if cup {
        add_tournament(this, host, 1, pd, 0, 1, 0, 1, count, invited.as_ptr() as usize, TS_TEXT)
    } else {
        add_tournament(this, host, kind as u32, pd, 3, 1, 0, 0, count, invited.as_ptr() as usize, TS_TEXT)
    };
    let invite: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(FN_FRIENDLY_SEND_TOURNAMENT_INVITATIONS); // Friendly::send_tournament_invitations
    invite(this, slot);
    for k in 0..n.max(0) as usize {
        let c = candidate(k);
        if read_usize(c + preseason_candidate::PLANNED_DATES) == 0 {
            let p = exe::crt_operator_new(0xe);
            let list = if p != 0 { exe::new_llist(p) } else { 0 };
            write_usize(c + preseason_candidate::PLANNED_DATES, list);
        }
        write_u8(c + 4, read_u8(c + 4).wrapping_add(if cup { 2 } else { 3 })); // +4: the candidate's friendly count
    }
    let (mut last, mut day) = ([0u8; 8], first);
    let (pe, pc) = (last.as_mut_ptr() as usize, day.as_mut_ptr() as usize);
    exe::date_add_days(pd, pe, friendly_tournament_days(kind) as i16 as u16 as u32);
    while friendly_date_after(pe, pc) {
        for k in 0..n.max(0) as usize {
            exe::llist_add_tail(read_usize(candidate(k) + preseason_candidate::PLANNED_DATES), pc, 8);
        }
        let r = exe::date_add_days(pc, p1, 1);
        exe::date_operator_3d(pc, p0, r);
    }
    1
}

/// Comparer for `friendly_create_ai_tournament`: only the original (it fills a tournament slot, sends news and grows the
/// lists); the plan: the return (1 when the copy's window leaves room, else 0), and on 1 every candidate with a date
/// list and its count up by 2 (cup) or 3.
pub(crate) unsafe extern "thiscall" fn compare_friendly_create_ai_tournament(this: usize, group: usize, n: u32, kind: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32) -> u32>(IDX_FRIENDLY_CREATE_AI_TOURNAMENT);
    let count = (n as u8 as i8).max(0) as usize;
    let candidates: Vec<usize> = (0..count).map(|k| read_usize(group + 4 * k)).collect();
    let windows: Vec<(i16, i16)> = candidates.iter().map(|&c| (read_i16(c + preseason_candidate::WINDOW_START), read_i16(c + preseason_candidate::WINDOW_END))).collect();
    let (start, end) = windows.iter().filter(|w| w.0 != -1).fold((0i16, 0x16di16), |(s, e), w| (s.max(w.0), e.min(w.1)));
    let days = match kind as u8 as i8 { 1 | 10 => 2, 2 => 3, _ => 1 };
    let expected = (start < end.wrapping_sub(days)) as u32;
    let before: Vec<u8> = candidates.iter().map(|&c| read_u8(c + 4)).collect();
    let r = o(this, group, n, kind);
    let step = if kind as u8 == 1 { 2 } else { 3 };
    let ok = r == expected && (r == 0 || candidates.iter().zip(&before).all(|(&c, &b)| read_u8(c + 4) == b.wrapping_add(step) && read_usize(c + preseason_candidate::PLANNED_DATES) != 0));
    SCOREBOARD.record(ok, || format!("friendly_create_ai_tournament({:#x}, {}, kind {}) returned {} (plan {}), window {}..{}", this, count, kind as u8 as i8, r, expected, start, end));
    r
}

/// The days a friendly tournament of `kind` takes (the inline switch of friendly.cpp, the same table as
/// `friendly_get_rest_days_for_kind`): 2 for kinds 1 and 10, 3 for kind 2, 1 for kinds 0, 3, 4 and 11; any other kind
/// the box at line 0xf18 of friendly.cpp and 1.
pub(crate) unsafe fn friendly_tournament_days(kind: i8) -> u8 {
    match kind {
        1 | 10 => 2,
        2 => 3,
        0 | 3 | 4 | 11 => 1,
        _ => {
            show_error_at(0x9cd0a0, 0xf18);
            1
        }
    }
}

/// Rule: a friendly keeps no result.
///
/// `Friendly::add_result(fixture, update_stats)`: returns 0 and drops its two arguments.
/// Original: `Friendly::add_result` (0x5c6b60, friendly.cpp, thiscall, ret 0x8).
pub(crate) unsafe extern "thiscall" fn friendly_add_result(_this: usize, _fixture: usize, _update: u32) -> u32 {
    0
}
