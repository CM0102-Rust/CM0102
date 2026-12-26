use super::*;

/// Writes a langlib template into the shared text buffer (`BACKGROUND_TEXT`, 0xde1f64) the original writes the
/// reaction into before copying it to the Text.
macro_rules! reaction {
    ($tpl:expr $(, $a:expr)* $(,)?) => {
        story_lang!(BACKGROUND_TEXT, $tpl $(, $a)*)
    };
}

/// Writes a langlib template (`FN_LANGLIB_SPRINTF`) into a `MediaText`'s buffer.
macro_rules! media_text {
    ($t:expr, $tpl:expr $(, $a:expr)* $(,)?) => {
        story_lang!($t.buf(), $tpl $(, $a)*)
    };
}

/// Writes a langlib template into the story text (`story_lang!` on `TeamText::text`).
macro_rules! team_text {
    ($s:expr, $tpl:expr $(, $a:expr)* $(,)?) => {{
        let t = $s.text.as_mut_ptr();
        story_lang!(t, $tpl $(, $a)*)
    }};
}

/// Writes a langlib template into the second paragraph (the reply, or a sentence appended to the story).
macro_rules! team_second {
    ($s:expr, $tpl:expr $(, $a:expr)* $(,)?) => {{
        let t = $s.second.as_mut_ptr();
        story_lang!(t, $tpl $(, $a)*)
    }};
}


/// Calls human_manager is_human_club(club, a, b, 0, 0).
pub(crate) unsafe fn media_is_human_club(c: usize, a: u32, b: u32) -> u32 {
    exe::human_manager_is_human_club(c, a, b, 0, 0)
}

/// Collects the human clubs that receive news about a player (TRANSFER_MANAGER collect_player_news_recipients,
/// `exe::transfer_manager_collect_player_news_recipients`).
pub(crate) unsafe fn player_news_recipients(player: Staff, marks: u32, out: *mut usize, max: u32) -> u8 {
    exe::transfer_manager_collect_player_news_recipients(read_usize(G_TRANSFER_MANAGER), player, marks, out, max)
}

/// Writes a person's id and three name keys (+0x33 of +4, +8, +0xc) into news slots k..k+3.
pub(crate) unsafe fn set_person_name_slots(write: unsafe extern "thiscall" fn(usize, i8, u32) -> u32, n: usize, k: i8, p: usize) {
    let p = Staff(p);
    write(n, k, read_usize(p.addr()) as u32);
    write(n, k + 1, read_usize(p.first_name() + names::ID) as u32);
    write(n, k + 2, read_usize(p.second_name() + names::ID) as u32);
    write(n, k + 3, read_usize(p.common_name() + names::ID) as u32);
}

/// Appends club c to the recipients array (max 30) if not already there.
pub(crate) fn add_unique_recipient(dest: &mut [usize; 30], n: &mut u8, c: usize) {
    if !dest[..(*n as i8).max(0) as usize].contains(&c) {
        dest[*n as i8 as usize] = c;
        *n = n.wrapping_add(1);
    }
}

/// `Media::process_transfer_interest()` (SEH frame without a destructor on the normal path), called by the daily
/// routine (0x5cdd8f): drops transfer interest older than 31 days and, by chance, publishes the rumour linking the
/// player to the interested clubs, with the transfer request, the AI manager response, the squad reaction and the rival
/// warning; the AI owner may say he will not sell.
///
/// For each interest record (25-byte vector at `media_fields::TRANSFER_INTERESTS`, count
/// `media_fields::INTEREST_COUNT`: +0 player, `transfer_interest::CLUB` club, `transfer_interest::DATE` date,
/// `transfer_interest::STATE` state, `transfer_interest::VALUE`, `transfer_interest::RATING`): expired (more than 31
/// days, `exe::date_add_days`), no manager at the owning club (the `club::MANAGER` of the club of the player's
/// contract, kept from the previous iteration when he has no contract) or no player sheet: it leaves (the last one
/// takes its place). Otherwise, if the club can reach the player (`exe::transfer_manager_can_club_bid_for_player`):
/// state 0 and draw(25) zero give the rumour: the up to 5 clubs interested in him (records of the same player still at
/// 0, marked 1; one already marked cancels), news item 0xfbc (`exe::new_newsitem`) with the player, the owner, the
/// transfer request (below 15 in `.professionalism()` and `.loyalty()`, reputation above draw(12500) and
/// `transfer_interest::RATING` above 12.5 × `.loyalty()` + 500: 0x24, otherwise draw(3)), `transfer_interest::VALUE`,
/// the AI manager's response (`exe::media_pick_ai_manager_response`), the strengths
/// (`exe::staff_get_player_strength_flags`), the position mask (`exe::formation_get_position_mask`), the owner's
/// manager, the transfer list (`exe::staff_is_transfer_listed_or_requested`) and the interested clubs by reputation; to
/// the humans (`player_news_recipients`: the interested ones and the humans of the same division, or of the same nation
/// and up to 3000 below) (`exe::news_send_to_club_manager`); with the request, the squad reaction
/// (`exe::media_apply_squad_reaction_to_player_story`); with the response, the rival warning
/// (`exe::media_warn_squad_of_position_rival`) and the reply to the story (`exe::media_apply_player_story_response`).
///
/// In state 1, an AI owner, the record date after the player's `.date_joined_club()`, the contract without
/// `contract::LEAVING_ON_BOSMAN` and off the list, happiness (`contract::HAPPINESS`) above draw(50) + 40 and draw(30)
/// zero: the news that he will not sell (`exe::news_create_not_for_sale_story`) and his records go to 2. At the end,
/// the vector is sorted (`exe::crt_qsort` with `compare_id_pair_keys`).
/// Original: `Media::process_transfer_interest` (0x754a30, media.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn process_transfer_interest(this: usize) {
    let write: unsafe extern "thiscall" fn(usize, i8, u32) -> u32 = core::mem::transmute(FN_NEWSITEM_SET_SLOT);
    if read_i32(this + media_fields::INTEREST_COUNT) == 0 {
        return;
    }
    // simplification: the owner’s manager stays from the previous pass when the player has no contract (the original does not rewrite it);
    // on the first pass the original reads the stack without a value: here 0
    let mut manager_owner: usize = 0;
    let mut i = 0i32;
    while i < read_i32(this + media_fields::INTEREST_COUNT) {
        let r = read_usize(this + media_fields::TRANSFER_INTERESTS).wrapping_add((i as usize).wrapping_mul(25));
        let person = Staff(read_usize(G_STAFF_TABLE).wrapping_add((read_i32(r) as usize).wrapping_mul(staff::SIZE)));
        let club = month_award_club_by_id(read_i32(r + transfer_interest::CLUB));
        let c = exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), person);
        write_usize(G_CONTRACT_LOOKUP_RESULT, c);
        let (mut dono, mut vinc) = (0usize, 0usize);
        if c != 0 {
            dono = (month_award_club_by_id(read_i32(c + 4))).addr();
            if dono != 0 {
                vinc = exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), person, dono);
                manager_owner = read_usize(dono + club::MANAGER);
            }
        }
        let mut today = [0u8; 8];
        core::ptr::copy_nonoverlapping(G_CURRENT_DATE as *const u8, today.as_mut_ptr(), 8);
        let mut end = [0u8; 8];
        let p = exe::date_add_days(r + transfer_interest::DATE, (end.as_mut_ptr()) as usize, 0x1f); // cqc10: o interesse vale 31 dias
        covered!("cqc_10 interest");
        let (hd, ha) = (i16::from_le_bytes([today[0], today[1]]), u16::from_le_bytes([today[2], today[3]]));
        let expired = ha > read_i16(p + 2) as u16 || (ha == read_i16(p + 2) as u16 && hd > read_i16(p));
        if expired || manager_owner == 0 || person.player().is_null() {
            let n = read_i32(this + media_fields::INTEREST_COUNT);
            let last = read_usize(this + media_fields::TRANSFER_INTERESTS).wrapping_add((n as usize).wrapping_mul(25)).wrapping_sub(25);
            core::ptr::copy(last as *const u8, r as *mut u8, 25);
            write_i32(this + media_fields::INTEREST_COUNT, n - 1);
            continue; // the last one came into place i: the original goes back one and forward one
        }
        if exe::transfer_manager_can_club_bid_for_player(read_usize(G_TRANSFER_MANAGER), person, club, (0) as *mut u16, 0) == 0 {
            i += 1;
            continue;
        }
        if read_u8(r + transfer_interest::STATE) == 0 && {
            covered!("cqc_10 rumour draw");
            friendly_random(0x19) == 0 // cqc10: the rumour random draw
        } {
            // the clubs interested in the player
            let mut ids = [-1i32; 5];
            ids[0] = read_i32(r + transfer_interest::CLUB);
            write_u8(r + transfer_interest::STATE, 1);
            let mut cnt: i8 = 1;
            let mut cancelar = false;
            let mut j = 0i32;
            while j < read_i32(this + media_fields::INTEREST_COUNT) && cnt < 5 {
                let rj = read_usize(this + media_fields::TRANSFER_INTERESTS).wrapping_add((j as usize).wrapping_mul(25));
                if j != i && read_i32(rj) == read_i32(r) {
                    if read_u8(rj + transfer_interest::STATE) != 0 {
                        cancelar = true;
                        break;
                    }
                    ids[cnt as usize] = read_i32(rj + transfer_interest::CLUB);
                    cnt += 1;
                    write_u8(rj + transfer_interest::STATE, 1);
                }
                j += 1;
            }
            if cancelar {
                i += 1;
                continue;
            }
            covered!("cqc_10 rumour");
            let mut news = [0u32; 0x3a]; // the local news
            let n = news.as_mut_ptr() as usize;
            exe::new_newsitem(n, 0xfbc, 0);
            set_person_name_slots(write, n, 0, person.addr());
            write(n, 4, if dono != 0 { read_usize(dono) as u32 } else { 0xffff_ffff });
            let mut pede = false;
            let mut sai = false;
            if person.professionalism() < 0xf && person.loyalty() < 0xf {
                covered!("cqc_10 transfer request");
                let rr = friendly_random(0x30d4); // cqc10: the reputation random draw for the request
                if (person.player().world_reputation() as i32) > rr {
                    let lim = person.loyalty() as i32 as f64 * 12.5 + 500.0;
                    if lim < read_i32(r + transfer_interest::RATING) as f64 {
                        write(n, 5, 0x24);
                        pede = true;
                        sai = true;
                    }
                }
            }
            if !sai {
                let s = friendly_random(3);
                write(n, 5, s as u32);
            }
            write(n, 6, read_usize(r + transfer_interest::VALUE) as u32);
            let resp = if dono != 0 && media_is_human_club(dono, 0, 1) == 0 {
                exe::media_pick_ai_manager_response(this, read_usize(dono + club::MANAGER), person, 0x1f)
            } else {
                0
            };
            write(n, 7, resp);
            write(n, 8, exe::staff_get_player_strength_flags(person, dono));
            write(n, 9, exe::formation_get_position_mask(person.player()) as i16 as i32 as u32);
            if manager_owner != 0 {
                set_person_name_slots(write, n, 0xa, manager_owner);
            } else {
                for k in 0xa..=0xd {
                    write(n, k, 0xffff_ffff);
                }
            }
            write(n, 0xe, (exe::staff_is_transfer_listed_or_requested(person, 0) != 0) as u32);
            write(n, 0xf, cnt as i32 as u32);
            // the interested parties by reputation (highest to lowest)
            let rep = |id: i32| read_i16((month_award_club_by_id(id)).addr() + club::REPUTATION);
            let c = cnt as usize;
            for a in 0..c.saturating_sub(1) {
                for b in a + 1..c {
                    if rep(ids[b]) > rep(ids[a]) {
                        ids.swap(a, b);
                    }
                }
            }
            for (k, &id) in ids.iter().take(c).enumerate() {
                write(n, 0x10 + k as i8, id as u32);
            }
            // the destinations
            let mut dest = [0usize; 30];
            let mut nd: u8 = if read_usize(G_TRANSFER_MANAGER) != 0 { player_news_recipients(person, 0xda, dest.as_mut_ptr(), 0x1e) } else { 0 };
            for &id in ids.iter().take(c) {
                if (nd as i8) >= 0x1e {
                    break;
                }
                add_unique_recipient(&mut dest, &mut nd, (month_award_club_by_id(id)).addr());
            }
            let total = read_i32(G_STAFF_COUNT);
            for q in 0..16i32 {
                let h = Staff(read_usize(G_STAFF_TABLE).wrapping_add(((total - 1 - q) as usize).wrapping_mul(staff::SIZE)));
                let hc = h.club_job();
                if h.classification() == 0 || hc.is_null() {
                    continue;
                }
                for &id in ids.iter().take(c) {
                    if (nd as i8) >= 0x1e {
                        break;
                    }
                    let ci = month_award_club_by_id(id);
                    let hc = h.club_job();
                    let junto = ci.division() == hc.division()
                        || (ci.nation() == hc.nation() && (ci.reputation() as i32 - 0xbb8) > hc.reputation() as i32);
                    if junto {
                        add_unique_recipient(&mut dest, &mut nd, hc.addr());
                    }
                }
            }
            for &d in dest.iter().take((nd as i8).max(0) as usize) {
                exe::news_send_to_club_manager(read_usize(G_NEWS), n, d);
            }
            if pede {
                exe::media_apply_squad_reaction_to_player_story(this, 0x1f, person, dono, ids.as_mut_ptr(), cnt as u8 as u32);
            }
            if dono != 0 && media_is_human_club(dono, 0, 1) == 0 && resp != 0 {
                if !club.is_null() {
                    exe::media_warn_squad_of_position_rival(this, person, club, dono, resp);
                }
                exe::media_apply_player_story_response(this, person, dono, 0x1f, resp);
            }
            i += 1;
            continue;
        }
        // state 1: the AI owner may warn that it does not sell
        if read_u8(r + transfer_interest::STATE) == 1 && dono != 0 && media_is_human_club(dono, 1, 1) == 0 {
            let (rd, ra) = (read_i16(r + transfer_interest::DATE), read_i16(r + transfer_interest::DATE_YEAR) as u16);
            let (pd, pa) = ((person.date_joined_club() as i16), (person.date_joined_club_year() as i16) as u16);
            let after = ra > pa || (ra == pa && rd > pd);
            if after && vinc != 0 && read_u8(vinc + contract::LEAVING_ON_BOSMAN) == 0 && exe::staff_is_transfer_listed_or_requested(person, 0) == 0 {
                let happy = read_i8(vinc + contract::HAPPINESS) as i32;
                let s = friendly_random(0x32);
                if happy > s + 0x28 && friendly_random(0x1e) == 0 {
                    covered!("cqc_10 will not sell");
                    exe::news_create_not_for_sale_story(person, dono, read_usize(dono + club::CHAIRMAN), 0);
                    let mut j = 0i32;
                    while j < read_i32(this + media_fields::INTEREST_COUNT) {
                        let rj = read_usize(this + media_fields::TRANSFER_INTERESTS).wrapping_add((j as usize).wrapping_mul(25));
                        if read_i32(rj) == read_i32(read_usize(this + media_fields::TRANSFER_INTERESTS).wrapping_add((i as usize).wrapping_mul(25))) {
                            write_u8(rj + transfer_interest::STATE, 2);
                        }
                        j += 1;
                    }
                }
            }
        }
        i += 1;
    }
    let n = read_i32(this + media_fields::INTEREST_COUNT);
    if n != 0 {
        exe::crt_qsort(read_usize(this + media_fields::TRANSFER_INTERESTS), (n) as u32, 0x19, 0x757ea0);
    }
}

// simplification: removes records (the vector), rolls random numbers, builds and delivers news and calls the reactions and replies (0x755340,
// 0x758010, 0x741020, 0x587600): does not run twice. Original only; the copy carries the branches and is proven by the career and
// by the mutations.

/// `news_create_not_for_sale_story(player, club, chairman, other)` (cdecl; media.cpp in the flow, european_cup.cpp in
/// the map, with no other caller; SEH frame without a destructor on the normal path): news item 0xfbe that the club
/// will not sell the player.
///
/// With a player sheet and a club, news item 0xfbe (`exe::new_newsitem`) with the player, the other club (or −1), the
/// club and a draw(3); the chairman, if he likes the player (`exe::staff_is_favoured_by`) or with
/// draw(`.interference()` of his sheet) above draw(20), otherwise −1 in slot 7; reputation (`.world_reputation()` of
/// the sheet) above 8000: to all managers (`exe::news_send_to_all_managers`), otherwise to the interested human
/// managers (`player_news_recipients` with 0xd8, up to 30, `exe::news_send_to_club_manager`).
/// Original: `news_create_not_for_sale_story` (0x587600, media.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_create_not_for_sale_story(player: usize, club: usize, chairman: usize, other: usize) {
    let chairman = Staff(chairman);
    let player = Staff(player);
    if player.is_null() || player.player().is_null() || club == 0 {
        return;
    }
    let write: unsafe extern "thiscall" fn(usize, i8, u32) -> u32 = core::mem::transmute(FN_NEWSITEM_SET_SLOT);
    let mut dest = [0usize; 30];
    let nd: u8 = if read_usize(G_TRANSFER_MANAGER) != 0 { player_news_recipients(player, 0xd8, dest.as_mut_ptr(), 0x1e) } else { 0 };
    covered!("cqc_10 will not sell news");
    let mut news = [0u32; 0x3a];
    let n = news.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xfbe, 0);
    set_person_name_slots(write, n, 0, player.addr());
    write(n, 4, if other != 0 { read_usize(other) as u32 } else { 0xffff_ffff });
    write(n, 5, read_usize(club) as u32);
    let s = friendly_random(3);
    write(n, 6, s as u32);
    let cita = exe::staff_is_favoured_by(player, chairman) != 0 || (!chairman.is_null() && !chairman.non_player().is_null() && {
        let a = friendly_random(chairman.non_player().interference() as i32);
        a > friendly_random(0x14)
    });
    if cita {
        set_person_name_slots(write, n, 7, chairman.addr());
    } else {
        write(n, 7, 0xffff_ffff);
    }
    let f = player.player();
    if !f.is_null() && f.world_reputation() > 0x1f40 {
        exe::news_send_to_all_managers(read_usize(G_NEWS), n);
    } else {
        for &d in dest.iter().take((nd as i8).max(0) as usize) {
            exe::news_send_to_club_manager(read_usize(G_NEWS), n, d);
        }
    }
}

// simplification: the news goes to the managers (allocates): original only; the copy takes the branch.

/// `Media::queue_trophy_praise_story(club, comp, mark)` (SEH frame without a destructor on the normal path), called by
/// the title records (0x8693e2, 0x86b000): news item 0x2e with the board and fans praising the manager for the title.
///
/// A club with a manager, a competition and outside national sides: news item 0x2e (`exe::new_newsitem`) with the
/// manager, the club, the competition, a draw(2), the outlet (`exe::media_pick_outlet_type_for_club`), the pundit
/// (`exe::punditlist_pick_random_pundit` with the nation or −1), the flag, the board confidence (+6 of the row in
/// [`G_MANAGER_MANAGER`], or 5000), the club's league and the manager's days (`exe::date_days_since`); with 180 days or
/// more, the club's reputation and the delivery to the manager (`exe::news_send_to_club_manager`).
/// Original: `Media::queue_trophy_praise_story` (0x75c390, media.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn queue_trophy_praise_story(_this: usize, club: usize, comp: usize, mark: u32) {
    let club = Club(club);
    if club.is_null() || club.manager().addr() == 0 || comp == 0 {
        return;
    }
    if exe::database_is_national_team(club) != 0 {
        return;
    }
    let write: unsafe extern "thiscall" fn(usize, i8, u32) -> u32 = core::mem::transmute(FN_NEWSITEM_SET_SLOT);
    covered!("cqc_10 title news");
    let mut news = [0u32; 0x3a];
    let n = news.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0x2e, 0);
    set_person_name_slots(write, n, 0, club.manager().addr());
    write(n, 4, read_usize(club.addr()) as u32);
    write(n, 5, read_usize(comp) as u32);
    let s = friendly_random(2);
    write(n, 6, s as u32);
    let v = exe::media_pick_outlet_type_for_club(club);
    write(n, 7, v);
    let na = club.nation().addr();
    let c = exe::punditlist_pick_random_pundit(read_usize(G_PUNDIT_LIST), club, v, if na != 0 { read_i32(na) } else { -1 });
    write(n, 8, c as u32);
    write(n, 9, mark as i8 as i32 as u32);
    let mm = read_usize(G_MANAGER_MANAGER);
    let conf = if mm != 0 {
        read_i16(read_usize(mm).wrapping_add((read_i32(club.addr()) as usize).wrapping_mul(0x49)) + 6) as i32
    } else {
        0x1388
    };
    write(n, 0xa, conf as u32);
    write(n, 0xb, (club.division().addr() == comp) as u32);
    let manager = club.manager();
    let days = exe::date_days_since(G_CURRENT_DATE, manager.date_joined_club() as u32, manager.date_joined_club_leap_year() as u32);
    write(n, 0xc, days as u32);
    if days < 0xb4 {
        return;
    }
    write(n, 0xd, club.reputation() as i32 as u32);
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
}

// simplification: the news item goes to the manager (allocates): original only; the copy carries the branch.

/// CONTRACT_MANAGER get_contract_for_club (`exe::contract_manager_get_contract_for_club`) for a person and club.
pub(crate) unsafe fn media_contract_for_club(person: usize, club: Club) -> usize {
    exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), person, club)
}

/// The person's whole contract at a club (+0..+0x4f) as a comparer region, or None.
pub(crate) unsafe fn contract_region(person: usize, club: Club) -> Option<(usize, usize)> {
    let c = media_contract_for_club(person, club);
    (c != 0).then_some((c, 0x50))
}

/// A routine with no port that internally calls tape units (`staff_is_transfer_listed_or_requested` and `staff_is_listed_by_request` call `exe::contract_manager_get_contract_for_club`; `get_player_injury_status` reaches
/// `exe::human_manager_is_human_club` and ports): runs it on a scratch tape and replays the recorded inner calls through `chamar`, in order.
///
/// In tape comparison, the original routine records those inner calls at the upper level (with the routine's comparer,
/// the original and its copy each record their own). The copy runs the routine on a scratch tape and requests the same
/// calls through `chamar`, in order.
///
/// Outside the comparison (without RECORD_POST_MATCH) it just calls it.
pub(crate) unsafe fn replay_inner_tape_calls<R>(call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, f: impl FnOnce() -> R) -> R {
    if !RECORD_POST_MATCH.load(std::sync::atomic::Ordering::Relaxed) {
        return f();
    }
    let externa = tape_lock().replace((Vec::new(), Vec::new()));
    let r = f();
    let gravadas = core::mem::replace(&mut *tape_lock(), externa).map_or(Vec::new(), |g| g.1);
    for c in gravadas {
        call(c.0, c.1, c.2);
    }
    r
}

/// The vector that `apply_squad_reaction_to_player_story` builds on the stack (58 dwords; it walks 57).
///
/// The 50 squad players (`database_collect_club_squad` with 0, cdecl), the club's +0xbf (chairman), the manager (+0xcf) only when there is
/// no human at the club (`exe::human_manager_is_human_club` with 0, 1, 0, 0, cdecl, via `chamar`: a tape unit) and outside types 11 to 15
/// (`exe::database_is_player_job`, cdecl, byte +0x3d: player jobs), the +0xd3 (assistant) and the five dwords of +0x19f (coaches).
pub(crate) unsafe fn club_staff_vector(club: Club, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) -> [usize; 58] {
    let mut v = [0usize; 58];
    exe::database_collect_club_squad(club, v.as_mut_ptr(), 0);
    v[50] = club.chairman().addr();
    let manager = club.manager();
    v[51] = if call(FN_HUMAN_MANAGER_IS_HUMAN_CLUB, 0, [club.addr() as u32, 0, 1, 0, 0]) != 0 || (!manager.is_null() && exe::database_is_player_job((manager.job_for_club() as u32) as i8) != 0) {
        0
    } else {
        manager.addr()
    };
    v[52] = club.assistant_manager();
    for k in 0..5 {
        v[53 + k] = club.coaches(k);
    }
    v
}

/// `Media::apply_squad_reaction_to_player_story(tópico, jogador, clube, ids, n)` (`0x755340`, thiscall, ret 0x14,
/// `media.cpp`): after a story about a player, the interested clubs and the club's staff may come to dislike him,
/// setting contract flags and grievances.
///
/// Called after the transfer rumour `0x754a30` with topic 0x1f and the interested clubs; `0x72c1f0` and `0x733a60`
/// without ids.
///
/// The chance starts at 10 (5 if the player is a favourite of the club, `0x547790`; 15 if rejected, `0x5477d0`) and
/// grows per interested club: 100 in the Glasgow derby, 10 if the league has the fixture (`0x4b02e0`), 15 if the club
/// is his rival (`+0xb3`/`+0xb7`/`+0xbb`), 5 if it is in the same division (outside the lower division). Random
/// draw(chance) above random draw(10): the club rejects the player (`0x547940` with 1).
///
/// Listed (`0x544520`): −25; without a contract link: −15; otherwise −10 at the end of contract (`0x867d30`) plus
/// happiness (`+0x3d`) / 10; at least 5. For each of the 57 persons of the vector (club_staff_vector) with preferences
/// (`+0x65`): the score (10, the manager sheet's `+0x1d` + 10, or by `+0x5d`, age, `+0x5b` and the squad player's
/// request listing), adjusted by topic 0x20/0x1e, by `+0x59`/`+0x5a`/`+0x5b`, by liking the player or not
/// (`0x547810`/`0x547840`) and by the player being a favourite or rejected by the club, at least 5; random draw(chance)
/// above random draw(score): the person comes to dislike the player (`0x547af0` with 1) and, with a link and random
/// draw(score) below random draw(10), contract mark 1 (`0x867560`) or, in topics 0x1e/0x20 or with random draw(score)
/// zero, grievances 0x800 (`0x867700`).
///
/// The three calls with side effects go through `chamar` (the post-match gates), as do the tape units that the original
/// routine calls: the link `0x4cf5f0` (`0x75551e`, `0x7557dc`), the human `0x600a50` (`0x755598`) and the `0x4cf5f0`
/// calls inside `0x544520` (`0x7554e8`) and `0x544600` (`0x75567f`, `0x7556ad`), the latter via
/// `replay_inner_tape_calls`.
pub(crate) unsafe fn squad_reaction_to_story_with(topic: u32, player: Staff, club: Club, ids: usize, n: u32, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    if club.is_null() || player.is_null() {
        return;
    }
    covered!("cqb_8 squad reaction");
    let mut chance: i32 = 0xa; // cqb8: a chance inicial
    if exe::club_favours_staff(player, club) != 0 {
        chance = 5;
    } else if exe::club_dislikes_staff(player, club) != 0 {
        chance = 0xf;
    }
    if ids != 0 {
        let n = n as i8 as i32;
        let mut k = 0i32;
        while k < n {
            let id = read_usize(ids + 4 * k as usize);
            let other = Club(read_usize(G_CLUB_TABLE).wrapping_add(id.wrapping_mul(club::SIZE)));
            k += 1;
            let (celtic, rangers) = (read_usize(G_KEY_CLUB_GLASGOW_CELTIC), read_usize(G_KEY_CLUB_GLASGOW_RANGERS));
            let my = read_usize(club.addr());
            if (my == celtic || my == rangers) && (read_usize(other.addr()) == celtic || read_usize(other.addr()) == rangers) {
                chance += 100;
                continue;
            }
            if exe::comp_util_get_league_clash_type(club, other) != 0 {
                chance += 10;
                continue;
            }
            if club.addr() == other.rival1() || club.addr() == other.rival2() || club.addr() == other.rival3() {
                chance += 0xf;
                continue;
            }
            let div = club.division().addr();
            if div != 0 && read_usize(div) != read_usize(KEY_CLUB_COMP_A_LOWER_DIVISION) && div == other.division().addr() {
                chance += 5;
            }
        }
    }
    let r1 = friendly_random(chance);
    if r1 > friendly_random(10) {
        exe::club_add_disliked_staff(club, player, 1);
    }
    // cqb8: 0x4cf5f0 (from inside 0x544520 and direct) is a tape unit: goes through `chamar`
    if replay_inner_tape_calls(call, || exe::staff_is_transfer_listed_or_requested(player, 0)) != 0 {
        chance -= 0x19;
    } else {
        let c = call(FN_CONTRACT_MANAGER_GET_CONTRACT_FOR_CLUB, read_usize(G_CONTRACT_MANAGER), [player.addr() as u32, club.addr() as u32, 0, 0, 0]) as usize;
        if c == 0 {
            chance -= 0xf;
        } else {
            if exe::staff_contract_get_expiry_band(c) != 0 {
                chance -= 10;
            }
            chance += (read_i8(c + contract::HAPPINESS) as i32 / 10) as i8 as i32;
        }
    }
    if chance < 5 {
        chance = 5;
    }
    let v = club_staff_vector(club, call);
    let topic = topic as u16;
    for &p in v.iter().take(57) {
        if p == 0 || p == player.addr() || read_usize(p + staff::STAFF_PREFERENCES) == 0 {
            continue;
        }
        let mut rating: i8 = 10;
        let manager = NonPlayer(read_usize(p + staff::NON_PLAYER));
        if !manager.is_null() {
            rating = (manager.patience() as i8).wrapping_add(10);
        } else if read_usize(p + staff::PLAYER) != 0 {
            if (player.age() as i8) > 0x14 && read_i8(p + staff::AGE) < 0x17 && read_i16(read_usize(p + staff::PLAYER) + player_sheet::CURRENT_REPUTATION) < 0x109a {
                continue;
            }
            covered!("cqb_8 player rating");
            rating = read_i8(p + staff::TEMPERAMENT).wrapping_add(10); // cqb8: the rating of the squad player
            if read_i8(p + staff::AGE) < 0x14 {
                rating = rating.wrapping_sub(5);
            }
            let m = read_i8(p + staff::PROFESSIONALISM);
            if m == 0x14 {
                rating = rating.wrapping_add(1);
            } else if m == 1 {
                rating = rating.wrapping_sub(if replay_inner_tape_calls(call, || exe::staff_is_listed_by_request(p, 0)) != 0 { 0xf } else { 10 });
                if read_i16(read_usize(p + staff::PLAYER) + player_sheet::CURRENT_REPUTATION) > 0x1676 {
                    rating = rating.wrapping_sub(10);
                }
            } else if m < 6 {
                rating = rating.wrapping_sub(if replay_inner_tape_calls(call, || exe::staff_is_listed_by_request(p, 0)) != 0 { 10 } else { 5 });
                if read_i16(read_usize(p + staff::PLAYER) + player_sheet::CURRENT_REPUTATION) > 0x1676 {
                    rating = rating.wrapping_sub(5);
                }
            }
        }
        if topic == 0x20 && read_i8(p + staff::LOYALTY) > 0xf && read_i8(p + staff::TEMPERAMENT) < 6 {
            rating = rating.wrapping_sub(5);
        }
        let a59 = read_i8(p + staff::LOYALTY);
        if a59 > 0xf {
            if read_i8(p + staff::PROFESSIONALISM) != 0x14 {
                rating = rating.wrapping_sub(2);
            }
        } else if a59 < 5 {
            rating = rating.wrapping_add(2);
        }
        if topic == 0x1e {
            let (a5b, a5a) = (read_i8(p + staff::PROFESSIONALISM), read_i8(p + staff::PRESSURE));
            if a5b > 0xf {
                if a5a < 0xf {
                    rating = rating.wrapping_sub(1);
                }
            } else if a5b >= 6 {
                rating = rating.wrapping_sub(if a5a >= 0xf { 1 } else { 3 });
            } else {
                rating = rating.wrapping_sub(if a5a < 6 { 10 } else { 5 });
            }
        }
        if exe::staff_is_favoured_by(player, p) != 0 {
            rating = rating.wrapping_add(0x19);
        } else if exe::staff_is_disliked_by(player, p) != 0 {
            rating = rating.wrapping_add(player.professionalism().wrapping_sub(0x19));
            if rating > 0xf {
                rating = 0xf;
            }
        }
        if exe::club_favours_staff(player, club) != 0 {
            rating = rating.wrapping_add(5);
        } else if exe::club_dislikes_staff(player, club) != 0 {
            rating = rating.wrapping_sub(5);
        }
        if rating < 5 {
            rating = 5;
        }
        let r1 = friendly_random(chance);
        if r1 > friendly_random(rating as i32) { // cqb8: o desafeto sorteado
            covered!("cqb_8 drawn grudge");
            call(FN_STAFF_ADD_DISLIKED_STAFF, 0, [p as u32, player.addr() as u32, 1, 0, 0]);
            let c = call(FN_CONTRACT_MANAGER_GET_CONTRACT_FOR_CLUB, read_usize(G_CONTRACT_MANAGER), [p as u32, club.addr() as u32, 0, 0, 0]) as usize;
            if c != 0 {
                let r = friendly_random(rating as i32);
                if r < friendly_random(10) {
                    if topic != 0x1e && topic != 0x20 && friendly_random(rating as i32) != 0 {
                        call(FN_STAFF_CONTRACT_SET_FLAGS, c, [1, 0, 0, 0, 0]);
                    } else {
                        call(FN_STAFF_CONTRACT_APPLY_EVENT_FLAGS, c, [0x800, 0, 0, 0, 0]);
                    }
                }
            }
        }
    }
}

/// after a story about the player (the transfer rumour): the dislike chance from the interested clubs (Old Firm, league
/// fixture, rival, same division), the club rejecting him and, for each squad, staff and board member, a score from
/// squad status, ambition, loyalty and preferences; when drawn, the person comes to dislike the player and his contract
/// gets flag 1 or the 0x800 complaints
/// Original: `Media::apply_squad_reaction_to_player_story` (0x755340, media.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn apply_squad_reaction_to_player_story(_this: usize, topic: u32, player: usize, club: usize, ids: usize, n: u32) {
    squad_reaction_to_story_with(topic, Staff(player), Club(club), ids, n, &mut |r, t, a| dispatch_post_match_call(r, t, a))
}

/// `Media::warn_squad_of_position_rival(jogador, clube, _, _)` (`warn_squad_of_position_rival`, thiscall, ret 0x10, media.cpp): squad players
/// in the same position may react to a reputable newcomer with a story (0x25) and contract mark 0x800. Called from the
/// transfer rumour (`process_transfer_interest`) and from the answer to the player's story (`exe::media_apply_player_story_response`).
///
/// Conditions: with a player sheet, a club with more than 2 squad players in his position mask (`club_count_squad_with_position_mask` with
/// `staff_get_natural_position_mask`), a division with a competition ([0xadadfc]) and reputation (player sheet +0xb) above 4750. Then each of
/// the 50 squad players (+0xd7) with a player sheet, a link (`exe::contract_manager_get_contract_for_club`) with positive happiness (+0x3d), the player
/// without a status-2 injury (`get_player_injury_status` on [0xb63d28]), without the 0x101 marks (+0x45), not on the list (`staff_is_transfer_listed_or_requested`),
/// over 20 years old, of type 0x10/0x20/0x30 (+0x4f & 0xf0), with +0x5a below n + 5 and +0x5b below n + 10, random
/// draw(+0x5a) below random draw(n), the same mask and reputation above 3750: the first time, his story 0x25 (`exe::media_create_player_media_story`
/// on [0xb6b7c8]); without mark 0x800 (`contract_flags`), mark 0x800 is set (`set_flags`).
///
/// The two calls with side effects go through `chamar`, and so does link `exe::contract_manager_get_contract_for_club` (0x7580c2, a tape unit) and, via
/// `replay_inner_tape_calls`, what `get_player_injury_status` (0x7580ee) and `staff_is_transfer_listed_or_requested` (0x75810a) call as units inside them.
pub(crate) unsafe fn warn_position_rivals_with(player: Staff, club: Club, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    if player.is_null() || player.player().is_null() || club.is_null() {
        return;
    }
    let n = exe::club_count_squad_with_position_mask(club, exe::staff_get_natural_position_mask(player)) as i8;
    if n <= 2 {
        return;
    }
    let div = club.division().addr();
    if div == 0 || read_usize(read_usize(G_COMP_OBJECT_TABLE) + 4 * read_usize(div)) == 0 {
        return;
    }
    if player.player().current_reputation() <= 0x128e {
        return;
    }
    covered!("cqb_8 positional rival");
    let n = n as i32;
    let mut postou = false;
    for i in 0..50 {
        let p = Staff(club.squad(i));
        if p.is_null() || p.player().is_null() || p == player {
            continue;
        }
        // cqb8: 0x4cf5f0 is a tape unit (direct and from inside 0x544520; 0x62c400 reaches 0x600a50)
        let c = Contract(call(FN_CONTRACT_MANAGER_GET_CONTRACT_FOR_CLUB, read_usize(G_CONTRACT_MANAGER), [p.addr() as u32, club.addr() as u32, 0, 0, 0]) as usize);
        if c.is_null() || p.player().is_null() || c.happiness() <= 0 {
            continue;
        }
        if replay_inner_tape_calls(call, || exe::injury_get_player_injury_status(read_usize(G_INJURY), player)) == 2 || (c.grievances() as usize) & 0x101 != 0
            || replay_inner_tape_calls(call, || exe::staff_is_transfer_listed_or_requested(p, club)) != 0
        {
            continue;
        }
        if (p.age() as i8) <= 0x14 {
            continue;
        }
        let t = c.squad_status() & 0xf0;
        if t != 0x10 && t != 0x20 && t != 0x30 {
            continue;
        }
        let a5a = p.pressure() as i32;
        if a5a >= n + 5 || p.professionalism() as i32 >= n + 10 {
            continue;
        }
        let r1 = friendly_random(n);
        if friendly_random(a5a) >= r1 {
            continue;
        }
        let m = exe::staff_get_natural_position_mask(player);
        if m != exe::staff_get_natural_position_mask(p) || p.player().current_reputation() <= 0xea6 {
            continue;
        }
        if !postou {
            call(FN_MEDIA_CREATE_PLAYER_MEDIA_STORY, read_usize(G_MEDIA), [p.addr() as u32, club.addr() as u32, 0x25, 0, player.addr() as u32]);
            postou = true;
        }
        if exe::staff_contract_get_flags(c) & 0x800 != 0 {
            continue;
        }
        call(FN_STAFF_CONTRACT_SET_FLAGS, c.addr(), [0x800, 0, 0, 0, 0]);
    }
}

/// with a high-reputation player linked to the club and more than two squad players in his position: the unsettled
/// position rivals (by ambition and loyalty, by a draw) get contract flag 0x800, and the first one gives story 0x25
/// Original: `Media::warn_squad_of_position_rival` (0x758010, media.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn warn_squad_of_position_rival(_this: usize, player: usize, club: usize, _a: u32, _b: u32) {
    warn_position_rivals_with(Staff(player), Club(club), &mut |r, t, a| dispatch_post_match_call(r, t, a))
}

/// Answers 1 and 2 of each case in the jump table of `media_format_response_option_label` (the 3rd, for all, is "No Comment", 0xa27808); the case
/// comes from the exe's byte table at 0x7356f4 (type − 3, up to 0x7f; above that, 21).
pub(crate) const PRESS_ANSWERS: [(usize, usize); 22] = [
    (0xa27700, 0xa2771c), (0xa27670, 0xa2767c), (0xa27688, 0xa276a4), (0xa276e4, 0xa276f0), (0xa2773c, 0xa27770),
    (0xa2764c, 0xa2765c), (0xa27430, 0xa2743c), (0xa2762c, 0xa2763c), (0xa2744c, 0xa27460), (0xa275d0, 0xa27534),
    (0xa27554, 0xa27574), (0xa27510, 0xa27534), (0xa275b4, 0xa275c0), (0xa274e0, 0xa274f8), (0xa27588, 0xa275a0),
    (0xa274b4, 0xa274c4), (0xa2744c, 0xa27494), (0xa2744c, 0xa27610), (0xa275e8, 0xa275f8), (0xa2744c, 0xa2747c),
    (0xa27798, 0xa277c8), (0xa2740c, 0xa2741c),
];

/// `media_format_response_option_label(kind, option, out, size)` (stdcall, ret 0x10): writes the label of a media story
/// response option ("Deny rumour", "Defend Player", "No Comment"...) from the 22-case table by story kind into the
/// output (`FN_LANGLIB_SPRINTF`), for the stories screen (0x742b3b, with 0xde1f64 and 0x7d0). A null output or a size
/// below 15: nothing.
/// Original: `media_format_response_option_label` (0x735160, media.cpp, stdcall).
pub(crate) unsafe extern "stdcall" fn media_format_response_option_label(kind: u32, option: u32, out: usize, size: u32) {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    if out == 0 || (size as i16) < 0xf {
        return;
    }
    let k = (kind as i16 as i32).wrapping_sub(3) as u32;
    let case = if k > 0x7f { 21 } else { read_u8(0x7356f4 + k as usize) as usize };
    let (um, dois) = PRESS_ANSWERS[case];
    let text = match option as i8 {
        1 => um,
        2 => dois,
        _ => 0xa27808,
    };
    format(out, text);
}

/// Staff record of id (0x6e bytes each in G_STAFF_TABLE).
pub(crate) unsafe fn media_staff_by_id(id: i32) -> usize {
    read_usize(G_STAFF_TABLE).wrapping_add((id as u32).wrapping_mul(staff::SIZE as u32) as usize)
}

/// Staff natural position mask (`staff_get_natural_position_mask`).
pub(crate) unsafe fn natural_position_mask(person: Staff) -> u32 {
    exe::staff_get_natural_position_mask(person)
}

/// STAFF_CONTRACT get_flags (`contract_flags`, contract +0x40).
pub(crate) unsafe fn media_contract_flags(c: usize) -> u32 {
    exe::staff_contract_get_flags(c)
}

/// STAFF_CONTRACT clear_flags (`exe::staff_contract_clear_flags`) on a contract.
pub(crate) unsafe fn clear_contract_flags(c: usize, marks: u32) {
    exe::staff_contract_clear_flags(c, marks);
}

/// Player's current reputation (+0xb of the player record at staff +0x61).
pub(crate) unsafe fn current_reputation(person: Staff) -> i16 {
    person.player().current_reputation()
}

/// The rehearsal of the comparer of `process_transfer_squad_reactions`: the copy runs without anything that allocates, sends news or requests a
/// transfer; when it reaches one of these, `MEDIA_REACTION_STOPPED` is set and it stops (the comparison then relies on
/// the original routine alone).
pub(crate) static MEDIA_REACTION_DRY_RUN: AtomicBool = AtomicBool::new(false);
pub(crate) static MEDIA_REACTION_STOPPED: AtomicBool = AtomicBool::new(false);

/// STAFF_CONTRACT set_flags; in the dry run, checks whether it would trigger a transfer request and returns true (stop)
/// if so.
pub(crate) unsafe fn set_contract_flags_or_stop(c: usize, marks: u32) -> bool {
    if MEDIA_REACTION_DRY_RUN.load(Relaxed) {
        MISS_TRAINING_DRY_RUN.store(true, Relaxed);
        MISS_TRAINING_DECISION.store(0, Relaxed);
        set_flags(c, marks);
        MISS_TRAINING_DRY_RUN.store(false, Relaxed);
        if MISS_TRAINING_DECISION.load(Relaxed) != 0 {
            MEDIA_REACTION_STOPPED.store(true, Relaxed);
        }
        return MEDIA_REACTION_STOPPED.load(Relaxed);
    }
    exe::staff_contract_set_flags(c, marks);
    false
}

/// The transfer-request decision of `exe::staff_contract_apply_event_flags` with the given `marcas` (no side effect: +0x45 is restored).
///
/// Jobs 0xb, 0xf and 0xd, excluding the manager and the assistant of the contract's club, morale (+0x44) non-negative,
/// without +0x49, wants to leave (`staff_criterion`, with the flags already set), no future transfer (`get_future_transfer`), without bits 1
/// and 8 of +0x4e, not in the free-transfer queue (`person_in_transfer_list`), and over 20 years old or reputation above 4250.
pub(crate) unsafe fn would_request_transfer(c: Contract, marks: u32) -> bool {
    let person = Staff(media_staff_by_id(read_i32(c.addr())));
    let function = person.job_for_club();
    if function != 0xb && function != 0xf && function != 0xd {
        return false;
    }
    let club = club_at(c.club() as i32 as isize).addr();
    for o in [0xcf, 0xd3] {
        let t = read_usize(club + o);
        if t != 0 && read_usize(c.addr()) == read_usize(t) {
            return false;
        }
    }
    if (c.morale() as i32) < 0 || c.leaving_on_bosman() != 0 {
        return false;
    }
    let before = c.grievances() as usize;
    c.set_grievances((before | marks as usize) as u32);
    let exit = exe::staff_contract_wants_to_leave(c) != 0;
    c.set_grievances((before) as u32);
    if !exit {
        return false;
    }
    if exe::transfer_manager_get_future_transfer(read_usize(G_TRANSFER_MANAGER), person, 0) != 0 || c.transfer_status() & 9 != 0 {
        return false;
    }
    if exe::transfer_manager_is_queued_for_free_transfer(read_usize(G_TRANSFER_MANAGER), person) != 0 {
        return false;
    }
    !(((person.age() as i8) as i32) <= 0x14 && current_reputation(person) <= 0x109a)
}

/// STAFF_CONTRACT apply_event_flags (`exe::staff_contract_apply_event_flags`); in the dry run stops first if the person would request a transfer.
pub(crate) unsafe fn apply_event_flags_or_stop(c: usize, marks: u32, person: Staff) -> bool {
    if MEDIA_REACTION_DRY_RUN.load(Relaxed) && would_request_transfer(Contract(c), marks) {
        MEDIA_REACTION_STOPPED.store(true, Relaxed);
        return true;
    }
    exe::staff_contract_apply_event_flags(c, marks, (person.addr()) as u32);
    false
}

/// STAFF_CONTRACT clear_grievances (`exe::staff_contract_clear_grievances`); in the dry run stops first if the transfer request would be withdrawn.
pub(crate) unsafe fn clear_grievances_or_stop(c: usize, queixas: u32) -> bool {
    let c = Contract(c);
    if MEDIA_REACTION_DRY_RUN.load(Relaxed) {
        let before = c.grievances() as usize;
        c.set_grievances((before & !(queixas as usize)) as u32);
        let retira = should_withdraw_transfer_request(c).is_some();
        c.set_grievances((before) as u32);
        if retira {
            MEDIA_REACTION_STOPPED.store(true, Relaxed);
            return true;
        }
    }
    exe::staff_contract_clear_grievances(c, queixas);
    false
}

/// Queues the signing celebration story (`queue_signing_celebration_story`); in the dry run stops instead.
pub(crate) unsafe fn signing_celebration_or_stop(this: usize, p: Staff, club: Club, kind: u32, porta_voz: usize) -> bool {
    if MEDIA_REACTION_DRY_RUN.load(Relaxed) {
        MEDIA_REACTION_STOPPED.store(true, Relaxed);
        return true;
    }
    exe::media_queue_signing_celebration_story(this, p, club, kind, 1, porta_voz);
    false
}

/// Picks the squad spokesman: among the club's 50 players other than p with reputation above 4250, the highest
/// random(reputation + 20 x (+0x5b + +0x59) +- age adjustment).
pub(crate) unsafe fn squad_spokesman(club: Club, p: Staff) -> usize {
    let (mut melhor, mut quem) = (0i32, 0usize);
    for j in 0..50usize {
        let m = Staff(club.squad(j));
        if m.is_null() || m.player().is_null() || m == p {
            continue;
        }
        let r = current_reputation(m);
        if r <= 0x109a {
            continue;
        }
        let mut x = (r as i32).wrapping_add(((m.professionalism() as i32) + (m.loyalty() as i32)) * 20);
        let age = (m.age() as i8) as i32;
        x += if age < 0x13 {
            -0x5dc
        } else if age < 0x17 {
            -0x2ee
        } else if age < 0x1c {
            -0xfa
        } else if age < 0x22 {
            0xfa
        } else {
            0
        };
        let s = friendly_random(x);
        if s > melhor {
            melhor = s;
            quem = m.addr();
        }
    }
    quem
}

/// `Media::process_transfer_squad_reactions(p, new, old, flag)`, at the end of each transfer
/// (TRANSFER_MANAGER::move_player_to_club, 0x8ca879): the squad reactions to the transfer. Only for a player
/// (`.player()`) aged 19 or more with reputation 4250.
///
/// (A) The media story at the front of the queue (0xbd0, `story_log_entry::SUBTYPE` = 0x25, new club with id 0x25;
/// never in practice): grievances in its person's contract. (B) In the new club's squad (50 slots `.squad()`), those
/// who have been there more than `staff::PRESSURE` + 15 days (`FN_DATE_DAYS_SINCE` of `staff::DATE_JOINED_CLUB`) and
/// have a contract: flag 0x800 with the same position turns into a grievance (`exe::staff_contract_apply_event_flags`
/// 0x80000000) and draws; 0x400 is cleared with a strong squad (`exe::database_count_club_squad` up to the limit by
/// reputation); with more than 2 in the position, the strong player may become a grievance or flag 0x200; grievance
/// `grievances::STAR_TEAMMATE_SOLD` is cleared (`exe::staff_contract_clear_grievances`) when someone bigger arrives. A
/// star signing (player's `.world_reputation()` above 6250): the supporters (+8 of the club's row in
/// [[`G_MANAGER_MANAGER`]], +500 up to 10000) and the celebration (`queue_signing_celebration_story`); if something
/// changed, draw(3) and the spokesman celebrate.
///
/// (C) In the old club's squad (with a league), with the club's strength and reputation (or the nation among the seven
/// `KEY_NATION_GREECE`, `KEY_NATION_SWEDEN`, `KEY_NATION_WALES`, `KEY_NATION_FINLAND`,
/// `KEY_NATION_REPUBLIC_OF_IRELAND`, `KEY_NATION_NORTHERN_IRELAND`, `KEY_NATION_AUSTRALIA`): grievances 0x40000000 /
/// 0x20000000 at the team mate leaving, morale (`contract::MORALE`) −25, flag 0x400, flags 0x200/0x800 and grievance
/// `grievances::SAME_POSITION_SIGNING` cleared; if something changed and the player was a star, the unsettled team mate
/// (`exe::media_queue_sale_unrest_story`).
/// Original: `Media::process_transfer_squad_reactions` (0x758200, media.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn process_transfer_squad_reactions(this: usize, p: usize, new: usize, old: usize, flag: u32) {
    let p = Staff(p);
    let old = Club(old);
    let new = Club(new);
    if p.is_null() || new.is_null() {
        return;
    }
    let sheet = p.player();
    if sheet.is_null() || ((p.age() as i8) as i32) < 0x13 || sheet.current_reputation() < 0x109a {
        return;
    }
    let mut changed = false;
    // (A) the media story at the front of the queue
    if read_i32(this + media_fields::STORY_LOG_COUNT) > 0 {
        let h = read_usize(this);
        if read_i32(h + story_log_entry::TYPE) == 0xbd0 && read_i16(h + story_log_entry::SUBTYPE) == 0x25 && read_i32(new.addr()) == 0x25 {
            let kind = read_u8(h + story_log_entry::RESPONSE);
            let id = read_i32(h + story_log_entry::PERSON_A);
            if id != -1 {
                let q = media_staff_by_id(id);
                let rp = current_reputation(p);
                if natural_position_mask(p) == natural_position_mask(Staff(q)) && (rp > 0x128e || rp as i32 - 0x5dc > current_reputation(Staff(q)) as i32) {
                    let c = media_contract_for_club(q, new);
                    if c != 0 {
                        covered!("cqa_13 media story");
                        changed = true;
                        if kind == 1 {
                            if apply_event_flags_or_stop(c, 0x8000000, Staff(0)) || apply_event_flags_or_stop(c, 0x80000000, p) {
                                return;
                            }
                        } else if kind == 2 {
                            if media_contract_flags(c) & 0x800 != 0
                                && (set_contract_flags_or_stop(c, 0x200) || apply_event_flags_or_stop(c, 0x80000000, p) || set_contract_flags_or_stop(c, 0x80))
                            {
                                return;
                            }
                        } else if friendly_random(read_i8_as_i32(q + staff::PROFESSIONALISM)) < friendly_random(10) {
                            if set_contract_flags_or_stop(c, 0x80) {
                                return;
                            }
                            if friendly_random(read_i8_as_i32(q + staff::PRESSURE)) == 0 && apply_event_flags_or_stop(c, 0x80000000, p) {
                                return;
                            }
                        }
                        if media_contract_flags(c) & 0x800 != 0 {
                            clear_contract_flags(c, 0x800);
                        }
                    }
                }
            }
        }
    }
    // (B) the new club’s squad
    let strength = exe::database_count_club_squad(new, 0, 0) as i8 as i32;
    let rn = new.reputation();
    let limit = if rn < 0x9c4 { 0x14 } else if rn < 0x1482 { 0x19 } else if rn >= 0x1c52 { 0x20 } else { 0x1e }; // cqa13: the strong squad limit
    let same = exe::club_count_squad_with_position_mask(new, natural_position_mask(p)) as i8 as i32;
    let days: unsafe extern "thiscall" fn(usize, u32, u32) -> i32 = core::mem::transmute(FN_DATE_DAYS_SINCE);
    let category: unsafe extern "stdcall" fn(usize, usize) -> u8 = core::mem::transmute(FN_CONTRACT_MANAGER_GET_DESERVED_SQUAD_STATUS);
    for j in 0..50usize {
        let m = new.squad(j);
        if m == 0 || read_usize(m + staff::PLAYER) == 0 || m == p.addr() {
            continue;
        }
        if days(G_CURRENT_DATE, read_usize(m + staff::DATE_JOINED_CLUB) as u32, read_usize(m + staff::DATE_JOINED_CLUB_LEAP_YEAR) as u32) <= read_i8_as_i32(m + staff::PRESSURE) + 0xf {
            continue;
        }
        let c = media_contract_for_club(m, new);
        if c == 0 {
            continue;
        }
        if media_contract_flags(c) & 0x800 != 0 && natural_position_mask(p) == natural_position_mask(Staff(m)) {
            clear_contract_flags(c, 0x800);
            if apply_event_flags_or_stop(c, 0x80000000, p) {
                return;
            }
            if friendly_random(read_i8_as_i32(m + staff::PRESSURE)) == 0 && set_contract_flags_or_stop(c, 0x200) {
                return;
            }
            if friendly_random(read_i8_as_i32(m + staff::PROFESSIONALISM)) == 0 && set_contract_flags_or_stop(c, 0x80) {
                return;
            }
        }
        if media_contract_flags(c) & 0x400 != 0 && strength >= limit {
            covered!("cqa_13 strong squad");
            clear_contract_flags(c, 0x400);
        }
        if same > 2 && media_contract_flags(c) & 0x400 == 0 && current_reputation(Staff(m)) > 0x109a && natural_position_mask(p) == natural_position_mask(Staff(m)) {
            let rp = current_reputation(p);
            if rp > 0x128e || rp as i32 - 0x5dc > new.reputation() as i32 {
                let a = read_i8_as_i32(m + staff::PRESSURE);
                if a < 0xf && read_i8_as_i32(m + staff::PROFESSIONALISM) < 0xf && a < same + 4 && read_i8_as_i32(m + staff::AMBITION) < same + 8 && friendly_random(a) < friendly_random(6) {
                    let parou = if category(m, c) == 1 || category(m, c) == 2 {
                        apply_event_flags_or_stop(c, 0x80000000, p)
                    } else {
                        set_contract_flags_or_stop(c, 0x200)
                    };
                    if parou {
                        return;
                    }
                }
            }
        }
        if read_i32(c + contract::GRIEVANCES) & (grievances::STAR_TEAMMATE_SOLD as i32) != 0 {
            let rp = current_reputation(p);
            if rp > 0x1482 || rp as i32 - 0x4e2 > new.reputation() as i32 {
                changed = true;
                if strength > 0x28 || friendly_random(read_i8_as_i32(m + staff::PRESSURE)) != 0 {
                    covered!("cqa_13 complaint cleared");
                    if clear_grievances_or_stop(c, 0x20000000) { // cqa13: someone bigger arrives
                        return;
                    }
                }
            }
        }
    }
    let sheet = p.player();
    if sheet.world_reputation() > 0x186a {
        let rp = sheet.current_reputation();
        if rp as i32 + 0x2ee > new.reputation() as i32 || rp > 0x222e {
            let row = read_usize(read_usize(G_MANAGER_MANAGER)).wrapping_add((read_i32(new.addr()) as u32).wrapping_mul(0x49) as usize);
            let x = read_i16(row + 8).wrapping_add(0x1f4); // cqa13: a torcida comemora
            let x = if x < 1 { 1 } else if x > 10000 { 10000 } else { x };
            covered!("cqa_13 goal_crowd_reaction celebrates");
            write_i16(row + 8, x);
            if signing_celebration_or_stop(this, p, new, 1, 0) {
                return;
            }
        }
    }
    if changed {
        let sheet = p.player();
        if sheet.world_reputation() > 0x186a
            && sheet.current_reputation() as i32 + 0x2ee > new.reputation() as i32
            && (p.professionalism() as i32) > 0xa
            && (p.loyalty() as i32) > 6
            && friendly_random(3) != 0
        {
            let who = squad_spokesman(new, p);
            if who != 0 && signing_celebration_or_stop(this, p, new, 2, who) {
                return;
            }
        }
    }
    // (C) the old club’s squad
    let mut changed = false;
    if old.is_null() || old.division().addr() == 0 {
        return;
    }
    if read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add(4 * read_usize(old.division().addr()))) == 0 {
        return;
    }
    let strength = exe::database_count_club_squad(old, 0, 0) as i8 as i32;
    let nation = old.nation().addr();
    let sete = nation != 0 && [KEY_NATION_GREECE, KEY_NATION_SWEDEN, KEY_NATION_WALES, KEY_NATION_FINLAND, KEY_NATION_REPUBLIC_OF_IRELAND, KEY_NATION_NORTHERN_IRELAND, KEY_NATION_AUSTRALIA].iter().any(|&k| read_usize(nation) == read_usize(k));
    let rv = old.reputation();
    let (lim1, lim2) = if sete || rv < 0x1482 {
        (0x19, 0x2d)
    } else if rv < 0x1c52 {
        (0x1e, 0x2d)
    } else {
        (0x23, 0x2e)
    };
    let same = exe::club_count_squad_with_position_mask(old, natural_position_mask(p)) as i8 as i32;
    for j in 0..50usize {
        let m = old.squad(j);
        if m == 0 || read_usize(m + staff::PLAYER) == 0 || m == p.addr() {
            continue;
        }
        let c = media_contract_for_club(m, old);
        if c == 0 {
            continue;
        }
        let mut q: i32 = if read_i32(c + contract::GRIEVANCES) != 0 { 3 } else { 0 };
        if media_contract_flags(c) != 0 {
            q += 1;
        }
        if read_i8_as_i32(c + contract::MORALE) < -0x19 {
            q += 1;
        }
        let q = q as i8 as i32;
        let mut queixa = 0u32; // 0x40000000 or 0x20000000 depending on the teammate’s exit
        let mut second = true;
        if flag as u8 != 0
            && media_contract_flags(c) & 0x200 == 0
            && media_contract_flags(c) & 0x800 == 0
            && read_i32(c + contract::GRIEVANCES) as u32 & grievances::SAME_POSITION_SIGNING == 0
            && (strength < 0x28 || same < 6)
            && (natural_position_mask(p) != natural_position_mask(Staff(m)) || same < 2)
        {
            let rp = current_reputation(p);
            if rp > 0x1e46 || rp > new.reputation().wrapping_sub(0x2ee) {
                let r = friendly_random(6);
                if read_i8_as_i32(m + staff::AMBITION) + q > r + 10 && read_i8_as_i32(c + contract::HAPPINESS) > 0x19 && current_reputation(Staff(m)) > 0x109a
                    && friendly_random(read_i8_as_i32(m + staff::PROFESSIONALISM)) < q + 5 && friendly_random(read_i8_as_i32(m + staff::PRESSURE)) == 0
                {
                    second = false;
                    queixa = if ((p.age() as i8) as i32) < 0x18 && p.player().world_reputation() < 0x128e { 0x40000000 } else { 0x20000000 };
                }
            }
        }
        if second
            && ((p.age() as i8) as i32) > 0x17
            && flag as u8 != 0
            && exe::staff_is_best_favoured_candidate(m, new, p) != 0
            && natural_position_mask(p) != natural_position_mask(Staff(m))
            && friendly_random(read_i8_as_i32(m + staff::PROFESSIONALISM)) < q + 5
        {
            let rp = current_reputation(p);
            if rp > 0x1e46 || rp > new.reputation().wrapping_sub(0x2ee) {
                queixa = 0x20000000;
            } else {
                covered!("cqa_13 morale drops");
                let x = read_i8_as_i32(c + contract::MORALE) - 0x19; // cqa13: the morale of the teammate drops
                write_i8(c + contract::MORALE, if x > 100 { 100 } else if x < -100 { -100 } else { x as i8 });
            }
        }
        if queixa != 0 {
            if apply_event_flags_or_stop(c, queixa, p) {
                return;
            }
            changed = true;
        }
        if read_i8_as_i32(m + staff::AGE) > 0x17 && media_contract_flags(c) & 0x400 == 0 && read_i8_as_i32(m + staff::AMBITION) > 0xf {
            let r = (friendly_random(10) as u8).wrapping_add(10) as i8;
            if read_i8(m + staff::DETERMINATION) > r && read_i8_as_i32(m + staff::PROFESSIONALISM) > 0xa && current_reputation(p) > 0x109a && current_reputation(Staff(m)) > 0x109a && strength < lim1 && set_contract_flags_or_stop(c, 0x400) {
                return;
            }
        }
        let equal = || natural_position_mask(p) == natural_position_mask(Staff(m));
        if (strength < lim2 || same < 2) && equal() && media_contract_flags(c) & 0x200 != 0 {
            clear_contract_flags(c, 0x200);
        }
        let remove_800 = if strength < lim2 {
            let r1 = friendly_random(p.pressure() as i32);
            (r1 > friendly_random(10) && equal()) || same < 2
        } else {
            same < 2
        };
        if remove_800 && media_contract_flags(c) & 0x800 != 0 {
            clear_contract_flags(c, 0x800);
        }
        if ((strength < lim2 && equal()) || same < 2) && read_i32(c + contract::GRIEVANCES) as u32 & grievances::SAME_POSITION_SIGNING != 0 && clear_grievances_or_stop(c, 0x80000000) {
            return;
        }
        if media_contract_flags(c) & 0x400 != 0 {
            if read_i32(c + contract::GRIEVANCES) as u32 & grievances::SAME_POSITION_SIGNING != 0 && clear_grievances_or_stop(c, 0x80000000) {
                return;
            }
            if media_contract_flags(c) & 0x800 != 0 {
                clear_contract_flags(c, 0x800);
            }
            if media_contract_flags(c) & 0x200 != 0 {
                clear_contract_flags(c, 0x200);
            }
        }
    }
    if !changed || ((p.age() as i8) as i32) >= 0x23 {
        return;
    }
    let sheet = p.player();
    if sheet.current_ability() > 0x64
        && sheet.world_reputation() > 0x186a
        && sheet.current_reputation() as i32 + 0x2ee > old.reputation() as i32
        && (p.professionalism() as i32) > 0xa
        && (p.loyalty() as i32) > 6
        && friendly_random(3) != 0
    {
        let who = squad_spokesman(old, p);
        if who != 0 {
            if MEDIA_REACTION_DRY_RUN.load(Relaxed) {
                MEDIA_REACTION_STOPPED.store(true, Relaxed);
                return;
            }
            exe::media_queue_sale_unrest_story(this, old, new, p, who);
        }
    }
}

/// `Media::queue_signing_celebration_story(p, club, kind, a, porta_voz)` (SEH frame for the local news item), called by
/// the transfer reactions (`process_transfer_squad_reactions`): news item 0xbe5 of the fans or a squad spokesman
/// celebrating the signing, to the club manager.
///
/// A player with `.nation()`, a current club (`.club_job()`) with a manager (`.manager()`) and `.stadium()`, a player
/// sheet (`.player()`); type 2 without a spokesman: nothing. The news item 0xbe5: the player (id and the three keys),
/// his club's id, draw(2), the outlet (`exe::media_pick_outlet_type_for_person`), the pundit
/// (`exe::punditlist_pick_random_pundit` with the club, the outlet and the nation `.nation()` or −1), the position mask
/// (`exe::formation_get_position_mask`), the type, the computer manager's response
/// (`exe::media_pick_ai_manager_response` with 0x82; 0 with a human manager), for type 2 the spokesman (id and keys),
/// the club's reputation above 7250, the manager (id and keys) and `a`; it goes to the manager of the player's club
/// (`exe::news_send_to_club_manager`).
/// Original: `Media::queue_signing_celebration_story` (0x75b6e0, media.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn queue_signing_celebration_story(this: usize, p: usize, club: usize, kind: u32, a: u32, porta_voz: usize) {
    let p = Staff(p);
    let club = Club(club);
    if p.is_null() || p.nation().is_null() {
        return;
    }
    let current = p.club_job();
    if current.is_null() || current.manager().addr() == 0 || current.stadium().addr() == 0 || p.player().is_null() {
        return;
    }
    if porta_voz == 0 && kind as u8 == 2 {
        return;
    }
    covered!("cqa_13 celebration news");
    let mut local = [0u32; 0x3a]; // the local news item (0xe0 bytes)
    let nt = local.as_mut_ptr() as usize;
    exe::new_newsitem(nt, 0xbe5, 0);
    exe::newsitem_set_slot(nt, 0, read_usize(p.addr()) as u32);
    for k in 1..4usize {
        exe::newsitem_set_slot(nt, k as i8, read_usize(read_usize(p.addr() + staff::FIRST_NAME * k) + names::ID) as u32);
    }
    exe::newsitem_set_slot(nt, 4, read_usize(p.club_job().addr()) as u32);
    exe::newsitem_set_slot(nt, 5, friendly_random(2) as u32);
    let v = exe::media_pick_outlet_type_for_person(p);
    exe::newsitem_set_slot(nt, 6, v);
    let nation = club.nation().addr();
    exe::newsitem_set_slot(nt, 7, exe::punditlist_pick_random_pundit(read_usize(G_PUNDIT_LIST), club, v, if nation != 0 { read_i32(nation) } else { -1 }) as u32);
    exe::newsitem_set_slot(nt, 8, exe::formation_get_position_mask(p.player()) as i16 as i32 as u32);
    exe::newsitem_set_slot(nt, 9, kind as u8 as i8 as i32 as u32);
    let mut r = 0u32;
    if exe::human_manager_is_human_club(p.club_job(), 0, 1, 0, 0) == 0 {
        r = exe::media_pick_ai_manager_response(this, p.club_job().manager().addr(), p, 0x82);
    }
    exe::newsitem_set_slot(nt, 10, r);
    let mut k: i8 = 0xb;
    if kind as u8 == 2 {
        exe::newsitem_set_slot(nt, 0xb, read_usize(porta_voz) as u32);
        for j in 1..4usize {
            exe::newsitem_set_slot(nt, 0xb + j as i8, read_usize(read_usize(porta_voz + 4 * j) + names::ID) as u32);
        }
        k = 0xf;
    }
    exe::newsitem_set_slot(nt, k, (club.reputation() > 0x1c52) as u32);
    let t = p.club_job().manager().addr();
    exe::newsitem_set_slot(nt, k + 1, read_usize(t) as u32);
    for j in 1..4usize {
        exe::newsitem_set_slot(nt, k + 1 + j as i8, read_usize(read_usize(t + 4 * j) + names::ID) as u32);
    }
    // simplification: the original pushes the index in a dword with uninitialized upper bytes; 0x785790 reads the char
    exe::newsitem_set_slot(nt, k + 5, a as u8 as i8 as i32 as u32);
    exe::news_send_to_club_manager(read_usize(G_NEWS), nt, p.club_job());
}

// simplification: the news item goes to the manager’s inbox (allocates) and draws: original only; the copy carries the branch.

/// `Media::queue_sale_unrest_story(old, new, p, teammate)` (SEH frame for the local news item), called by the transfer
/// reactions (`process_transfer_squad_reactions`): news item 0xbe4 of the team mate unhappy at the sale, to the old
/// club's manager.
///
/// An old club with a manager (`.manager()`), not a national side (`is_national_team`), a team mate and a player, each
/// with a player sheet (`.player()`). The news item 0xbe4: the manager, the team mate and the player (id and the three
/// keys of each), the ids of the two clubs, draw(2) (+2 if the team mate's `.professionalism()` is not above draw(5) +
/// 10), the outlet (`exe::media_pick_outlet_type_for_club`), the pundit (`exe::punditlist_pick_random_pundit` with the
/// nation `.nation()` or −1) and 2; it goes to the old club's manager (`exe::news_send_to_club_manager`).
/// Original: `Media::queue_sale_unrest_story` (0x75cfc0, media.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn queue_sale_unrest_story(_this: usize, old: usize, new: usize, p: usize, teammate: usize) {
    let p = Staff(p);
    let teammate = Staff(teammate);
    let old = Club(old);
    if old.is_null() || old.manager().addr() == 0 || is_national_team(old.addr()) != 0 {
        return;
    }
    if teammate.is_null() || teammate.player().is_null() || p.is_null() || p.player().is_null() {
        return;
    }
    covered!("cqa_13 unsettling news");
    let mut local = [0u32; 0x3a];
    let nt = local.as_mut_ptr() as usize;
    exe::new_newsitem(nt, 0xbe4, 0);
    let mut k: i8 = 0;
    for quem in [old.manager().addr(), teammate.addr(), p.addr()] {
        exe::newsitem_set_slot(nt, k, read_usize(quem) as u32);
        for j in 1..4usize {
            exe::newsitem_set_slot(nt, k + j as i8, read_usize(read_usize(quem + 4 * j) + names::ID) as u32);
        }
        k += 4;
    }
    exe::newsitem_set_slot(nt, 0xc, read_usize(old.addr()) as u32);
    exe::newsitem_set_slot(nt, 0xd, read_usize(new) as u32);
    let r = friendly_random(5);
    let s = if (teammate.professionalism() as i32) > r + 10 { friendly_random(2) } else { friendly_random(2) + 2 };
    exe::newsitem_set_slot(nt, 0xe, s as u32);
    let v = exe::media_pick_outlet_type_for_club(old);
    exe::newsitem_set_slot(nt, 0xf, v);
    let nation = old.nation().addr();
    exe::newsitem_set_slot(nt, 0x10, exe::punditlist_pick_random_pundit(read_usize(G_PUNDIT_LIST), old, v, if nation != 0 { read_i32(nation) } else { -1 }) as u32);
    exe::newsitem_set_slot(nt, 0x11, 2);
    exe::news_send_to_club_manager(read_usize(G_NEWS), nt, old);
}

// simplification: the news item goes to the manager’s inbox (allocates) and draws: original only; the copy carries the branch.

/// True if the date (+4) of a regen queue entry is before today.
pub(crate) unsafe fn is_regen_entry_due(e: usize) -> bool {
    exe::date_operator_3c(e + 4, read_usize(G_CURRENT_DATE) as u32, read_usize(G_CURRENT_DATE_LEAP) as u32) != 0 // cpw10: the entry is due
}

/// One rating of the rebuilt coach (`process_regen_queue`): max(pow(+0x22, 0x968950) x factor, record value v) x k, capped and
/// truncated.
pub(crate) unsafe fn rebuilt_coach_rating(person: Staff, v: i16, factor: Option<usize>, k: usize, ceiling: usize) -> u16 {
    let mut p = game_pow(person.int_apps() as f64, read_f64(rdata::F64_2));
    if let Some(f) = factor {
        p *= read_f64(f);
    }
    let v = v as f64;
    let m = if p > v { p } else { v };
    let mk = m * read_f64(k);
    let t = read_f64(ceiling);
    ftol(if !(mk >= t) { mk } else { t }) as u16
}

/// The post of the rebuilt coach at his AI club (0x7a6757..0x7a68d8): coach in empty coach slots or assistant, by his
/// reputation against the club's.
///
/// With the player's reputation (+0xb of the player sheet) below the club's (+0x80) times 0x968968 and fewer than 5
/// coaches (`database_count_club_coaches`): he takes the empty coach slots (+0x19f, 5) (post 0xf); with no slot, assistant (+0xd3, post 0xd)
/// if the club has none (`database_get_club_assistant`).
///
/// Otherwise, below the club's times 0x969040, assistant in the same way.
pub(crate) unsafe fn place_coach_at_ai_club(s: Staff) {
    let club = s.club_job();
    if club.is_null() {
        return;
    }
    if exe::human_manager_is_human_club(club, 1, 1, 0, 0) != 0 {
        return;
    }
    let rep = |k: usize| {
        let f = s.player().current_reputation() as f64;
        let c = s.club_job().reputation() as f64 * read_f64(k);
        c > f
    };
    if rep(0x968968) && (exe::database_count_club_coaches(s.club_job()) as i8) < 5 {
        for k in 0..5usize {
            let v = s.club_job().addr() + club::COACHES + 4 * k;
            if read_usize(v) == 0 {
                write_usize(v, s.addr());
                s.set_job_for_club(job_kind::PLAYER_COACH);
                // fix (DEFEITOS_DO_ORIGINAL 0x7a65d0, docs/COMISSAO_REPETIDA.md): the original has no break and puts
                // the player-coach in every empty coach slot
                if (k + 1..5).any(|j| read_usize(s.club_job().addr() + club::COACHES + 4 * j) == 0) {
                    fixed!("0x7a65d0", "player-coach {:#x} in one empty coach slot only", s.addr());
                }
                break;
            }
        }
        if s.job_for_club() == job_kind::PLAYER_COACH || exe::database_get_club_assistant(s.club_job()) != 0 {
            return;
        }
        s.club_job().set_assistant_manager(s.addr());
        s.set_job_for_club(job_kind::PLAYER_ASSISTANT_MANAGER);
        return;
    }
    if !rep(0x969040) || exe::database_get_club_assistant(s.club_job()) != 0 {
        return;
    }
    s.club_job().set_assistant_manager(s.addr());
    s.set_job_for_club(job_kind::PLAYER_ASSISTANT_MANAGER);
}

/// Media outlet code for big clubs from a random(100) value (6, 3, 5, 2, 0 or 1) [inference: "veiculo" = media outlet].
pub(crate) fn big_club_outlet(al: i8) -> u32 {
    if al == 0 {
        6
    } else if al < 8 {
        3
    } else if al < 0xf {
        5
    } else if al < 0x28 {
        2
    } else {
        (al >= 0x3c) as u32
    }
}

/// Media outlet code for smaller clubs: random(4) 0..2 gives 2, else 4 [inference].
pub(crate) unsafe fn small_club_outlet() -> u32 {
    let r = friendly_random(4);
    if (0..=2).contains(&r) {
        2
    } else {
        4
    }
}

/// club reputation above 6250: outlet 0 to 6 from random(100); otherwise 2 or 4 from random(4)
/// Original: `media_pick_outlet_type_for_club` (0x757f30, media.cpp, cdecl).
pub(crate) unsafe extern "C" fn media_pick_outlet_type_for_club(club: usize) -> u32 {
    let club = Club(club);
    if club.reputation() > 0x186a {
        big_club_outlet(friendly_random(100) as u8 as i8)
    } else {
        small_club_outlet()
    }
}

/// `media_pick_outlet_type_for_person(person)` (cdecl): picks the media outlet type like the club version does, but
/// from the player's reputation (`.current_reputation()` of the player sheet `.player()`).
///
/// Used by the player's stories (`exe::media_create_player_media_story`): the outburst, the praise, wanting to play,
/// and the signing celebration (`queue_signing_celebration_story`, in transfers).
/// Original: `media_pick_outlet_type_for_person` (0x757fa0, media.cpp, cdecl).
pub(crate) unsafe extern "C" fn media_pick_outlet_type_for_person(person: usize) -> u32 {
    let person = Staff(person);
    if person.player().current_reputation() > 0x186a {
        big_club_outlet(friendly_random(100) as u8 as i8)
    } else {
        small_club_outlet()
    }
}

/// The club's row in the manager manager table ([[G_MANAGER_MANAGER]] + id x 0x49; +6 board confidence, +8 fan
/// confidence).
pub(crate) unsafe fn manager_manager_row(club: Club) -> usize {
    read_usize(read_usize(G_MANAGER_MANAGER)).wrapping_add((read_i32(club.addr()) as usize).wrapping_mul(0x49))
}

/// Dampens a confidence change: halved drop / doubled rise for a favoured manager, the reverse for a disliked one;
/// beyond +-1000 the excess counts 0.2.
pub(crate) unsafe fn damp_confidence_change(v: i32, gosta: bool, not_likes: bool) -> i16 {
    let mut v = v;
    if gosta {
        let x = v as i16 as f64;
        v = if (v as i16) < 0 { ftol(x * read_f64(rdata::F64_0_5)) } else { ftol(x + x) };
    } else if not_likes {
        let x = v as i16 as f64;
        v = if (v as i16) > 0 { ftol(x * read_f64(rdata::F64_0_5)) } else { ftol(x + x) };
    }
    let x = v as i16 as i32;
    if x < -1000 {
        v = ftol((x + 1000) as f64 * read_f64(rdata::F64_0_2) - read_f64(rdata::F64_1000));
    } else if x > 1000 {
        v = ftol((x - 1000) as f64 * read_f64(rdata::F64_0_2) + read_f64(rdata::F64_1000));
    }
    v as i16
}

/// The change in the fans' confidence (`adjust_supporter_confidence`) toward a target.
///
/// conf = the row's +8 (0 without a club); d = target − trunc((conf − 5000) × −0.05) (16 bits); v = trunc(d × 0.75);
/// the manager (+0xcf) being favoured (`favourite_of`) or disliked (`rejected_by`) by the club dampens it. Both lookups are pure.
pub(crate) unsafe fn fan_confidence_change(club: Club, target: u32) -> i16 {
    let conf = if !club.is_null() { read_i16(manager_manager_row(club) + 8) as i32 } else { 0 };
    let t = ftol((conf - 5000) as f64 * read_f64(rdata::F64_NEG_0_05));
    let d = (target as i32).wrapping_sub(t) as i16;
    let v = ftol(d as f64 * read_f64(rdata::F64_0_75));
    let manager = club.manager().addr();
    let fav = exe::club_favours_staff(manager, club) != 0;
    let rej = !fav && exe::club_dislikes_staff(manager, club) != 0;
    damp_confidence_change(v, fav, rej)
}

/// Board confidence change (`adjust_board_confidence`) toward a target, from the row's +6 and the chairman liking or disliking the
/// manager.
pub(crate) unsafe fn board_confidence_change(club: Club, target: u32) -> i16 {
    let conf = if !club.is_null() { read_i16(manager_manager_row(club) + 6) as i32 } else { 0 };
    let s = ((conf - 6000) / 20).wrapping_add(target as i32) as i16;
    let v = ftol(s as f64 * read_f64(rdata::F64_0_75));
    let (tecnico, presidente) = (club.manager().addr(), club.chairman().addr());
    let g = exe::staff_is_favoured_by(tecnico, presidente) != 0;
    let n = !g && exe::staff_is_disliked_by(tecnico, presidente) != 0;
    damp_confidence_change(v, g, n)
}

/// Adds v to a confidence word, clamped to 1..10000.
pub(crate) unsafe fn add_clamped_confidence(p: usize, v: i16) {
    let x = read_i16(p).wrapping_add(v);
    write_i16(p, x.clamp(1, 10000));
}

/// `Media::adjust_supporter_confidence(club, sujeito, topic, target, variant)` (SEH frame without a destructor): adds
/// the change to the supporters' confidence (+8 of the club's row in [[0xb67a44]], kept between 1 and 10000): the
/// target minus the current confidence, × 0.75, damped by a favoured or rejected manager and beyond ±1000 (see
/// `fan_confidence_change`).
///
/// Beyond ±500, news item 0xbe0 (local) to the club's manager (`exe::news_send_to_club_manager`): 0 = 0, 1 = topic, 2 =
/// variant, 3 = draw(4), 4 = club id, 5 = the degree (5 below −750, 4 negative, 3 up to 750, 2 above), 6..9 the
/// manager; with a `sujeito`, 10..13 the `sujeito` and 14 = 6 favoured, 7 rejected, 8 neither; then −1, the new
/// confidence and 0.
/// Original: `Media::adjust_supporter_confidence` (0x738340, media.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn adjust_supporter_confidence(_this: usize, club: usize, sujeito: usize, topic: u32, target: u32, variant: u32) {
    let club = Club(club);
    let v = fan_confidence_change(club, target);
    covered!("cpo_5 goal_crowd_reaction");
    if !club.is_null() {
        add_clamped_confidence(manager_manager_row(club) + 8, v);
    }
    if (-500..=500).contains(&v) {
        return;
    }
    let write: unsafe extern "thiscall" fn(usize, i8, u32) -> u32 = core::mem::transmute(FN_NEWSITEM_SET_SLOT);
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xbe0, 0);
    write(n, 0, 0);
    write(n, 1, topic as i16 as i32 as u32);
    write(n, 2, variant as i8 as i32 as u32);
    let s = exe::utils_random(4);
    write(n, 3, s as u32);
    write(n, 4, read_usize(club.addr()) as u32);
    let grau = if v < -750 { 5 } else if v < 0 { 4 } else if v > 750 { 2 } else { 3 };
    write(n, 5, grau);
    set_person_name_slots(write, n, 6, club.manager().addr());
    let b: i8 = if sujeito != 0 {
        set_person_name_slots(write, n, 10, sujeito);
        let r = if exe::club_favours_staff(sujeito, club) != 0 {
            6
        } else if exe::club_dislikes_staff(sujeito, club) != 0 {
            7
        } else {
            8
        };
        write(n, 14, r);
        0xf
    } else {
        write(n, 10, u32::MAX);
        0xb
    };
    write(n, b, u32::MAX);
    let conf = if !club.is_null() { read_i16(manager_manager_row(club) + 8) as i32 } else { 0 };
    write(n, b + 1, conf as u32);
    write(n, b + 2, 0);
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
}

/// `Media::adjust_board_confidence(club, sujeito, topic, target, variant, sexto)` (SEH frame without a destructor):
/// adds the change to the board's confidence (+6 of the club's row, kept between 1 and 10000): (confidence − 6000)/20 +
/// target, × 0.75, damped by a chairman who likes or dislikes the manager and beyond ±1000 (see
/// `board_confidence_change`).
///
/// Beyond ±500, news item 0xbe0 (local) to the club's manager (`exe::news_send_to_club_manager`): 0 = 1, 1 = topic, 2 =
/// variant, 3 = draw(4), 4 = club id, 5 = the degree (5 below −750 with confidence below 4500; 9 when negative with
/// confidence above 6250, otherwise 4; 2 above 750 with confidence above 6250, otherwise 3), 6..9 the manager; with a
/// `sujeito` 10..13 and 14 = 6/7/8 (the chairman likes, dislikes, neither); then the chairman (or −1), the new
/// confidence, the `sexto` (with it 1 and the word `board_record::EXPECTATION_FLAGS`), and the `sujeito`'s flags:
/// contract `.squad_status()` 0x10/0x20 above 25 years old, average rating above the league average × 5, `.loyalty()`
/// and `.professionalism()` above 14, more than 1500 days at the club, value (`FN_CONTRACT_MANAGER_CALC_PLAYER_VALUE`)
/// above 4,500,000 and reputation (+5 of the sheet) above 140.
/// Original: `Media::adjust_board_confidence` (0x7386f0, media.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn adjust_board_confidence(_this: usize, club: usize, sujeito: usize, topic: u32, target: u32, variant: u32, sexto: u32) {
    let sujeito = Staff(sujeito);
    let club = Club(club);
    let v = board_confidence_change(club, target);
    covered!("cpo_5 board");
    if !club.is_null() {
        add_clamped_confidence(manager_manager_row(club) + 6, v);
    }
    if (-500..=500).contains(&v) {
        return;
    }
    covered!("cpo_5 board news");
    let write: unsafe extern "thiscall" fn(usize, i8, u32) -> u32 = core::mem::transmute(FN_NEWSITEM_SET_SLOT);
    let value: unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, u32) -> i32 = core::mem::transmute(FN_CONTRACT_MANAGER_CALC_PLAYER_VALUE);
    let conf = || if !club.is_null() { read_i16(manager_manager_row(club) + 6) } else { 0 };
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xbe0, 0);
    write(n, 0, 1);
    write(n, 1, topic as i16 as i32 as u32);
    write(n, 2, variant as i8 as i32 as u32);
    let s = exe::utils_random(4);
    write(n, 3, s as u32);
    write(n, 4, read_usize(club.addr()) as u32);
    let grau = if v < -750 && (club.is_null() || conf() < 4500) {
        5
    } else if v < 0 {
        if !club.is_null() && conf() > 6250 { 9 } else { 4 }
    } else if v > 750 && !club.is_null() && conf() > 6250 {
        2
    } else {
        3
    };
    write(n, 5, grau);
    set_person_name_slots(write, n, 6, club.manager().addr());
    let mut b: i8 = if !sujeito.is_null() {
        set_person_name_slots(write, n, 10, sujeito.addr());
        let chairman = club.chairman().addr();
        let r = if exe::staff_is_favoured_by(sujeito, chairman) != 0 {
            6
        } else if exe::staff_is_disliked_by(sujeito, chairman) != 0 {
            7
        } else {
            8
        };
        write(n, 14, r);
        0xf
    } else {
        write(n, 10, u32::MAX);
        0xb
    };
    let chairman = club.chairman().addr();
    if chairman != 0 {
        set_person_name_slots(write, n, b, chairman);
        b += 4;
    } else {
        write(n, b, u32::MAX);
        b += 1;
    }
    write(n, b, conf() as i32 as u32);
    b += 1;
    if sexto != 0 {
        write(n, b, 1);
        let w = if !club.is_null() { read_i16(manager_manager_row(club) + board_record::EXPECTATION_FLAGS) } else { 0 };
        write(n, b + 1, w as i32 as u32);
        b += 2;
    } else {
        write(n, b, 0);
        b += 1;
    }
    // the subject’s marks
    let mut m = 0u32;
    if !sujeito.is_null() && !sujeito.player().is_null() {
        let c = Contract(exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), sujeito));
        if !c.is_null() && ((sujeito.age() as i8) as i32) > 0x19 {
            let t = c.squad_status() & 0xf0;
            if t == 0x20 || t == 0x10 {
                m = 1;
            }
        }
    }
    write(n, b, m);
    b += 1;
    let mut m = 0u32;
    if !sujeito.is_null() && !sujeito.player().is_null() {
        let base = read_usize(G_PLAYER_STATS);
        let notes = (exe::playerstats_get_recent_form(base, sujeito.player()) as i32) as i8 as f64;
        let base = read_usize(G_PLAYER_STATS);
        let y = read_f64(base + player_stats_fields::RATED_COUNT);
        let c0 = read_f64(rdata::F64_0);
        let average = if !(y < c0 || y > c0) { read_f64(rdata::F64_6_8) } else { read_f64(base + player_stats_fields::RATING_SUM) / y }; // no matches: 6.8;
        if notes > average * read_f64(rdata::F64_5) {
            m = 1;
        }
    }
    write(n, b, m);
    b += 1;
    write(n, b, (!sujeito.is_null() && (sujeito.loyalty() as i32) > 0xe) as u32);
    b += 1;
    write(n, b, (!sujeito.is_null() && (sujeito.professionalism() as i32) > 0xe) as u32);
    b += 1;
    let days = !sujeito.is_null() && exe::date_days_since(G_CURRENT_DATE, sujeito.date_joined_club() as u32, sujeito.date_joined_club_leap_year() as u32) > 0x5dc;
    write(n, b, days as u32);
    b += 1;
    let caro = !sujeito.is_null() && value(read_usize(G_CONTRACT_MANAGER), sujeito.addr(), club.addr(), 0, u32::MAX, 0) > 0x44aa20;
    write(n, b, caro as u32);
    b += 1;
    let injury_word_0c = !sujeito.is_null() && !sujeito.player().is_null() && read_i16(sujeito.player().addr() + 5) > 0x8c;
    write(n, b, injury_word_0c as u32);
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
}

pub(crate) type NewsWriteFn = unsafe extern "thiscall" fn(usize, i8, u32) -> u32;

/// Writes a person's id and three keys (+0x33 of +4, +8, +0xc) into news slots from k; the +0xc one may be missing (-1)
/// when optional.
pub(crate) unsafe fn set_person_slots_optional(write: NewsWriteFn, n: usize, k: i8, p: Staff, opcional: bool) {
    write(n, k, read_usize(p.addr()) as u32);
    write(n, k + 1, read_usize(p.first_name() + names::ID) as u32);
    write(n, k + 2, read_usize(p.second_name() + names::ID) as u32);
    let q = p.common_name();
    write(n, k + 3, if opcional && q == 0 { u32::MAX } else { read_usize(q + names::ID) as u32 });
}

/// Returns the NEWSITEM constructor (`construct_news_item`) and set_slot (`set_news_field`) function pointers.
pub(crate) unsafe fn news_item_fns() -> (unsafe extern "thiscall" fn(usize, u32, u32) -> usize, NewsWriteFn) {
    (core::mem::transmute(FN_NEWSITEM_NEWSITEM), core::mem::transmute(FN_NEWSITEM_SET_SLOT))
}

/// Days from the person's date at +0x3e/+0x42 to today (Date days_since).
pub(crate) unsafe fn days_since_arrival(p: Staff) -> i32 {
    exe::date_days_since(G_CURRENT_DATE, p.date_joined_club() as u32, p.date_joined_club_leap_year() as u32)
}

/// O sorteio da gratidão pelo tipo (índices da tabela de bytes 0x732fcc, saltos 0x732fb4): 0 os tipos 0, 6, 14 e 17; 1
/// os 2 e 30 (sorteio(2)); 2 os 4, 9, 33, 34 e 37 (sorteio(3)); 3 os 5 e 7 (sorteio(4)); o resto 0.
pub(crate) const GRATITUDE_DRAW_CASE: [u8; 0x26] = [0, 5, 1, 5, 2, 3, 0, 3, 5, 2, 5, 5, 5, 4, 0, 5, 5, 0, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 1, 5, 5, 2, 2, 4, 5, 2];

/// `Media::queue_player_gratitude_news(player, club, kind, variant)` (SEH frame without a destructor): posts news item
/// 0xbda of the player's gratitude to the manager.
///
/// With a player with a sheet (`.player()`), a club with a manager (`.manager()`) and his contract with the club
/// (`exe::contract_manager_get_contract_for_club`), news item 0xbda (local) to the manager
/// (`exe::news_send_to_club_manager`): 0..3 the player (3 = −1 without +0xc), 4 = club id, 5 = the type, 6 = the
/// variant, 7 = the type's draw, 8..0xb the manager, 0xc = 0x420e9, 0xd..0x10 the assistant (`.assistant_manager()`) or
/// −1. The type: if the player is on the media list (this +0/`media_fields::STORY_LOG_COUNT`, 0x17 bytes, id at
/// `story_log_entry::PERSON_A` and flag 2 at `story_log_entry::RESPONSE`) or the contract has 0x2000 or 8 in
/// `contract::GRIEVANCES`, types 0, 2, 4, 7, 9, 0xe and 0x23 become 0x12 (`.temperament()` ≥ draw(10)) or 0x21; injured
/// (`exe::injury_get_player_injury`): 0xc. For types 0, 6, 14 and 17: with the sheet's `.work_rate()` below 10, draw(3)
/// + 2; otherwise draw(5), and 0 or 1 raises the sheet's `player_sheet::WORK_RATE` (up to 20).
/// Original: `Media::queue_player_gratitude_news` (0x732c80, media.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn queue_player_gratitude_news(this: usize, player: usize, club: usize, kind: u32, variant: u32) {
    let player = Staff(player);
    let club = Club(club);
    if player.is_null() || player.player().is_null() || club.is_null() || club.manager().addr() == 0 {
        return;
    }
    let contract = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), player, club));
    if contract.is_null() {
        return;
    }
    covered!("cpo_7 gratitude");
    let (construir, gravar) = news_item_fns();
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    construir(n, 0xbda, 0);
    set_person_slots_optional(gravar, n, 0, player, true);
    gravar(n, 4, read_usize(club.addr()) as u32);
    // the media list (this +0, count at +8)
    let mut in_list = false;
    for i in 0..read_i32(this + media_fields::STORY_LOG_COUNT).max(0) as usize {
        let e = read_usize(this) + i * 0x17;
        if read_usize(e + story_log_entry::PERSON_A) == read_usize(player.addr()) && *((e + story_log_entry::RESPONSE) as *const u8) == 2 {
            in_list = true;
            break;
        }
    }
    let f45 = contract.grievances() as usize;
    let mut t = kind;
    if in_list || f45 & 0x2000 != 0 || f45 & 8 != 0 {
        if [0xe, 0, 2, 9, 0x23, 4, 7].contains(&(kind as i16)) {
            covered!("cpo_7 gratitude type");
            let s = exe::utils_random(10);
            t = if (player.temperament() as i32) >= s { 0x12 } else { 0x21 };
        }
    }
    if (exe::injury_get_player_injury(read_usize(G_INJURY), player) as u32) != 0 {
        t = 0xc;
    }
    let t = t as i16 as i32;
    gravar(n, 5, t as u32);
    gravar(n, 6, variant as i8 as i32 as u32);
    let v = match if (t as u32) <= 0x25 { GRATITUDE_DRAW_CASE[t as usize] } else { 5 } {
        0 => {
            let sheet = player.player();
            if !sheet.is_null() && (sheet.work_rate() as i32) < 10 {
                (exe::utils_random(3) as u8).wrapping_add(2) as i8 as i32
            } else {
                let s = exe::utils_random(5);
                if s == 0 || s == 1 {
                    let sheet = player.player();
                    if !sheet.is_null() && (sheet.work_rate() as i32) < 0x14 {
                        covered!("cpo_7 gratitude rises");
                        *((sheet.addr() + player_sheet::WORK_RATE) as *mut u8) += 1;
                    }
                }
                s
            }
        }
        1 => exe::utils_random(2),
        2 => {
            covered!("cpo_7 gratitude draw 3");
            exe::utils_random(3)
        }
        3 => exe::utils_random(4),
        _ => 0,
    };
    gravar(n, 7, v as u32);
    let manager = club.manager().addr();
    set_person_slots_optional(gravar, n, 8, Staff(manager), false);
    gravar(n, 0xc, 0x420e9);
    let auxiliar = club.assistant_manager();
    if auxiliar != 0 {
        set_person_slots_optional(gravar, n, 0xd, Staff(auxiliar), false);
    } else {
        gravar(n, 0xd, u32::MAX);
    }
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
}

/// `Media::post_player_backing_request_news(player, club, kind, quarto)` (SEH frame without a destructor): for a human
/// club, posts news item 0xbcf of the player asking for backing to the manager.
///
/// With a player with a sheet (`.player()`) and a human club (`exe::human_manager_is_human_club`), news item 0xbcf
/// (local) to the club's manager (`exe::news_send_to_club_manager`): 0..3 the player (3 = −1 without +0xc), 4 = club
/// id, 5/6 = (1, ·) with reputation (`.current_reputation()` of the sheet) above 4250, otherwise (2, ·): the second is
/// 1 if (`.ambition()` > 15 and `.temperament()` < 6, or `.professionalism()` < 10 and `.loyalty()` < 6 in the lower
/// band), 3 if the type is 0x20, 1 or 0x1e with `.loyalty()` > 15, `.professionalism()` > 10 and more than 210 days at
/// the club, otherwise 2; 7 = type, 8 = `quarto`, 9 = transfer listed (`exe::staff_is_transfer_listed_or_requested`).
/// Original: `Media::post_player_backing_request_news` (0x743370, media.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn post_player_backing_request_news(_this: usize, player: usize, club: usize, kind: u32, quarto: u32) {
    let player = Staff(player);
    if player.is_null() || player.player().is_null() || club == 0 {
        return;
    }
    if exe::human_manager_is_human_club(club, 0, 1, 0, 0) == 0 {
        return;
    }
    covered!("cpo_7 request for support");
    let (construir, gravar) = news_item_fns();
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    construir(n, 0xbcf, 0);
    set_person_slots_optional(gravar, n, 0, player, true);
    gravar(n, 4, read_usize(club) as u32);
    let t = kind as u8;
    let target = t == 0x20 || t == 1 || t == 0x1e;
    let (a, b): (i32, i32) = if player.player().current_reputation() > 0x109a {
        if (player.ambition() as i32) > 0xf && (player.temperament() as i32) < 6 {
            (1, 1)
        } else if target && (player.loyalty() as i32) > 0xf && (player.professionalism() as i32) > 0xa && days_since_arrival(player) > 0xd2 {
            (1, 3)
        } else {
            (1, 2)
        }
    } else if (player.professionalism() as i32) < 0xa && (player.loyalty() as i32) < 6 {
        (2, 1)
    } else if target && (player.loyalty() as i32) > 0xf && (player.professionalism() as i32) > 0xa && days_since_arrival(player) > 0xd2 {
        (2, 3)
    } else {
        (2, 2)
    };
    gravar(n, 5, a as u32);
    gravar(n, 6, b as u32);
    gravar(n, 7, t as i8 as i32 as u32);
    gravar(n, 8, quarto as i16 as i32 as u32);
    gravar(n, 9, (exe::staff_is_transfer_listed_or_requested(player, 0) != 0) as u32);
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
}

/// `Media::post_player_criticism_reaction_news(player, club, topic, reply)` (SEH frame without a destructor): posts
/// news item 0xbdc of the player's reaction to criticism, delivered to the managers of the interested clubs.
///
/// With a player with a sheet, a club with a manager and the contract (`exe::contract_manager_get_contract_for_club`),
/// news item 0xbdc (local): 0..3 the player, 4 = club id, 5 = the reaction (with reputation above 4250 and above the
/// club's, category `exe::contract_manager_get_deserved_squad_status` 1 or 2 and more than 22 years old: 1 or 3 if
/// `.loyalty()` < 10, `.ambition()` > 15 and `.temperament()` < 6; 2 or 4 with more than 1000 days, `.loyalty()` > 15
/// and without 0x181 in the contract's `contract::GRIEVANCES`; the higher one when the contract has 0x2000 or 8,
/// `.professionalism()` < 10, `.temperament()` > 10, `.loyalty()` < 15, more than 23 years old and the `reply` is 2;
/// otherwise 0), 6 = `reply`, 7 = board confidence below 4000, 8 = topic, 9..0xc the manager. It goes to the managers
/// of the clubs that `exe::transfer_manager_collect_player_news_recipients` ([0xde1f54], 0x21a, up to 30) returns.
/// Original: `Media::post_player_criticism_reaction_news` (0x743a50, media.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn post_player_criticism_reaction_news(_this: usize, player: usize, club: usize, topic: u32, reply: u32) {
    let player = Staff(player);
    let club = Club(club);
    if player.is_null() || player.player().is_null() || club.is_null() || club.manager().addr() == 0 {
        return;
    }
    let contract = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), player, club));
    if contract.is_null() {
        return;
    }
    covered!("cpo_7 reaction to criticism");
    let (construir, gravar) = news_item_fns();
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    construir(n, 0xbdc, 0);
    let f45 = contract.grievances() as usize;
    let mark = (f45 & 0x2000 != 0 || f45 & 8 != 0)
        && (player.professionalism() as i32) < 0xa
        && (player.temperament() as i32) > 0xa
        && (player.loyalty() as i32) < 0xf
        && ((player.age() as i8) as i32) > 0x17;
    set_person_slots_optional(gravar, n, 0, player, true);
    gravar(n, 4, read_usize(club.addr()) as u32);
    let r = reply as u8;
    let rep = player.player().current_reputation();
    let mut reaction = 0i8;
    if rep > 0x109a && rep > club.reputation() {
        let manager = read_usize(G_CONTRACT_MANAGER);
        let cat_ok = exe::contract_manager_get_deserved_squad_status(manager, player, contract) == 1 || exe::contract_manager_get_deserved_squad_status(manager, player, contract) == 2;
        if cat_ok && ((player.age() as i8) as i32) > 0x16 {
            if (player.loyalty() as i32) < 0xa && (player.ambition() as i32) > 0xf && (player.temperament() as i32) < 6 {
                reaction = if mark && r == 2 { 3 } else { 1 };
            } else if days_since_arrival(player) > 0x3e8 && (player.loyalty() as i32) > 0xf && (contract.grievances() as usize) & 0x181 == 0 {
                reaction = if mark && r == 2 { 4 } else { 2 };
            }
        }
    }
    gravar(n, 5, reaction as i32 as u32);
    gravar(n, 6, r as i8 as i32 as u32);
    let row = read_usize(read_usize(G_MANAGER_MANAGER)).wrapping_add(read_usize(club.addr()).wrapping_mul(0x49));
    gravar(n, 7, (read_i16(row + 6) < 0xfa0) as u32); // board confidence below 4000
    gravar(n, 8, topic);
    set_person_slots_optional(gravar, n, 9, club.manager(), false);
    let mut clubs = [0usize; 0x1e];
    let tm = read_usize(G_TRANSFER_MANAGER);
    let k = if tm != 0 { exe::transfer_manager_collect_player_news_recipients(tm, player, 0x21a, clubs.as_mut_ptr(), 0x1e) as i8 } else { 0 };
    for i in 0..k.max(0) as usize {
        exe::news_send_to_club_manager(read_usize(G_NEWS), n, clubs[i]);
    }
}

/// A notícia guardada na caixa: 0xdf bytes (+0xd6 id).
pub(crate) const MEDIA_NEWS_ITEM_SIZE: usize = 0xdf;

/// Player reputation (min 2000) over club reputation (clamped 2000..7500).
pub(crate) unsafe fn player_club_reputation_ratio(player: Staff, club: Club) -> f64 {
    let a = player.player().current_reputation();
    let a = if a < 2000 { 2000 } else { a as i32 };
    let b = club.reputation();
    let b = if b < 2000 { 2000 } else if b > 7500 { 7500 } else { b as i32 };
    a as f64 / b as f64
}

/// Maps a story type (0..0x52) to the original's switch case (byte table at 0x736b8c; 12 = rating unchanged).
pub(crate) fn story_type_case(kind: i16) -> u8 {
    match kind {
        0 => 0,
        1 | 2 | 9 => 1,
        3 => 2,
        4 => 3,
        6 => 4,
        7 => 5,
        12 => 6,
        13 => 7,
        17 => 8,
        30 => 9,
        35 => 10,
        82 => 11,
        _ => 12,
    }
}

/// `Media::rate_player_form_for_story(player, club, contract, kind, mode, weight)`: the player's rating (x87, in st0)
/// for a media story kind.
///
/// Without a contract, the player's contract with the club (`exe::contract_manager_get_contract_for_club`); without
/// any, 0. Base: the league's average rating x (`G_PLAYER_STATS` `player_stats_fields::RATING_SUM` /
/// `player_stats_fields::RATED_COUNT`, without games 6.8), the player's statistics (`exe::playerstats_get_stat`,
/// category 6: s1 field 1, s2 field 0x11, s3 field 2, default 6.5) and the average of the ratings
/// (`exe::playerstats_get_recent_form`) × 0.2: r = (s2 − x) + (average − x) − weight/60; with s1 < 12, r × s1/12; when
/// negative, × the ratio of the reputations. Then, by type (0..0x52), additions from the contract type
/// (`contract::SQUAD_STATUS` >> 4), the age, the days at the club (`exe::date_days_since`), attributes of the record
/// `.player()` and the weight; type 0x52 gives r × 0.75 + s3/max(s1, 1) − 0.4.
/// Original: `Media::rate_player_form_for_story` (0x736720, media.cpp, thiscall, ret 0x18, st0).
pub(crate) unsafe extern "thiscall" fn rate_player_form_for_story(_this: usize, player: usize, club: usize, contract: usize, kind: u32, mode: u32, weight: f32) -> f64 {
    let player = Staff(player);
    let mut contract = contract;
    if contract == 0 {
        contract = exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), player, club);
        if contract == 0 {
            return 0.0;
        }
    }
    let g = read_usize(G_PLAYER_STATS);
    let games = read_f64(g + player_stats_fields::RATED_COUNT);
    let x = if games == 0.0 || games.is_nan() { 6.8 } else { read_f64(g + player_stats_fields::RATING_SUM) / games };
    let xf = x as f32;
    let s1f = exe::playerstats_get_stat(read_usize(G_PLAYER_STATS), player.player(), 6, 1, 6.5) as f32;
    let s2f = exe::playerstats_get_stat(read_usize(G_PLAYER_STATS), player.player(), 6, 0x11, 6.5) as f32;
    let average = (exe::playerstats_get_recent_form(read_usize(G_PLAYER_STATS), player.player()) as i8) as i32;
    let mut l0 = (average as f64 * 0.2) as f32;
    let y = if s1f as f64 > 1.0 { s1f as f64 } else { 1.0 }; // the matches, at least 1
    let s3 = exe::playerstats_get_stat(read_usize(G_PLAYER_STATS), player.player(), 6, 2, 6.5);
    let l2 = (s3 / y) as f32;
    l0 = (l0 as f64 - xf as f64) as f32;
    let dif = s2f as f64 - xf as f64;
    let dif_f = dif as f32;
    covered!("cpn_3 player rating");
    let mut r = dif + l0 as f64 - weight as f64 * (1.0f32 / 60.0) as f64; // the weight of the story
    if !(s1f as f64 >= 12.0) {
        covered!("cpn_3 few matches");
        r = r * s1f as f64 * (1.0f32 / 12.0) as f64; // fewer than 12 matches
    }
    if !(r >= 0.0) {
        covered!("cpn_3 negative rating");
        r = r * player_club_reputation_ratio(player, Club(club)); // the refusal by reputation
    }
    let rf = r as f32;
    let kind = kind as u16 as i16;
    if !(0..=0x52).contains(&kind) {
        return r;
    }
    let c = read_u8(contract + contract::SQUAD_STATUS) >> 4; // the contract type
    match story_type_case(kind) {
        0 => match c {
            1 => r - 0.5,
            2 => r - 0.35f32 as f64,
            3 => r - 0.2f32 as f64,
            _ => r + 0.25,
        },
        1 => {
            let d = exe::date_days_since(G_CURRENT_DATE, player.date_joined_club() as u32, player.date_joined_club_leap_year() as u32);
            (200i32.wrapping_sub(d)) as f64 * 0.1f32 as f64 + rf as f64
        }
        2 => {
            let r2 = r + dif_f as f64;
            match c {
                1 => r2 + 2.0,
                2 => r2 + 1.5,
                3 => r2 + 1.0,
                _ => r2,
            }
        }
        3 => r + (0x23 - (player.age() as i8) as i32) as f64 * (1.0f32 / 3.0) as f64,
        4 => r + (10 - player.player().dirtiness() as i32) as f64 * 0.2f32 as f64,
        5 => r + ((player.age() as i8) as i32 - 0x13) as f64 * (1.0f32 / 3.0) as f64,
        6 => r + (player.player().leadership() as i32 - 10) as f64 * (1.0f32 / 3.0) as f64,
        7 => r + l0 as f64,
        8 => {
            let r2 = if r > 0.0 { r / player_club_reputation_ratio(player, Club(club)) } else { r };
            match c {
                1 => r2 - 0.5,
                2 => r2 - 0.35f32 as f64,
                3 => r2 - 0.2f32 as f64,
                _ => r2,
            }
        }
        9 => r - weight as f64 * 0.1f32 as f64,
        10 => match c {
            0 => r - 1.0,
            1 => r + 2.0,
            2 => r + 1.5,
            3 => r + 1.0,
            7 => {
                if mode as u8 == 3 { 0.0 } else { r - 3.0 }
            }
            _ => r,
        },
        11 => r * 0.75 + l2 as f64 - 0.4f32 as f64,
        _ => r,
    }
}

/// `Media::write_financial_trouble_news_text(news, body, out)`: writes the headline or body of the
/// club-in-financial-trouble story, by severity, with the club name linked.
///
/// It reads fields 0 (the club), 1 (the severity) and 2 of the news item (`exe::newsitem_get_slot`), builds the text in
/// 0xde1f64 (`FN_LANGLIB_SPRINTF`) by severity (> 0x1a5e, > 0xcb2 in the body; > 0x1a5e in the headline) with the
/// club's name (`club::SHORT_NAME`) and gender (`.short_gender_name()`), puts it into `out` (`exe::text_set_string`)
/// and links the name to the club (`exe::text_add_link`, type 0x7d5).
/// Original: `Media::write_financial_trouble_news_text` (0x74af60, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_financial_trouble_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    covered!("cpn_3 financial crisis text");
    let id = exe::newsitem_get_slot(news, 0) as i32;
    let severity = exe::newsitem_get_slot(news, 1) as i32;
    (exe::newsitem_get_slot(news, 2) as i32);
    let club = Club(read_usize(G_CLUB_TABLE).wrapping_add((id as usize).wrapping_mul(club::SIZE)));
    let name = club.addr() + club::SHORT_NAME;
    let gender = (club.short_gender_name() as i8) as i32;
    let template = if body != 0 {
        if severity > 0x1a5e {
            0xa436fc
        } else if severity > 0xcb2 {
            0xa43644
        } else {
            0xa43594
        }
    } else if severity > 0x1a5e {
        0xa43560 // "... financial mess"
    } else {
        0xa43528 // "Financial trouble at ..."
    };
    format(0xde1f64, template, gender, gender, name);
    exe::text_set_string(out, (0xde1f64) as usize as *const u8);
    exe::text_add_link(out, (name) as usize as *const u8, 0x7d5, club);
}

/// True if date a is before date b (year word unsigned, then day word signed).
pub(crate) unsafe fn media_date_before(a: usize, b: usize) -> bool {
    let (x, y) = (read_u16(a + 2), read_u16(b + 2));
    if x != y {
        return x < y;
    }
    (read_u16(a) as i16) < (read_u16(b) as i16)
}

/// The record's id (+0), or -1 when null.
pub(crate) unsafe fn media_id_or_minus_one(p: usize) -> usize {
    if p != 0 { read_usize(p) } else { usize::MAX }
}

/// Builds the 23-byte record `log_story` stores (today's date, two ids, response, subtype, type).
pub(crate) unsafe fn build_news_log_record(a: usize, b: usize, kind: u32, subtype: u32, reply: u32) -> [u8; 0x17] {
    let mut r = [0u8; 0x17];
    r[..8].copy_from_slice(core::slice::from_raw_parts(G_CURRENT_DATE as *const u8, 8));
    r[8..0xc].copy_from_slice(&(media_id_or_minus_one(a) as u32).to_le_bytes());
    r[0xc..0x10].copy_from_slice(&(media_id_or_minus_one(b) as u32).to_le_bytes());
    r[0x10] = reply as u8;
    r[0x11..0x13].copy_from_slice(&(subtype as u8 as i8 as i16).to_le_bytes());
    r[0x13..].copy_from_slice(&kind.to_le_bytes());
    r
}

/// qsorts the 23-byte records with the comparer `compare_story_log_records`.
pub(crate) unsafe fn sort_news_log(base: usize, n: usize) {
    exe::crt_qsort(base, n as u32, 0x17, 0x757ee0);
}

/// `Media::log_story(a, b, kind, subtype, reply)`: appends a story to the story log and sorts it again.
///
/// Appends to the story log ([this], capacity `media_fields::STORY_LOG_CAPACITY`, count
/// `media_fields::STORY_LOG_COUNT`; 23-byte records) today's date (+0, `copy_record_date` from `G_CURRENT_DATE`), the
/// id of `a` (+8) and of `b` (`story_log_entry::PERSON_B`) (−1 without them), the `kind` (`story_log_entry::TYPE`), the
/// `subtype` (signed byte, as a word at `story_log_entry::SUBTYPE`) and the `reply` (`story_log_entry::RESPONSE`); the
/// count goes up and the log is re-sorted (`sort_news_log`: qsort `exe::crt_qsort` with `compare_story_log_records`).
/// Without a log, it allocates 20 (`exe::crt_malloc`; without memory, box 0x6e11 and the end); when full, it grows by
/// 20 (realloc `exe::crt_realloc`; box 0x6e1c).
/// Original: `Media::log_story` (0x757a50, media.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn log_story(this: usize, a: usize, b: usize, kind: u32, subtype: u32, reply: u32) {
    covered!("cpl_6 record story");
    if read_usize(this) == 0 {
        let p = exe::crt_malloc(0x1cc);
        write_usize(this, p);
        if p == 0 {
            show_error_at(0xa17bec, 0x6e11);
            fatal_exit();
        }
        write_usize(this + media_fields::STORY_LOG_CAPACITY, 0x14);
    }
    let cap = read_usize(this + media_fields::STORY_LOG_CAPACITY);
    if cap == read_usize(this + media_fields::STORY_LOG_COUNT) {
        let p = exe::crt_realloc(read_usize(this), cap.wrapping_add(0x14).wrapping_mul(0x17) as u32);
        write_usize(this, p);
        if p == 0 {
            show_error_at(0xa17bec, 0x6e1c);
            fatal_exit();
        }
        write_usize(this + media_fields::STORY_LOG_CAPACITY, read_usize(this + media_fields::STORY_LOG_CAPACITY).wrapping_add(0x14));
    }
    let item = || read_usize(this).wrapping_add(read_usize(this + media_fields::STORY_LOG_COUNT).wrapping_mul(0x17));
    write_usize(item() + 8, media_id_or_minus_one(a));
    write_usize(item() + story_log_entry::PERSON_B, media_id_or_minus_one(b));
    copy_record_date(item(), G_CURRENT_DATE);
    write_usize(item() + story_log_entry::TYPE, kind as usize);
    write_i16(item() + story_log_entry::SUBTYPE, subtype as u8 as i8 as i16);
    write_u8(item() + story_log_entry::RESPONSE, reply as u8);
    let n = read_usize(this + media_fields::STORY_LOG_COUNT).wrapping_add(1);
    write_usize(this + media_fields::STORY_LOG_COUNT, n); // one more story
    sort_news_log(read_usize(this), n);
}

/// `Media::expire_story_log()`: removes the stories older than the limit, moving the last one into the gap, then sorts
/// again.
///
/// Each story in the log older than the limit (today − 100 days; the team one, `story_log_entry::TYPE` 0xbdf, today −
/// (40 + draw(40)), one draw `exe::utils_random` per such story on each pass; dates from `exe::date_sub_days` over
/// `G_CURRENT_DATE`) is overwritten by the last one (23 bytes), the count (`media_fields::STORY_LOG_COUNT`) goes down
/// and the same place is looked at again. If any are left, it re-sorts (`sort_news_log`: qsort with
/// `compare_story_log_records`). Without a log, nothing.
/// Original: `Media::expire_story_log` (0x757c70, media.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn expire_story_log(this: usize) {
    if read_usize(this) == 0 {
        return;
    }
    let mut i = 0i32;
    while i < read_usize(this + media_fields::STORY_LOG_COUNT) as i32 {
        let r = read_usize(this).wrapping_add((i as usize).wrapping_mul(0x17));
        let days = if read_usize(r + story_log_entry::TYPE) == 0xbdf {
            covered!("cpl_6 expire team story");
            let s = exe::utils_random(0x28); // the team history roll
            (s + 0x28) as u32
        } else {
            100 // the days of the other stories
        };
        let mut local = [0u8; 8];
        let limit = exe::date_sub_days(G_CURRENT_DATE, (&mut local) as *mut [u8; 8] as usize, days);
        if media_date_before(r, limit) {
            let n = read_usize(this + media_fields::STORY_LOG_COUNT);
            let last = read_usize(this).wrapping_add(n.wrapping_mul(0x17)).wrapping_sub(0x17);
            core::ptr::copy(last as *const u8, r as *mut u8, 0x17);
            write_usize(this + media_fields::STORY_LOG_COUNT, n.wrapping_sub(1));
            i -= 1; // the same place again
        }
        i += 1;
    }
    if read_usize(this + media_fields::STORY_LOG_COUNT) != 0 {
        sort_news_log(read_usize(this), read_usize(this + media_fields::STORY_LOG_COUNT));
    }
}

/// `Media::has_logged_story(a, b, kind, subtype, desde)`: tells whether a story is in the log.
///
/// The team story (type 0xbdf): a linear search for one of `story_log_entry::TYPE` 0xbdf with the id of `b`
/// (`story_log_entry::PERSON_B`) and the `subtype` (word `story_log_entry::SUBTYPE`), without looking at `a` or the
/// date: 1 if found. The others: a binary search (bsearch `exe::crt_bsearch` with `compare_story_log_records`) by the
/// key {id of `a` or −1, id of `b`, kind, subtype} (the default date `exe::date_date_54a110` in the key, which the
/// comparison does not read); found and without `desde`, 1; with `desde`, 1 if the story is not older than it.
/// Otherwise 0. `b` cannot be null (the original reads it without checking).
/// Original: `Media::has_logged_story` (0x757da0, media.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn has_logged_story(this: usize, a: usize, b: usize, kind: u32, subtype: u32, desde: usize) -> u32 {
    let mut key = [0u8; 0x17];
    exe::date_date_54a110(key.as_mut_ptr() as usize);
    let s = subtype as u16;
    if kind == 0xbdf {
        covered!("cpl_6 team story already told");
        let n = read_usize(this + media_fields::STORY_LOG_COUNT) as i32;
        for k in 0..n.max(0) as usize {
            let r = read_usize(this).wrapping_add(k * 0x17);
            if read_usize(r + story_log_entry::TYPE) == 0xbdf && read_usize(r + story_log_entry::PERSON_B) == read_usize(b) && read_u16(r + story_log_entry::SUBTYPE) == s {
                return 1; // the team’s story already told
            }
        }
        return 0;
    }
    key[8..0xc].copy_from_slice(&(media_id_or_minus_one(a) as u32).to_le_bytes());
    key[0x13..].copy_from_slice(&kind.to_le_bytes());
    key[0xc..0x10].copy_from_slice(&(read_usize(b) as u32).to_le_bytes());
    key[0x11..0x13].copy_from_slice(&s.to_le_bytes());
    let e = exe::crt_bsearch(key.as_ptr() as usize, read_usize(this), read_usize(this + media_fields::STORY_LOG_COUNT) as u32, 0x17, 0x757ee0);
    if e == 0 {
        return 0;
    }
    if desde == 0 {
        return 1;
    }
    if media_date_before(e, desde) { 0 } else { 1 }
}

/// Search key for `add_transfer_interest`: {player id, club id or -1}.
pub(crate) unsafe fn interest_key(player: usize, club: usize) -> [u32; 2] {
    [read_usize(player) as u32, if club != 0 { read_usize(club) as u32 } else { u32::MAX }]
}

/// True if the interest key is already in the media's sorted interest array (bsearch with `compare_id_pair_keys`).
pub(crate) unsafe fn has_interest(this: usize, key: &[u32; 2]) -> bool {
    let base = read_usize(this + media_fields::TRANSFER_INTERESTS);
    if base == 0 {
        return false;
    }
    exe::crt_bsearch(key.as_ptr() as usize, base, read_usize(this + media_fields::INTEREST_COUNT) as u32, 0x19, 0x757ea0) != 0
}

/// Caps the interest value at 50,000,000.
pub(crate) fn cap_interest_value(value: i32) -> i32 {
    if value < 0x2faf080 { value } else { 0x2faf080 }
}

/// `Media::add_transfer_interest(player, club, value, rating)`: if the {player, club} key is missing, appends the
/// interest and sorts again.
///
/// With the interest vector (`media_fields::TRANSFER_INTERESTS`, capacity `media_fields::INTEREST_CAPACITY`, count
/// `media_fields::INTEREST_COUNT`; 25-byte records), it searches (`has_interest`: bsearch `exe::crt_bsearch` with
/// `compare_id_pair_keys`) for the key {player id, club id or −1}: already there, nothing. Otherwise it appends: player
/// id (+0), club id (+4, read without checking), today's date (+8, `copy_record_date` from `G_CURRENT_DATE`), 0
/// (`transfer_interest::STATE`, the rumour has not come out yet), the `value` up to 50,000,000
/// (`transfer_interest::VALUE`) and the `rating` × 100 truncated (`transfer_interest::RATING`, _ftol 0x945640); the
/// count goes up and it re-sorts (qsort with `compare_id_pair_keys`). Without a vector, it allocates 20
/// (`exe::crt_malloc`; without memory, box 0x665d and the end); when full, it grows by 20 (realloc `exe::crt_realloc`;
/// box 0x6668). The key's default date (`exe::date_date_54a110`) is on the stack, as in the original.
/// Original: `Media::add_transfer_interest` (0x754740, media.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn add_transfer_interest(this: usize, player: usize, club: usize, value: i32, rating: f64) {
    let mut data = [0u8; 8];
    exe::date_date_54a110(data.as_mut_ptr() as usize);
    let key = interest_key(player, club);
    if has_interest(this, &key) {
        covered!("cpl_7 repeated interest");
        return; // the interest is already there
    }
    covered!("cpl_7 new interest");
    if read_usize(this + media_fields::TRANSFER_INTERESTS) == 0 {
        let p = exe::crt_malloc(0x1f4);
        write_usize(this + media_fields::TRANSFER_INTERESTS, p);
        if p == 0 {
            show_error_at(0xa17bec, 0x665d);
            fatal_exit();
        }
        write_usize(this + media_fields::INTEREST_CAPACITY, 0x14);
    }
    let cap = read_usize(this + media_fields::INTEREST_CAPACITY);
    if cap == read_usize(this + media_fields::INTEREST_COUNT) {
        let p = exe::crt_realloc(read_usize(this + media_fields::TRANSFER_INTERESTS), cap.wrapping_add(0x14).wrapping_mul(0x19) as u32);
        write_usize(this + media_fields::TRANSFER_INTERESTS, p);
        if p == 0 {
            show_error_at(0xa17bec, 0x6668);
            fatal_exit();
        }
        write_usize(this + media_fields::INTEREST_CAPACITY, read_usize(this + media_fields::INTEREST_CAPACITY).wrapping_add(0x14));
    }
    let item = || read_usize(this + media_fields::TRANSFER_INTERESTS).wrapping_add(read_usize(this + media_fields::INTEREST_COUNT).wrapping_mul(0x19));
    write_usize(item(), read_usize(player));
    write_usize(item() + 4, read_usize(club));
    copy_record_date(item() + 8, G_CURRENT_DATE);
    write_u8(item() + transfer_interest::STATE, 0); // the rumour has not come out yet
    write_usize(item() + transfer_interest::VALUE, cap_interest_value(value) as usize);
    write_usize(item() + transfer_interest::RATING, ftol(rating * 100.0) as usize); // [0x9688a8] = 100.0
    let n = read_usize(this + media_fields::INTEREST_COUNT).wrapping_add(1);
    write_usize(this + media_fields::INTEREST_COUNT, n); // mais um interesse
    exe::crt_qsort(read_usize(this + media_fields::TRANSFER_INTERESTS), n as u32, 0x19, 0x757ea0);
}

/// null first; by the +0 id and, when equal, by +4 (−1 matches anything)
/// Original: `compare_id_pair_keys` (0x757ea0, media.cpp, cdecl).
pub(crate) unsafe extern "C" fn compare_id_pair_keys(a: usize, b: usize) -> i32 {
    if a == 0 {
        return -1;
    }
    if b == 0 {
        return 1;
    }
    let (x, y) = (read_usize(a) as i32, read_usize(b) as i32);
    if x != y {
        return x.wrapping_sub(y);
    }
    let (x, y) = (read_usize(a + 4) as i32, read_usize(b + 4) as i32);
    if x == -1 || y == -1 {
        return 0;
    }
    x.wrapping_sub(y)
}

/// `compare_story_log_records(a, b)` (cdecl): the qsort and bsearch comparison of the story log.
///
/// Null first (`a` null −1, `b` null 1); by subject a (+8), subject b (+0xc) and type (+0x13), the difference of the
/// first one that differs; when equal, the difference of the subtypes (signed words `story_log_entry::SUBTYPE`).
/// Original: `compare_story_log_records` (0x757ee0, media.cpp, cdecl).
pub(crate) unsafe extern "C" fn compare_story_log_records(a: usize, b: usize) -> i32 {
    if a == 0 {
        return -1;
    }
    if b == 0 {
        return 1;
    }
    for o in [8usize, 0xc, 0x13] {
        let (x, y) = (read_usize(a + o) as i32, read_usize(b + o) as i32);
        if x != y {
            return x.wrapping_sub(y);
        }
    }
    let s = |p: usize| read_i16(p + story_log_entry::SUBTYPE) as i32;
    s(a) - s(b)
}

/// Builds the 25-byte interest record `add_transfer_interest` appends (player, club, today, capped value, rating x 100).
pub(crate) unsafe fn build_interest_record(player: usize, club: usize, value: i32, rating: f64) -> [u8; 0x19] {
    let mut r = [0u8; 0x19];
    r[..4].copy_from_slice(&(read_usize(player) as u32).to_le_bytes());
    r[4..8].copy_from_slice(&(read_usize(club) as u32).to_le_bytes());
    r[8..0x10].copy_from_slice(core::slice::from_raw_parts(G_CURRENT_DATE as *const u8, 8));
    r[0x11..0x15].copy_from_slice(&cap_interest_value(value).to_le_bytes());
    r[0x15..].copy_from_slice(&ftol(rating * 100.0).to_le_bytes());
    r
}

/// Calls the exe's CRT qsort.
pub(crate) unsafe fn media_crt_qsort(base: usize, n: i32, size: u32, comparar: usize) {
    exe::crt_qsort(base, (n) as u32, size, comparar);
}

/// Calls the exe's CRT bsearch.
pub(crate) unsafe fn crt_bsearch(key: usize, base: usize, n: u32, size: u32, comparar: usize) -> usize {
    exe::crt_bsearch(key, base, n, size, comparar)
}

/// `Media::remove_transfer_interest(person)`: removes the person's interests, moving the last one into the gap, then
/// sorts again.
///
/// In the interest vector (`media_fields::TRANSFER_INTERESTS`, `media_fields::INTEREST_COUNT` records of 25 bytes),
/// each one of the person (+0 = id) is overwritten by the last one (6 dwords and a byte), the count goes down and the
/// same place is looked at again. If any are left, it re-sorts (qsort `media_crt_qsort` with `compare_id_pair_keys`).
/// Original: `Media::remove_transfer_interest` (0x7549b0, media.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn remove_transfer_interest(this: usize, person: usize) {
    let n = (this + media_fields::INTEREST_COUNT) as *mut i32;
    let mut i = 0i32;
    let mut off = 0usize;
    if *n > 0 {
        loop {
            let base = read_u32(this + media_fields::TRANSFER_INTERESTS) as usize;
            let r = base.wrapping_add(off);
            if read_u32(r) == read_u32(person) {
                let last = base.wrapping_add((*n as usize).wrapping_mul(25)).wrapping_sub(25); // the last interest
                core::ptr::copy(last as *const u8, r as *mut u8, 25);
                *n -= 1;
                i -= 1;
                off = off.wrapping_sub(25);
            }
            i += 1;
            off = off.wrapping_add(25);
            if i >= *n {
                break;
            }
        }
    }
    if *n != 0 {
        media_crt_qsort(read_u32(this + media_fields::TRANSFER_INTERESTS) as usize, *n, 0x19, 0x757ea0);
    }
}

/// `0x7357c0` (thiscall, ret 4, media.cpp): the type of the press story stored about the player when it is about
/// indiscipline (list of types at 0xa17be0, terminated by 0xff), otherwise 0.
///
/// Stories: [+0] vector of 0x17 bytes, [+8] how many; at +8 the player id, at +0x11 the type (word). Null player or
/// with +0x39 zeroed: 0.
// simplification: only ax is faithful; the high 16 bits of the original’s eax are a register leftover (the caller uses ax)
/// the kind of the media story about the player when it is a misbehaviour kind, else 0
/// Original: `Media::get_finable_story_kind` (0x7357c0, media.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn get_finable_story_kind(average: usize, player: usize) -> u16 {
    let player = Staff(player);
    if player.is_null() || (player.club_job().addr() as u32) == 0 {
        return 0;
    }
    let n = read_i32(average + 8);
    let base = read_usize(average);
    let id = read_u32(player.addr());
    for i in 0..n.max(0) as usize {
        let e = base.wrapping_add(i * 0x17);
        if read_u32(e + story_log_entry::PERSON_A) != id || read_u8(0xa17be0) == 0xff {
            continue;
        }
        let kind = read_u16(e + story_log_entry::SUBTYPE);
        let mut p = 0xa17be0usize;
        loop {
            if kind == read_i8(p) as i16 as u16 {
                return kind;
            }
            p += 1;
            if read_u8(p) == 0xff {
                break;
            }
        }
    }
    0 // no indiscipline story
}

/// `choose_injury_type` (thiscall, ret 0xc, injury.cpp): the injury type for the requested category (body part) and severity.
///
/// If the player already has a current injury (`exe::injury_get_player_injury`) of a type outside the list of minor ones, returns that type.
/// Otherwise it draws a random number for each type of the category (first/last at 0x9e7f05/06 + 3 × category; the type
/// table has 13 bytes from 0x9e7ad8: +1 category, +2 weight, +0xc severity, 0xff = any) and keeps the lowest draw
/// (below 100); the player's recurring type ([this] + 31 × id + 0x12) draws only 0..2 − 1.
///
/// Severity 3: none (0xff).
// simplification: only al is faithful (the original returns char)

/// True if any 0x17-byte media news record has the player id at +8 and passes the predicate.
pub(crate) unsafe fn any_news_for_player(average: usize, id: i32, accepted: impl Fn(usize) -> bool) -> bool {
    let n = read_i32(average + 8);
    let base = read_usize(average);
    (0..n.max(0) as usize).any(|k| {
        let r = base + k * 0x17;
        read_i32(r + 8) == id && accepted(r)
    })
}

/// whether the player has a story with response 2 in the media log
/// Original: `story_with_response_two` (0x735780, media.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn story_with_response_two(average: usize, id: *const i32) -> u32 {
    any_news_for_player(average, *id, |r| read_u8(r + story_log_entry::RESPONSE) == 2) as u32
}

/// whether the player has any story in the media log
/// Original: `has_story` (0x735840, media.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn has_story(average: usize, id: *const i32) -> u8 {
    any_news_for_player(average, *id, |_| true) as u8
}

/// `media_queue_player_apology_news(player, club, historia)` (stdcall, ret 0xc; SEH frame without a destructor), called
/// by the story effects (0x736c00) and the reply to the player's story (`exe::media_apply_player_story_response`):
/// builds news item 0xbdb and sends it to the club's manager.
///
/// With the player, the sheet (`.player()`) and the club, news item 0xbdb in a local (`exe::new_newsitem` with 0) with
/// the data 0 = id, 1 to 3 = the names (`names::ID` of `.first_name()`, `.second_name()` and `.common_name()`; without
/// the third, −1), 4 = club id, 5 = the story (`historia`), 6 = 0 and 7 = the variant: draw(4) for stories 0, 2 to 5,
/// 13, 14, 17 and 35 (table 0x72bd2c), otherwise 0; it goes to the club's manager (`exe::news_send_to_club_manager`).
/// Original: `media_queue_player_apology_news` (0x72bbf0, media.cpp, stdcall, ret 0xc).
pub(crate) unsafe extern "stdcall" fn media_queue_player_apology_news(player: usize, club: usize, historia: i16) {
    let player = Staff(player);
    if player.is_null() || (player.player().addr() as i32) == 0 || club == 0 {
        return;
    }
    covered!("media_queue_player_apology_news");
    let mut local = [0u32; 0x38];
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xbdb, 0);
    exe::newsitem_set_slot(n, 0, read_i32(player.addr()) as u32);
    exe::newsitem_set_slot(n, 1, read_i32((player.first_name() as i32) as usize + names::ID) as u32);
    exe::newsitem_set_slot(n, 2, read_i32((player.second_name() as i32) as usize + names::ID) as u32);
    let third = (player.common_name() as i32) as usize;
    exe::newsitem_set_slot(n, 3, if third == 0 { u32::MAX } else { read_i32(third + names::ID) as u32 });
    exe::newsitem_set_slot(n, 4, read_i32(club) as u32);
    let h = historia as i32;
    exe::newsitem_set_slot(n, 5, h as u32);
    exe::newsitem_set_slot(n, 6, 0);
    let v = if (h as u32) <= 0x23 && *((0x72bd2c + h as usize) as *const u8) == 0 { exe::utils_random(4) } else { 0 };
    exe::newsitem_set_slot(n, 7, v as u32);
    exe::news_send_to_club_manager(read_i32(G_NEWS) as usize, n, club);
}

/// Draws a former international as the pundit for `club` (or to talk about `subject`), weighted by nation reputation
/// and caps (`this` is not read).
///
/// 150 rounds; in each it draws people (`exe::utils_random` with `G_STAFF_COUNT`, 110 bytes in `G_STAFF_TABLE`) until
/// it finds one aged (`staff::AGE`) ≥ 37, with national team caps (`staff::INT_APPS`) ≥ 50, a non-player record
/// (`staff::NON_PLAYER`), no club (`staff::CLUB_JOB`) if he has a player record (`staff::PLAYER`) and who is not the
/// club's manager (`.manager()`); the 100th try ends the round. The weight is a draw of the nation's reputation
/// (`staff::NATION`, `.reputation()`) × caps, doubled if he is from the subject's nation (without a subject: he must be
/// from the club's nation, `.nation()`). From another nation: the reputation must beat 6500 + a draw of 100, the
/// non-player record's `non_player::WORLD_REPUTATION` ≥ 6000 and the subject must not dislike him
/// (`exe::staff_is_disliked_by`). The one with the highest weight is kept (the first accepted always gets in). Without
/// a club and without a subject: 0.
/// Original: `Media::pick_former_international_pundit` (0x72b810, media.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn pick_former_international_pundit(_this: usize, club: usize, subject: usize) -> usize {
    let subject = Staff(subject);
    let club = Club(club);
    if subject.is_null() && club.is_null() {
        return 0;
    }
    let _u = |p: usize| read_usize(p);
    let injury_word_0c = |nation: Nation| nation.reputation() as i32;
    let (mut melhor, mut maior) = (0usize, 0i32);
    for _ in 0..150 {
        let mut attempts = 0;
        let p = loop {
            let r = exe::utils_random(read_i32(G_STAFF_COUNT));
            attempts += 1;
            if attempts >= 100 {
                break 0;
            }
            let p = read_usize(G_STAFF_TABLE).wrapping_add((r as usize).wrapping_mul(staff::SIZE));
            if read_i8(p + staff::AGE) < 0x25 || read_u8(p + staff::INT_APPS) < 0x32 || read_usize(p + staff::NON_PLAYER) == 0 {
                continue;
            }
            if read_usize(p + staff::PLAYER) != 0 && read_usize(p + staff::CLUB_JOB) != 0 {
                continue;
            }
            if club.manager().addr() == p {
                continue;
            }
            break p;
        };
        if p == 0 {
            continue;
        }
        let nation = read_usize(p + staff::NATION);
        let mut weight = exe::utils_random(injury_word_0c(Nation(nation)).wrapping_mul(read_u8(p + staff::INT_APPS) as i32));
        let same_nation = if subject.is_null() {
            if nation != club.nation().addr() {
                continue;
            }
            true
        } else {
            nation == subject.nation().addr()
        };
        if same_nation {
            weight = weight.wrapping_add(weight);
        } else {
            let cut = exe::utils_random(100).wrapping_add(0x1964);
            if injury_word_0c(Nation(nation)) < cut
                || read_i16(read_usize(p + staff::NON_PLAYER) + non_player::WORLD_REPUTATION) < 0x1770
                || exe::staff_is_disliked_by(subject, p) != 0
            {
                continue;
            }
        }
        if melhor == 0 || weight > maior {
            maior = weight;
            melhor = p;
        }
    }
    melhor
}

/// `Media::pick_ai_manager_response(manager, player, kind)` (3.7 KB): the computer manager's response (1, 2 or 3) to a
/// story of the given type about the player.
///
/// Without a manager, without the manager sheet (`.non_player()`), a player without a sheet (`.player()`), the manager
/// himself, without a club (`.club_job()`, otherwise the national side `.national_job()`) or without the player's
/// contract with it (`exe::contract_manager_get_contract_for_club`): 3. The rating is trunc(5 ×
/// `exe::media_rate_player_form_for_story`(player, club, contract, kind, 3, 0)); without a player, the argument's word
/// stays in its place (the manager pointer, as in the original). Then, by type: 0x83 by the contract type and the
/// knowledge (`exe::non_player_attribute_rating`); 0x82 by the manager's likes and dislikes
/// (`exe::staff_is_disliked_by`/`exe::staff_is_favoured_by`) and draws; 0x1f by the transfer list
/// (`exe::staff_is_transfer_listed_or_requested`) and the contract; the others, first, by the likes and dislikes with
/// the rating, and then by families of types, each with its own chain of draws (`exe::utils_random`); 8/0x25 and 3/4
/// can put the player on the manager's rejected list (`exe::staff_add_disliked_staff`).
/// Original: `Media::pick_ai_manager_response` (0x735870, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn pick_ai_manager_response(this: usize, manager: usize, player: usize, kind: u32) -> u32 {
    let manager = Staff(manager);
    let player = Staff(player);
    if manager.is_null() || manager.non_player().is_null() {
        return 3;
    }
    if !player.is_null() && player.player().is_null() {
        return 3;
    }
    if manager == player {
        return 3;
    }
    let mut club = manager.club_job();
    if club.is_null() {
        club = manager.national_job();
        if club.is_null() {
            return 3;
        }
    }
    let contract = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), player, club));
    if contract.is_null() {
        return 3;
    }
    let mut rating = manager.addr() as i32; // without a player: the argument that occupies the slot
    if !player.is_null() {
        rating = ftol(exe::media_rate_player_form_for_story(this, player, club, contract, kind, 3, 0.0) * read_f32(rdata::F32_5) as f64);
    }
    let f = || manager.non_player(); // the manager record
    let ch = |o: usize| exe::non_player_attribute_rating(f(), read_i8(f().addr() + o)) as i8 as i32; // the knowledge by attribute +o
    let k = kind as i16;
    if k == 0x83 {
        let t = contract_squad_status(contract);
        if t == 0x10 || t == 0x20 {
            return 1;
        }
        if t == 0x30 && ((contract.matches_left_out() as i8) as i32) > 1 {
            return 1;
        }
        if player.player().current_reputation() < 0x1482 && ch(non_player::DISCIPLINE) > 0xf {
            return 2;
        }
        if contract_squad_status(contract) == 0x70 && ch(non_player::DISCIPLINE) > 0xa {
            return 2;
        }
        return if exe::utils_random(ch(non_player::MAN_HANDLING)) != 0 { 1 } else { 3 };
    }
    if k == 0x82 {
        if exe::staff_is_disliked_by(player, manager) != 0 {
            let a = manager.professionalism() as i32;
            if a < 0xf && exe::utils_random(a) == 0 {
                let x = exe::utils_random(ch(non_player::MAN_HANDLING));
                let y = exe::utils_random(0x14);
                if x < y {
                    return 2;
                }
            }
            let a = manager.professionalism() as i32;
            if a <= 0xe || exe::utils_random(a) <= 10 {
                return 3;
            }
            let x = exe::utils_random(ch(non_player::MAN_HANDLING));
            let y = exe::utils_random(0x14);
            return if x <= y { 3 } else { 1 };
        }
        if exe::staff_is_favoured_by(player, manager) != 0 {
            let x = exe::utils_random(manager.professionalism() as i32);
            let y = exe::utils_random(10);
            if x >= y {
                return 3;
            }
            let x = exe::utils_random(ch(non_player::MAN_HANDLING));
            let y = exe::utils_random(0xf);
            return if x <= y { 3 } else { 1 };
        }
        if (manager.temperament() as i32) < 6 {
            let y = exe::utils_random(0x14);
            if (manager.temperament() as i32) < y {
                return 1;
            }
        }
        let x = exe::utils_random(ch(non_player::MAN_HANDLING));
        let y = exe::utils_random(0x14);
        if x > y {
            return 1;
        }
        if (manager.sportsmanship() as i32) <= 0xf {
            return 3;
        }
        let y = exe::utils_random(10);
        return if (manager.sportsmanship() as i32) <= y { 3 } else { 2 };
    }
    if k == 0x1f {
        if exe::staff_is_transfer_listed_or_requested(player, club) != 0 {
            return 2;
        }
        let b = contract.happiness() as i32;
        if b <= exe::utils_random(100) {
            return 3;
        }
        if exe::staff_contract_wants_to_leave(contract) != 0 || contract.leaving_on_bosman() != 0 {
            return 3;
        }
        return if exe::utils_random(3) != 0 { 1 } else { 3 };
    }
    // the manager’s preferences with the rating
    if exe::staff_is_disliked_by(player, manager) != 0 && rating < 5 {
        if exe::utils_random(manager.professionalism() as i32) != 0 {
            return 3;
        }
        let x = exe::utils_random(ch(non_player::MAN_HANDLING));
        let y = exe::utils_random(0x14);
        return if x >= y { 3 } else { 2 };
    }
    if exe::staff_is_favoured_by(player, manager) != 0 && rating > -5 {
        let x = exe::utils_random(manager.professionalism() as i32);
        let y = exe::utils_random(10);
        if x >= y {
            return 3;
        }
        let x = exe::utils_random(ch(non_player::MAN_HANDLING));
        let y = exe::utils_random(0x14);
        return if x >= y { 3 } else { 1 };
    }
    // the sum of the knowledge (+0x19), of +0x1d of the profile and of +0x59 of the manager
    let sum = || ch(non_player::MAN_HANDLING) + ((f().patience() as i8) as i32) + (manager.loyalty() as i32);
    match k as i32 {
        0x3c | 0x3d => {
            let x = exe::utils_random(ch(non_player::MOTIVATING));
            let y = exe::utils_random(0x17);
            if x > y {
                let x = exe::utils_random((f().patience() as i8) as i32);
                let y = exe::utils_random(10);
                if x < y {
                    return 2;
                }
            }
            if exe::utils_random(manager.pressure() as i32) == 0 {
                return 1;
            }
            let x = exe::utils_random(manager.loyalty() as i32);
            let y = exe::utils_random(0x28);
            if x > y {
                return 1;
            }
            let x = exe::utils_random((f().patience() as i8) as i32);
            let y = exe::utils_random(0x32);
            if x <= y { 3 } else { 1 }
        }
        0x28..=0x3b => {
            let x = exe::utils_random(player.professionalism() as i32);
            let y = exe::utils_random(0x14);
            if x > y {
                let a = exe::utils_random(ch(non_player::MAN_HANDLING));
                let b = exe::utils_random(0x14 - rating);
                if a > b {
                    return 1;
                }
                if exe::utils_random(ch(non_player::MAN_HANDLING)) != 0 {
                    return 3;
                }
                return if rating >= 0xa { 3 } else { 2 };
            }
            let a = exe::utils_random(ch(non_player::MAN_HANDLING));
            let b = exe::utils_random(10);
            if a > b {
                let mut arg = 0;
                if (player.player().work_rate() as u8) != 0 {
                    // the person’s 0x4f-byte record in [0xae2d0c] (+0xa, +0xb bit 7)
                    let reg = |o: usize| read_u8(read_usize(G_STAFF_STATE_TABLE).wrapping_add((read_i32(player.addr()) as usize).wrapping_mul(staff_state::SIZE)) + o);
                    let e = exe::utils_random((2 - (reg(staff_state::STATUS_FLAGS) >> 7) as i32) * 20);
                    if exe::utils_random(reg(staff_state::UNREST_LEVEL) as i32) > e {
                        arg = 1;
                    }
                }
                if exe::utils_random(arg) == 0 && rating < 0xa {
                    return 2;
                }
            }
            if exe::utils_random(player.player().player_morale() as i32) == 0 {
                return 1;
            }
            let x = exe::utils_random(manager.loyalty() as i32);
            let y = exe::utils_random(0x14 - rating);
            if x <= y { 3 } else { 1 }
        }
        0 | 0xd | 0x11 | 0x52 | 0x23 | 0xe | 2 | 0x21 | 0x22 | 9 | 0xc => {
            covered!("cpo_6 common types");
            let t = contract_squad_status(contract);
            if t == 0x30 || t == 0x10 || t == 0x20 {
                let e = exe::shortlist_manager_find_club_shortlist_entry(read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SHORTLIST_MANAGER), club, player, 0, 0);
                if e != 0 && read_usize(e + shortlist_slot::TARGET_STAFF_ID) == read_usize(player.addr()) && rating > -10 {
                    covered!("cpo_6 draw discarded");
                    exe::utils_random(manager.loyalty() as i32); // the original discards the result
                }
            }
            let x = exe::utils_random(ch(non_player::MAN_HANDLING));
            let y = exe::utils_random(10);
            if x < y {
                let x = exe::utils_random(manager.temperament() as i32);
                let y = exe::utils_random(10);
                if x < y {
                    let x = exe::utils_random((f().patience() as i8) as i32);
                    let y = exe::utils_random(10);
                    if x < y {
                        let x = exe::utils_random(manager.loyalty() as i32);
                        let y = exe::utils_random(10);
                        if x < y {
                            let x = exe::utils_random(rating);
                            let y = exe::utils_random(-5);
                            if x < y {
                                return 2;
                            }
                        }
                    }
                }
            }
            let x = exe::utils_random(sum());
            let y = exe::utils_random(0x24);
            if x <= y {
                return 3;
            }
            let x = exe::utils_random(rating);
            let y = exe::utils_random(-5);
            if x > y { 1 } else { 3 }
        }
        8 | 0x25 => {
            if exe::utils_random(((f().patience() as i8) as i32) * 2) == 0 {
                exe::staff_add_disliked_staff(manager, player, 1);
            }
            if ch(non_player::MAN_HANDLING) < 0xa {
                let x = exe::utils_random(manager.temperament() as i32);
                let y = exe::utils_random(10);
                if x < y {
                    let x = exe::utils_random((f().patience() as i8) as i32);
                    let y = exe::utils_random(10);
                    if x < y && exe::utils_random(ch(non_player::MAN_HANDLING)) == 0 {
                        return 2;
                    }
                }
            }
            let x = exe::utils_random(sum());
            let y = exe::utils_random(0x24);
            if x <= y { 3 } else { 1 }
        }
        1 => {
            if exe::utils_random(ch(non_player::MAN_HANDLING)) == 0 {
                let x = exe::utils_random(manager.temperament() as i32);
                let y = exe::utils_random(10);
                if x < y {
                    let x = exe::utils_random((f().patience() as i8) as i32);
                    let y = exe::utils_random(5);
                    if x < y && exe::utils_random(ch(non_player::MAN_HANDLING)) == 0 {
                        return 2;
                    }
                }
            }
            let x = exe::utils_random(sum());
            let y = exe::utils_random(0x1e);
            if x <= y { 3 } else { 1 }
        }
        0x1e | 0x20 => {
            let x = exe::utils_random(manager.temperament() as i32);
            let y = exe::utils_random(0x14);
            if x < y {
                let x = exe::utils_random((f().patience() as i8) as i32);
                let y = exe::utils_random(0xf);
                if x < y {
                    return 2;
                }
            }
            let x = exe::utils_random(((f().patience() as i8) as i32) + (manager.loyalty() as i32));
            let y = exe::utils_random(0x96);
            if x > y {
                if player.player().current_reputation() as i32 <= club.reputation() as i32 + 0x1f4 {
                    return 2;
                }
                let x = exe::utils_random((f().discipline() as i8) as i32);
                let y = exe::utils_random(5);
                return if x >= y { 3 } else { 1 };
            }
            let x = exe::utils_random((f().discipline() as i8) as i32);
            let y = exe::utils_random(5);
            if x < y {
                return 1;
            }
            let x = exe::utils_random((f().discipline() as i8) as i32);
            let y = exe::utils_random(0x14);
            if x <= y { 3 } else { 2 }
        }
        0x63 | 0x62 | 0x5d | 0x3f | 0x5f | 0x60 | 0x43 | 0x5c | 0x5a | 0x44 | 0x5b | 0x42 | 0x61 | 0x40 | 0x41 => {
            let mut base: i32 = match k {
                0x5d => 5,
                0x61 => 10,
                0x62 => -7,
                _ => 0,
            };
            if exe::utils_random(manager.pressure() as i32) == 0 {
                base += exe::utils_random(10);
                base -= exe::utils_random(10);
            }
            let x = exe::utils_random((f().discipline() as i8) as i32);
            let y = exe::utils_random(0xf - base);
            if x > y {
                return 2;
            }
            let x = exe::utils_random(manager.ambition() as i32);
            let y = exe::utils_random(base + 0xf);
            if x <= y { 3 } else { 1 }
        }
        3 | 4 => {
            let x = exe::utils_random((f().discipline() as i8) as i32);
            let y = exe::utils_random(0x32);
            if x > y && exe::utils_random((f().patience() as i8) as i32) == 0 {
                let x = exe::utils_random(rating);
                let y = exe::utils_random(-5);
                if x < y {
                    exe::staff_add_disliked_staff(manager, player, 1);
                    return 2;
                }
            }
            let t = contract_squad_status(contract);
            if t != 0 && t != 0x70 && t != 0x80 && exe::staff_is_transfer_listed(player, 0) == 0 {
                let x = exe::utils_random(manager.loyalty() as i32);
                let y = exe::utils_random(6);
                if x > y {
                    let x = exe::utils_random(ch(non_player::MAN_HANDLING));
                    let y = exe::utils_random(6);
                    if x > y {
                        let x = exe::utils_random(rating);
                        let y = exe::utils_random(-5);
                        if x > y {
                            return 1;
                        }
                    }
                }
            }
            let t = contract_squad_status(contract);
            if t != 0x70 && t != 0x40 {
                return 3;
            }
            let x = exe::utils_random(manager.loyalty() as i32);
            let y = exe::utils_random(5);
            if x >= y {
                return 3;
            }
            let x = exe::utils_random(manager.professionalism() as i32);
            let y = exe::utils_random(5);
            if x >= y {
                return 3;
            }
            let x = exe::utils_random(rating);
            let y = exe::utils_random(-5);
            if x >= y { 3 } else { 2 }
        }
        5 => {
            if exe::utils_random(manager.loyalty() as i32) != 0 && exe::utils_random(ch(non_player::MAN_HANDLING)) != 0 && exe::utils_random(player.professionalism() as i32) != 0 {
                let x = exe::utils_random(rating);
                let y = exe::utils_random(-5);
                if x > y {
                    return 1;
                }
            }
            if exe::utils_random(ch(non_player::MAN_HANDLING)) != 0 {
                return 3;
            }
            let x = exe::utils_random(player.pressure() as i32);
            let y = exe::utils_random(10);
            if x >= y {
                return 3;
            }
            let x = exe::utils_random(rating);
            let y = exe::utils_random(-5);
            if x >= y { 3 } else { 2 }
        }
        6 => {
            if exe::utils_random(manager.loyalty() as i32) != 0 {
                let x = exe::utils_random(f().pressing() as i32);
                let y = exe::utils_random(10);
                if x > y {
                    let x = exe::utils_random(player.professionalism() as i32);
                    let y = exe::utils_random(5);
                    if x > y {
                        let x = exe::utils_random(player.player().dirtiness() as i32);
                        let y = exe::utils_random(0x1e);
                        if x < y {
                            let x = exe::utils_random(rating);
                            let y = exe::utils_random(-5);
                            if x > y {
                                return 1;
                            }
                        }
                    }
                }
            }
            if exe::utils_random(ch(non_player::MAN_HANDLING)) != 0 || exe::utils_random(f().pressing() as i32) != 0 {
                return 3;
            }
            let x = exe::utils_random(player.player().dirtiness() as i32);
            let y = exe::utils_random(0x32);
            if x <= y {
                return 3;
            }
            let x = exe::utils_random(rating);
            let y = exe::utils_random(-5);
            if x >= y { 3 } else { 2 }
        }
        _ => 3,
    }
}

/// `Media::post_financial_trouble_news(club)` (SEH frame without a destructor): posts news item 0x1790 of the club in
/// financial trouble to the managers of the nation, or to all for a big club.
///
/// With the club, the nation (`.nation()`), the stadium (`.stadium()`, with a city `stadium::CITY`) and the division
/// (`.division()`), it builds news item 0x1790 in a local (`exe::new_newsitem` with 0) with the data 0 = club id, 1 =
/// reputation (`.reputation()`) and 2 = draw(2) (`exe::utils_random`); a club with reputation 9000 or more in a
/// division with `.reputation()` above 12: to all managers (`exe::news_send_to_all_managers`); otherwise to those of
/// the nation (`exe::news_send_to_nation_managers`). The local news item is 0xe0 bytes (the delivery copies only up to
/// +0xde).
/// Original: `Media::post_financial_trouble_news` (0x74ae60, media.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn post_financial_trouble_news(_this: usize, club: usize) {
    let club = Club(club);
    if club.is_null() || club.nation().addr() == 0 {
        return;
    }
    let sheet = club.stadium();
    if sheet.is_null() || sheet.city() == 0 || club.division().addr() == 0 {
        return;
    }
    covered!("cpk_6 financial trouble");
    let mut local = [0u32; 0x38];
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0x1790, 0);
    exe::newsitem_set_slot(n, 0, read_usize(club.addr()) as u32);
    exe::newsitem_set_slot(n, 1, club.reputation() as i32 as u32);
    let v = exe::utils_random(2); // the news item’s random roll
    exe::newsitem_set_slot(n, 2, v as u32);
    let news = read_usize(G_NEWS);
    let division = club.division();
    if club.reputation() >= 9000 && !division.is_null() && division.reputation() > 12 {
        exe::news_send_to_all_managers(news, n);
    } else {
        exe::news_send_to_nation_managers(news, n, club.nation().addr());
    }
}

/// `Media::pick_rival_manager_id(club)`: returns the id of the manager of a rival of the same league and much bigger,
/// or of a drawn club in a league clash, who passes the draws; or −1.
///
/// With a manager (`.manager()`) with a non-player record (`.non_player()`) and a league (`.division()`; without a
/// league, only a national side, `exe::database_is_national_team`): the first of the manager's rejected list
/// (`exe::staff_get_disliked_staff`) with a manager record and rating (`non_player::CURRENT_REPUTATION`) + 750 < rating
/// (never: the draw(3) there does not happen); then each rival (+0xb3, +0xb7, +0xbb) with a manager who passes the
/// draws, of the same league and with reputation (`.reputation()`) above the club's + 750, with draw(3) ≠ 0; then up to
/// 50 drawn clubs (from `G_CLUB_COUNT` − 2 × `G_NATION_COUNT`) that make a league clash
/// (`FN_COMP_UTIL_GET_LEAGUE_CLASH_TYPE`, with the draw limit as 3rd argument, a leftover on the original's stack) with
/// a manager who passes the draws. Returns the manager's id, or −1.
/// Original: `Media::pick_rival_manager_id` (0x72b940, media.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn pick_rival_manager_id(_this: usize, club: usize) -> u32 {
    let club = Club(club);
    if (club.manager().addr() as u32) == 0 {
        return u32::MAX;
    }
    if (club.division().addr() as u32) == 0 && exe::database_is_national_team(club) == 0 {
        return u32::MAX;
    }
    let manager = Staff((club.manager().addr() as u32) as usize);
    if (manager.non_player().addr() as u32) == 0 {
        return u32::MAX;
    }
    let mut rejeitados = [0usize; 20];
    let mut n = club.addr() as u32; // the argument’s slot: 0x5480f0 clears the byte before counting
    exe::staff_get_disliked_staff(manager, rejeitados.as_mut_ptr() as usize, &mut n as *mut u32 as usize);
    let mut k = 0i8;
    while k < n as u8 as i8 {
        let p = Staff(*rejeitados.as_ptr().add(k as u8 as usize)); // like the original, without checking the size (0x5480f0 gives up to 3)
        if !p.is_null() && (p.non_player().addr() as u32) != 0 {
            let rating = read_i16((p.non_player().addr() as u32) as usize + non_player::CURRENT_REPUTATION) as i32;
            if rating.wrapping_add(0x2ee) < rating && friendly_random(3) != 0 {
                return read_u32(p.addr());
            }
        }
        k = k.wrapping_add(1);
    }
    for rival in [0xb3usize, 0xb7, 0xbb] {
        let r = Club(read_u32(club.addr() + rival) as usize);
        if r.is_null() || (r.manager().addr() as u32) == 0 || !rival_manager_passes_draws(r) {
            continue;
        }
        if (r.division().addr() as u32) != (club.division().addr() as u32) {
            continue;
        }
        let injury_word_0c = |c: Club| c.reputation() as i32;
        if injury_word_0c(club) + 0x2ee >= injury_word_0c(r) {
            continue; // the rival is not much bigger
        }
        if friendly_random(3) != 0 {
            return read_u32((r.manager().addr() as u32) as usize);
        }
    }
    let tie: unsafe extern "C" fn(usize, usize, i32) -> u8 = core::mem::transmute(FN_COMP_UTIL_GET_LEAGUE_CLASH_TYPE);
    let mut b = 0i8;
    while b < 0x32 {
        let limit = (read_u32(G_CLUB_COUNT) as i32).wrapping_sub((read_u32(G_NATION_COUNT) as i32).wrapping_mul(2));
        let i = friendly_random(limit) as usize;
        let c = (read_u32(G_CLUB_TABLE) as usize).wrapping_add(i).wrapping_add(i.wrapping_mul(145).wrapping_mul(4));
        if tie(club.addr(), c, limit) != 0 && read_u32(c + club::MANAGER) != 0 && rival_manager_passes_draws(Club(c)) {
            return read_u32(read_u32(c + club::MANAGER) as usize);
        }
        b += 1;
    }
    u32::MAX
}

/// `Media::queue_manager_fa_complaint_story(club, person, kind, a, b, c)` (SEH for the local news item, no destructor),
/// called by discipline (0x55e300) and by MANAGER_MANAGER (`exe::manager_manager_handle_fa_request`, 0x6ab800): posts
/// news item 0x178e of the manager's complaint to the FA.
///
/// A club with a nation (`.nation()`) and a manager (`.manager()`), and a person: news item 0x178e (the club; the
/// manager, id and keys, or −1; the type; the person, id and keys; a; b; the nation or −1; c) to the nation's managers
/// (`exe::news_send_to_nation_managers`) if the reputation (`.reputation()`) is above 4750, otherwise to the club
/// (`exe::news_send_to_club_manager`).
/// Original: `Media::queue_manager_fa_complaint_story` (0x758de0, media.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn queue_manager_fa_complaint_story(this: usize, club: usize, person: usize, kind: u32, a: u32, b: u32, c: u32) {
    let person = Staff(person);
    let club = Club(club);
    let _ = this;
    if club.is_null() || club.nation().addr() == 0 || club.manager().addr() == 0 || person.is_null() {
        return;
    }
    covered!("cpz_10 news of the complaint to the federation");
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let nt = local.as_mut_ptr() as usize;
    exe::new_newsitem(nt, 0x178e, 0);
    exe::newsitem_set_slot(nt, 0, read_u32(club.addr()));
    let manager = club.manager();
    if !manager.is_null() {
        exe::newsitem_set_slot(nt, 1, read_u32(manager.addr()));
        exe::newsitem_set_slot(nt, 2, read_u32(manager.first_name() + names::ID));
        exe::newsitem_set_slot(nt, 3, read_u32(manager.second_name() + names::ID));
        exe::newsitem_set_slot(nt, 4, read_u32(manager.common_name() + names::ID));
    } else {
        for k in 1..5 {
            exe::newsitem_set_slot(nt, k, u32::MAX);
        }
    }
    exe::newsitem_set_slot(nt, 5, kind as i8 as u32);
    exe::newsitem_set_slot(nt, 6, read_u32(person.addr()));
    exe::newsitem_set_slot(nt, 7, read_u32(person.first_name() + names::ID));
    exe::newsitem_set_slot(nt, 8, read_u32(person.second_name() + names::ID));
    exe::newsitem_set_slot(nt, 9, read_u32(person.common_name() + names::ID));
    exe::newsitem_set_slot(nt, 0xa, a as i8 as u32);
    exe::newsitem_set_slot(nt, 0xb, b as i16 as u32);
    let nation = club.nation().addr();
    exe::newsitem_set_slot(nt, 0xc, if nation != 0 { read_u32(nation) } else { u32::MAX });
    exe::newsitem_set_slot(nt, 0xd, c as i8 as u32);
    let nation = club.nation().addr();
    if nation != 0 && (club.reputation() as i32) > 0x128e {
        exe::news_send_to_nation_managers(read_usize(G_NEWS), nt, nation);
    } else {
        exe::news_send_to_club_manager(read_usize(G_NEWS), nt, club);
    }
}

/// Rule: the media response screen opens on a story news item of the manager, keeping the story's people and clubs as
/// the news kind lays them out.
///
/// `media_response_screen_open(manager, news_id)`: a local NewsItem; no manager: the media.cpp 15228 box; the item not
/// found (`News::find_item_by_id`): the media.cpp 15235 box. Otherwise `open_screen` with the builder 0x7423c0, the
/// handler 0x742de0, single instance, the no-op leave routine 0x5a8f60 and 0; when it opens, from the item's slots
/// (`NewsItem::get_slot`), by its kind: 0xbdf (team story): 4..7 = slots 15..18, 1 = slot 4, 2 = slot 9, 8 = slot 1,
/// 9 = -1; 0xbdd (player story): 4..7 = slots 0..3, 1 = slot 4, 2 = slot 5, 9 = -1; 0xbe6 (sent off): 4..7 = slots
/// 0..3, 1 = slot 9, 2 = 0x82, 8 = 0, 9 = slot 10; 0xbe8 (wants first team): 4..7 = slots 0..3, 1 = slot 8, 2 = 0, 8 =
/// 0, 9 = -1; 0xfbc: 4..7 = slots 0..3, 1 = slot 4, 2 = 0x1f, 9 = slot 16 when slot 15 is set and slot 16 is a club
/// index, otherwise -1; any other kind: 4..7 = slots 0..3, 1 = slot 4, 2 = slot 9, 9 = -1. Parameter 0 = the news id
/// and 3 = 3. Parameter 8 is left as the original's uninitialised local for the kinds that do not set it (here 0: a
/// defect of the original).
/// Original: `media_response_screen_open` (0x741f50, media.cpp, cdecl).
pub(crate) unsafe extern "C" fn media_response_screen_open(manager: usize, news_id: usize) {
    let mut item = [0u8; 0x100];
    let it = item.as_mut_ptr() as usize;
    exe::new_newsitem(it, 0, 0);
    if manager == 0 {
        tel26_error_box(MEDIA_CPP, 0x3b7c);
        return;
    }
    if media_find_news_item(manager, news_id, it) == 0 {
        tel26_error_box(MEDIA_CPP, 0x3b83);
        return;
    }
    if exe::screenmanager_open_screen(G_SCREEN_MANAGER, 0x7423c0usize, 0x742de0usize, 1, 0x5a8f60usize, 0) == 0 {
        return;
    }
    covered!("tel35_4 open media response");
    let slot = |k: u32| exe::newsitem_get_slot(it, k) as usize;
    let none = usize::MAX;
    let (people, p1, p2, p8, p9): ([usize; 4], usize, usize, usize, usize) = match read_u32(it) {
        MEDIA_NEWS_TEAM_STORY => {
            let people = [slot(0xf), slot(0x10), slot(0x11), slot(0x12)];
            (people, slot(4), slot(9), slot(1), none)
        }
        MEDIA_NEWS_PLAYER_STORY => {
            let people = [slot(0), slot(1), slot(2), slot(3)];
            (people, slot(4), slot(5), 0, none)
        }
        MEDIA_NEWS_SENT_OFF => {
            let people = [slot(0), slot(1), slot(2), slot(3)];
            let p1 = slot(9);
            (people, p1, 0x82, 0, slot(0xa))
        }
        MEDIA_NEWS_WANTS_FIRST_TEAM => {
            let people = [slot(0), slot(1), slot(2), slot(3)];
            (people, slot(8), 0, 0, none)
        }
        MEDIA_NEWS_RIVAL_SIGNING => {
            let people = [slot(0), slot(1), slot(2), slot(3)];
            let p1 = slot(4);
            let p9 = if slot(0xf) == 0 {
                none
            } else {
                let c = slot(0x10) as i32;
                if c < 0 || c > read_i32(G_CLUB_COUNT) - 1 { none } else { c as usize }
            };
            (people, p1, 0x1f, 0, p9)
        }
        _ => {
            let people = [slot(0), slot(1), slot(2), slot(3)];
            (people, slot(4), slot(9), 0, none)
        }
    };
    set_screen_param(0, news_id);
    set_screen_param(1, p1);
    set_screen_param(2, p2);
    set_screen_param(3, 3);
    for (k, v) in people.into_iter().enumerate() {
        set_screen_param(4 + k as u32, v);
    }
    set_screen_param(8, p8);
    set_screen_param(9, p9);
}

/// Rule: the media response screen shows the story's question in the club's colours and the three responses, the
/// chosen one in yellow, with Cancel and Ok.
///
/// `media_response_screen_draw()`: a local Text; the club (parameter 1), the story code (2), the chosen response (3)
/// and the person (4, with the name ids 5..7: `database_format_name_from_ids(5, 6, 7, name, 400, 1, 4)` when 4 is
/// above -1). The club's background picture, the menu bar (4, 0), the title (the slot manager's name) in the club's kit
/// colours (kit 1), the subtitle "Select Media Response". The question area (0x6e, 0x8c)-(0x30c, 0x221), kind 2, rows
/// = 0x195 / the height of font 3, with seven column weights read from a two-byte array (2, 17), the rows byte and the
/// next locals (a defect of the original: its seventh weight is an uninitialised stack byte, here 0); the question
/// (`media_question`) drawn wrapped from row 0 (font 3, pale grey). The responses area (same rectangle, weights 2/17,
/// kind 1): from two rows below, responses 1..3 (`Media::format_response_option_label`) as buttons id 0x1485 with data
/// k, the chosen one yellow and the others grey; the first one's widget written to parameter 8. The button area
/// (0x64, 0x22b)-(0x316, 0x24e) with "Cancel" (0x109c) and "Ok" (0x109b).
/// Original: `media_response_screen_draw` (0x7423c0, media.cpp, cdecl).
pub(crate) unsafe extern "C" fn media_response_screen_draw() {
    let text: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    covered!("tel35_4 draw media response");
    let mut tx = [0u32; 8];
    let t = tx.as_mut_ptr() as usize;
    exe::new_text(tx.as_mut_ptr() as *mut usize, 0usize);
    let mut name = [0u8; 0x190];
    let index = get_screen_param(1);
    let code = get_screen_param(2) as u32;
    let chosen = get_screen_param(3) as i32;
    let person = get_screen_param(4) as i32;
    let (n5, n6, n7) = (get_screen_param(5) as u32, get_screen_param(6) as u32, get_screen_param(7) as u32);
    let club = Club(media_club(index));
    if person > -1 {
        exe::database_format_name_from_ids(n5, n6, n7, name.as_mut_ptr(), 0x190, 1, person as u32);
    }
    exe::background_set_club_picture(club, 0, 0);
    exe::menubar_build(4, 0);
    let (mut fore, mut back) = (0u32, 0u32);
    exe::database_get_club_kit_colours(club, 1, &mut fore, &mut back);
    exe::database_format_staff_name(tel26_slot_manager(), JOB_TEXT, 0x7d0, 1);
    exe::screenmanager_add_screen_title(G_SCREEN_MANAGER, back & 0xffff, fore & 0xffff, JOB_TEXT);
    text(JOB_TEXT, 0xa381e0);
    exe::screenmanager_add_screen_subtitle(G_SCREEN_MANAGER, JOB_TEXT, 1);
    let rows = (0x195 / exe::font_get_height(3)) as u8;
    // the original's locals from +0x16: the weights 2, 17, then the rows byte over the low byte of parameter 6 and its
    // three high bytes, then an uninitialised byte (here 0)
    let columns: [u8; 7] = [2, 0x11, rows, (n6 >> 8) as u8, (n6 >> 16) as u8, (n6 >> 24) as u8, 0];
    let area = tel26_add_area(current_human_display(), [0x6e, 0x8c, 0x30c, 0x221, 7, columns.as_ptr() as u32, rows as u32, 0, 2, 0, u32::MAX]);
    let g = |c: usize, at: usize| read_u8(c + at) as i8 as i32;
    let n = name.as_ptr();
    match media_question(code) {
        MediaQuestion::Name(f) => {
            text(JOB_TEXT, f, n);
        }
        MediaQuestion::Plain(f) => {
            text(JOB_TEXT, f);
        }
        MediaQuestion::NameOrPlain(f, plain) => {
            if person > -1 { text(JOB_TEXT, f, n) } else { text(JOB_TEXT, plain) };
        }
        MediaQuestion::Hundred(f) => {
            text(JOB_TEXT, f, 0x64, n);
        }
        MediaQuestion::Club(f, plain) => {
            if person > -1 {
                text(JOB_TEXT, f, g(club.addr(), 0x52), g(club.addr(), 0x52), n, club.addr() + club::SHORT_NAME);
            } else {
                text(JOB_TEXT, plain, g(club.addr(), 0x52), g(club.addr(), 0x52), club.addr() + club::SHORT_NAME);
            }
        }
        MediaQuestion::ClubOrNation(f, nation_text) => {
            if person > -1 {
                text(JOB_TEXT, f, g(club.addr(), 0x52), g(club.addr(), 0x52), n, club.addr() + club::SHORT_NAME);
            } else {
                let nation = read_usize(club.nation().addr() + nation::CONTINENT);
                text(JOB_TEXT, nation_text, g(nation, 0x1e), g(nation, 0x1e), nation + 4);
            }
        }
    }
    exe::text_set_string(t, JOB_TEXT as *const u8);
    let mut line = 0i32;
    tel35_text_draw_wrapped(t, area, 0x6e, 0x30c, &mut line, 3, tel35_colour(G_GUI_COLOUR_PALE_GREY), 0, 0);
    let mut row = line + 2;
    let weights: [u8; 4] = [2, 0x11, 3, 1];
    let responses = tel26_add_area(current_human_display(), [0x6e, 0x8c, 0x30c, 0x221, 2, weights.as_ptr() as u32, rows as u32, 0, 1, 0, u32::MAX]);
    for k in 1..=3i32 {
        exe::media_format_response_option_label(read_usize(G_MEDIA), code, k as u32, JOB_TEXT, 0x7d0);
        let colour = if chosen != k { tel35_colour(G_GUI_COLOUR_GREY) } else { tel35_colour(G_GUI_COLOUR_YELLOW) };
        let w = tel26_area_button([responses, 1, row as u32, 1, 0, 1, 3, colour, JOB_TEXT as u32, MEDIA_RESPONSE_ID, k as u32]);
        if k == 1 {
            set_screen_param(8, w as i16 as isize as usize);
        }
        row += 1;
    }
    let bar = tel26_add_area(current_human_display(), [0x64, 0x22b, 0x316, 0x24e, 2, weights.as_ptr().wrapping_add(2) as u32, 1, 0, 1, 0, u32::MAX]);
    let (grey, pale) = (tel35_colour(G_GUI_COLOUR_GREY), tel35_colour(G_GUI_COLOUR_PALE_GREY));
    text(JOB_TEXT, 0x98a1a0);
    tel26_area_button([bar, 0, 0, 0x30, grey, 0xc, 3, pale, JOB_TEXT as u32, MEDIA_RESPONSE_CANCEL, 0]);
    text(JOB_TEXT, 0x990f7c);
    tel26_area_button([bar, 1, 0, 0x30, grey, 0xc, 3, pale, JOB_TEXT as u32, MEDIA_RESPONSE_OK, 0]);
    exe::drop_text(tx.as_mut_ptr() as *mut usize);
}

/// Rule: on the media response screen a response click colours it yellow and keeps it; Ok with a response logs it,
/// applies it to the story (by the news kind) and marks the news item answered; Cancel closes.
///
/// `media_response_screen_handle_event(item)`: the news id (parameter 0), the club (1), the story code (2), the chosen
/// response (3), the person (4), the other club (9) and the slot manager. In a network game (`[0xb77c84]`) the pending
/// command argument is cleared and -9 comes back. Id 0x1485 (a response): its data k; the three response widgets
/// (from parameter 8) recoloured, yellow the k-th (1, 2, anything else the third) and grey the others; parameter 3 =
/// k; redraw, 0. Id 0x109b (Ok): with no response -9; otherwise the news item (`News::find_item_by_id`), and with a
/// person the story log record (`media_log_response`) gets the response; story code 0x1f with another club and a
/// person warns the squad of the rival (`Media::warn_squad_of_position_rival`); then by the news kind: 0xbdf
/// `apply_team_story_response(club, code, response, person or 0)`, 0xbe6 `apply_sent_off_story_response(person, club,
/// other club, response)`, 0xbe8 `apply_wants_first_team_response(person, club, response)`, any other
/// `apply_player_story_response(person, club, code, response)`; the news item's slot marked with the response
/// (`News::set_item_slot`: 0xd for 0xbdd, 0x12 for 0xbe6 and 0xbe8, 7 for 0xfbc, 0xa otherwise); -9. Id 0x109c
/// (Cancel): -9. Otherwise the menu bar's command, then its object link.
/// Original: `media_response_screen_handle_event` (0x742de0, media.cpp, cdecl).
pub(crate) unsafe extern "C" fn media_response_screen_handle_event(raw: u32) -> i32 {
    let news_id = get_screen_param(0);
    let index = get_screen_param(1);
    let code = get_screen_param(2) as u32;
    let response = get_screen_param(3) as u32;
    let person_index = get_screen_param(4) as i32;
    let other = get_screen_param(9);
    let manager = tel26_slot_manager().addr();
    if read_u32(TEL35_NETWORK_FLAG) != 0 {
        write_u32(G_PENDING_COMMAND_ARG, 0);
        return -9;
    }
    let item = raw as i16;
    let id = tel26_item_id(item) as u32;
    if id == MEDIA_RESPONSE_ID {
        covered!("tel35_4 media response chosen");
        let k = tel26_item_value(item);
        let w = get_screen_param(8) as u32;
        let yellow_at = match k {
            1 => 0,
            2 => 1,
            _ => 2,
        };
        for j in 0..3u32 {
            let colour = if j == yellow_at { G_GUI_COLOUR_YELLOW } else { G_GUI_COLOUR_GREY };
            exe::screenmanager_set_widget_text_colour(G_SCREEN_MANAGER, w.wrapping_add(j), tel35_colour(colour));
        }
        set_screen_param(3, k as usize);
        exe::screenmanager_redraw_screen(G_SCREEN_MANAGER, 0, 0);
        return 0;
    }
    if id == MEDIA_RESPONSE_OK {
        if response == 0 {
            return -9;
        }
        covered!("tel35_4 media response ok");
        let mut news = [0u8; 0x100];
        let it = news.as_mut_ptr() as usize;
        exe::new_newsitem(it, 0, 0);
        media_find_news_item(manager, news_id, it);
        let club = media_club(index);
        let person = media_person(person_index as usize);
        if person_index > -1 {
            media_log_response(person, club, code, read_u32(it), response);
        }
        if code == 0x1f && other != usize::MAX && person_index != -1 {
            exe::media_warn_squad_of_position_rival(read_usize(G_MEDIA), person, media_club(other), club, response);
        }
        let kind = read_u32(it);
        let code_word = (code & 0xffff_0000) | (code as u8 as i8 as i16 as u16 as u32);
        match kind {
            MEDIA_NEWS_TEAM_STORY => {
                if person_index > -1 {
                    let staff_word = (read_u32(G_STAFF_TABLE) & 0xffff_0000) | (code as u8 as i8 as i16 as u16 as u32);
                    exe::media_apply_team_story_response(read_usize(G_MEDIA), club, staff_word, response, person);
                } else {
                    exe::media_apply_team_story_response(read_usize(G_MEDIA), club, code_word, response, 0usize);
                }
            }
            MEDIA_NEWS_SENT_OFF => {
                let f: unsafe extern "thiscall" fn(usize, usize, usize, usize, u32) = core::mem::transmute(FN_MEDIA_APPLY_SENT_OFF_STORY_RESPONSE);
                f(read_usize(G_MEDIA), person, club, media_club(other), response);
            }
            MEDIA_NEWS_WANTS_FIRST_TEAM => {
                let f: unsafe extern "thiscall" fn(usize, usize, usize, u32) = core::mem::transmute(FN_MEDIA_APPLY_WANTS_FIRST_TEAM_RESPONSE);
                f(read_usize(G_MEDIA), person, club, response);
            }
            _ => exe::media_apply_player_story_response(read_usize(G_MEDIA), person, club, code_word, response),
        }
        let slot = match read_u32(it) {
            MEDIA_NEWS_PLAYER_STORY => 0xd,
            MEDIA_NEWS_SENT_OFF | MEDIA_NEWS_WANTS_FIRST_TEAM => 0x12,
            MEDIA_NEWS_RIVAL_SIGNING => 7,
            _ => 0xa,
        };
        exe::news_set_item_slot(read_usize(G_NEWS), manager, news_id, slot, response, 0);
        return -9;
    }
    if id == MEDIA_RESPONSE_CANCEL {
        return -9;
    }
    manager_menu_bar(raw)
}

/// Comparer for `media_response_screen_open`.
pub(crate) unsafe extern "C" fn compare_media_response_screen_open(manager: usize, news_id: usize) {
    // simplification: opening a screen does not run twice; proven in Rust mode
    original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_MEDIA_RESPONSE_SCREEN_OPEN)(manager, news_id)
}

/// Comparer for `media_response_screen_draw`: side by side over the display list; a difference only inside the
/// column weights of one area (+0xbad..+0xbe9 of an `Area`: the question area's seventh weight is an uninitialised
/// stack byte in the original) is not a divergence.
pub(crate) unsafe extern "C" fn compare_media_response_screen_draw() {
    let o = original_fn::<unsafe extern "C" fn()>(IDX_MEDIA_RESPONSE_SCREEN_DRAW);
    let mut reg = screen_build_regions();
    reg.extend(screen_param_regions());
    reg.push((JOB_TEXT, 0x100));
    reg.push((0xae290c, 4));
    reg.extend_from_slice(&crate::rng::STATE_REGIONS);
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&reg, || o(), || crate::rng::without_counting(|| media_response_screen_draw()));
    let areas = current_human_display() + 4;
    let weights_only = mo.0.iter().zip(mr.0.iter()).all(|((a, x), (_, y))| {
        x.iter().zip(y.iter()).enumerate().all(|(i, (p, q))| {
            let at = a + i;
            p == q || (at >= areas && at < areas + 0xf9 * 0xbf1 && (0xbad..0xbe9).contains(&((at - areas) % 0xbf1)))
        })
    });
    SCOREBOARD.record(equal || weights_only, || {
        let dif: Vec<String> = mo.0.iter().zip(mr.0.iter()).filter_map(|((a, x), (_, y))| {
            let k = x.iter().zip(y.iter()).position(|(p, q)| p != q)?;
            Some(format!("{:#x}+{:#x}", a, k))
        }).collect();
        format!("Average response screen (media_response_screen_draw): differences in {:?}", dif)
    });
}

/// Comparer for `media_response_screen_handle_event`.
pub(crate) unsafe extern "C" fn compare_media_response_screen_handle_event(item: u32) -> i32 {
    // simplification: the response, the redraw and the menu bar commands do not run twice; proven in Rust mode
    original_fn::<unsafe extern "C" fn(u32) -> i32>(IDX_MEDIA_RESPONSE_SCREEN_HANDLE_EVENT)(item)
}

/// `Media::write_player_media_story_news_text(news, body, out)`: writes the headline or the body of a media story about
/// a player into the text `out`.
///
/// The headline (`body` 0) is one line by the story kind (slot 9). The body reads the slots (0: the player, 1..3 his
/// names, 4: his club, 5: the subtype, 6: the outlet type, 9: the kind, 10: the reply, 11..14: a second person, 16..18:
/// the squad role, the age and the story bits, 23..26: the third person, the club manager or the human manager, 28:
/// with a match, then the fixture record and the result, or the qualities, the position, the pundit and a fourth
/// person) and writes, in pieces: the outlet's name (the pundit's when the media is local, else the outlet type, plain
/// for the local media or with the adjective of the club's nation), the story by kind (left out, ability, complacency,
/// contribution with the score, criticism by the bits of slot 18, commitment, indiscipline, purchase, the manager rows,
/// attitude, private life, transfer rumour, exclusive, too young, rumours, out of favour, past it, pressure, poor run;
/// the other kinds the programmers' placeholder), how a drawn match was eventually won or lost, then the reply
/// paragraph: the human manager's when he is the third person (support, criticise, ignore), otherwise the club
/// manager's; the text is "%s\n\n%s" of the two, with the links of the persons whose names match, the club's nation
/// (name, short name, ten adjectives), the club, the score and the other club.
///
/// Defects of the original kept: the kind 1 story above subtype 6 writes nothing (the original then prints its
/// uninitialised buffer; the copy an empty text); the headline's names get a size (0x190) larger than their buffers;
/// the headline of kind 0x11 divides by subtype + 1 (a subtype of -1 divides by zero, in both).
/// Original: `Media::write_player_media_story_news_text` (0x72d270, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_player_media_story_news_text(_this: usize, news: usize, body: u32, out: usize) {
    PLAYER_STORY_TRAIL.with(|t| t.borrow_mut().clear());
    if body == 0 {
        return player_story_headline(news, out);
    }
    let mut st = PlayerStory::read(news);
    st.write_outlet();
    st.write_story();
    st.write_reply();
    st.finish(out);
}

/// Comparer for `write_player_media_story_news_text`: the original writes into `out`, the copy into a fresh local Text
/// side by side (the random generator's state, without counting); the strings and the links (text, type and data) must
/// be equal. The message names the last piece the copy ran (headline, outlet, the story kind, the draw result, the
/// reply, the links).
pub(crate) unsafe extern "thiscall" fn compare_write_player_media_story_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_MEDIA_STORY_NEWS_TEXT);
    let mut local = [0usize; 2];
    let lp = local.as_mut_ptr() as usize;
    let mut pieces = Vec::new();
    let (_, _, same_rng, _, _) = crate::comparison::side_by_side(&crate::rng::STATE_REGIONS, || o(this, news, body, out), || {
        crate::rng::without_counting(|| {
            write_player_media_story_news_text(this, news, body, lp);
            pieces = PLAYER_STORY_TRAIL.with(|t| t.borrow().clone());
        })
    });
    let (mo, mr) = (nma3_text_contents(out), nma3_text_contents(lp));
    exe::drop_text(local.as_mut_ptr());
    SCOREBOARD.record(same_rng && mo == mr, || {
        format!("write_player_media_story_news_text(body {}) pieces {:?}; original {:?} {:x?} rust {:?} {:x?}", body, pieces,
            String::from_utf8_lossy(&mo.0), mo.1.iter().map(|l| (String::from_utf8_lossy(&l.0).into_owned(), l.1, l.2)).collect::<Vec<_>>(),
            String::from_utf8_lossy(&mr.0), mr.1.iter().map(|l| (String::from_utf8_lossy(&l.0).into_owned(), l.1, l.2)).collect::<Vec<_>>())
    });
}

/// `Media::write_player_praise_news_text(news, body, out)`: writes the headline or the body of a media story that
/// praises a player, naming the outlet or pundit, a great player, the player and the manager's reply, then links every
/// name in the text.
///
/// Reads the news slots (`exe::newsitem_get_slot`): 0 the player (staff index) and 1-3 his name ids, 4 his club, 5 the
/// kind (0x29..0x34), 7 a nation, 8 the variant, 9 the manager and 10-12 his name ids, 13 the reply, 14 the strength
/// flags, 15 the position flags, 16 a competition, 17 "with a match record"; then, from slot 0x12 or after the match
/// record (`read_match_record_from_news` 0x7e4fa0, which moves the index), a rival club, four values, the great player
/// and his name ids, two nations, a value, the great player's job and club (−1 out of range), the outlet type and
/// pundit, the player's age [inference] and a flag. With a human manager on screen (`G_SCREEN_RECORDS_MANAGER` of
/// `G_SCREEN_MANAGER_CURRENT_SLOT`), the rival club is dropped when values 1 and 4 are 0, the player % 4 is not 0 and
/// the rival is of the manager's nation (his club job's nation, or his own); `home` is set when the player's club is
/// of that nation. The position text (`write_position_name` of the position flags, 0xc8) gives the gender; when the
/// manager is the player himself it reads "player-manager" (gender 0).
///
/// The outlet (`praise_outlet`): the pundit's name (`PunditList::get_pundit_name` of `G_PUNDIT_LIST`) at home with a
/// nation, an outlet type and a pundit; otherwise by type 1..6 and other: national or local newspaper, national or
/// local radio station, magazine, sports paper, website ("{nationality} ..." abroad, `nation_get_nationality_adjective`
/// forms 0x16..0x1a; the magazine's gender is 1 with language 8, the others 0). The great player: his name from the ids,
/// or Bobby Charlton, Diego Maradona, Pelé or Johan Cruyff by (variant + player) % 4. The names of the player and the
/// manager in styles 1 and 5 (`database_format_name_from_ids`, 0x168).
///
/// Body: the first paragraph by kind (one piece each, `praise_body_*`), then the reply (`praise_reply`), joined as
/// "%s\n\n%s" in the text buffer 0xde1f64. Headline (`praise_headline`): "Praise for {club} {position}" when variant % 8
/// is player % 7, otherwise by kind. The text goes to `out` (`exe::text_set_string`) and the links follow
/// (`praise_links`): the match (0x7d3) and its club, the player, the manager and the great player when their ids match
/// (`database_staff_matches_names`, 0x7d7), the great player's club, the rival club and the player's club (0x7d5), the
/// club's nation and its national team under ten adjective forms (0x16..0x1f), three nations and the competition
/// (0x7d0).
///
/// Defect of the original: the match link's text is the frame byte +0x4c, zeroed only in the headline; in the body it is
/// whatever the stack held (the copy writes an empty text in both, and the comparer does not compare that text).
/// Original: `Media::write_player_praise_news_text` (0x744f80, media.cpp, thiscall, ret 0xc).
/// Set when the text used the great player's job gender that the original leaves uninitialised (`legend_job_name`).
pub(crate) static PRAISE_JOB_GENDER_UNSET: AtomicBool = AtomicBool::new(false);

pub(crate) unsafe extern "thiscall" fn write_player_praise_news_text(_this: usize, news: usize, body: u32, out: usize) {
    PRAISE_JOB_GENDER_UNSET.store(false, Relaxed);
    let mut frame = [0u8; praise_frame::SIZE];
    let mut p = praise_read_slots(news, frame.as_mut_ptr() as usize);
    praise_setup(&mut p);
    praise_outlet(&mut p);
    praise_names(&mut p);
    let text = if body != 0 {
        covered!("nma_4 praise body");
        praise_body(&mut p);
        praise_reply(&mut p);
        write_u8(PRAISE_TEXT_BUFFER, 0);
        let sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
        sprintf(PRAISE_TEXT_BUFFER, 0x991948, p.head(), p.reply()); // "%s\n\n%s"
        PRAISE_TEXT_BUFFER
    } else {
        praise_headline(&mut p);
        p.head()
    };
    exe::text_set_string(out, text as *const u8);
    praise_links(&mut p, out);
    PRAISE_LAST_PIECE = p.piece;
}

/// Comparer for `write_player_praise_news_text`: the original writes into `out`; the copy, side by side (the text
/// buffer 0xde1f64 and the generator's state), into a local empty Text; then the strings and the new links (text, type,
/// data) are compared and the local Text is destroyed. A divergence names the piece that wrote the text. The match
/// link's text (0x7d3) is not compared in the body of a kind other than 0x34 (the original's uninitialised frame byte).
pub(crate) unsafe extern "thiscall" fn compare_write_player_praise_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_PRAISE_NEWS_TEXT);
    let before = nma4_links(out).len();
    let mut local = [0usize; 2];
    let lp = local.as_mut_ptr() as usize;
    let est = crate::rng::STATE_REGIONS;
    let regions = [(PRAISE_TEXT_BUFFER, 2000usize), est[0], est[1]];
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions,
        || o(this, news, body, out),
        || crate::rng::without_counting(|| write_player_praise_news_text(this, news, body, lp)));
    let piece = PRAISE_LAST_PIECE;
    let (so, sr) = (nma4_c_text(read_usize(out)), nma4_c_text(read_usize(lp)));
    let lo: Vec<_> = nma4_links(out).into_iter().skip(before).collect();
    let lr = nma4_links(lp);
    let kind = exe::newsitem_get_slot(news, 5);
    let loose = body != 0 && kind != 0x34;
    let links_same = lo.len() == lr.len()
        && lo.iter().zip(lr.iter()).all(|(a, b)| a.1 == b.1 && a.2 == b.2 && (a.0 == b.0 || (loose && a.1 == 0x7d3)));
    // the great player's job gender outside language 4 is the original's uninitialised stack byte: a "{}" left
    // after the job and the article before it are the only differences accepted (and the text buffer then differs)
    let unset = PRAISE_JOB_GENDER_UNSET.load(Relaxed);
    let text_same = so == sr || (unset && same_but_job_gender(&so, &sr));
    SCOREBOARD.record((same || (unset && text_same)) && text_same && links_same, || format!(
        "write_player_praise_news_text(kind {:#x}, body {}, piece {}) text {} links {} ({} x {}) memory {}\n original: {}\n rust:     {}\n links original {:x?}\n links rust {:x?}\n {:x?} x {:x?}",
        kind, body, piece, so == sr, links_same, lo.len(), lr.len(), same, String::from_utf8_lossy(&so), String::from_utf8_lossy(&sr),
        lo.iter().map(|l| (String::from_utf8_lossy(&l.0).into_owned(), l.1, l.2)).collect::<Vec<_>>(),
        lr.iter().map(|l| (String::from_utf8_lossy(&l.0).into_owned(), l.1, l.2)).collect::<Vec<_>>(), mo, mr));
    exe::drop_text(local.as_mut_ptr());
}

/// `Media::write_transfer_rumour_news_text(news, body, out)`: writes the headline or the body of a transfer rumour
/// story into `out`, with the links.
///
/// It reads slots 0 to 14 of the news item (`exe::newsitem_get_slot`): the player (0) and his name ids (1-3), the
/// bidding club (4, −1 none), the kind of lead (5), the fee (6), the agent line kind (7), the player's strength (8)
/// and position (9) flags, the agent (10) and his name ids (11-13) and a flag (14); slot 15 is the number of clubs
/// in the story, read from slot 0x10 on (the list stops at slot 0x32 and then counts as empty; the original keeps it
/// in a 5-club frame array, and longer lists run over the slots kept after it, which the copy reproduces). The
/// player's position name (`write_position_name`) and description (`write_player_description`, with its gender).
/// The nation of the story, by (count + agent + lead + club + player) % 6 with a club: 1-2 the club's nation, 3 the
/// player's nation if its reputation is 6000 or more, 4-5 the first listed club's nation; otherwise none. The
/// "local" flag: the human manager of the current screen (`G_SCREEN_RECORDS_MANAGER`) with no nation, of a club
/// (`.club_job()`) of that nation or, without a club, of that nationality.
/// The headline (`transfer_rumour_headline`) or the body: the lead by kind (`transfer_rumour_lead_kind0`,
/// `_kind1`, `_kind36`, `_other`), the clubs paragraph (`transfer_rumour_clubs`), the agent line
/// (`transfer_rumour_agent_line`) and the links (`transfer_rumour_links`).
/// Original: `Media::write_transfer_rumour_news_text` (0x755860, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_transfer_rumour_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let mut f = [0u32; 0x2c];
    f[0x50 / 4] = slot(0);
    f[0x4c / 4] = slot(1);
    f[0x44 / 4] = slot(2);
    f[0x40 / 4] = slot(3);
    let club = slot(4) as i32;
    let lead = slot(5) as i32;
    f[0x5c / 4] = slot(6);
    f[0x64 / 4] = slot(7);
    f[0x48 / 4] = slot(8);
    let position = slot(9);
    f[0x3c / 4] = slot(10);
    f[0x60 / 4] = slot(11);
    f[0x58 / 4] = slot(12);
    f[0x54 / 4] = slot(13);
    let flag14 = slot(14) as u8;
    let mut count = slot(15) as i32;
    if count > 0 {
        let (mut k, mut i) = (0x10u32, 0usize);
        loop {
            if k == 0x32 {
                count = 0; // the list is too long: no clubs
                break;
            }
            f[0x28 / 4 + i] = slot(k);
            k += 1;
            i += 1;
            if i as i32 >= count {
                break;
            }
        }
    }
    let mut r = Rumour { f, club, lead, position, flag14, count, nation: 0, local: false, desc_gender: 0 };
    let mut desc = [0u8; 0xc8];
    let g = write_position_name(r.position, desc.as_mut_ptr() as usize, 0xc8);
    // the original pushes a seventh argument (1) that the description does not read
    r.desc_gender = write_player_description(r.player(), r.position, r.qualities(), desc.as_mut_ptr() as usize, 0xc8, g as u32) as i8 as i32;
    if r.club > -1 {
        let sum = r.count.wrapping_add(r.agent()).wrapping_add(r.lead).wrapping_add(r.club).wrapping_add(r.player());
        r.nation = match sum % 6 {
            1 | 2 => club_at(r.club as isize).nation().addr(),
            3 => {
                let n = staff_at(r.player() as isize).nation();
                if n.reputation() < 0x1770 { 0 } else { n.addr() } // nma5: the player's nation from 6000
            }
            4 | 5 => club_at(r.listed(0) as isize).nation().addr(),
            _ => 0,
        };
    }
    let manager = Staff(read_usize(G_SCREEN_RECORDS_MANAGER.wrapping_add((read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300))));
    if !manager.is_null() {
        r.local = if r.nation == 0 {
            true
        } else if !manager.club_job().is_null() {
            manager.club_job().nation().addr() == r.nation
        } else {
            manager.nation().addr() == r.nation
        };
    }
    if body == 0 {
        transfer_rumour_headline(&r, out);
        return;
    }
    let (n1, n2, n3) = r.player_names();
    let mut player = [0u8; 0x78];
    let mut player_short = [0u8; 0x78];
    exe::database_format_name_from_ids(n1, n2, n3, player.as_mut_ptr(), 0x78, 1, r.player() as u32);
    exe::database_format_name_from_ids(n1, n2, n3, player_short.as_mut_ptr(), 0x78, 5, r.player() as u32);
    let mut agent = [0u8; 0x78];
    let mut agent_short = [0u8; 0x78];
    if r.agent() > -1 {
        let (a1, a2, a3) = r.agent_names();
        exe::database_format_name_from_ids(a1, a2, a3, agent.as_mut_ptr(), 0x78, 1, r.agent() as u32);
        exe::database_format_name_from_ids(a1, a2, a3, agent_short.as_mut_ptr(), 0x78, 5, r.agent() as u32);
    }
    let fee_value = r.fee();
    let mut fee = [0u8; 0x32];
    let amount = exe::cash_get_display_amount(&fee_value, 6);
    exe::cash_format_money(fee.as_mut_ptr() as usize, 0x32, amount, 6);
    let (p, fp, d) = (player.as_ptr() as usize, fee.as_ptr() as usize, desc.as_ptr() as usize);
    let piece = match r.lead {
        0 => transfer_rumour_lead_kind0(&r, out, p, fp),
        1 => transfer_rumour_lead_kind1(&r, out, p, fp),
        0x24 => transfer_rumour_lead_kind36(&r, out, p, fp, d),
        _ => transfer_rumour_lead_other(&r, out, p, fp),
    };
    transfer_rumour_clubs(&r, out, piece, d);
    transfer_rumour_agent_line(&r, out, player_short.as_ptr() as usize, agent.as_ptr() as usize);
    transfer_rumour_links(&r, out, p, player_short.as_ptr() as usize, agent.as_ptr() as usize);
}

/// Comparer for `write_transfer_rumour_news_text`: the original writes into `out`, the copy into a fresh local Text
/// side by side (the random generator, without counting the copy's draws); the strings and the links (text, type and
/// data) must be equal. The message names the piece that ran (headline; the lead of kind 0, 1, 36 or other, the
/// clubs paragraph and its number of clubs, the agent line).
pub(crate) unsafe extern "thiscall" fn compare_write_transfer_rumour_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_TRANSFER_RUMOUR_NEWS_TEXT);
    let mut local = [0usize; 2];
    let lp = local.as_mut_ptr() as usize;
    let (_, _, same_rng, _, _) = crate::comparison::side_by_side(&crate::rng::STATE_REGIONS, || o(this, news, body, out),
        || crate::rng::without_counting(|| write_transfer_rumour_news_text(this, news, body, lp)));
    let (mo, mr) = (nma5_text_contents(out), nma5_text_contents(lp));
    exe::drop_text(local.as_mut_ptr());
    let piece = TRANSFER_RUMOUR_PIECE.load(Relaxed);
    SCOREBOARD.record(same_rng && mo == mr, || {
        let lead = ["headline", "lead kind 0", "lead kind 1", "lead kind 36", "lead other"][(piece & 0xff).min(4) as usize];
        let agent = ["", ", agent line human", ", agent line quoted"][((piece >> 16) & 3).min(2) as usize];
        format!("write_transfer_rumour_news_text(body {}) piece: {}, clubs {}{}; original {:?} {:x?} rust {:?} {:x?}", body, lead, (piece >> 8) & 0xff, agent,
            String::from_utf8_lossy(&mo.0), mo.1.iter().map(|l| (String::from_utf8_lossy(&l.0).into_owned(), l.1, l.2)).collect::<Vec<_>>(),
            String::from_utf8_lossy(&mr.0), mr.1.iter().map(|l| (String::from_utf8_lossy(&l.0).into_owned(), l.1, l.2)).collect::<Vec<_>>())
    });
}

/// `Media::post_team_media_story(club, kind, person, game, variant, extra)`: posts a media story (news 0xbdf) about a
/// club or national team, logs it and lets a computer manager answer it.
///
/// Nothing before the news start date (`before_news_start_date`), without a club, without a division (unless a
/// national team, `exe::database_is_national_team`), without a nation, without a stadium or its city (unless a
/// national team), without a manager or his sheet (`.non_player()`); a national team only for kinds 0x5a and 0x44;
/// nothing if the story is already in the log (`exe::media_has_logged_story`, type 0xbdf with the kind) or the person
/// is a player below reputation 3500. News item 0xbdf (local, `exe::new_newsitem`): 0 = −1; 1 = the draw by kind
/// (`TEAM_STORY_DRAW_CASE`; some kinds drop the person on a non-zero draw, the others become kind 0x63); 2 = the tone:
/// with the club's reputation at most 4500 + draw(1500) and not a national team, 2 (draw(3) ≤ 1) or 4; otherwise by
/// draw(100): 0 → 6, below 8 → 3, below 35 → 5, below 60 → 0, otherwise 1 (national team or draw(3) non-zero) or 2;
/// 3 = the nation's id; 4 = the club's id; 9 = the kind; 10 = the computer manager's answer
/// (`exe::media_pick_ai_manager_response`, for the answered kinds of `TEAM_STORY_ANSWERED` at a non-human club,
/// otherwise 0); 5 and 6 = the manager's ambition above 15 with temperament below 6, or ambition below 15 with
/// temperament above 14, both with reputation above 5750; 7 = the competition (kinds 0x5a/0x44: the nation's current
/// competition, `exe::nationalteams_get_current_competition`, only if a finals one; 0x5c: the continental
/// competition, `club::CONTINENTAL_COMP_ID`, only if there is one; otherwise the division); 0xb-0xe the manager and
/// his names; 0xf-0x12 the person and his names or −1; 0x13 = whether there is a game (then its record,
/// `exe::fill_match_record_from_fixture` and `exe::write_match_record_to_news`, from slot 0x14 on). From the next
/// free slot: the variant, whether the club was the last one placed in the competition
/// (`exe::comp_util_get_latest_placed_club`), the next hosts (`exe::hostcountry_find_next_hosts`), the extra word, the
/// person's club and club job (jobs 7, 9, 10, 11, 14 and those above 15 as −1) or national team and job (not job 11)
/// or −1 −1, whether he has caps, the shoot-out (0 none, 1 won, 2 lost; nothing for a level one) with a game, and a
/// pundit (`exe::punditlist_pick_random_pundit` by the tone and the nation). Delivery: a non-human club, on a
/// draw(2) non-zero, to its manager; otherwise kinds 0x5a/0x44 to all; 0x5c to the continent; a division above
/// reputation 15 with the club at 9000 or more, to the continent; with the club above 8000 + draw(3000) − (30 × the
/// variant + 1000 above variant 20), kinds 0x50/0x51 above variant 15 and 0x41, 0x5d, 0x61, 0x62, 0x63 to the continent;
/// kind 0x3d to the division on a draw(3) of 0, otherwise to the manager; the others to the division (club below
/// 5000) or to the nation (an English club from 6000 also to Scotland, a Scottish one from 6500 to England, the
/// others also to the club's manager). Then the log (`log_story`) and, for an answered kind at a non-human club, the
/// answer (`Media::apply_team_story_response`, 0x73e870).
/// Original: `Media::post_team_media_story` (0x74b060, media.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn post_team_media_story(this: usize, club: usize, kind: u32, person: usize, game: usize, variant: u32, extra: u32) {
    let club = Club(club);
    let mut person = Staff(person);
    let mut kind = kind;
    let mut record = [0u8; 0x20]; // the match record (a Date at its start)
    exe::date_date_54a110(record.as_mut_ptr() as usize);
    if before_news_start_date() || club.is_null() {
        return;
    }
    let national = || exe::database_is_national_team(club) != 0;
    if club.division().is_null() && !national() {
        return;
    }
    if club.nation().is_null() {
        return;
    }
    if club.stadium().is_null() && !national() {
        return;
    }
    if !national() && club.stadium().city() == 0 {
        return;
    }
    let manager = club.manager();
    if manager.is_null() || manager.non_player().is_null() {
        return;
    }
    let k = kind as u8;
    if national() && k != 0x5a && k != 0x44 {
        return;
    }
    if exe::media_has_logged_story(this, person, club, 0xbdf, k as i8 as i16 as u16 as u32, core::ptr::null()) != 0 {
        return;
    }
    if !person.is_null() && !person.player().is_null() && person.player().current_reputation() < 0xdac {
        return;
    }
    covered!("nma_5 team story");
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xbdf, 0);
    exe::newsitem_set_slot(n, 0, u32::MAX);
    let e = (k as i8 as i32).wrapping_sub(0x3c);
    let case = if (0..0x28).contains(&e) { TEAM_STORY_DRAW_CASE[e as usize] } else { 5 };
    let draw = match case {
        0 => exe::utils_random(3),
        1 => exe::utils_random(4),
        2 => {
            if club.reputation() > 0x1482 {
                (exe::utils_random(2) as u8).wrapping_add(1) as i8 as i32
            } else {
                exe::utils_random(3)
            }
        }
        3 | 4 => {
            let d = exe::utils_random(if case == 3 { 3 } else { 2 });
            if d != 0 {
                person = Staff(0);
            }
            d
        }
        _ => {
            covered!("nma_5 team story other kind");
            kind = (kind & !0xff) | 0x63;
            if exe::utils_random(2) != 0 {
                person = Staff(0);
            }
            0
        }
    };
    let k = kind as u8 as i8;
    exe::newsitem_set_slot(n, 1, draw as u32);
    let tone: u32 = if (club.reputation() as i32) > exe::utils_random(0x5dc) + 0x1194 || national() {
        let d = exe::utils_random(100) as u8 as i8;
        if d == 0 {
            6
        } else if d < 8 {
            3
        } else if d < 0x23 {
            5
        } else if d < 0x3c {
            0
        } else if national() || exe::utils_random(3) != 0 {
            1
        } else {
            2
        }
    } else if (0..=1).contains(&exe::utils_random(3)) {
        2
    } else {
        4
    };
    exe::newsitem_set_slot(n, 2, tone);
    exe::newsitem_set_slot(n, 3, read_u32(club.nation().addr()));
    exe::newsitem_set_slot(n, 4, read_u32(club.addr()));
    exe::newsitem_set_slot(n, 9, k as i32 as u32);
    let a = (k as i32).wrapping_sub(0x3e);
    let answered = !((0..0x21).contains(&a) && TEAM_STORY_ANSWERED[a as usize] == 0);
    let reply = if answered && exe::human_manager_is_human_club(club, 0, 1, 0, 0) == 0 {
        exe::media_pick_ai_manager_response(this, manager, person, k as i16 as u16 as u32) // nma5: the AI manager's answer
    } else {
        0
    };
    exe::newsitem_set_slot(n, 0xa, reply);
    let rep = manager.non_player().current_reputation();
    exe::newsitem_set_slot(n, 5, (manager.ambition() > 0xf && manager.temperament() < 6 && rep > 0x1676) as u32);
    exe::newsitem_set_slot(n, 6, (manager.ambition() < 0xf && manager.temperament() > 0xe && rep > 0x1676) as u32);
    let k = k as u8;
    let comp = if k == 0x5a || k == 0x44 {
        let nt = read_usize(G_NATIONAL_TEAMS);
        if exe::national_teams_is_finals_comp(nt, exe::nationalteams_get_current_competition(nt, club.nation())) == 0 {
            return;
        }
        read_u32(exe::nationalteams_get_current_competition(read_usize(G_NATIONAL_TEAMS), club.nation()))
    } else if k == 0x5c {
        let c = club.continental_comp_id();
        if c == u32::MAX {
            return;
        }
        c
    } else {
        read_u32(club.division().addr())
    };
    exe::newsitem_set_slot(n, 7, comp);
    exe::newsitem_set_slot(n, 0xb, read_u32(manager.addr()));
    exe::newsitem_set_slot(n, 0xc, read_u32(manager.first_name() + names::ID));
    exe::newsitem_set_slot(n, 0xd, read_u32(manager.second_name() + names::ID));
    exe::newsitem_set_slot(n, 0xe, read_u32(manager.common_name() + names::ID));
    if !person.is_null() {
        exe::newsitem_set_slot(n, 0xf, read_u32(person.addr()));
        exe::newsitem_set_slot(n, 0x10, read_u32(person.first_name() + names::ID));
        exe::newsitem_set_slot(n, 0x11, read_u32(person.second_name() + names::ID));
        exe::newsitem_set_slot(n, 0x12, read_u32(person.common_name() + names::ID));
    } else {
        for s in 0xf..=0x12 {
            exe::newsitem_set_slot(n, s, u32::MAX);
        }
    }
    let mut c: u8 = 0x14;
    if game != 0 {
        exe::newsitem_set_slot(n, 0x13, 1);
        exe::fill_match_record_from_fixture(game, club, record.as_mut_ptr() as usize);
        exe::write_match_record_to_news(record.as_mut_ptr() as usize, n, &mut c);
    } else {
        exe::newsitem_set_slot(n, 0x13, 0);
    }
    let mut put = |v: u32| {
        exe::newsitem_set_slot(n, c as i8, v);
        c = c.wrapping_add(1);
    };
    put(variant as i8 as i32 as u32);
    let latest = exe::comp_util_get_latest_placed_club(read_usize(G_CLUB_COMP_TABLE).wrapping_add((comp as usize).wrapping_mul(0x6b)), 0);
    put((latest == club.addr()) as u32);
    let (mut host_a, mut host_b) = (0u32, u32::MAX);
    exe::hostcountry_find_next_hosts(read_usize(G_HOST_COUNTRY), comp, &mut host_a, &mut host_b);
    put(host_a);
    put(host_b);
    put(extra);
    let caps = if !person.is_null() {
        let cj = person.club_job();
        let nj = person.national_job();
        if !cj.is_null() {
            put(read_u32(cj.addr()));
            let j = person.job_for_club() as i8 as i32;
            put(if (1..=0xf).contains(&j) && TEAM_STORY_JOB_HIDDEN[(j - 1) as usize] == 0 { j as u32 } else { u32::MAX });
        } else if !nj.is_null() && person.job_for_nation() != 0xb {
            put(read_u32(nj.addr()));
            put(person.job_for_nation() as i8 as i32 as u32);
        } else {
            put(u32::MAX);
            put(u32::MAX);
        }
        person.int_apps() != 0
    } else {
        put(u32::MAX);
        put(u32::MAX);
        false
    };
    put(caps as u32);
    if game != 0 {
        let g = Fixture(game);
        let (h, w) = (g.home_penalties(), g.away_penalties());
        if h == -1 {
            put(0);
        } else if h > w {
            put(if g.home_club() == club { 1 } else { 2 });
        } else if h < w {
            put(if g.away_club() == club { 1 } else { 2 });
        }
    }
    let nation = club.nation();
    let pundit = exe::punditlist_pick_random_pundit(read_usize(G_PUNDIT_LIST), club, tone, if !nation.is_null() { read_i32(nation.addr()) } else { -1 });
    put(pundit as u32);
    if exe::human_manager_is_human_club(club, 1, 1, 0, 0) == 0 && exe::utils_random(2) != 0 {
        team_story_deliver(n, 1, club.addr());
    } else {
        team_story_deliver_by_kind(n, club, k, variant as u8 as i8);
    }
    if TEAM_STORY_DRY_RUN.load(Relaxed) {
        TEAM_STORY_LOGGED.store(true, Relaxed);
        TEAM_STORY_LOG_PERSON.store(person.addr(), Relaxed);
        TEAM_STORY_LOG_KIND.store(kind, Relaxed);
        TEAM_STORY_LOG_REPLY.store(reply, Relaxed);
        return;
    }
    log_story(this, person.addr(), club.addr(), 0xbdf, kind, reply);
    if answered && exe::human_manager_is_human_club(club, 0, 1, 0, 0) == 0 {
        exe::media_apply_team_story_response(this, club, k as i8 as i16 as u16 as u32, reply, person);
    }
}

/// Comparer for `post_team_media_story`: the copy runs as a rehearsal (without delivering, logging or answering) and
/// the original from the same random state. Must be equal: the copy's random draws are the beginning of the
/// original's (the deliveries' automatic replies and the answer draw afterwards); the original logged the story
/// (one more record of type 0xbdf for the club, the person, the kind and the answer, dated today) exactly when the
/// copy would; and each human manager whose inbox (News +8: 12 bytes per human) advanced received the copy's news
/// item (type +0..4 and data +5..0xd6); with no delivery planned, no inbox advances.
pub(crate) unsafe extern "thiscall" fn compare_post_team_media_story(this: usize, club: usize, kind: u32, person: usize, game: usize, variant: u32, extra: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize, usize, u32, u32)>(IDX_POST_TEAM_MEDIA_STORY);
    let news = read_usize(G_NEWS);
    let boxes = if news != 0 { read_usize(news + 8) } else { 0 };
    let boxes_before: Vec<(i32, i32)> = if boxes != 0 { (0..0x10).map(|k| (read_i32(boxes + 12 * k), read_i32(boxes + 12 * k + 4))).collect() } else { Vec::new() };
    let log_before = read_i32(this + media_fields::STORY_LOG_COUNT);
    // 0x4afd80 (the latest placed club) re-sorts the competition history with the CRT's unstable qsort on every call:
    // the rehearsal's call leaves another order of tied rows for the original's (batches 365 and 374: the "latest
    // placed" slot, 0x20 with a game, 0x15 without), so the history goes back with the generator's state
    let mut regions = crate::rng::STATE_REGIONS.to_vec();
    let history = read_usize(G_CLUB_COMP_HISTORY_TABLE);
    if history != 0 {
        regions.push((history, read_i32(G_CLUB_COMP_HISTORY_COUNT).max(0) as usize * 0x1a));
    }
    let before = crate::comparison::MemorySnapshot::read(&regions);
    TEAM_STORY_DRY_RUN.store(true, Relaxed);
    TEAM_STORY_DELIVERIES.store(0, Relaxed);
    TEAM_STORY_LOGGED.store(false, Relaxed);
    let (_, rr) = crate::rng::trace(|| crate::rng::without_counting(|| post_team_media_story(this, club, kind, person, game, variant, extra)));
    TEAM_STORY_DRY_RUN.store(false, Relaxed);
    let (deliveries, logged, built) = (TEAM_STORY_DELIVERIES.load(Relaxed), TEAM_STORY_LOGGED.load(Relaxed), *core::ptr::addr_of!(TEAM_STORY_BUILT));
    before.write_back();
    // the item the original hands to its first send; a nested story (from the answer) leaves the outer capture alone
    let owner = !TEAM_STORY_CAPTURE.swap(true, Relaxed);
    if owner {
        TEAM_STORY_SENT_SEEN.store(false, Relaxed);
    }
    let (_, ro) = crate::rng::trace(|| o(this, club, kind, person, game, variant, extra));
    let sent_seen = owner && TEAM_STORY_SENT_SEEN.load(Relaxed);
    let sent = *core::ptr::addr_of!(TEAM_STORY_SENT);
    if owner {
        TEAM_STORY_CAPTURE.store(false, Relaxed);
    }
    // the log: a record of this story, dated today, exactly when the copy logs one
    let mut found = false;
    let log_after = read_i32(this + media_fields::STORY_LOG_COUNT);
    if logged {
        let p = TEAM_STORY_LOG_PERSON.load(Relaxed);
        let want_person = if p != 0 { read_u32(p) } else { u32::MAX };
        for i in 0..log_after.max(0) as usize {
            let e = read_usize(this).wrapping_add(i * 0x17);
            if read_u32(e + story_log_entry::TYPE) == 0xbdf && read_u32(e + story_log_entry::PERSON_B) == read_u32(club)
                && read_u32(e + story_log_entry::PERSON_A) == want_person
                && read_i16(e + story_log_entry::SUBTYPE) == TEAM_STORY_LOG_KIND.load(Relaxed) as u8 as i8 as i16
                && read_u8(e + story_log_entry::RESPONSE) == TEAM_STORY_LOG_REPLY.load(Relaxed) as u8
                && read_u32(e) == read_u32(G_CURRENT_DATE)
            {
                found = true;
                break;
            }
        }
    }
    let log_same = if logged { found && log_after > log_before } else { log_after == log_before };
    // the item the original sent must be the copy's; what changes in an inbox after the send (other routines) only goes
    // into the message (compared at the send since batch 365; the byte that differed there was slot 0x20, the latest
    // placed club: see the history snapshot above). Without the capture (a nested story) the inbox item is compared
    let (mut delivered, mut news_same) = (0, true);
    let mut diffs: Vec<(usize, u8, u8)> = Vec::new(); // (offset, original, built): sent (or inbox) x copy
    let mut later: Vec<(usize, u8, u8)> = Vec::new(); // (offset, inbox, sent): changed in the inbox after the send
    if sent_seen && (sent[0..4] != built[0..4] || sent[5..0xd6] != built[5..0xd6]) {
        news_same = false;
        diffs.extend((0..0xd6).filter(|&i| i != 4 && sent[i] != built[i]).take(24).map(|i| (i, sent[i], built[i])));
    }
    let boxes = if news != 0 { read_usize(news + 8) } else { 0 };
    if boxes != 0 && boxes_before.len() == 0x10 {
        for (k, &(start, next)) in boxes_before.iter().enumerate() {
            let e = boxes + 12 * k;
            if read_i32(e + 4) == next && read_i32(e) == start {
                continue;
            }
            delivered += 1;
            let v = if start == -1 { read_i32(e) } else { next }; // the first news item opens the ring at the start
            let s = read_usize(news).wrapping_add((v as usize).wrapping_mul(0xdf));
            let g = core::slice::from_raw_parts(s as *const u8, 0xdf);
            if sent_seen {
                later.extend((0..0xd6).filter(|&i| i != 4 && g[i] != sent[i]).take(24).map(|i| (i, g[i], sent[i])));
            } else if g[0..4] != built[0..4] || g[5..0xd6] != built[5..0xd6] {
                news_same = false;
                diffs.extend((0..0xd6).filter(|&i| i != 4 && g[i] != built[i]).take(24).map(|i| (i, g[i], built[i])));
            }
        }
    }
    let same = ro.len() >= rr.len() && ro[..rr.len()] == rr[..] && log_same && news_same && (deliveries != 0 || delivered == 0)
        && (!owner || (deliveries != 0) == sent_seen);
    SCOREBOARD.record(same, || format!("post_team_media_story(club {:#x}, kind {:#x}) draws original {:?} rust {:?}; logged {} found {} log {} -> {}; deliveries {} sent {} delivered {} news equal {} differing bytes (offset, original, built) {:x?}; changed in the inbox after the send (offset, inbox, sent) {:x?}",
        club, kind as u8, ro, rr, logged, found, log_before, log_after, deliveries, sent_seen, delivered, news_same, diffs, later));
    if !later.is_empty() {
        crate::registro::linha(&format!("post_team_media_story(club {:#x}, kind {:#x}): changed in the inbox after the send (offset, inbox, sent) {:x?}", club, kind as u8, later));
    }
}

/// `Media::apply_player_story_response(player, club, topic, response)`: the effects of the manager's answer (1, 2, 3)
/// to a media story about one of his players.
///
/// Nothing without the player, the club, the club's manager (+0xcf) with a staff sheet (`.non_player()`), the player's
/// contract (`exe::contract_manager_get_contract`) or, for a club that is not a national team
/// (`exe::database_is_national_team`), its division's object in `G_COMP_OBJECT_TABLE` with the stats (+8). The weight of
/// the story effects is the club's stat 3 there (`exe::comp_stats_get_club_stat`, as a float; 0 for a national team).
/// Then by topic: 0x25 `respond_to_position_rival_story`, 0x1f `respond_to_transfer_interest_story`, 0x20
/// `respond_to_outburst_story`, the rest `respond_to_other_player_story`.
///
/// Called by the computer manager's answer to a new story (`create_player_media_story`, 0x72d1ed), the outburst
/// (0x733f97, answer 0), the human manager's answer screen (0x743275), the praise story (0x744f52) and the transfer
/// rumour (`process_transfer_interest`, 0x7551dd).
/// Original: `Media::apply_player_story_response` (0x741020, media.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn apply_player_story_response(this: usize, player: usize, club: usize, topic: u32, response: u32) {
    let (player, club) = (Staff(player), Club(club));
    if club.is_null() || player.is_null() {
        return;
    }
    let manager = club.manager();
    if manager.is_null() || manager.non_player().is_null() {
        return;
    }
    let contract = Contract(exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), player));
    if contract.is_null() {
        return;
    }
    let comp_object = |c: Club| read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add(4 * read_usize(c.division().addr())));
    if exe::database_is_national_team(club) == 0 && (club.division().is_null() || comp_object(club) == 0) {
        return;
    }
    let mut stats = 0usize;
    if exe::database_is_national_team(club) == 0 {
        stats = read_usize(comp_object(club) + 8);
        if stats == 0 {
            return;
        }
    }
    let age = player.age() as i8;
    let chairman = club.chairman();
    let chairman_weight = if chairman.is_null() {
        0.5
    } else {
        ((chairman.ambition() as i32) - 10) as f64 * read_f64(rdata::F64_0_05) + read_f64(rdata::F64_1)
    };
    let stat = if stats != 0 { exe::comp_stats_get_club_stat(stats, club, 3) as f32 } else { 0.0 };
    match topic as u16 {
        0x25 => respond_to_position_rival_story(this, player, club, manager, contract, response),
        0x1f => respond_to_transfer_interest_story(player, club, manager, contract, response),
        0x20 => respond_to_outburst_story(this, player, club, chairman_weight, stat, response),
        _ => respond_to_other_player_story(this, player, club, contract, age, stat, topic, response),
    }
}

/// Comparer for `apply_player_story_response`: the rehearsal of the copy, then the original, by piece
/// (`player_story_response_piece`).
///
/// The copy runs first with `MEDIA_REACTION_DRY_RUN`: it stops (and the comparison falls back on the original alone)
/// at a call that may post news (the apology, the confidence adjustments, the story effects, the complaint: the whole
/// of the outburst and other-story pieces) or at event flags or contract flags that would make the player request a
/// transfer. Otherwise the regions it wrote are kept, put back, the original runs and they must come out equal: the
/// random generator, `G_CONTRACT_LOOKUP_RESULT`, the club's row in [[`G_MANAGER_MANAGER`]] (0x49 bytes), the player's
/// personality bytes (`.ambition()` .. `.temperament()`), his preferences' favourite and disliked staff (24 bytes), his
/// contract (0x50 bytes) and, for him and the 50 squad slots, the player record's work rate and morale. Inside a
/// recorded tape unit: only the original.
pub(crate) unsafe extern "thiscall" fn compare_apply_player_story_response(this: usize, player: usize, club: usize, topic: u32, response: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32)>(IDX_APPLY_PLAYER_STORY_RESPONSE);
    if player == 0 || club == 0 || read_usize(G_MANAGER_MANAGER) == 0 || is_recording() {
        return o(this, player, club, topic, response);
    }
    let (p, c) = (Staff(player), Club(club));
    let lookup = read_usize(G_CONTRACT_LOOKUP_RESULT);
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.push((G_CONTRACT_LOOKUP_RESULT, 4));
    reg.push((manager_manager_row(c), 0x49));
    reg.push((p.addr() + staff::AMBITION, 7));
    let pref = p.staff_preferences();
    if pref != 0 {
        reg.push((pref + preferences::STAFF_FAVOURITE_STAFF1, 24));
    }
    let k = exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), p);
    if k != 0 {
        reg.push((k, 0x50));
    }
    for s in core::iter::once(player).chain((0..50usize).map(|j| c.squad(j))) {
        let sheet = if s != 0 { Staff(s).player() } else { PlayerSheet(0) };
        if !sheet.is_null() {
            reg.push((sheet.addr() + player_sheet::WORK_RATE, 2));
        }
    }
    write_usize(G_CONTRACT_LOOKUP_RESULT, lookup); // the lookups above do not count
    let before = crate::comparison::MemorySnapshot::read(&reg);
    MEDIA_REACTION_DRY_RUN.store(true, Relaxed);
    MEDIA_REACTION_STOPPED.store(false, Relaxed);
    crate::rng::pause_trace(|| crate::rng::without_counting(|| apply_player_story_response(this, player, club, topic, response)));
    MEDIA_REACTION_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&reg);
    before.write_back();
    if MEDIA_REACTION_STOPPED.load(Relaxed) {
        covered!("nma_6 player story only in the original");
        return o(this, player, club, topic, response);
    }
    o(this, player, club, topic, response);
    let mo = crate::comparison::MemorySnapshot::read(&reg);
    SCOREBOARD.record(mo == mr, || {
        let dif: Vec<usize> = mo.0.iter().zip(mr.0.iter()).flat_map(|(a, b)| (0..a.1.len()).filter(move |&i| a.1[i] != b.1[i]).map(move |i| a.0 + i)).take(16).collect();
        format!("apply_player_story_response [{}] (player {:#x}, club {:#x}, topic {:#x}, response {}) differences at {:x?}",
            player_story_response_piece(topic), player, club, topic as u16, response as i8, dif)
    });
}

/// `News::find_item_by_id(manager, id, out)` (0x786b70, thiscall on [0xb7431c], ret 0xc).
pub(crate) unsafe fn media_find_news_item(manager: usize, id: usize, item: usize) -> u32 {
    exe::news_find_item_by_id(read_usize(G_NEWS), manager, (id) as usize as u32, item)
}

/// The club of a club index (the club table entry, `club::SIZE` each).
pub(crate) unsafe fn media_club(index: usize) -> usize {
    read_usize(G_CLUB_TABLE).wrapping_add((index as u32).wrapping_mul(club::SIZE as u32) as usize)
}

/// The person of a staff index (the staff table entry, `staff::SIZE` each).
pub(crate) unsafe fn media_person(index: usize) -> usize {
    read_usize(G_STAFF_TABLE).wrapping_add((index as u32).wrapping_mul(staff::SIZE as u32) as usize)
}

/// The question of each story code 1..0x82 (the original's two-level jump table at 0x742d58/0x742cc4); the others
/// read 0xa36cf8 with 100 and the name.
pub(crate) fn media_question(code: u32) -> MediaQuestion {
    use MediaQuestion::*;
    match code {
        0x82 => Name(0xa38164),
        0x3c => Plain(0xa380f4),
        0x3f => NameOrPlain(0xa38090, 0xa38044),
        0x5f => NameOrPlain(0xa37fe0, 0xa37f90),
        0x60 => NameOrPlain(0xa37f24, 0xa37ed0),
        0x42 => NameOrPlain(0xa37e58, 0xa37df4),
        0x43 => NameOrPlain(0xa37d90, 0xa37d44),
        0x44 => Club(0xa37ccc, 0xa37c6c),
        0x5a => Club(0xa37bf8, 0xa37b9c),
        0x5c => ClubOrNation(0xa37b1c, 0xa37ab4),
        0x3d => Plain(0xa37a3c),
        0x52 => Name(0xa379b0),
        0x5b => Plain(0xa37954),
        0x61..=0x63 => NameOrPlain(0xa378dc, 0xa3787c),
        0x5d | 0x41 => NameOrPlain(0xa37740, 0xa376dc),
        0x40 => NameOrPlain(0xa37810, 0xa377b4),
        0x28..=0x34 => Hundred(0xa3766c),
        0xc => Name(0xa375c8),
        0x1 => Hundred(0xa37554),
        0x9 => Name(0xa374e4),
        0x25 => Hundred(0xa3745c),
        0x1e => Name(0xa373e4),
        0x20 => Name(0xa37374),
        0x1f => Name(0xa372e8),
        0x21 => Name(0xa37264),
        0x22 => Name(0xa371e8),
        0x8 => Hundred(0xa37160),
        0x6 => Name(0xa370d4),
        0x7 => Hundred(0xa3704c),
        0x23 => Hundred(0xa36fc4),
        0xd => Hundred(0xa36f5c),
        0x11 => Hundred(0xa36ee4),
        0x3 => Hundred(0xa36e70),
        0x13 => Hundred(0xa36de4),
        0xa => Hundred(0xa36d60),
        _ => Hundred(0xa36cf8),
    }
}

/// The story log record the media response is written into (0x17 bytes, searched with `bsearch` in the media log
/// [media + 0], count [media + 8], comparer 0x757ee0): a exe::date_date_54a110(`Date::Date`), the person's and the club's ids (-1 for
/// none), a zero byte, the story code (its low byte sign-extended to a word) and the news kind.
pub(crate) unsafe fn media_log_response(person: usize, club: usize, code: u32, kind: u32, response: u32) {
    let mut key = [0u8; 0x18];
    let k = key.as_mut_ptr() as usize;
    exe::date_date_54a110(k);
    write_u32(k + 8, if person != 0 { read_u32(person) } else { u32::MAX });
    write_u32(k + story_log_entry::PERSON_B, if club != 0 { read_u32(club) } else { u32::MAX });
    write_u8(k + story_log_entry::RESPONSE, 0);
    write_u16(k + story_log_entry::SUBTYPE, code as u8 as i8 as i16 as u16);
    write_u32(k + story_log_entry::TYPE, kind);
    let average = read_usize(G_MEDIA);
    let found = exe::crt_bsearch(k, read_usize(average), read_u32(average + 8), 0x17, 0x757ee0usize);
    if found != 0 {
        write_u8(found + story_log_entry::RESPONSE, response as u8);
    }
}

/// The headline (`body` 0): by the story kind (slot 9), with the player's name in form 5 (slots 0..3) and the second
/// person's (slots 11..14); links: the player, the second person, the club (short name and name) and its nation (to
/// the national team).
pub(crate) unsafe fn player_story_headline(news: usize, out: usize) {
    player_story_piece("headline");
    covered!("nma_3 headline");
    let s = |k: i8| exe::newsitem_get_slot(news, k as u32) as i32;
    let player = s(0);
    let names = [s(1), s(2), s(3)];
    let club = s(4);
    let subtype = s(5);
    s(6);
    s(6); // the original asks for slot 6 twice and never for 7 and 8
    let kind = s(9);
    s(10);
    let second = s(11);
    let second_names = [s(12), s(13), s(14)];
    s(18);
    s(23);
    s(24);
    s(25);
    s(26);
    let mut mask_text = [0u8; 0x200];
    let mask = s(0x20);
    let mask_text_fn: unsafe extern "C" fn(u32, usize, u32) -> u8 = core::mem::transmute(PLAYER_STORY_POSITION_MASK_GET_TEXT);
    mask_text_fn(mask as u32, mask_text.as_mut_ptr() as usize, 1);
    let c = Club(read_usize(G_CLUB_TABLE).wrapping_add((club as usize).wrapping_mul(club::SIZE)));
    let mut name = [0u8; 0x200];
    let mut second_name = [0u8; 0x200];
    let mut text = [0u8; 0x1388];
    // the size given (0x190) is larger than the original's buffers (0xc8 and 0x78)
    exe::database_format_name_from_ids(names[0] as u32, names[1] as u32, names[2] as u32, name.as_mut_ptr(), 0x190, 5, player as u32);
    if second != -1 {
        exe::database_format_name_from_ids(second_names[0] as u32, second_names[1] as u32, second_names[2] as u32, second_name.as_mut_ptr(), 0x190, 5, player as u32);
    } else {
        second_name[0] = 0;
    }
    let (t, n) = (text.as_mut_ptr(), name.as_ptr());
    let (short, g) = (c.addr() + club::SHORT_NAME, (c.short_gender_name() as i8) as i32);
    match kind {
        0x23 => story_lang!(t, 0xa18e14, n),
        0xe => story_lang!(t, 0xa18dd4, 0x64, n),
        4 => story_lang!(t, 0xa18da4, n),
        0xd => story_lang!(t, 0xa18d64, n),
        0x11 => match (club / (subtype + 1) + player) % 3 {
            0 => story_lang!(t, 0xa18c94, 0x64, n),
            1 => story_lang!(t, 0xa18cdc, n),
            _ => story_lang!(t, 0xa18d18, 0x64, n),
        },
        0 => match subtype % 3 {
            0 => story_lang!(t, 0xa18c60, n),
            1 => story_lang!(t, 0xa18c2c, n),
            _ => story_lang!(t, 0xa18bf8, n),
        },
        9 if subtype == 0 || subtype == 1 => story_lang!(t, 0xa18b50, 0x64, second_name.as_ptr(), n),
        9 => story_lang!(t, 0xa18bb4, 0x64, n),
        0x13 | 0x21 | 0xa => story_lang!(t, 0xa188d8, g, g, short),
        0x22 => story_lang!(t, 0xa18b18, n),
        8 => story_lang!(t, 0xa18ad4, 0x64, n),
        3 => story_lang!(t, 0xa18aa0, n),
        5 => story_lang!(t, 0xa18a68, n),
        7 => story_lang!(t, 0xa18a34, n),
        6 => story_lang!(t, 0xa189d0, 0x64, g, g, n, short),
        0xc => story_lang!(t, 0xa18990, 0x64, n),
        0x25 => story_lang!(t, 0xa18950, n),
        _ => story_lang!(t, 0xa18910, 0x64, n),
    }
    exe::text_set_string(out, text.as_ptr());
    let rec = read_usize(G_STAFF_TABLE).wrapping_add((player as usize).wrapping_mul(staff::SIZE));
    if exe::database_staff_matches_names(rec, names[0] as u32, names[1] as u32, names[2] as u32, 0usize) != 0 {
        exe::text_add_link(out, name.as_ptr(), 0x7d7, rec);
    }
    if second > -1 {
        let rec = read_usize(G_STAFF_TABLE).wrapping_add((second as usize).wrapping_mul(staff::SIZE));
        if exe::database_staff_matches_names(rec, second_names[0] as u32, second_names[1] as u32, second_names[2] as u32, 0usize) != 0 {
            exe::text_add_link(out, second_name.as_ptr(), 0x7d7, rec);
        }
    }
    if club == -1 {
        return;
    }
    exe::text_add_link(out, (c.addr() + club::SHORT_NAME) as *const u8, 0x7d5, c);
    exe::text_add_link(out, (c.addr() + club::NAME) as *const u8, 0x7d5, c);
    let n = c.nation().addr();
    let t = exe::database_get_national_team(n);
    exe::text_add_link(out, (c.nation().addr() + 4) as *const u8, 0x7d5, t);
}

/// The string and the links (text, type, data) of a Text object (`+0` the string, `+4` the link list; each link holds
/// its text at +0, the type at +0xc8 and the data at +0xcc).
pub(crate) unsafe fn nma3_text_contents(t: usize) -> (Vec<u8>, Vec<(Vec<u8>, u32, u32)>) {
    let text = |p: usize| if p == 0 { Vec::new() } else { core::ffi::CStr::from_ptr(p as *const core::ffi::c_char).to_bytes().to_vec() };
    let mut links = Vec::new();
    let l = read_usize(t + 4);
    if l != 0 {
        list_rewind(l);
        loop {
            let e = exe::llist_get_next(l);
            if e == 0 {
                break;
            }
            links.push((text(e), read_u32(e + text_link::KIND), read_u32(e + text_link::DATA)));
        }
    }
    (text(read_usize(t)), links)
}

/// Reads the news slots in the original's order (the match record moves the index of the slots after 17).
pub(crate) unsafe fn praise_read_slots(news: usize, base: usize) -> Praise {
    let s = |k: u32| exe::newsitem_get_slot(news, k);
    let player = s(0) as i32;
    let names = [s(1), s(2), s(3)];
    let club_index = s(4) as i32;
    let kind = s(5) as i32;
    s(6);
    let nation_a = s(7) as i32;
    let variant = s(8) as i32;
    let manager = s(9) as i32;
    let manager_names = [s(10), s(11), s(12)];
    let response = s(13) as i32;
    let strengths = s(14);
    let position = s(15);
    let comp = s(16) as i32;
    let has_match = s(17);
    let mut record = [0u8; 0x20];
    exe::date_date_54a110(record.as_mut_ptr() as usize);
    let mut k: u8 = 0x12;
    if has_match != 0 {
        exe::read_match_record_from_news(news, &mut k, record.as_mut_ptr());
    }
    let mut next = || {
        let v = exe::newsitem_get_slot(news, k as u32);
        k = k.wrapping_add(1);
        v
    };
    let rival_club = next() as i32;
    let (m1, m2, m3, m4) = (next() as i32, next() as i32, next() as i32, next() as i32);
    let legend = next() as i32;
    let legend_names = [next(), next(), next()];
    let (nation_b, nation_c, m11) = (next() as i32, next() as i32, next() as i32);
    let legend_job = next() as i32;
    let mut legend_club = next() as i32;
    let (outlet_type, pundit, age, m17) = (next() as i32, next() as i32, next() as i32, next() as i32);
    if legend_club < 0 || legend_club >= read_i32(G_CLUB_COUNT) {
        legend_club = -1;
    }
    let club = read_usize(G_CLUB_TABLE).wrapping_add((club_index as usize).wrapping_mul(club::SIZE));
    Praise {
        base, player, names, club_index, club, kind, nation_a, variant, manager, manager_names, response, strengths,
        position, comp, has_match, rival_club, m1, m2, m3, m4, legend, legend_names, nation_b, nation_c, m11,
        legend_job, legend_club, outlet_type, pundit, age, m17, home: false, pos_gender: 0, outlet_gender: 0,
        job_gender: 0, record, piece: "",
    }
}

/// The human manager's nation test (drops the rival club, sets `home`) and the position text.
pub(crate) unsafe fn praise_setup(p: &mut Praise) {
    let human = Staff(read_usize(G_SCREEN_RECORDS_MANAGER.wrapping_add((read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300))));
    if !human.is_null() {
        let club_nation = |c: i32| read_usize(read_usize(G_CLUB_TABLE).wrapping_add((c as usize).wrapping_mul(club::SIZE)) + club::NATION);
        let job = human.club_job();
        let mine = if !job.is_null() { job.nation().addr() } else { human.nation().addr() };
        if p.m1 == 0 && p.m4 == 0 && p.rival_club > -1 && praise_rem(p.player, 4) != 0 && club_nation(p.rival_club) == mine {
            covered!("nma_4 praise rival dropped");
            p.rival_club = -1;
        }
        if club_nation(p.club_index) == mine {
            p.home = true;
        }
    }
    p.pos_gender = exe::write_position_name(p.position, p.pos(), 0xc8, 1) as u32;
    let staff_of = |i: i32| read_usize(G_STAFF_TABLE).wrapping_add((i as usize).wrapping_mul(staff::SIZE));
    if staff_of(p.manager) == staff_of(p.player) {
        Praise::format()(p.pos(), 0xa242e0); // "player-manager"
        p.pos_gender &= 0xffff_ff00;
    }
}

/// The outlet's name and gender byte (see the routine's header).
pub(crate) unsafe fn praise_outlet(p: &mut Praise) {
    let f = Praise::format();
    let out = p.at(praise_frame::OUTLET);
    let nation = p.nation();
    if nation != 0 && p.outlet_type != -1 && p.pundit != -1 && p.home {
        covered!("nma_4 praise pundit");
        exe::punditlist_get_pundit_name(read_usize(G_PUNDIT_LIST), p.outlet_type as u32, p.pundit as u32, out, &mut p.outlet_gender);
        return;
    }
    covered!("nma_4 praise outlet type");
    // by type: (home text, form, abroad text)
    let (home, form, abroad) = match p.outlet_type.wrapping_sub(1) {
        0 => (0xa242cc, 0x16, 0xa24294), // national newspaper
        1 => (0xa24284, 0x17, 0xa24250), // local newspaper
        2 => (0xa24238, 0x18, 0xa24208), // national radio station
        3 => (0xa241f4, 0x18, 0xa241bc), // local radio station
        4 => (0xa241b0, 0x19, 0xa24184), // magazine
        5 => (0xa24174, 0x1a, 0xa24144), // sports paper
        _ => (0xa2413c, 0x1a, 0xa24110), // website
    };
    if p.home {
        f(out, home);
    } else {
        exe::nation_get_nationality_adjective(nation, p.adj(), 0x78, form);
        f(out, abroad, 0x64, p.adj());
    }
    p.outlet_gender = if p.outlet_type.wrapping_sub(1) == 4 { (exe::langlib_get_language() == 8) as u8 } else { 0 };
}

/// The great player's name and the names of the player and the manager.
pub(crate) unsafe fn praise_names(p: &mut Praise) {
    let ids = |b: usize, n: [u32; 3], size: u32, style: u32, who: i32| {
        exe::database_format_name_from_ids(n[0], n[1], n[2], b as *mut u8, size, style, who as u32);
    };
    if p.legend > -1 {
        ids(p.lname_buf(), p.legend_names, 0x78, 1, p.legend);
    } else {
        let k = praise_rem(p.variant.wrapping_add(p.player), 4);
        let name = praise_frame::LEGENDS[if (0..3).contains(&k) { k as usize } else { 3 }];
        let n = (0..).take_while(|&i| read_u8(name + i) != 0).count() + 1;
        core::ptr::copy_nonoverlapping(name as *const u8, p.lname_buf() as *mut u8, n); // strcpy
    }
    ids(p.full(), p.names, 0x168, 1, p.player);
    ids(p.short(), p.names, 0x168, 5, p.player);
    ids(p.at(praise_frame::MANAGER_FULL), p.manager_names, 0x168, 1, p.manager);
    ids(p.at(praise_frame::MANAGER_SHORT), p.manager_names, 0x168, 5, p.manager);
}

/// The first paragraph of the body, by kind.
pub(crate) unsafe fn praise_body(p: &mut Praise) {
    match p.kind.wrapping_sub(0x29) {
        0 => praise_body_future_international(p),
        1 => praise_body_youngster(p),
        2 => praise_body_praised(p),
        4 => praise_body_on_the_rise(p),
        5 => praise_body_big_move(p),
        6 => praise_body_attitude(p),
        7 => praise_body_world_class(p),
        8 => praise_body_world_class_b(p),
        9 => praise_body_impresses(p),
        10 => praise_body_world_stage(p),
        11 => praise_body_competition(p),
        _ => praise_body_call_up(p),
    }
}

/// The second paragraph: the reply of the manager (slot 13: 1, 2, 3 for none, other a blank), in the second person
/// when the manager is the human on screen, by kind (and, for the players' age [inference], by value 16 against 24
/// and 34, or 36 with value 17).
/// Original: part of `Media::write_player_praise_news_text` (0x749d35..0x74a30c).
pub(crate) unsafe fn praise_reply(p: &mut Praise) {
    let f = Praise::format();
    let (r, short) = (p.reply(), p.short());
    let manager = p.at(praise_frame::MANAGER_FULL);
    let k = p.kind.wrapping_sub(0x29);
    let k = if (0..12).contains(&k) { k } else { -1 };
    let staff_of = |i: i32| read_usize(G_STAFF_TABLE).wrapping_add((i as usize).wrapping_mul(staff::SIZE));
    let human = read_usize(G_SCREEN_RECORDS_MANAGER.wrapping_add((read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300)));
    let older = if p.m17 != 0 { p.age > 0x24 } else { p.age > 0x22 };
    let blank = || {
        let sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
        sprintf(r, 0x9f1308); // " "
    };
    if human == staff_of(p.manager) {
        covered!("nma_4 praise reply human");
        match p.response {
            1 => match k {
                0 => {
                    f(r, 0xa3aaa0);
                }
                1 => {
                    f(r, 0xa3aa38, short);
                }
                3 => {
                    f(r, 0xa3a9d8);
                }
                4 | 7 => {
                    f(r, 0xa3a978, short);
                }
                5 => {
                    f(r, 0xa3aafc);
                }
                6 => {
                    f(r, 0xa3ab4c);
                }
                8 => {
                    f(r, 0xa3a908, short);
                }
                9 => {
                    f(r, 0xa3a8a0, 0x64, short);
                }
                10 => {
                    f(r, 0xa3a7c8, 0x64, short);
                }
                11 => {
                    f(r, 0xa3a83c, 0x64, short);
                }
                _ => {
                    f(r, 0xa3a754, 0x64, short);
                }
            },
            2 => match k {
                0 | 1 | 4 | 5 | 7 => {
                    f(r, 0xa3b008, 0x64, short);
                }
                3 => {
                    f(r, 0xa3af90, short);
                }
                6 => {
                    f(r, 0xa3b05c, 0x64, short);
                }
                8 => {
                    f(r, 0xa3af08, short);
                }
                9 => {
                    f(r, 0xa3ae80, short);
                }
                10 => {
                    f(r, 0xa3ad8c, short);
                }
                11 => {
                    f(r, 0xa3adf8, short);
                }
                _ => {
                    let t = if older {
                        0xa3ac40
                    } else if p.age >= 0x18 {
                        0xa3aba4
                    } else {
                        0xa3ad04
                    };
                    f(r, t, short);
                }
            },
            3 => {
                f(r, 0xa3b0e0); // "You have chosen not to reply to this press statement."
            }
            _ => blank(),
        }
    } else {
        covered!("nma_4 praise reply manager");
        match p.response {
            1 => match k {
                0 => {
                    f(r, 0xa39f14, manager);
                }
                1 => {
                    f(r, 0xa39e84, manager, short);
                }
                3 => {
                    f(r, 0xa39e00, manager);
                }
                4 | 7 => {
                    f(r, 0xa39d80, manager, short);
                }
                5 => {
                    f(r, 0xa39f98, manager);
                }
                6 => {
                    f(r, 0xa3a010, manager);
                }
                8 => {
                    f(r, 0xa39d0c, manager, short);
                }
                9 => {
                    f(r, 0xa39c80, 0x64, manager, short);
                }
                10 => {
                    f(r, 0xa39b5c, 0x64, manager, short);
                }
                11 => {
                    f(r, 0xa39bf8, 0x64, manager, short);
                }
                _ => {
                    f(r, 0xa39ac4, 0x64, manager, short);
                }
            },
            2 => {
                let t = match k {
                    0 | 1 | 4 | 5 | 7 => 0xa3a630,
                    3 => 0xa3a588,
                    6 => 0xa3a6ac,
                    8 => 0xa3a4d8,
                    9 => 0xa3a430,
                    10 => 0xa3a2ec,
                    11 => 0xa3a384,
                    _ => {
                        if older {
                            0xa3a14c
                        } else if p.age >= 0x18 {
                            0xa3a08c
                        } else {
                            0xa3a238
                        }
                    }
                };
                f(r, t, 0x64, 0x64, manager, short);
            }
            3 => {
                f(r, 0x9f1308); // " "
            }
            _ => blank(),
        }
    }
}

/// The headline: "Praise for {club} {position}" when variant % 8 is player % 7 (C remainders), otherwise by kind:
/// rated highly, a 'future international' or set for call-up (0x29, by (variant + player) % 3), shows promise, given
/// boost or youngster praised (0x2a, the same), praised, set for call-up, on the rise, big move close, attitude
/// praised, world class talent (0x30, 0x31), impresses at {club}, tipped to shine on world stage, lights up or stars in
/// {competition} (0x34, by (variant × player) % 17 above 6), touted (other kinds). The match link's text (frame +0x4c)
/// is emptied.
/// Original: part of `Media::write_player_praise_news_text` (0x74a33f..0x74a5d4).
pub(crate) unsafe fn praise_headline(p: &mut Praise) {
    covered!("nma_4 praise headline");
    p.piece = "headline";
    let f = Praise::format();
    let (h, short) = (p.head(), p.short());
    write_u8(p.at(0x4c), 0);
    if praise_rem(p.variant, 8) == praise_rem(p.player, 7) {
        f(h, 0xa39a70, p.cg(), p.cg(), p.pg(), p.pg(), p.cname(), p.pos());
        return;
    }
    let three = praise_rem(p.variant.wrapping_add(p.player), 3);
    match p.kind.wrapping_sub(0x29) {
        0 => {
            let t = match three {
                0 => 0xa39900,
                1 => 0xa39930,
                _ => 0xa3996c,
            };
            f(h, t, short);
        }
        1 => {
            let t = match three {
                0 => 0xa39864,
                1 => 0xa39894,
                _ => 0xa398cc,
            };
            f(h, t, short);
        }
        2 => {
            f(h, 0xa39708, short);
        }
        3 => {
            f(h, 0xa3996c, short);
        }
        4 => {
            f(h, 0xa399a0, short);
        }
        5 => {
            f(h, 0xa39a04, short);
        }
        6 => {
            f(h, 0xa39a3c, 0x64, short);
        }
        7 | 8 => {
            f(h, 0xa399d0, short);
        }
        9 => {
            f(h, 0xa39810, p.cg(), p.cg(), short, p.cname());
        }
        10 => {
            f(h, 0xa39734, short);
        }
        11 => {
            let (compg, compname) = praise_comp(p);
            let t = if praise_rem(p.variant.wrapping_mul(p.player), 0x11) > 6 { 0xa397c0 } else { 0xa39774 };
            f(h, t, compg, compg, short, compname);
        }
        _ => {
            f(h, 0xa396e0, short);
        }
    }
}

/// The links of the text (see the routine's header).
pub(crate) unsafe fn praise_links(p: &mut Praise, out: usize) {
    covered!("nma_4 praise links");
    let link = |name: usize, kind: u32, data: usize| {
        exe::text_add_link(out, name as *const u8, kind, data);
    };
    let staff_of = |i: i32| read_usize(G_STAFF_TABLE).wrapping_add((i as usize).wrapping_mul(staff::SIZE));
    let club_of = |i: i32| read_usize(G_CLUB_TABLE).wrapping_add((i as usize).wrapping_mul(club::SIZE));
    let national = |n: usize| exe::database_get_national_team(n);
    let rec = p.record.as_ptr() as usize;
    if p.has_match != 0 {
        // Match_Stats::fixture_entry_matches(index, club a, club b, day, year) (thiscall, ret 0x14; the dwords pushed)
        if exe::match_stats_fixture_entry_matches(read_usize(G_MATCH_STATS), read_i32(rec + club_match_record::MATCH_STATS_SLOT), read_i32(rec + club_match_record::CLUB_ID), read_i32(rec + club_match_record::OPPONENT_ID), read_i32(rec), read_i32(rec + 2)) != 0 {
            link(p.at(0x4c), 0x7d3, read_usize(rec + club_match_record::MATCH_STATS_SLOT));
        }
        let c = club_of(read_i32(rec + club_match_record::OPPONENT_ID));
        link(c + club::NAME, 0x7d5, c);
    }
    if p.player > -1 && p.player < read_i32(G_STAFF_COUNT)
        && exe::database_staff_matches_names(staff_of(p.player), p.names[0], p.names[1], p.names[2], 0usize) != 0
    {
        link(p.full(), 0x7d7, staff_of(p.player));
        link(p.short(), 0x7d7, staff_of(p.player));
    }
    if p.manager > -1
        && exe::database_staff_matches_names(staff_of(p.manager), p.manager_names[0], p.manager_names[1], p.manager_names[2], 0usize) != 0
    {
        link(p.at(praise_frame::MANAGER_FULL), 0x7d7, staff_of(p.manager));
        link(p.at(praise_frame::MANAGER_SHORT), 0x7d7, staff_of(p.manager));
    }
    if p.legend > -1
        && exe::database_staff_matches_names(staff_of(p.legend), p.legend_names[0], p.legend_names[1], p.legend_names[2], 0usize) != 0
    {
        link(p.lname_buf(), 0x7d7, staff_of(p.legend));
    }
    for c in [p.legend_club, p.rival_club] {
        if c != -1 {
            let r = Club(club_of(c));
            link(r.addr() + club::SHORT_NAME, 0x7d5, r.addr());
            link(r.addr() + club::NAME, 0x7d5, r.addr());
        }
    }
    if p.club_index != -1 {
        link(p.cname(), 0x7d5, p.club);
        link(p.lname(), 0x7d5, p.club);
        let n = p.nation();
        link(n + 4, 0x7d5, national(n));
        link(n + nation::SHORT_NAME, 0x7d5, national(n));
        for form in 0x16..=0x1f {
            exe::nation_get_nationality_adjective(n, p.adj(), 0x78, form);
            link(p.adj(), 0x7d5, national(n));
        }
    }
    for i in [p.nation_a, p.nation_b, p.nation_c] {
        if i != -1 {
            let n = read_usize(G_NATION_TABLE).wrapping_add((i as usize).wrapping_mul(nation::SIZE));
            link(n + nation::SHORT_NAME, 0x7d5, national(n));
            link(n + 4, 0x7d5, national(n));
        }
    }
    if p.comp != -1 {
        let c = read_usize(G_CLUB_COMP_TABLE).wrapping_add((p.comp as usize).wrapping_mul(0x6b));
        link(c + competition::NAME, 0x7d0, c);
        link(c + competition::SHORT_NAME, 0x7d0, c);
    }
}

/// The bytes of a C string (empty for a null pointer).
pub(crate) unsafe fn nma4_c_text(p: usize) -> Vec<u8> {
    let mut v = Vec::new();
    if p == 0 {
        return v;
    }
    let mut k = 0;
    while read_u8(p + k) != 0 {
        v.push(read_u8(p + k));
        k += 1;
    }
    v
}

/// The links of a Text object (`+4` the link list): the list's cursor (+0xa) starts at its head (+2) and each step
/// (as `0x68d1b0` does) takes the node's link (+0) and moves to the next (+6); a link holds its text at +0, its type at
/// +0xc8 and its data at +0xcc. The cursor is put back afterwards.
pub(crate) unsafe fn nma4_links(text: usize) -> Vec<(Vec<u8>, u32, u32)> {
    let mut v = Vec::new();
    let list = read_usize(text + 4);
    if list == 0 {
        return v;
    }
    let saved = read_u32(list + llist::CURSOR);
    write_u32(list + llist::CURSOR, read_u32(list + 2));
    loop {
        let node = read_usize(list + llist::CURSOR);
        if node == 0 {
            break;
        }
        let link = read_usize(node);
        write_u32(list + llist::CURSOR, read_u32(node + 6));
        v.push((nma4_c_text(link), read_u32(link + text_link::KIND), read_u32(link + text_link::DATA)));
    }
    write_u32(list + llist::CURSOR, saved);
    v
}

/// The headline of the transfer rumour: the player's short name (style 5) with "unsettled" / "fuels transfer talk"
/// (lead 36: by the player's id even or odd; "eyes ... move" when there is no bidding club and the first listed club
/// is a club), otherwise by the player's id % 3: 0 "transfer speculation", 1 "rumours" (more than one club) or
/// "rumour", 2 "... lead chase for ..." (more than one club, the first one's short name), "... linked with ..." (one
/// club) or "rumour". The name links to the player (`exe::database_staff_matches_names`, type 0x7d7), the bidding
/// club and every listed club (type 0x7d5).
pub(crate) unsafe fn transfer_rumour_headline(r: &Rumour, out: usize) {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    covered!("nma_5 rumour headline");
    TRANSFER_RUMOUR_PIECE.store(0, Relaxed);
    let (n1, n2, n3) = r.player_names();
    let mut player = [0u8; 0x190];
    exe::database_format_name_from_ids(n1, n2, n3, player.as_mut_ptr(), 0x190, 5, r.player() as u32);
    let p = player.as_ptr() as usize;
    let first = r.listed(0);
    if r.lead == 0x24 {
        if r.club == -1 && first > r.club {
            let sg = rumour_club_short_gender(first);
            format(RUMOUR_TEXT, 0xa53c94, sg, sg, p, rumour_club_short(first)); // "... eyes ... move"
        } else if r.player() % 2 != 0 {
            format(RUMOUR_TEXT, 0xa53c58, p); // "... fuels transfer talk"
        } else {
            format(RUMOUR_TEXT, 0xa53c24, p); // "... unsettled"
        }
    } else {
        match r.player() % 3 {
            0 => {
                format(RUMOUR_TEXT, 0xa53ae0, p); // "... transfer speculation"
            }
            1 => {
                format(RUMOUR_TEXT, if r.count > 1 { 0xa53b1c } else { 0xa53b4c }, p); // "... rumours" / "... rumour"
            }
            _ => {
                let sg = rumour_club_short_gender(first);
                if r.count > 1 {
                    format(RUMOUR_TEXT, 0xa53bd0, sg, sg, rumour_club_short(first), p); // "... lead chase for ..."
                } else if r.count == 1 {
                    format(RUMOUR_TEXT, 0xa53b7c, sg, sg, p, rumour_club_short(first)); // "... linked with ..."
                } else {
                    format(RUMOUR_TEXT, 0xa53b4c, p);
                }
            }
        }
    }
    exe::text_set_string(out, RUMOUR_TEXT as *const u8);
    let person = staff_at(r.player() as isize);
    if exe::database_staff_matches_names(person, n1, n2, n3, 0usize) != 0 {
        exe::text_add_link(out, p as *const u8, 0x7d7, person); // nma5: the headline's player link
    }
    if r.club > -1 {
        exe::text_add_link(out, rumour_club_name(r.club) as *const u8, 0x7d5, club_at(r.club as isize));
    }
    for i in 0..r.count.max(0) as usize {
        exe::text_add_link(out, rumour_club_name(r.listed(i)) as *const u8, 0x7d5, club_at(r.listed(i) as isize));
    }
}

/// The body lead of kind 0: the first listed club (without a bidding club), the bidding club and the first listed
/// club, or both with the fee. Returns the piece (1).
pub(crate) unsafe fn transfer_rumour_lead_kind0(r: &Rumour, out: usize, player: usize, fee: usize) -> u8 {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    covered!("nma_5 rumour lead kind 0");
    let first = r.listed(0);
    let (g0, n0) = (rumour_club_gender(first), rumour_club_name(first));
    if r.club == -1 {
        format(RUMOUR_TEXT, 0xa5441c, 0x64, g0, g0, player, n0);
    } else {
        let (g4, n4) = (rumour_club_gender(r.club), rumour_club_name(r.club));
        if r.fee() == 0 {
            format(RUMOUR_TEXT, 0xa54398, g4, g4, g0, g0, n4, player, n0);
        } else {
            format(RUMOUR_TEXT, 0xa54300, g4, g4, g0, g0, n4, player, fee, n0);
        }
    }
    exe::text_set_string(out, RUMOUR_TEXT as *const u8);
    1
}

/// The body lead of kind 1: the first listed club and the player (a foreign manager's lead names the nation by its
/// short name), with the bidding club, and with the fee (then the foreign lead uses the nationality adjective, form
/// 0x1c). Returns the piece (2).
pub(crate) unsafe fn transfer_rumour_lead_kind1(r: &Rumour, out: usize, player: usize, fee: usize) -> u8 {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    covered!("nma_5 rumour lead kind 1");
    let first = r.listed(0);
    let (g0, n0) = (rumour_club_gender(first), rumour_club_name(first));
    let nation = Nation(r.nation);
    if r.fee() == 0 {
        if r.club == -1 {
            if r.local {
                format(RUMOUR_TEXT, 0xa54b14, g0, g0, n0, player);
            } else {
                let sg = nation.short_gender_name() as i8 as i32;
                format(RUMOUR_TEXT, 0xa54a6c, sg, sg, g0, g0, nation.addr() + nation::SHORT_NAME, n0, player);
            }
        } else {
            let (g4, n4) = (rumour_club_gender(r.club), rumour_club_name(r.club));
            if r.local {
                format(RUMOUR_TEXT, 0xa549ac, g0, g0, g4, g4, n0, n4, player);
            } else {
                let sg = nation.short_gender_name() as i8 as i32;
                format(RUMOUR_TEXT, 0xa548d0, sg, sg, g0, g0, g4, g4, nation.addr() + nation::SHORT_NAME, n0, n4, player);
            }
        }
    } else if r.club == -1 {
        format(RUMOUR_TEXT, 0xa54b14, g0, g0, n0, player);
    } else if r.local {
        let (g4, n4) = (rumour_club_gender(r.club), rumour_club_name(r.club));
        format(RUMOUR_TEXT, 0xa54808, g0, g0, g4, g4, n0, n4, player, fee);
    } else {
        let mut adjective = [0u8; 0x78];
        exe::nation_get_nationality_adjective(nation, adjective.as_mut_ptr() as usize, 0x78, 0x1c);
        let (g4, n4) = (rumour_club_gender(r.club), rumour_club_name(r.club));
        format(RUMOUR_TEXT, 0xa54724, 0x64, 0x64, g0, g0, g4, g4, adjective.as_ptr() as usize, n0, n4, player, fee);
    }
    exe::text_set_string(out, RUMOUR_TEXT as *const u8);
    2
}

/// The body lead of kind 36: the first listed club and the player (with his description and its gender when there is
/// a bidding club, and the fee when there is one). Returns the piece (3).
pub(crate) unsafe fn transfer_rumour_lead_kind36(r: &Rumour, out: usize, player: usize, fee: usize, desc: usize) -> u8 {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    covered!("nma_5 rumour lead kind 36");
    let first = r.listed(0);
    let (g0, n0) = (rumour_club_gender(first), rumour_club_name(first));
    let gd = r.desc_gender;
    if r.club == -1 {
        format(RUMOUR_TEXT, 0xa5504c, 0x64, g0, g0, player, n0);
    } else {
        let (g4, n4) = (rumour_club_gender(r.club), rumour_club_name(r.club));
        if r.fee() == 0 {
            format(RUMOUR_TEXT, 0xa54f7c, g4, g4, gd, gd, g0, g0, n4, desc, player, n0);
        } else {
            format(RUMOUR_TEXT, 0xa54e84, g4, g4, gd, gd, g0, g0, n4, desc, player, n0, fee);
        }
    }
    exe::text_set_string(out, RUMOUR_TEXT as *const u8);
    3
}

/// The body lead of the other kinds: like kind 0 with other texts. Returns the piece (4).
pub(crate) unsafe fn transfer_rumour_lead_other(r: &Rumour, out: usize, player: usize, fee: usize) -> u8 {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    covered!("nma_5 rumour lead other");
    let first = r.listed(0);
    let (g0, n0) = (rumour_club_gender(first), rumour_club_name(first));
    if r.club == -1 {
        format(RUMOUR_TEXT, 0xa55578, 0x64, g0, g0, player, n0);
    } else {
        let (g4, n4) = (rumour_club_gender(r.club), rumour_club_name(r.club));
        if r.fee() == 0 {
            format(RUMOUR_TEXT, 0xa554a4, 0x64, g0, g0, g4, g4, player, n0, n4);
        } else {
            format(RUMOUR_TEXT, 0xa553f4, 0x64, g4, g4, g0, g0, player, fee, n4, n0); // nma5: the fee in the lead
        }
    }
    exe::text_set_string(out, RUMOUR_TEXT as *const u8);
    4
}

/// The clubs paragraph of the body: with 2 to 5 listed clubs, the 2nd to the 5th by name (the texts by the lead
/// piece; with 2 clubs, kind 36 adds the player's description and the other kinds, for a foreign manager, the
/// nationality adjective, form 0x18), appended to the text.
pub(crate) unsafe fn transfer_rumour_clubs(r: &Rumour, out: usize, piece: u8, desc: usize) {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    if !(2..=5).contains(&r.count) {
        TRANSFER_RUMOUR_PIECE.store(piece as u32, Relaxed);
        return;
    }
    covered!("nma_5 rumour clubs");
    TRANSFER_RUMOUR_PIECE.store(piece as u32 | (r.count as u32) << 8, Relaxed);
    let g = |i: usize| rumour_club_gender(r.listed(i));
    let n = |i: usize| rumour_club_name(r.listed(i));
    // the texts of 3, 4 and 5 clubs by piece (kind 0, kind 1, kind 36, other)
    let (t3, t4, t5) = match piece {
        1 => (0xa54224, 0xa54188, 0xa540c8),
        2 => (0xa54628, 0xa54578, 0xa544a4),
        3 => (0, 0xa54c90, 0xa54ba0),
        _ => (0xa55240, 0xa55194, 0xa550c0),
    };
    let gd = r.desc_gender;
    match r.count {
        2 => match piece {
            1 => {
                format(RUMOUR_TEXT, 0xa542a4, g(1), g(1), n(1));
            }
            2 => {
                format(RUMOUR_TEXT, 0xa546b8, g(1), g(1), n(1));
            }
            3 => {
                format(RUMOUR_TEXT, 0xa54df4, g(1), g(1), gd, gd, n(1), desc);
            }
            _ => {
                if r.local {
                    format(RUMOUR_TEXT, 0xa55370, g(1), g(1), n(1));
                } else {
                    let mut adjective = [0u8; 0x78];
                    exe::nation_get_nationality_adjective(r.nation, adjective.as_mut_ptr() as usize, 0x78, 0x18);
                    format(RUMOUR_TEXT, 0xa552cc, 0x64, g(1), g(1), adjective.as_ptr() as usize, n(1));
                }
            }
        },
        3 => {
            if piece == 3 {
                format(RUMOUR_TEXT, 0xa54d4c, gd, gd, g(1), g(1), g(2), g(2), desc, n(1), n(2));
            } else {
                format(RUMOUR_TEXT, t3, g(1), g(1), g(2), g(2), n(1), n(2));
            }
        }
        4 => {
            format(RUMOUR_TEXT, t4, g(1), g(1), g(2), g(2), g(3), g(3), n(1), n(2), n(3));
        }
        _ => {
            format(RUMOUR_TEXT, t5, g(1), g(1), g(2), g(2), g(3), g(3), g(4), g(4), n(1), n(2), n(3), n(4));
        }
    }
    rumour_append(out, RUMOUR_TEXT);
}

/// The agent line of the body, appended to the text (empty for the other kinds): when the agent is the human manager
/// of the current screen, by the agent line kind (slot 7): 1 the player's own words (two texts by the flag of slot
/// 14), 2 three texts (the flag, then without a fee and with a fee), 3 a fixed text; otherwise 1 and 2 quote the
/// agent (his full name) on the bidding club (its short name).
pub(crate) unsafe fn transfer_rumour_agent_line(r: &Rumour, out: usize, player_short: usize, agent: usize) {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let mut line = [0u8; 0x190];
    let l = line.as_mut_ptr() as usize;
    let human = r.agent() > -1
        && staff_at(r.agent() as isize).addr() == read_usize(G_SCREEN_RECORDS_MANAGER.wrapping_add((read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300)));
    if human {
        covered!("nma_5 rumour agent human");
        TRANSFER_RUMOUR_PIECE.fetch_or(1 << 16, Relaxed);
        match r.agent_kind() {
            1 => {
                if r.flag14 != 0 {
                    format(l, 0xa53e90, 0x64, player_short);
                } else {
                    format(l, 0xa53e20, player_short);
                }
            }
            2 => {
                if r.flag14 != 0 {
                    format(l, 0xa54038, player_short);
                } else if r.fee() == 0 {
                    format(l, 0xa53fb8, player_short);
                } else {
                    format(l, 0xa53f38, player_short);
                }
            }
            3 => {
                format(l, 0xa54094);
            }
            _ => {}
        }
    } else {
        covered!("nma_5 rumour agent quoted");
        TRANSFER_RUMOUR_PIECE.fetch_or(2 << 16, Relaxed);
        let k = r.agent_kind();
        if k == 1 || k == 2 {
            let sg = rumour_club_short_gender(r.club);
            format(l, if k == 1 { 0xa53ce0 } else { 0xa53d7c }, sg, sg, rumour_club_short(r.club), agent, player_short);
        }
    }
    rumour_append(out, l);
}

/// The links of the body: the player's two names (when `exe::database_staff_matches_names`; type 0x7d7), the agent's
/// full name (the same), the bidding club (type 0x7d5); with a nation, its name, short name and the ten forms of its
/// nationality adjective (0x16 to 0x1f) to its national team (`exe::database_get_national_team`); every listed club.
pub(crate) unsafe fn transfer_rumour_links(r: &Rumour, out: usize, player: usize, player_short: usize, agent: usize) {
    covered!("nma_5 rumour links");
    let (n1, n2, n3) = r.player_names();
    let person = staff_at(r.player() as isize);
    if exe::database_staff_matches_names(person, n1, n2, n3, 0usize) != 0 {
        exe::text_add_link(out, player as *const u8, 0x7d7, person);
        exe::text_add_link(out, player_short as *const u8, 0x7d7, person);
    }
    if r.agent() > -1 {
        let (a1, a2, a3) = r.agent_names();
        let a = staff_at(r.agent() as isize);
        if exe::database_staff_matches_names(a, a1, a2, a3, 0usize) != 0 {
            exe::text_add_link(out, agent as *const u8, 0x7d7, a);
        }
    }
    if r.club > -1 {
        exe::text_add_link(out, rumour_club_name(r.club) as *const u8, 0x7d5, club_at(r.club as isize));
    }
    if r.nation != 0 {
        let n = Nation(r.nation);
        exe::text_add_link(out, (n.addr() + 4) as *const u8, 0x7d5, exe::database_get_national_team(n)); // the nation's name (+4)
        exe::text_add_link(out, (n.addr() + nation::SHORT_NAME) as *const u8, 0x7d5, exe::database_get_national_team(n));
        let mut adjective = [0u8; 0x78];
        for form in 0x16..=0x1fu32 {
            exe::nation_get_nationality_adjective(n, adjective.as_mut_ptr() as usize, 0x78, form);
            exe::text_add_link(out, adjective.as_ptr(), 0x7d5, exe::database_get_national_team(n));
        }
    }
    for i in 0..r.count.max(0) as usize {
        exe::text_add_link(out, rumour_club_name(r.listed(i)) as *const u8, 0x7d5, club_at(r.listed(i) as isize));
    }
}

/// The string and the links (text, type, data) of a Text object (`+0` the string, `+4` the link list; each link holds
/// its text at +0, the type at +0xc8 and the data at +0xcc; walked like the copy constructor 0x4ae5c0 does).
pub(crate) unsafe fn nma5_text_contents(t: usize) -> (Vec<u8>, Vec<(Vec<u8>, u32, u32)>) {
    let text = |p: usize| if p == 0 { Vec::new() } else { core::ffi::CStr::from_ptr(p as *const core::ffi::c_char).to_bytes().to_vec() };
    let mut links = Vec::new();
    let l = read_usize(t + 4);
    if l != 0 {
        list_rewind(l);
        loop {
            let e = exe::llist_get_next(l);
            if e == 0 {
                break;
            }
            links.push((text(e), read_u32(e + text_link::KIND), read_u32(e + text_link::DATA)));
        }
    }
    (text(read_usize(t)), links)
}

/// Delivers the team story `n` through `G_NEWS`: 1 to the club's manager, 2 to the continent's managers, 3 to the
/// division's, 4 to the nation's, 5 to all; in the rehearsal it only counts the delivery and keeps the news item.
pub(crate) unsafe fn team_story_deliver(n: usize, how: u8, target: usize) {
    if TEAM_STORY_DRY_RUN.load(Relaxed) {
        TEAM_STORY_DELIVERIES.fetch_add(1, Relaxed);
        core::ptr::copy_nonoverlapping(n as *const u8, core::ptr::addr_of_mut!(TEAM_STORY_BUILT) as *mut u8, 0xe0);
        return;
    }
    let news = read_usize(G_NEWS);
    match how {
        1 => exe::news_send_to_club_manager(news, n, target),
        2 => exe::news_send_to_continent_managers(news, n, target),
        3 => exe::news_send_to_division_managers(news, n, target),
        4 => exe::news_send_to_nation_managers(news, n, target),
        _ => exe::news_send_to_all_managers(news, n),
    };
}

/// The delivery of the team story when it does not go to the club's manager alone (see `post_team_media_story`).
pub(crate) unsafe fn team_story_deliver_by_kind(n: usize, club: Club, k: u8, variant: i8) {
    if k == 0x5a || k == 0x44 {
        covered!("nma_5 team story to all");
        return team_story_deliver(n, 5, 0);
    }
    let continent = club.nation().continent();
    if k == 0x5c {
        return team_story_deliver(n, 2, continent);
    }
    let div = club.division();
    if !div.is_null() && club.reputation() >= 0x2328 && div.reputation() > 0xf {
        return team_story_deliver(n, 2, continent);
    }
    if !div.is_null() && div.reputation() > 0xf {
        let bonus = if variant > 0x14 { (variant as i32) * 30 + 1000 } else { 0 };
        if (club.reputation() as i32) > exe::utils_random(0xbb8) + 0x1f40 - bonus {
            if k == 0x50 || k == 0x51 {
                if variant > 0xf {
                    return team_story_deliver(n, 2, continent);
                }
                return team_story_deliver_in_country(n, club, div);
            }
            if [0x41, 0x62, 0x63, 0x61, 0x5d].contains(&k) {
                return team_story_deliver(n, 2, continent);
            }
        }
    }
    if k == 0x3d {
        if div.is_null() || exe::utils_random(3) != 0 {
            return team_story_deliver(n, 1, club.addr());
        }
        return team_story_deliver(n, 3, div.addr());
    }
    team_story_deliver_in_country(n, club, div)
}

/// The piece of `apply_player_story_response` a story kind goes to (the comparer's message).
pub(crate) fn player_story_response_piece(topic: u32) -> &'static str {
    match topic as u16 {
        0x25 => "position rival (0x25)",
        0x1f => "transfer interest (0x1f)",
        0x20 => "outburst (0x20)",
        _ => "other story",
    }
}

/// Story 0x25 (a position rival arrived: `warn_squad_of_position_rival`), the manager's answer to the player.
///
/// Answer 1: the supporters' confidence (+8 of the club's row in [[`G_MANAGER_MANAGER`]], 1..10000) +200 when the
/// club favours the player (`exe::club_favours_staff`), otherwise −50; with `.professionalism()` below 10 and
/// draw(professionalism) below 5, `.professionalism()` and `.temperament()` each go down by one (above 1 and with a
/// nonzero draw of their own); morale +10 (`exe::staff_adjust_morale`, limited); with a nonzero draw(temperament) and
/// the player disliking the manager (`exe::staff_is_disliked_by`), the manager leaves his disliked list
/// (`exe::staff_remove_disliked_staff`); with a nonzero draw(`.pressure()`), contract flag 0x800 is cleared.
///
/// Answer 2: supporters −50 when the club favours him, otherwise +200; `.professionalism()` above 10 and above
/// draw(20): the apology news (`media_queue_player_apology_news`, story 0x25) and nothing else; professionalism 6 or
/// more: nothing else. Otherwise, with the contract (looked up again) and draw(pressure) below draw(10), contract flag
/// 0x800 (`set_flags`); without it, pressure, determination and the player record's `.work_rate()` each go up by one
/// (below 20, on a zero draw of their own). Then morale −10; with the contract wanting to leave
/// (`exe::staff_contract_wants_to_leave`): loyalty −1 when draw(loyalty) is below draw(25) (above 1); on a zero
/// draw(loyalty), the manager goes into his disliked list (`exe::staff_add_disliked_staff`, forced) and the contract
/// gets event flags 8 and, on a zero draw(pressure), also 0x2000 (`exe::staff_contract_apply_event_flags` with 0).
///
/// Answer 3: supporters −100, board (+6) −50.
pub(crate) unsafe fn respond_to_position_rival_story(this: usize, player: Staff, club: Club, manager: Staff, contract: Contract, response: u32) {
    covered!("nma_6 position rival");
    match response as i8 {
        1 => {
            covered!("nma_6 position rival backed");
            let v = if exe::club_favours_staff(player, club) != 0 { 200 } else { -50 };
            add_clamped_confidence(manager_manager_row(club) + 8, v);
            if player.professionalism() < 10 && exe::utils_random(player.professionalism() as i32) < 5 {
                if player.professionalism() > 1 && exe::utils_random(player.professionalism() as i32) != 0 {
                    player.set_professionalism(player.professionalism().wrapping_sub(1));
                }
                if player.temperament() > 1 && exe::utils_random(player.temperament() as i32) != 0 {
                    player.set_temperament(player.temperament().wrapping_sub(1));
                }
            }
            exe::staff_adjust_morale(player, 10, 1);
            if exe::utils_random(player.temperament() as i32) != 0 && exe::staff_is_disliked_by(player, manager) != 0 {
                exe::staff_remove_disliked_staff(player, manager);
            }
            if exe::utils_random(player.pressure() as i32) == 0 {
                return;
            }
            if contract.flags() & 0x800 != 0 {
                exe::staff_contract_clear_flags(contract, 0x800);
            }
        }
        2 => {
            covered!("nma_6 position rival criticised");
            let c = Contract(exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), player));
            let v = if exe::club_favours_staff(player, club) != 0 { -50 } else { 200 };
            add_clamped_confidence(manager_manager_row(club) + 8, v);
            let professionalism = player.professionalism();
            if professionalism > 10 && (professionalism as i32) > exe::utils_random(0x14) {
                if player_story_stops_before_news() {
                    return;
                }
                let f: unsafe extern "thiscall" fn(usize, usize, usize, u32) = core::mem::transmute(player_story_fns::QUEUE_PLAYER_APOLOGY_NEWS);
                f(this, player.addr(), club.addr(), 0x25);
                return;
            }
            if professionalism >= 6 {
                return;
            }
            let mut flagged = false;
            if !c.is_null() {
                let a = exe::utils_random(player.pressure() as i32);
                if a < exe::utils_random(10) {
                    if set_contract_flags_or_stop(c.addr(), 0x800) {
                        return;
                    }
                    flagged = true;
                }
            }
            if !flagged {
                if player.pressure() < 0x14 && exe::utils_random(player.pressure() as i32) == 0 {
                    player.set_pressure(player.pressure().wrapping_add(1));
                }
                if player.determination() < 0x14 && exe::utils_random(player.determination() as i32) == 0 {
                    player.set_determination(player.determination().wrapping_add(1));
                }
                let sheet = player.player();
                if sheet.work_rate() < 0x14 && exe::utils_random(sheet.work_rate() as i32) == 0 {
                    sheet.set_work_rate(sheet.work_rate().wrapping_add(1));
                }
            }
            exe::staff_adjust_morale(player, -10i32 as u32, 1);
            if exe::staff_contract_wants_to_leave(c) == 0 {
                return;
            }
            if player.loyalty() > 1 {
                let a = exe::utils_random(player.loyalty() as i32);
                if a < exe::utils_random(0x19) {
                    player.set_loyalty(player.loyalty().wrapping_sub(1));
                }
            }
            if exe::utils_random(player.loyalty() as i32) != 0 {
                return;
            }
            exe::staff_add_disliked_staff(player, manager, 1);
            let r = exe::utils_random(player.pressure() as i32);
            if player_story_event_flags_or_stop(c, 8) {
                return;
            }
            if r == 0 {
                player_story_event_flags_or_stop(c, 0x2000);
            }
        }
        3 => {
            covered!("nma_6 position rival no comment");
            add_clamped_confidence(manager_manager_row(club) + 8, -100);
            add_clamped_confidence(manager_manager_row(club) + 6, -50);
        }
        _ => {}
    }
}

/// Story 0x1f (another club's interest in the player: `process_transfer_interest`), the manager's answer; each answer
/// walks the 50 squad slots (`.squad()`).
///
/// Answer 1 (keeps the player): for the player himself, supporters +200 and board +100 when the club favours him,
/// −100 and −100 when it dislikes him (`exe::club_dislikes_staff`); board +250 when he likes the chairman
/// (`exe::staff_is_favoured_by`), −250 when he dislikes him; morale +10 when his contract does not want to leave;
/// otherwise morale −10 and, with draw(loyalty) below draw(25): loyalty −1 on a zero draw (above 1), the manager into
/// his disliked list (forced) and event flags 8 (and 0x2000 on a zero draw(pressure)). For the others (a player record,
/// a valid id): morale +10 when the player likes them, −5 when he dislikes them, otherwise draw(5) − draw(5).
///
/// Answer 2 (lets him go): for the player, supporters −500 and board −200 when the club favours him, +500 and +200
/// when it dislikes him; board −500 when he likes the chairman, +200 when he dislikes him; morale +10 when his contract
/// wants to leave; otherwise morale −10 and, with draw(loyalty) below draw(25), loyalty −1 on a zero draw (above 1) and
/// the manager into his disliked list. The others: liked, morale professionalism / 2 − 15; disliked, +10; otherwise,
/// with draw(ambition) above draw(20) and draw(professionalism) below draw(20), −5.
///
/// Other answers: morale draw(8) − draw(8) for the player and draw(5) − draw(5) for the others.
pub(crate) unsafe fn respond_to_transfer_interest_story(player: Staff, club: Club, manager: Staff, contract: Contract, response: u32) {
    covered!("nma_6 transfer interest");
    match response as i8 {
        1 => {
            for k in 0..50usize {
                let p = Staff(club.squad(k));
                if p == player {
                    covered!("nma_6 transfer interest kept");
                    if exe::club_favours_staff(player, club) != 0 {
                        add_clamped_confidence(manager_manager_row(club) + 8, 200); // nma6: kept, a favourite: supporters +200
                        add_clamped_confidence(manager_manager_row(club) + 6, 100);
                    } else if exe::club_dislikes_staff(player, club) != 0 {
                        add_clamped_confidence(manager_manager_row(club) + 8, -100);
                        add_clamped_confidence(manager_manager_row(club) + 6, -100);
                    }
                    if exe::staff_is_favoured_by(player, club.chairman()) != 0 {
                        add_clamped_confidence(manager_manager_row(club) + 6, 250);
                    } else if exe::staff_is_disliked_by(player, club.chairman()) != 0 {
                        add_clamped_confidence(manager_manager_row(club) + 6, -250);
                    }
                    if exe::staff_contract_wants_to_leave(contract) == 0 {
                        exe::staff_adjust_morale(player, 10, 1);
                        continue;
                    }
                    exe::staff_adjust_morale(player, -10i32 as u32, 1);
                    let a = exe::utils_random(player.loyalty() as i32);
                    if a >= exe::utils_random(0x19) {
                        continue;
                    }
                    if player.loyalty() > 1 && exe::utils_random(player.loyalty() as i32) == 0 {
                        player.set_loyalty(player.loyalty().wrapping_sub(1));
                    }
                    exe::staff_add_disliked_staff(player, manager, 1); // nma6: kept against his will: he dislikes the manager
                    let r = exe::utils_random(player.pressure() as i32);
                    if player_story_event_flags_or_stop(contract, 8) {
                        return;
                    }
                    if r == 0 && player_story_event_flags_or_stop(contract, 0x2000) {
                        return;
                    }
                } else if is_story_squad_member(p) {
                    let delta = if exe::staff_is_favoured_by(player, p) != 0 {
                        10
                    } else if exe::staff_is_disliked_by(player, p) != 0 {
                        -5
                    } else {
                        let a = exe::utils_random(5);
                        (a as u8).wrapping_sub(exe::utils_random(5) as u8) as i8
                    };
                    exe::staff_adjust_morale(p, delta as u32, 1);
                }
            }
        }
        2 => {
            for k in 0..50usize {
                let p = Staff(club.squad(k));
                if p == player {
                    covered!("nma_6 transfer interest released");
                    if exe::club_favours_staff(player, club) != 0 {
                        add_clamped_confidence(manager_manager_row(club) + 8, -500); // nma6: released, a favourite: supporters -500
                        add_clamped_confidence(manager_manager_row(club) + 6, -200);
                    } else if exe::club_dislikes_staff(player, club) != 0 {
                        add_clamped_confidence(manager_manager_row(club) + 8, 500);
                        add_clamped_confidence(manager_manager_row(club) + 6, 200);
                    }
                    if exe::staff_is_favoured_by(player, club.chairman()) != 0 {
                        add_clamped_confidence(manager_manager_row(club) + 6, -500);
                    } else if exe::staff_is_disliked_by(player, club.chairman()) != 0 {
                        add_clamped_confidence(manager_manager_row(club) + 6, 200);
                    }
                    if exe::staff_contract_wants_to_leave(contract) != 0 {
                        exe::staff_adjust_morale(player, 10, 1);
                        continue;
                    }
                    exe::staff_adjust_morale(player, -10i32 as u32, 1);
                    let a = exe::utils_random(player.loyalty() as i32);
                    if a >= exe::utils_random(0x19) {
                        continue;
                    }
                    if player.loyalty() > 1 && exe::utils_random(player.loyalty() as i32) == 0 {
                        player.set_loyalty(player.loyalty().wrapping_sub(1));
                    }
                    exe::staff_add_disliked_staff(player, manager, 1);
                } else if is_story_squad_member(p) {
                    if exe::staff_is_favoured_by(player, p) != 0 {
                        let half = (p.professionalism() as i32 / 2) as u8;
                        exe::staff_adjust_morale(p, half.wrapping_sub(0xf) as i8 as u32, 1);
                    } else if exe::staff_is_disliked_by(player, p) != 0 {
                        exe::staff_adjust_morale(p, 10, 1);
                    } else {
                        let a = exe::utils_random(p.ambition() as i32);
                        if a > exe::utils_random(0x14) {
                            let b = exe::utils_random(p.professionalism() as i32);
                            if b < exe::utils_random(0x14) {
                                exe::staff_adjust_morale(p, -5i32 as u32, 1);
                            }
                        }
                    }
                }
            }
        }
        _ => {
            covered!("nma_6 transfer interest other answer");
            for k in 0..50usize {
                let p = Staff(club.squad(k));
                let range = if p == player {
                    8
                } else if is_story_squad_member(p) {
                    5 // nma6: the squad's mood after the rumour
                } else {
                    continue;
                };
                let a = exe::utils_random(range);
                let delta = (a as u8).wrapping_sub(exe::utils_random(range) as u8);
                exe::staff_adjust_morale(p, delta as i8 as u32, 1);
            }
        }
    }
}

/// Story 0x20 (the player's outburst, `create_player_outburst_story` [inference]), the manager's answer.
///
/// Answer 1: supporters' target 500 when the club favours the player, −1500 when it dislikes him, otherwise −500
/// (`adjust_supporter_confidence`); board's target (`adjust_board_confidence`) trunc(w × 1000 − 2000) when he likes the
/// chairman, trunc(w × −1000 − 2000) when he dislikes him, otherwise −2000, where w = (chairman's `.ambition()` − 10)
/// × 0.05 + 1 (0.5 without a chairman); then the story effects with flags 0x100. Answer 2: supporters' target 3000 when
/// the club dislikes him, board's target trunc(w × 3000) when he dislikes the chairman; then the story effects with
/// flags 0x80. Other answers: nothing.
pub(crate) unsafe fn respond_to_outburst_story(this: usize, player: Staff, club: Club, chairman_weight: f64, stat: f32, response: u32) {
    covered!("nma_6 outburst");
    match response as i8 {
        1 => {
            if player_story_stops_before_news() {
                return;
            }
            let target = if exe::club_favours_staff(player, club) != 0 {
                500
            } else if exe::club_dislikes_staff(player, club) != 0 {
                -1500
            } else {
                -500
            };
            player_story_supporters(this, club, player, 0x20, target, response);
            let board = if exe::staff_is_favoured_by(player, club.chairman()) != 0 {
                ftol(chairman_weight * read_f64(rdata::F64_1000) - read_f64(rdata::F64_2000))
            } else if exe::staff_is_disliked_by(player, club.chairman()) != 0 {
                ftol(chairman_weight * read_f64(rdata::F64_NEG_1000) - read_f64(rdata::F64_2000))
            } else {
                -2000
            };
            player_story_board(this, club, player, 0x20, board, response);
            player_story_effects(this, club, 0x20, 0x100, stat, response, player);
        }
        2 => {
            if player_story_stops_before_news() {
                return;
            }
            if exe::club_dislikes_staff(player, club) != 0 {
                player_story_supporters(this, club, player, 0x20, 3000, response);
            }
            if exe::staff_is_disliked_by(player, club.chairman()) != 0 {
                let board = ftol(chairman_weight * read_f64(player_story_fns::F64_3000));
                player_story_board(this, club, player, 0x20, board, response);
            }
            player_story_effects(this, club, 0x20, 0x80, stat, response, player);
        }
        _ => {}
    }
}

/// The other stories (neither 0x25, 0x1f nor 0x20): the story effects (`Media::apply_story_effect_flags`, weight = the
/// club's stat 3 in its division) with flags 0x500 for answer 1, 0x404 for answer 3 and 0x480 for answer 2; with
/// answer 2, the player of a kind 0..0x23 that passes his complaint test (`player_story_complaint_due`) first files a
/// complaint (`DISPUTE::file_complaint`, reason 4, and 1 on a zero draw(4)). Other answers: nothing.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn respond_to_other_player_story(this: usize, player: Staff, club: Club, contract: Contract, age: i8, stat: f32, topic: u32, response: u32) {
    covered!("nma_6 other story");
    let flags = match response as i8 {
        1 => 0x500, // nma6: the flags of answer 1
        3 => 0x404,
        2 => {
            if player_story_stops_before_news() {
                return;
            }
            let k = topic as i16 as i32 as u32;
            let case = if k > 0x23 { 2 } else { PLAYER_STORY_COMPLAINT_CASE[k as usize] };
            if case != 2 && player_story_complaint_due(player, contract, age, case == 1) {
                covered!("nma_6 other story complaint");
                let reason_b = (exe::utils_random(4) == 0) as u32;
                let f: unsafe extern "thiscall" fn(usize, usize, usize, u32, u32) = core::mem::transmute(player_story_fns::FILE_COMPLAINT);
                f(read_usize(G_DISPUTE), player.addr(), club.addr(), 4, reason_b);
            }
            0x480
        }
        _ => return,
    };
    if player_story_stops_before_news() {
        return;
    }
    player_story_effects(this, club, topic, flags, stat, response, player);
}

/// Notes the piece that is running.
pub(crate) fn player_story_piece(name: &'static str) {
    PLAYER_STORY_TRAIL.with(|t| t.borrow_mut().push(name));
}

/// The C remainder of `a % b` (signed, the sign of `a`), as the original's `idiv` and `and 0x80000003` fix-ups give.
pub(crate) fn praise_rem(a: i32, b: i32) -> i32 {
    a.wrapping_rem(b)
}

/// Kind 0x2e, "Big move close for {player}?": by variant, a pundit praising the club's player, the press speculating
/// about a move to a bigger club, a national newspaper calling him a big fish in a small pond, a club touting him, or a
/// television pundit heaping praise ("{nationality} ..." abroad).
/// Original: part of `Media::write_player_praise_news_text` (0x745855..0x745ba9).
pub(crate) unsafe fn praise_body_big_move(p: &mut Praise) {
    covered!("nma_4 praise big move");
    p.piece = "body_big_move";
    let f = Praise::format();
    let (h, pos, full, short, adj, cname, cg) = (p.head(), p.pos(), p.full(), p.short(), p.adj(), p.cname(), p.cg());
    match p.variant {
        0 => {
            f(h, 0xa433f8, cg, cg, p.pg(), p.pg(), cname, pos, full);
        }
        1 => {
            if p.home {
                let g = p.describe();
                f(h, 0xa432e4, 0x64, cg, cg, g, g, full, cname, pos);
            } else {
                p.describe_keep();
                p.adjective(0x1c);
                f(h, 0xa431b0, 0x64, 0x64, 0x64, cg, cg, p.pg(), p.pg(), full, adj, cname, pos);
            }
        }
        2 => {
            if p.home {
                let g = p.describe();
                f(h, 0xa430a4, g, g, cg, cg, pos, full, cname);
            } else {
                p.adjective(0x16);
                let g = p.describe();
                f(h, 0xa42f78, 0x64, g, g, cg, cg, adj, pos, full, cname);
            }
        }
        3 => {
            let g = p.describe();
            f(h, 0xa42e7c, cg, cg, g, g, cname, full, pos);
        }
        _ => {
            if p.home {
                let g = p.describe();
                f(h, 0xa42d4c, cg, cg, 0x64, 0x64, g, g, cname, full, short, pos);
            } else {
                p.adjective(0x1f);
                let g = p.describe();
                f(h, 0xa42c00, 0x64, cg, cg, 0x64, g, g, adj, cname, full, short, pos);
            }
        }
    }
}

/// Kind 0x30, "{player} world class talent": by variant, a former great (with his club and job, or his nation) or a
/// world cup winning manager saying the player will be a world star; variant 1 the same about his form this season;
/// the others, a household name throughout the world.
/// Original: part of `Media::write_player_praise_news_text` (0x745ba9..0x745ed9).
pub(crate) unsafe fn praise_body_world_class(p: &mut Praise) {
    covered!("nma_4 praise world class");
    p.piece = "body_world_class";
    let f = Praise::format();
    let (h, pos, full, cname, cg, legend) = (p.head(), p.pos(), p.full(), p.cname(), p.cg(), p.lname_buf());
    let sum = p.legend.wrapping_add(p.club_index).wrapping_add(p.player);
    match p.variant {
        0 => {
            p.describe_keep();
            let pg = p.pg();
            if p.legend > -1 {
                if let Some((lcg, lcname, job)) = praise_legend_club(p) {
                    let jg = p.jg();
                    f(h, 0xa426ac, lcg, lcg, jg, jg, cg, cg, pg, pg, lcname, job, legend, cname, pos, full);
                    return;
                }
                if praise_rem(sum, 3) != 0 {
                    let n = p.legend_nation();
                    let ng = read_i8(n + nation::SHORT_GENDER_NAME) as i32;
                    f(h, 0xa42598, ng, ng, cg, cg, pg, pg, n + nation::SHORT_NAME, legend, cname, pos, full);
                    return;
                }
            }
            f(h, 0xa424b4, cg, cg, pg, pg, cname, pos, full);
        }
        1 => {
            let pg = p.pg();
            if p.legend > -1 {
                if let Some((lcg, lcname, job)) = praise_legend_club(p) {
                    let jg = p.jg();
                    f(h, 0xa429cc, cg, cg, pg, pg, 0x64, lcg, lcg, jg, jg, cname, pos, full, lcname, job, legend);
                    return;
                }
                if praise_rem(sum, 13) > 7 {
                    let n = p.legend_nation();
                    let ng = read_i8(n + nation::SHORT_GENDER_NAME) as i32;
                    f(h, 0xa428a8, cg, cg, pg, pg, 0x64, 0x64, ng, ng, 0x64, 0x64, cname, pos, full, n + nation::SHORT_NAME, legend);
                    return;
                }
            }
            f(h, 0xa427c4, cg, cg, pg, pg, 0x64, cname, pos, full);
        }
        _ => {
            let g = p.describe();
            f(h, 0xa42af4, cg, cg, g, g, cname, full, pos);
        }
    }
}

/// Kind 0x31, "{player} world class talent" (the second set): by variant, a former great or a world cup winning
/// manager saying the player is world class (with % 11 < 6 for the great's nation), or the player named among the
/// best in a world poll.
/// Original: part of `Media::write_player_praise_news_text` (0x745ed9..0x7461de).
pub(crate) unsafe fn praise_body_world_class_b(p: &mut Praise) {
    covered!("nma_4 praise world class b");
    p.piece = "body_world_class_b";
    let f = Praise::format();
    let (h, pos, full, short, cname, cg, legend) = (p.head(), p.pos(), p.full(), p.short(), p.cname(), p.cg(), p.lname_buf());
    let sum = p.legend.wrapping_add(p.club_index).wrapping_add(p.player);
    match p.variant {
        0 => {
            p.describe_keep();
            let pg = p.pg();
            if p.legend > -1 {
                if let Some((lcg, lcname, job)) = praise_legend_club(p) {
                    let jg = p.jg();
                    f(h, 0xa41f78, lcg, lcg, jg, jg, cg, cg, pg, pg, lcname, job, legend, cname, pos, full);
                    return;
                }
                if praise_rem(sum, 11) < 6 {
                    let n = p.legend_nation();
                    let ng = read_i8(n + nation::SHORT_GENDER_NAME) as i32;
                    f(h, 0xa41e78, ng, ng, cg, cg, pg, pg, n + nation::SHORT_NAME, legend, cname, pos, full);
                    return;
                }
            }
            f(h, 0xa41d94, cg, cg, pg, pg, cname, pos, full);
        }
        1 => {
            let pg = p.pg();
            if p.legend > -1 {
                if let Some((lcg, lcname, job)) = praise_legend_club(p) {
                    let jg = p.jg();
                    f(h, 0xa42268, cg, cg, pg, pg, 0x64, lcg, lcg, jg, jg, cname, pos, full, lcname, job, legend);
                    return;
                }
                if praise_rem(sum, 11) < 6 {
                    let n = p.legend_nation();
                    let ng = read_i8(n + nation::SHORT_GENDER_NAME) as i32;
                    f(h, 0xa42158, cg, cg, pg, pg, 0x64, ng, ng, cname, pos, full, n + nation::SHORT_NAME, legend);
                    return;
                }
            }
            f(h, 0xa42084, cg, cg, pg, pg, 0x64, cname, pos, full);
        }
        _ => {
            f(h, 0xa42384, cg, cg, 0x64, cname, full, short);
        }
    }
}

/// Kind 0x2d, "{player} on the rise": a media pundit's belief (variant 0), a national paper's report on his strengths
/// (variant 1), or a television pundit's praise (the others), "{nationality} ..." abroad.
/// Original: part of `Media::write_player_praise_news_text` (0x7461de..0x746414).
pub(crate) unsafe fn praise_body_on_the_rise(p: &mut Praise) {
    covered!("nma_4 praise on the rise");
    p.piece = "body_on_the_rise";
    let f = Praise::format();
    let (h, pos, full, short, adj, cname, cg) = (p.head(), p.pos(), p.full(), p.short(), p.adj(), p.cname(), p.cg());
    let (lname, lg) = (p.lname(), p.lg());
    match p.variant {
        0 => {
            let g = p.describe();
            f(h, 0xa417cc, cg, cg, g, g, cname, pos, full);
        }
        1 => {
            if p.home {
                let g = p.describe();
                f(h, 0xa41a04, g, g, 0x64, lg, lg, pos, full, lname);
            } else {
                p.adjective(0x16);
                let g = p.describe();
                f(h, 0xa418c0, 0x64, g, g, 0x64, lg, lg, adj, pos, full, lname);
            }
        }
        _ => {
            if p.home {
                let g = p.describe();
                f(h, 0xa41c6c, cg, cg, g, g, cname, full, short, pos);
            } else {
                p.adjective(0x1c);
                let g = p.describe();
                f(h, 0xa41b28, cg, cg, g, g, 0x64, 0x64, cname, full, short, pos, adj);
            }
        }
    }
}

/// Kind 0x29, "{player} rated highly / a 'future international' / set for call-up?": by variant, an outlet praising
/// him for the national team (variant 0), the club's player of the nation (1), a former great of that nation joining
/// the experts who want him called up (2), or a first cap in the offing (the others).
/// Original: part of `Media::write_player_praise_news_text` (0x746414..0x746851).
pub(crate) unsafe fn praise_body_future_international(p: &mut Praise) {
    covered!("nma_4 praise future international");
    p.piece = "body_future_international";
    let f = Praise::format();
    let (h, pos, full, adj, cname, cg, legend) = (p.head(), p.pos(), p.full(), p.adj(), p.cname(), p.cg(), p.lname_buf());
    let outlet = p.at(praise_frame::OUTLET);
    match p.variant {
        0 => {
            let g = p.describe();
            let og = p.outlet_gender as i8 as i32;
            if p.home {
                let (na, nag) = praise_nation_a(p);
                f(h, 0xa40f08, og, og, cg, cg, g, g, 0x64, nag, nag, outlet, cname, pos, full, na);
            } else {
                f(h, 0xa40df0, og, og, cg, cg, g, g, 0x64, outlet, cname, pos, full);
            }
        }
        1 => {
            let pg = p.pg();
            if p.home {
                let (na, nag) = praise_nation_a(p);
                f(h, 0xa4115c, cg, cg, pg, pg, nag, nag, cname, pos, full, na);
            } else {
                p.adjective(0x1c);
                let (na, nag) = praise_nation_a(p);
                f(h, 0xa41044, cg, cg, pg, pg, 0x64, 0x64, nag, nag, cname, pos, full, adj, na);
            }
        }
        2 => {
            let pg = p.pg();
            if p.legend > -1 && read_i32(p.legend_nation()) == p.nation_a {
                if p.legend_club > -1 {
                    let job = p.legend_job_name();
                    let (na, nag) = praise_nation_a(p);
                    let lc = Club(p.legend_club_rec());
                    let lcg = (lc.short_gender_name() as i8) as i32;
                    let jg = p.jg();
                    f(h, 0xa41444, lcg, lcg, jg, jg, cg, cg, pg, pg, nag, nag, lc.addr() + club::SHORT_NAME, job, legend, cname, pos, full, na);
                } else {
                    let (na, nag) = praise_nation_a(p);
                    f(h, 0xa41334, cg, cg, pg, pg, nag, nag, legend, cname, pos, full, na);
                }
                return;
            }
            let (na, nag) = praise_nation_a(p);
            f(h, 0xa41254, cg, cg, pg, pg, nag, nag, cname, pos, full, na);
        }
        _ => {
            let g = p.describe();
            if p.home {
                f(h, 0xa416b0, cg, cg, g, g, cname, pos, full);
            } else {
                let n = Nation(p.nation());
                let ng = (n.short_gender_name() as i8) as i32;
                f(h, 0xa4157c, cg, cg, g, g, ng, ng, cname, pos, full, n.addr() + nation::SHORT_NAME);
            }
        }
    }
}

/// Kind 0x2a, "{player} shows promise / talented {player} given boost / youngster {player} praised": by variant, an
/// outlet praising the youngster (0), the club's young player (1, "{nationality}" abroad), an exciting future (2), or a
/// player type with a future (the others), with the club's nation abroad.
/// Original: part of `Media::write_player_praise_news_text` (0x746851..0x746ac4).
pub(crate) unsafe fn praise_body_youngster(p: &mut Praise) {
    covered!("nma_4 praise youngster");
    p.piece = "body_youngster";
    let f = Praise::format();
    let (h, pos, full, adj, cname, cg) = (p.head(), p.pos(), p.full(), p.adj(), p.cname(), p.cg());
    let outlet = p.at(praise_frame::OUTLET);
    match p.variant {
        0 => {
            let og = p.outlet_gender as i8 as i32;
            f(h, 0xa406d0, og, og, cg, cg, p.pg(), p.pg(), 0x64, outlet, cname, pos, full);
        }
        1 => {
            if p.home {
                f(h, 0xa408c0, cg, cg, p.pg(), p.pg(), cname, pos, full);
            } else {
                p.adjective(0x1c);
                f(h, 0xa407e4, cg, cg, p.pg(), p.pg(), 0x64, 0x64, cname, pos, full, adj);
            }
        }
        2 => {
            let g = p.describe();
            if p.home {
                f(h, 0xa40aa0, cg, cg, g, g, cname, pos, full);
            } else {
                let n = p.nation();
                let ng = read_i8(n + nation::SHORT_GENDER_NAME) as i32;
                f(h, 0xa40978, cg, cg, g, g, ng, ng, cname, pos, full, n + nation::SHORT_NAME);
            }
        }
        _ => {
            let g = p.describe();
            if p.home {
                f(h, 0xa40cdc, g, g, cg, cg, pos, full, cname);
            } else {
                let n = p.nation();
                let ng = read_i8(n + nation::SHORT_GENDER_NAME) as i32;
                f(h, 0xa40bb0, g, g, ng, ng, cg, cg, pos, full, n + nation::SHORT_NAME, cname);
            }
        }
    }
}

/// Kind 0x32, "{player} impresses at {club}": an outlet praising his impact (variant 0), an outlet on his type
/// (1), or his performances since joining (the others).
/// Original: part of `Media::write_player_praise_news_text` (0x746ac4..0x746bd1).
pub(crate) unsafe fn praise_body_impresses(p: &mut Praise) {
    covered!("nma_4 praise impresses");
    p.piece = "body_impresses";
    let f = Praise::format();
    let (h, pos, full, short, cname, cg) = (p.head(), p.pos(), p.full(), p.short(), p.cname(), p.cg());
    let outlet = p.at(praise_frame::OUTLET);
    let og = p.outlet_gender as i8 as i32;
    match p.variant {
        0 => {
            f(h, 0xa40608, og, og, cg, cg, outlet, cname, full);
        }
        1 => {
            let g = p.describe();
            f(h, 0xa40530, og, og, g, g, cg, cg, outlet, pos, full, cname);
        }
        _ => {
            let g = p.describe();
            f(h, 0xa403ec, cg, cg, g, g, full, cname, pos, short);
        }
    }
}

/// Kind 0x34, "{player} lights up / stars in {competition}": the player's part in a match of a competition (the match
/// record of slot 17): the score (higher first, "%d-%d") and the stage label (`comp_util_format_comp_stage_round_label`,
/// "Friendly" and "Reserve" with a small first letter; gender `comp_util_get_label_gender`). By variant and whether the
/// club won (record +0x19 above +0x1a): a paragraph on the match, then, with a rival club, a second one (the player due
/// to sign for it on a date when value 1 is set; attracting interest while playing in a nation when value 4 is set;
/// playing for it otherwise); after a draw or a defeat, value 11 adds how it ended (won or lost on penalties or a
/// shootout). Without the match record: the original's error box (media.cpp line 0x4743) and an empty paragraph.
/// Original: part of `Media::write_player_praise_news_text` (0x746bd1..0x7483d2).
pub(crate) unsafe fn praise_body_competition(p: &mut Praise) {
    covered!("nma_4 praise competition");
    p.piece = "body_competition";
    let f = Praise::format();
    let h = p.head();
    if p.has_match == 0 {
        covered!("nma_4 praise competition without match");
        f(h, 0xad9c64); // ""
        praise_error_box(p, 0x4743);
        return;
    }
    p.describe_keep();
    let rec = p.record.as_ptr() as usize;
    let (a, b) = (read_i8(rec + club_match_record::GOALS_FOR), read_i8(rec + club_match_record::GOALS_AGAINST));
    let sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let score = p.at(0x4c);
    sprintf(score, 0x98c114, a.max(b) as i32, a.min(b) as i32); // "%d-%d"
    let comp = read_usize(G_CLUB_COMP_TABLE).wrapping_add((read_u32(rec + 8) as usize).wrapping_mul(0x6b));
    let stage = p.at(praise_frame::EXTRA);
    exe::comp_util_format_comp_stage_round_label(comp, read_u32(rec + club_match_record::ROUND_PREFIX), read_u32(rec + club_match_record::ROUND_NAME), 1, stage as *mut u8, 0xc8);
    if praise_same_text(stage, 0x9db958) {
        write_u8(stage, b'f'); // "Friendly"
    } else if praise_same_text(stage, 0x9b5b40) {
        write_u8(stage, b'r'); // "Reserve"
    }
    p.job_gender = exe::comp_util_get_label_gender(comp as u32, read_u32(rec + club_match_record::ROUND_PREFIX), read_u32(rec + club_match_record::ROUND_NAME), 1);
    let rc = Club(read_usize(G_CLUB_TABLE).wrapping_add((read_u32(rec + club_match_record::OPPONENT_ID) as usize).wrapping_mul(club::SIZE)));
    let m = PraiseMatch { rg: rc.gender_name() as i32, rname: rc.addr() + club::NAME, sg: p.jg(), score, stage };
    let won = a > b;
    let ended = match p.variant {
        0 => praise_competition_v0(p, &m, won),
        1 => praise_competition_v1(p, &m, won),
        2 => praise_competition_v2(p, &m, won),
        _ => praise_competition_other(p, &m, won),
    };
    if ended {
        return;
    }
    // after a draw or a defeat: how it ended
    let tail = match p.m11 {
        1 => 0xa21e0c, // won after a penalty shootout
        2 => 0xa21684, // lost on penalties
        3 => 0xa21dc0, // won after a shootout
        4 => 0xa21d74, // lost on a shootout
        _ => return,
    };
    covered!("nma_4 praise competition shootout");
    let (cg, cname, r) = (p.cg(), p.cname(), p.reply());
    f(r, tail, cg, cg, cname);
    praise_strcat(h, r);
}

/// The competition of slot 16 (club comp table + index × 0x6b): its short-name gender byte and short name.
pub(crate) unsafe fn praise_comp(p: &Praise) -> (i32, usize) {
    let c = read_usize(G_CLUB_COMP_TABLE).wrapping_add((p.comp as usize).wrapping_mul(0x6b));
    (read_i8(c + competition::SHORT_GENDER_NAME) as i32, c + competition::SHORT_NAME)
}

/// Kind 0x33, "{player} tipped to shine on world stage": the player in a competition (slot 16) with two nations
/// (values 9 and 10): by variant, an outlet praising his performances (0), a former international star or a former
/// great with his club and job predicting he will shine (1 and 2; variant 2 names the great's nation when he has no
/// club, and a great's tip without one), or "{nationality} player type" (the others, adjective form 0xc). The nations
/// are left out when one of them is the club's nation, and the second one when either is missing. With a rival club,
/// the paragraph is then kept as the first sentence of one about his form for that club (when value 1 is 0 and the
/// great % 3 is not 0) or about signing for it on a date (value 1 set).
/// Original: part of `Media::write_player_praise_news_text` (0x7483d2..0x74948e).
pub(crate) unsafe fn praise_body_world_stage(p: &mut Praise) {
    covered!("nma_4 praise world stage");
    p.piece = "body_world_stage";
    let f = Praise::format();
    let (h, pos, full, adj, cname, cg, legend) = (p.head(), p.pos(), p.full(), p.adj(), p.cname(), p.cg(), p.lname_buf());
    let outlet = p.at(praise_frame::OUTLET);
    let (compg, compname) = praise_comp(p);
    let cid = read_i32(p.nation());
    let own = p.nation_b == cid || p.nation_c == cid;
    let both = p.nation_b > -1 && p.nation_c > -1;
    match p.variant {
        0 => {
            let g = p.describe();
            let og = p.outlet_gender as i8 as i32;
            if own {
                if p.home {
                    f(h, 0xa3c97c, og, og, g, g, compg, compg, outlet, pos, full, compname);
                } else {
                    f(h, 0xa3ca9c, og, og, cg, cg, g, g, 0x64, compg, compg, outlet, cname, pos, full, compname);
                }
            } else if both {
                if p.home {
                    let (nbg, nbname) = praise_nation_by_index(p.nation_b);
                    let (ncg, ncname) = praise_nation_by_index(p.nation_c);
                    f(h, 0xa3ce7c, og, og, g, g, 0x64, compg, compg, nbg, nbg, ncg, ncg, outlet, pos, full, compname, nbname, ncname);
                } else {
                    let (nbg, nbname) = praise_nation_by_index(p.nation_b);
                    let (ncg, ncname) = praise_nation_by_index(p.nation_c);
                    f(h, 0xa3cfdc, og, og, cg, cg, g, g, 0x64, compg, compg, nbg, nbg, ncg, ncg, outlet, cname, pos, full, compname, nbname, ncname);
                }
            } else if p.home {
                let (nbg, nbname) = praise_nation_by_index(p.nation_b);
                f(h, 0xa3cbe4, og, og, g, g, 0x64, compg, compg, nbg, nbg, outlet, pos, full, compname, nbname);
            } else {
                let (nbg, nbname) = praise_nation_by_index(p.nation_b);
                f(h, 0xa3cd1c, og, og, cg, cg, g, g, 0x64, compg, compg, nbg, nbg, outlet, cname, pos, full, compname, nbname);
            }
        }
        1 => {
            p.describe();
            if own {
                if let Some((lcg, lcname, job)) = praise_legend_club(p) {
                    let jg = p.jg();
                    f(h, 0xa3d25c, lcg, lcg, jg, jg, cg, cg, 0x64, compg, compg, lcname, job, legend, cname, full, compname);
                } else {
                    f(h, 0xa3d164, cg, cg, 0x64, compg, compg, legend, cname, full, compname);
                }
            } else if both {
                if let Some((lcg, lcname, job)) = praise_legend_club(p) {
                    let jg = p.jg();
                    let (nbg, nbname) = praise_nation_by_index(p.nation_b);
                    let (ncg, ncname) = praise_nation_by_index(p.nation_c);
                    f(h, 0xa3d6d8, lcg, lcg, jg, jg, cg, cg, compg, compg, nbg, nbg, ncg, ncg, lcname, job, legend, cname, full, compname, nbname, ncname);
                } else {
                    let (nbg, nbname) = praise_nation_by_index(p.nation_b);
                    let (ncg, ncname) = praise_nation_by_index(p.nation_c);
                    f(h, 0xa3d5a4, cg, cg, 0x64, compg, compg, nbg, nbg, ncg, ncg, legend, cname, full, compname, nbname, ncname);
                }
            } else if let Some((lcg, lcname, job)) = praise_legend_club(p) {
                let jg = p.jg();
                let (nbg, nbname) = praise_nation_by_index(p.nation_b);
                f(h, 0xa3d47c, lcg, lcg, jg, jg, cg, cg, compg, compg, nbg, nbg, lcname, job, legend, cname, full, compname, nbname);
            } else {
                let (nbg, nbname) = praise_nation_by_index(p.nation_b);
                f(h, 0xa3d370, cg, cg, compg, compg, nbg, nbg, legend, cname, full, compname, nbname);
            }
        }
        2 => {
            p.describe_keep();
            let pg = p.pg();
            if p.legend == -1 {
                f(h, 0xa3e034, cg, cg, pg, pg, compg, compg, legend, cname, pos, full, compname);
            } else if own {
                if let Some((lcg, lcname, job)) = praise_legend_club(p) {
                    let jg = p.jg();
                    f(h, 0xa3d970, lcg, lcg, jg, jg, cg, cg, pg, pg, compg, compg, lcname, job, legend, cname, pos, full, compname);
                } else {
                    let ln = p.legend_nation();
                    let lng = read_i8(ln + nation::SHORT_GENDER_NAME) as i32;
                    f(h, 0xa3d828, lng, lng, cg, cg, pg, pg, 0x64, compg, compg, ln + nation::SHORT_NAME, legend, cname, pos, full, compname);
                }
            } else if both {
                if let Some((lcg, lcname, job)) = praise_legend_club(p) {
                    let jg = p.jg();
                    let (nbg, nbname) = praise_nation_by_index(p.nation_b);
                    let (ncg, ncname) = praise_nation_by_index(p.nation_c);
                    f(h, 0xa3dec0, lcg, lcg, jg, jg, cg, cg, pg, pg, compg, compg, nbg, nbg, ncg, ncg, lcname, job, legend, cname, pos, full, compname, nbname, ncname);
                } else {
                    let ln = p.legend_nation();
                    let lng = read_i8(ln + nation::SHORT_GENDER_NAME) as i32;
                    let (nbg, nbname) = praise_nation_by_index(p.nation_b);
                    let (ncg, ncname) = praise_nation_by_index(p.nation_c);
                    f(h, 0xa3dd50, lng, lng, cg, cg, pg, pg, compg, compg, nbg, nbg, ncg, ncg, ln + nation::SHORT_NAME, legend, cname, pos, full, compname, nbname, ncname);
                }
            } else if let Some((lcg, lcname, job)) = praise_legend_club(p) {
                let jg = p.jg();
                let (nbg, nbname) = praise_nation_by_index(p.nation_b);
                f(h, 0xa3dc04, lcg, lcg, jg, jg, cg, cg, pg, pg, compg, compg, nbg, nbg, lcname, job, legend, cname, pos, full, compname, nbname);
            } else {
                let ln = p.legend_nation();
                let lng = read_i8(ln + nation::SHORT_GENDER_NAME) as i32;
                let (nbg, nbname) = praise_nation_by_index(p.nation_b);
                f(h, 0xa3dabc, lng, lng, cg, cg, pg, pg, compg, compg, nbg, nbg, ln + nation::SHORT_NAME, legend, cname, pos, full, compname, nbname);
            }
        }
        _ => {
            p.adjective(0xc);
            let pg = p.pg();
            if own {
                f(h, 0xa3e120, 0x64, 0x64, pg, pg, compg, compg, adj, pos, full, compname);
            } else if both {
                let (nbg, nbname) = praise_nation_by_index(p.nation_b);
                let (ncg, ncname) = praise_nation_by_index(p.nation_c);
                f(h, 0xa3e2e8, 0x64, 0x64, pg, pg, compg, compg, nbg, nbg, ncg, ncg, adj, pos, full, compname, nbname, ncname);
            } else {
                let (nbg, nbname) = praise_nation_by_index(p.nation_b);
                f(h, 0xa3e1f8, 0x64, 0x64, pg, pg, compg, compg, nbg, nbg, adj, pos, full, compname, nbname);
            }
        }
    }
    if p.rival_club <= -1 {
        return;
    }
    let r = p.reply();
    let rc = Club(read_usize(G_CLUB_TABLE).wrapping_add((p.rival_club as usize).wrapping_mul(club::SIZE)));
    let rlg = rc.gender_name() as i32;
    if p.m1 == 0 {
        if praise_rem(p.legend, 3) == 0 {
            return;
        }
        covered!("nma_4 praise world stage form");
        praise_strcpy(r, h);
        f(h, 0xa3c8f0, rlg, rlg, r, p.short(), rc.addr() + club::NAME);
    } else {
        covered!("nma_4 praise world stage signing");
        let date = praise_date_text(p);
        praise_strcpy(r, h);
        f(h, 0xa3c860, rlg, rlg, 0x64, r, p.short(), rc.addr() + club::NAME, date);
    }
}

/// Kind 0x2b, "{player} praised": by variant 0..3, an outlet praising his form (strength 0x1000000) or journalists
/// hailing him ("in {nation}" abroad), a club's player of the nation, an outlet lost for words ("{nationality} pundit"
/// abroad), an outlet lavishing praise. Other variants go by the strength flags when variant % 4 is not 0: 0x2c0040
/// lethal striker, 0x240040 striker of the competition (long name), 0xc0040 hotshot, 0x40040 striker of the
/// competition, 0x102040, 0x200840 and 0x840 strikers; otherwise the description is kept and, with strength
/// 0x1000000, the media praise him ("{nationality} media" abroad), else the variant becomes club % 4 (C remainder) and
/// the choice starts again (a negative club index with none of these flags loops for ever, as in the original).
/// Original: part of `Media::write_player_praise_news_text` (0x74948e..0x749b63).
pub(crate) unsafe fn praise_body_praised(p: &mut Praise) {
    covered!("nma_4 praise praised");
    p.piece = "body_praised";
    let f = Praise::format();
    let (h, pos, full, short, adj, cname, cg) = (p.head(), p.pos(), p.full(), p.short(), p.adj(), p.cname(), p.cg());
    let outlet = p.at(praise_frame::OUTLET);
    let og = p.outlet_gender as i8 as i32;
    let s = p.strengths;
    let nation = |p: &Praise| {
        let n = Nation(p.nation());
        ((n.short_gender_name() as i8) as i32, n.addr() + nation::SHORT_NAME)
    };
    let comp_long = |p: &Praise| {
        let c = read_usize(G_CLUB_COMP_TABLE).wrapping_add((p.comp as usize).wrapping_mul(0x6b));
        (read_i8(c + competition::GENDER_NAME) as i32, c + competition::NAME)
    };
    let mut v = p.variant;
    loop {
        match v {
            0 => {
                if s & 0x100_0000 != 0 {
                    f(h, 0xa3c754, og, og, cg, cg, 0x64, 0x64, outlet, cname, full, short);
                } else if p.home {
                    f(h, 0xa3c654, cg, cg, p.pg(), p.pg(), 0x64, cname, pos, full);
                } else {
                    let (ng, nname) = nation(p);
                    f(h, 0xa3c538, ng, ng, cg, cg, p.pg(), p.pg(), 0x64, nname, cname, pos, full);
                }
                return;
            }
            1 => {
                if p.home {
                    f(h, 0xa3c480, cg, cg, cname, full);
                } else {
                    let (ng, nname) = nation(p);
                    f(h, 0xa3c3c8, cg, cg, ng, ng, cname, full, nname);
                }
                return;
            }
            2 => {
                if p.home {
                    f(h, 0xa3c300, og, og, cg, cg, outlet, cname, full);
                } else {
                    p.adjective(0x1f);
                    f(h, 0xa3c240, 0x64, cg, cg, adj, cname, full);
                }
                return;
            }
            3 => {
                f(h, 0xa3c164, og, og, cg, cg, outlet, cname, full);
                return;
            }
            _ => {}
        }
        let odd = praise_rem(v, 4) != 0;
        if s & 0x2c0040 == 0x2c0040 && odd {
            let (ng, nname) = nation(p);
            f(h, 0xa3c030, cg, cg, 0x64, ng, ng, cname, full, short, nname);
            return;
        }
        if s & 0x240040 == 0x240040 && odd {
            let (clg, clname) = comp_long(p);
            f(h, 0xa3bee0, cg, cg, 0x64, clg, clg, cname, full, short, clname);
            return;
        }
        if s & 0xc0040 == 0xc0040 && odd {
            if p.home {
                f(h, 0xa3bdf4, cg, cg, cname, full);
            } else {
                p.adjective(0x16);
                f(h, 0xa3bcfc, cg, cg, 0x64, cname, full, adj);
            }
            return;
        }
        if s & 0x40040 == 0x40040 && odd {
            let (clg, clname) = comp_long(p);
            f(h, 0xa3bc10, cg, cg, clg, clg, cname, full, clname);
            return;
        }
        if s & 0x102040 == 0x102040 && odd {
            if p.home {
                f(h, 0xa3bb60, cg, cg, cname, full);
            } else {
                let (ng, nname) = nation(p);
                f(h, 0xa3ba90, cg, cg, ng, ng, cname, full, nname);
            }
            return;
        }
        if s & 0x200840 == 0x200840 && odd {
            if p.home {
                f(h, 0xa3b9e0, cg, cg, cname, full);
            } else {
                let (ng, nname) = nation(p);
                f(h, 0xa3b910, cg, cg, ng, ng, cname, full, nname);
            }
            return;
        }
        if s & 0x840 == 0x840 && odd {
            let (ng, nname) = nation(p);
            f(h, 0xa3b7d0, cg, cg, ng, ng, cname, full, short, nname);
            return;
        }
        p.describe_keep();
        if s & 0x100_0000 != 0 {
            if p.home {
                f(h, 0xa3b6cc, cg, cg, p.pg(), p.pg(), 0x64, cname, pos, full);
            } else {
                p.adjective(0x1c);
                f(h, 0xa3b5a8, 0x64, 0x64, cg, cg, p.pg(), p.pg(), 0x64, adj, cname, pos, full);
            }
            return;
        }
        v = praise_rem(p.club_index, 4);
    }
}

/// Kind 0x2f, "{player} attitude praised": a media pundit's belief (variant 0) or a national newspaper columnist's.
/// Original: part of `Media::write_player_praise_news_text` (0x749b63..0x749c05).
pub(crate) unsafe fn praise_body_attitude(p: &mut Praise) {
    covered!("nma_4 praise attitude");
    p.piece = "body_attitude";
    let f = Praise::format();
    let (h, pos, full, cname, cg) = (p.head(), p.pos(), p.full(), p.cname(), p.cg());
    let g = p.describe();
    if p.variant != 0 {
        f(h, 0xa3b48c, cg, cg, g, g, full, cname, pos);
    } else {
        f(h, 0xa3b378, g, g, cg, cg, pos, full, cname);
    }
}

/// Kind 0x2c (and any kind out of 0x29..0x34), "{player} set for call-up?": national papers lavishing praise, with
/// the rumour of a call-up to the nation of slot 7 ("in {nation}" abroad).
/// Original: part of `Media::write_player_praise_news_text` (0x749c05..0x749d35).
pub(crate) unsafe fn praise_body_call_up(p: &mut Praise) {
    covered!("nma_4 praise call up");
    p.piece = "body_call_up";
    let f = Praise::format();
    let (h, pos, full, cname, cg) = (p.head(), p.pos(), p.full(), p.cname(), p.cg());
    let g = p.describe();
    let (na, nag) = praise_nation_a(p);
    if p.home {
        f(h, 0xa3b258, cg, cg, g, g, nag, nag, cname, full, pos, na);
    } else {
        let n = Nation(p.nation());
        let ng = (n.short_gender_name() as i8) as i32;
        f(h, 0xa3b118, ng, ng, cg, cg, g, g, nag, nag, n.addr() + nation::SHORT_NAME, cname, full, pos, na);
    }
}

/// The club name (`club::NAME`) of club `id` of the club table.
pub(crate) unsafe fn rumour_club_name(id: i32) -> usize {
    club_at(id as isize).addr() + club::NAME
}

/// The grammatical gender byte of the club name (`club::GENDER_NAME`), sign-extended.
pub(crate) unsafe fn rumour_club_gender(id: i32) -> i32 {
    club_at(id as isize).gender_name() as i32
}

/// The short club name (`club::SHORT_NAME`).
pub(crate) unsafe fn rumour_club_short(id: i32) -> usize {
    club_at(id as isize).addr() + club::SHORT_NAME
}

/// The grammatical gender byte of the short club name (`club::SHORT_GENDER_NAME`), sign-extended.
pub(crate) unsafe fn rumour_club_short_gender(id: i32) -> i32 {
    club_at(id as isize).short_gender_name() as i8 as i32
}

/// Appends the text buffer to the Text object (`Text::append_string`, 0x4ae770, thiscall, ret 4).
pub(crate) unsafe fn rumour_append(out: usize, s: usize) {
    exe::text_append_string(out, s);
}

/// The team story inside the club's country: without a division to the club's manager; below reputation 5000 to the
/// division's managers; otherwise to the nation's managers, and then an English club from 6000 also to the Scottish
/// managers, a Scottish one from 6500 to the English ones, the others to the club's manager.
pub(crate) unsafe fn team_story_deliver_in_country(n: usize, club: Club, div: Competition) {
    if div.is_null() {
        return team_story_deliver(n, 1, club.addr());
    }
    if club.reputation() < 0x1388 {
        return team_story_deliver(n, 3, div.addr());
    }
    covered!("nma_5 team story to the nation");
    team_story_deliver(n, 4, club.nation().addr());
    let id = read_u32(club.nation().addr());
    let nation_record = |key: usize| read_usize(G_NATION_TABLE).wrapping_add((read_u32(key) as usize).wrapping_mul(nation::SIZE));
    if id == read_u32(KEY_NATION_ENGLAND) && club.reputation() >= 0x1770 {
        team_story_deliver(n, 4, nation_record(KEY_NATION_SCOTLAND));
    } else if id == read_u32(KEY_NATION_SCOTLAND) && club.reputation() >= 0x1964 {
        team_story_deliver(n, 4, nation_record(KEY_NATION_ENGLAND));
    } else {
        team_story_deliver(n, 1, club.addr());
    }
}

/// In the comparer's rehearsal (`MEDIA_REACTION_DRY_RUN`) a call that may post news is not made: the rehearsal stops
/// there (`MEDIA_REACTION_STOPPED`) and the comparison falls back on the original alone. Outside it: false.
pub(crate) unsafe fn player_story_stops_before_news() -> bool {
    if MEDIA_REACTION_DRY_RUN.load(Relaxed) {
        MEDIA_REACTION_STOPPED.store(true, Relaxed);
        return true;
    }
    false
}

/// STAFF_CONTRACT::apply_event_flags(marks, 0) (`exe::staff_contract_apply_event_flags`); in the rehearsal it stops
/// first when the person would request a transfer (`would_request_transfer`).
pub(crate) unsafe fn player_story_event_flags_or_stop(c: Contract, marks: u32) -> bool {
    if MEDIA_REACTION_DRY_RUN.load(Relaxed) && would_request_transfer(c, marks) {
        MEDIA_REACTION_STOPPED.store(true, Relaxed);
        return true;
    }
    exe::staff_contract_apply_event_flags(c, marks, 0);
    false
}

/// A squad member the squad loops of `respond_to_transfer_interest_story` reach: not null, with a player record and an
/// id below the staff count.
pub(crate) unsafe fn is_story_squad_member(p: Staff) -> bool {
    !p.is_null() && !p.player().is_null() && read_i32(p.addr()) < read_i32(G_STAFF_COUNT)
}

/// `Media::apply_story_effect_flags(club, kind, flags, weight, response, 0, player)`: the effects of the story's outcome.
pub(crate) unsafe fn player_story_effects(this: usize, club: Club, kind: u32, flags: u32, weight: f32, response: u32, player: Staff) {
    let f: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32, usize) = core::mem::transmute(player_story_fns::APPLY_STORY_EFFECT_FLAGS);
    f(this, club.addr(), kind, flags, weight.to_bits(), response, 0, player.addr())
}

/// `Media::adjust_supporter_confidence(club, player, kind, target, response)`.
pub(crate) unsafe fn player_story_supporters(this: usize, club: Club, player: Staff, kind: u32, target: i32, response: u32) {
    let f: unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, u32) = core::mem::transmute(player_story_fns::ADJUST_SUPPORTER_CONFIDENCE);
    f(this, club.addr(), player.addr(), kind, target as u32, response)
}

/// `Media::adjust_board_confidence(club, player, kind, target, response, 0)`.
pub(crate) unsafe fn player_story_board(this: usize, club: Club, player: Staff, kind: u32, target: i32, response: u32) {
    let f: unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, u32, u32) = core::mem::transmute(player_story_fns::ADJUST_BOARD_CONFIDENCE);
    f(this, club.addr(), player.addr(), kind, target as u32, response, 0)
}

/// The player's complaint test of answer 2 to the other stories (`PLAYER_STORY_COMPLAINT_CASE`): a player record with
/// `.current_reputation()` above 6750, `.world_reputation()` above 3750 (the general test also takes a contract
/// `.happiness()` of 100), `.current_ability()` above 120, aged 20 to 33, `.ambition()` above 10, the contract with
/// flags or grievances, its `.morale()` below −25 and wanting to leave, and a zero draw(loyalty). The general test asks
/// `.professionalism()` below 10, `.loyalty()` below 6 and `.temperament()` below 10; the strict one,
/// `.professionalism()` below 6, `.pressure()` above 10 and loyalty or temperament below 6.
pub(crate) unsafe fn player_story_complaint_due(player: Staff, contract: Contract, age: i8, strict: bool) -> bool {
    let sheet = player.player();
    if sheet.is_null() || sheet.current_reputation() <= 0x1a5e {
        return false;
    }
    if sheet.world_reputation() <= 0xea6 && (strict || contract.happiness() != 0x64) {
        return false;
    }
    if sheet.current_ability() <= 0x78 || age <= 0x13 || age >= 0x22 || player.ambition() <= 10 {
        return false;
    }
    let character = if strict {
        player.professionalism() < 6 && player.pressure() > 10 && (player.loyalty() < 6 || player.temperament() < 6)
    } else {
        player.professionalism() < 10 && player.loyalty() < 6 && player.temperament() < 10
    };
    if !character {
        return false;
    }
    if contract.flags() == 0 && contract.grievances() == 0 {
        return false;
    }
    if contract.morale() >= -25 || exe::staff_contract_wants_to_leave(contract) == 0 {
        return false;
    }
    exe::utils_random(player.loyalty() as i32) == 0
}

/// The great player's lines of kinds 0x30 and 0x31: with his club, (club gender, job gender, his club's gender,
/// his club's name, his job, his name); returns None without a club.
pub(crate) unsafe fn praise_legend_club(p: &mut Praise) -> Option<(i32, usize, usize)> {
    if p.legend_club <= -1 {
        return None;
    }
    let job = p.legend_job_name();
    let lc = Club(p.legend_club_rec());
    Some(((lc.short_gender_name() as i8) as i32, lc.addr() + club::SHORT_NAME, job))
}

/// The nation of slot 7 (nation table + index × `nation::SIZE`), its name gender byte and name.
pub(crate) unsafe fn praise_nation_a(p: &Praise) -> (usize, i32) {
    let n = Nation(read_usize(G_NATION_TABLE).wrapping_add((p.nation_a as usize).wrapping_mul(nation::SIZE)));
    (n.addr() + 4, (n.gender_name() as i8) as i32)
}

/// strcat(dst, src).
pub(crate) unsafe fn praise_strcat(dst: usize, src: usize) {
    let mut d = dst;
    while read_u8(d) != 0 {
        d += 1;
    }
    let mut s = src;
    loop {
        let c = read_u8(s);
        write_u8(d, c);
        if c == 0 {
            break;
        }
        d += 1;
        s += 1;
    }
}

/// strcmp(a, b) == 0.
pub(crate) unsafe fn praise_same_text(a: usize, b: usize) -> bool {
    let mut k = 0;
    loop {
        let (x, y) = (read_u8(a + k), read_u8(b + k));
        if x != y {
            return false;
        }
        if x == 0 {
            return true;
        }
        k += 1;
    }
}

/// The date of values 2 and 3 as a long date without the year (`Date::get_long_date_string_no_year`, 0x78, no time of
/// day) into the frame at +0xc58.
pub(crate) unsafe fn praise_date_text(p: &Praise) -> usize {
    let mut date = [0u16; 4];
    exe::new_date(date.as_mut_ptr() as usize, p.m2 as u32, p.m3 as u32);
    let out = p.at(praise_frame::DATE_TEXT);
    exe::date_get_long_date_string_no_year(date.as_mut_ptr() as usize, out, 0x78, 0xff);
    out
}

/// The original's assertion box: the file and line (`crt` splitpath of the media.cpp path), the version, "Error"
/// (`gui_show_message_box`), and the mouse button released.
pub(crate) unsafe fn praise_error_box(p: &Praise, line: u32) {
    let (name, ext) = (p.at(praise_frame::SPLIT_NAME), p.at(praise_frame::SPLIT_EXT));
    exe::crt_strtok(0xa17bec, 0, 0, name as *mut u8, ext as *mut u8);
    let sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    sprintf(0xae24d0, 0x9870e8, exe::utils_get_version_string(), name, ext, line); // "v%s %s.%s %d"
    exe::gui_show_message_box(0x9870e0, 0xae24d0, 0); // "Error"
    write_u32(G_MOUSE_LEFT_BUTTON_DOWN, 0);
}

/// Variant 0 of kind 0x34 (the player shone in the match). Returns true when the paragraph is complete (a win).
pub(crate) unsafe fn praise_competition_v0(p: &mut Praise, m: &PraiseMatch, won: bool) -> bool {
    let f = Praise::format();
    let (h, r, pos, full, short, cname, cg, pg) = (p.head(), p.reply(), p.pos(), p.full(), p.short(), p.cname(), p.cg(), p.pg());
    if p.rival_club > -1 {
        let rv = praise_rival(p);
        let (first, second) = match (won, p.m1 != 0, p.m4 != 0) {
            (true, true, _) => (0xa3eb20, 0xa3ea64),
            (true, false, true) => (0xa3eb20, 0xa3e980),
            (true, false, false) => (0xa3eb20, 0xa3e8c8),
            (false, true, _) => (0xa3e6b4, 0xa3e5f4),
            (false, false, true) => (0xa3e6b4, 0xa3e54c),
            (false, false, false) => (0xa3e6b4, 0xa3e8c8),
        };
        f(h, first, cg, cg, m.sg, m.sg, m.rg, m.rg, full, cname, m.score, m.stage, m.rname);
        if second == 0xa3e54c {
            f(r, second, pg, pg, rv.rgs, rv.rgs, pos, rv.name);
        } else {
            f(r, second, pg, pg, rv.rgs, rv.rgs, pos, short, rv.name);
        }
        praise_strcat(h, r);
    } else {
        let t = if won { 0xa3e77c } else { 0xa3e400 };
        f(h, t, cg, cg, m.sg, m.sg, m.rg, m.rg, pg, pg, full, cname, m.score, m.stage, m.rname, pos, short);
    }
    won
}

/// Variant 1 of kind 0x34 (the player starred in the match). Returns true after a win.
pub(crate) unsafe fn praise_competition_v1(p: &mut Praise, m: &PraiseMatch, won: bool) -> bool {
    let f = Praise::format();
    let (h, pos, full, short, cname, cg, pg) = (p.head(), p.pos(), p.full(), p.short(), p.cname(), p.cg(), p.pg());
    if p.rival_club > -1 {
        let rv = praise_rival(p);
        if won && p.m1 == 0 && p.m4 != 0 {
            f(h, 0xa3f420, 0x64, cg, cg, m.sg, m.sg, m.rg, m.rg, rv.rgs, rv.rgs, 0x64, full, cname, m.score, m.stage, m.rname, rv.name, short);
        } else if !won && p.m1 == 0 && p.m4 != 0 {
            f(h, 0xa3ee64, 0x64, cg, cg, m.sg, m.sg, m.rg, m.rg, rv.rgs, rv.rgs, pg, pg, full, cname, m.score, m.stage, m.rname, rv.name, pos);
        } else {
            let t = match (won, p.m1 != 0) {
                (true, true) => 0xa3f5f8,
                (true, false) => 0xa3f2d0,
                (false, true) => 0xa3f050,
                (false, false) => 0xa3ed14,
            };
            f(h, t, 0x64, cg, cg, m.sg, m.sg, m.rg, m.rg, rv.rgs, rv.rgs, full, cname, m.score, m.stage, m.rname, rv.name);
        }
    } else {
        let t = if won { 0xa3f1a4 } else { 0xa3ebe4 };
        f(h, t, 0x64, cg, cg, m.sg, m.sg, m.rg, m.rg, full, cname, m.score, m.stage, m.rname);
    }
    won
}

/// Variant 2 of kind 0x34 (after helping the club to the score). Returns true after a win.
/// With a rival club and value 1 at 0, the win (0xa3fc3c, 0x7476bd..) and the draw (0xa3f868, 0x747860..) push the
/// genders in different orders: the win `0x64, rival, rival`, the draw `rival, rival, 0x64`. The draw's rival pair is
/// the "{do}" before the club ("o jogador do Real Madrid"); with 0x64 there the article was left out (batch 332).
pub(crate) unsafe fn praise_competition_v2(p: &mut Praise, m: &PraiseMatch, won: bool) -> bool {
    let f = Praise::format();
    let (h, full, short, cname, cg) = (p.head(), p.full(), p.short(), p.cname(), p.cg());
    if p.rival_club > -1 {
        let rv = praise_rival(p);
        if p.m1 != 0 {
            let t = if won { 0xa3fd7c } else { 0xa3f9a8 };
            f(h, t, cg, cg, m.sg, m.sg, m.rg, m.rg, 0x64, 0x64, rv.rgs, rv.rgs, cname, m.score, m.stage, m.rname, full, short, rv.name);
        } else if won {
            f(h, 0xa3fc3c, cg, cg, m.sg, m.sg, m.rg, m.rg, 0x64, rv.rgs, rv.rgs, cname, m.score, m.stage, m.rname, rv.name, full);
        } else {
            f(h, 0xa3f868, cg, cg, m.sg, m.sg, m.rg, m.rg, rv.rgs, rv.rgs, 0x64, cname, m.score, m.stage, m.rname, rv.name, full);
        }
    } else {
        let t = if won { 0xa3fb20 } else { 0xa3f74c };
        f(h, t, cg, cg, m.sg, m.sg, m.rg, m.rg, 0x64, cname, m.score, m.stage, m.rname, full);
    }
    won
}

/// The other variants of kind 0x34 (after the club saw off the challenge / played out the score). Returns true after
/// a win.
pub(crate) unsafe fn praise_competition_other(p: &mut Praise, m: &PraiseMatch, won: bool) -> bool {
    let f = Praise::format();
    let (h, r, pos, full, short, cname, cg, pg, legend) =
        (p.head(), p.reply(), p.pos(), p.full(), p.short(), p.cname(), p.cg(), p.pg(), p.lname_buf());
    let first = |h: usize| {
        if won {
            f(h, 0xa40290, cg, cg, m.rg, m.rg, m.sg, m.sg, pg, pg, 0x64, 0x64, cname, m.rname, m.score, m.stage, pos, full, legend);
        } else {
            f(h, 0xa3ff94, cg, cg, m.sg, m.sg, m.rg, m.rg, pg, pg, 0x64, 0x64, cname, m.score, m.stage, m.rname, pos, full, legend);
        }
    };
    if p.rival_club <= -1 {
        first(h);
        return won;
    }
    let rv = praise_rival(p);
    if p.m1 != 0 {
        let date = praise_date_text(p);
        first(h);
        f(r, 0xa40214, 0x64, rv.rgs, rv.rgs, 0x64, short, rv.name, date);
    } else {
        first(h);
        if p.m4 != 0 && won {
            f(r, 0xa40168, 0x64, rv.rng, rv.rng, rv.rgs, rv.rgs, short, rv.nation_name, rv.name);
        } else if p.m4 != 0 {
            f(r, 0xa3fef0, rv.rng, rv.rng, rv.rgs, rv.rgs, short, rv.nation_name, rv.name);
        } else {
            f(r, 0xa400e8, 0x64, rv.rng, rv.rng, rv.rgs, rv.rgs, short, rv.nation_name, rv.name);
        }
    }
    praise_strcat(h, r);
    won
}

/// A nation by index (nation table + index × `nation::SIZE`, unchecked as in the original): its short-name gender
/// byte and short name.
pub(crate) unsafe fn praise_nation_by_index(i: i32) -> (i32, usize) {
    let n = Nation(read_usize(G_NATION_TABLE).wrapping_add((i as usize).wrapping_mul(nation::SIZE)));
    ((n.short_gender_name() as i8) as i32, n.addr() + nation::SHORT_NAME)
}

/// strcpy(dst, src).
pub(crate) unsafe fn praise_strcpy(dst: usize, src: usize) {
    write_u8(dst, 0);
    praise_strcat(dst, src);
}

pub(crate) unsafe fn praise_rival(p: &Praise) -> PraiseRival {
    let r = Club(read_usize(G_CLUB_TABLE).wrapping_add((p.rival_club as usize).wrapping_mul(club::SIZE)));
    let n = r.nation();
    PraiseRival {
        rgs: (r.short_gender_name() as i8) as i32,
        name: r.addr() + club::SHORT_NAME,
        rng: (n.short_gender_name() as i8) as i32,
        nation_name: n.addr() + nation::SHORT_NAME,
    }
}

/// The media.cpp path for the error box.
pub(crate) const MEDIA_CPP: usize = 0xa17bec;

/// The ids of the media response screen: a response (data 1..3), Ok and Cancel.
pub(crate) const MEDIA_RESPONSE_ID: u32 = 0x1485;

pub(crate) const MEDIA_RESPONSE_OK: u32 = 0x109b;

pub(crate) const MEDIA_RESPONSE_CANCEL: u32 = 0x109c;

/// The news kinds the media response screen tells apart (the news item's first dword).
pub(crate) const MEDIA_NEWS_PLAYER_STORY: u32 = 0xbdd;

pub(crate) const MEDIA_NEWS_TEAM_STORY: u32 = 0xbdf;

pub(crate) const MEDIA_NEWS_SENT_OFF: u32 = 0xbe6;

pub(crate) const MEDIA_NEWS_WANTS_FIRST_TEAM: u32 = 0xbe8;

pub(crate) const MEDIA_NEWS_RIVAL_SIGNING: u32 = 0xfbc;

/// How the media response screen's question reads, by the story code (parameter 2): with the person's name
/// (`Name`), without it (`Plain`), with it when there is a person and without otherwise (`NameOrPlain`), with 100
/// and the name (`Hundred`), or with the club (gender char +0x52, name +0x38: `Club` with and without the name,
/// `ClubOrNation` with the name or else the club's division nation).
#[derive(Clone, Copy)]
pub(crate) enum MediaQuestion {
    Name(usize),
    Plain(usize),
    NameOrPlain(usize, usize),
    Hundred(usize),
    Club(usize, usize),
    ClubOrNation(usize, usize),
}

/// The locals of the original's body path (the slots of the news item, the names written once and the buffers).
pub(crate) struct PlayerStory {
    pub(crate) news: usize,
    /// slot 0: the player (staff index)
    pub(crate) player: i32,
    /// slots 1..3: the player's name ids
    pub(crate) names: [i32; 3],
    /// slot 4: the player's club (club index; -1 none)
    pub(crate) club: i32,
    /// slot 5: the variant of the story
    pub(crate) subtype: i32,
    /// slot 6: the outlet type (1..6, other: website)
    pub(crate) outlet: i32,
    /// slot 7 (unused by the text)
    pub(crate) slot7: i32,
    /// slot 8 (unused by the text)
    pub(crate) slot8: i32,
    /// slot 9: the story kind
    pub(crate) kind: i32,
    /// slot 10: the reader paragraph's case
    pub(crate) reader_case: i32,
    /// slot 11: the second person's index (-1 none)
    pub(crate) second: i32,
    /// slots 12..14: the second person's name ids
    pub(crate) second_names: [i32; 3],
    /// slot 15: he has not been left out of the side
    pub(crate) in_the_side: i32,
    pub(crate) slot16: i32,
    pub(crate) slot17: i32,
    pub(crate) slot18: i32,
    /// slot 23: the third person (staff index; the human manager when it is him)
    pub(crate) third: i32,
    /// slots 24..26: the third person's name ids
    pub(crate) third_names: [i32; 3],
    pub(crate) slot27: i32,
    /// slot 28: the story comes with a match (fixture record from slot 29)
    pub(crate) with_fixture: i32,
    /// the fixture record (date, ..., +0x15 the other club, +0x19 and +0x1a the goals)
    pub(crate) fixture: [u8; 0x20],
    /// with a fixture, the slot after it (the result code 1..4); without one, never written
    pub(crate) result: i32,
    /// the player's qualities (for `write_player_description`)
    pub(crate) qualities: i32,
    /// the player's position mask (for `write_position_name` and the description)
    pub(crate) position: i32,
    /// the pundit's id (word; -1 none)
    pub(crate) pundit: i32,
    /// the position mask for `position_mask_get_text`
    pub(crate) position_mask: i32,
    pub(crate) byte_3272: u8,
    pub(crate) byte_3271: u8,
    /// the fourth person (-1 none) and his name ids
    pub(crate) fourth: i32,
    pub(crate) fourth_names: [i32; 3],
    /// the player's offset in the staff table and the third person's
    pub(crate) player_off: usize,
    pub(crate) third_off: usize,
    /// the player's club is in the nation of the human manager on screen (the "local" media)
    pub(crate) local: u32,
    /// the outlet's grammar mark
    pub(crate) mark: u8,
    /// the gender byte of the position name (only the low byte is set; the original passes the dword on)
    pub(crate) position_gender: u8,
    /// the gender byte of the position mask text
    pub(crate) mask_gender: u8,
    pub(crate) name: [u8; 0xc8],
    pub(crate) name5: [u8; 0x78],
    pub(crate) third_name: [u8; 0xf0],
    pub(crate) third_name5: [u8; 0x78],
    pub(crate) second_name: [u8; 0xc8],
    pub(crate) fourth_name: [u8; 0x78],
    pub(crate) position_text: [u8; 0xc8],
    pub(crate) mask_text: [u8; 0x200],
    pub(crate) outlet_name: [u8; 0x200],
    pub(crate) adjective: [u8; 0x80],
    pub(crate) score: [u8; 0x38],
    pub(crate) text: [u8; 0x1388],
    pub(crate) extra: [u8; 0x400],
    pub(crate) long_extra: [u8; 0x1588],
}

impl PlayerStory {
    /// The club record of the story (`G_CLUB_TABLE` + `club::SIZE` × index).
    pub(crate) unsafe fn club_rec(&self) -> usize {
        read_usize(G_CLUB_TABLE).wrapping_add((self.club as usize).wrapping_mul(club::SIZE))
    }

    /// The club's short name and its gender byte (sign extended).
    pub(crate) unsafe fn club_short(&self) -> (usize, i32) {
        let c = self.club_rec();
        (c + club::SHORT_NAME, read_i8(c + club::SHORT_GENDER_NAME) as i32)
    }

    /// The club's nation record (`club::NATION`, a pointer after the load).
    pub(crate) unsafe fn club_nation(&self) -> usize {
        read_usize(self.club_rec() + club::NATION)
    }

    /// The other club of the fixture (+0x15).
    pub(crate) unsafe fn other_club(&self) -> usize {
        let i = u32::from_le_bytes([self.fixture[0x15], self.fixture[0x16], self.fixture[0x17], self.fixture[0x18]]);
        read_usize(G_CLUB_TABLE).wrapping_add((i as usize).wrapping_mul(club::SIZE))
    }

    /// The two goal counts of the fixture (+0x19, +0x1a), signed bytes.
    pub(crate) fn goals(&self) -> (i8, i8) {
        (self.fixture[0x19] as i8, self.fixture[0x1a] as i8)
    }

    /// The nationality adjective of the club's nation into `adjective` (`exe::nation_get_nationality_adjective`, size
    /// 0x78, the form given).
    pub(crate) unsafe fn club_adjective(&mut self, form: u32) {
        exe::nation_get_nationality_adjective(self.club_nation(), self.adjective.as_mut_ptr() as usize, 0x78, form);
    }

}

impl PlayerStory {
    /// Reads the slots, writes the names and the position texts, and works out whether the media is local.
    pub(crate) unsafe fn read(news: usize) -> PlayerStory {
        let s = |k: i8| exe::newsitem_get_slot(news, k as u32) as i32;
        let mut st: PlayerStory = core::mem::zeroed();
        st.news = news;
        exe::date_date_54a110(st.fixture.as_mut_ptr() as usize);
        st.player = s(0);
        st.names = [s(1), s(2), s(3)];
        st.club = s(4);
        st.subtype = s(5);
        st.outlet = s(6);
        st.slot7 = s(7);
        st.slot8 = s(8);
        st.kind = s(9);
        st.reader_case = s(10);
        st.second = s(11);
        st.second_names = [s(12), s(13), s(14)];
        st.in_the_side = s(15); // (the original asks for slot 14 twice, and never for 15)
        st.slot16 = s(16);
        st.slot17 = s(17);
        st.slot18 = s(18);
        st.third = s(23);
        st.third_names = [s(24), s(25), s(26)];
        st.slot27 = s(27);
        st.with_fixture = s(28);
        if st.with_fixture != 0 {
            let read_fixture: unsafe extern "C" fn(usize, *mut u8, usize) -> u32 = core::mem::transmute(PLAYER_STORY_READ_FIXTURE);
            let mut counter: u8 = 0x1d;
            read_fixture(news, &mut counter, st.fixture.as_mut_ptr() as usize);
            let mut next = || {
                let k = counter;
                counter = counter.wrapping_add(1);
                s(k as i8)
            };
            st.result = next();
            st.qualities = next();
            st.position = next();
            st.pundit = next();
            st.position_mask = 0;
            st.byte_3272 = 0;
            st.byte_3271 = 0;
            st.fourth = -1;
            st.fourth_names = [-1; 3];
        } else {
            st.qualities = s(0x1d);
            st.position = s(0x1e);
            st.pundit = s(0x1f);
            st.position_mask = s(0x20);
            st.byte_3272 = s(0x21) as u8;
            st.byte_3271 = s(0x22) as u8;
            st.fourth = s(0x23);
            st.fourth_names = [s(0x24), s(0x25), s(0x26)];
        }
        let mask_text: unsafe extern "C" fn(u32, usize, u32) -> u8 = core::mem::transmute(PLAYER_STORY_POSITION_MASK_GET_TEXT);
        st.mask_gender = mask_text(st.position_mask as u32, st.mask_text.as_mut_ptr() as usize, 0);
        st.player_off = (st.player as usize).wrapping_mul(staff::SIZE);
        st.third_off = (st.third as usize).wrapping_mul(staff::SIZE);
        let staff_table = read_usize(G_STAFF_TABLE);
        let [a, b, c] = st.names;
        exe::database_format_name_from_ids(a as u32, b as u32, c as u32, st.name.as_mut_ptr(), 0x78, 1, st.player as u32);
        exe::database_format_name_from_ids(a as u32, b as u32, c as u32, st.name5.as_mut_ptr(), 0x78, 5, st.player as u32);
        let [a, b, c] = st.third_names;
        exe::database_format_name_from_ids(a as u32, b as u32, c as u32, st.third_name.as_mut_ptr(), 0x78, 1, st.third as u32);
        exe::database_format_name_from_ids(a as u32, b as u32, c as u32, st.third_name5.as_mut_ptr(), 0x78, 5, st.third as u32);
        // the original passes a fourth argument (1) the routine does not read
        let position_name: unsafe extern "C" fn(u32, usize, u32, u32) -> u8 = core::mem::transmute(PLAYER_STORY_WRITE_POSITION_NAME);
        st.position_gender = position_name(st.position as u32, st.position_text.as_mut_ptr() as usize, 0xc8, 1);
        if staff_table.wrapping_add(st.third_off) == staff_table.wrapping_add(st.player_off) {
            story_lang!(st.position_text.as_mut_ptr(), 0xa242e0); // "player-manager"
            st.position_gender = 0;
        }
        if st.second != -1 {
            // the player's index goes with the second person's names (the original's choice)
            let [a, b, c] = st.second_names;
            exe::database_format_name_from_ids(a as u32, b as u32, c as u32, st.second_name.as_mut_ptr(), 0x78, 1, st.player as u32);
        } else {
            st.second_name[0] = 0;
        }
        if st.fourth == -1 {
            st.fourth_name[0] = 0;
        } else {
            let [a, b, c] = st.fourth_names;
            exe::database_format_name_from_ids(a as u32, b as u32, c as u32, st.fourth_name.as_mut_ptr(), 0x78, 1, st.fourth as u32);
        }
        // the media is local when the player's club is in the nation of the human manager on screen: his club's nation,
        // or his own nation without a club
        let manager = read_usize(G_SCREEN_RECORDS_MANAGER + (read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300));
        st.local = 0;
        if manager != 0 {
            let job = read_usize(manager + staff::CLUB_JOB);
            let nation = st.club_nation();
            if job != 0 {
                if read_usize(job + club::NATION) == nation {
                    st.local = 1;
                }
            } else if nation == read_usize(manager + staff::NATION) {
                st.local = 1;
            }
        }
        st
    }

    /// The outlet's name into `outlet_name` and its grammar mark: the pundit's name when the media is local and the
    /// story names one; otherwise the outlet type (local: "national newspaper"...; foreign: with the nation's adjective).
    pub(crate) unsafe fn write_outlet(&mut self) {
        player_story_piece("outlet");
        covered!("nma_3 outlet");
        let nation = self.club_nation();
        if self.club != -1 && self.outlet != -1 && self.pundit as i16 != -1 && nation != 0 && self.local != 0 {
            covered!("nma_3 pundit");
            let pundit_name: unsafe extern "thiscall" fn(usize, u32, u32, usize, *mut u8) = core::mem::transmute(PLAYER_STORY_GET_PUNDIT_NAME);
            pundit_name(read_usize(G_PUNDIT_LIST), self.outlet as u32, self.pundit as u32, self.outlet_name.as_mut_ptr() as usize, &mut self.mark);
            return;
        }
        let out = self.outlet_name.as_mut_ptr();
        let (plain, form, foreign) = match self.outlet {
            1 => (0xa242cc, 0x16, 0xa24294), // national newspaper
            2 => (0xa24284, 0x17, 0xa24250), // local newspaper
            3 => (0xa24238, 0x18, 0xa24208), // national radio station
            4 => (0xa241f4, 0x18, 0xa241bc), // local radio station
            5 => (0xa241b0, 0x19, 0xa24184), // magazine
            6 => (0xa24174, 0x1a, 0xa24144), // sports paper
            _ => (0xa2413c, 0x1a, 0xa24110), // website
        };
        if self.local != 0 {
            story_lang!(out, plain);
        } else {
            self.club_adjective(form);
            story_lang!(out, foreign, 0x64, self.adjective.as_ptr());
        }
        self.mark = if self.outlet == 5 { (exe::langlib_get_language() == 8) as u8 } else { 0 };
    }

    /// Kind 0x23: the player is fed up with being left out.
    pub(crate) unsafe fn left_out(&mut self) {
        player_story_piece("left out (0x23)");
        covered!("nma_3 left out");
        let (short, g) = self.club_short();
        let (text, name) = (self.text.as_mut_ptr(), self.name.as_ptr());
        let mark = self.mark as i8 as i32;
        match self.subtype {
            0 if self.local != 0 => story_lang!(text, 0xa23d38, g, g, 0x64, short, name),
            0 => {
                self.club_adjective(0x1c);
                story_lang!(text, 0xa23c40, g, g, 0x64, 0x64, 0x64, short, name, self.adjective.as_ptr());
            }
            1 => story_lang!(text, 0xa23e0c, g, g, 0x64, short, name),
            2 => story_lang!(text, 0xa23efc, g, g, 0x64, short, name),
            _ => story_lang!(text, 0xa23ffc, mark, mark, g, g, name, self.outlet_name.as_ptr(), short),
        }
    }

    /// Kind 0xe: the media questions the player's ability.
    pub(crate) unsafe fn ability(&mut self) {
        player_story_piece("ability (0xe)");
        covered!("nma_3 ability");
        let (short, g) = self.club_short();
        let (text, name) = (self.text.as_mut_ptr(), self.name.as_ptr());
        let local = self.local != 0;
        let foreign = |st: &mut PlayerStory, form: u32, tpl: usize| {
            st.club_adjective(form);
            story_lang!(text, tpl, 0x64, 0x64, g, g, st.adjective.as_ptr(), name, short);
        };
        match self.subtype {
            0 if local => story_lang!(text, 0xa23b98, 0x64, g, g, name, short),
            0 => foreign(self, 0x16, 0xa23ad0),
            1 if local => story_lang!(text, 0xa23a20, 0x64, g, g, name, short),
            1 => foreign(self, 0x16, 0xa2395c),
            2 if local => story_lang!(text, 0xa2389c, 0x64, g, g, name, short),
            2 => foreign(self, 0x1e, 0xa237bc),
            3 => story_lang!(text, 0xa236ec, 0x64, g, g, name, short),
            _ => story_lang!(text, 0xa23628, g, g, 0x64, short, name),
        }
    }

    /// Kind 0xd: the player is accused of complacency.
    pub(crate) unsafe fn complacency(&mut self) {
        player_story_piece("complacency (0xd)");
        covered!("nma_3 complacency");
        let (short, g) = self.club_short();
        let (text, name, outlet) = (self.text.as_mut_ptr(), self.name.as_ptr(), self.outlet_name.as_ptr());
        let mark = self.mark as i8 as i32;
        match self.subtype {
            0 => story_lang!(text, 0xa232c0, mark, mark, g, g, 0x64, outlet, short, name),
            1 => story_lang!(text, 0xa233b0, mark, mark, 0x64, g, g, outlet, name, short),
            2 => story_lang!(text, 0xa23474, mark, mark, 0x64, g, g, outlet, name, short),
            _ => story_lang!(text, 0xa23558, g, g, 0x64, short, name),
        }
    }

    /// The score of the fixture, the higher number first ("%d-%d").
    pub(crate) unsafe fn write_score(&mut self) {
        let (a, b) = self.goals();
        story_crt!(self.score.as_mut_ptr(), 0x98c114, a.max(b) as i32, a.min(b) as i32);
    }

    /// Kind 0x11: the media questions the player's contribution (after a match, with the score; without one, the
    /// supporters speak out).
    pub(crate) unsafe fn contribution(&mut self) {
        let (short, g) = self.club_short();
        let (text, name) = (self.text.as_mut_ptr(), self.name.as_ptr());
        if self.with_fixture == 0 {
            player_story_piece("fan criticism (0x11 without a match)");
            covered!("nma_3 fan criticism");
            story_lang!(text, 0xa21cb4, g, g, 0x64, short, name);
            return;
        }
        player_story_piece("contribution (0x11)");
        covered!("nma_3 contribution");
        self.write_score();
        let description: unsafe extern "C" fn(i32, u32, u32, usize, i32, u32, u32) -> u8 = core::mem::transmute(PLAYER_STORY_WRITE_PLAYER_DESCRIPTION);
        let dg = description(self.player, self.position as u32, self.qualities as u32, self.position_text.as_mut_ptr() as usize, 0xc8, self.position_gender as u32, 1) as i8 as i32;
        let (g1, g2) = self.goals();
        let c2 = self.other_club();
        let c2name = c2 + club::NAME;
        let c2g = read_i8(c2 + club::GENDER_NAME) as i32;
        let (score, pos, outlet, name5) = (self.score.as_ptr(), self.position_text.as_ptr(), self.outlet_name.as_ptr(), self.name5.as_ptr());
        let nation = self.club_nation();
        let (nshort, ng) = (nation + nation::SHORT_NAME, read_i8(nation + nation::SHORT_GENDER_NAME) as i32);
        let local = self.local != 0;
        let by_score = |win: usize, draw: usize, loss: usize| if g1 > g2 { win } else if g1 == g2 { draw } else { loss };
        match self.subtype {
            0 => {
                let mark = self.mark as i8 as i32;
                self.slot27 = g;
                let tpl = by_score(0xa22094, 0xa21f7c, 0xa21e60);
                story_lang!(text, tpl, g, g, c2g, c2g, mark, mark, 0x64, short, score, c2name, outlet, name);
            }
            1 => {
                self.slot27 = g;
                if local {
                    let tpl = by_score(0xa22820, 0xa2258c, 0xa222fc);
                    story_lang!(text, tpl, g, g, c2g, c2g, dg, dg, 0x64, short, score, c2name, pos, name);
                } else {
                    self.position_mask = c2g;
                    self.position = ng;
                    let tpl = by_score(0xa226d4, 0xa2243c, 0xa221a8);
                    story_lang!(text, tpl, ng, ng, g, g, c2g, c2g, dg, dg, 0x64, nshort, short, score, c2name, pos, name);
                }
            }
            _ => {
                self.slot27 = g;
                if local {
                    if g1 > g2 {
                        story_lang!(text, 0xa23154, g, g, c2g, c2g, dg, dg, name, short, c2name, score, pos);
                    } else {
                        let tpl = if g1 == g2 { 0xa22e34 } else { 0xa22b14 };
                        story_lang!(text, tpl, g, g, c2g, c2g, dg, dg, name, short, score, c2name, pos);
                    }
                } else {
                    self.position_mask = c2g;
                    self.position = ng;
                    if g1 > g2 {
                        story_lang!(text, 0xa22fa4, ng, ng, 0x64, g, g, c2g, c2g, dg, dg, name, nshort, name5, short, c2name, score, pos);
                    } else {
                        let tpl = if g1 == g2 { 0xa22c84 } else { 0xa22964 };
                        story_lang!(text, tpl, ng, ng, 0x64, g, g, c2g, c2g, dg, dg, name, nshort, name5, short, score, c2name, pos);
                    }
                }
            }
        }
        self.draw_result();
    }

    /// After a drawn match (kinds 0x11 and 0xa): how the club eventually won or lost (the result code), appended.
    pub(crate) unsafe fn draw_result(&mut self) {
        let (g1, g2) = self.goals();
        if g1 != g2 {
            return;
        }
        let tpl = match self.result {
            1 => 0xa21e0c,
            2 => 0xa21684,
            3 => 0xa21dc0,
            4 => 0xa21d74,
            _ => return,
        };
        player_story_piece("draw result");
        covered!("nma_3 draw result");
        let (short, g) = self.club_short();
        story_lang!(self.extra.as_mut_ptr(), tpl, g, g, short);
        story_strcat(self.text.as_mut_ptr() as usize, self.extra.as_ptr() as usize);
    }

    /// Kind 0xc: the media questions the player's commitment.
    pub(crate) unsafe fn commitment(&mut self) {
        player_story_piece("commitment (0xc)");
        covered!("nma_3 commitment");
        let (short, g) = self.club_short();
        let mark = self.mark as i8 as i32;
        story_lang!(self.text.as_mut_ptr(), 0xa21bdc, mark, mark, g, g, self.outlet_name.as_ptr(), self.name.as_ptr(), short);
    }

    /// Kind 0x13: the player's indiscipline (with bit 1 of the position mask, without the position text).
    pub(crate) unsafe fn indiscipline(&mut self) {
        player_story_piece("indiscipline (0x13)");
        covered!("nma_3 indiscipline");
        let (short, g) = self.club_short();
        let mark = self.mark as i8 as i32;
        let (text, name, outlet) = (self.text.as_mut_ptr(), self.name.as_ptr(), self.outlet_name.as_ptr());
        if self.position_mask as u8 & 1 == 1 {
            story_lang!(text, 0xa21acc, mark, mark, g, g, outlet, short, name);
        } else {
            let mg = self.mask_gender as i8 as i32;
            story_lang!(text, 0xa21998, mark, mark, g, g, mg, outlet, short, name, self.mask_text.as_ptr());
        }
    }

    /// Kind 0xa with a match: the player's contribution in the match, with the score and the other club.
    pub(crate) unsafe fn contribution_after_match(&mut self) {
        player_story_piece("contribution after a match (0xa)");
        covered!("nma_3 contribution after a match");
        self.write_score();
        let (short, g) = self.club_short();
        let (g1, g2) = self.goals();
        let c2 = self.other_club();
        let (c2name, c2g) = (c2 + club::NAME, read_i8(c2 + club::GENDER_NAME) as i32);
        let mark = self.mark as i8 as i32;
        let tpl = if g1 > g2 { 0xa21834 } else if g1 == g2 { 0xa216d0 } else { 0xa2151c };
        story_lang!(self.text.as_mut_ptr(), tpl, mark, mark, g, g, c2g, c2g, self.outlet_name.as_ptr(), short, self.name.as_ptr(),
            self.score.as_ptr(), c2name, self.third_name.as_ptr());
        if g1 == g2 {
            self.draw_result();
        }
    }


    /// The record of a nation by index (`G_NATION_TABLE` + 0x122 × index): its name (+4) and the name's gender byte.
    pub(crate) unsafe fn nation_by_index(i: i32) -> (usize, usize, i32) {
        let n = read_usize(G_NATION_TABLE).wrapping_add((i as usize).wrapping_mul(0x122));
        (n, n + 4, read_i8(n + nation::GENDER_NAME) as i32)
    }

    /// The club's nation: its short name and the short name's gender byte.
    pub(crate) unsafe fn club_nation_short(&self) -> (usize, i32) {
        let n = self.club_nation();
        (n + nation::SHORT_NAME, read_i8(n + nation::SHORT_GENDER_NAME) as i32)
    }

    /// Kind 9: the media questions the purchase of the player (slot 27: the rival manager's club).
    pub(crate) unsafe fn purchase(&mut self) {
        player_story_piece("purchase (9)");
        covered!("nma_3 purchase");
        let (short, g) = self.club_short();
        let (text, name) = (self.text.as_mut_ptr(), self.name.as_ptr());
        let local = self.local != 0;
        let c3 = read_usize(G_CLUB_TABLE).wrapping_add((self.slot27 as usize).wrapping_mul(club::SIZE));
        let (c3short, c3g) = (c3 + club::SHORT_NAME, read_i8(c3 + club::SHORT_GENDER_NAME) as i32);
        let rival = self.second_name.as_ptr();
        match self.subtype {
            0 if local => story_lang!(text, 0xa213f4, c3g, c3g, g, g, c3short, rival, name, short),
            0 => {
                self.club_adjective(0x1c);
                story_lang!(text, 0xa212ac, c3g, c3g, 0x64, 0x64, g, g, c3short, rival, self.adjective.as_ptr(), name, short);
            }
            1 => story_lang!(text, 0xa211e0, c3g, c3g, g, g, c3short, rival, short, name),
            2 if local => story_lang!(text, 0xa21124, g, g, name, short),
            2 => {
                self.club_adjective(0x16);
                story_lang!(text, 0xa21048, g, g, 0x64, name, short, self.adjective.as_ptr());
            }
            3 => story_lang!(text, 0xa20f8c, g, g, short, name),
            4 if local => story_lang!(text, 0xa20ec4, 0x64, g, g, name, short),
            4 => {
                self.club_adjective(0x1c);
                story_lang!(text, 0xa20ddc, 0x64, g, g, 0x64, 0x64, name, short, self.adjective.as_ptr());
            }
            _ if local => story_lang!(text, 0xa20d20, g, g, name, short),
            _ => {
                let (nshort, ng) = self.club_nation_short();
                story_lang!(text, 0xa20c48, ng, ng, g, g, nshort, name, short);
            }
        }
    }

    /// Kind 0x22: the player blasts his manager.
    pub(crate) unsafe fn blast_at_manager(&mut self) {
        player_story_piece("blast at manager (0x22)");
        covered!("nma_3 blast at manager");
        let (short, g) = self.club_short();
        let (text, name, manager) = (self.text.as_mut_ptr(), self.name.as_ptr(), self.third_name.as_ptr());
        if self.subtype != 0 {
            story_lang!(text, 0xa20b08, g, g, short, manager, name, self.third_name5.as_ptr());
        } else {
            story_lang!(text, 0xa209d0, g, g, 0x64, short, name, manager, self.name5.as_ptr());
        }
    }

    /// Kind 0x21: the player blames his manager for his spell of poor form.
    pub(crate) unsafe fn blames_manager(&mut self) {
        player_story_piece("blames manager (0x21)");
        covered!("nma_3 blames manager");
        let (short, g) = self.club_short();
        let (text, name, name5, manager) = (self.text.as_mut_ptr(), self.name.as_ptr(), self.name5.as_ptr(), self.third_name.as_ptr());
        match self.subtype {
            0 => story_lang!(text, 0xa203d0, 0x64, name, manager),
            1 => story_lang!(text, 0xa20494, g, g, 0x64, short, name, manager, name5),
            2 => story_lang!(text, 0xa205dc, 0x64, name, manager, name5, self.third_name5.as_ptr()),
            _ if self.local != 0 => story_lang!(text, 0xa2086c, g, g, 0x64, short, name, name5, manager),
            _ => {
                let (nshort, ng) = self.club_nation_short();
                story_lang!(text, 0xa206e4, g, g, ng, ng, 0x64, short, name, nshort, name5, manager);
            }
        }
    }

    /// Kind 8: the media questions the player's attitude.
    pub(crate) unsafe fn attitude(&mut self) {
        player_story_piece("attitude (8)");
        covered!("nma_3 attitude");
        let (short, g) = self.club_short();
        let (text, name) = (self.text.as_mut_ptr(), self.name.as_ptr());
        let mark = self.mark as i8 as i32;
        if self.subtype != 0 {
            story_lang!(text, 0xa202f8, g, mark, mark, g, 0x64, self.outlet_name.as_ptr(), name, short);
        } else if self.local != 0 {
            story_lang!(text, 0xa20244, g, g, 0x64, name, short);
        } else {
            let (nshort, ng) = self.club_nation_short();
            story_lang!(text, 0xa20174, ng, ng, g, g, 0x64, nshort, name, short);
        }
    }

    /// Kind 1: the player's private life in the papers (slot 7: a nation, slot 8: a city). Subtypes above 6 write
    /// nothing (the original leaves its text buffer as it was).
    pub(crate) unsafe fn private_life(&mut self) {
        player_story_piece("private life (1)");
        covered!("nma_3 private life");
        let (short, g) = self.club_short();
        let (text, name, outlet) = (self.text.as_mut_ptr(), self.name.as_ptr(), self.outlet_name.as_ptr());
        let mark = self.mark as i8 as i32;
        let local = self.local != 0;
        let slot8 = self.slot8;
        let city = || {
            let c = read_usize(G_CITY_TABLE).wrapping_add((slot8 as usize).wrapping_mul(0x38));
            (c + 4, read_i8(c + city::GENDER_NAME) as i32)
        };
        match self.subtype {
            0 => story_lang!(text, 0xa2006c, mark, mark, g, g, 0x64, outlet, name, short),
            1 => {
                let (_, nname, natg) = Self::nation_by_index(self.slot7);
                story_lang!(text, 0xa1ff4c, mark, mark, 0x64, natg, natg, g, g, outlet, name, nname, short);
            }
            2 if local => story_lang!(text, 0xa1fe8c, g, g, name, short),
            2 => {
                let (nshort, ng) = self.club_nation_short();
                story_lang!(text, 0xa1fdb0, ng, ng, g, g, nshort, name, short);
            }
            3 if local => {
                let (cname, cg) = city();
                story_lang!(text, 0xa1fcd0, cg, cg, name, cname);
            }
            3 => {
                self.club_adjective(0x1d);
                let (cname, cg) = city();
                story_lang!(text, 0xa1fbd4, 0x64, cg, cg, self.adjective.as_ptr(), name, cname);
            }
            4 | 6 => {
                let (_, nname, natg) = Self::nation_by_index(self.slot7);
                let tpl = if self.subtype == 4 { 0xa1fb00 } else { 0xa1f8ec };
                story_lang!(text, tpl, mark, mark, g, g, natg, natg, outlet, short, name, nname);
            }
            5 => {
                let (n, _, _) = Self::nation_by_index(self.slot7);
                exe::nation_get_nationality_adjective(n, self.adjective.as_mut_ptr() as usize, 0x78, 2);
                story_lang!(text, 0xa1f9f0, mark, mark, g, g, 0x64, 0x64, outlet, short, name, self.adjective.as_ptr());
            }
            _ => {}
        }
    }

    /// Kind 0x25: the player is concerned by a transfer rumour.
    pub(crate) unsafe fn transfer_rumour(&mut self) {
        player_story_piece("transfer rumour (0x25)");
        covered!("nma_3 transfer rumour");
        let c = self.club_rec();
        let mark = self.mark as i8 as i32;
        let (cname, cg) = (c + club::NAME, read_i8(c + club::GENDER_NAME) as i32);
        let mg = self.mask_gender as i8 as i32;
        story_lang!(self.text.as_mut_ptr(), 0xa1f7b4, mark, mark, 0x64, cg, cg, mg, 0x64, self.outlet_name.as_ptr(), self.name.as_ptr(), cname,
            self.mask_text.as_ptr(), self.fourth_name.as_ptr());
    }

    /// Kind 0x1e: an exclusive article about the player.
    pub(crate) unsafe fn exclusive(&mut self) {
        player_story_piece("exclusive (0x1e)");
        covered!("nma_3 exclusive");
        let (short, g) = self.club_short();
        let (text, name) = (self.text.as_mut_ptr(), self.name.as_ptr());
        let local = self.local != 0;
        if self.subtype != 0 {
            if local {
                story_lang!(text, 0xa1f6d8, g, g, name, short);
            } else {
                self.club_adjective(0x19);
                story_lang!(text, 0xa1f5d8, 0x64, g, g, self.adjective.as_ptr(), name, short);
            }
        } else if local {
            story_lang!(text, 0xa1f4f0, 0x64, g, g, name, short);
        } else {
            self.club_adjective(0x19);
            story_lang!(text, 0xa1f3e8, 0x64, 0x64, 0x64, g, g, self.adjective.as_ptr(), name, short);
        }
    }

    /// Kind 7: the player is too young?
    pub(crate) unsafe fn too_young(&mut self) {
        player_story_piece("too young (7)");
        covered!("nma_3 too young");
        let (short, g) = self.club_short();
        let (text, name) = (self.text.as_mut_ptr(), self.name.as_ptr());
        let mark = self.mark as i8 as i32;
        if self.subtype == 0 {
            story_lang!(text, 0xa1f1b0, mark, mark, g, g, self.outlet_name.as_ptr(), name, short);
        } else if self.local != 0 {
            story_lang!(text, 0xa1f334, g, g, short, name);
        } else {
            let (nshort, ng) = self.club_nation_short();
            story_lang!(text, 0xa1f268, ng, ng, g, g, nshort, short, name);
        }
    }

    /// Kind 2: the media raises a question about the player.
    pub(crate) unsafe fn question(&mut self) {
        player_story_piece("question (2)");
        covered!("nma_3 question");
        let (short, g) = self.club_short();
        let mark = self.mark as i8 as i32;
        story_lang!(self.text.as_mut_ptr(), 0xa1f0f8, mark, mark, 0x64, g, g, self.outlet_name.as_ptr(), self.name.as_ptr(), short);
    }

    /// Kind 0x20: rumours about the player (the supporters' club, the press).
    pub(crate) unsafe fn rumours(&mut self) {
        player_story_piece("rumours (0x20)");
        covered!("nma_3 rumours");
        let (short, g) = self.club_short();
        let (text, name) = (self.text.as_mut_ptr(), self.name.as_ptr());
        match self.subtype {
            0 => story_lang!(text, 0xa1edf4, g, g, 0x64, short, name),
            1 if self.local != 0 => story_lang!(text, 0xa1efb4, g, g, name, short),
            1 => {
                self.club_adjective(0x1c);
                story_lang!(text, 0xa1eef0, 0x64, 0x64, g, g, self.adjective.as_ptr(), name, short);
            }
            _ => story_lang!(text, 0xa1f058, g, g, name, short),
        }
    }

    /// Kind 3: the player is out of favour (slot 7: a nation).
    pub(crate) unsafe fn out_of_favour(&mut self) {
        player_story_piece("out of favour (3)");
        covered!("nma_3 out of favour");
        let (short, g) = self.club_short();
        let (text, name, outlet) = (self.text.as_mut_ptr(), self.name.as_ptr(), self.outlet_name.as_ptr());
        let mark = self.mark as i8 as i32;
        let local = self.local != 0;
        match self.subtype {
            0 => {
                let (_, nname, natg) = Self::nation_by_index(self.slot7);
                story_lang!(text, 0xa1ecc4, mark, mark, g, g, natg, natg, outlet, name, short, nname);
            }
            1 => story_lang!(text, 0xa1ebd8, mark, mark, g, g, outlet, name, short),
            2 if local => story_lang!(text, 0xa1ead4, g, g, name, short),
            2 => {
                let (nshort, ng) = self.club_nation_short();
                story_lang!(text, 0xa1e9b0, ng, ng, g, g, nshort, name, short);
            }
            3 if local => story_lang!(text, 0xa1e8f0, g, g, name, short),
            3 => {
                self.club_adjective(0x1b);
                story_lang!(text, 0xa1e808, 0x64, 0x64, g, g, self.adjective.as_ptr(), name, short);
            }
            _ => story_lang!(text, 0xa1e72c, mark, mark, g, g, outlet, name, short),
        }
    }

    /// Kind 4: the player is past it?
    pub(crate) unsafe fn past_it(&mut self) {
        player_story_piece("past it (4)");
        covered!("nma_3 past it");
        let (short, g) = self.club_short();
        let (text, name) = (self.text.as_mut_ptr(), self.name.as_ptr());
        let local = self.local != 0;
        match self.subtype {
            0 => story_lang!(text, 0xa1e3a4, 0x64, g, g, name, short),
            1 if local => story_lang!(text, 0xa1e504, name),
            1 => {
                let (nshort, ng) = self.club_nation_short();
                story_lang!(text, 0xa1e448, ng, ng, nshort, name);
            }
            _ if local => story_lang!(text, 0xa1e678, g, g, name, short),
            _ => {
                self.club_adjective(0x1b);
                story_lang!(text, 0xa1e5a4, 0x64, 0x64, g, g, self.adjective.as_ptr(), name, short);
            }
        }
    }


    /// Kind 5: the pressure gets to the player.
    pub(crate) unsafe fn pressure(&mut self) {
        player_story_piece("pressure (5)");
        covered!("nma_3 pressure");
        let (short, g) = self.club_short();
        let (text, name) = (self.text.as_mut_ptr(), self.name.as_ptr());
        let local = self.local != 0;
        if self.subtype == 0 {
            if local {
                story_lang!(text, 0xa1e150, g, g, name, short);
            } else {
                let (nshort, ng) = self.club_nation_short();
                story_lang!(text, 0xa1e084, ng, ng, g, g, nshort, name, short);
            }
        } else if local {
            story_lang!(text, 0xa1e2e0, 0x64, g, g, name, short);
        } else {
            let (nshort, ng) = self.club_nation_short();
            story_lang!(text, 0xa1e1fc, ng, ng, 0x64, g, g, nshort, name, short);
        }
    }

    /// Kind 6: the player's indiscipline costs the club dear.
    pub(crate) unsafe fn indiscipline_costs(&mut self) {
        player_story_piece("indiscipline costs (6)");
        covered!("nma_3 indiscipline costs");
        let (short, g) = self.club_short();
        let (text, name) = (self.text.as_mut_ptr(), self.name.as_ptr());
        if self.local != 0 {
            story_lang!(text, 0xa1dfb4, 0x64, g, g, name, short);
        } else {
            self.club_adjective(0x1e);
            story_lang!(text, 0xa1dec0, 0x64, 0x64, 0x64, g, g, self.adjective.as_ptr(), name, short);
        }
    }

    /// Kind 0x10: the player's poor performances and the club's poor run. In the foreign text the original gives the
    /// club's gender where its name goes (0x72ff06), and closes the game with a club that has one: the name here.
    pub(crate) unsafe fn poor_run(&mut self) {
        player_story_piece("poor run (0x10)");
        covered!("nma_3 poor run");
        let (short, g) = self.club_short();
        let (text, name) = (self.text.as_mut_ptr(), self.name.as_ptr());
        if self.local != 0 {
            story_lang!(text, 0xa1de14, 0x64, g, g, name, short);
        } else {
            self.club_adjective(0x1e);
            fixed!("0x72ff06", "the club of a poor run in a foreign newspaper: its name, not its gender {}", g);
            story_lang!(text, 0xa1dd44, 0x64, 0x64, 0x64, g, g, self.adjective.as_ptr(), name, short);
        }
    }

    /// Kind 0xa without a match and the kinds without a text: the programmers' placeholder (C runtime sprintf).
    pub(crate) unsafe fn placeholder(&mut self) {
        player_story_piece("placeholder (other kinds)");
        covered!("nma_3 placeholder");
        story_crt!(self.text.as_mut_ptr(), 0xa1dcbc, self.name.as_ptr());
    }

    /// Kinds 0 and 0x12: the media criticises the player. Subtypes 0..7 pick the text; above 7, the bits of slot 18
    /// pick it, and without one the subtype becomes player % 8 (written back to the subtype) and is tried again.
    pub(crate) unsafe fn criticism(&mut self) {
        player_story_piece("criticism (0, 0x12)");
        covered!("nma_3 criticism");
        let (short, g) = self.club_short();
        let (text, name, name5, outlet, manager) =
            (self.text.as_mut_ptr(), self.name.as_ptr(), self.name5.as_ptr(), self.outlet_name.as_ptr(), self.third_name.as_ptr());
        let mark = self.mark as i8 as i32;
        let flags = self.slot18 as u32;
        let local = self.local != 0;
        let has = |m: u32| flags & m == m;
        loop {
            match self.subtype as u32 {
                0 if local => story_lang!(text, 0xa1dbe0, g, g, 0x64, short, name),
                0 => {
                    let (nshort, ng) = self.club_nation_short();
                    story_lang!(text, 0xa1db04, ng, ng, g, g, 0x64, nshort, short, name);
                }
                1 => story_lang!(text, 0xa1da44, mark, mark, 0x64, g, g, outlet, name, short),
                2 => story_lang!(text, 0xa1d98c, g, g, 0x64, short, name),
                3 => story_lang!(text, 0xa1d8c8, g, g, 0x64, short, name),
                4 if local => story_lang!(text, 0xa1d838, g, g, 0x64, short, name),
                4 => {
                    self.club_adjective(0x1e);
                    story_lang!(text, 0xa1d78c, 0x64, g, g, 0x64, self.adjective.as_ptr(), short, name);
                }
                5 if local => story_lang!(text, 0xa1d690, g, g, 0x64, 0x64, short, manager, name),
                5 => {
                    let (nshort, ng) = self.club_nation_short();
                    story_lang!(text, 0xa1d578, ng, ng, g, g, 0x64, 0x64, nshort, short, manager, name);
                }
                6 if local => story_lang!(text, 0xa1d470, g, g, 0x64, short, manager, name),
                6 => {
                    let (nshort, ng) = self.club_nation_short();
                    story_lang!(text, 0xa1d34c, ng, ng, g, g, 0x64, nshort, short, manager, name);
                }
                7 if local => story_lang!(text, 0xa1d20c, g, g, 0x64, short, manager, name),
                7 => {
                    self.club_adjective(0x1d);
                    story_lang!(text, 0xa1d0a8, 0x64, 0x64, g, g, 0x64, self.adjective.as_ptr(), short, manager, name);
                }
                _ if has(0x400200) => story_lang!(text, 0xa1cfd4, mark, mark, g, g, 0x64, outlet, name, short),
                _ if has(0x102200) => story_lang!(text, 0xa1ce94, mark, mark, 0x64, g, g, 0x64, outlet, name, short, name5),
                _ if has(0x104200) => story_lang!(text, 0xa1cd30, mark, mark, 0x64, g, g, outlet, name, short, name5),
                _ if has(0x100200) => story_lang!(text, 0xa1cc68, mark, mark, 0x64, g, g, outlet, name, short),
                _ if has(0x480) => story_lang!(text, 0xa1cb84, mark, mark, g, g, outlet, name, short),
                _ if has(0x500) => story_lang!(text, 0xa1c9ec, g, g, mark, mark, short, outlet, name),
                _ if has(0x20820) => story_lang!(text, 0xa1c8e8, 0x64, g, g, mark, mark, name, short, outlet),
                _ if has(0x1020) => story_lang!(text, 0xa1c7b4, 0x64, g, g, mark, mark, 0x64, name, short, outlet, name5),
                _ if has(0x20810) && local => story_lang!(text, 0xa1c6bc, 0x64, g, g, name, short),
                _ if has(0x20810) => {
                    self.club_adjective(0x1d);
                    story_lang!(text, 0xa1c5b0, 0x64, g, g, 0x64, name, short, self.adjective.as_ptr());
                }
                _ if has(0x10001) && local => story_lang!(text, 0xa1c480, g, g, short, name, name5),
                _ if has(0x10001) => {
                    let (nshort, ng) = self.club_nation_short();
                    story_lang!(text, 0xa1c334, g, g, ng, ng, short, name, nshort, name5);
                }
                _ if flags & 1 != 0 && local => story_lang!(text, 0xa1c204, g, g, short, name, name5),
                _ if flags & 1 != 0 => {
                    self.club_adjective(0x1e);
                    story_lang!(text, 0xa1c0b8, g, g, 0x64, short, name, self.adjective.as_ptr(), name5);
                }
                _ if flags as u8 & 0xa == 0xa => story_lang!(text, 0xa1bf7c, g, g, mark, mark, short, name, outlet, name5),
                _ if flags as u8 & 8 == 8 && local => story_lang!(text, 0xa1bed8, g, g, short, name),
                _ if flags as u8 & 8 == 8 => {
                    let (nshort, ng) = self.club_nation_short();
                    story_lang!(text, 0xa1be08, g, g, ng, ng, short, name, nshort);
                }
                _ if flags as u8 & 2 == 2 && local => story_lang!(text, 0xa1bcf8, g, g, 0x64, short, name, name5),
                _ if has(0x4000) => story_lang!(text, 0xa1bc50, g, g, short, name),
                _ if has(0x20000) => story_lang!(text, 0xa1bba0, g, g, short, name),
                _ if has(0x40000) && flags as u8 & 0x30 == 0 => story_lang!(text, 0xa1ba44, g, g, short, name, name5),
                _ => {
                    self.subtype = self.player % 8; // the C remainder (a negative player would loop for ever, as in the original)
                    continue;
                }
            }
            return;
        }
    }


    /// The kind dispatch of the story text (kind = slot 9).
    pub(crate) unsafe fn write_story(&mut self) {
        match self.kind {
            0x23 => self.left_out(),
            0xe => self.ability(),
            0xd => self.complacency(),
            0x11 => self.contribution(),
            0 | 0x12 => self.criticism(),
            0xc => self.commitment(),
            0x13 => self.indiscipline(),
            0xa if self.with_fixture != 0 => self.contribution_after_match(),
            9 => self.purchase(),
            0x22 => self.blast_at_manager(),
            0x21 => self.blames_manager(),
            8 => self.attitude(),
            1 => self.private_life(),
            0x25 => self.transfer_rumour(),
            0x1e => self.exclusive(),
            7 => self.too_young(),
            2 => self.question(),
            0x20 => self.rumours(),
            3 => self.out_of_favour(),
            4 => self.past_it(),
            5 => self.pressure(),
            6 => self.indiscipline_costs(),
            0x10 => self.poor_run(),
            _ => self.placeholder(),
        }
    }

    /// Kinds 0 and 0x12 with a subtype above 7 (picked by the bits of slot 18): the bits of a "bad" story.
    pub(crate) fn bad_flags(&self) -> bool {
        let f = self.slot18 as u32;
        [0x400200, 0x102200, 0x104200, 0x100200, 0x480, 0x500, 0x20820, 0x1020, 0x20810, 0x10001].iter().any(|&m| f & m == m) || f & 1 != 0
    }

    /// Kinds 0 and 0x12 with a subtype above 7, without the bad bits: the bits of a player coping with the pressure.
    pub(crate) fn coping_flags(&self) -> bool {
        let f = self.slot18 as u32;
        f as u8 & 0xa == 0xa || f as u8 & 8 == 8 || (f as u8 & 2 == 2 && self.local != 0)
    }

    /// Kinds 0 and 0x12 with a subtype above 7.
    pub(crate) fn criticism_by_flags(&self) -> bool {
        (self.kind == 0 || self.kind == 0x12) && self.subtype > 7
    }

    /// The parity of the subtype (C remainder by 2).
    pub(crate) fn subtype_even(&self) -> bool {
        self.subtype % 2 == 0
    }

    /// The reply about the player's role in the squad (slot 16: the role, slot 17: the age), by the human manager
    /// (`extra`, with the player's name in form 5).
    pub(crate) unsafe fn human_squad_role(&mut self) {
        let (extra, name5) = (self.extra.as_mut_ptr(), self.name5.as_ptr());
        match self.slot16 {
            1..=3 => story_lang!(extra, 0xa1af60),
            4 if self.slot17 > 0x1a => {
                if self.slot18 as u32 & 0x800000 != 0 {
                    story_lang!(extra, 0xa1b14c);
                } else if self.subtype_even() {
                    story_lang!(extra, 0xa1b074, name5);
                } else {
                    story_lang!(extra, 0xa1b0d0, 0x64, name5);
                }
            }
            4 if self.slot17 > 0x17 => story_lang!(extra, 0xa1b008, name5),
            4 | 5 => story_lang!(extra, 0xa1aefc, name5),
            6 => story_lang!(extra, 0xa1ae98, name5),
            _ => story_lang!(extra, 0xa1b0d0, 0x64, name5),
        }
    }

    /// The same reply by the player's club manager (the third person, slot 23).
    pub(crate) unsafe fn club_manager_squad_role(&mut self) {
        let (extra, name5, manager) = (self.extra.as_mut_ptr(), self.name5.as_ptr(), self.third_name.as_ptr());
        match self.slot16 {
            1 => story_lang!(extra, 0xa19c1c, manager, name5),
            2 | 3 => story_lang!(extra, 0xa19b94, manager, name5),
            4 if self.slot17 > 0x1a => {
                if self.slot18 as u32 & 0x800000 != 0 {
                    story_lang!(extra, 0xa19b10, manager, name5);
                } else if self.subtype_even() {
                    story_lang!(extra, 0xa1996c, manager, name5);
                } else {
                    story_lang!(extra, 0xa19a70, 0x64, manager, name5);
                }
            }
            4 if self.slot17 > 0x17 => story_lang!(extra, 0xa198d8, manager, name5),
            4 | 5 => story_lang!(extra, 0xa1984c, manager, name5),
            6 => story_lang!(extra, 0xa197c4, manager, name5),
            _ => story_lang!(extra, 0xa19a70, 0x64, manager, name5),
        }
    }

    /// The paragraph after the story (`extra`, slot 10 = the reply): when the third person is the human manager on
    /// screen, his reply (1 support, 2 criticise, 3 ignore); otherwise the club manager's (1 support, 2 criticise).
    pub(crate) unsafe fn write_reply(&mut self) {
        let manager = read_usize(G_SCREEN_RECORDS_MANAGER + (read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300));
        let extra = self.extra.as_mut_ptr();
        if read_usize(G_STAFF_TABLE).wrapping_add(self.third_off) == manager {
            player_story_piece("manager reply");
            covered!("nma_3 manager reply");
            match self.reader_case {
                1 => self.human_supports(),
                2 => self.human_criticises(),
                3 => story_lang!(extra, 0xa1ba14), // "You have decided to ignore this news report."
                _ => story_crt!(extra, 0xad9c64),
            }
        } else {
            player_story_piece("club manager reply");
            covered!("nma_3 club manager reply");
            match self.reader_case {
                1 => self.club_manager_supports(),
                2 => self.club_manager_criticises(),
                _ => story_crt!(extra, 0xad9c64),
            }
        }
    }

    /// The human manager criticises the player (reply 2).
    pub(crate) unsafe fn human_criticises(&mut self) {
        let (extra, name5) = (self.extra.as_mut_ptr(), self.name5.as_ptr());
        if self.criticism_by_flags() {
            if !self.bad_flags() && self.coping_flags() {
                story_lang!(extra, 0xa1b958);
            } else {
                story_lang!(extra, 0xa1b9b4, 0x64, name5);
            }
            return;
        }
        match self.kind {
            0x23 => story_lang!(extra, 0xa1b8e4),
            0x11 => story_lang!(extra, 0xa1b86c, 0x64, name5),
            0 => story_lang!(extra, 0xa1b9b4, 0x64, name5),
            0xe => story_lang!(extra, 0xa1b81c),
            0xc | 0xd => story_lang!(extra, 0xa1b18c, 0x64, name5),
            0x13 => story_lang!(extra, 0xa1b79c, name5),
            0xa | 0x21 | 0x22 => story_lang!(extra, 0xa1b6ec, name5),
            8 => story_lang!(extra, 0xa1b674),
            1 => story_lang!(extra, 0xa1b608, name5),
            2 | 9 => story_lang!(extra, 0xa1b1fc, 0x64, name5),
            0x25 => story_lang!(extra, 0xa1b5c8),
            0x1e | 0x20 => story_lang!(extra, 0xa1b268, 0x64, name5),
            3 => story_lang!(extra, 0xa1b56c, 0x64, name5),
            4 => {
                let (short, g) = self.club_short();
                let tpl = if self.in_the_side != 0 { 0xa1b4c0 } else { 0xa1b414 };
                story_lang!(extra, tpl, g, g, name5, short);
            }
            5 | 7 => story_lang!(extra, 0xa1b2dc, name5),
            6 => story_lang!(extra, 0xa1b378, 0x64, name5),
            _ => story_lang!(extra, 0xad9c64),
        }
    }

    /// The human manager supports the player (reply 1).
    pub(crate) unsafe fn human_supports(&mut self) {
        let (extra, name5) = (self.extra.as_mut_ptr(), self.name5.as_ptr());
        if self.criticism_by_flags() {
            if !self.bad_flags() && self.coping_flags() {
                story_lang!(extra, 0xa1afa4);
            } else {
                self.human_squad_role();
            }
            return;
        }
        match self.kind {
            0x23 => story_lang!(extra, 0xa1ae44),
            0x13 if self.byte_3272 as i8 > 3 => story_lang!(extra, 0xa1ad78, name5),
            0x13 => story_lang!(extra, 0xa1acdc, name5),
            0xa => story_lang!(extra, 0xa1ac78, name5),
            0xc | 0xd => story_lang!(extra, 0xa1a6ac),
            0xe => story_lang!(extra, 0xa1ac38),
            0x11 => story_lang!(extra, 0xa1abcc, 0x64, name5),
            0 if self.subtype == 3 => story_lang!(extra, 0xa1ab6c),
            0 => self.human_squad_role(),
            0x21 | 0x22 => story_lang!(extra, 0xa1a714, name5),
            8 => story_lang!(extra, 0xa1ab14),
            1 => story_lang!(extra, 0xa1aabc, name5),
            2 | 9 => story_lang!(extra, 0xa1a77c, name5),
            0x25 => {
                let mg = self.mask_gender as i8 as i32;
                story_lang!(extra, 0xa1aa18, mg, 0x64, self.mask_text.as_ptr(), name5);
            }
            0x1e | 0x20 => story_lang!(extra, 0xa1a7e0),
            3 => story_lang!(extra, 0xa1a9b8, name5),
            4 => {
                let (short, g) = self.club_short();
                story_lang!(extra, 0xa1a920, g, g, name5, short);
            }
            5 | 7 => story_lang!(extra, 0xa1a81c, name5),
            6 => story_lang!(extra, 0xa1a8a0, 0x64, name5),
            _ => story_lang!(extra, 0xad9c64),
        }
    }

    /// The club manager criticises the player (reply 2).
    pub(crate) unsafe fn club_manager_criticises(&mut self) {
        let (extra, name, name5, manager, manager5) =
            (self.extra.as_mut_ptr(), self.name.as_ptr(), self.name5.as_ptr(), self.third_name.as_ptr(), self.third_name5.as_ptr());
        if self.criticism_by_flags() {
            if !self.bad_flags() && self.coping_flags() {
                story_lang!(extra, 0xa1a5ec, manager);
            } else {
                story_lang!(extra, 0xa1a65c, manager);
            }
            return;
        }
        let (short, g) = self.club_short();
        match self.kind {
            0xe => story_lang!(extra, 0xa1a580, manager),
            0x11 => story_lang!(extra, 0xa1a4e8, 0x64, manager, name5),
            0 | 2 | 9 => story_lang!(extra, 0xa1a65c, manager),
            0xc | 0xd => story_lang!(extra, 0xa19ca0, 0x64, manager, name5),
            8 => story_lang!(extra, 0xa1a440, manager, name),
            0x13 if self.byte_3271 != 0 => story_lang!(extra, 0xa1a3a8, manager5, name5),
            0x13 => story_lang!(extra, 0xa1a310, manager5, name5),
            0x21 | 0xa | 0x22 => story_lang!(extra, 0xa19d2c, manager5, name5),
            1 => story_lang!(extra, 0xa1a254, g, g, short, manager, name5),
            0x25 => {
                fixed!("0x72d270", "the manager on a rival for the player's place: the text's second name");
                story_lang!(extra, 0xa1a164, manager, name5);
            }
            0x1e | 0x20 => story_lang!(extra, 0xa19e14, manager),
            3 => story_lang!(extra, 0xa1a0dc, manager, name5),
            4 => story_lang!(extra, 0xa1a014, g, g, manager, name5, short),
            6 => story_lang!(extra, 0xa19f64, 0x64, manager, name5),
            5 | 7 => story_lang!(extra, 0xa19e80, g, g, short, manager, name5),
            _ => story_crt!(extra, 0xad9c64),
        }
    }

    /// The club manager supports the player (reply 1).
    pub(crate) unsafe fn club_manager_supports(&mut self) {
        let (extra, name5, manager, manager5) =
            (self.extra.as_mut_ptr(), self.name5.as_ptr(), self.third_name.as_ptr(), self.third_name5.as_ptr());
        if self.criticism_by_flags() {
            if !self.bad_flags() && self.coping_flags() {
                story_lang!(extra, 0xa199ec, manager);
            } else {
                self.club_manager_squad_role();
            }
            return;
        }
        let (short, g) = self.club_short();
        match self.kind {
            0xe => story_lang!(extra, 0xa1975c, manager),
            0x11 => story_lang!(extra, 0xa196d0, 0x64, manager, name5),
            0 if self.subtype == 3 => story_lang!(extra, 0xa19644, manager),
            0 => self.club_manager_squad_role(),
            0xc | 0xd => story_lang!(extra, 0xa18e44, manager, name5),
            8 => story_lang!(extra, 0xa195e0, manager),
            1 => story_lang!(extra, 0xa19560, manager, name5),
            0x13 => {
                fixed!("0x72d270", "the manager on the player's position: the text's second name");
                story_lang!(extra, if self.byte_3272 as i8 > 3 { 0xa1947c } else { 0xa193c8 }, manager5, name5);
            }
            0x21 | 0xa | 0x22 => story_lang!(extra, 0xa18eec, manager5, name5),
            2 | 9 => story_lang!(extra, 0xa18f70, manager, name5),
            0x25 => {
                let mg = self.mask_gender as i8 as i32;
                story_lang!(extra, 0xa19324, mg, 0x64, manager, self.mask_text.as_ptr());
            }
            0x1e | 0x20 => story_lang!(extra, 0xa18ffc, manager),
            3 => story_lang!(extra, 0xa192a0, manager, name5),
            4 => story_lang!(extra, 0xa191e4, g, g, manager, name5, short),
            5 | 7 => story_lang!(extra, 0xa19060, g, g, short, manager, name5),
            6 => story_lang!(extra, 0xa19128, 0x64, manager, name5),
            _ => story_crt!(extra, 0xad9c64),
        }
    }

    /// The links of a person when his record matches the names (`exe::database_staff_matches_names`): one per text
    /// given, type 0x7d7, the person's record.
    pub(crate) unsafe fn link_person(out: usize, index: i32, names: [i32; 3], texts: &[usize]) {
        let rec = read_usize(G_STAFF_TABLE).wrapping_add((index as usize).wrapping_mul(staff::SIZE));
        if exe::database_staff_matches_names(rec, names[0] as u32, names[1] as u32, names[2] as u32, 0usize) != 0 {
            for &t in texts {
                exe::text_add_link(out, t as *const u8, 0x7d7, rec);
            }
        }
    }

    /// The body's text ("%s\n\n%s": the story and the reply) and its links: the persons, the club's nation (name,
    /// short name and the adjectives of forms 0x16..0x1f, to the national team), the club, and after a match the score
    /// (to the fixture, when `Match_Stats::fixture_entry_matches` finds it) and the other club.
    pub(crate) unsafe fn finish(&mut self, out: usize) {
        player_story_piece("links");
        covered!("nma_3 links");
        story_crt!(self.long_extra.as_mut_ptr(), 0x991948, self.text.as_ptr(), self.extra.as_ptr());
        exe::text_set_string(out, self.long_extra.as_ptr());
        if self.second > -1 {
            Self::link_person(out, self.second, self.second_names, &[self.second_name.as_ptr() as usize]);
        }
        if self.player != -1 {
            Self::link_person(out, self.player, self.names, &[self.name.as_ptr() as usize, self.name5.as_ptr() as usize]);
        }
        if self.fourth != -1 {
            Self::link_person(out, self.fourth, self.fourth_names, &[self.fourth_name.as_ptr() as usize]);
        }
        if self.third != -1 {
            Self::link_person(out, self.third, self.third_names, &[self.third_name5.as_ptr() as usize, self.third_name.as_ptr() as usize]);
        }
        if self.club != -1 {
            let team = |st: &PlayerStory| exe::database_get_national_team(st.club_nation());
            let t = team(self);
            exe::text_add_link(out, (self.club_nation() + 4) as *const u8, 0x7d5, t);
            let t = team(self);
            exe::text_add_link(out, (self.club_nation() + nation::SHORT_NAME) as *const u8, 0x7d5, t);
            for form in 0x16..=0x1f {
                self.club_adjective(form);
                let t = team(self);
                exe::text_add_link(out, self.adjective.as_ptr(), 0x7d5, t);
            }
            let c = self.club_rec();
            exe::text_add_link(out, (c + club::SHORT_NAME) as *const u8, 0x7d5, c);
            exe::text_add_link(out, (c + club::NAME) as *const u8, 0x7d5, c);
        }
        if self.with_fixture == 0 {
            return;
        }
        let d = |k: usize| u32::from_le_bytes([self.fixture[k], self.fixture[k + 1], self.fixture[k + 2], self.fixture[k + 3]]);
        let matches: unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> u32 = core::mem::transmute(PLAYER_STORY_FIXTURE_ENTRY_MATCHES);
        if matches(read_usize(G_MATCH_STATS), d(0x1b), d(0x11), d(0x15), d(0), d(2)) != 0 {
            exe::text_add_link(out, self.score.as_ptr(), 0x7d3, d(0x1b) as usize);
        }
        let c2 = self.other_club();
        exe::text_add_link(out, (c2 + club::NAME) as *const u8, 0x7d5, c2);
    }
}

/// The news slots and the frame of `write_player_praise_news_text`. The slots after 17 are read from a moving index
/// (0x12, or after the match record when slot 17 is set); the names below are those of the use, [inference] where only
/// the use says so.
pub(crate) struct Praise {
    /// the frame's buffers (`praise_frame`), on the caller's stack
    pub(crate) base: usize,
    /// slot 0: the player (staff index); 1-3 his name ids
    pub(crate) player: i32,
    pub(crate) names: [u32; 3],
    /// slot 4: the player's club (club index); `club` is its record (club table + index × `club::SIZE`, unchecked)
    pub(crate) club_index: i32,
    pub(crate) club: usize,
    /// slot 5: the story kind (0x29..0x34)
    pub(crate) kind: i32,
    /// slot 7: a nation linked at the end (index)
    pub(crate) nation_a: i32,
    /// slot 8: the variant (picks the paragraph)
    pub(crate) variant: i32,
    /// slot 9: the manager who replies (staff index); 10-12 his name ids
    pub(crate) manager: i32,
    pub(crate) manager_names: [u32; 3],
    /// slot 13: the reply (1, 2, 3 no reply)
    pub(crate) response: i32,
    /// slot 14: the player's strength flags; slot 15: his position flags
    pub(crate) strengths: u32,
    pub(crate) position: u32,
    /// slot 16: a competition linked at the end (club comp index)
    pub(crate) comp: i32,
    /// slot 17: the story carries a match record (read by `read_match_record_from_news`)
    pub(crate) has_match: u32,
    /// the moving slots: a rival club, four values, the great player and his name ids, two nations, a value, the great
    /// player's job and club, the outlet type and pundit, the player's age [inference] and a flag
    pub(crate) rival_club: i32,
    pub(crate) m1: i32,
    pub(crate) m2: i32,
    pub(crate) m3: i32,
    pub(crate) m4: i32,
    pub(crate) legend: i32,
    pub(crate) legend_names: [u32; 3],
    pub(crate) nation_b: i32,
    pub(crate) nation_c: i32,
    pub(crate) m11: i32,
    pub(crate) legend_job: i32,
    pub(crate) legend_club: i32,
    pub(crate) outlet_type: i32,
    pub(crate) pundit: i32,
    pub(crate) age: i32,
    pub(crate) m17: i32,
    /// the human manager's (screen manager's) club or nation is the player's club's nation: "national" press, else
    /// "{nationality} national" press
    pub(crate) home: bool,
    /// the gender byte of the position text (the dword at frame +0x10 is what the original passes on)
    pub(crate) pos_gender: u32,
    /// the outlet's gender byte, the great player's job gender byte
    pub(crate) outlet_gender: u8,
    pub(crate) job_gender: u8,
    /// the match record read from the news (the original's frame +0x6c)
    pub(crate) record: [u8; 0x20],
    /// the name of the piece that wrote the text (for the comparer)
    pub(crate) piece: &'static str,
}

impl Praise {
    pub(crate) unsafe fn format() -> PraiseFormat {
        core::mem::transmute(FN_LANGLIB_SPRINTF)
    }
    pub(crate) fn at(&self, off: usize) -> usize {
        self.base + off
    }
    /// the club's short-name gender byte (signed) and short name
    pub(crate) unsafe fn cg(&self) -> i32 {
        read_i8(self.club + club::SHORT_GENDER_NAME) as i32
    }
    pub(crate) fn cname(&self) -> usize {
        self.club + club::SHORT_NAME
    }
    /// the club's long-name gender byte and long name
    pub(crate) unsafe fn lg(&self) -> i32 {
        read_i8(self.club + club::GENDER_NAME) as i32
    }
    pub(crate) fn lname(&self) -> usize {
        self.club + club::NAME
    }
    pub(crate) unsafe fn nation(&self) -> usize {
        read_usize(self.club + club::NATION)
    }
    /// the position text's gender byte, signed
    pub(crate) fn pg(&self) -> i32 {
        self.pos_gender as u8 as i8 as i32
    }
    /// `write_player_description(player, position, strengths, POSITION, 0xc8, gender, 1)` (0x5465a0, cdecl; the
    /// original pushes a 7th argument, 1, that the callee does not read): the description over the position text,
    /// returning its gender byte (signed)
    pub(crate) unsafe fn describe(&mut self) -> i32 {
        let f: unsafe extern "C" fn(i32, u32, u32, usize, i32, u32, u32) -> u8 = core::mem::transmute(FN_WRITE_PLAYER_DESCRIPTION);
        let out = self.at(praise_frame::POSITION);
        f(self.player, self.position, self.strengths, out, 0xc8, self.pos_gender, 1) as i8 as i32
    }
    /// the description, keeping its gender byte as the position gender (the original stores al at frame +0x10)
    pub(crate) unsafe fn describe_keep(&mut self) {
        let g = self.describe();
        self.pos_gender = (self.pos_gender & 0xffff_ff00) | (g as u8 as u32);
    }
    /// the nationality adjective of the club's nation in `form` into ADJECTIVE (0x78)
    pub(crate) unsafe fn adjective(&mut self, form: u32) {
        let out = self.at(praise_frame::ADJECTIVE);
        exe::nation_get_nationality_adjective(self.nation(), out, 0x78, form);
    }
    /// `database_get_job_name(job, 0, 0, &gender)` of the great player's job (0x53ad00, cdecl)
    pub(crate) unsafe fn legend_job_name(&mut self) -> usize {
        let f: unsafe extern "C" fn(i32, u32, u32, *mut u8) -> usize = core::mem::transmute(FN_DATABASE_GET_JOB_NAME);
        // 0x53ad00 writes the gender only when the game language is 4 (0x53b33f, 0x53b36f); otherwise the original
        // formats with an uninitialised stack byte and the "{}" after the job may stay in the text (DEFEITOS_DO_ORIGINAL)
        if exe::langlib_get_language() != 4 {
            PRAISE_JOB_GENDER_UNSET.store(true, Relaxed);
        }
        f(self.legend_job, 0, 0, &mut self.job_gender)
    }
    pub(crate) fn jg(&self) -> i32 {
        self.job_gender as i8 as i32
    }
    /// the great player's club record and its short-name gender byte
    pub(crate) unsafe fn legend_club_rec(&self) -> usize {
        read_usize(G_CLUB_TABLE).wrapping_add((self.legend_club as usize).wrapping_mul(club::SIZE))
    }
    /// the great player's nation (staff `NATION` of his record)
    pub(crate) unsafe fn legend_nation(&self) -> usize {
        read_usize(read_usize(G_STAFF_TABLE).wrapping_add((self.legend as usize).wrapping_mul(staff::SIZE)) + staff::NATION)
    }
    /// the first paragraph (or the headline) and the reply
    pub(crate) fn head(&self) -> usize {
        self.at(praise_frame::HEAD)
    }
    pub(crate) fn reply(&self) -> usize {
        self.at(praise_frame::REPLY)
    }
    pub(crate) fn pos(&self) -> usize {
        self.at(praise_frame::POSITION)
    }
    pub(crate) fn full(&self) -> usize {
        self.at(praise_frame::PLAYER_FULL)
    }
    pub(crate) fn short(&self) -> usize {
        self.at(praise_frame::PLAYER_SHORT)
    }
    pub(crate) fn adj(&self) -> usize {
        self.at(praise_frame::ADJECTIVE)
    }
    pub(crate) fn lname_buf(&self) -> usize {
        self.at(praise_frame::LEGEND)
    }
}

/// The text buffer the body is joined in (`g_text_buffer`).
pub(crate) const PRAISE_TEXT_BUFFER: usize = 0xde1f64;

/// The piece of the last text written (for the comparer's message).
pub(crate) static mut PRAISE_LAST_PIECE: &str = "";

/// The match of kind 0x34: the record's club (+0x15), its long-name gender and name, the stage gender (frame +0xe),
/// the score text (frame +0x4c) and the stage label (EXTRA).
pub(crate) struct PraiseMatch {
    pub(crate) rg: i32,
    pub(crate) rname: usize,
    pub(crate) sg: i32,
    pub(crate) score: usize,
    pub(crate) stage: usize,
}

/// The rival club (slot "rival club") of kind 0x34: its short-name gender and name, its nation's gender and name.
pub(crate) struct PraiseRival {
    pub(crate) rgs: i32,
    pub(crate) name: usize,
    pub(crate) rng: i32,
    pub(crate) nation_name: usize,
}

/// The piece of `write_transfer_rumour_news_text` that ran last, for the comparer's message: the low byte is the lead
/// (0 the headline, 1 the lead of kind 0, 2 of kind 1, 3 of kind 36, 4 the others), the next byte the clubs paragraph
/// (the number of clubs, 2 to 5) and the third the agent line (1 the human manager is the agent, 2 the others).
pub(crate) static TRANSFER_RUMOUR_PIECE: AtomicU32 = AtomicU32::new(0);

/// The text buffer the media texts are formatted into before they go into the Text object.
pub(crate) const RUMOUR_TEXT: usize = 0xde1f64;

/// The values the transfer rumour text reads from its news item, by the original's frame: `f` holds the words from
/// +0x00 to +0xb0 of the frame (index = offset / 4), where the club list (+0x28, one club per slot from 0x10) runs over
/// the slots kept after it when it has more than five clubs.
pub(crate) struct Rumour {
    pub(crate) f: [u32; 0x2c],
    pub(crate) club: i32,      // slot 4: the bidding club (-1 none)
    pub(crate) lead: i32,      // slot 5: the kind of lead sentence (0, 1, 36 or other)
    pub(crate) position: u32,  // slot 9: the player's position flags
    pub(crate) flag14: u8,     // slot 14: a flag of the agent line
    pub(crate) count: i32,     // slot 15: the number of clubs in the list (0 when the list reached slot 0x32)
    pub(crate) nation: usize,  // the nation chosen for the links and the nationality adjective (0 none)
    pub(crate) local: bool,    // the human manager is of that nation (or there is no nation)
    pub(crate) desc_gender: i32,
}

impl Rumour {
    pub(crate) fn player(&self) -> i32 { self.f[0x50 / 4] as i32 }      // slot 0: the player's id
    pub(crate) fn player_names(&self) -> (u32, u32, u32) { (self.f[0x4c / 4], self.f[0x44 / 4], self.f[0x40 / 4]) } // slots 1-3
    pub(crate) fn fee(&self) -> u32 { self.f[0x5c / 4] }                // slot 6
    pub(crate) fn agent_kind(&self) -> i32 { self.f[0x64 / 4] as i32 }  // slot 7
    pub(crate) fn qualities(&self) -> u32 { self.f[0x48 / 4] }          // slot 8: the player's strength flags
    pub(crate) fn agent(&self) -> i32 { self.f[0x3c / 4] as i32 }       // slot 10: the agent's id (-1 none)
    pub(crate) fn agent_names(&self) -> (u32, u32, u32) { (self.f[0x60 / 4], self.f[0x58 / 4], self.f[0x54 / 4]) } // slots 11-13
    pub(crate) fn listed(&self, i: usize) -> i32 { self.f[0x28 / 4 + i] as i32 }
}

/// The random draw of slot 1 of the team story by kind (byte table 0x74bb38, kinds 0x3c to 0x63, jumps 0x74bb20): 0
/// draw(3), 1 draw(4), 2 draw(2) + 1 for a club above reputation 5250 or draw(3), 3 draw(3) and 4 draw(2) (a non-zero
/// draw drops the person), 5 the others (the kind becomes 0x63, a draw(2) that drops the person when non-zero, slot 0).
pub(crate) const TEAM_STORY_DRAW_CASE: [u8; 0x28] = [0, 1, 2, 3, 4, 4, 3, 3, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 0, 0, 0, 5, 5, 5, 5, 5, 5, 5, 3, 0, 3, 3, 1, 3, 3, 3, 3, 3];

/// The kinds of team story the manager answers (byte table 0x74bb68, kinds 0x3e to 0x5e; jumps 0x74bb60 and
/// 0x74bba4): 0 for 0x3e, 0x50, 0x51 and 0x5e (no answer), 1 for the others (and every kind outside the table).
pub(crate) const TEAM_STORY_ANSWERED: [u8; 0x21] = [0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0];

/// The club jobs the team story shows in its person slot (byte table 0x74bb94, jobs 1 to 15): all but 7, 9, 10, 11
/// and 14 (shown as −1).
pub(crate) const TEAM_STORY_JOB_HIDDEN: [u8; 0xf] = [0, 0, 0, 0, 0, 0, 1, 0, 1, 1, 1, 0, 0, 1, 0];

/// The comparer's rehearsal of `post_team_media_story`: the copy runs without delivering the news item, without
/// logging the story and without the manager's answer, and keeps what it would do.
pub(crate) static TEAM_STORY_DRY_RUN: AtomicBool = AtomicBool::new(false);

pub(crate) static TEAM_STORY_DELIVERIES: AtomicU8 = AtomicU8::new(0);

pub(crate) static TEAM_STORY_LOGGED: AtomicBool = AtomicBool::new(false);

pub(crate) static TEAM_STORY_LOG_PERSON: AtomicUsize = AtomicUsize::new(0);

pub(crate) static TEAM_STORY_LOG_KIND: AtomicU32 = AtomicU32::new(0);

pub(crate) static TEAM_STORY_LOG_REPLY: AtomicU32 = AtomicU32::new(0);

pub(crate) static mut TEAM_STORY_BUILT: [u8; 0xe0] = [0; 0xe0];

/// The team story (0xbdf) the original hands to its first send while `compare_post_team_media_story` runs it, taken
/// before the texts are written and before any inbox copy (`news_texts_posting`, first step of every send comparer).
pub(crate) static mut TEAM_STORY_SENT: [u8; 0xe0] = [0; 0xe0];
pub(crate) static TEAM_STORY_CAPTURE: AtomicBool = AtomicBool::new(false);
pub(crate) static TEAM_STORY_SENT_SEEN: AtomicBool = AtomicBool::new(false);

/// Keeps the first 0xbdf item sent while the capture is on (see `TEAM_STORY_SENT`).
pub(crate) unsafe fn team_story_capture_sent(news: usize) {
    if news != 0 && TEAM_STORY_CAPTURE.load(Relaxed) && read_u32(news) == 0xbdf && !TEAM_STORY_SENT_SEEN.swap(true, Relaxed) {
        core::ptr::copy_nonoverlapping(news as *const u8, core::ptr::addr_of_mut!(TEAM_STORY_SENT) as *mut u8, 0xdf);
    }
}

/// Which of the player's complaint tests (0x741f20, the byte table of the jump at 0x741d00) a story kind 0..0x23 uses
/// when the manager answers 2: 0 the general test, 1 the strict test, 2 none.
pub(crate) const PLAYER_STORY_COMPLAINT_CASE: [u8; 0x24] = [
    0, 0, 0, 1, 1, 0, 0, 2, 2, 0, 2, 0, 1, 0, 0, 0, 1, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1,
];

/// The exe functions the player media story calls that `exe_fns.rs` does not name yet (Rust ports, called through the
/// game's address so their own detours and comparers stay in the path).
pub(crate) const PLAYER_STORY_POSITION_MASK_GET_TEXT: usize = 0x5482f0; // position_mask_get_text, cdecl

pub(crate) const PLAYER_STORY_WRITE_POSITION_NAME: usize = 0x5461b0; // write_position_name, cdecl

pub(crate) const PLAYER_STORY_WRITE_PLAYER_DESCRIPTION: usize = 0x5465a0; // write_player_description, cdecl

pub(crate) const PLAYER_STORY_GET_PUNDIT_NAME: usize = 0x7dad20; // PunditList::get_pundit_name, thiscall, ret 0x10

pub(crate) const PLAYER_STORY_FIXTURE_ENTRY_MATCHES: usize = 0x729500; // Match_Stats::fixture_entry_matches, thiscall, ret 0x14

/// `record_utils` 0x7e4fa0 (cdecl): reads a fixture record (0x1f bytes: date, competition, teams, score, clubs) from the
/// news item's slots, starting at `*counter` and moving it on.
pub(crate) const PLAYER_STORY_READ_FIXTURE: usize = 0x7e4fa0;

pub(crate) type PraiseFormat = unsafe extern "C" fn(usize, usize, ...) -> i32;

/// strcat: appends `src` to the string at `dst`.
pub(crate) unsafe fn story_strcat(dst: usize, src: usize) {
    let mut d = dst;
    while read_u8(d) != 0 {
        d += 1;
    }
    let mut s = src;
    loop {
        let c = read_u8(s);
        write_u8(d, c);
        if c == 0 {
            break;
        }
        d += 1;
        s += 1;
    }
}

/// `Media::write_team_media_story_news_text(news, body, out)`: writes the headline or the body of a media story about
/// a club or national team (news 0xbdf, posted by `post_team_media_story`) into `out`, with the links.
///
/// The slots and the point of view (`team_text_read`, `team_text_names`), the outlet or pundit (`team_text_outlet`).
/// Body: the first paragraph by kind (one piece each, `team_text_body`), then the reply paragraph: "You have ..." when
/// the story's manager is the human on screen (`team_text_reply_yours`), otherwise "Manager ..." for the computer's
/// reply (`team_text_reply_manager`); the two are joined as "%s\n\n%s" in a frame buffer and set on `out`
/// (`exe::text_set_string`), then the links (`team_text_links`). Headline: `team_text_headline`.
///
/// Defects of the original: kinds 0x50, 0x51 and 0x3d without a match clear the shared buffer 0xde1f64 and leave the
/// story text unwritten, so the body joins whatever the stack held with the reply (the copy uses an empty text and the
/// comparer accepts any prefix there); several pieces fetch the nationality adjective and then do not use it (kept);
/// a person's job name is kept in frame slots that hold the pundit or the extra word (no effect after the outlet).
/// Original: `Media::write_team_media_story_news_text` (0x74bbd0, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_team_media_story_news_text(_this: usize, news: usize, body: u32, out: usize) {
    TEAM_TEXT_UNSET.store(false, Relaxed);
    PRAISE_JOB_GENDER_UNSET.store(false, Relaxed);
    let mut s = Box::new(team_text_read(news));
    team_text_names(&mut s);
    team_text_outlet(&mut s);
    if body == 0 {
        team_text_headline(&mut s, out);
        return;
    }
    covered!("sx01_1 team text body");
    team_text_body(&mut s);
    if s.on_screen {
        team_text_reply_yours(&mut s);
    } else {
        team_text_reply_manager(&mut s);
    }
    let mut joined = vec![0u8; 0x1600];
    story_crt!(joined.as_mut_ptr(), 0x991948, s.text.as_ptr(), s.second.as_ptr()); // "%s\n\n%s"
    exe::text_set_string(out, joined.as_ptr());
    team_text_links(&mut s, out);
}

/// Comparer for `write_team_media_story_news_text`: the original writes into `out`, the copy into a local Text side by
/// side (the generator's state, the copy's draws not counted); the strings, the links (text, type, data) and the
/// generator must match. When the copy hit the original's unwritten story text (kinds 0x50, 0x51, 0x3d without a
/// match), the original's string only has to end with the copy's ("\n\n" and the reply). The message names the piece.
pub(crate) unsafe extern "thiscall" fn compare_write_team_media_story_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_TEAM_MEDIA_STORY_NEWS_TEXT);
    let before = text_contents(out).1.len();
    let mut local = [0usize; 2];
    let lp = local.as_mut_ptr() as usize;
    let (_, _, same_rng, _, _) = crate::comparison::side_by_side(&crate::rng::STATE_REGIONS, || o(this, news, body, out),
        || crate::rng::without_counting(|| write_team_media_story_news_text(this, news, body, lp)));
    let (mut mo, mr) = (text_contents(out), text_contents(lp));
    exe::drop_text(local.as_mut_ptr());
    mo.1.drain(..before.min(mo.1.len()));
    let unset = TEAM_TEXT_UNSET.load(Relaxed);
    let text_same = mo.0 == mr.0 || (unset && mo.0.ends_with(&mr.0))
        || (PRAISE_JOB_GENDER_UNSET.load(Relaxed) && same_but_job_gender(&mo.0, &mr.0));
    let piece = TEAM_TEXT_PIECE.lock().map(|p| *p).unwrap_or("");
    let show = |t: &(Vec<u8>, Vec<(Vec<u8>, u32, u32)>)| {
        format!("{:?} {:x?}", String::from_utf8_lossy(&t.0), t.1.iter().map(|l| (String::from_utf8_lossy(&l.0).into_owned(), l.1, l.2)).collect::<Vec<_>>())
    };
    SCOREBOARD.record(same_rng && text_same && same_links_but_match_text(&mo.1, &mr.1), || format!(
        "write_team_media_story_news_text(kind {}, body {}, piece {}, unset {}) original {} rust {}",
        exe::newsitem_get_slot(news, 9) as i32, body, piece, unset, show(&mo), show(&mr)));
}

/// Applies the effects of a media story's outcome to the club and the squad.
///
/// First the staff's confidence in the manager (`board_record::STAFF_CONFIDENCE` of the club's row in
/// MANAGER_MANAGER) moves by `confidence_change`, kept between 1 and 10000, and the chairman's weight is
/// (`.ambition()` − 10) × 0.05 + 1 (0.25 without a chairman). With a player: no contract at the club ends it; otherwise
/// his form (`exe::media_rate_player_form_for_story`) and the manager's expectation (`story_effects_expectation`); with
/// flag 0x400 the supporters' and board's confidence (`story_effects_confidence`); and when the caller passed neither
/// 0x80 nor 0x100 the routine marks the reaction as its own and treats the story as criticism (0x80) when the form beats
/// the expectation by more than 1.
///
/// Then each of the 50 squad members with a player sheet, an id below the staff count and a contract at the club, when
/// draw(contract `.happiness()` + 150) is not below draw(100): his morale by the flags
/// (`story_effects_member_morale`); with a player, flag 0x80 gives `story_effects_player_criticised` (the member is the
/// player) or `story_effects_team_mate_criticised`, and flag 0x100 `story_effects_player_backed` or
/// `story_effects_team_mate_backed`.
///
/// Without a player the expectation read by flag 0x20 is the bits of the response argument as a float (the original's
/// slot is never written). Defects of the original: the injured count of a backed kind-0x13 story asks the player's
/// own status once per filled slot; the thanks of a backed player test the story kind 0x13 against 0xa, never true.
/// Original: `Media::apply_story_effect_flags` (0x736c00, media.cpp, thiscall, ret 0x1c).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn apply_story_effect_flags(this: usize, club: usize, kind: u32, flags: u32, weight: f32, response: u32, confidence_change: u32, player: usize) {
    covered!("sx01c_1 story effects");
    let club = Club(club);
    if !club.is_null() {
        let row = manager_manager_row(club);
        write_i16(row + board_record::STAFF_CONFIDENCE, story_staff_confidence_after(club, confidence_change as i16));
    }
    let chairman = club.chairman();
    let chairman_weight = if chairman.is_null() {
        0.25
    } else {
        (chairman.ambition() as i32 - 10) as f64 * read_f64(rdata::F64_0_05) + read_f64(rdata::F64_1)
    };
    let mut s = StoryEffects {
        this,
        club,
        kind,
        flags,
        weight,
        player: Staff(player),
        contract: Contract(0),
        story13: if kind as u16 == 0x13 { 0x13 } else { 0 },
        may_apologise: true,
        chosen: false,
        form: 0.0,
        expected: f32::from_bits(response),
    };
    if !s.player.is_null() {
        s.contract = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), s.player, club));
        if s.contract.is_null() {
            return;
        }
        story_effects_expectation(&mut s, response);
        if s.flags & 0x400 != 0 {
            story_effects_confidence(&s, chairman_weight, response);
        }
        if s.flags & 0x80 == 0 && s.flags & 0x100 == 0 {
            s.chosen = true;
            if s.above(read_f64(rdata::F64_1)) {
                covered!("sx01c_1 story effects chosen criticism");
                s.flags |= 0x80;
            }
        }
    }
    for k in 0..50 {
        let m = Staff(club.squad(k));
        if m.is_null() || m.player().is_null() || read_i32(m.addr()) >= read_i32(G_STAFF_COUNT) {
            continue;
        }
        let mc = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), m, club));
        if mc.is_null() || exe::utils_random(mc.happiness() as i32 + 150) < exe::utils_random(100) {
            continue;
        }
        story_effects_member_morale(&s, m, mc);
        if s.player.is_null() {
            continue;
        }
        if s.flags & 0x80 != 0 {
            if m == s.player {
                story_effects_player_criticised(&s, mc);
            } else {
                story_effects_team_mate_criticised(&s, m);
            }
        } else if s.flags & 0x100 != 0 {
            if m == s.player {
                story_effects_player_backed(&s, mc);
            } else {
                story_effects_team_mate_backed(&s, m);
            }
        }
    }
}

/// Comparer for `apply_story_effect_flags`: the routine draws, posts news and changes confidences, relations and
/// morale, so it cannot run twice; only the original runs and the staff's confidence it leaves is checked against the
/// copy's first piece (`story_staff_confidence_after`). The rest is proven by the career and the mutations.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_apply_story_effect_flags(this: usize, club: usize, kind: u32, flags: u32, weight: f32, response: u32, confidence_change: u32, player: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, f32, u32, u32, usize)>(IDX_APPLY_STORY_EFFECT_FLAGS);
    if club == 0 {
        return o(this, club, kind, flags, weight, response, confidence_change, player);
    }
    let before = read_i16(manager_manager_row(Club(club)) + board_record::STAFF_CONFIDENCE);
    let expected = story_staff_confidence_after(Club(club), confidence_change as i16);
    o(this, club, kind, flags, weight, response, confidence_change, player);
    let after = read_i16(manager_manager_row(Club(club)) + board_record::STAFF_CONFIDENCE);
    SCOREBOARD.record(after == expected, || format!(
        "apply_story_effect_flags(club {:x}, kind {:#x}, flags {:#x}, change {}) staff confidence {} -> {} x original {}",
        club, kind, flags, confidence_change as i16, before, expected, after));
}

/// Queues the press story about a player sent off (news item 0xbe6).
///
/// Nothing unless the player has a nation (`.nation()`), a club (`.club_job()`) whose `.manager()` is set and a
/// player sheet (`.player()`), and the other player has a club with a manager and a sheet. The local news item 0xbe6:
/// 0..3 the player and his names, 4..7 the other player, 8 draw(2), 9 the player's club id, 10 the other's club id,
/// 11 the player's stat 0xb (red cards, by the community map) (`exe::playerstats_get_stat`(sheet, 0xb, 2, 6.5), `ftol`), 12..15 the player's club
/// manager, 16..19 the other club's manager, 20 the AI manager's response (`exe::media_pick_ai_manager_response`(manager,
/// player, 0x82)) when the player's club is not human (`media_is_human_club`(club, 0, 1)), otherwise 0, then the match
/// record (`exe::fill_match_record_from_fixture` with the player's club, `exe::write_match_record_to_news`). A player
/// with a `.world_reputation()` above 4750 goes to every manager of his nation (`exe::news_send_to_nation_managers`),
/// any other to his club's manager (`exe::news_send_to_club_manager`).
/// Original: `Media::queue_player_sent_off_story` (0x759610, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn queue_player_sent_off_story(this: usize, player: usize, other: usize, fixture: usize) {
    let (player, other) = (Staff(player), Staff(other));
    let has_club_and_sheet = |p: Staff| !p.club_job().is_null() && !p.club_job().manager().is_null() && !p.player().is_null();
    if player.is_null() || player.nation().is_null() || !has_club_and_sheet(player) || other.is_null() || !has_club_and_sheet(other) {
        return;
    }
    covered!("sx01c_2 sent off story");
    let (club, other_club) = (player.club_job(), other.club_job());
    let (build, write) = news_item_fns();
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    build(n, 0xbe6, 0);
    set_person_name_slots(write, n, 0, player.addr());
    set_person_name_slots(write, n, 4, other.addr());
    write(n, 8, exe::utils_random(2) as u32);
    write(n, 9, read_u32(club.addr()));
    write(n, 10, read_u32(other_club.addr())); // the original writes -1 without a club, which the test above rules out
    write(n, 11, ftol(exe::playerstats_get_stat(read_usize(G_PLAYER_STATS), player.player(), 0xb, 2, 6.5)) as u32);
    set_person_name_slots(write, n, 12, club.manager().addr());
    set_person_name_slots(write, n, 16, other_club.manager().addr());
    let response = if media_is_human_club(club.addr(), 0, 1) == 0 {
        exe::media_pick_ai_manager_response(this, club.manager(), player, 0x82)
    } else {
        0
    };
    write(n, 20, response);
    let mut k: u8 = 21;
    let mut record = [0u8; 0x20]; // the 0x1f-byte match record
    exe::date_date_54a110(record.as_mut_ptr() as usize);
    exe::fill_match_record_from_fixture(fixture, club, record.as_mut_ptr() as usize);
    exe::write_match_record_to_news(record.as_mut_ptr() as usize, n, &mut k);
    if player.player().world_reputation() > 0x128e {
        exe::news_send_to_nation_managers(read_usize(G_NEWS), n, player.nation());
    } else {
        exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
    }
}

/// Comparer for `queue_player_sent_off_story`: it draws and posts news, so it cannot run twice; only the original runs
/// (in the comparison mode the post-match gate of 0x759610 is installed first and keeps the address, see the item).
pub(crate) unsafe extern "thiscall" fn compare_queue_player_sent_off_story(this: usize, player: usize, other: usize, fixture: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize)>(IDX_QUEUE_PLAYER_SENT_OFF_STORY)(this, player, other, fixture)
}

/// Reads the news slots of a team media story (laid out by `post_team_media_story`): the draw, the tone, the club
/// and the competition, the kind, the manager's reply, the manager and the person with their name ids, the match
/// record from slot 0x14 (moving the index), then in order the variant, "last placed", the two hosts, the extra word,
/// the person's club and job, his caps, the shoot-out and the pundit (the reads go on in sequence even without a
/// match, as in the original). Slots 0, 3 and 8 are read or skipped as the original does.
/// Original: part of `Media::write_team_media_story_news_text` (0x74bbd0..0x74be48).
pub(crate) unsafe fn team_text_read(news: usize) -> TeamText {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let mut record = [0u8; 0x20];
    exe::date_date_54a110(record.as_mut_ptr() as usize);
    slot(0);
    let draw = slot(1) as i32;
    let tone = slot(2) as i32;
    slot(3);
    let club_index = slot(4) as i32;
    let confident = slot(5);
    let cautious = slot(6);
    let comp_index = slot(7) as i32;
    let kind = slot(9) as i32;
    let reply = slot(0xa) as i32;
    let manager = slot(0xb) as i32;
    let manager_ids = [slot(0xc), slot(0xd), slot(0xe)];
    let person = slot(0xf) as i32;
    let person_ids = [slot(0x10), slot(0x11), slot(0x12)];
    let has_game = slot(0x13);
    let mut k: u8 = 0x14;
    if has_game != 0 {
        exe::read_match_record_from_news(news, &mut k, record.as_mut_ptr());
    }
    let mut next = || {
        let v = exe::newsitem_get_slot(news, k as i8 as i32 as u32);
        k = k.wrapping_add(1);
        v
    };
    let variant = next() as i32;
    let latest = next();
    let host_a = next() as i32;
    let host_b = next() as i32;
    let extra = next();
    let person_club = next() as i32;
    let person_job = next() as i32;
    let caps = next();
    let shootout = if has_game != 0 { next() as i32 } else { 0 }; // written only with a match (0x74b7cd): the original reads the pundit here
    let pundit = next() as i32;
    TeamText {
        draw, tone, club_index, confident, cautious, comp_index, kind, reply, manager, manager_ids, person, person_ids,
        has_game, record, variant, latest, host_a, host_b, extra, person_club, person_job, caps, shootout, pundit,
        on_screen: false, home: false, home_england: false,
        manager_name: [0; 0x78], person_name: [0; 0x78], person_short: [0; 0x78], outlet: [0; 0xc8], outlet_gender: 0,
        adjective: [0; 0x78], score: [0; 0x20], stage: [0; 0xc8], money: [0; 0x40], text: [0; 0x1388], second: [0; 0x400],
    }
}

/// The names and the point of view: whether the manager of the story is the human on screen
/// (`G_SCREEN_RECORDS_MANAGER` of `G_SCREEN_MANAGER_CURRENT_SLOT`); the manager's name (style 1); the person's name
/// in styles 1 and 5, or "Dixie Dean" and "Dean" without a person; `home` when the screen manager's club job (or,
/// without one, his own nation) is of the club's nation, and `home_england` when that nation is England
/// (`KEY_NATION_ENGLAND`).
/// Original: part of `Media::write_team_media_story_news_text` (0x74be48..0x74c025).
pub(crate) unsafe fn team_text_names(s: &mut TeamText) {
    let screen = read_usize(G_SCREEN_RECORDS_MANAGER.wrapping_add((read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300)));
    s.on_screen = staff_at(s.manager as isize).addr() == screen;
    let m = s.manager_ids;
    exe::database_format_name_from_ids(m[0], m[1], m[2], s.manager_name.as_mut_ptr(), 0x78, 1, s.manager as u32);
    if s.person > -1 {
        let p = s.person_ids;
        exe::database_format_name_from_ids(p[0], p[1], p[2], s.person_name.as_mut_ptr(), 0x78, 1, s.person as u32);
        exe::database_format_name_from_ids(p[0], p[1], p[2], s.person_short.as_mut_ptr(), 0x78, 5, s.person as u32);
    } else {
        copy_c_string(s.person_name.as_mut_ptr() as usize, 0xa53ad4); // "Dixie Dean"
        copy_c_string(s.person_short.as_mut_ptr() as usize, 0xa53acc); // "Dean"
    }
    if screen == 0 {
        return;
    }
    let screen = Staff(screen);
    let nation = if !screen.club_job().is_null() { screen.club_job().nation().addr() } else { screen.nation().addr() };
    if nation == s.nation() {
        s.home = true;
        s.home_england = read_u32(nation) == read_u32(KEY_NATION_ENGLAND);
    }
}

/// The outlet that runs the story: the pundit's name (`PunditList::get_pundit_name` of `G_PUNDIT_LIST`, with its
/// gender) when the club, the tone and the pundit are set and either the story is at home with the club having a
/// nation, or it is an English story about a national team whose kind and club index have the same parity; otherwise
/// by tone 1..6 and other: national or local newspaper, national or local radio station, magazine, sports paper,
/// website, plain at home or "{nationality} ..." abroad (adjective forms 0x16..0x1a); the magazine's gender is 1 with
/// language 8, the others 0.
/// Original: part of `Media::write_team_media_story_news_text` (0x74c025..0x74c342).
pub(crate) unsafe fn team_text_outlet(s: &mut TeamText) {
    if s.club_index != -1 && s.tone != -1 && s.pundit != -1 {
        let rec = Club(s.club());
        let pundit = if rec.nation().addr() != 0 && s.home {
            true
        } else if s.home_england {
            exe::database_is_national_team(rec) != 0 && s.kind % 2 == s.club_index % 2
        } else {
            false
        };
        if pundit {
            covered!("sx01_1 team text pundit");
            exe::punditlist_get_pundit_name(read_usize(G_PUNDIT_LIST), s.tone as u32, s.pundit as u32, s.outlet.as_mut_ptr() as usize, &mut s.outlet_gender);
            return;
        }
    }
    let out = s.outlet.as_mut_ptr();
    let (plain, form, foreign) = match s.tone {
        1 => (0xa242cc, 0x16, 0xa24294), // national newspaper
        2 => (0xa24284, 0x17, 0xa24250), // local newspaper
        3 => (0xa24238, 0x18, 0xa24208), // national radio station
        4 => (0xa241f4, 0x18, 0xa241bc), // local radio station
        5 => (0xa241b0, 0x19, 0xa24184), // magazine
        6 => (0xa24174, 0x1a, 0xa24144), // sports paper
        _ => (0xa2413c, 0x1a, 0xa24110), // website
    };
    if s.home {
        story_lang!(out, plain);
    } else {
        let adj = s.adjective(form);
        story_lang!(out, foreign, 0x64, adj);
    }
    s.outlet_gender = if s.tone == 5 { (exe::langlib_get_language() == 8) as u8 } else { 0 };
}

/// The story's first paragraph by kind; kinds 0x50, 0x51 and 0x3d without a match clear the shared text buffer
/// (0xde1f64) instead and leave the story text unwritten; an unknown kind gets the programmer's joke sentence.
/// Original: part of `Media::write_team_media_story_news_text` (0x74c351..0x753238).
pub(crate) unsafe fn team_text_body(s: &mut TeamText) {
    if matches!(s.kind, 0x50 | 0x51 | 0x3d) && s.has_game == 0 {
        covered!("sx01_1 team text no match");
        s.piece("no match");
        write_u8(BACKGROUND_TEXT, 0); // the shared text buffer, not the story's
        TEAM_TEXT_UNSET.store(true, Relaxed);
        return;
    }
    match s.kind {
        0x50 => team_text_unbeaten_run_ended(s),
        0x51 => team_text_winless_run_ended(s),
        0x3f => team_text_relegation_battle(s),
        0x5f => team_text_promotion_push(s),
        0x60 => team_text_escaping_relegation(s),
        0x42 => team_text_not_contenders(s),
        0x43 => team_text_boring(s),
        0x44 => team_text_tournament_outsiders(s),
        0x5a => team_text_tournament_favourites(s),
        0x5c => team_text_continental_favourites(s),
        0x5b => team_text_big_spenders(s),
        0x52 => team_text_striker_starved(s),
        0x3e => team_text_relegation_slump(s),
        0x5e => team_text_winning_ways(s),
        0x3c => team_text_losing_patience(s),
        0x3d => team_text_supporters_fury(s),
        0x63 => team_text_title_credentials(s),
        0x61 => team_text_title_outsiders(s),
        0x5d => team_text_title_favourites(s),
        0x62 => team_text_title_pace(s),
        0x40 => team_text_promotion_stutter(s),
        0x41 => team_text_title_stutter(s),
        _ => {
            s.piece("unknown kind");
            let (t, pn) = (s.text.as_mut_ptr(), s.pname());
            story_crt!(t, 0xa45d68, pn); // "A newspaper article questioned whether %s's ability to program ..."
        }
    }
}

/// The reply paragraph when the story's manager is the human on screen ("You have ..."): by the reply 1 (positive)
/// or 2 (negative) and the kind; reply 3, a supporters' club spokesman (club % 4 = 0) or spokeswoman for kind 0x3d with
/// club % 3 = 0, otherwise "You have decided to ignore this news report."; no reply, an empty paragraph.
/// Original: part of `Media::write_team_media_story_news_text` (0x753238..0x753de7, the on-screen half).
pub(crate) unsafe fn team_text_reply_yours(s: &mut TeamText) {
    let k = s.kind;
    let psh = s.pshort();
    match s.reply {
        1 => {
            covered!("sx01_1 team text your positive reply");
            let tpl = match k {
                0x3c => 0xa456a4,
                0x3d => 0xa4564c,
                0x5d => 0xa45608,
                0x63 => 0xa45590,
                0x62 => if s.latest != 0 { 0xa4554c } else { 0xa4550c },
                0x61 => 0xa454c4,
                0x40 | 0x41 => 0xa45480,
                0x3f => 0xa45420,
                0x5f => 0xa453d0,
                0x60 => 0xa4537c,
                0x42 => 0xa45334,
                0x43 => 0xa452f0,
                0x44 => 0xa452ac,
                0x5a => 0xa45264,
                0x5c => {
                    let (cn, cg) = s.continent();
                    team_second!(s, if s.latest != 0 { 0xa45200 } else { 0xa451a4 }, cg, cg, cn);
                    return;
                }
                0x5b => 0xa45154,
                0x52 => 0xa45110,
                _ => return team_second!(s, 0xad9c64),
            };
            team_second!(s, tpl);
        }
        2 => {
            covered!("sx01_1 team text your negative reply");
            let tpl = match k {
                0x3c => 0xa45c5c,
                0x3d => 0xa45bb4,
                0x5d => 0xa45b64,
                0x63 | 0x61 => 0xa45b20,
                0x62 => 0xa45ad4,
                0x40 => 0xa45a88,
                0x41 => 0xa45a34,
                0x3f => 0xa459e8,
                0x5f => 0xa459a0,
                0x60 => 0xa45964,
                0x42 => 0xa45924,
                0x43 => 0xa458f0,
                0x44 => 0xa458ac,
                0x5a => 0xa4586c,
                0x5c => {
                    let (cn, cg) = s.continent();
                    team_second!(s, if s.latest != 0 { 0xa45804 } else { 0xa457a4 }, cg, cg, cn);
                    return;
                }
                0x5b => 0xa4576c,
                0x52 => return team_second!(s, 0xa4570c, psh),
                _ => return team_second!(s, 0xad9c64),
            };
            team_second!(s, tpl);
        }
        3 => {
            covered!("sx01_1 team text your ignore reply");
            team_text_reply_ignore(s, 0xa1ba14); // "You have decided to ignore this news report."
        }
        _ => {
            let t = s.second.as_mut_ptr();
            story_crt!(t, 0xad9c64);
        }
    }
}

/// The reply paragraph of a computer manager ("Manager {name} ..."): by the reply 1 (the story eases: unlucky,
/// talk is premature, still developing...) or 2 (the manager agrees or is confident) and the kind; some kinds pick by
/// the manager's confidence flags (slot 5, slot 6) or "last placed"; an unknown kind writes an empty paragraph (the C
/// runtime; langlib for reply 1 to kind 0x63 with neither flag); reply 3 as `team_text_reply_ignore`, without the
/// "ignore" sentence.
/// Original: part of `Media::write_team_media_story_news_text` (0x752149..0x753de7, the computer half).
pub(crate) unsafe fn team_text_reply_manager(s: &mut TeamText) {
    let k = s.kind;
    let (mn, psh) = (s.mname(), s.pshort());
    match s.reply {
        1 => {
            covered!("sx01_1 team text manager reply 1");
            let tpl = match k {
                0x3c => 0xa446d4,
                0x3d => 0xa44654,
                0x5d => 0xa445dc,
                0x63 => {
                    if s.confident != 0 {
                        0xa44520
                    } else if s.cautious != 0 {
                        0xa44480
                    } else {
                        return team_second!(s, 0xad9c64);
                    }
                }
                0x62 => 0xa44410,
                0x61 => 0xa443a4,
                0x40 => 0xa44334,
                0x41 => 0xa442b8,
                0x3f => 0xa44248,
                0x5f => 0xa441d8,
                0x60 => 0xa44178,
                0x42 => 0xa44114,
                0x43 => 0xa440bc,
                0x44 => 0xa44054,
                0x5a => 0xa43fe8,
                0x5c => {
                    let (cn, cg) = s.continent();
                    team_second!(s, if s.latest != 0 { 0xa43f54 } else { 0xa43ecc }, cg, cg, mn, cn);
                    return;
                }
                0x5b => 0xa43e70,
                0x52 => return team_second!(s, 0xa43df0, 0x64, mn, psh),
                _ => {
                    let t = s.second.as_mut_ptr();
                    story_crt!(t, 0xad9c64);
                    return;
                }
            };
            team_second!(s, tpl, mn);
        }
        2 => {
            covered!("sx01_1 team text manager reply 2");
            let tpl = match k {
                0x3c => 0xa45090,
                0x3d => 0xa44fc0,
                0x5d => 0xa44f50,
                0x63 => if s.confident != 0 { 0xa44ec8 } else { 0xa44e2c },
                0x62 => 0xa44ec8,
                0x61 => 0xa44dbc,
                0x40 | 0x41 => 0xa44d58,
                0x3f => 0xa44cc0,
                0x5f => 0xa44c44,
                0x60 => 0xa44bcc,
                0x42 => 0xa44b60,
                0x43 => 0xa44af4,
                0x44 => 0xa44a84,
                0x5a => if s.confident != 0 { 0xa44a08 } else { 0xa44978 },
                0x5c => {
                    let (cn, cg) = s.continent();
                    team_second!(s, if s.latest != 0 { 0xa448f4 } else { 0xa44874 }, cg, cg, mn, cn);
                    return;
                }
                0x5b => 0xa447f4,
                0x52 => return team_second!(s, 0xa4476c, mn, psh),
                _ => {
                    let t = s.second.as_mut_ptr();
                    story_crt!(t, 0xad9c64);
                    return;
                }
            };
            team_second!(s, tpl, mn);
        }
        3 => {
            covered!("sx01_1 team text manager reply 3");
            team_text_reply_ignore(s, 0);
        }
        _ => {
            let t = s.second.as_mut_ptr();
            story_crt!(t, 0xad9c64);
        }
    }
}

/// The links of the body: the person (0x7d7, his name when his ids match, `database_staff_matches_names`), the
/// manager (0x7d7), the match (0x7d3 on the score when the match statistics hold it, `Match_Stats::fixture_entry_matches`
/// of `G_MATCH_STATS`) and its opponent (0x7d5, long name), the person again (name and short name), the competition
/// (0x7d0, long and short name), the club (0x7d5, short and long name), the club's nation as its national team (0x7d5,
/// long and short name, `database_get_national_team`) and the ten nationality adjectives 0x16..0x1f of that nation.
/// Original: part of `Media::write_team_media_story_news_text` (0x753e25..0x754707).
pub(crate) unsafe fn team_text_links(s: &mut TeamText, out: usize) {
    let staff_matches = |p: usize, ids: [u32; 3]| exe::database_staff_matches_names(p, ids[0], ids[1], ids[2], 0usize) != 0;
    if s.person > -1 {
        let p = staff_at(s.person as isize).addr();
        if staff_matches(p, s.person_ids) {
            exe::text_add_link(out, s.person_name.as_ptr(), 0x7d7, p);
        }
    }
    let m = staff_at(s.manager as isize).addr();
    if staff_matches(m, s.manager_ids) {
        exe::text_add_link(out, s.manager_name.as_ptr(), 0x7d7, m);
    }
    if s.has_game != 0 {
        let rec = s.record.as_ptr() as usize;
        let slot = read_i32(rec + club_match_record::MATCH_STATS_SLOT);
        if exe::match_stats_fixture_entry_matches(read_usize(G_MATCH_STATS), slot, read_i32(rec + club_match_record::CLUB_ID),
            read_i32(rec + club_match_record::OPPONENT_ID), read_i32(rec), read_i32(rec + 2)) != 0
        {
            exe::text_add_link(out, s.score.as_ptr(), 0x7d3, slot as u32 as usize);
        }
        let o = s.opponent();
        exe::text_add_link(out, TeamText::long(o) as *const u8, 0x7d5, o);
    }
    if s.person > -1 {
        let p = staff_at(s.person as isize).addr();
        if staff_matches(p, s.person_ids) {
            exe::text_add_link(out, s.person_name.as_ptr(), 0x7d7, p);
            exe::text_add_link(out, s.person_short.as_ptr(), 0x7d7, p);
        }
    }
    let k = s.comp();
    exe::text_add_link(out, TeamText::long(k) as *const u8, 0x7d0, k);
    exe::text_add_link(out, TeamText::short(k) as *const u8, 0x7d0, k);
    let c = s.club();
    exe::text_add_link(out, TeamText::short(c) as *const u8, 0x7d5, c);
    exe::text_add_link(out, TeamText::long(c) as *const u8, 0x7d5, c);
    let team = exe::database_get_national_team(s.nation());
    exe::text_add_link(out, TeamText::long(s.nation()) as *const u8, 0x7d5, team);
    let team = exe::database_get_national_team(s.nation());
    exe::text_add_link(out, TeamText::short(s.nation()) as *const u8, 0x7d5, team);
    for form in 0x16..=0x1f {
        let adj = s.adjective(form);
        let team = exe::database_get_national_team(s.nation());
        exe::text_add_link(out, adj as *const u8, 0x7d5, team);
    }
}

/// The headline by kind ("{club} beaten", "{club} halt slide", "Boring {club}", ...): kind 0x5a by (club + 90 × draw)
/// % 2 (press or pundit), 0x5c by (club + draw) % 3 (make their mark on the continent, tipped for glory, fly the
/// flag), 0x63 by the draw, 0x5d and 0x41 with the person's short name when there is one, 0x42 and 0x44 at draw 0 with
/// the person's short name; then the club's short name is linked (0x7d5).
/// Original: part of `Media::write_team_media_story_news_text` (0x75434d..0x75471f).
pub(crate) unsafe fn team_text_headline(s: &mut TeamText, out: usize) {
    s.piece("headline");
    covered!("sx01_1 team text headline");
    let (cg, cs, psh) = (s.cg(), s.cs(), s.pshort());
    let club_only = |s: &mut TeamText, tpl: usize| team_text!(s, tpl, cg, cg, cs);
    match s.kind {
        0x50 => club_only(s, 0xa43dc4),
        0x51 => club_only(s, 0xa43d94),
        0x3f => club_only(s, 0xa43d64),
        0x5f => club_only(s, 0xa43d28),
        0x60 => club_only(s, 0xa43cf0),
        0x42 | 0x44 => {
            if s.draw == 0 && s.person > -1 {
                team_text!(s, 0xa43800, cg, cg, psh, cs);
            } else {
                club_only(s, 0xa437c4);
            }
        }
        0x43 => club_only(s, 0xa43cc4),
        0x5a => club_only(s, if s.club_index.wrapping_add(s.draw.wrapping_mul(90)) % 2 != 0 { 0xa43c94 } else { 0xa43c68 }),
        0x5c => match s.club_index.wrapping_add(s.draw) % 3 {
            0 => {
                let (cn, cng) = s.continent();
                team_text!(s, 0xa43ba4, cg, cg, cng, cng, cs, cn);
            }
            1 => club_only(s, 0xa43bfc),
            _ => club_only(s, 0xa43c34),
        },
        0x52 => team_text!(s, 0xa43b6c, psh),
        0x5b => club_only(s, 0xa43b30),
        0x3e => club_only(s, 0xa43afc),
        0x5e => club_only(s, 0xa43acc),
        0x3c => club_only(s, 0xa43a98),
        0x3d => club_only(s, 0xa43a64),
        0x63 => club_only(s, if s.draw != 0 { 0xa43a2c } else { 0xa439f8 }),
        0x5d => {
            if s.person != -1 {
                team_text!(s, 0xa43988, cg, cg, psh, cs);
            } else {
                club_only(s, 0xa439cc);
            }
        }
        0x62 => club_only(s, 0xa4395c),
        0x61 => club_only(s, 0xa43930),
        0x40 => club_only(s, 0xa43900),
        0x41 => {
            if s.person != -1 {
                team_text!(s, 0xa43888, cg, cg, psh, cs);
            } else {
                club_only(s, 0xa438d0);
            }
        }
        _ => club_only(s, 0xa43860),
    }
    exe::text_set_string(out, s.text.as_ptr());
    let c = s.club();
    exe::text_add_link(out, TeamText::short(c) as *const u8, 0x7d5, c); // sx01_1: the headline's club link
}

/// The staff's confidence in the manager after a story: the club's `board_record::STAFF_CONFIDENCE` plus the change,
/// kept between 1 and 10000.
pub(crate) unsafe fn story_staff_confidence_after(club: Club, change: i16) -> i16 {
    read_i16(manager_manager_row(club) + board_record::STAFF_CONFIDENCE).wrapping_add(change).clamp(1, 10000)
}

/// The supporters' and board's confidence when the caller asks for it (flag 0x400): d = (form − expectation) × 225
/// (`ftol`); with flag 0x100 (backed) the supporters get d, d + 1000 for a player the club favours or d − 1000 for one it
/// dislikes, and the board d, d + 1000 × the chairman's weight for a player the chairman favours or d − 1000 × weight
/// for one he dislikes; with 0x80 (criticised) the signs turn (−d, −1000 − d, 1000 − d; the board −d, −1000 × weight
/// − d, 1000 × weight − d); with neither, h = |d/2| and the supporters get −h, −200 − h or 200 − h, the board −h,
/// −200 × weight − h or 200 × weight − h.
pub(crate) unsafe fn story_effects_confidence(s: &StoryEffects, chairman_weight: f64, response: u32) {
    covered!("sx01c_1 story effects confidence");
    let (club, player, kind) = (s.club, s.player, s.kind);
    let d = ftol((s.form as f64 - s.expected as f64) * read_f32(rdata::F32_225) as f64);
    let d16 = d as i16 as f64;
    let favoured = exe::club_favours_staff(player, club) != 0;
    let disliked = !favoured && exe::club_dislikes_staff(player, club) != 0;
    let board = if s.flags & 0x100 != 0 {
        let supporters = if favoured { d + 1000 } else if disliked { d - 1000 } else { d };
        player_story_supporters(s.this, club, player, kind, supporters, response);
        if exe::staff_is_favoured_by(player, club.chairman()) != 0 {
            ftol(chairman_weight * read_f64(rdata::F64_1000) + d16)
        } else if exe::staff_is_disliked_by(player, club.chairman()) != 0 {
            ftol(d16 - chairman_weight * read_f64(rdata::F64_1000))
        } else {
            d
        }
    } else if s.flags & 0x80 != 0 {
        let supporters = if favoured { -1000 - d } else if disliked { 1000 - d } else { d.wrapping_neg() };
        player_story_supporters(s.this, club, player, kind, supporters, response);
        if exe::staff_is_favoured_by(player, club.chairman()) != 0 {
            ftol(chairman_weight * read_f64(rdata::F64_NEG_1000) - d16)
        } else if exe::staff_is_disliked_by(player, club.chairman()) != 0 {
            ftol(chairman_weight * read_f64(rdata::F64_1000) - d16)
        } else {
            d.wrapping_neg()
        }
    } else {
        let h = (d as i16 as i32 / 2).abs();
        let supporters = if favoured { -200 - h } else if disliked { 200 - h } else { -h };
        player_story_supporters(s.this, club, player, kind, supporters, response);
        if exe::staff_is_favoured_by(player, club.chairman()) != 0 {
            ftol(chairman_weight * read_f64(rdata::F64_NEG_200) - h as f64)
        } else if exe::staff_is_disliked_by(player, club.chairman()) != 0 {
            ftol(chairman_weight * read_f64(rdata::F64_200) - h as f64)
        } else {
            -h
        }
    };
    player_story_board(s.this, club, player, kind, board, response);
}

/// The player's form and the manager's expectation (`form`, `expected`): the expectation is (`.pressure()` − 10) / 15 +
/// the contract's `.morale()` / 150, one less when the manager dislikes the player and one more when he favours him,
/// and one less when the player already answered a story (then a draw of his `.temperament()` below draw(6) stops
/// the apology).
pub(crate) unsafe fn story_effects_expectation(s: &mut StoryEffects, response: u32) {
    let (club, player) = (s.club, s.player);
    s.form = exe::media_rate_player_form_for_story(s.this, player, club, s.contract, s.kind, response, s.weight) as f32;
    s.expected = ((player.pressure() as i32 - 10) as f64 * read_f32(STORY_F32_ONE_FIFTEENTH) as f64
        + s.contract.morale() as f64 * read_f32(STORY_F32_ONE_150TH) as f64) as f32;
    if exe::staff_is_disliked_by(club.manager(), player) != 0 {
        s.expected = (s.expected as f64 - read_f32(rdata::F32_1) as f64) as f32;
    } else if exe::staff_is_favoured_by(club.manager(), player) != 0 {
        s.expected = (s.expected as f64 + read_f32(rdata::F32_1) as f64) as f32;
    }
    if story_already_answered(s.this, player) {
        s.expected = (s.expected as f64 - read_f32(rdata::F32_1) as f64) as f32;
        if exe::utils_random(player.temperament() as i32) < exe::utils_random(6) {
            s.may_apologise = false;
        }
    }
}

/// The squad member's morale by the flags (the first that is set): 1 raises it 5; 2 lowers it 5; 4 moves it draw(4) −
/// draw(4); 8: an ambitious member (draw(ambition) above draw(20)) without professionalism (draw below draw(20)) loses
/// 5, otherwise a professional one gains draw(5); 0x10: professional and ambitious, draw(5); 0x20: by the ambition +
/// the weight against draw(10) and the professionalism against the expectation + 30, −8 or draw(5); 0x200: the story's
/// player (when it is not the member) loses 8, the member's contract morale moves by the player's temperament × 3 −
/// 100, and on two zero draws the member dislikes the manager (event flags 8 on his contract). Then, with 0x40, a
/// member whose state byte is below 50 with a zero draw(professionalism) has it raised by draw(20).
pub(crate) unsafe fn story_effects_member_morale(s: &StoryEffects, m: Staff, member_contract: Contract) {
    let f = s.flags;
    let rnd = |n: i32| exe::utils_random(n);
    if f & 1 != 0 {
        adjust_morale(m.addr(), 5);
    } else if f & 2 != 0 {
        adjust_morale(m.addr(), -5);
    } else if f & 4 != 0 {
        let a = rnd(4);
        let b = rnd(4);
        exe::staff_adjust_morale(m, (a as u8).wrapping_sub(b as u8) as u32, 1); // the original pushes the byte difference
    } else if f & 8 != 0 {
        if rnd(m.ambition() as i32) > rnd(20) && rnd(m.professionalism() as i32) < rnd(20) {
            adjust_morale(m.addr(), -5);
        } else if rnd(m.professionalism() as i32) > rnd(20) {
            adjust_morale(m.addr(), rnd(5));
        }
    } else if f & 0x10 != 0 {
        if rnd(m.professionalism() as i32) > rnd(20) && rnd(m.ambition() as i32) > rnd(20) {
            adjust_morale(m.addr(), rnd(5));
        }
    } else if f & 0x20 != 0 {
        let threshold = || ftol(s.expected as f64 + read_f32(STORY_F32_30) as f64);
        if rnd(ftol(m.ambition() as f64 + s.weight as f64)) > rnd(10) && rnd(m.professionalism() as i32) < rnd(threshold()) {
            adjust_morale(m.addr(), -8);
        } else if rnd(m.professionalism() as i32) > rnd(threshold()) {
            adjust_morale(m.addr(), rnd(5));
        }
    } else if f & 0x200 != 0 && s.player != m {
        adjust_morale(s.player.addr(), -8);
        add_contract_morale(member_contract.addr(), s.player.temperament().wrapping_mul(3).wrapping_sub(100) as i32);
        if rnd(s.player.professionalism() as i32) == 0 && rnd(s.player.temperament() as i32) == 0 {
            exe::staff_add_disliked_staff(m, s.club.manager(), 0);
            exe::staff_contract_apply_event_flags(member_contract, 8, 0);
        }
    }
    if f & 0x40 != 0 && story_unrest(m).unrest_level() < 50 && rnd(m.professionalism() as i32) == 0 {
        story_raise_unrest(m, 20);
    }
}

/// Flag 0x80, the member is the story's player (criticised): he loses 5 of morale; in a kind-6 story a zero
/// draw(dirtiness) lowers his `.dirtiness()` (above 10 by 1 + draw(3), above 4 by 1); a zero draw(pressure) gives the
/// contract event 0x100000 on draw(pressure) below draw(15) (under 24) or draw(6); a player who has not answered a
/// story yet, hard-working and professional (draws above draw(20)), may gain consistency and work rate (up to 20) and
/// his state byte is cleared. Then by the form: well above the expectation (+0.5) the contract morale moves by the
/// temperament × 3 − 100, he falls out with the manager on a zero draw(professionalism) or else may answer the
/// criticism and takes the grievance 0x80 (contract flag for a kind-0x13 story, event 0x80000 otherwise), may ask for
/// backing, and for kinds 1, 0x1e and 3 a disloyal, unhappy foreigner may go absent (AWOL); well below (−0.5) he
/// apologises or answers the criticism; in between the contract morale moves by the temperament − 20, he may fall out
/// with the manager and ask for backing.
pub(crate) unsafe fn story_effects_player_criticised(s: &StoryEffects, member_contract: Contract) {
    covered!("sx01c_1 story effects player criticised");
    let (p, c, club) = (s.player, s.contract, s.club);
    let rnd = |n: i32| exe::utils_random(n);
    adjust_morale(p.addr(), -5);
    if s.kind as u16 == 6 && rnd(p.player().dirtiness() as i32) == 0 {
        let sheet = p.player();
        let d = sheet.dirtiness();
        if d > 10 {
            sheet.set_dirtiness(d.wrapping_add((0xffu8.wrapping_sub(rnd(3) as u8)) as i8));
        } else if d > 4 {
            sheet.set_dirtiness(d - 1);
        }
    }
    if rnd(p.pressure() as i32) == 0 {
        let hit = if (p.age() as i8) < 24 { rnd(p.pressure() as i32) < rnd(15) } else { rnd(p.pressure() as i32) < rnd(6) };
        if hit {
            exe::staff_contract_apply_event_flags(c, 0x100000, 0);
        }
    }
    if !story_already_answered(s.this, p) && rnd(p.player().work_rate() as i32) > rnd(20) && rnd(p.professionalism() as i32) > rnd(20) {
        let sheet = p.player();
        if (sheet.consistency() as i32) < rnd(30) {
            let v = sheet.consistency().wrapping_add(rnd(5) as i8);
            sheet.set_consistency(v.min(20));
        }
        let w = sheet.work_rate();
        if (w as i32) < rnd(30) {
            sheet.set_work_rate(w.wrapping_add(1).min(20));
        }
        story_unrest(p).set_unrest_level(0);
    }
    if s.above(read_f64(rdata::F64_0_5)) {
        covered!("sx01c_1 story effects player criticised above");
        add_contract_morale(c.addr(), p.temperament().wrapping_mul(3).wrapping_sub(100) as i32);
        if rnd(p.professionalism() as i32) == 0 {
            story_fall_out(s, 1);
        } else {
            if member_contract.grievances() == 0 && (p.player().player_morale() as i32) > rnd(30) + 10 && !s.chosen {
                story_criticism_reaction(s);
            }
            if s.story13 != 0 {
                exe::staff_contract_set_flags(c, 0x80);
            } else {
                exe::staff_contract_apply_event_flags(c, 0x80000, 0);
            }
        }
        if rnd(p.temperament() as i32) == 0 {
            let k = s.kind as u16;
            let strong = (k == 0x1e || k == 0x20) && (member_contract.grievances() & 0x40000 != 0 || rnd(p.pressure() as i32) == 0);
            if strong {
                story_backing_request(s, if s.chosen { 3 } else { 2 });
            } else if s.story13 == 0 && !s.chosen {
                story_backing_request(s, 0);
            }
            story_raise_unrest(p, 15);
        }
        let k = s.kind as u16;
        if (k == 1 || k == 0x1e || k == 3)
            && !s.chosen
            && exe::awol_is_player_awol(read_usize(G_AWOL), p, 0) == 0
            && exe::transfer_manager_get_future_transfer(read_usize(G_TRANSFER_MANAGER), p, 0) == 0
            && rnd(p.loyalty() as i32) == 0
            && rnd(p.pressure() as i32) == 0
            && exe::database_is_staff_foreign(p, club.nation(), 1) != 0
            && member_contract.morale() < -50
        {
            covered!("sx01c_1 story effects player goes awol");
            exe::awol_start_absence(read_usize(G_AWOL), p, 0, 0);
        }
    } else if s.below(read_f64(rdata::F64_0_5)) {
        covered!("sx01c_1 story effects player criticised below");
        if s.may_apologise && rnd(p.professionalism() as i32 + p.loyalty() as i32) > rnd(120) {
            let f: unsafe extern "thiscall" fn(usize, usize, usize, u32) = core::mem::transmute(player_story_fns::QUEUE_PLAYER_APOLOGY_NEWS);
            f(s.this, p.addr(), club.addr(), s.kind);
        } else if member_contract.grievances() == 0 && (p.player().player_morale() as i32) > rnd(40) + 15 && s.story13 == 0 && !s.chosen {
            story_criticism_reaction(s);
        }
    } else {
        covered!("sx01c_1 story effects player criticised between");
        add_contract_morale(c.addr(), p.temperament().wrapping_sub(20) as i32);
        if rnd(p.loyalty() as i32 + p.professionalism() as i32) == 0 {
            exe::staff_add_disliked_staff(p, club.manager(), 0);
            if s.story13 != 0 {
                exe::staff_contract_set_flags(c, 0x80);
                return;
            }
            exe::staff_contract_apply_event_flags(c, 0x80000, 0);
        } else if s.story13 != 0 {
            return;
        }
        if rnd(p.temperament() as i32) == 0 && rnd(p.professionalism() as i32) == 0 {
            story_backing_request(s, s.chosen as u32);
            story_raise_unrest(p, 15);
        }
    }
}

/// Flag 0x80, a team-mate of the criticised player: one the player dislikes gains 5 of morale; with one he favours, by
/// the form (±1.5 around the expectation), the player may take the grievance (`story_flag_grievance`) and on zero draws
/// fall out with the manager; with any other, a respected player (leadership × 50 + reputation above 5250 and the
/// team-mate's) may take the grievance when the form is well above the expectation.
pub(crate) unsafe fn story_effects_team_mate_criticised(s: &StoryEffects, m: Staff) {
    let p = s.player;
    let rnd = |n: i32| exe::utils_random(n);
    let (above, below) = (s.above(read_f64(rdata::F64_1_5)), s.below(read_f64(rdata::F64_1_5)));
    if exe::staff_is_disliked_by(p, m) != 0 {
        adjust_morale(m.addr(), 5);
        return;
    }
    if exe::staff_is_favoured_by(p, m) == 0 {
        if above {
            let sheet = p.player();
            let standing = sheet.leadership() as i32 * 50 + sheet.current_reputation() as i32;
            if standing > 0x1482 && standing > m.player().current_reputation() as i32 && rnd(m.temperament() as i32) == 0 && rnd(m.ambition() as i32) != 0 {
                story_flag_grievance(s);
            }
        }
        return;
    }
    covered!("sx01c_1 story effects team mate criticised");
    let fall_out = if above {
        if rnd(m.loyalty() as i32) != 0 {
            story_flag_grievance(s);
        }
        rnd(m.temperament() as i32) == 0 && rnd(m.professionalism() as i32) == 0
    } else if below {
        if rnd(m.loyalty() as i32) > rnd(20) {
            story_flag_grievance(s);
        }
        rnd(m.temperament() as i32) == 0 && rnd(m.professionalism() as i32) == 0 && rnd(p.loyalty() as i32) == 0
    } else {
        if rnd(m.loyalty() as i32) > rnd(10) {
            story_flag_grievance(s);
        }
        rnd(m.temperament() as i32) == 0 && rnd(m.professionalism() as i32 + 5) == 0 && rnd(p.loyalty() as i32 + 10) != 0
    };
    if fall_out {
        story_fall_out(s, 0);
    }
}

/// Flag 0x100, the member is the story's player (backed): in a kind-0x13 story with the contract grievance 0x2000000,
/// a disloyal player (draw(loyalty) below 5) takes the event 0x8000000 unless he is professional (7+) and the injury
/// count reaches 4 (the original counts the player's own injury status once per filled squad slot). Otherwise he gains
/// 10 of morale; in a kind-6 story zero draws of his professionalism may lower his temperament and raise his
/// aggression and dirtiness (up to 20); the grievance 0x40000 may clear; his work rate may drop (and the state byte
/// rise) or his loyalty rise (and the state byte clear). By the form (±0.5): the state byte may rise, he may thank the
/// manager (`queue_player_gratitude_news`) and, ambitious and loyal, favour him (grievances 8 and 0x2000 cleared).
pub(crate) unsafe fn story_effects_player_backed(s: &StoryEffects, member_contract: Contract) {
    covered!("sx01c_1 story effects player backed");
    let (p, club) = (s.player, s.club);
    let rnd = |n: i32| exe::utils_random(n);
    if s.story13 != 0 && member_contract.grievances() & 0x2000000 != 0 {
        let mut injured: u8 = 0;
        for k in 0..50 {
            // defect of the original: the status asked is the story player's, not the squad member's
            if club.squad(k) != 0 && exe::injury_get_player_injury_status(read_usize(G_INJURY), p) == 2 {
                injured = injured.wrapping_add(1);
            }
        }
        if (injured as i8) >= 4 && p.professionalism() >= 7 {
            return;
        }
        if rnd(p.loyalty() as i32) < 5 {
            exe::staff_contract_apply_event_flags(s.contract, 0x8000000, 0);
        }
        return;
    }
    adjust_morale(p.addr(), 10);
    if s.kind as u16 == 6 {
        if p.temperament() > 1 && rnd(p.professionalism() as i32) == 0 {
            p.set_temperament(p.temperament() - 1);
        }
        if p.player().aggression() < 20 && rnd(p.professionalism() as i32) == 0 {
            p.player().set_aggression(p.player().aggression() + 1);
        }
        if p.player().dirtiness() < 20 && rnd(p.professionalism() as i32) == 0 {
            p.player().set_dirtiness(p.player().dirtiness() + 1);
        }
    }
    if member_contract.grievances() & 0x40000 != 0 && rnd(p.pressure() as i32) > rnd(8) {
        exe::staff_contract_clear_grievances(member_contract, 0x40000);
    }
    if rnd(p.player().work_rate() as i32) == 0 && rnd(p.professionalism() as i32) < rnd(10) {
        if rnd(p.player().work_rate() as i32) != 0 {
            p.player().set_work_rate(p.player().work_rate() - 1);
        }
        story_raise_unrest(p, 15);
    } else if rnd(p.professionalism() as i32) > rnd(25) && rnd(p.player().work_rate() as i32) > rnd(40) {
        if story_unrest(p).unrest_level() != 0 {
            story_unrest(p).set_unrest_level(0);
        }
        let l = p.loyalty();
        if (l as i32) < rnd(30) {
            p.set_loyalty(l.wrapping_add(1).min(20));
        }
    }
    let raise_ok = |extra: i32| story_unrest(p).unrest_level() < 50 && rnd(p.professionalism() as i32 + extra) == 0;
    // the 0xa test never holds (defect of the original: story13 is 0 or 0x13), so the grievance 0x4000000 stays
    let thanks = |draw: i32, clear_0x4000000: bool| {
        if rnd(p.loyalty() as i32) > rnd(draw) {
            story_gratitude(s);
            if clear_0x4000000 && s.story13 == 0xa && member_contract.grievances() & 0x4000000 != 0 {
                exe::staff_contract_clear_grievances(member_contract, 0x4000000);
            }
        }
    };
    let make_up = |draw: i32| {
        if rnd(p.ambition() as i32) > rnd(draw) && rnd(p.loyalty() as i32) > rnd(draw) {
            story_make_up(s);
        }
    };
    if s.above(read_f64(rdata::F64_0_5)) {
        covered!("sx01c_1 story effects player backed above");
        if raise_ok(10) {
            story_raise_unrest(p, 20);
        }
        thanks(40, true);
        make_up(60);
    } else if s.below(read_f64(rdata::F64_0_5)) {
        if raise_ok(0) {
            story_raise_unrest(p, 30 - p.professionalism() as i32);
        }
        thanks(10, false);
        make_up(10);
    } else {
        if raise_ok(5) {
            story_raise_unrest(p, 20);
        }
        thanks(20, true);
        make_up(40);
    }
}

/// Flag 0x100, a team-mate of the backed player: for a kind-0x1e story zero draws make the player fall out with the
/// manager; a team-mate the player dislikes loses morale (5, 15 for 0x1e; 15 and 25 when the form is well below), one
/// he favours gains 5 (well above), 10 (well below) or loses 5 (0x1e).
pub(crate) unsafe fn story_effects_team_mate_backed(s: &StoryEffects, m: Staff) {
    let p = s.player;
    let rnd = |n: i32| exe::utils_random(n);
    let k1e = s.kind as u16 == 0x1e;
    let (disliked, favoured) = if s.above(read_f64(rdata::F64_1_5)) {
        if k1e && rnd(m.temperament() as i32) == 0 && rnd(m.professionalism() as i32 + 5) == 0 && rnd(p.loyalty() as i32 + 10) != 0 {
            story_fall_out(s, 0);
        }
        (if k1e { -15 } else { -5 }, if k1e { -5 } else { 5 })
    } else if s.below(read_f64(rdata::F64_1_5)) {
        if k1e && rnd(m.temperament() as i32 / 2) == 0 && rnd(m.professionalism() as i32 / 2) == 0 {
            story_fall_out(s, 0);
        }
        (if k1e { -25 } else { -15 }, if k1e { -5 } else { 10 })
    } else {
        if k1e && rnd(m.temperament() as i32) == 0 && rnd(m.professionalism() as i32) == 0 {
            story_fall_out(s, 0);
        }
        return;
    };
    if exe::staff_is_disliked_by(p, m) != 0 {
        adjust_morale(m.addr(), disliked);
    } else if exe::staff_is_favoured_by(p, m) != 0 {
        adjust_morale(m.addr(), favoured);
    }
}

/// Kind 0x50: the club's unbeaten run has ended (needs the match; the variant is the run's length). By the draw: 0,
/// the club was beaten (inspired by the person when there is one); 1, "after going N games unbeaten" (with the
/// opponent's victory inspired by the person); other, the run ended at the hands of the opponent (with the person's
/// performance). Each by the score class (hammering, thriller, plain).
/// Original: part of `Media::write_team_media_story_news_text` (0x74c351..0x74ca63).
pub(crate) unsafe fn team_text_unbeaten_run_ended(s: &mut TeamText) {
    s.piece("unbeaten run ended (0x50)");
    covered!("sx01_1 team text unbeaten run ended");
    s.score_high_low();
    let (cg, cs, ogl, on, v, sc, pn) = (s.cg(), s.cs(), s.ogl(), s.on(), s.variant, s.score_text(), s.pname());
    let class = s.score_class();
    match s.draw {
        0 => {
            if s.person > -1 {
                let tpl = [0xa52e9c, 0xa52da4, 0xa52cc0][class as usize];
                team_text!(s, tpl, cg, cg, 0x64, ogl, ogl, cs, v, sc, pn, on);
            } else {
                let tpl = [0xa52c08, 0xa52b40, 0xa52a8c][class as usize];
                team_text!(s, tpl, cg, cg, ogl, ogl, cs, v, sc, on);
            }
        }
        1 => {
            if s.person > -1 {
                let tpl = [0xa53418, 0xa532dc, 0xa531ac][class as usize];
                let og = s.og();
                team_text!(s, tpl, cg, cg, ogl, ogl, og, og, v, cs, on, sc, on, pn);
            } else {
                let tpl = [0xa530f8, 0xa53038, 0xa52f84][class as usize];
                team_text!(s, tpl, cg, cg, ogl, ogl, v, cs, on, sc);
            }
        }
        _ => {
            if s.person > -1 {
                let tpl = [0xa539c8, 0xa538b0, 0xa537a0][class as usize];
                team_text!(s, tpl, cg, cg, ogl, ogl, cs, v, sc, on, pn);
            } else {
                let tpl = [0xa536d4, 0xa53608, 0xa53548][class as usize];
                team_text!(s, tpl, cg, cg, ogl, ogl, cs, v, sc, on);
            }
        }
    }
}

/// Kind 0x51: the club's run without a win has ended (needs the match). By the draw: 0, the run ended with the
/// victory (the man of the match looking forward); 1, the man of the match inspired the win; other, the club defeated
/// the opponent to halt the run (the person instrumental); each without the person when there is none.
/// Original: part of `Media::write_team_media_story_news_text` (0x74ca63..0x74ccde).
pub(crate) unsafe fn team_text_winless_run_ended(s: &mut TeamText) {
    s.piece("winless run ended (0x51)");
    covered!("sx01_1 team text winless run ended");
    s.score_high_low();
    let (cg, cs, ogl, on, os, v, sc, pn) = (s.cg(), s.cs(), s.ogl(), s.on(), s.os(), s.variant, s.score_text(), s.pname());
    let with = s.person > -1;
    match s.draw {
        0 if with => team_text!(s, 0xa5263c, cg, cg, ogl, ogl, cs, v, on, sc, pn),
        0 => team_text!(s, 0xa5258c, cg, cg, ogl, ogl, cs, v, on, sc),
        1 if with => team_text!(s, 0xa52814, cg, cg, ogl, ogl, pn, cs, sc, on, v),
        1 => team_text!(s, 0xa52764, cg, cg, ogl, ogl, cs, v, sc, on),
        _ if with => team_text!(s, 0xa52994, cg, cg, ogl, ogl, cs, os, sc, v, pn),
        _ => team_text!(s, 0xa528f0, cg, cg, ogl, ogl, cs, os, sc, v),
    }
}

/// Kind 0x3f: the club battles relegation. Draw 0: a club figure or former player predicts it will be hard to escape
/// relegation from the division, otherwise the media (at home) or the nationality's media; draw 1: desperate for points,
/// the media (or the nationality's media) say they need a miracle; other: a pundit (at home) or the nation's media say
/// their lack of quality makes them candidates for the drop.
/// Original: part of `Media::write_team_media_story_news_text` (0x74ccde..0x74d023).
pub(crate) unsafe fn team_text_relegation_battle(s: &mut TeamText) {
    s.piece("relegation battle (0x3f)");
    covered!("sx01_1 team text relegation battle");
    let (cg, cs, kg, ks) = (s.cg(), s.cs(), s.kg(), s.ks());
    match s.draw {
        0 => {
            if team_text_person(s, |s, job, jg| {
                let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
                team_text!(s, 0xa520bc, pg, pg, jg, jg, cg, cg, kg, kg, ps, job, pn, cs, ks)
            }, |s| {
                let pn = s.pname();
                team_text!(s, 0xa51fe0, cg, cg, kg, kg, pn, cs, ks)
            }) {
                return;
            }
            if s.home {
                team_text!(s, 0xa51ef8, cg, cg, kg, kg, cs, ks);
            } else {
                let adj = s.adjective(0x1c);
                team_text!(s, 0xa51df0, cg, cg, 0x64, 0x64, kg, kg, cs, adj, ks);
            }
        }
        1 => {
            if s.home {
                team_text!(s, 0xa522f4, cg, cg, kg, kg, cs, ks);
            } else {
                let adj = s.adjective(0x1c);
                team_text!(s, 0xa521c0, cg, cg, kg, kg, 0x64, 0x64, cs, ks, adj);
            }
        }
        _ => {
            if s.home {
                team_text!(s, 0xa524d0, cg, cg, cs);
            } else {
                let (ng, ns) = (s.ng(), s.ns());
                team_text!(s, 0xa52404, cg, cg, ng, ng, cs, ns);
            }
        }
    }
}

/// Kind 0x5f: the club pushes for promotion. Draw 0: a club figure or former player predicts promotion, otherwise
/// intense media speculation (or in the nation); draw 1: the media (or the nation's media) predict a successful bid;
/// other: the media (or the nationality's media) are convinced the good form continues to promotion.
/// Original: part of `Media::write_team_media_story_news_text` (0x74d023..0x74d34f).
pub(crate) unsafe fn team_text_promotion_push(s: &mut TeamText) {
    s.piece("promotion push (0x5f)");
    covered!("sx01_1 team text promotion push");
    let (cg, cs, kg, ks) = (s.cg(), s.cs(), s.kg(), s.ks());
    match s.draw {
        0 => {
            if team_text_person(s, |s, job, jg| {
                let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
                team_text!(s, 0xa51988, pg, pg, jg, jg, cg, cg, kg, kg, ps, job, pn, cs, ks)
            }, |s| {
                let pn = s.pname();
                team_text!(s, 0xa518bc, cg, cg, kg, kg, pn, cs, ks)
            }) {
                return;
            }
            if s.home {
                team_text!(s, 0xa51804, cg, cg, cs);
            } else {
                let (ng, ns) = (s.ng(), s.ns());
                team_text!(s, 0xa51730, ng, ng, cg, cg, ns, cs);
            }
        }
        1 => {
            if s.home {
                team_text!(s, 0xa51b50, cg, cg, kg, kg, cs, ks);
            } else {
                let (ng, ns) = (s.ng(), s.ns());
                team_text!(s, 0xa51a78, ng, ng, cg, cg, kg, kg, ns, cs, ks);
            }
        }
        _ => {
            let (kgl, kn) = (s.kgl(), s.kn());
            if s.home {
                team_text!(s, 0xa51d10, cg, cg, kgl, kgl, cs, kn);
            } else {
                let adj = s.adjective(0x1c);
                team_text!(s, 0xa51c0c, 0x64, 0x64, cg, cg, kgl, kgl, adj, cs, kn);
            }
        }
    }
}

/// Kind 0x60: the club is climbing away from relegation. Draw 0: a club figure or former player predicts the escape,
/// otherwise intense media speculation (or in the nation); draw 1: the media (or the nation's media) predict a
/// successful escape; other: the media (or the nationality's media) are convinced the good form continues to safety.
/// Original: part of `Media::write_team_media_story_news_text` (0x74d34f..0x74d67e).
pub(crate) unsafe fn team_text_escaping_relegation(s: &mut TeamText) {
    s.piece("escaping relegation (0x60)");
    covered!("sx01_1 team text escaping relegation");
    let (cg, cs, kg, ks) = (s.cg(), s.cs(), s.kg(), s.ks());
    match s.draw {
        0 => {
            if team_text_person(s, |s, job, jg| {
                let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
                team_text!(s, 0xa512a4, pg, pg, jg, jg, cg, cg, kg, kg, ps, job, pn, cs, ks)
            }, |s| {
                let pn = s.pname();
                team_text!(s, 0xa511c4, cg, cg, kg, kg, pn, cs, ks)
            }) {
                return;
            }
            if s.home {
                team_text!(s, 0xa51128, cg, cg, cs);
            } else {
                let (ng, ns) = (s.ng(), s.ns());
                team_text!(s, 0xa51070, ng, ng, cg, cg, ns, cs);
            }
        }
        1 => {
            if s.home {
                team_text!(s, 0xa51484, cg, cg, kg, kg, cs, ks);
            } else {
                let (ng, ns) = (s.ng(), s.ns());
                team_text!(s, 0xa513a8, ng, ng, cg, cg, kg, kg, ns, cs, ks);
            }
        }
        _ => {
            let (kgl, kn) = (s.kgl(), s.kn());
            if s.home {
                team_text!(s, 0xa5164c, cg, cg, kgl, kgl, cs, kn);
            } else {
                let adj = s.adjective(0x1c);
                team_text!(s, 0xa51544, 0x64, 0x64, cg, cg, kgl, kgl, adj, cs, kn);
            }
        }
    }
}

/// Kind 0x42: the club is not considered a contender (the reigning champions when "last placed" is set). Draw 0: a
/// club figure doubts their ability to retain or win the title, a former player writes off their chances, otherwise
/// several national (or nationality's) newspapers write them off; other draws: sections of the media (or the
/// nationality's media) do not consider them contenders.
/// Original: part of `Media::write_team_media_story_news_text` (0x74d67e..0x74db17).
pub(crate) unsafe fn team_text_not_contenders(s: &mut TeamText) {
    s.piece("not contenders (0x42)");
    covered!("sx01_1 team text not contenders");
    let (cg, cs, kg, ks, kgl, kn) = (s.cg(), s.cs(), s.kg(), s.ks(), s.kgl(), s.kn());
    let latest = s.latest != 0;
    if s.draw != 0 {
        if s.home {
            team_text!(s, if latest { 0xa50fac } else { 0xa50efc }, cg, cg, kgl, kgl, cs, kn);
        } else {
            let adj = s.adjective(0x1c);
            team_text!(s, if latest { 0xa50e18 } else { 0xa50d44 }, cg, cg, kgl, kgl, 0x64, 0x64, cs, kn, adj);
        }
        return;
    }
    if team_text_person(s, |s, job, jg| {
        let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
        team_text!(s, if latest { 0xa50c58 } else { 0xa50b70 }, pg, pg, jg, jg, cg, cg, kg, kg, ps, job, pn, cs, ks)
    }, |s| {
        let pn = s.pname();
        team_text!(s, 0xa50ab8, cg, cg, kg, kg, pn, cs, ks)
    }) {
        return;
    }
    if s.home {
        team_text!(s, if latest { 0xa50a0c } else { 0xa5095c }, cg, cg, kgl, kgl, cs, kn);
    } else {
        let adj = s.adjective(0x1b);
        team_text!(s, if latest { 0xa50898 } else { 0xa507cc }, 0x64, 0x64, cg, cg, kgl, kgl, adj, cs, kn);
    }
}

/// Kind 0x43: the club is called boring. Draw 0: a club figure calls them one of the least adventurous sides, a former
/// player the most boring, otherwise the media (or the nationality's media) write them off as a boring mid-table side
/// under the manager; draw 1: their performances written off as mediocre by the press (or the nationality's press);
/// other: a former manager of the club labels them dull (in the nation, abroad; the adjective is fetched there too).
/// Original: part of `Media::write_team_media_story_news_text` (0x74db17..0x74de5b).
pub(crate) unsafe fn team_text_boring(s: &mut TeamText) {
    s.piece("boring (0x43)");
    covered!("sx01_1 team text boring");
    let (cg, cs, kg, ks) = (s.cg(), s.cs(), s.kg(), s.ks());
    match s.draw {
        0 => {
            if team_text_person(s, |s, job, jg| {
                let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
                team_text!(s, 0xa50330, pg, pg, jg, jg, cg, cg, kg, kg, ps, job, pn, cs, ks)
            }, |s| {
                let pn = s.pname();
                team_text!(s, 0xa50268, cg, cg, kg, kg, pn, cs, ks)
            }) {
                return;
            }
            let mn = s.mname();
            if s.home {
                team_text!(s, 0xa501c8, cg, cg, 0x64, cs, mn);
            } else {
                let adj = s.adjective(0x1c);
                team_text!(s, 0xa50108, cg, cg, 0x64, 0x64, 0x64, cs, adj, mn);
            }
        }
        1 => {
            let (kgl, kn) = (s.kgl(), s.kn());
            if s.home {
                team_text!(s, 0xa50528, cg, cg, kgl, kgl, cs, kn);
            } else {
                let adj = s.adjective(0x1c);
                team_text!(s, 0xa50430, cg, cg, 0x64, 0x64, kgl, kgl, cs, adj, kn);
            }
        }
        _ => {
            if s.home {
                team_text!(s, 0xa506f4, cg, cg, cs);
            } else {
                s.adjective(0x1c); // fetched but not used by the text
                let (ng, ns) = (s.ng(), s.ns());
                team_text!(s, 0xa50600, ng, ng, cg, cg, ns, cs);
            }
        }
    }
}

/// Kind 0x44: the national team is not a contender for the tournament (the holders when "last placed" is set), with
/// the hosts: the club's nation hosting ("hosts", "on their own soil"), two hosts (`host_b` set) or one. Draw 0: a
/// club figure or a former international writes off their chances of retaining (holders) or winning/challenging,
/// otherwise several national newspapers; other draws: the media do not consider them contenders.
/// Original: part of `Media::write_team_media_story_news_text` (0x74de5b..0x74ecc3).
pub(crate) unsafe fn team_text_tournament_outsiders(s: &mut TeamText) {
    s.piece("tournament outsiders (0x44)");
    covered!("sx01_1 team text tournament outsiders");
    let (cg, cs, kgl, kn) = (s.cg(), s.cs(), s.kgl(), s.kn());
    let latest = s.latest != 0;
    let hosting = s.hosting();
    let two = s.host_b > -1;
    if s.draw != 0 {
        if hosting {
            team_text!(s, if latest { 0xa4fe70 } else { 0xa4fc1c }, cg, cg, kgl, kgl, cs, kn);
        } else if two {
            let (ag, as_, bg, bs) = (s.ag(), s.as_(), s.bg(), s.bs());
            team_text!(s, if latest { 0xa50004 } else { 0xa4fd80 }, cg, cg, kgl, kgl, ag, ag, bg, bg, cs, kn, as_, bs);
        } else {
            let (ag, as_) = (s.ag(), s.as_());
            team_text!(s, if latest { 0xa4ff2c } else { 0xa4fcc0 }, cg, cg, kgl, kgl, ag, ag, cs, kn, as_);
        }
        return;
    }
    // draw 0: (club figure, former international, newspapers) by retaining/winning and the hosts
    let (expert, former, papers) = match (latest, hosting, two) {
        (true, true, _) => (0xa4f5b4, 0xa4f4f4, 0xa4f44c),
        (true, false, true) => (0xa4fb00, 0xa4fa00, 0xa4f918),
        (true, false, false) => (0xa4f828, 0xa4f750, 0xa4f690),
        (false, true, _) => (0xa4edd8, 0xa4ed18, 0xa4ec68),
        (false, false, true) => (0xa4f334, 0xa4f234, 0xa4f148),
        (false, false, false) => (0xa4f050, 0xa4ef7c, 0xa4eeb8),
    };
    if hosting {
        if team_text_person(s, |s, job, jg| {
            let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
            team_text!(s, expert, pg, pg, jg, jg, cg, cg, kgl, kgl, ps, job, pn, cs, kn)
        }, |s| {
            let pn = s.pname();
            team_text!(s, former, cg, cg, kgl, kgl, pn, cs, kn)
        }) {
            return;
        }
        team_text!(s, papers, cg, cg, kgl, kgl, cs, kn);
    } else if two {
        let (ag, as_, bg, bs) = (s.ag(), s.as_(), s.bg(), s.bs());
        if team_text_person(s, |s, job, jg| {
            let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
            team_text!(s, expert, pg, pg, jg, jg, cg, cg, kgl, kgl, ag, ag, bg, bg, ps, job, pn, cs, kn, as_, bs)
        }, |s| {
            let pn = s.pname();
            team_text!(s, former, cg, cg, kgl, kgl, ag, ag, bg, bg, pn, cs, kn, as_, bs)
        }) {
            return;
        }
        team_text!(s, papers, cg, cg, kgl, kgl, ag, ag, bg, bg, cs, kn, as_, bs);
    } else {
        let (ag, as_) = (s.ag(), s.as_());
        if team_text_person(s, |s, job, jg| {
            let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
            team_text!(s, expert, pg, pg, jg, jg, cg, cg, kgl, kgl, ag, ag, ps, job, pn, cs, kn, as_)
        }, |s| {
            let pn = s.pname();
            team_text!(s, former, cg, cg, kgl, kgl, ag, ag, pn, cs, kn, as_)
        }) {
            return;
        }
        team_text!(s, papers, cg, cg, kgl, kgl, ag, ag, cs, kn, as_);
    }
}

/// Kind 0x5a: the national team is tipped for the tournament. Other draws: the campaign is set to end in glory
/// according to the outlet (holders: "again", the hosts "a combination of home advantage"; otherwise by the hosts:
/// the club's nation as host, two hosts or one); draw 1: touted as likely (holders, by the hosts) or potential winners;
/// draw 0: a club figure, a former international or the media claim an excellent chance of retaining (holders) or
/// winning, by the hosts.
/// Original: part of `Media::write_team_media_story_news_text` (0x74ecc3..0x74fd3a).
pub(crate) unsafe fn team_text_tournament_favourites(s: &mut TeamText) {
    s.piece("tournament favourites (0x5a)");
    covered!("sx01_1 team text tournament favourites");
    let (cg, cs, kg, ks, kgl, kn) = (s.cg(), s.cs(), s.kg(), s.ks(), s.kgl(), s.kn());
    let latest = s.latest != 0;
    let hosting = s.hosting();
    let two = s.host_b > -1;
    let (om, outlet) = (s.om(), s.outlet_name());
    match s.draw {
        0 => {
            // (club figure, former international, media) and whether the competition is named in full
            let (expert, former, media) = match (latest, hosting, two) {
                (true, true, _) => (0xa4da4c, 0xa4d984, 0xa4d8e0),
                (true, false, true) => (0xa4dff4, 0xa4dedc, 0xa4ddec),
                (true, false, false) => (0xa4dce4, 0xa4dbf4, 0xa4db2c),
                (false, true, _) => (0xa4d214, 0xa4d150, 0xa4d0ac),
                (false, false, true) => (0xa4d7b0, 0xa4d698, 0xa4d5ac),
                (false, false, false) => (0xa4d4a4, 0xa4d3b8, 0xa4d2f4),
            };
            if hosting {
                if team_text_person(s, |s, job, jg| {
                    let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
                    team_text!(s, expert, pg, pg, jg, jg, cg, cg, kgl, kgl, ps, job, pn, cs, kn)
                }, |s| {
                    let pn = s.pname();
                    team_text!(s, former, cg, cg, kgl, kgl, pn, cs, kn)
                }) {
                    return;
                }
                team_text!(s, media, cg, cg, kg, kg, cs, ks);
            } else if two {
                let (ag, as_, bg, bs) = (s.ag(), s.as_(), s.bg(), s.bs());
                if team_text_person(s, |s, job, jg| {
                    let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
                    team_text!(s, expert, pg, pg, jg, jg, cg, cg, kg, kg, ag, ag, bg, bg, ps, job, pn, cs, ks, as_, bs)
                }, |s| {
                    let pn = s.pname();
                    team_text!(s, former, cg, cg, kg, kg, ag, ag, bg, bg, pn, cs, ks, as_, bs)
                }) {
                    return;
                }
                team_text!(s, media, cg, cg, kg, kg, ag, ag, bg, bg, cs, ks, as_, bs);
            } else {
                let (ag, as_) = (s.ag(), s.as_());
                if team_text_person(s, |s, job, jg| {
                    let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
                    team_text!(s, expert, pg, pg, jg, jg, cg, cg, kg, kg, ag, ag, ps, job, pn, cs, ks, as_)
                }, |s| {
                    let pn = s.pname();
                    team_text!(s, former, cg, cg, kg, kg, ag, ag, pn, cs, ks, as_)
                }) {
                    return;
                }
                team_text!(s, media, cg, cg, kg, kg, ag, ag, cs, ks, as_);
            }
        }
        1 => {
            if !latest {
                team_text!(s, if hosting { 0xa4e128 } else { 0xa4e1b8 }, cg, cg, kg, kg, cs, ks);
            } else if hosting {
                team_text!(s, 0xa4e23c, cg, cg, kg, kg, cg, cg, cs, ks, cs);
            } else if two {
                let (ag, as_, bg, bs) = (s.ag(), s.as_(), s.bg(), s.bs());
                team_text!(s, 0xa4e440, cg, cg, kg, kg, cg, cg, ag, ag, bg, bg, cs, ks, cs, as_, bs);
            } else {
                let (ag, as_) = (s.ag(), s.as_());
                team_text!(s, 0xa4e32c, cg, cg, kg, kg, cg, cg, ag, ag, cs, ks, cs, as_);
            }
        }
        _ => {
            if latest {
                team_text!(s, if hosting { 0xa4e9bc } else { 0xa4eb10 }, cg, cg, kgl, kgl, om, om, cg, cg, cs, kn, outlet, cs);
            } else if hosting {
                team_text!(s, 0xa4e57c, cg, cg, kgl, kgl, om, om, cs, kn, outlet);
            } else if two {
                let (ag, as_, bg, bs) = (s.ag(), s.as_(), s.bg(), s.bs());
                team_text!(s, 0xa4e824, cg, cg, kgl, kgl, ag, ag, bg, bg, om, om, cg, cg, cs, kn, as_, bs, outlet, cs);
            } else {
                let (ag, as_) = (s.ag(), s.as_());
                team_text!(s, 0xa4e6b4, cg, cg, kgl, kgl, ag, ag, om, om, cg, cg, cs, kn, as_, outlet, cs);
            }
        }
    }
}

/// Kind 0x5c: the club is tipped for its continental competition. Other draws: the outlet says the campaign will end
/// in glory and bring the trophy back to the nation ("yet again" for the holders); draw 1: touted as likely (holders)
/// or potential winners by the media (or the nationality's media); draw 0: a club figure, a former player or the
/// media (at home, or in the nation) say they are equipped to retain or win it. Then, with the match won, a sentence
/// on it is appended (`team_text_continental_match`).
/// Original: part of `Media::write_team_media_story_news_text` (0x74fd3a..0x750377).
pub(crate) unsafe fn team_text_continental_favourites(s: &mut TeamText) {
    s.piece("continental favourites (0x5c)");
    covered!("sx01_1 team text continental favourites");
    let (cg, cs, kg, ks) = (s.cg(), s.cs(), s.kg(), s.ks());
    let latest = s.latest != 0;
    match s.draw {
        0 => {
            if !team_text_person(s, |s, job, jg| {
                let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
                team_text!(s, if latest { 0xa4ca14 } else { 0xa4c940 }, pg, pg, jg, jg, cg, cg, kg, kg, ps, job, pn, cs, ks)
            }, |s| {
                let pn = s.pname();
                team_text!(s, if latest { 0xa4c884 } else { 0xa4c7cc }, cg, cg, kg, kg, pn, cs, ks)
            }) {
                if s.home {
                    team_text!(s, if latest { 0xa4c730 } else { 0xa4c694 }, cg, cg, kg, kg, cs, ks);
                } else {
                    let (ng, ns) = (s.ng(), s.ns());
                    team_text!(s, if latest { 0xa4c5dc } else { 0xa4c524 }, ng, ng, cg, cg, kg, kg, ns, cs, ks);
                }
            }
        }
        1 => {
            if s.home {
                team_text!(s, if latest { 0xa4cd04 } else { 0xa4cc80 }, cg, cg, kg, kg, cs, ks);
            } else {
                let adj = s.adjective(0x1c);
                team_text!(s, if latest { 0xa4cb94 } else { 0xa4caec }, cg, cg, kg, kg, 0x64, 0x64, cs, ks, adj);
            }
        }
        _ => {
            let (kgl, kn, ng, ns, om, outlet) = (s.kgl(), s.kn(), s.ng(), s.ns(), s.om(), s.outlet_name());
            team_text!(s, if latest { 0xa4cf38 } else { 0xa4cdd0 }, cg, cg, kgl, kgl, om, om, cg, cg, ng, ng, cs, kn, outlet, cs, ns);
        }
    }
    team_text_continental_match(s);
}

/// Kind 0x5b: the club spent big (the extra word is the amount, `Cash::get_display_amount` and `cash_format_money`).
/// Draw 0: after spending (on players such as the person) they are expected to retain (holders) or challenge for the
/// title; draw 1: the supporters expect immediate success (the manager bringing in players such as the person);
/// other: the media (or the nation's media; the adjective is fetched but not used) expect them to challenge on all
/// fronts.
/// Original: part of `Media::write_team_media_story_news_text` (0x7506f7..0x750ad1).
pub(crate) unsafe fn team_text_big_spenders(s: &mut TeamText) {
    s.piece("big spenders (0x5b)");
    covered!("sx01_1 team text big spenders");
    let cash = s.extra;
    let amount = exe::cash_get_display_amount(&cash, 6);
    exe::cash_format_money(s.money.as_mut_ptr() as usize, 0x32, amount, 6);
    let (cg, cs, money, pn) = (s.cg(), s.cs(), s.money.as_ptr() as usize, s.pname());
    let with = s.person > -1;
    match s.draw {
        0 => {
            let (kgl, kn) = (s.kgl(), s.kn());
            let latest = s.latest != 0;
            if with {
                team_text!(s, if latest { 0xa4b8d0 } else { 0xa4b730 }, cg, cg, kgl, kgl, money, pn, cs, kn);
            } else {
                team_text!(s, if latest { 0xa4b818 } else { 0xa4b674 }, cg, cg, kgl, kgl, money, cs, kn);
            }
        }
        1 => {
            let mn = s.mname();
            if with {
                team_text!(s, 0xa4ba4c, cg, cg, cs, mn, money, pn);
            } else {
                team_text!(s, 0xa4b9b8, cg, cg, cs, money);
            }
        }
        _ => {
            if s.home {
                if with {
                    team_text!(s, 0xa4bdd4, cg, cg, cs, money, pn);
                } else {
                    team_text!(s, 0xa4bd1c, cg, cg, cs, money);
                }
            } else {
                s.adjective(0x1c); // fetched but not used by the text
                let (ng, ns) = (s.ng(), s.ns());
                if with {
                    team_text!(s, 0xa4bc20, ng, ng, cg, cg, ns, cs, money, pn);
                } else {
                    team_text!(s, 0xa4bb4c, ng, ng, cg, cg, ns, cs, money);
                }
            }
        }
    }
}

/// Kind 0x52: the striker (the person) is starved of service. Draw 0: the club accused by the media (or the
/// nationality's media) of not creating chances for him; draw 1: a media pundit (or one in the nation) accuses the
/// midfield; other: a (nationality's) newspaper article says he will struggle for goals.
/// Original: part of `Media::write_team_media_story_news_text` (0x750ad1..0x750cb5).
pub(crate) unsafe fn team_text_striker_starved(s: &mut TeamText) {
    s.piece("striker starved (0x52)");
    covered!("sx01_1 team text striker starved");
    let (cg, cs, pn, psh) = (s.cg(), s.cs(), s.pname(), s.pshort());
    match s.draw {
        0 => {
            if s.home {
                team_text!(s, 0xa4b068, cg, cg, cs, pn);
            } else {
                let adj = s.adjective(0x1c);
                team_text!(s, 0xa4af98, cg, cg, 0x64, 0x64, cs, adj, pn);
            }
        }
        1 => {
            if s.home {
                team_text!(s, 0xa4b254, cg, cg, cs, pn, psh);
            } else {
                let (ng, ns) = (s.ng(), s.ns());
                team_text!(s, 0xa4b114, ng, ng, cg, cg, ns, cs, pn, psh);
            }
        }
        _ => {
            if s.home {
                team_text!(s, 0xa4b508, cg, cg, pn, cs, psh);
            } else {
                let adj = s.adjective(0x1e);
                team_text!(s, 0xa4b378, cg, cg, 0x64, 0x64, pn, cs, adj, psh);
            }
        }
    }
}

/// Kind 0x3e: the club's slump continues. Draw 0: deep in the relegation mire, the media (or the nationality's media)
/// doubt they stay up; draw 1: a (nationality's) media pundit says it will take a miracle; other: a pundit says they
/// play as if relegation were a foregone conclusion.
/// Original: part of `Media::write_team_media_story_news_text` (0x750cb5..0x750ec2).
pub(crate) unsafe fn team_text_relegation_slump(s: &mut TeamText) {
    s.piece("relegation slump (0x3e)");
    covered!("sx01_1 team text relegation slump");
    let (cg, cs, kg, ks) = (s.cg(), s.cs(), s.kg(), s.ks());
    match s.draw {
        0 => {
            if s.home {
                team_text!(s, 0xa4abc4, cg, cg, kg, kg, cs, ks);
            } else {
                let adj = s.adjective(0x1c);
                team_text!(s, 0xa4aa9c, cg, cg, kg, kg, 0x64, 0x64, cs, ks, adj);
            }
        }
        1 => {
            if s.home {
                team_text!(s, 0xa4adc8, cg, cg, kg, kg, cs, ks);
            } else {
                let adj = s.adjective(0x1f);
                team_text!(s, 0xa4accc, 0x64, 0x64, cg, cg, kg, kg, adj, cs, ks);
            }
        }
        _ => team_text!(s, 0xa4aea0, cg, cg, kg, kg, cs, ks),
    }
}

/// Kind 0x5e: the club keeps on winning. Draw 0: the press (or the nationality's press) run out of superlatives (for
/// the champions when "last placed"); draw 1: the supporters hope for the title or honours, phone-ins praise the
/// manager; draw 2: respected pundits (or the nation's pundits) predict a season of glory; other: the media (or the
/// nationality's media) say nothing can stop them in their bid for another (or a) successful season.
/// Original: part of `Media::write_team_media_story_news_text` (0x750ec2..0x7512a2).
pub(crate) unsafe fn team_text_winning_ways(s: &mut TeamText) {
    s.piece("winning ways (0x5e)");
    covered!("sx01_1 team text winning ways");
    let (cg, cs, kgl, kn) = (s.cg(), s.cs(), s.kgl(), s.kn());
    let latest = s.latest != 0;
    match s.draw {
        0 => {
            if s.home {
                team_text!(s, if latest { 0xa4a2d0 } else { 0xa4a20c }, cg, cg, kgl, kgl, cs, kn);
            } else {
                let adj = s.adjective(0x1c);
                team_text!(s, if latest { 0xa4a114 } else { 0xa4a02c }, 0x64, 0x64, cg, cg, kgl, kgl, adj, cs, kn);
            }
        }
        1 => {
            let mn = s.mname();
            team_text!(s, if latest { 0xa4a4ec } else { 0xa4a3ac }, cg, cg, kgl, kgl, 0x64, cs, kn, mn);
        }
        2 => {
            if s.home {
                team_text!(s, 0xa4a714, cg, cg, kgl, kgl, cs, kn);
            } else {
                let (ng, ns) = (s.ng(), s.ns());
                team_text!(s, 0xa4a638, cg, cg, kgl, kgl, ng, ng, cs, kn, ns);
            }
        }
        _ => {
            if s.home {
                team_text!(s, if latest { 0xa4a9fc } else { 0xa4a960 }, cg, cg, cs);
            } else {
                let adj = s.adjective(0x1c);
                team_text!(s, if latest { 0xa4a898 } else { 0xa4a7dc }, cg, cg, 0x64, 0x64, cs, adj);
            }
        }
    }
}

/// Kind 0x3c: the supporters are losing patience. Draw 0: murmurs of discontent on the terraces; draw 1: a supporters'
/// club spokesman says the fans are losing patience; other: an opinion poll in a local (or a nationality's) paper.
/// Original: part of `Media::write_team_media_story_news_text` (0x7512a2..0x7513a7).
pub(crate) unsafe fn team_text_losing_patience(s: &mut TeamText) {
    s.piece("losing patience (0x3c)");
    covered!("sx01_1 team text losing patience");
    let (cg, cs) = (s.cg(), s.cs());
    match s.draw {
        0 => team_text!(s, 0xa49c44, cg, cg, cs),
        1 => team_text!(s, 0xa49cec, cg, cg, cs),
        _ => {
            if s.home {
                team_text!(s, 0xa49f30, cg, cg, cs);
            } else {
                let adj = s.adjective(0x17);
                team_text!(s, 0xa49e14, cg, cg, 0x64, 0x64, cs, adj);
            }
        }
    }
}

/// Kind 0x3d: the supporters' fury at the match (needs the match; the score high-low). With a round code in the match
/// record (+0xc or +0xe), the round's label (`comp_util_format_comp_stage_round_label` of the record's competition,
/// 0xc8; "Friendly" and "Reserve" get a lower-case first letter) and its gender (`comp_util_get_label_gender`) go into
/// the sentence. By the draw: 0, boos and jeers towards the end; 1, the outlet reported an angry demonstration; 2,
/// furious fans according to the outlet; other, the supporters vented their feelings; each for a draw or a defeat.
/// After a draw, the shoot-out sentence is appended (`team_text_shootout`).
/// Original: part of `Media::write_team_media_story_news_text` (0x7513a7..0x751ce8).
pub(crate) unsafe fn team_text_supporters_fury(s: &mut TeamText) {
    s.piece("supporters fury (0x3d)");
    covered!("sx01_1 team text supporters fury");
    s.score_high_low();
    let rec = s.record.as_ptr() as usize;
    let (cg, cs, ogl, on, sc, om, outlet) = (s.cg(), s.cs(), s.ogl(), s.on(), s.score_text(), s.om(), s.outlet_name());
    let drawn = s.gf() == s.ga();
    if read_i16(rec + club_match_record::ROUND_PREFIX) != 0 || read_i16(rec + club_match_record::ROUND_NAME) != 0 {
        covered!("sx01_1 team text supporters fury round");
        // the record's +8 indexes the competition table here
        let comp = read_usize(G_CLUB_COMP_TABLE).wrapping_add((read_i32(rec + club_match_record::FIXTURE_ID) as usize).wrapping_mul(NEWS_COMP_SIZE));
        let (r1, r2) = (read_u32(rec + club_match_record::ROUND_PREFIX), read_u32(rec + club_match_record::ROUND_NAME));
        exe::comp_util_format_comp_stage_round_label(comp, r1, r2, 1, s.stage.as_mut_ptr(), 0xc8);
        let st = core::ffi::CStr::from_ptr(s.stage.as_ptr() as *const core::ffi::c_char).to_bytes();
        if st == b"Friendly" {
            s.stage[0] = b'f';
        } else if st == b"Reserve" {
            s.stage[0] = b'r';
        }
        let sg = exe::comp_util_get_label_gender(0, r1, r2, 1) as i8 as i32;
        let stage = s.stage.as_ptr() as usize;
        match s.draw {
            0 if drawn => team_text!(s, 0xa48ec4, 0x64, sg, sg, ogl, ogl, cg, cg, sc, stage, on, cs),
            0 => return team_text!(s, 0xa48dd4, 0x64, sg, sg, ogl, ogl, cg, cg, sc, stage, on, cs),
            1 if drawn => team_text!(s, 0xa490bc, om, om, cg, cg, sg, sg, ogl, ogl, outlet, cs, sc, stage, on),
            1 => return team_text!(s, 0xa48fa8, om, om, cg, cg, sg, sg, ogl, ogl, outlet, cs, sc, stage, on),
            2 if drawn => team_text!(s, 0xa492cc, cg, cg, sg, sg, ogl, ogl, om, om, cs, sc, stage, on, outlet),
            2 => return team_text!(s, 0xa491c4, cg, cg, sg, sg, ogl, ogl, om, om, cs, sc, stage, on, outlet),
            _ if drawn => team_text!(s, 0xa494b4, cg, cg, sg, sg, ogl, ogl, cs, sc, stage, on),
            _ => return team_text!(s, 0xa493c8, cg, cg, sg, sg, ogl, ogl, cs, sc, stage, on),
        }
    } else {
        match s.draw {
            0 if drawn => team_text!(s, 0xa49664, 0x64, ogl, ogl, cg, cg, sc, on, cs),
            0 => return team_text!(s, 0xa49594, 0x64, ogl, ogl, cg, cg, sc, on, cs),
            1 if drawn => team_text!(s, 0xa4981c, om, om, cg, cg, ogl, ogl, outlet, cs, sc, on),
            1 => return team_text!(s, 0xa49728, om, om, cg, cg, ogl, ogl, outlet, cs, sc, on),
            2 if drawn => team_text!(s, 0xa499e0, cg, cg, ogl, ogl, om, om, cs, sc, on, outlet),
            2 => return team_text!(s, 0xa49904, cg, cg, ogl, ogl, om, om, cs, sc, on, outlet),
            _ if drawn => team_text!(s, 0xa49b80, cg, cg, ogl, ogl, cs, sc, on),
            _ => return team_text!(s, 0xa49abc, cg, cg, ogl, ogl, cs, sc, on),
        }
    }
    team_text_shootout(s);
}

/// Kind 0x63: the club's title credentials. Draw 0: intense media speculation (or in the nation) whether they can
/// keep their form and retain the division (holders) or mount a realistic title challenge; draw 1: the newspapers
/// want to know whether you (the manager on screen), the manager, or (abroad) the manager believes the club can live
/// up to the tag; other: media opinion is divided (or in the nation) whether the holders (or the club) can mount a
/// serious challenge.
/// Original: part of `Media::write_team_media_story_news_text` (0x751ce8..0x752015).
pub(crate) unsafe fn team_text_title_credentials(s: &mut TeamText) {
    s.piece("title credentials (0x63)");
    covered!("sx01_1 team text title credentials");
    let (cg, cs) = (s.cg(), s.cs());
    let latest = s.latest != 0;
    match s.draw {
        0 => {
            let (kgl, kn) = (s.kgl(), s.kn());
            if s.home {
                if latest {
                    team_text!(s, 0xa48804, cg, cg, kgl, kgl, cs, kn);
                } else {
                    team_text!(s, 0xa48768, cg, cg, cs);
                }
            } else {
                let (ng, ns) = (s.ng(), s.ns());
                if latest {
                    team_text!(s, 0xa48688, ng, ng, cg, cg, kgl, kgl, ns, cs, kn);
                } else {
                    team_text!(s, 0xa485d0, ng, ng, cg, cg, ns, cs);
                }
            }
        }
        1 => {
            let mn = s.mname();
            if s.on_screen {
                team_text!(s, 0xa48a84, cg, cg, cs);
            } else if s.home {
                team_text!(s, 0xa489b8, cg, cg, cs, mn);
            } else {
                let adj = s.adjective(0x1b);
                team_text!(s, 0xa488c8, 0x64, 0x64, cg, cg, adj, cs, mn);
            }
        }
        _ => {
            if s.home {
                team_text!(s, if latest { 0xa48d30 } else { 0xa48c94 }, cg, cg, cs);
            } else {
                let (ng, ns) = (s.ng(), s.ns());
                team_text!(s, if latest { 0xa48bd4 } else { 0xa48b1c }, ng, ng, cg, cg, ns, cs);
            }
        }
    }
}

/// Kind 0x61: the club as title outsiders. Draw 0: intense media speculation (or in the nation) about an unlikely
/// challenge; draw 1: the newspapers want to know whether you, the manager, or (abroad) the manager believes the
/// side has what it takes; other: the media (or the nationality's media) are dubious.
/// Original: part of `Media::write_team_media_story_news_text` (0x752015..0x752296).
pub(crate) unsafe fn team_text_title_outsiders(s: &mut TeamText) {
    s.piece("title outsiders (0x61)");
    covered!("sx01_1 team text title outsiders");
    let (cg, cs) = (s.cg(), s.cs());
    match s.draw {
        0 => {
            if s.home {
                team_text!(s, 0xa480ac, cg, cg, cs);
            } else {
                let (ng, ns) = (s.ng(), s.ns());
                team_text!(s, 0xa47ff4, ng, ng, cg, cg, ns, cs);
            }
        }
        1 => {
            let mn = s.mname();
            if s.on_screen {
                team_text!(s, 0xa483bc, cg, cg, cs);
            } else if s.home {
                team_text!(s, 0xa482ec, cg, cg, cs, mn);
            } else {
                let adj = s.adjective(0x1b);
                team_text!(s, 0xa48148, 0x64, 0x64, cg, cg, adj, cs, mn);
            }
        }
        _ => {
            if s.home {
                team_text!(s, 0xa48528, cg, cg, cs);
            } else {
                let adj = s.adjective(0x1c);
                team_text!(s, 0xa48460, 0x64, 0x64, cg, cg, adj, cs);
            }
        }
    }
}

/// Kind 0x5d: the club as title favourites (to retain it when "last placed"). Draw 0: a club figure predicts it, a
/// former player claims it, otherwise several national (or nationality's) newspapers tip them; other draws: they are
/// considered favourites (by many inside the nationality's media abroad).
/// Original: part of `Media::write_team_media_story_news_text` (0x752296..0x75276e).
pub(crate) unsafe fn team_text_title_favourites(s: &mut TeamText) {
    s.piece("title favourites (0x5d)");
    covered!("sx01_1 team text title favourites");
    let (cg, cs, kg, ks, kgl, kn) = (s.cg(), s.cs(), s.kg(), s.ks(), s.kgl(), s.kn());
    let latest = s.latest != 0;
    if s.draw != 0 {
        if s.home {
            team_text!(s, if latest { 0xa47f58 } else { 0xa47e9c }, cg, cg, kgl, kgl, cs, kn);
        } else {
            let adj = s.adjective(0x1c);
            team_text!(s, if latest { 0xa47dbc } else { 0xa47cdc }, cg, cg, 0x64, 0x64, kgl, kgl, cs, adj, kn);
        }
        return;
    }
    if team_text_person(s, |s, job, jg| {
        let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
        team_text!(s, if latest { 0xa47bf8 } else { 0xa47b0c }, pg, pg, jg, jg, cg, cg, kg, kg, ps, job, pn, cs, ks)
    }, |s| {
        let pn = s.pname();
        team_text!(s, if latest { 0xa47a48 } else { 0xa47980 }, cg, cg, kg, kg, pn, cs, ks)
    }) {
        return;
    }
    if s.home {
        team_text!(s, if latest { 0xa478e4 } else { 0xa4784c }, cg, cg, kgl, kgl, cs, kn);
    } else {
        let adj = s.adjective(0x1b);
        team_text!(s, if latest { 0xa47798 } else { 0xa476e8 }, 0x64, 0x64, cg, cg, kgl, kgl, adj, cs, kn);
    }
}

/// Kind 0x62: the club expected to last the pace. Draw 0: a club figure says they will retain (holders) or cannot be
/// stopped from winning the division, a former player claims they cannot be stopped, otherwise intense media
/// speculation (or in the nation) whether they can be stopped; draw 1: their (relentless) winning form convinces the
/// media (or the nationality's media); other: the media (or the nationality's media) are convinced they go on to
/// retain or win it.
/// Original: part of `Media::write_team_media_story_news_text` (0x75276e..0x752cf2).
pub(crate) unsafe fn team_text_title_pace(s: &mut TeamText) {
    s.piece("title pace (0x62)");
    covered!("sx01_1 team text title pace");
    let (cg, cs, kg, ks, kgl, kn) = (s.cg(), s.cs(), s.kg(), s.ks(), s.kgl(), s.kn());
    let latest = s.latest != 0;
    match s.draw {
        0 => {
            if team_text_person(s, |s, job, jg| {
                let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
                team_text!(s, if latest { 0xa46ec8 } else { 0xa46dc8 }, pg, pg, jg, jg, cg, cg, kg, kg, ps, job, pn, cs, ks)
            }, |s| {
                let pn = s.pname();
                team_text!(s, 0xa46cec, cg, cg, kg, kg, pn, cs, ks)
            }) {
                return;
            }
            if s.home {
                team_text!(s, if latest { 0xa46c34 } else { 0xa46b7c }, cg, cg, cs);
            } else {
                let (ng, ns) = (s.ng(), s.ns());
                team_text!(s, if latest { 0xa46aa8 } else { 0xa469d4 }, ng, ng, cg, cg, ns, cs);
            }
        }
        1 => {
            if s.home {
                team_text!(s, if latest { 0xa472a4 } else { 0xa471c4 }, cg, cg, kgl, kgl, cs, kn);
            } else {
                let adj = s.adjective(0x1c);
                team_text!(s, if latest { 0xa470c0 } else { 0xa46fc0 }, cg, cg, 0x64, 0x64, kgl, kgl, cs, adj, kn);
            }
        }
        _ => {
            if s.home {
                team_text!(s, if latest { 0xa47620 } else { 0xa4755c }, cg, cg, kgl, kgl, cs, kn);
            } else {
                let adj = s.adjective(0x1c);
                team_text!(s, if latest { 0xa47470 } else { 0xa47388 }, 0x64, 0x64, cg, cg, kgl, kgl, adj, cs, kn);
            }
        }
    }
}

/// Kind 0x40: the promotion bid stutters. Draw 0: a club figure says they are in danger of blowing their chances, a
/// former player claims it, otherwise intense media speculation; other draws: the media claim the bid for promotion
/// is stuttering to a halt.
/// Original: part of `Media::write_team_media_story_news_text` (0x752cf2..0x752e5c).
pub(crate) unsafe fn team_text_promotion_stutter(s: &mut TeamText) {
    s.piece("promotion stutter (0x40)");
    covered!("sx01_1 team text promotion stutter");
    let (cg, cs) = (s.cg(), s.cs());
    if s.draw != 0 {
        let (kgl, kn) = (s.kgl(), s.kn());
        team_text!(s, 0xa46910, cg, cg, kgl, kgl, cs, kn);
        return;
    }
    if team_text_person(s, |s, job, jg| {
        let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
        team_text!(s, 0xa46824, pg, pg, jg, jg, cg, cg, ps, job, pn, cs)
    }, |s| {
        let pn = s.pname();
        team_text!(s, 0xa46764, cg, cg, pn, cs)
    }) {
        return;
    }
    team_text!(s, 0xa466b8, cg, cg, cs);
}

/// Kind 0x41: the title bid stutters. Draw 0: a club figure says they are feeling the pressure, a former player
/// believes the players feel it, otherwise intense media speculation (or in the nation) that they may blow their
/// chances; draw 1: speculation (or in the nation) that they feel the pressure at the top; other: the media (or the
/// nationality's media) claim the bid to retain (holders) or for the title is stuttering.
/// Original: part of `Media::write_team_media_story_news_text` (0x752e5c..0x75321b).
pub(crate) unsafe fn team_text_title_stutter(s: &mut TeamText) {
    s.piece("title stutter (0x41)");
    covered!("sx01_1 team text title stutter");
    let (cg, cs, kgl, kn) = (s.cg(), s.cs(), s.kgl(), s.kn());
    let latest = s.latest != 0;
    match s.draw {
        0 => {
            if team_text_person(s, |s, job, jg| {
                let (pg, ps, pn) = (s.pg(), s.ps(), s.pname());
                team_text!(s, 0xa46078, pg, pg, jg, jg, cg, cg, ps, job, pn, cs)
            }, |s| {
                let (pn, psh) = (s.pname(), s.pshort());
                team_text!(s, 0xa45f68, cg, cg, pn, cs, psh)
            }) {
                return;
            }
            if s.home {
                team_text!(s, 0xa45ebc, cg, cg, cs);
            } else {
                let (ng, ns) = (s.ng(), s.ns());
                team_text!(s, 0xa45df4, ng, ng, cg, cg, ns, cs);
            }
        }
        1 => {
            if s.home {
                team_text!(s, 0xa4628c, cg, cg, kgl, kgl, cs, kn);
            } else {
                let (ng, ns) = (s.ng(), s.ns());
                team_text!(s, 0xa46180, ng, ng, cg, cg, kgl, kgl, ns, cs, kn);
            }
        }
        _ => {
            if s.home {
                team_text!(s, if latest { 0xa465f8 } else { 0xa4653c }, cg, cg, kgl, kgl, cs, kn);
            } else {
                let adj = s.adjective(0x1c);
                team_text!(s, if latest { 0xa46458 } else { 0xa4637c }, 0x64, 0x64, cg, cg, kgl, kgl, adj, cs, kn);
            }
        }
    }
}

/// Reply 3 to a kind 0x3d story at a club with index % 3 = 0: the supporters' club spokesman (index % 4 = 0) or
/// spokeswoman; otherwise `other` (or, with 0, an empty paragraph by the C runtime).
pub(crate) unsafe fn team_text_reply_ignore(s: &mut TeamText, other: usize) {
    if s.kind == 0x3d && s.club_index % 3 == 0 {
        team_second!(s, if s.club_index % 4 == 0 { 0xa45cb8 } else { 0xa4823c });
    } else if other != 0 {
        team_second!(s, other);
    } else {
        let t = s.second.as_mut_ptr();
        story_crt!(t, 0xad9c64);
    }
}

/// The byte of the person's 79-byte state record that media stories raise (`staff_state::UNREST_LEVEL`).
pub(crate) unsafe fn story_unrest(p: Staff) -> StaffState {
    StaffState(staff_state_entry(p))
}

/// Raises the person's state byte by draw(n) (8 bits, wrapping).
pub(crate) unsafe fn story_raise_unrest(p: Staff, n: i32) {
    let s = story_unrest(p);
    s.set_unrest_level(s.unrest_level().wrapping_add(exe::utils_random(n) as u8));
}

/// Whether the player already answered a story in the media's log (`story_log_entry::PERSON_A` with
/// `story_log_entry::RESPONSE` 2).
pub(crate) unsafe fn story_already_answered(this: usize, player: Staff) -> bool {
    let log = read_usize(this + media_fields::STORY_LOG);
    (0..read_i32(this + media_fields::STORY_LOG_COUNT).max(0) as usize).any(|i| {
        let e = log + i * 0x17; // story_log_entry, 23 bytes
        read_u32(e + story_log_entry::PERSON_A) == read_u32(player.addr()) && read_u8(e + story_log_entry::RESPONSE) == 2
    })
}

/// The player's grievance of a strong or weak reaction: the contract flag 0x100 for a kind-0x13 story, otherwise the
/// event flags 0x400.
pub(crate) unsafe fn story_flag_grievance(s: &StoryEffects) {
    if s.story13 != 0 {
        exe::staff_contract_set_flags(s.contract, 0x100);
    } else {
        exe::staff_contract_apply_event_flags(s.contract, 0x400, 0);
    }
}

/// The player falls out with the manager: he dislikes him (`exe::staff_add_disliked_staff`) and his contract takes the
/// event flags 8.
pub(crate) unsafe fn story_fall_out(s: &StoryEffects, strong: u32) {
    exe::staff_add_disliked_staff(s.player, s.club.manager(), strong);
    exe::staff_contract_apply_event_flags(s.contract, 8, 0);
}

/// The player warms to the manager: he favours him (`exe::staff_add_favoured_staff`) and his contract loses the
/// grievances 8 and 0x2000.
pub(crate) unsafe fn story_make_up(s: &StoryEffects) {
    exe::staff_add_favoured_staff(s.player, s.club.manager(), 0);
    exe::staff_contract_clear_grievances(s.contract, 8);
    exe::staff_contract_clear_grievances(s.contract, 0x2000);
}

pub(crate) unsafe fn story_gratitude(s: &StoryEffects) {
    let f: unsafe extern "thiscall" fn(usize, usize, usize, u32, u32) = core::mem::transmute(FN_MEDIA_QUEUE_PLAYER_GRATITUDE_NEWS);
    f(s.this, s.player.addr(), s.club.addr(), s.kind, 0)
}

pub(crate) unsafe fn story_backing_request(s: &StoryEffects, story: u32) {
    let f: unsafe extern "thiscall" fn(usize, usize, usize, u32, u32) = core::mem::transmute(FN_MEDIA_POST_PLAYER_BACKING_REQUEST_NEWS);
    f(s.this, s.player.addr(), s.club.addr(), story, s.kind)
}

pub(crate) unsafe fn story_criticism_reaction(s: &StoryEffects) {
    let f: unsafe extern "thiscall" fn(usize, usize, usize, u32, u32) = core::mem::transmute(FN_MEDIA_POST_PLAYER_CRITICISM_REACTION_NEWS);
    f(s.this, s.player.addr(), s.club.addr(), s.kind as u16 as i16 as i32 as u32, 2)
}

/// The "club figure, former player or the media" paragraph many kinds share at draw 0: a person of a club with a job
/// (`expert`, his club, job name and name), a former player (`former`) or the fallback. Returns true when it wrote.
pub(crate) unsafe fn team_text_person(s: &mut TeamText, expert: impl FnOnce(&mut TeamText, usize, i32), former: impl FnOnce(&mut TeamText)) -> bool {
    if s.person <= -1 {
        return false;
    }
    if s.person_club > -1 && s.person_job > -1 {
        covered!("sx01_1 team text club figure");
        let (job, jg) = s.job();
        expert(s, job, jg);
        return true;
    }
    if s.caps != 0 {
        covered!("sx01_1 team text former player");
        former(s);
        return true;
    }
    false
}

/// After a kind 0x5c story with a match the club won: the score as "for-against" and, appended to the story, the
/// person's comments came after the win (a person at draw 0), or by (club + draw) % 3: 0, the win in the competition
/// added weight to the claims; 1, the accuracy of the reports was confirmed; other, the win inspired such confidence;
/// each by the score class.
/// Original: part of `Media::write_team_media_story_news_text` (0x750377..0x7506f7).
pub(crate) unsafe fn team_text_continental_match(s: &mut TeamText) {
    if s.has_game == 0 || s.gf() <= s.ga() {
        return;
    }
    covered!("sx01_1 team text continental match");
    let sc = s.score.as_mut_ptr();
    story_crt!(sc, 0x98c114, s.gf(), s.ga()); // "%d-%d"
    let (ogl, on, sc, class) = (s.ogl(), s.on(), s.score_text(), s.score_class() as usize);
    if s.person > -1 && s.draw == 0 {
        let ps = s.pshort();
        team_second!(s, [0xa4c4a0, 0xa4c404, 0xa4c380][class], 0x64, ogl, ogl, ps, on, sc);
    } else {
        match (s.club_index.wrapping_add(s.draw)) % 3 {
            0 => team_second!(s, [0xa4bfd4, 0xa4bf3c, 0xa4beb0][class], ogl, ogl, sc, on),
            1 => team_second!(s, [0xa4c184, 0xa4c0ec, 0xa4c06c][class], ogl, ogl, on, sc),
            _ => team_second!(s, [0xa4c2fc, 0xa4c27c, 0xa4c204][class], ogl, ogl, sc, on),
        }
    }
    append_c_string(s.text.as_mut_ptr() as usize, s.second.as_ptr() as usize);
}

/// After a drawn kind 0x3d match: the shoot-out sentence appended to the story (1 won after a penalty shoot-out, 2 lost
/// on penalties, 3 won after a shoot-out, 4 lost on a shoot-out; nothing otherwise).
/// Original: part of `Media::write_team_media_story_news_text` (0x75148a..0x751c7c).
pub(crate) unsafe fn team_text_shootout(s: &mut TeamText) {
    let tpl = match s.shootout {
        1 => 0xa21e0c,
        2 => 0xa21684,
        3 => 0xa21dc0,
        4 => 0xa21d74,
        _ => return,
    };
    covered!("sx01_1 team text shootout");
    let (cg, cs) = (s.cg(), s.cs());
    team_second!(s, tpl, cg, cg, cs);
    append_c_string(s.text.as_mut_ptr() as usize, s.second.as_ptr() as usize);
}

/// Set when the body used the story text the original never writes (kinds 0x50, 0x51 and 0x3d without a match).
pub(crate) static TEAM_TEXT_UNSET: AtomicBool = AtomicBool::new(false);

/// The f32 constants of `apply_story_effect_flags` that have no name in `rdata_consts.rs` yet (cm0102.exe .rdata).
pub(crate) const STORY_F32_ONE_FIFTEENTH: usize = 0x96d888; // f32 = 1/15

pub(crate) const STORY_F32_ONE_150TH: usize = 0x96d884; // f32 = 1/150

pub(crate) const STORY_F32_30: usize = 0x96d880; // f32 = 30.0

/// `Media::queue_player_gratitude_news(player, club, kind, variant)` (0x732c80, media.cpp, thiscall, ret 0x10).
pub(crate) const FN_MEDIA_QUEUE_PLAYER_GRATITUDE_NEWS: usize = 0x732c80;

/// `Media::post_player_backing_request_news(player, club, kind, story)` (0x743370, media.cpp, thiscall, ret 0x10).
pub(crate) const FN_MEDIA_POST_PLAYER_BACKING_REQUEST_NEWS: usize = 0x743370;

/// `Media::post_player_criticism_reaction_news(player, club, topic, reply)` (0x743a50, media.cpp, thiscall, ret 0x10).
pub(crate) const FN_MEDIA_POST_PLAYER_CRITICISM_REACTION_NEWS: usize = 0x743a50;

/// What `apply_story_effect_flags` keeps in its frame while it walks the squad.
pub(crate) struct StoryEffects {
    pub(crate) this: usize,
    pub(crate) club: Club,
    pub(crate) kind: u32,
    pub(crate) flags: u32,
    pub(crate) weight: f32,
    pub(crate) player: Staff,
    /// the player's contract at the club
    pub(crate) contract: Contract,
    /// 0x13 when the story kind is 0x13 (a word, compared with 0, 0x13 and 0xa)
    pub(crate) story13: u16,
    /// the player may still apologise (cleared by a draw when he already answered a story)
    pub(crate) may_apologise: bool,
    /// set when the caller passed neither 0x80 nor 0x100 (the routine chose the reaction itself)
    pub(crate) chosen: bool,
    /// the player's form for the story (`exe::media_rate_player_form_for_story`)
    pub(crate) form: f32,
    /// what the manager expected of him; without a player, the bits of the response argument
    pub(crate) expected: f32,
}

impl StoryEffects {
    /// The form above the expectation by more than `margin`.
    pub(crate) fn above(&self, margin: f64) -> bool {
        (self.expected as f64 + margin) < self.form as f64
    }
    /// The form below the expectation by more than `margin`.
    pub(crate) fn below(&self, margin: f64) -> bool {
        (self.expected as f64 - margin) > self.form as f64
    }
}

/// What `write_team_media_story_news_text` reads from the news item and prepares before writing (the original's frame).
pub(crate) struct TeamText {
    pub(crate) draw: i32,
    pub(crate) tone: i32,
    pub(crate) club_index: i32,
    pub(crate) confident: u32,
    pub(crate) cautious: u32,
    pub(crate) comp_index: i32,
    pub(crate) kind: i32,
    pub(crate) reply: i32,
    pub(crate) manager: i32,
    pub(crate) manager_ids: [u32; 3],
    pub(crate) person: i32,
    pub(crate) person_ids: [u32; 3],
    pub(crate) has_game: u32,
    pub(crate) record: [u8; 0x20],
    pub(crate) variant: i32,
    pub(crate) latest: u32,
    pub(crate) host_a: i32,
    pub(crate) host_b: i32,
    pub(crate) extra: u32,
    pub(crate) person_club: i32,
    pub(crate) person_job: i32,
    pub(crate) caps: u32,
    pub(crate) shootout: i32,
    pub(crate) pundit: i32,
    pub(crate) on_screen: bool,
    pub(crate) home: bool,
    pub(crate) home_england: bool,
    pub(crate) manager_name: [u8; 0x78],
    pub(crate) person_name: [u8; 0x78],
    pub(crate) person_short: [u8; 0x78],
    pub(crate) outlet: [u8; 0xc8],
    pub(crate) outlet_gender: u8,
    pub(crate) adjective: [u8; 0x78],
    pub(crate) score: [u8; 0x20],
    pub(crate) stage: [u8; 0xc8],
    pub(crate) money: [u8; 0x40],
    pub(crate) text: [u8; 0x1388],
    pub(crate) second: [u8; 0x400],
}

impl TeamText {
    pub(crate) fn piece(&self, name: &'static str) {
        if let Ok(mut p) = TEAM_TEXT_PIECE.lock() {
            *p = name;
        }
    }
    pub(crate) unsafe fn club(&self) -> usize {
        club_at(self.club_index as isize).addr()
    }
    pub(crate) unsafe fn comp(&self) -> usize {
        read_usize(G_CLUB_COMP_TABLE).wrapping_add((self.comp_index as usize).wrapping_mul(NEWS_COMP_SIZE))
    }
    pub(crate) unsafe fn nation(&self) -> usize {
        read_usize(self.club() + club::NATION)
    }
    /// The club, competition or nation record's short name and its gender byte (the three share the layout).
    pub(crate) unsafe fn short(rec: usize) -> usize {
        rec + club::SHORT_NAME
    }
    pub(crate) unsafe fn short_gender(rec: usize) -> i32 {
        read_i8(rec + club::SHORT_GENDER_NAME) as i32
    }
    pub(crate) unsafe fn long(rec: usize) -> usize {
        rec + club::NAME
    }
    pub(crate) unsafe fn long_gender(rec: usize) -> i32 {
        read_i8(rec + club::GENDER_NAME) as i32
    }
    pub(crate) unsafe fn cs(&self) -> usize { Self::short(self.club()) }
    pub(crate) unsafe fn cg(&self) -> i32 { Self::short_gender(self.club()) }
    pub(crate) unsafe fn ks(&self) -> usize { Self::short(self.comp()) }
    pub(crate) unsafe fn kg(&self) -> i32 { Self::short_gender(self.comp()) }
    pub(crate) unsafe fn kn(&self) -> usize { Self::long(self.comp()) }
    pub(crate) unsafe fn kgl(&self) -> i32 { Self::long_gender(self.comp()) }
    pub(crate) unsafe fn ns(&self) -> usize { Self::short(self.nation()) }
    pub(crate) unsafe fn ng(&self) -> i32 { Self::short_gender(self.nation()) }
    /// The opponent of the story's match (the match record's opponent index).
    pub(crate) unsafe fn opponent(&self) -> usize {
        club_at(read_i32(self.record.as_ptr() as usize + club_match_record::OPPONENT_ID) as isize).addr()
    }
    pub(crate) unsafe fn on(&self) -> usize { Self::long(self.opponent()) }
    pub(crate) unsafe fn os(&self) -> usize { Self::short(self.opponent()) }
    pub(crate) unsafe fn og(&self) -> i32 { Self::short_gender(self.opponent()) }
    pub(crate) unsafe fn ogl(&self) -> i32 { Self::long_gender(self.opponent()) }
    /// The person's club (the club of his job, from the news).
    pub(crate) unsafe fn ps(&self) -> usize { Self::short(club_at(self.person_club as isize).addr()) }
    pub(crate) unsafe fn pg(&self) -> i32 { Self::short_gender(club_at(self.person_club as isize).addr()) }
    /// A host nation of the tournament (`G_NATION_TABLE` by index).
    pub(crate) unsafe fn host(&self, i: i32) -> usize {
        read_usize(G_NATION_TABLE).wrapping_add((i as usize).wrapping_mul(nation::SIZE))
    }
    pub(crate) unsafe fn as_(&self) -> usize { Self::short(self.host(self.host_a)) }
    pub(crate) unsafe fn ag(&self) -> i32 { Self::short_gender(self.host(self.host_a)) }
    pub(crate) unsafe fn bs(&self) -> usize { Self::short(self.host(self.host_b)) }
    pub(crate) unsafe fn bg(&self) -> i32 { Self::short_gender(self.host(self.host_b)) }
    /// The continent of the club's nation: its name (+4) and that name's gender byte (+0x1e).
    pub(crate) unsafe fn continent(&self) -> (usize, i32) {
        let c = read_usize(self.nation() + nation::CONTINENT);
        (c + 4, read_i8(c + continent::GENDER_NAME) as i32)
    }
    pub(crate) unsafe fn gf(&self) -> i32 {
        self.record[club_match_record::GOALS_FOR] as i8 as i32
    }
    pub(crate) unsafe fn ga(&self) -> i32 {
        self.record[club_match_record::GOALS_AGAINST] as i8 as i32
    }
    /// The score class of the story's match: a hammering (margin above 3), a thriller (more than 5 goals) or plain.
    pub(crate) unsafe fn score_class(&self) -> u8 {
        if self.gf() - self.ga() > 3 {
            0
        } else if self.gf() + self.ga() > 5 {
            1
        } else {
            2
        }
    }
    /// The score as "high-low" (`%d-%d` of the larger and the smaller goal count).
    pub(crate) unsafe fn score_high_low(&mut self) {
        let (a, b) = (self.gf(), self.ga());
        let (lo, hi) = (if a < b { a } else { b }, if a > b { a } else { b });
        let s = self.score.as_mut_ptr();
        story_crt!(s, 0x98c114, hi, lo); // "%d-%d"
    }
    /// The club's nationality adjective in form `form` (`nation_get_nationality_adjective`, 0x78).
    pub(crate) unsafe fn adjective(&mut self, form: u32) -> usize {
        exe::nation_get_nationality_adjective(self.nation(), self.adjective.as_mut_ptr() as usize, 0x78, form);
        self.adjective.as_ptr() as usize
    }
    /// The name and gender of the person's club job (`database_get_job_name`).
    pub(crate) unsafe fn job(&self) -> (usize, i32) {
        // 0x53ad00 writes the gender only in language 4: the original formats with a stack byte otherwise
        if exe::langlib_get_language() != 4 {
            PRAISE_JOB_GENDER_UNSET.store(true, Relaxed);
        }
        let mut g: i8 = 0;
        let n = exe::database_get_job_name(self.person_job as u32, 0, 0, &mut g);
        (n, g as i32)
    }
    /// The national team hosts the tournament (either host is the club's nation).
    pub(crate) unsafe fn hosting(&self) -> bool {
        let id = read_i32(self.nation());
        self.host_a == id || self.host_b == id
    }
    pub(crate) fn pname(&self) -> usize {
        self.person_name.as_ptr() as usize
    }
    pub(crate) fn pshort(&self) -> usize {
        self.person_short.as_ptr() as usize
    }
    pub(crate) fn mname(&self) -> usize {
        self.manager_name.as_ptr() as usize
    }
    pub(crate) fn outlet_name(&self) -> usize {
        self.outlet.as_ptr() as usize
    }
    pub(crate) fn om(&self) -> i32 {
        self.outlet_gender as i8 as i32
    }
    pub(crate) fn score_text(&self) -> usize {
        self.score.as_ptr() as usize
    }
}

/// The last piece `write_team_media_story_news_text` ran (for the comparer's message).
pub(crate) static TEAM_TEXT_PIECE: std::sync::Mutex<&'static str> = std::sync::Mutex::new("");

/// `Media::apply_team_story_response(club, kind, response, subject)`: the effects of the manager's answer (1, 2 or 3,
/// the low byte of `response`) to a media story about his club, through the supporters' confidence
/// (`Media::adjust_supporter_confidence`), the board's (`Media::adjust_board_confidence`), the staff's
/// (`board_record::STAFF_CONFIDENCE`) and the story effects on the squad (`Media::apply_story_effect_flags`, weighted by
/// the club's stat).
///
/// Nothing without the club, its manager (+0xcf) with a `.non_player()` sheet or, for a club that is not a national
/// team (`exe::database_is_national_team`), its division's object in `G_COMP_OBJECT_TABLE` with the division stats
/// (+8). The chairman's weight is (`.ambition()` - 10) x 0.05 + 1 (0.25 without a chairman); the stat is the club's
/// stat 3 in the division stats (`exe::comp_stats_get_club_stat`, as a float, 0 for a national team) and the base
/// x = trunc(stat x 67) (a word). The kind picks the piece: 0x3c/0x3d `team_story_crowd`, 0x63/0x5b/0x61, 0x62/0x5d,
/// 0x5f and 0x5c `team_story_standard`, 0x3f and 0x60 `team_story_relegation`, 0x40/0x41 `team_story_minus_thousand`
/// (with `team_story_promotion_reply`), 0x43 `team_story_injuries`, 0x42 `team_story_fixed`, 0x52
/// `team_story_subject`, 0x44 and 0x5a `team_story_supporters_only`; any other kind or an answer outside 1..3 does
/// nothing.
///
/// Defects of the original: answer 2 to kind 0x43 with the board expecting promotion or a title (flags & 6) passes the
/// story effects the change computed with the formula of flags & 9 (-500 - stat x 30 instead of -1500 - stat x 40);
/// answer 1 to kind 0x60 passes the story effects trunc(-x / multiplier) while the confidences get +x / multiplier;
/// several targets are a dword whose low word is the computed value and whose high word is the kind's or the base's
/// (the adjustments only use the low word).
/// Original: `Media::apply_team_story_response` (0x73e870, media.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn apply_team_story_response(this: usize, club: usize, kind: u32, response: u32, subject: usize) {
    let club = Club(club);
    if club.is_null() {
        return;
    }
    let manager = club.manager();
    if manager.is_null() || manager.non_player().is_null() {
        return;
    }
    let comp_object = || read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add(4 * read_usize(club.division().addr())));
    if exe::database_is_national_team(club) == 0 && (club.division().is_null() || comp_object() == 0) {
        return;
    }
    let mut stats = 0usize;
    if exe::database_is_national_team(club) == 0 {
        stats = read_usize(comp_object() + 8);
        if stats == 0 {
            return;
        }
    }
    let chairman = club.chairman();
    let weight = if chairman.is_null() {
        0.25
    } else {
        (chairman.ambition() as i32 - 10) as f64 * read_f64(rdata::F64_0_05) + read_f64(rdata::F64_1)
    };
    let stat = if stats != 0 { exe::comp_stats_get_club_stat(stats, club, 3) as f32 } else { 0.0 };
    let base = ftol(stat as f64 * read_f32(TEAM_STORY_F32_67) as f64);
    let mut s = TeamStory { this, club, subject, kind, response, stats, weight, stat, base, mult: 1.0 };
    let flags = s.expectations();
    match kind as u16 {
        0x3c | 0x3d => team_story_crowd(&s),
        0x63 | 0x5b | 0x61 => {
            s.mult = if flags & 2 != 0 { 1.5 } else if flags & 1 != 0 { 1.1 } else { 1.0 };
            covered!("sx01d_1 team story bad run");
            team_story_standard(&s, kind, 100, read_f64(rdata::F64_500), false, 0x10, |s| team_story_raise(s, 0x71, 2));
        }
        0x62 | 0x5d => {
            s.mult = if flags & 2 != 0 { 1.75 } else if flags & 1 != 0 { 1.3 } else { 1.0 };
            covered!("sx01d_1 team story good run");
            team_story_standard(&s, kind, 0x14, read_f64(rdata::F64_200), true, 0x50, |s| team_story_raise(s, 0x71, 2));
        }
        0x5f => {
            s.mult = if flags & 4 != 0 { 1.5 } else if flags & 8 != 0 { 1.1 } else { 1.0 };
            covered!("sx01d_1 team story 0x5f");
            team_story_standard(&s, 0x5f, 100, read_f64(rdata::F64_500), true, 0x50, |s| team_story_raise(s, 0x78, 4));
        }
        0x5c => {
            s.mult = if flags & 0x400 != 0 { 1.5 } else { 1.0 };
            covered!("sx01d_1 team story continental");
            team_story_standard(&s, 0x5c, 100, read_f64(rdata::F64_500), true, 0x50, |s| {
                s.swap_expectations(1, 0, 4); // board_record::EXPECTATION_FLAGS | 0x400, no table test
                true
            });
        }
        0x3f | 0x60 => {
            s.mult = team_story_relegation_multiplier(flags, 0.5, 0.75, 1.5, 3.0);
            team_story_relegation(&s, kind as u16 as u32);
        }
        0x43 => team_story_injuries(&s, flags),
        0x40 | 0x41 => {
            s.mult = team_story_relegation_multiplier(flags, 0.1, 0.2, 1.75, 3.0);
            team_story_minus_thousand(&s);
        }
        0x42 => {
            s.mult = if flags & 6 != 0 { 1.5 } else { 1.0 };
            team_story_fixed(&s);
        }
        0x52 => team_story_subject(&s),
        0x44 | 0x5a => team_story_supporters_only(&s, kind as u16 as u32),
        _ => {}
    }
}

/// Comparer for `apply_team_story_response`: the routine draws, posts news (through the confidence adjustments) and
/// passes the reaction to the squad, so it cannot run twice; only the original runs. The proof is the Rust careers and
/// the mutations (the routine runs on every answer to a team story).
pub(crate) unsafe extern "thiscall" fn compare_apply_team_story_response(this: usize, club: usize, kind: u32, response: u32, subject: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, usize)>(IDX_APPLY_TEAM_STORY_RESPONSE)(this, club, kind, response, subject)
}

/// Queues news item 0xbcb about a player filmed making obscene gestures to the fans.
///
/// Nothing without the player, his `.player()` sheet with a `.current_reputation()` of at least 3500, or the club. The
/// local news item 0xbcb: 0..3 the player and his names (the common name -1 when he has none), 4 the club id, 5
/// draw(2), then the match record (`exe::fill_match_record_from_fixture` with the club, `exe::write_match_record_to_news`
/// from slot 6) and, in the next slot, the shoot-out: 0 when there was none (`fixture::HOME_PENALTIES` 0xff), 1 when the
/// club won it, 2 when it lost it, no slot when the shoot-out goals are equal. It goes to every human club following the
/// player (`exe::transfer_manager_collect_player_news_recipients` with 0xda, up to 30, only with `G_TRANSFER_MANAGER`)
/// through `exe::news_send_to_club_manager`.
///
/// Called by `apply_obscene_gesture_ban` (0x7daf50, printouts.rs).
/// Original: `Media::queue_obscene_gesture_story` (0x7570b0, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn queue_obscene_gesture_story(_this: usize, player: usize, club: usize, fixture: usize) {
    let mut record = [0u8; 0x20]; // the 0x1f-byte match record
    exe::date_date_54a110(record.as_mut_ptr() as usize);
    let (player, club, fixture) = (Staff(player), Club(club), Fixture(fixture));
    if player.is_null() || player.player().is_null() || club.is_null() || (player.player().current_reputation() as i16) < 0xdac {
        return;
    }
    covered!("sx01d_2 obscene gesture story");
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xbcb, 0);
    set_person_name_slots_or_none(n, 0, player);
    exe::newsitem_set_slot(n, 4, read_u32(club.addr()));
    exe::newsitem_set_slot(n, 5, exe::utils_random(2) as u32);
    exe::fill_match_record_from_fixture(fixture, club, record.as_mut_ptr() as usize);
    let mut k: u8 = 6;
    exe::write_match_record_to_news(record.as_mut_ptr() as usize, n, &mut k);
    if let Some(result) = news_shootout_result(fixture, club) {
        exe::newsitem_set_slot(n, k as i8, result);
    }
    let mut clubs = [0usize; 30];
    let count = if read_usize(G_TRANSFER_MANAGER) != 0 { player_news_recipients(player, 0xda, clubs.as_mut_ptr(), 0x1e) as i8 } else { 0 };
    for &c in clubs.iter().take(count.max(0) as usize) {
        exe::news_send_to_club_manager(read_usize(G_NEWS), n, c);
    }
}

/// Comparer for `queue_obscene_gesture_story`: it draws and posts news, so it cannot run twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_queue_obscene_gesture_story(this: usize, player: usize, club: usize, fixture: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize)>(IDX_QUEUE_OBSCENE_GESTURE_STORY)(this, player, club, fixture)
}

/// Queues news item 0xbe8 about an unhappy player who wants first team football.
///
/// Nothing without the player, his `.nation()`, his club (`.club_job()`) with a `.manager()` and a `.stadium()`, his
/// `.player()` sheet or his contract at the club (`exe::contract_manager_get_contract_for_club`). The local news item
/// 0xbe8: 0..3 the player and his names, 4..7 the manager and his names, 8 the club id, 9 his natural positions
/// (`exe::staff_get_natural_position_mask`), 10 draw(2), 11 the outlet (`exe::media_pick_outlet_type_for_person`), 12
/// the pundit (`exe::punditlist_pick_random_pundit` with the club, the outlet and the club's `.nation()` or -1), 13 the
/// strength flags (`exe::staff_get_player_strength_flags`), 14 the sheet's position mask
/// (`exe::formation_get_position_mask`), 15 `reaction`, 16 the contract's `.morale()`, 17 the player's age, 18 the
/// computer manager's response (`exe::media_pick_ai_manager_response` with 0x83; 0 for a human club), 19 the contract's
/// `.squad_status()` >> 4, 20 one when `.aggression()` + `.temperament()` (a byte) is below 10 and `.ambition()` above
/// 10, 21 `exe::staff_is_transfer_listed_or_requested`. With `reaction` it goes to the club's manager; otherwise to
/// every manager of the player's nation when his `.world_reputation()` is above 4750, else to the club's manager.
///
/// Called by the squad's daily review (0x5d24a2) and by `apply_wants_first_team_response` (the player's reaction).
/// Original: `Media::queue_wants_first_team_story` (0x75a640, media.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn queue_wants_first_team_story(this: usize, player: usize, reaction: u32) {
    let player = Staff(player);
    if player.is_null() || player.nation().is_null() {
        return;
    }
    let club = player.club_job();
    if club.is_null() || club.manager().is_null() || club.stadium().addr() == 0 || player.player().is_null() {
        return;
    }
    let contract = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), player, club));
    if contract.is_null() {
        return;
    }
    covered!("sx01d_2 wants first team story");
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xbe8, 0);
    let write = news_item_fns().1;
    set_person_name_slots(write, n, 0, player.addr());
    set_person_name_slots(write, n, 4, club.manager().addr());
    exe::newsitem_set_slot(n, 8, read_u32(club.addr()));
    exe::newsitem_set_slot(n, 9, exe::staff_get_natural_position_mask(player));
    exe::newsitem_set_slot(n, 10, exe::utils_random(2) as u32);
    let outlet = exe::media_pick_outlet_type_for_person(player);
    exe::newsitem_set_slot(n, 11, outlet);
    let nation = club.nation().addr();
    exe::newsitem_set_slot(n, 12, exe::punditlist_pick_random_pundit(read_usize(G_PUNDIT_LIST), club, outlet, if nation != 0 { read_i32(nation) } else { -1 }) as u32);
    exe::newsitem_set_slot(n, 13, exe::staff_get_player_strength_flags(player, club));
    exe::newsitem_set_slot(n, 14, exe::formation_get_position_mask(player.player()) as i16 as i32 as u32);
    exe::newsitem_set_slot(n, 15, reaction);
    exe::newsitem_set_slot(n, 16, contract.morale() as i8 as i32 as u32);
    exe::newsitem_set_slot(n, 17, player.age() as i8 as i32 as u32);
    let response = if media_is_human_club(club.addr(), 0, 1) == 0 {
        exe::media_pick_ai_manager_response(this, club.manager(), player, 0x83)
    } else {
        0
    };
    exe::newsitem_set_slot(n, 18, response);
    exe::newsitem_set_slot(n, 19, (contract.squad_status() as u8 >> 4) as u32);
    let hot = ((player.player().aggression() as u8).wrapping_add(player.temperament() as u8) as i8) < 10 && player.ambition() as i8 > 10;
    exe::newsitem_set_slot(n, 20, hot as u32);
    exe::newsitem_set_slot(n, 21, exe::staff_is_transfer_listed_or_requested(player, 0));
    if reaction == 0 && player.player().world_reputation() as i16 > 0x128e {
        covered!("sx01d_2 wants first team story to the nation");
        exe::news_send_to_nation_managers(read_usize(G_NEWS), n, player.nation());
    } else {
        exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
    }
}

/// Comparer for `queue_wants_first_team_story`: it draws (also through the computer manager's response) and posts
/// news, so it cannot run twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_queue_wants_first_team_story(this: usize, player: usize, reaction: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_QUEUE_WANTS_FIRST_TEAM_STORY)(this, player, reaction)
}

/// Creates the news item 0xbd9 of a player's outburst at his club or team-mates (or, with the report flag, the
/// assistant manager's report on his attitude) after a match, from the outburst record `story`: +0 the player's staff
/// id, +4 the club index, +0xc a signed byte, +0xe the report flag, +0xf the other person's staff id (-1 none), +0x13
/// the story kind (a word).
///
/// Nothing without the record, the player's `.player()` sheet with a `.current_reputation()` of at least 3500, a club
/// index from 0 to the club count (`G_CLUB_COUNT`, inclusive: one past the table passes, a defect of the original) or
/// the club's `.nation()`. Without the report flag, nothing when the story is already logged (`exe::media_has_logged_story`
/// with 0xbd9 and the kind); with it, nothing without the other person. The slots: the player and his names, the club
/// index, the byte +0xc, the kind, draw(2), the report flag, 30, the computer manager's response
/// (`exe::media_pick_ai_manager_response` with the kind, only without the flag and for a club that is not human;
/// otherwise 0), the other person and his names (-1 x 4 without him), then with a match 1, the match record and the
/// shoot-out (`NewsSlots::put_match`), without one 0, then the outlet (`exe::media_pick_outlet_type_for_person`) and
/// the pundit (`exe::punditlist_pick_random_pundit` with the club's nation). With the report flag it goes to the club's
/// manager; otherwise to every human club following the player (`exe::transfer_manager_collect_player_news_recipients`
/// with 0x1a, up to 30, only with `G_TRANSFER_MANAGER`), then the squad reacts
/// (`exe::media_apply_squad_reaction_to_player_story`) and the story is logged (`log_story`, the kind's byte). Last,
/// without the flag and for a club that is not human, the computer manager answers (0,
/// `exe::media_apply_player_story_response`).
///
/// Called by the post-match events (0x6b7787) and by `create_player_media_story` (0x72c4cd, 0x72cc59); behind the
/// post-match gate (`POS_PROLOGUES`, match_day.rs).
/// Original: `Media::create_player_outburst_story` (0x733a60, media.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn create_player_outburst_story(this: usize, story: usize, fixture: usize) {
    let mut record = [0u8; 0x20]; // the 0x1f-byte match record
    exe::date_date_54a110(record.as_mut_ptr() as usize);
    if story == 0 {
        return;
    }
    let player = staff_at(read_i32(story) as isize);
    if player.player().is_null() || (player.player().current_reputation() as i16) < 0xdac {
        return;
    }
    let index = read_i32(story + 4); // the club index
    if index < 0 || index > read_i32(G_CLUB_COUNT) {
        return;
    }
    let club = club_at(index as isize);
    if club.nation().is_null() {
        return;
    }
    let other_id = read_i32(story + player_outburst::OTHER_PERSON_ID); // the other person's staff id
    let other = if other_id > -1 { staff_at(other_id as isize) } else { Staff(0) };
    let report = read_u8(story + player_outburst::ASSISTANT_REPORT) != 0; // the assistant's report flag
    let kind = read_u16(story + player_outburst::KIND) as u32; // the story kind
    if !report && exe::media_has_logged_story(this, player, club, 0xbd9, kind, core::ptr::null()) != 0 {
        return;
    }
    if report && other.is_null() {
        return;
    }
    covered!("sx01d_5 outburst story");
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let mut s = NewsSlots { n: local.as_mut_ptr() as usize, k: 0 };
    exe::new_newsitem(s.n, 0xbd9, 0);
    s.put_person(player);
    s.put(index as u32);
    s.put(read_i8(story + player_outburst::IS_CAPTAIN) as i32 as u32);
    s.put(kind as u16 as i16 as i32 as u32);
    s.put(exe::utils_random(2) as u32);
    s.put(read_i8(story + player_outburst::ASSISTANT_REPORT) as i32 as u32);
    s.put(0x1e);
    let ai = media_is_human_club(club.addr(), 0, 1) == 0 && !report;
    s.put(if ai { exe::media_pick_ai_manager_response(this, club.manager(), player, kind) } else { 0 });
    if other_id > -1 {
        s.put(other_id as u32);
        for name in [other.first_name(), other.second_name(), other.common_name()] {
            s.put(read_u32(name + names::ID));
        }
    } else {
        for _ in 0..4 {
            s.put(u32::MAX);
        }
    }
    if fixture != 0 {
        covered!("sx01d_5 outburst story after a match");
        s.put(1);
        s.put_match(&mut record, Fixture(fixture), club);
    } else {
        s.put(0);
    }
    let outlet = exe::media_pick_outlet_type_for_person(player);
    s.put(outlet);
    let nation = club.nation().addr();
    s.put(exe::punditlist_pick_random_pundit(read_usize(G_PUNDIT_LIST), club, outlet, if nation != 0 { read_i32(nation) } else { -1 }) as u32);
    if report {
        covered!("sx01d_5 assistant report");
        exe::news_send_to_club_manager(read_usize(G_NEWS), s.n, club_at(index as isize));
    } else {
        let mut clubs = [0usize; 30];
        let count = if read_usize(G_TRANSFER_MANAGER) != 0 { player_news_recipients(player, 0x1a, clubs.as_mut_ptr(), 0x1e) as i8 } else { 0 };
        for &c in clubs.iter().take(count.max(0) as usize) {
            exe::news_send_to_club_manager(read_usize(G_NEWS), s.n, c);
        }
        exe::media_apply_squad_reaction_to_player_story(this, kind, player, club, core::ptr::null_mut(), u32::MAX);
        log_story(this, player.addr(), club.addr(), 0xbd9, read_u8(story + player_outburst::KIND) as u32, 0);
    }
    if media_is_human_club(club.addr(), 0, 1) == 0 && !report {
        exe::media_apply_player_story_response(this, player, club, kind, 0);
    }
}

/// Comparer for `create_player_outburst_story`: it draws, posts news and answers the story, so it cannot run twice;
/// only the original runs (in the comparison mode the post-match gate of 0x733a60 is installed first and keeps the
/// address, see the item).
pub(crate) unsafe extern "thiscall" fn compare_create_player_outburst_story(this: usize, story: usize, fixture: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_CREATE_PLAYER_OUTBURST_STORY)(this, story, fixture)
}

/// The multiplier of kinds 0x3f, 0x60, 0x40 and 0x41 by the expectation flags: & 0x20, & 0x10, & 9, & 6 (1.0 without).
pub(crate) fn team_story_relegation_multiplier(flags: u16, a: f64, b: f64, c: f64, d: f64) -> f64 {
    if flags & 0x20 != 0 {
        a
    } else if flags & 0x10 != 0 {
        b
    } else if flags & 9 != 0 {
        c
    } else if flags & 6 != 0 {
        d
    } else {
        1.0
    }
}

/// Kinds 0x63/0x5b/0x61, 0x62/0x5d, 0x5f and 0x5c, by answer:
/// - 3: when the stat - 5 is below draw(-100), the supporters get trunc(x × multiplier) and the board that × the
///   chairman's weight; story effects 4;
/// - 2: the supporters get trunc(-x × multiplier) and the board trunc(-x × multiplier × weight), both at most 0; story
///   effects 8 with trunc(x × -0.25), at most 0;
/// - 1: the supporters get trunc(x × multiplier); when draw(`draw`) is below the stat and `raise` raises the
///   expectations (`team_story_raise`; 0x5c sets 0x400 without the table test), the board gets trunc(x × multiplier × weight + `bonus`) with the sixth argument
///   1, otherwise without the bonus and 0; then with `staff` the staff's confidence moves by trunc(x × 0.25) and the
///   story effects get `flags` with 0, otherwise `flags` with trunc(x × 0.25).
pub(crate) unsafe fn team_story_standard(s: &TeamStory, kind: u32, draw: i32, bonus: f64, staff: bool, flags: u32, raise: impl FnOnce(&TeamStory) -> bool) {
    let x = s.x() as f64;
    match s.response as i8 {
        3 => {
            let f = (s.stat as f64 - read_f32(rdata::F32_5) as f64) as f32;
            if exe::utils_random(-100) as f64 > f as f64 {
                covered!("sx01d_1 team story standard 3");
                let p = x * s.mult;
                s.supporters(kind, ftol(p) as u32);
                s.board(kind, ftol(p * s.weight) as u32, 0);
            }
            s.effects(kind, 4, 0, 0);
        }
        2 => {
            covered!("sx01d_1 team story standard 2");
            let p = x * s.mult;
            s.supporters(kind, ftol(team_story_at_most(-p, read_f64(rdata::F64_0))) as u32);
            s.board(kind, ftol(team_story_at_most(-(p * s.weight), read_f64(rdata::F64_0))) as u32, 0);
            s.effects(kind, 8, ftol(team_story_at_most(x * read_f64(TEAM_STORY_F64_NEG_0_25), read_f64(rdata::F64_0))) as u32, 0);
        }
        1 => {
            let p = x * s.mult;
            s.supporters(kind, ftol(p) as u32);
            if (exe::utils_random(draw) as f64) < s.stat as f64 && raise(s) {
                covered!("sx01d_1 team story standard 1 raised");
                s.board(kind, ftol(p * s.weight + bonus) as u32, 1);
            } else {
                s.board(kind, ftol(p * s.weight) as u32, 0);
            }
            if staff {
                s.staff_confidence_add(x * read_f64(rdata::F64_0_25));
                s.effects(kind, flags, 0, 0);
            } else {
                s.effects(kind, flags, ftol(x * read_f64(rdata::F64_0_25)) as u32, 0);
            }
        }
        _ => {}
    }
}

/// The raised expectations of answer 1 to kinds 0x63/0x5b/0x61, 0x62/0x5d and 0x5f: with `table_entry_ok`, the
/// expectation flags lose `clear` and take `set`.
pub(crate) unsafe fn team_story_raise(s: &TeamStory, clear: u8, set: u8) -> bool {
    if !s.table_entry_ok() {
        return false;
    }
    s.swap_expectations(0, clear, set);
    true
}

/// Kinds 0x3f and 0x60: answers 3 and 2 by `team_story_minus_thousand_low` (answer 3 when draw(100) is below the
/// stat + 5). Answer 1: q = -x / multiplier for 0x3f, +x / multiplier for 0x60, at most 500 (c); the supporters get
/// trunc(c); when draw(100) is below the stat + 5, `table_entry_ok` and the expectation flags have 0x20, the flags
/// trade 0x20 for 0x10 and the board is raised (`team_story_promotion_board`); story effects 0x50 with trunc(c) for
/// 0x3f and trunc(-x / multiplier), at most 500, for 0x60.
pub(crate) unsafe fn team_story_relegation(s: &TeamStory, kind: u32) {
    let up = |s: &TeamStory| (exe::utils_random(100) as f64) < ((s.stat as f64 + read_f32(rdata::F32_5) as f64) as f32) as f64;
    match s.response as i8 {
        3 => {
            let won = up(s);
            team_story_minus_thousand_low(s, kind, won);
        }
        2 => team_story_minus_thousand_low(s, kind, false),
        1 => {
            covered!("sx01d_1 team story relegation 1");
            let x = s.x() as f64;
            let q = if kind == 0x3f { -x / s.mult } else { x / s.mult };
            let c = team_story_at_most(q, read_f64(rdata::F64_500));
            s.supporters(kind, ftol(c) as u32);
            let raised = up(s) && s.table_entry_ok() && s.expectations() & 0x20 != 0;
            if raised {
                s.swap_expectations(0, 0x20, 0x10);
            }
            team_story_promotion_board(s, kind, c, raised);
            let change = if kind == 0x3f { c } else { team_story_at_most(-x / s.mult, read_f64(rdata::F64_500)) };
            s.effects(kind, 0x50, ftol(change) as u32, 0);
        }
        _ => {}
    }
}

/// Kinds 0x40 and 0x41 (the whole kind dword is passed on): answers 3 and 2 by `team_story_minus_thousand_low`
/// (answer 3 when the stat - 5 is below draw(-100)). Answer 1: c = -x / multiplier, at most 500; the supporters get
/// trunc(c); with `table_entry_ok` the expectation flags may be raised (`team_story_promotion_reply`) and the board
/// follows (`team_story_promotion_board`); story effects 0x50 with trunc(c).
pub(crate) unsafe fn team_story_minus_thousand(s: &TeamStory) {
    match s.response as i8 {
        3 => {
            let f = (s.stat as f64 - read_f32(rdata::F32_5) as f64) as f32;
            let won = exe::utils_random(-100) as f64 > f as f64;
            team_story_minus_thousand_low(s, s.kind, won);
        }
        2 => team_story_minus_thousand_low(s, s.kind, false),
        1 => {
            covered!("sx01d_1 team story minus thousand 1");
            let c = team_story_at_most(-(s.x() as f64) / s.mult, read_f64(rdata::F64_500));
            s.supporters(s.kind, ftol(c) as u32);
            let raised = s.table_entry_ok() && team_story_promotion_reply(s);
            team_story_promotion_board(s, s.kind, c, raised);
            s.effects(s.kind, 0x50, ftol(c) as u32, 0);
        }
        _ => {}
    }
}

/// The raised expectations of answer 1 to kinds 0x40 and 0x41: up to four draws(100), each below the stat + 5, tried
/// in turn: flags 8 become 4; 1 becomes 2; 0x40 becomes 8 when the division's object has +0x1c not -1 and the byte
/// +0xbf set; 0x40 becomes 1 when +0x1c is -1. The first that applies raises the board.
pub(crate) unsafe fn team_story_promotion_reply(s: &TeamStory) -> bool {
    let f = ((s.stat as f64 + read_f32(rdata::F32_5) as f64) as f32) as f64;
    if (exe::utils_random(100) as f64) < f && s.expectations() & 8 != 0 {
        s.swap_expectations(0, 8, 4);
        return true;
    }
    if (exe::utils_random(100) as f64) < f && s.expectations() & 1 != 0 {
        s.swap_expectations(0, 1, 2);
        return true;
    }
    if (exe::utils_random(100) as f64) < f && s.expectations() & 0x40 != 0 {
        let o = League(s.competition_object());
        if o.upper_division_id() != -1 && o.promotion_playoff_count() != 0 {
            // +0x1c and +0xbf of the division's competition object, unnamed
            s.swap_expectations(0, 0x40, 8);
            return true;
        }
    }
    if (exe::utils_random(100) as f64) < f && s.expectations() & 0x40 != 0 && read_i32(s.competition_object() + league::UPPER_DIVISION_ID) == -1 {
        s.swap_expectations(0, 0x40, 1);
        return true;
    }
    false
}

/// Kind 0x43 (the multiplier and the weight are not used). Answer 3: story effects 4. Answer 2, by the expectation
/// flags: & 0x20 the supporters and the board get 0 and story effects 4; & 0x10 v = stat × -30 (a float, at most 0) to
/// both and story effects 4 with v; & 9 v = -500 - stat × 30 and story effects 8 with v; & 6 v = -1500 - stat × 40 and
/// story effects 8 with -500 - stat × 30 (the original's slip); otherwise story effects 8. Answer 1: & 0x20 or & 0x10
/// the supporters get trunc(v + 200) with v = stat × 20 or × 30, and when draw(100) is below the stat + 5 and
/// `table_entry_ok`, the flags trade 0x20 for 0x10 (0x10 for 0x40) and the board gets trunc(v + 400), otherwise the
/// supporters' value (in a dword with the kind's or the base's high word); story effects 0x50 with that dword, or with
/// trunc(stat × -30) (at most 0) for 0x10; & 9 and & 6 t = trunc(stat × 20) (- 150 for 6) to both and to the story
/// effects 0x50; otherwise story effects 0x50.
pub(crate) unsafe fn team_story_injuries(s: &TeamStory, flags: u16) {
    let stat = s.stat as f64;
    let zero = read_f32(rdata::F32_0) as f64;
    match s.response as i8 {
        3 => s.effects(0x43, 4, 0, 0),
        2 => {
            covered!("sx01d_1 team story injuries 2");
            let both = |v: f32| {
                let c = ftol(team_story_at_most(v as f64, zero)) as u32;
                s.supporters(0x43, c);
                s.board(0x43, c, 0);
                c
            };
            let alt = || ftol(team_story_at_most(read_f32(rdata::F32_NEG_500) as f64 - stat * read_f32(STORY_F32_30) as f64, zero)) as u32;
            if flags & 0x20 != 0 {
                s.supporters(0x43, 0);
                s.board(0x43, 0, 0);
                s.effects(0x43, 4, 0, 0);
            } else if flags & 0x10 != 0 {
                let c = both((stat * read_f32(TEAM_STORY_F32_NEG_30) as f64) as f32);
                s.effects(0x43, 4, c, 0);
            } else if flags & 9 != 0 {
                let c = both((read_f32(rdata::F32_NEG_500) as f64 - stat * read_f32(STORY_F32_30) as f64) as f32);
                s.effects(0x43, 8, c, 0);
            } else if flags & 6 != 0 {
                both((read_f32(TEAM_STORY_F32_NEG_1500) as f64 - stat * read_f32(rdata::F32_40) as f64) as f32);
                s.effects(0x43, 8, alt(), 0);
            } else {
                s.effects(0x43, 8, 0, 0);
            }
        }
        1 => {
            covered!("sx01d_1 team story injuries 1");
            if flags & 0x30 != 0 {
                let (scale, clear, set) = if flags & 0x20 != 0 { (read_f32(rdata::F32_20), 0x20, 0x10) } else { (read_f32(STORY_F32_30), 0x10, 0x40) };
                let v = (stat * scale as f64) as f32;
                let t = ftol(stat * scale as f64 + read_f32(rdata::F32_200) as f64);
                s.supporters(0x43, t as u32);
                let high = if flags & 0x20 != 0 { s.kind } else { s.base as u32 };
                let kept = TeamStory::word_into(high, t);
                let up = (exe::utils_random(100) as f64) < ((stat + read_f32(rdata::F32_5) as f64) as f32) as f64;
                if up && s.table_entry_ok() {
                    s.swap_expectations(0, clear, set);
                    s.board(0x43, ftol(v as f64 + read_f32(rdata::F32_400) as f64) as u32, 0);
                } else {
                    s.board(0x43, kept, 0);
                }
                let change = if flags & 0x20 != 0 { kept } else { ftol(team_story_at_most(stat * read_f32(TEAM_STORY_F32_NEG_30) as f64, zero)) as u32 };
                s.effects(0x43, 0x50, change, 0);
            } else if flags & 0xf != 0 {
                let mut v = stat * read_f32(rdata::F32_20) as f64;
                if flags & 9 == 0 {
                    v -= read_f32(rdata::F32_150) as f64;
                }
                let t = TeamStory::word_into(s.kind, ftol(v));
                s.supporters(0x43, t);
                s.board(0x43, t, 0);
                s.effects(0x43, 0x50, t, 0);
            } else {
                s.effects(0x43, 0x50, 0, 0);
            }
        }
        _ => {}
    }
}

/// Kind 0x42. Answer 3: story effects 4. Answer 2: the supporters get trunc(multiplier × -500), the board
/// trunc(multiplier × weight × -500), story effects 8 with trunc(multiplier × -250). Answer 1: q = 500 / multiplier;
/// the supporters get trunc(q) (in a dword with the kind's high word), the board trunc(q × weight), story effects 0x50
/// with the supporters' dword.
pub(crate) unsafe fn team_story_fixed(s: &TeamStory) {
    match s.response as i8 {
        3 => s.effects(0x42, 4, 0, 0),
        2 => {
            covered!("sx01d_1 team story 0x42 2");
            s.supporters(0x42, ftol(s.mult * read_f64(TEAM_STORY_F64_NEG_500)) as u32);
            s.board(0x42, ftol(s.mult * s.weight * read_f64(TEAM_STORY_F64_NEG_500)) as u32, 0);
            s.effects(0x42, 8, ftol(s.mult * read_f64(TEAM_STORY_F64_NEG_250)) as u32, 0);
        }
        1 => {
            covered!("sx01d_1 team story 0x42 1");
            let q = read_f64(rdata::F64_500) / s.mult;
            let t = TeamStory::word_into(s.kind, ftol(q));
            s.supporters(0x42, t);
            s.board(0x42, ftol(q * s.weight) as u32, 0);
            s.effects(0x42, 0x50, t, 0);
        }
        _ => {}
    }
}

/// Kind 0x52, about a person (nothing without the subject). The supporters move by 200 or 1000 when the club favours
/// (`exe::club_favours_staff`) or dislikes (`exe::club_dislikes_staff`) the subject, the board by the weight × 200 or
/// × 1000 when the chairman favours (`exe::staff_is_favoured_by`) or dislikes him; the sign follows the answer: 3
/// (favoured -200 / disliked +200, story effects 4), 2 (-1000 / +1000, story effects 0x80), 1 (+1000 / -1000, story
/// effects 0x300); the story effects get the subject.
pub(crate) unsafe fn team_story_subject(s: &TeamStory) {
    if s.subject == 0 {
        return;
    }
    let (fans, board, flags) = match s.response as i8 {
        3 => (-200, (rdata::F64_NEG_200, rdata::F64_200), 4),
        2 => (-1000, (rdata::F64_NEG_1000, rdata::F64_1000), 0x80),
        1 => (1000, (rdata::F64_1000, rdata::F64_NEG_1000), 0x300),
        _ => return,
    };
    covered!("sx01d_1 team story subject");
    let subject = Staff(s.subject);
    if exe::club_favours_staff(subject, s.club) != 0 {
        s.supporters(0x52, fans as u32);
    } else if exe::club_dislikes_staff(subject, s.club) != 0 {
        s.supporters(0x52, (-fans) as u32);
    }
    let chairman = s.club.chairman();
    if exe::staff_is_favoured_by(subject, chairman) != 0 {
        s.board(0x52, ftol(s.weight * read_f64(board.0)) as u32, 0);
    } else if exe::staff_is_disliked_by(subject, chairman) != 0 {
        s.board(0x52, ftol(s.weight * read_f64(board.1)) as u32, 0);
    }
    s.effects(0x52, flags, 0, s.subject);
}

/// Kinds 0x44 and 0x5a: answer 1 moves the supporters by draw(200), answer 2 by draw(-200); nothing else.
pub(crate) unsafe fn team_story_supporters_only(s: &TeamStory, kind: u32) {
    match s.response as i8 {
        1 => {
            covered!("sx01d_1 team story national 1");
            s.supporters(kind, exe::utils_random(200) as u32);
        }
        2 => s.supporters(kind, exe::utils_random(-200) as u32),
        _ => {}
    }
}

/// Kinds 0x3c and 0x3d (the whole kind dword is passed on). Answer 3: with a negative stat and expectation flags in
/// 0x48f, the supporters get trunc(x × 0.65) and the board that × the weight; otherwise the supporters get
/// trunc((draw(20) - draw(20)) × stat); story effects 0x44. Answer 2: p = x × (0.5 with flags in 0x48f, otherwise the
/// multiplier); the supporters get trunc(-p), the board draw(trunc(-p × weight)); story effects 2 with the base + 100.
/// Answer 1: p = x × (1.5 with flags in 0x48f, 0.65 with 0x30, otherwise the multiplier); the supporters get trunc(p),
/// the board trunc(p × weight); story effects 0x41 with trunc(x × -1.5).
pub(crate) unsafe fn team_story_crowd(s: &TeamStory) {
    let flags = s.expectations();
    let x = s.x() as f64;
    match s.response as i8 {
        3 => {
            covered!("sx01d_1 team story crowd 3");
            if (s.stat as f64) < read_f32(rdata::F32_0) as f64 && flags & 0x48f != 0 {
                let p = x * read_f64(rdata::F64_0_65);
                s.supporters(s.kind, ftol(p) as u32);
                s.board(s.kind, ftol(p * s.weight) as u32, 0);
            } else {
                let d = exe::utils_random(0x14).wrapping_sub(exe::utils_random(0x14));
                s.supporters(s.kind, ftol(d as f64 * s.stat as f64) as u32);
            }
            s.effects(s.kind, 0x44, 0, 0);
        }
        2 => {
            covered!("sx01d_1 team story crowd 2");
            let m = if flags & 0x48f != 0 { read_f64(rdata::F64_0_5) } else { s.mult };
            let p = x * m;
            s.supporters(s.kind, ftol(-p) as u32);
            s.board(s.kind, exe::utils_random(ftol(-(p * s.weight))) as u32, 0);
            s.effects(s.kind, 2, s.base.wrapping_add(100) as u32, 0);
        }
        1 => {
            covered!("sx01d_1 team story crowd 1");
            let m = if flags & 0x48f != 0 {
                read_f64(rdata::F64_1_5)
            } else if flags & 0x30 != 0 {
                read_f64(rdata::F64_0_65)
            } else {
                s.mult
            };
            let p = x * m;
            s.supporters(s.kind, ftol(p) as u32);
            s.board(s.kind, ftol(p * s.weight) as u32, 0);
            s.effects(s.kind, 0x41, ftol(x * read_f64(rdata::F64_NEG_1_5)) as u32, 0);
        }
        _ => {}
    }
}

/// Writes a person's id and three name keys into news slots k..k+3, the common name (+0xc) as -1 when the person has
/// none (the first and second names are read without a test, as the original).
pub(crate) unsafe fn set_person_name_slots_or_none(n: usize, k: i8, p: Staff) {
    exe::newsitem_set_slot(n, k, read_u32(p.addr()));
    exe::newsitem_set_slot(n, k + 1, read_u32(p.first_name() + names::ID));
    exe::newsitem_set_slot(n, k + 2, read_u32(p.second_name() + names::ID));
    let common = p.common_name();
    exe::newsitem_set_slot(n, k + 3, if common != 0 { read_u32(common + names::ID) } else { u32::MAX });
}

/// The shoot-out slot of a match story: 0 without a shoot-out (`fixture::HOME_PENALTIES` 0xff), 1 when `club` won
/// it, 2 when it lost it, none when the shoot-out goals are equal (signed bytes).
pub(crate) unsafe fn news_shootout_result(fixture: Fixture, club: Club) -> Option<u32> {
    let home = fixture.home_penalties();
    let away = fixture.away_penalties();
    if home == -1 {
        return Some(0);
    }
    if home == away {
        return None;
    }
    covered!("sx01d_2 match story shoot-out");
    let winner = read_usize(fixture.addr() + if home > away { fixture::HOME_CLUB } else { fixture::AWAY_CLUB });
    Some(if winner == club.addr() { 1 } else { 2 })
}

/// `v`, or `cap` when `cap < v` (the x87 `fcomp`/`fstp` pairs of the original).
pub(crate) fn team_story_at_most(v: f64, cap: f64) -> f64 {
    if cap < v { cap } else { v }
}

/// Answers 3 and 2 of kinds 0x3f, 0x60, 0x40 and 0x41, with e = -1000 - x:
/// - 3 (`won`): the supporters get trunc(e × multiplier) and the board that × the weight, both at most 0; story effects
///   8 with e (at most 0); without `won` story effects 4;
/// - 2: the same confidences; story effects 8 with trunc(e × 0.5), at most 0.
pub(crate) unsafe fn team_story_minus_thousand_low(s: &TeamStory, kind: u32, won: bool) {
    let e = -1000 - s.x();
    if s.response as i8 == 3 && !won {
        s.effects(kind, 4, 0, 0);
        return;
    }
    let p = e as f64 * s.mult;
    s.supporters(kind, ftol(team_story_at_most(p, read_f64(rdata::F64_0))) as u32);
    s.board(kind, ftol(team_story_at_most(p * s.weight, read_f64(rdata::F64_0))) as u32, 0);
    if s.response as i8 == 3 {
        covered!("sx01d_1 team story minus thousand 3");
        s.effects(kind, 8, e.min(0) as u32, 0);
    } else {
        covered!("sx01d_1 team story minus thousand 2");
        s.effects(kind, 8, ftol(team_story_at_most(e as f64 * read_f64(rdata::F64_0_5), read_f64(rdata::F64_0))) as u32, 0);
    }
}

/// The board's part of answer 1 to kinds 0x3f, 0x60, 0x40 and 0x41 with the capped value c (at most 500): with
/// `raised` trunc(c × weight + 250) and the sixth argument 1, otherwise trunc(c × weight) and 0.
pub(crate) unsafe fn team_story_promotion_board(s: &TeamStory, kind: u32, c: f64, raised: bool) {
    if raised {
        covered!("sx01d_1 team story expectations raised");
        s.board(kind, ftol(c * s.weight + read_f64(TEAM_STORY_F64_250)) as u32, 1);
    } else {
        s.board(kind, ftol(c * s.weight) as u32, 0);
    }
}

/// The constants of `apply_team_story_response` that have no name in `rdata_consts.rs` yet (cm0102.exe .rdata); the
/// f32 30.0 is `STORY_F32_30` (sx01c_1).
pub(crate) const TEAM_STORY_F32_67: usize = 0x96d8a8; // f32 = 67.0

pub(crate) const TEAM_STORY_F32_NEG_30: usize = 0x96d8a4; // f32 = -30.0

pub(crate) const TEAM_STORY_F32_NEG_1500: usize = 0x96d8a0; // f32 = -1500.0

pub(crate) const TEAM_STORY_F64_NEG_0_25: usize = 0x96d218; // f64 = -0.25

pub(crate) const TEAM_STORY_F64_NEG_250: usize = 0x96d890; // f64 = -250.0

pub(crate) const TEAM_STORY_F64_NEG_500: usize = 0x96d898; // f64 = -500.0

pub(crate) const TEAM_STORY_F64_250: usize = 0x968898; // f64 = 250.0

/// What `apply_team_story_response` keeps in its frame.
pub(crate) struct TeamStory {
    pub(crate) this: usize,
    pub(crate) club: Club,
    /// the person the story is about (may be null), passed on to the confidence adjustments
    pub(crate) subject: usize,
    /// the story kind as passed (its word picks the branch; some branches pass the whole dword on)
    pub(crate) kind: u32,
    /// the manager's answer as passed (its low byte, 1..3, picks the branch; the whole dword is passed on)
    pub(crate) response: u32,
    /// the club's division stats object (0 for a national team)
    pub(crate) stats: usize,
    /// the chairman's weight: (ambition - 10) x 0.05 + 1, 0.25 without a chairman
    pub(crate) weight: f64,
    /// the club's stat 3 in the division stats (0 for a national team), the weight of the story effects
    pub(crate) stat: f32,
    /// trunc(stat x 67): a dword whose low word (`x`) is the story's base
    pub(crate) base: i32,
    /// the kind's multiplier from the board's expectation flags (1.0 by default)
    pub(crate) mult: f64,
}

impl TeamStory {
    /// The base as the original reads it, `movsx` of the low word.
    pub(crate) fn x(&self) -> i32 {
        self.base as i16 as i32
    }

    /// The low word of `high` replaced by `t` (the original writes a word into a dword slot and passes the dword on).
    pub(crate) fn word_into(high: u32, t: i32) -> u32 {
        (high & 0xffff_0000) | (t as u32 & 0xffff)
    }

    /// The club's `board_record::EXPECTATION_FLAGS` word.
    pub(crate) unsafe fn expectations(&self) -> u16 {
        read_u16(manager_manager_row(self.club) + board_record::EXPECTATION_FLAGS)
    }

    /// Clears `clear` and sets `set` in byte `k` (0 or 1) of the club's expectation flags.
    pub(crate) unsafe fn swap_expectations(&self, k: usize, clear: u8, set: u8) {
        let p = manager_manager_row(self.club) + board_record::EXPECTATION_FLAGS + k;
        write_u8(p, read_u8(p) & !clear | set);
    }

    /// The division's competition object in `G_COMP_OBJECT_TABLE` (read without a null check, as the original).
    pub(crate) unsafe fn competition_object(&self) -> usize {
        read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add(4 * read_usize(self.club.division().addr())))
    }

    /// The club's entry in the division stats exists and its byte +4 is below 25 [inference: the league position].
    pub(crate) unsafe fn table_entry_ok(&self) -> bool {
        exe::comp_stats_find_club_entry(self.stats, self.club) != 0
            && read_u8(exe::comp_stats_find_club_entry(self.stats, self.club) + 4) < 0x19
    }

    /// `Media::adjust_supporter_confidence(club, subject, kind, target, response)`.
    pub(crate) unsafe fn supporters(&self, kind: u32, target: u32) {
        player_story_supporters(self.this, self.club, Staff(self.subject), kind, target as i32, self.response)
    }

    /// `Media::adjust_board_confidence(club, subject, kind, target, response, sixth)`.
    pub(crate) unsafe fn board(&self, kind: u32, target: u32, sixth: u32) {
        let f: unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, u32, u32) = core::mem::transmute(player_story_fns::ADJUST_BOARD_CONFIDENCE);
        f(self.this, self.club.addr(), self.subject, kind, target, self.response, sixth)
    }

    /// `Media::apply_story_effect_flags(club, kind, flags, stat, response, change, player)`.
    pub(crate) unsafe fn effects(&self, kind: u32, flags: u32, change: u32, player: usize) {
        let f: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32, usize) = core::mem::transmute(player_story_fns::APPLY_STORY_EFFECT_FLAGS);
        f(self.this, self.club.addr(), kind, flags, self.stat.to_bits(), self.response, change, player)
    }

    /// Adds trunc(v) to the club's `board_record::STAFF_CONFIDENCE`, kept between 1 and 10000.
    pub(crate) unsafe fn staff_confidence_add(&self, v: f64) {
        add_clamped_confidence(manager_manager_row(self.club) + board_record::STAFF_CONFIDENCE, ftol(v) as i16);
    }
}

/// A local news item filled slot after slot (the original's running byte index).
pub(crate) struct NewsSlots {
    pub(crate) n: usize,
    pub(crate) k: u8,
}

impl NewsSlots {
    /// Writes `v` into the next slot.
    pub(crate) unsafe fn put(&mut self, v: u32) {
        exe::newsitem_set_slot(self.n, self.k as i8, v);
        self.k = self.k.wrapping_add(1);
    }

    /// The person's id and his three name keys (read without a test, as the original).
    pub(crate) unsafe fn put_person(&mut self, p: Staff) {
        self.put(read_u32(p.addr()));
        for name in [p.first_name(), p.second_name(), p.common_name()] {
            self.put(read_u32(name + names::ID));
        }
    }

    /// The match record (`exe::fill_match_record_from_fixture` with the club, `exe::write_match_record_to_news` from
    /// the next slot) and the shoot-out slot (`news_shootout_result`); `record` holds the record's date.
    pub(crate) unsafe fn put_match(&mut self, record: &mut [u8; 0x20], fixture: Fixture, club: Club) {
        exe::fill_match_record_from_fixture(fixture, club, record.as_mut_ptr() as usize);
        exe::write_match_record_to_news(record.as_mut_ptr() as usize, self.n, &mut self.k);
        if let Some(result) = news_shootout_result(fixture, club) {
            self.put(result);
        }
    }
}

/// Builds the media object: the story log and the transfer interest table empty (pointers, capacities and counts at
/// 0), then, with a save, `load_media_dat` reads them from it (its answer is not used). Returns the object.
/// Original: `Media::Media` (0x72b1d0, media.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn new_media(this: usize, save: usize) -> usize {
    for field in [media_fields::TRANSFER_INTERESTS, media_fields::INTEREST_CAPACITY, media_fields::INTEREST_COUNT,
                  media_fields::STORY_LOG, media_fields::STORY_LOG_CAPACITY, media_fields::STORY_LOG_COUNT] {
        write_u32(this + field, 0);
    }
    if save != 0 {
        covered!("sx01d_3 media from the save");
        load_media_dat(this, save);
    }
    this
}

/// Comparer for `new_media`: with a save it reads the save item and allocates, so it cannot run twice; only the
/// original runs. The copy is proven by the new career (Rust mode) and by loading the holiday save (levas/N/CARGA).
pub(crate) unsafe extern "thiscall" fn compare_new_media(this: usize, save: usize) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_NEW_MEDIA)(this, save)
}

/// Frees the media object's tables: the transfer interest table and the story log (`free`), each present one freed and
/// its pointer zeroed (the capacities and counts stay).
/// Original: `Media::~Media` (0x72b200, media.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn drop_media(this: usize) {
    for field in [media_fields::TRANSFER_INTERESTS, media_fields::STORY_LOG] {
        let table = read_usize(this + field);
        if table != 0 {
            exe::crt_free(table);
            write_usize(this + field, 0);
        }
    }
}

/// Comparer for `drop_media`: it frees, so it cannot run twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_media(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_MEDIA)(this)
}

/// Reads the media object from the save's "media.dat": nothing (0) without a save or the item. The transfer interest
/// count (`media_fields::INTEREST_COUNT`, also the capacity), the 25-byte transfer interest records (`malloc`) sorted
/// with `compare_id_pair_keys`, the story log count (`STORY_LOG_COUNT`, also the capacity) and its records: 23 bytes,
/// or 22 bytes converted (`media_convert_old_story_log`) when `G_GAME_DATA_VERSION` (in absolute value) is below
/// 0x3e037; sorted with `compare_story_log_records`. The item closed, 1. A short read or a failed allocation (with a
/// count) shows the media.cpp "Error" box (lines 0xa5, 0xb1, 0xb9, 0xc4, 0xcf, 0xd8, 0xdf, 0xf5) and answers 0 with the
/// item left open (the original's leak).
/// Original: `Media::load_media_dat` (0x72b240, media.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn load_media_dat(this: usize, save: usize) -> u8 {
    if save == 0 {
        return 0;
    }
    let mut z = exe::zopen(save, MEDIA_DAT, 0, 0x16, 4);
    if z == 0 {
        return 0;
    }
    covered!("sx01d_3 load media.dat");
    let fail = |row: u32| {
        show_error_box(MEDIA_CPP_PATH, row);
        0u8
    };
    let count = this + media_fields::INTEREST_COUNT;
    if exe::zread(count, 4, 1, z) != 1 {
        return fail(0xa5);
    }
    write_u32(this + media_fields::INTEREST_CAPACITY, read_u32(count));
    let interests = exe::crt_malloc(read_u32(count).wrapping_mul(0x19));
    write_usize(this + media_fields::TRANSFER_INTERESTS, interests);
    if interests == 0 && read_u32(this + media_fields::INTEREST_CAPACITY) != 0 {
        return fail(0xb1);
    }
    let n = read_u32(count);
    if exe::zread(interests, 0x19, n, z) != n {
        return fail(0xb9);
    }
    exe::crt_qsort(interests, n, 0x19, MEDIA_INTEREST_ORDER);
    let logged = this + media_fields::STORY_LOG_COUNT;
    if exe::zread(logged, 4, 1, z) != 1 {
        return fail(0xc4);
    }
    write_u32(this + media_fields::STORY_LOG_CAPACITY, read_u32(logged));
    let log = exe::crt_malloc(read_u32(logged).wrapping_mul(0x17));
    write_usize(this + media_fields::STORY_LOG, log);
    if log == 0 && read_u32(this + media_fields::STORY_LOG_CAPACITY) != 0 {
        return fail(0xcf);
    }
    if read_i32(G_GAME_DATA_VERSION).wrapping_abs() < MEDIA_LOG_23_BYTES_VERSION {
        covered!("sx01d_3 old story log");
        let old = exe::crt_malloc(read_u32(this + media_fields::STORY_LOG_CAPACITY).wrapping_mul(0x16));
        if old == 0 && read_u32(this + media_fields::STORY_LOG_CAPACITY) != 0 {
            return fail(0xd8);
        }
        if exe::zread(old, 0x16, read_u32(logged), z) != read_u32(logged) {
            return fail(0xdf);
        }
        media_convert_old_story_log(this, old);
        exe::crt_free(old);
    } else if exe::zread(log, 0x17, read_u32(logged), z) != read_u32(logged) {
        return fail(0xf5);
    }
    exe::crt_qsort(read_usize(this + media_fields::STORY_LOG), read_u32(logged), 0x17, MEDIA_STORY_LOG_ORDER);
    exe::zclose(&mut z);
    1
}

/// Comparer for `load_media_dat`: it reads the save item and allocates, so it cannot run twice; only the original
/// runs. The copy is proven by loading the holiday save in the save proof (levas/N/CARGA).
pub(crate) unsafe extern "thiscall" fn compare_load_media_dat(this: usize, save: usize) -> u8 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u8>(IDX_LOAD_MEDIA_DAT)(this, save)
}

/// Writes the media object into the save's "media.dat": the transfer interest count (`media_fields::INTEREST_COUNT`),
/// its 25-byte records, the story log count (`STORY_LOG_COUNT`) and its 23-byte records; the item closed, 1. Without a
/// save (line 0x112), without the item (0x11a) or on a short write (0x121, 0x129, 0x130, 0x138) the media.cpp "Error"
/// box and 0, with the item left open (the original's leak).
/// Original: `Media::save_media_dat` (0x72b5f0, media.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn save_media_dat(this: usize, save: usize) -> u8 {
    const MEDIA_CPP_PATH: usize = 0xa17bec; // "E:\dev\CM3\cm3 00-01\cm3\code\media.cpp"
    let fail = |row: u32| {
        show_error_box(MEDIA_CPP_PATH, row);
        0u8
    };
    if save == 0 {
        return fail(0x112);
    }
    let mut z = exe::zopen(save, 0xa17c14usize, 1, 0x16, 4); // "media.dat"
    if z == 0 {
        return fail(0x11a);
    }
    covered!("sx01d_4 save media.dat");
    let interest_count = this + media_fields::INTEREST_COUNT;
    if exe::zwrite(interest_count, 4, 1, z) != 1 {
        return fail(0x121);
    }
    if exe::zwrite(read_usize(this + media_fields::TRANSFER_INTERESTS), 0x19, read_u32(interest_count), z) != read_u32(interest_count) {
        return fail(0x129);
    }
    let log_count = this + media_fields::STORY_LOG_COUNT;
    if exe::zwrite(log_count, 4, 1, z) != 1 {
        return fail(0x130);
    }
    if exe::zwrite(read_usize(this + media_fields::STORY_LOG), 0x17, read_u32(log_count), z) != read_u32(log_count) {
        return fail(0x138);
    }
    exe::zclose(&mut z);
    1
}

/// Comparer for `save_media_dat`: it writes the save item, so it cannot run twice; only the original runs. The copy is
/// proven by the save proof (the .qst written by the original and by the copy, item by item).
pub(crate) unsafe extern "thiscall" fn compare_save_media_dat(this: usize, save: usize) -> u8 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u8>(IDX_SAVE_MEDIA_DAT)(this, save)
}

/// Converts the old 22-byte story log records (game data before `MEDIA_LOG_23_BYTES_VERSION`) into the 23-byte
/// `story_log_entry`: the date (`Date::operator=`), +8 and +0xc as they are, the byte +0x10, the story code +0x11 from
/// a byte to a word (sign-extended) and the dword +0x12 to +0x13.
pub(crate) unsafe fn media_convert_old_story_log(this: usize, old: usize) {
    let log = read_usize(this + media_fields::STORY_LOG);
    for k in 0..read_i32(this + media_fields::STORY_LOG_CAPACITY).max(0) as usize {
        let (o, n) = (old + k * 0x16, log + k * 0x17);
        write_u32(n + 0xc, read_u32(o + 0xc));
        let mut date = [0u8; 8];
        exe::date_operator_3d(n, date.as_mut_ptr() as usize, o);
        write_i16(n + 0x11, read_i8(o + 0x11) as i16);
        write_u32(n + story_log_entry::TYPE, read_u32(o + story_log_entry_old::TYPE));
        write_u8(n + 0x10, read_u8(o + 0x10));
        write_u32(n + 8, read_u32(o + 8));
    }
}

/// The source path of media.cpp in the "Error" box ("E:\dev\CM3\cm3 00-01\cm3\code\media.cpp").
pub(crate) const MEDIA_CPP_PATH: usize = 0xa17bec;

/// The save item "media.dat".
pub(crate) const MEDIA_DAT: usize = 0xa17c14;

/// `compare_id_pair_keys` (0x757ea0, cdecl), the order of the transfer interest table.
pub(crate) const MEDIA_INTEREST_ORDER: usize = 0x757ea0;

/// `compare_story_log_records` (0x757ee0, cdecl), the order of the story log.
pub(crate) const MEDIA_STORY_LOG_ORDER: usize = 0x757ee0;

/// The game data version from which the story log records are 23 bytes (before it, 22).
pub(crate) const MEDIA_LOG_23_BYTES_VERSION: i32 = 0x3e037;

/// Posts the praise story about a player (news item 0xbdd), raises his reputations and lets the computer manager
/// answer it at once.
///
/// Nothing without the player, his `.player()` sheet, a staff id other than 0 (a defect of the original: the person
/// with id 0 is never praised), a `.current_reputation()` of at least 3500, his `.nation()`, the club, its `.manager()`
/// and `.nation()`. A club that is not a national team (`exe::database_is_national_team`) needs a division other than
/// 0x9cf764 and the player's contract with it (`exe::contract_manager_get_contract_for_club`).
///
/// The slots: 0..3 the player and his names (the common name -1 when he has none), 4 the club id, 5 the kind
/// (`praise_story_kind`; the world stage 0x33 and the competition 0x34 passed in are kept); nothing when the story is
/// already logged (`exe::media_has_logged_story` with 0xbdd and the kind); 6 the board confidence below 4000
/// (`board_record::CONFIDENCE`), 7 his nation id, 8 the kind's draw, 9..12 the club's manager and his names, 13 the
/// computer manager's response (`exe::media_pick_ai_manager_response`, for a club that is not human; otherwise 0), 14
/// his strength flags (`exe::staff_get_player_strength_flags`), 15 his position mask (`exe::formation_get_position_mask`),
/// 16 the competition id: for the competition the fixture's (or, without one, as the world stage, the nation's current
/// competition, `exe::nationalteams_get_current_competition`, nothing without it), otherwise the club's division; the
/// match and transfer slots (`praise_story_match_and_transfer`); the former international pundit and his names
/// (`exe::media_pick_former_international_pundit`, -1 × 4 without one), the next hosts of the competition
/// (`exe::hostcountry_find_next_hosts`, 0 and -1 by default), the shoot-out (1 won, 2 lost, otherwise 0), the pundit's
/// job and club (club job first, then national job; -1 × 2 without), the outlet (`exe::media_pick_outlet_type_for_person`),
/// the pundit of the outlet (`exe::punditlist_pick_random_pundit` with the club's nation), his age and whether he is a
/// goalkeeper (20).
///
/// The world stage goes to every manager when his world reputation plus the club's is above 13750, otherwise to the
/// continent of the club's nation; the competition to every manager; the others to every human club following him
/// (`exe::transfer_manager_collect_player_news_recipients` with 0x25a, up to 30). Then the story is logged (`log_story`
/// with the response), his current and home reputations rise by 200 and the world one by 100 (each up to 10000), he
/// goes onto the clubs' shortlists (`exe::shortlist_manager_add_player_to_club_shortlists`), the chairman of a random
/// club of the same nation favours him (`exe::staff_add_favoured_staff`) and, for a club that is not human, the
/// computer manager's response is applied (`exe::media_apply_player_story_response`).
///
/// Called by the daily loop (0x5d02ab, 0x5d05f7, 0x5d0e1a) and the match day (0x6b715b); behind the post-match gate
/// (`POS_PROLOGUES`, match_day.rs).
/// Original: `Media::post_player_praise_story` (0x744240, media.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn post_player_praise_story(this: usize, player: usize, club: usize, kind: u32, fixture: usize) {
    let (player, club) = (Staff(player), Club(club));
    if player.is_null() || player.player().is_null() || read_i32(player.addr()) == 0 || player.player().current_reputation() < 0xdac || player.nation().is_null() {
        return;
    }
    if club.is_null() || club.manager().is_null() || club.nation().is_null() {
        return;
    }
    let mut contract = Contract(0);
    if exe::database_is_national_team(club) == 0 {
        let division = club.division();
        if division.is_null() || read_i32(division.addr()) == read_i32(KEY_CLUB_COMP_A_LOWER_DIVISION) {
            return; // 0x9cf764: the id of a division that gets no praise
        }
        contract = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), player, club));
        if contract.is_null() {
            return;
        }
    }
    covered!("sx01e_1 praise story");
    let first_draw = exe::utils_random(2) as u32;
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let mut s = NewsSlots { n: local.as_mut_ptr() as usize, k: 0 };
    exe::new_newsitem(s.n, 0xbdd, 0);
    set_person_name_slots_or_none(s.n, 0, player);
    s.k = 4;
    s.put(read_u32(club.addr()));
    let (kind, draw) = praise_story_kind(player, club, kind as u8, contract, first_draw);
    s.put(kind as i8 as i32 as u32);
    if exe::media_has_logged_story(this, player, club, 0xbdd, kind as u32, core::ptr::null()) != 0 {
        return;
    }
    s.put((read_i16(manager_manager_row(club) + board_record::CONFIDENCE) < 4000) as u32);
    s.put(read_u32(player.nation().addr()));
    s.put(draw);
    s.put_person(club.manager());
    let response = if media_is_human_club(club.addr(), 0, 1) == 0 { exe::media_pick_ai_manager_response(this, club.manager(), player, kind as u32) } else { 0 };
    s.put(response);
    s.put(exe::staff_get_player_strength_flags(player, club));
    s.put(exe::formation_get_position_mask(player.player()) as i16 as i32 as u32);
    let comp_id = if kind == PRAISE_COMPETITION && fixture != 0 {
        read_u32(fixture) // fixture::COMP_ID
    } else if kind == PRAISE_WORLD_STAGE || kind == PRAISE_COMPETITION {
        let teams = read_usize(G_NATIONAL_TEAMS);
        if exe::nationalteams_get_current_competition(teams, club.nation()) == 0 {
            return;
        }
        read_u32(exe::nationalteams_get_current_competition(teams, club.nation()))
    } else {
        read_u32(club.division().addr())
    };
    s.put(comp_id);
    praise_story_match_and_transfer(&mut s, player, club, fixture);
    let pundit = Staff(exe::media_pick_former_international_pundit(this, club, player));
    if pundit.is_null() {
        for _ in 0..4 {
            s.put(u32::MAX);
        }
    } else {
        s.put_person(pundit);
    }
    let (mut hosts, mut next_hosts) = (0u32, u32::MAX);
    exe::hostcountry_find_next_hosts(read_usize(G_HOST_COUNTRY), comp_id, &mut hosts, &mut next_hosts);
    s.put(hosts);
    s.put(next_hosts);
    s.put(if fixture != 0 { news_shootout_result(Fixture(fixture), club).unwrap_or(0) } else { 0 });
    if !pundit.is_null() && !pundit.club_job().is_null() {
        s.put(pundit.job_for_club() as i8 as i32 as u32);
        s.put(read_u32(pundit.club_job().addr()));
    } else if !pundit.is_null() && !pundit.national_job().is_null() {
        s.put(pundit.job_for_nation() as i8 as i32 as u32);
        s.put(read_u32(pundit.national_job().addr()));
    } else {
        s.put(u32::MAX);
        s.put(u32::MAX);
    }
    let outlet = exe::media_pick_outlet_type_for_person(player);
    s.put(outlet);
    let nation = club.nation();
    s.put(exe::punditlist_pick_random_pundit(read_usize(G_PUNDIT_LIST), club, outlet, if nation.is_null() { -1 } else { read_i32(nation.addr()) }) as u32);
    s.put(player.age() as i8 as i32 as u32);
    s.put((player.player().goalkeeper() == 0x14) as u32);
    let mut clubs = [0usize; 30];
    let count = if read_usize(G_TRANSFER_MANAGER) != 0 { player_news_recipients(player, 0x25a, clubs.as_mut_ptr(), 0x1e) as i8 } else { 0 };
    let news = read_usize(G_NEWS);
    if kind == PRAISE_WORLD_STAGE {
        if player.player().world_reputation() as i32 + club.reputation() as i32 > 0x35b6 {
            exe::news_send_to_all_managers(news, s.n);
        } else {
            exe::news_send_to_continent_managers(news, s.n, nation.continent());
        }
    } else if kind == PRAISE_COMPETITION {
        exe::news_send_to_all_managers(news, s.n);
    } else {
        for &c in clubs.iter().take(count.max(0) as usize) {
            exe::news_send_to_club_manager(news, s.n, c);
        }
    }
    log_story(this, player.addr(), club.addr(), 0xbdd, kind as u32, response);
    let sheet = player.player();
    sheet.set_current_reputation(sheet.current_reputation().wrapping_add(200).min(10000));
    sheet.set_home_reputation(sheet.home_reputation().wrapping_add(200).min(10000));
    sheet.set_world_reputation(sheet.world_reputation().wrapping_add(100).min(10000));
    exe::shortlist_manager_add_player_to_club_shortlists(read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SHORTLIST_MANAGER), player, 1);
    let other = club_at(exe::utils_random(read_i32(G_CLUB_COUNT)) as isize);
    if !other.nation().is_null() && other.nation() == club.nation() {
        exe::staff_add_favoured_staff(other.chairman(), player, 1);
    }
    if media_is_human_club(club.addr(), 0, 1) == 0 {
        exe::media_apply_player_story_response(this, player, club, kind as u32, response);
    }
}

/// Comparer for `post_player_praise_story`: it draws, posts news and changes reputations, so it cannot run twice; only
/// the original runs (in the comparison mode the post-match gate of 0x744240 is installed first and keeps the address,
/// see the item).
pub(crate) unsafe extern "thiscall" fn compare_post_player_praise_story(this: usize, player: usize, club: usize, kind: u32, fixture: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, usize)>(IDX_POST_PLAYER_PRAISE_STORY)(this, player, club, kind, fixture)
}

/// Creates a media story about a player (news item 0xbd0), refining the kind asked for from his form, contract and
/// character, and the computer manager's response.
///
/// Nothing without the player, his `.player()` sheet with a `.current_reputation()` of at least 3500, his
/// `.nation()`, the club, its `.nation()`, `.stadium()` with a city and `.manager()`. The contract is his with his
/// club job's club or, failing that, with the club (`exe::contract_manager_get_contract_for_club`); nothing without
/// one. Without a club job the original first reads an uninitialised stack slot as the contract (a defect; here
/// none). The rival manager comes from `exe::media_pick_rival_manager_id`.
///
/// The kind (`media_story_kind`, which may post the outburst instead), then nothing when the story is already logged
/// (`exe::media_has_logged_story` with 0xbd0). The slots: 0..3 the player and his names (the common name -1 when he
/// has none), 4 the club id, 5 the variant (`media_story_variant`), 6 the outlet
/// (`exe::media_pick_outlet_type_for_person`), 7 his nation id, 8 the stadium's city id, 9 the kind, 10 the computer
/// manager's response (`exe::media_pick_ai_manager_response`, for a club that is not human; otherwise 0), 11..14 the
/// rival manager and his names (-1 × 4 without one), 15 the contract's `.unhappy_flag()` up to 1, 16 the high nibble
/// of the `.squad_status()`, 17 his age, 18 his weakness flags (`staff_get_player_weakness_flags`) without 8 when his
/// stat 6 (`exe::playerstats_get_stat`) is below 20. Then the team takeover (`media_story_team_takeover`) may post
/// another story and stop. 0x17..0x1a the club's manager and his names, 0x1b the rival manager's club id (-1), and the
/// tail (`media_story_tail_slots`) with the pundit (`exe::punditlist_pick_random_pundit` with the club's nation).
///
/// It goes to every human club following the player (`exe::transfer_manager_collect_player_news_recipients` with
/// 0x2da, up to 30) and is logged (`log_story` with the response). For a kind other than 0x13 with random(pressure)
/// < random(5), or with a morale below −70 − professionalism, the contract gets the event flag 0x40000
/// (`exe::staff_contract_apply_event_flags`); the morale moves by random(pressure − 30), within ±100. Kinds 0x1e and
/// 0x20 let the squad react (`exe::media_apply_squad_reaction_to_player_story`); the others, when random(150) is below
/// the chairman's interference and the contract has grievances, make the chairman dislike him
/// (`exe::staff_add_disliked_staff`). Last, for a club that is not human, the computer manager's response is applied
/// (`exe::media_apply_player_story_response`).
///
/// Called by the post-match events (0x6b7012, 0x6b75fd, 0x6b796e), the daily loop (0x5cff53, 0x5d0a64...), 0x4194e0
/// and 0x7581b2; behind the post-match gate (`POS_PROLOGUES`, match_day.rs).
/// Original: `Media::create_player_media_story` (0x72c1f0, media.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn create_player_media_story(this: usize, player: usize, club: usize, kind: u32, fixture: usize, person: usize) {
    let mut record = [0u8; 0x20]; // the 0x1f-byte match record
    exe::date_date_54a110(record.as_mut_ptr() as usize);
    let (player, club, person) = (Staff(player), Club(club), Staff(person));
    if player.is_null() || player.player().is_null() || player.player().current_reputation() < 0xdac || player.nation().is_null() {
        return;
    }
    if club.is_null() || club.nation().is_null() || club.stadium().is_null() || read_usize(club.stadium().addr() + stadium::CITY) == 0 || club.manager().is_null() {
        return;
    }
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let mut s = NewsSlots { n: local.as_mut_ptr() as usize, k: 0 };
    exe::new_newsitem(s.n, 0xbd0, 0);
    set_person_name_slots_or_none(s.n, 0, player);
    s.k = 4;
    s.put(read_u32(club.addr()));
    let contracts = read_usize(G_CONTRACT_MANAGER);
    let mut contract = Contract(0);
    if !player.club_job().is_null() {
        contract = Contract(exe::contract_manager_get_contract_for_club(contracts, player, player.club_job()));
    }
    if contract.is_null() {
        contract = Contract(exe::contract_manager_get_contract_for_club(contracts, player, club));
        if contract.is_null() {
            return;
        }
    }
    let manager = club.manager();
    let rival = exe::media_pick_rival_manager_id(this, club);
    let mut score = media_story_temper(player, contract);
    let Some(kind) = media_story_kind(this, player, club, contract, kind, &mut score) else {
        return;
    };
    if exe::media_has_logged_story(this, player, club, 0xbd0, kind, core::ptr::null()) != 0 {
        return;
    }
    covered!("sx01e_2 media story");
    s.put(media_story_variant(player, kind, rival) as u32);
    let outlet = exe::media_pick_outlet_type_for_person(player);
    s.put(outlet);
    s.put(read_u32(player.nation().addr()));
    s.put(read_u32(read_usize(club.stadium().addr() + stadium::CITY)));
    s.put(kind as u16 as i16 as i32 as u32);
    let response = if media_is_human_club(club.addr(), 0, 1) == 0 { exe::media_pick_ai_manager_response(this, manager, player, kind) } else { 0 };
    s.put(response);
    if rival == -1 {
        for _ in 0..4 {
            s.put(u32::MAX);
        }
    } else {
        let r = staff_at(rival as isize);
        s.put(rival as u32);
        for name in [r.first_name(), r.second_name(), r.common_name()] {
            s.put(read_u32(name + names::ID));
        }
    }
    s.put((contract.unhappy_flag() <= 1) as u32);
    s.put((contract.squad_status() >> 4) as u32);
    s.put(player.age() as i8 as i32 as u32);
    let mut flags = staff_get_player_weakness_flags(player.addr(), club.addr());
    let stat = exe::playerstats_get_stat(read_usize(G_PLAYER_STATS), player.player(), 6, 1, 6.5);
    if flags & 8 != 0 && stat < read_f32(rdata::F32_20) as f64 {
        flags ^= 8;
    }
    s.put(flags);
    if media_story_team_takeover(this, player, club, contract, flags, score) {
        return;
    }
    s.k = 0x17;
    s.put_person(manager);
    let rival_club = if rival > -1 { staff_at(rival as isize).club_job() } else { Club(0) };
    s.put(if rival_club.is_null() { u32::MAX } else { read_u32(rival_club.addr()) });
    let nation = club.nation();
    let pundit = exe::punditlist_pick_random_pundit(read_usize(G_PUNDIT_LIST), club, outlet, if nation.is_null() { -1 } else { read_i32(nation.addr()) }) as u32;
    media_story_tail_slots(&mut s, &mut record, player, club, kind, fixture, person, pundit);
    let mut clubs = [0usize; 30];
    let count = if read_usize(G_TRANSFER_MANAGER) != 0 { player_news_recipients(player, 0x2da, clubs.as_mut_ptr(), 0x1e) as i8 } else { 0 };
    for &c in clubs.iter().take(count.max(0) as usize) {
        exe::news_send_to_club_manager(read_usize(G_NEWS), s.n, c);
    }
    log_story(this, player.addr(), club.addr(), 0xbd0, kind, response);
    let professionalism = player.professionalism() as i32;
    let pressured = kind as u16 != 0x13 && exe::utils_random(player.pressure() as i32) < exe::utils_random(5);
    if pressured || (contract.morale() as i32) < -0x46 - professionalism {
        exe::staff_contract_apply_event_flags(contract, 0x40000, 0);
    }
    let change = exe::utils_random(player.pressure() as i32 - 0x1e) as i8;
    let morale = change as i32 + contract.morale() as i32;
    contract.set_morale(if morale > 100 { 100 } else if morale < -100 { -100 } else { change.wrapping_add(contract.morale()) });
    if kind as u16 == 0x1e || kind as u16 == 0x20 {
        exe::media_apply_squad_reaction_to_player_story(this, kind, player, club, core::ptr::null_mut(), u32::MAX);
    } else {
        let chairman = club.chairman();
        if !chairman.is_null() && !chairman.non_player().is_null() && (chairman.non_player().interference() as i32) > exe::utils_random(0x96) && contract.grievances() != 0 {
            exe::staff_add_disliked_staff(chairman, player, 1);
        }
    }
    if media_is_human_club(club.addr(), 0, 1) == 0 {
        exe::media_apply_player_story_response(this, player, club, kind, response);
    }
}

/// Comparer for `create_player_media_story`: it draws, posts news and changes the contract, so it cannot run twice;
/// only the original runs (in the comparison mode the post-match gate of 0x72c1f0 is installed first and keeps the
/// address, see the item).
pub(crate) unsafe extern "thiscall" fn compare_create_player_media_story(this: usize, player: usize, club: usize, kind: u32, fixture: usize, person: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, usize, usize)>(IDX_CREATE_PLAYER_MEDIA_STORY)(this, player, club, kind, fixture, person)
}

/// The praise story's kind and the draw of slot 8. The world stage and the competition keep their kind (draw 4).
/// Otherwise, with random(3) ≠ 0 and today before the day he joined the club plus 30 + random(150) days, he impresses
/// (draw 3); then the young kinds (under 22 without caps, `praise_kind_young`); then his attitude (over 30, leadership
/// and professionalism above 15, more than 400 days at the club, a current reputation above 7250 and random(3) = 0),
/// which keeps the first draw (`first_draw`, random(2)); then the older kinds (`praise_kind_senior`).
pub(crate) unsafe fn praise_story_kind(player: Staff, club: Club, kind: u8, contract: Contract, first_draw: u32) -> (u8, u32) {
    if kind == PRAISE_WORLD_STAGE || kind == PRAISE_COMPETITION {
        return (kind, exe::utils_random(4) as u32);
    }
    if exe::utils_random(3) != 0 {
        let mut settled = [0u8; 8];
        let days = exe::utils_random(0x96) + 0x1e;
        let settled = exe::date_add_days(player.addr() + staff::DATE_JOINED_CLUB, settled.as_mut_ptr() as usize, days as u32);
        if media_date_before(G_CURRENT_DATE, settled) {
            covered!("sx01e_1 praise impresses");
            return (PRAISE_IMPRESSES, exe::utils_random(3) as u32);
        }
    }
    let age = player.age() as i8 as i32;
    if age < 0x16 && player.int_apps() == 0 {
        return praise_kind_young(player, club, contract);
    }
    let sheet = player.player();
    if age > 0x1e
        && sheet.leadership() > 0xf
        && exe::date_days_since(G_CURRENT_DATE, player.date_joined_club() as u32, player.date_joined_club_leap_year() as u32) > 400
        && sheet.current_reputation() > 0x1c52
        && player.professionalism() > 0xf
        && exe::utils_random(3) == 0
    {
        covered!("sx01e_1 praise attitude");
        return (PRAISE_ATTITUDE, first_draw);
    }
    praise_kind_senior(player, club)
}

/// The slots after the match (from 0x11): with a match 1, the match record and the shoot-out comes later; without
/// one 0. Then the transfer slots: with a future transfer (`exe::transfer_manager_get_future_transfer`) the buying
/// club's id (+8 of the offer, `exe::transfer_manager_get_offer_slot`), 1 and the transfer date (day signed, year);
/// otherwise his club's id (-1 without one), 0, -1, -1. Then the state nibble without a future transfer (0 with one).
pub(crate) unsafe fn praise_story_match_and_transfer(s: &mut NewsSlots, player: Staff, club: Club, fixture: usize) {
    s.k = 0x11;
    if fixture != 0 {
        let mut record = [0u8; 0x20]; // the 0x1f-byte match record
        exe::date_date_54a110(record.as_mut_ptr() as usize);
        s.put(1);
        exe::fill_match_record_from_fixture(fixture, club, record.as_mut_ptr() as usize);
        exe::write_match_record_to_news(record.as_mut_ptr() as usize, s.n, &mut s.k);
    } else {
        s.put(0);
    }
    let transfers = read_usize(G_TRANSFER_MANAGER);
    let mut future = 0usize;
    if exe::transfer_manager_get_future_transfer(transfers, player, &mut future as *mut usize as u32) != 0 {
        covered!("sx01e_1 praise with a future transfer");
        let offer = read_usize(exe::transfer_manager_get_offer_slot(transfers, read_i32(future + 8)));
        s.put(read_u32(offer + 8)); // the buying club's id
        s.put(1);
        s.put(read_i16(future) as i32 as u32); // the transfer date: day
        s.put(read_u16(future + 2) as u32); // year
    } else {
        s.put(if player.club_job().is_null() { u32::MAX } else { read_u32(player.club_job().addr()) });
        s.put(0);
        s.put(u32::MAX);
        s.put(u32::MAX);
    }
    s.put(if exe::transfer_manager_get_future_transfer(transfers, player, 0) == 0 { staff_state_nibble(player) as u32 } else { 0 });
}

/// The player's temper score for the media story: with one of the contract grievances 0x30321, 3 for a
/// professionalism of 1, 2 below 6, 1 below 15, +1 for an ambition above 15, +2 for a temperament of 1 and +1 below 6,
/// +1 for a pressure below 10; without them, 1 for a professionalism of 1.
pub(crate) unsafe fn media_story_temper(player: Staff, contract: Contract) -> i8 {
    let professionalism = player.professionalism();
    if contract.is_null() || contract.grievances() & 0x30321 == 0 {
        return (professionalism == 1) as i8;
    }
    let mut score: i8 = if professionalism == 1 {
        3
    } else if professionalism < 6 {
        2
    } else if professionalism < 0xf {
        1
    } else {
        0
    };
    if player.ambition() > 0xf {
        score += 1;
    }
    if player.temperament() == 1 {
        score += 2;
    }
    if player.temperament() < 6 {
        score += 1;
    }
    if player.pressure() < 10 {
        score += 1;
    }
    score
}

/// The kind of the player's media story, refined from the kind asked for (0 = criticism of form, 1, 2 = criticism of
/// contract talk, 0xd, 0x23...). `None` when the player blew up instead (`post_player_outburst_record` with 0x1e).
///
/// 1. For kinds 0, 1, 2 and 0x23, a professionalism below the temper score + 6, loyalty below 15 and temperament below
///    10: when random(morale) < random(-75) and random(professionalism) < random(score + 10), kind 2 becomes 0x1e with
///    random(3) = 0, otherwise random(4) = 0 gives 0x20 and anything else the outburst.
/// 2. A logged story about him answered with 2 adds 5 to the score.
/// 3. Loyalty below 15, temperament below 10, professionalism below score + 6 and random(professionalism) <
///    random(score + 7): kinds 0, 2 and 0xd become 0x21; the others, with a logged story answered with 2 and a manager
///    at the club for more than 45 days, 0x22.
/// 4. Otherwise kinds 0 and 2: younger than 18 + random(2), a current reputation below random(7000) and a deserved
///    squad status of 1, 2 or 3 (`exe::contract_manager_get_deserved_squad_status`) give 7; otherwise a goalkeeper over
///    34, a defender over 33 or any other player over 32 gives 4 with random(3) = 0.
/// 5. The contract grievances 0x2000 or 8 with random(professionalism) < random(10) + 5 give 0x21; otherwise kind 2
///    with a wage above 7500 and a squad status 0x10, 0x20 or 0x30 gives 9 when random(consistency) < random(25).
/// 6. A goalkeeper's kinds 0, 2 and 0xd become 0xe.
pub(crate) unsafe fn media_story_kind(this: usize, player: Staff, club: Club, contract: Contract, kind: u32, score: &mut i8) -> Option<u32> {
    let sheet = player.player();
    let mut kind = kind;
    let is = |kind: u32, kinds: &[u16]| kinds.contains(&(kind as u16));
    let professionalism = player.professionalism() as i32;
    if is(kind, &[0, 2, 0x23, 1]) && professionalism < *score as i32 + 6 && player.loyalty() < 0xf && player.temperament() < 10 {
        let morale = exe::utils_random(contract.morale() as i32);
        if morale < exe::utils_random(-0x4b) {
            let limit = exe::utils_random(*score as i32 + 10);
            if exe::utils_random(professionalism) < limit {
                if exe::utils_random(3) == 0 && kind as u16 == 2 {
                    kind = 0x1e;
                } else if exe::utils_random(4) == 0 {
                    kind = 0x20;
                } else {
                    covered!("sx01e_2 media story outburst");
                    post_player_outburst_record(this, player, club, 0x1e);
                    return None;
                }
            }
        }
    }
    if has_logged_response_two(this, player) {
        *score += 5;
    }
    let mut refined = None;
    if player.loyalty() < 0xf && player.temperament() < 10 && professionalism < *score as i32 + 6 {
        let limit = exe::utils_random(*score as i32 + 7);
        if exe::utils_random(professionalism) < limit {
            if is(kind, &[0, 2, 0xd]) {
                refined = Some(0x21);
            } else if has_logged_response_two(this, player) {
                let manager = club.manager();
                if !manager.is_null() && exe::date_days_since(G_CURRENT_DATE, manager.date_joined_club() as u32, manager.date_joined_club_leap_year() as u32) > 0x2d {
                    refined = Some(0x22);
                }
            }
        }
    }
    if let Some(k) = refined {
        kind = k;
    } else if is(kind, &[0, 2])
        && (player.age() as i8 as i32) < exe::utils_random(2) + 0x12
        && (sheet.current_reputation() as i32) < exe::utils_random(7000)
        && (1..=3).any(|s| exe::contract_manager_get_deserved_squad_status(read_usize(G_CONTRACT_MANAGER), player, contract) == s)
    {
        kind = 7;
    } else if is(kind, &[0, 2]) {
        let age = player.age() as i8;
        let old = if sheet.goalkeeper() == 0x14 { age > 0x22 } else if sheet.defender() == 0x14 { age > 0x21 } else { age > 0x20 };
        if old && exe::utils_random(3) == 0 {
            kind = 4;
        }
    }
    let grievances = contract.grievances();
    if (grievances & 0x2000 != 0 || grievances & 8 != 0) && exe::utils_random(professionalism) < exe::utils_random(10) + 5 {
        kind = 0x21;
    } else if kind as u16 == 2 && contract.wage() > 0x1d4c && matches!(contract.squad_status() & 0xf0, 0x30 | 0x10 | 0x20) {
        if exe::utils_random(sheet.consistency() as i32) < exe::utils_random(0x19) {
            kind = 9;
        }
    }
    if sheet.goalkeeper() == 0x14 && is(kind, &[0, 2, 0xd]) {
        kind = 0xe;
    }
    Some(kind)
}

/// The variant of the media story (slot 5), by kind: 0 random(12); 1 random(4) within a year at the club, then
/// random(2) + 4 up to 32 or random(3) + 4 older; 2 random(1); 3 random(5) for a capped player under 32 with a current
/// reputation above 6250, otherwise random(4) + 1; 4 and 0x20 random(3); 5, 7, 8 and 0x22 random(2); 9 from the rival
/// manager (without one random(4) + 2; random(his +0x5d) < random(20) gives random(2), otherwise random(6)), a 3 under
/// 21 with a current reputation above 6250 becoming random(2) + 4; 0xd and 0x21 random(4); 0xe by consistency below 6
/// (random(4) within a year, random(5) after) or not (random(2) + 2 within a year, random(3) + 2 after); 0x11
/// random(3); 0x23 3 up to 23 with a current reputation up to 6250, otherwise random(3); the others 0.
pub(crate) unsafe fn media_story_variant(player: Staff, kind: u32, rival: i32) -> i32 {
    let sheet = player.player();
    let age = player.age() as i8;
    let days_at_club = || exe::date_days_since(G_CURRENT_DATE, player.date_joined_club() as u32, player.date_joined_club_leap_year() as u32);
    let random = |n: i32| exe::utils_random(n);
    match kind as u16 as i16 {
        0 => random(12),
        1 => {
            if days_at_club() < 0x16d {
                random(4)
            } else if age > 0x20 {
                random(3) + 4
            } else {
                random(2) + 4
            }
        }
        2 => random(1),
        3 => {
            if player.int_apps() != 0 && age < 0x20 && sheet.current_reputation() > 0x186a {
                random(5)
            } else {
                random(4) + 1
            }
        }
        4 | 0x20 => random(3),
        5 | 7 | 8 | 0x22 => random(2),
        9 => {
            let v = if rival == -1 {
                random(4) + 2
            } else {
                let temper = random(staff_at(rival as isize).temperament() as i32);
                if temper < random(0x14) { random(2) } else { random(6) }
            };
            if v == 3 && age < 0x15 && sheet.current_reputation() > 0x186a {
                random(2) + 4
            } else {
                v
            }
        }
        0xd | 0x21 => random(4),
        0xe => {
            let settled = days_at_club() > 0x16d;
            match (sheet.consistency() < 6, settled) {
                (true, false) => random(4),
                (true, true) => random(5),
                (false, false) => random(2) + 2,
                (false, true) => random(3) + 2,
            }
        }
        0x11 => random(3),
        0x23 => {
            if age > 0x17 || sheet.current_reputation() > 0x186a {
                random(3)
            } else {
                3
            }
        }
        _ => 0,
    }
}

/// The team story that may replace the player's media story when his weakness flags have 0x200200 and none of 0x180:
/// with his attribute 0xc above random(4) + the club reputation / 1250 + 8 and the club's division object in
/// `G_COMP_OBJECT_TABLE`, either his outburst (kind 0x52: loyalty below 15, professionalism below the score + 5 and
/// random(loyalty − trunc(morale × −0.1) + professionalism) < random(50)), or, with the division's stats (+8), a
/// stat 3 of the club up to 0, its stat 1 × 1.4 above its stat 10 and random(4) = 0, when he holds a selection slot
/// 0..10 (`exe::tactics_find_selection_slot`) whose position (`exe::formation_get_slot_position` of the club's tactic)
/// has 0x40, the team story 0x52 about him (`exe::media_post_team_media_story`). True when one of them was posted.
pub(crate) unsafe fn media_story_team_takeover(this: usize, player: Staff, club: Club, contract: Contract, flags: u32, score: i8) -> bool {
    if flags & 0x200200 != 0x200200 || flags & 0x180 != 0 {
        return false;
    }
    let threshold = exe::utils_random(4) + club.reputation() as i32 / 1250 + 8;
    if (exe::staff_get_player_attribute(player, 0xc) as i32) <= threshold {
        return false;
    }
    let division = club.division();
    if division.is_null() {
        return false;
    }
    let comp_object = read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add(4 * read_usize(division.addr())));
    if comp_object == 0 {
        return false;
    }
    let loyalty = player.loyalty() as i32;
    let professionalism = player.professionalism() as i32;
    if loyalty < 0xf && professionalism < score as i32 + 5 {
        let morale = ftol(contract.morale() as f64 * read_f64(rdata::F64_NEG_0_1));
        let temper = exe::utils_random(loyalty - morale + professionalism);
        if temper < exe::utils_random(0x32) {
            covered!("sx01e_2 media story team outburst");
            post_player_outburst_record(this, player, club, 0x52);
            return true;
        }
    }
    let stats = read_usize(comp_object + 8);
    if stats == 0 || exe::comp_stats_get_club_stat(stats, club, 3) > read_f32(rdata::F32_0) as f64 {
        return false;
    }
    let lost = exe::comp_stats_get_club_stat(stats, club, 10);
    if exe::comp_stats_get_club_stat(stats, club, 1) * read_f64(rdata::F64_1_4) <= lost || exe::utils_random(4) != 0 {
        return false;
    }
    let slot = exe::tactics_find_selection_slot(read_usize(G_TACTICS), club, player, 0) as i8;
    if !(0..0xb).contains(&slot) {
        return false;
    }
    let tactic = exe::tactics_get_club_tactic(read_usize(G_TACTICS), club, 0);
    if exe::formation_get_slot_position(tactic, slot as u32, 0) & 0x40 == 0 {
        return false;
    }
    covered!("sx01e_2 media story becomes a team story");
    exe::media_post_team_media_story(this, club, 0x52, player.addr() as u32, 0usize, 0, -1);
    true
}

/// The slots from 0x1c: with a match (and a kind other than 0x13) 1, the match record and the shoot-out
/// (`NewsSlots::put_match`), his strength flags, his position mask and the pundit; otherwise 0, the strength flags,
/// the position mask, the pundit, his natural position mask (`exe::staff_get_natural_position_mask`), the club's
/// injured squad count (the original asks `exe::injury_get_player_injury_status` about the player himself once per
/// filled squad slot, a defect: the count is 0 or the number of filled slots), whether the computer manager's man
/// handling is below 10, and the other person with his names (-1 × 4 without him).
pub(crate) unsafe fn media_story_tail_slots(s: &mut NewsSlots, record: &mut [u8; 0x20], player: Staff, club: Club, kind: u32, fixture: usize, person: Staff, pundit: u32) {
    s.k = 0x1c;
    if fixture != 0 && kind as u16 != 0x13 {
        covered!("sx01e_2 media story after a match");
        s.put(1);
        s.put_match(record, Fixture(fixture), club);
        s.put(exe::staff_get_player_strength_flags(player, club));
        s.put(exe::formation_get_position_mask(player.player()) as i16 as i32 as u32);
        s.put(pundit);
        return;
    }
    s.put(0);
    s.put(exe::staff_get_player_strength_flags(player, club));
    s.put(exe::formation_get_position_mask(player.player()) as i16 as i32 as u32);
    s.put(pundit);
    s.put(exe::staff_get_natural_position_mask(player));
    let mut injured: i8 = 0;
    for k in 0..50 {
        if club.squad(k) != 0 && exe::injury_get_player_injury_status(read_usize(G_INJURY), player) == 2 {
            injured += 1;
        }
    }
    s.put(injured as i32 as u32);
    let manager = club.manager();
    let careless = media_is_human_club(club.addr(), 0, 1) == 0 && !manager.is_null() && !manager.non_player().is_null() && (manager.non_player().man_handling() as i8) < 10;
    s.put(careless as u32);
    if person.is_null() {
        for _ in 0..4 {
            s.put(u32::MAX);
        }
    } else {
        s.put_person(person);
    }
}

/// The low nibble of the person's byte `staff_state::STATUS_FLAGS` in the 79-byte staff state table.
pub(crate) unsafe fn staff_state_nibble(person: Staff) -> i32 {
    let row = read_usize(G_STAFF_STATE_TABLE).wrapping_add((read_i32(person.addr()) as usize).wrapping_mul(staff_state::SIZE));
    (read_u8(row + staff_state::STATUS_FLAGS) & 0xf) as i32
}

/// The praise story's kind and the draw of slot 8 (the kinds of a young player). Below 22 without caps: a current
/// reputation above 1.3 × the club's with random(ambition) > random(20) and no offer, or the grievance bit 1 of the
/// contract with no offer and the state nibble at least random(ambition / 2): the big move (draw 6); otherwise in the
/// national squad (class 1 or 2) with a home reputation above 4250 and above 30 × the nation's, the future
/// international, else the youngster (draw 4). `contract` is null for a national team: the original reads an
/// uninitialised stack slot there (here the bit is clear).
pub(crate) unsafe fn praise_kind_young(player: Staff, club: Club, contract: Contract) -> (u8, u32) {
    let sheet = player.player();
    let current = sheet.current_reputation() as i32;
    if club.reputation() as f64 * read_f64(rdata::F64_1_3) < current as f64 {
        let ambition = exe::utils_random(player.ambition() as i32);
        if ambition > exe::utils_random(0x14) && has_no_offers(player) {
            covered!("sx01e_1 praise big move");
            return (PRAISE_BIG_MOVE, exe::utils_random(6) as u32);
        }
    }
    if !contract.is_null() && contract.grievances() & 1 != 0 && has_no_offers(player) && staff_state_nibble(player) >= exe::utils_random(player.ambition() as i32 / 2) {
        covered!("sx01e_1 praise big move by grievance");
        return (PRAISE_BIG_MOVE, exe::utils_random(6) as u32);
    }
    let home = sheet.home_reputation() as i32;
    let in_squad = national_squad_class(player) == 1 || national_squad_class(player) == 2;
    let kind = if in_squad && home > 0x109a && home > player.nation().reputation() as i32 * 30 { PRAISE_FUTURE_INTERNATIONAL } else { PRAISE_YOUNGSTER };
    (kind, exe::utils_random(4) as u32)
}

/// The praise story's kind and the draw of slot 8 (the kinds of an older or capped player), in this order: the call-up
/// (a home reputation above 0.8 ×, a world one above 0.4 × and the club's above 0.65 × the nation's reputation, under
/// 28, no caps, random(4) and no national job), on the rise (under 24 with a current reputation below 6000), world
/// class (under 27 − random(4), current above 8000, world below 7000, ability above random(20) + 155, caps below
/// random(5) + 10, club reputation above random(2000) + 6500), world class B (under 33, current above 9000, world
/// above 8500, ability above random(20) + 175, club above random(2000) + 7500) each with draw(3), else the praise
/// (draw 8).
pub(crate) unsafe fn praise_kind_senior(player: Staff, club: Club) -> (u8, u32) {
    let sheet = player.player();
    let age = player.age() as i8 as i32;
    let nation = player.nation().reputation() as f64;
    let club_reputation = club.reputation() as i32;
    if nation * read_f64(rdata::F64_0_8) < sheet.home_reputation() as f64
        && nation * read_f64(rdata::F64_0_4) < sheet.world_reputation() as f64
        && age < 0x1c
        && nation * read_f64(rdata::F64_0_65) < club_reputation as f64
        && player.int_apps() == 0
        && exe::utils_random(4) != 0
        && player.national_job().is_null()
    {
        return (PRAISE_CALL_UP, exe::utils_random(3) as u32);
    }
    let current = sheet.current_reputation() as i32;
    if age < 0x18 && current < 6000 {
        return (PRAISE_ON_THE_RISE, exe::utils_random(3) as u32);
    }
    let limit = 0x1b - exe::utils_random(4);
    if age < limit
        && current > 8000
        && (sheet.world_reputation() as i32) < 7000
        && sheet.current_ability() as i32 > exe::utils_random(0x14) + 0x9b
        && (player.int_apps() as i32) < exe::utils_random(5) + 10
        && club_reputation > exe::utils_random(2000) + 0x1964
    {
        covered!("sx01e_1 praise world class");
        return (PRAISE_WORLD_CLASS, exe::utils_random(3) as u32);
    }
    if age < 0x21
        && current > 9000
        && sheet.world_reputation() as i32 > 0x2134
        && sheet.current_ability() as i32 > exe::utils_random(0x14) + 0xaf
        && club_reputation > exe::utils_random(2000) + 0x1d4c
    {
        return (PRAISE_WORLD_CLASS_B, exe::utils_random(3) as u32);
    }
    (PRAISE_PRAISED, exe::utils_random(8) as u32)
}

/// Hands a player's outburst at the club to `create_player_outburst_story` (through the exe, as the original), with
/// a record on the stack: +0 the player's id, +4 the club id, +0xc 0, +0xe 0 (no assistant's report), +0xf -1 (no
/// other person), +0x13 the outburst kind (0x1e or 0x52); no match.
pub(crate) unsafe fn post_player_outburst_record(this: usize, player: Staff, club: Club, kind: u16) {
    let mut story = [0u8; 0x17];
    let r = story.as_mut_ptr() as usize;
    write_u32(r, read_u32(player.addr()));
    write_u32(r + 4, read_u32(club.addr()));
    write_u32(r + player_outburst::OTHER_PERSON_ID, u32::MAX);
    write_u16(r + player_outburst::KIND, kind);
    let f: unsafe extern "thiscall" fn(usize, usize, usize) = core::mem::transmute(FN_MEDIA_CREATE_PLAYER_OUTBURST_STORY);
    f(this, r, 0);
}

/// The first story log record (`media_fields::STORY_LOG_COUNT` records of 0x17 bytes) about the player
/// (`story_log_entry::PERSON_A`) answered with response 2.
pub(crate) unsafe fn has_logged_response_two(this: usize, player: Staff) -> bool {
    let n = read_i32(this + media_fields::STORY_LOG_COUNT);
    (0..n.max(0) as usize).any(|k| {
        let r = read_usize(this).wrapping_add(k * 0x17);
        read_i32(r + story_log_entry::PERSON_A) == read_i32(player.addr()) && read_u8(r + story_log_entry::RESPONSE) == 2
    })
}

/// The person's national squad class (`FN_NATIONAL_TEAMS_GET_PLAYER_SQUAD_CLASS` on `G_NATIONAL_TEAMS`).
pub(crate) unsafe fn national_squad_class(person: Staff) -> u8 {
    let f: unsafe extern "thiscall" fn(usize, usize) -> u8 = core::mem::transmute(FN_NATIONAL_TEAMS_GET_PLAYER_SQUAD_CLASS);
    f(read_usize(G_NATIONAL_TEAMS), person.addr())
}

/// Whether the player has no transfer offer (`exe::transfer_manager_get_offers_for_player` with 0, 0).
pub(crate) unsafe fn has_no_offers(player: Staff) -> bool {
    exe::transfer_manager_get_offers_for_player(read_usize(G_TRANSFER_MANAGER), player, 0usize, 0) == 0
}

/// The kinds of the praise story (news item 0xbdd, slot 5), as the text writer reads them (`praise_body`).
pub(crate) const PRAISE_FUTURE_INTERNATIONAL: u8 = 0x29;

pub(crate) const PRAISE_YOUNGSTER: u8 = 0x2a;

pub(crate) const PRAISE_PRAISED: u8 = 0x2b;

pub(crate) const PRAISE_CALL_UP: u8 = 0x2c;

pub(crate) const PRAISE_ON_THE_RISE: u8 = 0x2d;

pub(crate) const PRAISE_BIG_MOVE: u8 = 0x2e;

pub(crate) const PRAISE_ATTITUDE: u8 = 0x2f;

pub(crate) const PRAISE_WORLD_CLASS: u8 = 0x30;

pub(crate) const PRAISE_WORLD_CLASS_B: u8 = 0x31;

pub(crate) const PRAISE_IMPRESSES: u8 = 0x32;

pub(crate) const PRAISE_WORLD_STAGE: u8 = 0x33;

pub(crate) const PRAISE_COMPETITION: u8 = 0x34;

/// `NATIONAL_TEAMS::get_player_squad_class` (thiscall(national teams, person), ret 4, the class in al): 2 when the
/// person's national job (+0x24) passes 0x5409b0, otherwise bit 3 of the byte +0x5e; -1 without a national job.
pub(crate) const FN_NATIONAL_TEAMS_GET_PLAYER_SQUAD_CLASS: usize = 0x76e070;

/// `Media::create_player_outburst_story` (0x733a60, thiscall(media, record, fixture), ret 8; sx01d_5).
pub(crate) const FN_MEDIA_CREATE_PLAYER_OUTBURST_STORY: usize = 0x733a60;

/// `Media::write_board_fans_reaction_news_text(news, body, out)`: writes the headline or the body of the story where
/// the board, its chairman or the supporters react to the manager's answer to the media (news 0xbe0, posted by
/// `adjust_board_confidence` and `adjust_supporter_confidence`) into `out`, with the links.
///
/// The slots and the names (`reaction_text_read`, `reaction_text_names`). The text is written into the shared buffer
/// `BACKGROUND_TEXT` (0xde1f64) and set on `out`: the headline (`reaction_headline_board`, `reaction_headline_fans`),
/// or the body (`reaction_body`, one piece per topic or degree) and its closing paragraph (`reaction_follow_up`,
/// appended). Then the links (`reaction_links`).
///
/// Defects of the original: a board headline or body on a praise topic (0x28..0x3b) with a degree other than 2..5 or 9
/// writes nothing, so the Text gets whatever the shared buffer held (unreachable: the posters only use 2, 3, 4, 5, 9);
/// without the chairman's name the board's "words of wisdom" body names "Marc Vaughan"; the supporters' praise piece
/// reads the subject's player sheet without a null check when it is one of the club's disliked staff or when the
/// club's reputation is 4,250 or more, and another read of the sheet's work rate is compared and ignored; the
/// chairman's liking (slot 14) and the value flag are read and not used.
/// Original: `Media::write_board_fans_reaction_news_text` (0x738d50, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_board_fans_reaction_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut s = Box::new(reaction_text_read(news));
    reaction_text_names(&mut s);
    if s.board {
        covered!("sx01b_1 reaction board");
    }
    if body == 0 {
        if s.board {
            reaction_headline_board(&s);
        } else {
            reaction_headline_fans(&s);
        }
        exe::text_set_string(out, BACKGROUND_TEXT as *const u8);
    } else {
        covered!("sx01b_1 reaction body");
        reaction_body(&s);
        exe::text_set_string(out, BACKGROUND_TEXT as *const u8);
        reaction_follow_up(&s, out);
    }
    reaction_links(&s, out);
}

/// Comparer for `write_board_fans_reaction_news_text` (`compare_text_writer`): the text and the links side by side.
pub(crate) unsafe extern "thiscall" fn compare_write_board_fans_reaction_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_BOARD_FANS_REACTION_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, body, out), |t| write_board_fans_reaction_news_text(this, news, body, t), || {
        let slot = |k: u32| exe::newsitem_get_slot(news, k) as i32;
        format!("write_board_fans_reaction_news_text(board {}, topic {}, variant {}, degree {}, body {})", slot(0), slot(1), slot(2), slot(5), body)
    });
}

/// Writes the headline or body of news item 0xbdb, in which a player apologises for an outburst, his form, media
/// quotes or his behaviour (`apology_body`, `apology_headline`).
/// Original: `Media::write_player_apology_news_text` (0x72bd50, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_player_apology_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    if body != 0 {
        apology_body(news, &mut t);
    } else {
        apology_headline(news, &mut t);
    }
}

/// Comparer for `write_player_apology_news_text` (`compare_media_text_writer`, the kind in slot 5).
pub(crate) unsafe extern "thiscall" fn compare_write_player_apology_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_APOLOGY_NEWS_TEXT);
    compare_media_text_writer("write_player_apology_news_text", news, body, 5, out, || o(this, news, body, out), |t| write_player_apology_news_text(this, news, body, t));
}

/// Writes the headline or body of news item 0xbcf, where a player or his agent asks the manager for support against
/// the media (`backing_request_body`, `backing_request_headline`).
/// Original: `Media::write_player_backing_request_news_text` (0x7435a0, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_player_backing_request_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    if body != 0 {
        backing_request_body(news, &mut t);
    } else {
        backing_request_headline(news, &mut t);
    }
}

/// Comparer for `write_player_backing_request_news_text` (`compare_media_text_writer`, the topic in slot 6).
pub(crate) unsafe extern "thiscall" fn compare_write_player_backing_request_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_BACKING_REQUEST_NEWS_TEXT);
    compare_media_text_writer("write_player_backing_request_news_text", news, body, 6, out, || o(this, news, body, out), |t| write_player_backing_request_news_text(this, news, body, t));
}

/// Writes the headline or body of news item 0xbdc, where a player answers his manager's criticism or the media
/// attention he receives (`criticism_reaction_body`, `criticism_reaction_headline`).
/// Original: `Media::write_player_criticism_reaction_news_text` (0x743d30, media.cpp, thiscall, ret 0xc). Defect of
/// the original: cases 1 and 2 (and any case above 4) with a variant other than 1, 2 or 3 copy the uninitialised text
/// buffer into the Text.
pub(crate) unsafe extern "thiscall" fn write_player_criticism_reaction_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    if body != 0 {
        criticism_reaction_body(news, &mut t);
    } else {
        criticism_reaction_headline(news, &mut t);
    }
}

/// Comparer for `write_player_criticism_reaction_news_text` (`compare_media_text_writer`, the case in slot 5).
pub(crate) unsafe extern "thiscall" fn compare_write_player_criticism_reaction_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_CRITICISM_REACTION_NEWS_TEXT);
    compare_media_text_writer("write_player_criticism_reaction_news_text", news, body, 5, out, || o(this, news, body, out), |t| write_player_criticism_reaction_news_text(this, news, body, t));
}

/// Writes the headline or body of news item (6, 0x178e), where a manager defends a player, attacks referees or annoys
/// the FA (`fa_complaint_body`, `fa_complaint_headline`). Before either, the nationality adjective of the nation in
/// slot 12 (-1 none) is written into a buffer that no template uses.
/// Original: `Media::write_manager_fa_complaint_news_text` (0x758fe0, media.cpp, thiscall, ret 0xc). Defect of the
/// original: a case above 5 copies the uninitialised text buffer into the Text.
pub(crate) unsafe extern "thiscall" fn write_manager_fa_complaint_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    let club = club_at(exe::newsitem_get_slot(news, 0) as i32 as isize);
    let nation = exe::newsitem_get_slot(news, 12) as i32;
    let mut adjective = [0u8; 0x78];
    if nation != -1 {
        let n = read_usize(G_NATION_TABLE).wrapping_add((nation as usize).wrapping_mul(nation::SIZE));
        exe::nation_get_nationality_adjective(n, adjective.as_mut_ptr() as usize, 0x78, 9);
    }
    if body != 0 {
        fa_complaint_body(news, &mut t, club);
    } else {
        fa_complaint_headline(news, &mut t, club);
    }
}

/// Comparer for `write_manager_fa_complaint_news_text` (`compare_media_text_writer`, the case in slot 5).
pub(crate) unsafe extern "thiscall" fn compare_write_manager_fa_complaint_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_MANAGER_FA_COMPLAINT_NEWS_TEXT);
    compare_media_text_writer("write_manager_fa_complaint_news_text", news, body, 5, out, || o(this, news, body, out), |t| write_manager_fa_complaint_news_text(this, news, body, t));
}

/// Writes the headline or body of news item 0xbcb, about a player filmed making obscene gestures to the fans, with the
/// score and any shoot-out (`obscene_gesture_body`, `obscene_gesture_headline`). Both go through the shared buffer
/// 0xde1f64, as the original.
/// Original: `Media::write_obscene_gesture_news_text` (0x7572a0, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_obscene_gesture_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::shared(out);
    if body != 0 {
        obscene_gesture_body(news, &mut t);
    } else {
        obscene_gesture_headline(news, &mut t);
    }
}

/// Comparer for `write_obscene_gesture_news_text` (`compare_media_text_writer`, the form in slot 5).
pub(crate) unsafe extern "thiscall" fn compare_write_obscene_gesture_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_OBSCENE_GESTURE_NEWS_TEXT);
    compare_media_text_writer("write_obscene_gesture_news_text", news, body, 5, out, || o(this, news, body, out), |t| write_obscene_gesture_news_text(this, news, body, t));
}

/// Writes the headline or body of news item 0xbe4, where a player is unhappy at a team mate's sale
/// (`sale_unrest_read`, `sale_unrest_body`, `sale_unrest_headline`).
/// Original: `media_write_sale_unrest_news_text` (0x75d210, media.cpp, thiscall, ret 0xc). The outlet it writes
/// first (the "named media outlet" of the map) is used by no template.
pub(crate) unsafe extern "thiscall" fn media_write_sale_unrest_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    let u = sale_unrest_read(news);
    if body != 0 {
        sale_unrest_body(&u, &mut t);
    } else {
        sale_unrest_headline(news, &u, &mut t);
    }
}

/// Comparer for `media_write_sale_unrest_news_text` (`compare_media_text_writer`, the case in slot 14).
pub(crate) unsafe extern "thiscall" fn compare_media_write_sale_unrest_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_MEDIA_WRITE_SALE_UNREST_NEWS_TEXT);
    compare_media_text_writer("media_write_sale_unrest_news_text", news, body, 14, out, || o(this, news, body, out), |t| media_write_sale_unrest_news_text(this, news, body, t));
}

/// Writes the headline or body of news item 0xbe6, about a player's sending off, adding your reply or the manager's
/// comment (`sent_off_body`, `sent_off_headline`).
/// Original: `Media::write_player_sent_off_news_text` (0x759a10, media.cpp, thiscall, ret 0xc). Defects of the
/// original: a defeat of the player's club as the record's second club reads as a draw; the second-person reply is
/// chosen when the player (not his manager) is the human manager on screen; a response above 3 joins an unwritten
/// reply buffer.
pub(crate) unsafe extern "thiscall" fn write_player_sent_off_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    if body != 0 {
        sent_off_body(news, &mut t);
    } else {
        sent_off_headline(news, &mut t);
    }
}

/// Comparer for `write_player_sent_off_news_text` (`compare_media_text_writer`, the response in slot 20).
pub(crate) unsafe extern "thiscall" fn compare_write_player_sent_off_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_SENT_OFF_NEWS_TEXT);
    compare_media_text_writer("write_player_sent_off_news_text", news, body, 20, out, || o(this, news, body, out), |t| write_player_sent_off_news_text(this, news, body, t));
}

/// Writes the headline or body of news item 0xbe5, where the fans, a squad spokesman or the tea lady welcome a new
/// signing (`signing_text_read`, `signing_body`, `signing_headline`). The outlet is written and used only by the
/// fans' text without a named person and a form.
/// Original: `Media::write_signing_celebration_news_text` (0x75b9c0, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_signing_celebration_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    let mut s = signing_text_read(news);
    if body != 0 {
        signing_body(&s, &mut t);
    } else {
        signing_headline(&mut s, &mut t);
    }
}

/// Comparer for `write_signing_celebration_news_text` (`compare_media_text_writer`, who welcomes him in slot 9).
pub(crate) unsafe extern "thiscall" fn compare_write_signing_celebration_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_SIGNING_CELEBRATION_NEWS_TEXT);
    compare_media_text_writer("write_signing_celebration_news_text", news, body, 9, out, || o(this, news, body, out), |t| write_signing_celebration_news_text(this, news, body, t));
}

/// Writes the headline or body of news item (2, 0x2e), where the board, the fans or the tea lady praise the manager
/// after a league title or cup win (`trophy_text_read`, `trophy_body`, `trophy_headline`).
/// Original: `Media::write_trophy_praise_news_text` (0x75c5a0, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_trophy_praise_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    let s = trophy_text_read(news);
    if body != 0 {
        trophy_body(&s, &mut t);
    } else {
        trophy_headline(&s, &mut t);
    }
}

/// Comparer for `write_trophy_praise_news_text` (`compare_media_text_writer`, who praises in slot 9).
pub(crate) unsafe extern "thiscall" fn compare_write_trophy_praise_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_TROPHY_PRAISE_NEWS_TEXT);
    compare_media_text_writer("write_trophy_praise_news_text", news, body, 9, out, || o(this, news, body, out), |t| write_trophy_praise_news_text(this, news, body, t));
}

/// Writes the headline or body of news item 0xbda, in which a player thanks the manager for his support against press
/// criticism (`gratitude_body`, `gratitude_headline`), through the shared buffer 0xde1f64 as the original.
/// Original: `Media::write_player_gratitude_news_text` (0x733000, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_player_gratitude_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::shared(out);
    if body != 0 {
        gratitude_body(news, &mut t);
    } else {
        gratitude_headline(news, &mut t);
    }
}

/// Comparer for `write_player_gratitude_news_text` (`compare_media_text_writer`, the topic in slot 5).
pub(crate) unsafe extern "thiscall" fn compare_write_player_gratitude_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_GRATITUDE_NEWS_TEXT);
    compare_media_text_writer("write_player_gratitude_news_text", news, body, 5, out, || o(this, news, body, out), |t| write_player_gratitude_news_text(this, news, body, t));
}

/// Writes the headline or body of news item 0xbe8, where a player wants first team football, with your reply and his
/// reaction (`WantsFirstTeam`, `wants_first_team_body`, `wants_first_team_headline`).
/// Original: `Media::write_wants_first_team_news_text` (0x75a940, media.cpp, thiscall, ret 0xc). Defects of the
/// original: a case other than 0..2, or case 0 with a reply other than 1..3, hands the Text a buffer it never wrote;
/// your reply compares the player, not the manager, with the human manager.
pub(crate) unsafe extern "thiscall" fn write_wants_first_team_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let w = WantsFirstTeam::read(news);
    let mut t = MediaText::new(out);
    if body != 0 {
        wants_first_team_body(&w, &mut t);
    } else {
        wants_first_team_headline(&w, &mut t);
    }
}

/// Comparer for `write_wants_first_team_news_text` (`compare_media_text_writer`, the case in slot 15).
pub(crate) unsafe extern "thiscall" fn compare_write_wants_first_team_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_WANTS_FIRST_TEAM_NEWS_TEXT);
    compare_media_text_writer("write_wants_first_team_news_text", news, body, 15, out, || o(this, news, body, out), |t| write_wants_first_team_news_text(this, news, body, t));
}

/// Writes the headline or body of news item 0xbd9: a player's outburst at the club or his team-mates, or the assistant
/// manager's report on his bad attitude (`Outburst`, `outburst_body`, `outburst_headline`).
/// Original: `Media::write_player_outburst_news_text` (0x733fc0, media.cpp, thiscall, ret 0xc). Defect of the
/// original: with an assistant id but no assistant report, the body links the assistant's name buffer it never
/// wrote (the copy links an empty name).
pub(crate) unsafe extern "thiscall" fn write_player_outburst_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let o = Outburst::read(news);
    let mut t = MediaText::new(out);
    if body != 0 {
        outburst_body(&o, &mut t);
    } else {
        outburst_headline(&o, &mut t);
    }
}

/// Comparer for `write_player_outburst_news_text` (`compare_media_text_writer`, the kind in slot 6).
pub(crate) unsafe extern "thiscall" fn compare_write_player_outburst_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_OUTBURST_NEWS_TEXT);
    compare_media_text_writer("write_player_outburst_news_text", news, body, 6, out, || o(this, news, body, out), |t| write_player_outburst_news_text(this, news, body, t));
}

/// Reads the news slots (laid out by `adjust_board_confidence` and `adjust_supporter_confidence`): 0 board (1) or
/// supporters, 1 topic, 2 variant (the manager's answer: 1 backing or optimism, 2 criticism or caution, other
/// silence), 3 draw, 4 club, 5 degree (2 delighted, 3 pleased, 4 disappointed, 5 distressed, 9 surprised), 6..9 the
/// manager; 10..13 the subject when slot 10 is set (slot 14, the chairman's liking, is read and not used); then the
/// chairman (or -1), the confidence, the expectations (after a set flag) and the subject's flags: squad status, form,
/// loyalty, professionalism, days at the club, value (read and not used) and reputation.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x738d50..0x739063).
pub(crate) unsafe fn reaction_text_read(news: usize) -> ReactionText {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let board = slot(0) == 1;
    let topic = slot(1) as i32;
    let variant = slot(2) as i32;
    let draw = slot(3) as i32;
    let club = club_at(slot(4) as i32 as isize);
    let degree = slot(5) as i32;
    let manager = staff_at(slot(6) as i32 as isize);
    let manager_ids = [slot(7), slot(8), slot(9)];
    let (mut subject, mut subject_ids, mut k) = (Staff(0), [0u32; 3], 0xbu32);
    if slot(10) as i32 > -1 {
        subject = staff_at(slot(10) as i32 as isize);
        subject_ids = [slot(11), slot(12), slot(13)];
        k = 0xf;
        slot(14);
    }
    let (mut chairman, mut chairman_ids) = (Staff(0), [0u32; 3]);
    if slot(k) as i32 > -1 {
        chairman = staff_at(slot(k) as i32 as isize);
        chairman_ids = [slot(k + 1), slot(k + 2), slot(k + 3)];
        k += 4;
    } else {
        k += 1;
    }
    let confidence = slot(k) as i32;
    let mut expectations = 0;
    if slot(k + 1) != 0 {
        expectations = slot(k + 2);
        k += 3;
    } else {
        k += 2;
    }
    let (status_flag, form_flag, loyalty_flag) = (slot(k), slot(k + 1), slot(k + 2));
    let (professionalism_flag, days_flag) = (slot(k + 3), slot(k + 4));
    slot(k + 5);
    let reputation_flag = slot(k + 6);
    let mut empty = [0u8; 0x78];
    empty[0] = read_u8(0xad9c64); // the empty string
    ReactionText {
        board, topic, variant, draw, club, degree, manager, manager_ids, subject, subject_ids, chairman, chairman_ids,
        confidence, expectations, status_flag, form_flag, loyalty_flag, professionalism_flag, days_flag,
        reputation_flag, on_screen: false, named: false, subject_name: empty, subject_short: empty, chairman_name: empty,
        chairman_short: empty, manager_name: empty, manager_short: empty,
    }
}

/// The names (styles 1 and 5) of the subject, the chairman and the manager; `on_screen` when the manager is the human
/// on screen (`G_SCREEN_RECORDS_MANAGER` of `G_SCREEN_MANAGER_CURRENT_SLOT`); `named` (the chairman speaks by name)
/// when there is a chairman with a non-player sheet whose interference % 20 is at least the confidence % 5.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x739063..0x7391dd).
pub(crate) unsafe fn reaction_text_names(s: &mut ReactionText) {
    let name = |ids: [u32; 3], buf: &mut [u8; 0x78], style: u32, p: Staff| {
        exe::database_format_name_from_ids(ids[0], ids[1], ids[2], buf.as_mut_ptr(), 0x78, style, read_u32(p.addr()));
    };
    if !s.subject.is_null() {
        name(s.subject_ids, &mut s.subject_name, 1, s.subject);
        name(s.subject_ids, &mut s.subject_short, 5, s.subject);
    }
    if !s.chairman.is_null() {
        name(s.chairman_ids, &mut s.chairman_name, 1, s.chairman);
        name(s.chairman_ids, &mut s.chairman_short, 5, s.chairman);
    }
    name(s.manager_ids, &mut s.manager_name, 1, s.manager);
    name(s.manager_ids, &mut s.manager_short, 5, s.manager);
    let screen = read_usize(G_SCREEN_RECORDS_MANAGER.wrapping_add((read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300)));
    s.on_screen = screen == s.manager.addr();
    s.named = !s.chairman.is_null() && {
        let sheet = s.chairman.non_player();
        !sheet.is_null() && sheet.interference() as i32 % 20 >= s.confidence % 5
    };
}

/// The board's headline: on the subject's settling (topic 1: confident of his loyalty, or concerned by the
/// revelations when surprised or distressed); on the media's praise of the subject (topics 0x28..0x3b with a
/// subject: pleased by the recognition or the handling, or concerned; a degree other than 2..5 or 9 writes nothing);
/// otherwise by degree and the manager's answer: backs, slams, unhappy with, delighted with, fine with or happy with
/// the manager, by the chairman's name or the board.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x7391f7..0x739a39).
pub(crate) unsafe fn reaction_headline_board(s: &ReactionText) {
    covered!("sx01b_1 reaction headline board");
    let a = s.args();
    let (v, named) = (s.variant, s.named);
    if s.topic == 1 {
        if matches!(s.degree, 9 | 5) {
            reaction!(0xa36c74, 0x64, a.subj_s);
        } else {
            reaction!(0xa36cb8, 0x64, a.subj_s);
        }
        return;
    }
    if praise_topic(s.topic) && !s.subject.is_null() {
        match s.degree {
            9 | 5 | 4 => {
                if named {
                    reaction!(0xa36b28, a.chair_s);
                } else {
                    reaction!(0xa36af8);
                }
            }
            2 | 3 => match v {
                1 if named => reaction!(0xa36be8, a.chair_s),
                1 => reaction!(0xa36c30, 0x64, a.subj_s),
                2 if named => reaction!(0xa36be8, a.chair_s),
                2 => reaction!(0xa36ba8, a.subj_s),
                _ => reaction!(0xa36b70),
            },
            _ => {} // writes nothing: the shared buffer keeps its last text
        }
        return;
    }
    let about = s.about_subject();
    match s.degree {
        9 if about => match v {
            1 if named => reaction!(0xa36ac8, a.chair_s),
            1 => reaction!(0xa36aa0, a.subj_s),
            2 if named => reaction!(0xa36a4c, a.chair_s, a.subj_s),
            _ => reaction!(0xa36a0c, a.subj_s),
        },
        9 => match v {
            1 | 2 if named => reaction!(0xa3691c, 0x64, a.chair_s, a.mgr_s),
            1 | 2 => reaction!(0xa368f4),
            _ if named => reaction!(0xa369b4, 0x64, a.chair_s, a.mgr_s),
            _ => reaction!(0xa36974, 0x64, a.mgr_s),
        },
        5 if about => match v {
            1 if named => reaction!(0xa368c4, a.chair_s),
            1 => reaction!(0xa3689c, a.subj_s),
            2 if named => reaction!(0xa3684c, 0x64, a.chair_s, a.subj_s),
            2 => reaction!(0xa36814, 0x64, a.subj_s),
            _ => reaction!(0xa367e0, 0x64, a.subj_s),
        },
        5 => match v {
            1 | 2 if named => reaction!(0xa36700, 0x64, a.chair_s, a.mgr_s),
            1 | 2 => reaction!(0xa366e0),
            _ if named => reaction!(0xa3678c, 0x64, a.chair_s, a.mgr_s),
            _ => reaction!(0xa36754, 0x64, a.mgr_s),
        },
        4 if about => match v {
            1 if named => reaction!(0xa36694, a.chair_s, a.mgr_s),
            1 => reaction!(0xa36664, a.subj_s),
            2 if named => reaction!(0xa36620, a.chair_s, a.subj_s),
            2 => reaction!(0xa365f4, a.subj_s),
            _ => reaction!(0xa367e0, 0x64, a.subj_s),
        },
        4 => match v {
            2 if named => reaction!(0xa36598, 0x64, a.chair_s, a.mgr_s),
            1 if named => reaction!(0xa36540, 0x64, a.chair_s, a.mgr_s),
            1 | 2 => reaction!(0xa36518),
            _ => reaction!(0xa364f0),
        },
        2 if about => {
            if named {
                reaction!(0xa36318, a.chair_s, a.subj_s);
            } else if v == 1 {
                reaction!(0xa364b4, a.subj_s);
            } else {
                reaction!(0xa36480, a.subj_s);
            }
        }
        2 => match v {
            2 if named => reaction!(0xa36428, 0x64, a.chair_s, a.mgr_s),
            2 => reaction!(0xa36404),
            1 if named => reaction!(0xa363c8, a.chair_s),
            1 => reaction!(0xa363a8),
            _ => reaction!(0xa3636c, 0x64, a.mgr_s),
        },
        _ if about => match v {
            1 if named => reaction!(0xa36318, a.chair_s, a.subj_s),
            1 => reaction!(0xa362e0, 0x64, a.subj_s),
            _ if named => reaction!(0xa3628c, 0x64, 0x64, a.subj_s, a.chair_s),
            _ => reaction!(0xa3624c, 0x64, a.subj_s),
        },
        _ => match v {
            2 if named => reaction!(0xa36214, a.chair_s),
            2 => reaction!(0xa361dc, 0x64, a.mgr_s),
            1 if named => reaction!(0xa361a0, a.chair_s),
            1 => reaction!(0xa36164, 0x64, a.mgr_s),
            _ => reaction!(0xa3612c, 0x64, a.mgr_s),
        },
    }
}

/// The supporters' headline: on the media's praise of the subject (pleased by your praise or firm handling, or
/// worried); on the subject's settling (topic 1: happy with him, or concerned); on the team's performances (topics
/// 0x3c, 0x3d: reassured, want changes, unconvinced, worried, complain about the silence); otherwise by degree and
/// answer: surprised, slam, unhappy with, pay tribute, disgusted, delighted, pleased.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x739a39..0x739f1a).
pub(crate) unsafe fn reaction_headline_fans(s: &ReactionText) {
    covered!("sx01b_1 reaction headline fans");
    let a = s.args();
    let (t, v) = (s.topic, s.variant);
    if praise_topic(t) && !s.subject.is_null() {
        match (s.degree, v) {
            (9 | 5 | 4, 1) => reaction!(0xa36030, a.subj_s),
            (9 | 5 | 4, _) => reaction!(0xa36000),
            (_, 1) => reaction!(0xa360e8, 0x64, a.subj_s),
            (_, 2) => reaction!(0xa360a0, 0x64, a.subj_s),
            _ => reaction!(0xa36074),
        }
        return;
    }
    if t == 1 {
        if matches!(s.degree, 9 | 5) {
            reaction!(0xa35e50, 0x64, a.subj_s);
        } else {
            reaction!(0xa35fd0, 0x64, a.subj_s);
        }
        return;
    }
    if t == 60 || t == 61 {
        match (s.degree, v) {
            (9 | 5 | 4, 1) => reaction!(0xa35ae8),
            (9 | 5 | 4, 2) => reaction!(0xa35ac8),
            (9 | 5 | 4, _) => reaction!(0xa35aa4),
            (_, 1) => reaction!(0xa35b14),
            (_, 2) => reaction!(0xa35b00),
            _ => reaction!(0xa35aa4),
        }
        return;
    }
    let about = s.about_subject();
    match s.degree {
        9 if about => match v {
            1 => reaction!(0xa35f88, 0x64, a.subj_s),
            2 => reaction!(0xa35f40, 0x64, a.subj_s),
            _ => reaction!(0xa35e50, 0x64, a.subj_s),
        },
        9 => match v {
            2 => reaction!(0xa35f14),
            1 => reaction!(0xa35ef0),
            _ => reaction!(0xa35ee0),
        },
        5 if about => match v {
            1 => reaction!(0xa35eb8, a.subj_s),
            2 => reaction!(0xa35e84, 0x64, a.subj_s),
            _ => reaction!(0xa35e50, 0x64, a.subj_s),
        },
        5 => match v {
            2 => reaction!(0xa35e28),
            1 => reaction!(0xa35e04),
            _ => reaction!(0xa35dec),
        },
        4 if about => match v {
            1 => reaction!(0xa35dbc, 0x64, a.subj_s),
            2 => reaction!(0xa35d90, 0x64, a.subj_s),
            _ => reaction!(0xa35e50, 0x64, a.subj_s),
        },
        4 => match v {
            2 => reaction!(0xa35d64),
            1 => reaction!(0xa35d40),
            _ => reaction!(0xa35d1c),
        },
        2 if about => {
            if t == 33 {
                reaction!(0xa35ce0, 0x64, a.subj_s);
            } else if v == 1 {
                reaction!(0xa35cac, 0x64, a.subj_s);
            } else {
                reaction!(0xa35c70, 0x64, a.subj_s);
            }
        }
        2 => {
            if v == 2 {
                reaction!(0xa35c4c);
            } else {
                reaction!(0xa35c24);
            }
        }
        _ if about => {
            if v != 1 {
                reaction!(0xa35b74, 0x64, a.subj_s);
            } else if t == 82 {
                reaction!(0xa35be8, 0x64, a.subj_s);
            } else if t == 33 {
                reaction!(0xa35ce0, 0x64, a.subj_s);
            } else {
                reaction!(0xa35bb0, 0x64, a.subj_s);
            }
        }
        _ => {
            if v == 2 {
                reaction!(0xa35b50);
            } else {
                reaction!(0xa35b30);
            }
        }
    }
}

/// The body's paragraph by who reacts and the topic: the board (outburst, settling, praise, then by degree) or the
/// supporters (future, outburst, performances, praise with a subject, then by degree).
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x739f32..0x73e048).
pub(crate) unsafe fn reaction_body(s: &ReactionText) {
    let t = s.topic;
    if s.board {
        match t {
            33 => reaction_board_outburst(s),
            1 => reaction_board_unsettled(s),
            _ if praise_topic(t) => reaction_board_praise(s),
            _ => match s.degree {
                9 => reaction_board_surprised(s),
                5 => reaction_board_distressed(s),
                4 => reaction_board_disappointed(s),
                2 => reaction_board_delighted(s),
                _ => reaction_board_pleased(s),
            },
        }
        return;
    }
    match t {
        3 => reaction_fans_future(s),
        33 => reaction_fans_outburst(s),
        60 | 61 => reaction_fans_performances(s),
        _ if praise_topic(t) && !s.subject.is_null() => reaction_fans_praise(s),
        _ => match s.degree {
            9 => reaction_fans_surprised(s),
            5 => reaction_fans_distressed(s),
            4 => reaction_fans_disappointed(s),
            2 => reaction_fans_delighted(s),
            _ => reaction_fans_pleased(s),
        },
    }
}

/// The body's closing paragraph, appended after the text is set (topic 1 has none). The supporters: above 9,500
/// confidence when delighted, the manager's respect (by the confidence % 3); below 4,250 when distressed or
/// disappointed, his failing to impress. The board, to the manager on screen with expectations set: the first
/// expectation bit by the confidence % 3: a place in Europe (bit 0x1, unless the club's nation is outside Europe), the
/// championship (0x2), promotion (0x4), the play-offs (0x8), survival (0x10), continental or European glory (0x400);
/// % 3 = 2 is always "raise their expectations".
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73e048..0x73e349).
pub(crate) unsafe fn reaction_follow_up(s: &ReactionText, out: usize) {
    let a = s.args();
    let c = s.confidence % 3;
    if !s.board && s.topic != 1 {
        if s.confidence > 9500 && s.degree == 2 {
            reaction!(by_confidence(c, 0xa27fd0, 0xa2806c, 0xa2811c), 0x64, a.mgr_s);
        } else if s.confidence < 4250 && matches!(s.degree, 5 | 4) {
            reaction!(by_confidence(c, 0xa27e28, 0xa27eb0, 0xa27f34), 0x64, a.mgr_s);
        } else {
            return;
        }
        covered!("sx01b_1 reaction fans follow-up");
    } else {
        let e = s.expectations;
        if e == 0 || !s.on_screen || s.topic == 1 {
            return;
        }
        let nation = s.club.nation();
        let outside_europe = !nation.is_null() && nation.continent() != 0 && read_u32(nation.continent()) != read_u32(KEY_CONTINENT_EUROPE);
        let raise = 0xa27db0;
        let tpl = if e & 1 != 0 && !outside_europe {
            by_confidence(c, 0xa27cd8, 0xa27d38, raise)
        } else if e & 2 != 0 {
            by_confidence(c, 0xa27c14, 0xa27c6c, raise)
        } else if e & 4 != 0 {
            by_confidence(c, 0xa27b50, 0xa27ba8, raise)
        } else if e & 8 != 0 {
            by_confidence(c, 0xa27a80, 0xa27ae8, raise)
        } else if e & 0x10 != 0 {
            by_confidence(c, 0xa279bc, 0xa27a18, raise)
        } else if e & 0x400 != 0 {
            match c {
                0 if outside_europe => 0xa27874,
                0 => 0xa27814,
                1 if outside_europe => 0xa27948,
                1 => 0xa278d8,
                _ => raise,
            }
        } else {
            return;
        };
        covered!("sx01b_1 reaction board expectations");
        reaction!(tpl);
    }
    exe::text_append_string(out, BACKGROUND_TEXT);
}

/// The links: the club (0x7d5, name and short name), the subject (0x7d7, both names) and the chairman (his name) when
/// their name ids still match (`database_staff_matches_names`), and the manager (both names).
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73e349..0x73e464).
pub(crate) unsafe fn reaction_links(s: &ReactionText, out: usize) {
    covered!("sx01b_1 reaction links");
    let c = s.club;
    exe::text_add_link(out, c.name_addr() as *const u8, 0x7d5, c);
    exe::text_add_link(out, (c.addr() + club::SHORT_NAME) as *const u8, 0x7d5, c);
    let matches = |p: Staff, ids: [u32; 3]| exe::database_staff_matches_names(p, ids[0], ids[1], ids[2], 0usize) != 0;
    if !s.subject.is_null() && matches(s.subject, s.subject_ids) {
        exe::text_add_link(out, s.subject_name.as_ptr(), 0x7d7, s.subject.addr());
        exe::text_add_link(out, s.subject_short.as_ptr(), 0x7d7, s.subject.addr());
    }
    if !s.chairman.is_null() && matches(s.chairman, s.chairman_ids) {
        exe::text_add_link(out, s.chairman_name.as_ptr(), 0x7d7, s.chairman.addr());
    }
    if !s.manager.is_null() && matches(s.manager, s.manager_ids) {
        exe::text_add_link(out, s.manager_name.as_ptr(), 0x7d7, s.manager.addr());
        exe::text_add_link(out, s.manager_short.as_ptr(), 0x7d7, s.manager.addr()); // sx01b_1: the manager's links
    }
}

/// The comparer of the media text writers of sx01e: `compare_text_writer` (the original into `out`, the copy into a
/// local Text, the generator restored and checked), the text not compared when the copy left it unset
/// (`MEDIA_TEXT_UNSET`); the message names the writer, the part and the slot `kind_slot`.
pub(crate) unsafe fn compare_media_text_writer(what: &str, news: usize, body: u32, kind_slot: u32, out: usize, original: impl FnOnce(), rust: impl FnOnce(usize)) {
    MEDIA_TEXT_UNSET.store(false, Relaxed);
    let mut local = [0usize; 2];
    let lp = local.as_mut_ptr() as usize;
    let (_, _, same_rng, _, _) = crate::comparison::side_by_side(&crate::rng::STATE_REGIONS, original, || crate::rng::without_counting(|| rust(lp)));
    let (mo, mr) = (text_contents(out), text_contents(lp));
    exe::drop_text(local.as_mut_ptr());
    let unset = MEDIA_TEXT_UNSET.swap(false, Relaxed);
    let show = |t: &(Vec<u8>, Vec<(Vec<u8>, u32, u32)>)| {
        format!("{:?} {:x?}", String::from_utf8_lossy(&t.0), t.1.iter().map(|l| (String::from_utf8_lossy(&l.0).into_owned(), l.1, l.2)).collect::<Vec<_>>())
    };
    SCOREBOARD.record(same_rng && (unset || mo.0 == mr.0) && mo.1 == mr.1, || {
        format!("{}({}, slot {} = {}, unset {}): original {} rust {}", what, if body != 0 { "body" } else { "headline" }, kind_slot,
            exe::newsitem_get_slot(news, kind_slot) as i32, unset, show(&mo), show(&mr))
    });
}

/// Writes the body of news item 0xbdb, a player's apology (`write_player_apology_news_text`): slots 0..3 the player,
/// 4 the club, 5 the kind, 7 the variant; the player's full name (0x190, style 1). By kind: 0x25 he will fight for
/// his place; 0x78 sorry for his form, thanks for your defence; 0x11 his form fell short, your defence is
/// appreciated; 0, 2..5, 0xd, 0xe by variant (0 his form not up to the club's standards, with the club's long name; 1
/// a press report of his apology; 2 sorry, your criticism was fair; other an apology to the supporters); 1 embarrassed
/// about media quotes; 0x1e an apology to his team-mates; 0x20 an apology to the club's supporters over quotes, with
/// the club's short name; 6 his disciplinary record; 0x23 comments about you; 8 missing training; 0x13 his playing
/// position; 0xa petulance after a substitution; others (and kinds above 0x78) his unprofessional behaviour. The name
/// links to the player when the names match.
pub(crate) unsafe fn apology_body(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 1);
    let club = club_at(exe::newsitem_get_slot(news, 4) as i32 as isize);
    let kind = exe::newsitem_get_slot(news, 5);
    exe::newsitem_get_slot(news, 6);
    let variant = exe::newsitem_get_slot(news, 7) as i32;
    let p = player.ptr();
    covered!("sx01e_3 apology text body");
    match kind {
        0x25 => media_text!(t, 0xa18840, p), // "... is prepared to fight for his place in the team."
        0x78 => media_text!(t, 0xa1877c, p),
        0x11 => media_text!(t, 0xa18694, p),
        0 | 2..=5 | 0xd | 0xe => match variant {
            0 => {
                let (g, name) = club_long_name(club);
                media_text!(t, 0xa183c0, g, g, p, name); // "... not been up to the standards expected by {}<club>{} ..."
            }
            1 => media_text!(t, 0xa1848c, 0x64, p), // "A press report appeared today containing an apology by ..."
            2 => media_text!(t, 0xa18510, p),
            _ => media_text!(t, 0xa185d0, p), // "... has publicly apologised to club supporters ..."
        },
        1 => media_text!(t, 0xa18308, p),
        0x1e => media_text!(t, 0xa18228, p),
        0x20 => {
            let (g, name) = club_short_name(club);
            media_text!(t, 0xa18130, g, g, p, name); // "... publicly apologised to {}<club>{} supporters over quotes ..."
        }
        6 => media_text!(t, 0xa18078, p),
        0x23 => media_text!(t, 0xa17f8c, p),
        8 => media_text!(t, 0xa17f00, p),
        0x13 => media_text!(t, 0xa17e34, p),
        0xa => media_text!(t, 0xa17d98, p),
        _ => media_text!(t, 0xa17cd8, p), // "... letting the club down with his recent unprofessional behaviour ..."
    }
    t.set();
    if player.matches() {
        player.link(t);
    }
}

/// Writes the headline of news item 0xbdb: the player's short name (0x190, style 5); kind 0x25 "will fight for his
/// place", otherwise by the variant's parity "apologises" (odd) or "admits his mistake" (even); the name links to the
/// player when the names match.
pub(crate) unsafe fn apology_headline(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 5);
    let kind = exe::newsitem_get_slot(news, 5);
    let variant = exe::newsitem_get_slot(news, 7) as i32;
    covered!("sx01e_3 apology text headline");
    let tpl = if kind == 0x25 {
        0xa17c80 // "... indicates he will fight for his place in the team"
    } else if variant % 2 != 0 {
        0xa17c54 // "... apologises"
    } else {
        0xa17c20 // "... admits his mistake"
    };
    media_text!(t, tpl, player.ptr());
    t.set();
    if player.matches() {
        player.link(t);
    }
}

/// Writes the body of news item 0xbcf, a player or his agent asking you for support against the media: slots 0..3 the
/// player (full name, 0x190, style 1), 4 the club, 5 the kind, 6 the media topic, 7 your reply, 8 the case, 9 the
/// "no longer needed" mark. Kind 2 is the player himself: case 3 the end of his career at the club; topic 2 he wants
/// public support; topic 3 misquoted (reply 2), upset at your answer to his honesty (reply 4) or doubts about his
/// future; other topics a training ground argument. Otherwise his agent: case 3 his player talks to other clubs (with
/// the mark) or wants your help to leave the club (short name); topic 2 or 3 more support (3: misquoted); reply 4 a
/// fax to accept the player's assessment or he moves on; reply 0 disbelief at your attack; others more support or he
/// moves on. The name links to the player when the names match.
pub(crate) unsafe fn backing_request_body(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 1);
    let club = club_at(exe::newsitem_get_slot(news, 4) as i32 as isize);
    let s = |k: u32| exe::newsitem_get_slot(news, k) as i32;
    let (kind, topic, reply, case, unwanted) = (s(5), s(6), s(7), s(8), s(9));
    let p = player.ptr();
    if kind == 2 {
        covered!("sx01e_3 backing request text from the player");
        if case == 3 {
            media_text!(t, 0xa3879c, p); // "... very disappointed by your public announcement of the end of his career ..."
        } else if topic == 2 {
            media_text!(t, 0xa386f0, 0x64, p);
        } else if topic == 3 {
            match reply {
                2 => media_text!(t, 0xa385d0, p), // "... upset that he has been misquoted by the media ..."
                4 => media_text!(t, 0xa384fc, p), // "... upset at your response to his honesty to the press ..."
                _ => media_text!(t, 0xa38408, p), // "... the media are casting doubts on his future at the club ..."
            }
        } else {
            media_text!(t, 0xa3834c, p); // "In a training ground argument ..."
        }
    } else {
        covered!("sx01e_3 backing request text from the agent");
        if case == 3 {
            let (g, name) = club_short_name(club);
            let tpl = if unwanted != 0 { 0xa38d18 } else { 0xa38c2c }; // "... talking to other clubs" / "... facilitate his player's move"
            media_text!(t, tpl, 0x64, g, g, p, name);
        } else if topic == 2 {
            media_text!(t, 0xa38ba4, 0x64, p);
        } else if topic == 3 {
            media_text!(t, 0xa38ad0, 0x64, p);
        } else if reply == 4 {
            media_text!(t, 0xa38a04, 0x64, p); // "... informed you in a fax ..."
        } else if reply == 0 {
            media_text!(t, 0xa38928, 0x64, p); // "... expressed disbelief at your vicious attack on him ..."
        } else {
            media_text!(t, 0xa3882c, 0x64, p, p);
        }
    }
    t.set();
    if player.matches() {
        player.link(t);
    }
}

/// Writes the headline of news item 0xbcf (the player's short name, 0x190, style 5): kind 2 "requests backing"
/// (topic 2), "responds to criticism" (reply 4) or "demands support"; otherwise the agent's "request", "responds to
/// criticism" or "Agent demands support"; the name links to the player when the names match.
pub(crate) unsafe fn backing_request_headline(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 5);
    let s = |k: u32| exe::newsitem_get_slot(news, k) as i32;
    let (kind, topic, reply) = (s(5), s(6), s(7));
    let p = player.ptr();
    match (kind == 2, topic == 2, reply == 4) {
        (true, true, _) => media_text!(t, 0xa38264, p), // "... requests backing"
        (true, false, true) => media_text!(t, 0xa3822c, p), // "... responds to criticism"
        (true, false, false) => media_text!(t, 0xa381f8, p), // "... demands support"
        (false, true, _) => media_text!(t, 0xa38318, 0x64, p), // "...{} agent request"
        (false, false, true) => media_text!(t, 0xa382d8, 0x64, p), // "...{} agent responds to criticism"
        (false, false, false) => media_text!(t, 0xa38298, 0x64, p), // "Agent demands support for ..."
    }
    t.set();
    if player.matches() {
        player.link(t);
    }
}

/// Writes the body of news item 0xbdc, a player answering his manager's criticism or the media attention: slots 0..3
/// the player (full and short names, 0x78), 4 the club (short name), 5 the case, 6 the variant, 9..12 the manager
/// (full and short names, 0x78). Case 0: variant 2 he acknowledged the criticism, otherwise he is unperturbed; case 1:
/// variant 1 or 3 unaffected (a player of his ability), 2 he is too important for the manager to act; case 2 (and any
/// case above 4): variant 1 or 3 unruffled (the fans will back him), 2 unconcerned (a loyal servant); case 3 he
/// dismissed the criticism (the manager will not keep his job), 4 likewise (he will outlast the manager). Cases 1 and
/// 2 with another variant leave the text unwritten (the original copies its uninitialised buffer, `MEDIA_TEXT_UNSET`).
/// Links: the player's two names and the manager's two names when the names match, the club's short name.
pub(crate) unsafe fn criticism_reaction_body(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x78, 1);
    let player_short = player.restyled(0x78, 5);
    let club = club_at(exe::newsitem_get_slot(news, 4) as i32 as isize);
    let case = exe::newsitem_get_slot(news, 5);
    let variant = exe::newsitem_get_slot(news, 6) as i32;
    exe::newsitem_get_slot(news, 7);
    let manager = NewsName::read(news, 9, 0x78, 1);
    let manager_short = manager.restyled(0x78, 5);
    let (g, name) = club_short_name(club);
    let (p, m, ms) = (player.ptr(), manager.ptr(), manager_short.ptr());
    covered!("sx01e_3 criticism reaction text body");
    match case {
        0 if variant == 2 => media_text!(t, 0xa392a0, g, g, 0x64, name, p, m, ms), // "... has acknowledged manager ...{s} criticism"
        0 => media_text!(t, 0xa393a4, g, g, name, p), // "... appears to be unperturbed by the media attention ..."
        3 => media_text!(t, 0xa395d8, g, g, 0x64, name, p, m, ms), // "... doesn't expect ... to keep his job ..."
        4 => media_text!(t, 0xa39498, g, g, 0x64, name, p, m, ms), // "... is likely to leave the club before he does."
        1 => match variant {
            1 | 3 => media_text!(t, 0xa39064, g, g, name, p), // "... a player of his own ability is not easily distracted ..."
            2 => media_text!(t, 0xa39158, g, g, 0x64, name, p, m, ms), // "... so important to the club ..."
            _ => t.unset(),
        },
        _ => match variant {
            1 | 3 => media_text!(t, 0xa38e40, g, g, name, p), // "... the fans will back him through any difficulties ..."
            2 => media_text!(t, 0xa38f40, g, g, 0x64, name, p, m), // "... a loyal servant of the club ..."
            _ => t.unset(),
        },
    }
    t.set();
    if player.matches() {
        player.link(t);
        player_short.link(t);
    }
    if manager.matches() {
        manager.link(t);
        manager_short.link(t);
    }
    t.link_club_short(club);
}

/// Writes the headline of news item 0xbdc (the player's short name, 0x190, style 5): "questions boss" with slot 7 set
/// and case 3 or 4, otherwise "quoted in media"; the name links to the player when the names match.
pub(crate) unsafe fn criticism_reaction_headline(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 5);
    let case = exe::newsitem_get_slot(news, 5);
    let reply = exe::newsitem_get_slot(news, 7);
    let tpl = if reply != 0 && (case == 3 || case == 4) { 0xa38e10 } else { 0xa38ddc }; // "... questions boss" / "... quoted in media"
    media_text!(t, tpl, player.ptr());
    t.set();
    if player.matches() {
        player.link(t);
    }
}

/// Writes the body of news item (6, 0x178e), a manager complaining to the FA: slots 0 the club (long and short names),
/// 1..4 the manager (full and short names, 0x190), 5 the case, 6..9 the player (full name), 10 the games of his ban
/// (-1 for a ban in days), 11 the days, 12 a nation (its adjective, `exe::nation_get_nationality_adjective`, fetched
/// and not used), 13 the matches of the touchline ban. Case 0 the manager stood by the player; 1 cap in hand to the
/// FA for the removal of his ban (games or days); 2 outspoken against the refereeing; 3 a refereeing conspiracy; 4 the
/// FA losing patience; 5 the FA fined the club 25000 (`exe::cash_get_display_amount`, `exe::cash_format_money`) and a
/// touchline ban; above 5 the text is unwritten (`MEDIA_TEXT_UNSET`). Links: the club's short and long names, the
/// player and the manager when the names match.
pub(crate) unsafe fn fa_complaint_body(news: usize, t: &mut MediaText, club: Club) {
    let manager = NewsName::read(news, 1, 0x190, 1);
    let manager_short = manager.restyled(0x190, 5);
    let player = NewsName::read(news, 6, 0x190, 1);
    let s = |k: u32| exe::newsitem_get_slot(news, k) as i32;
    let (case, games, days, matches) = (s(5), s(10), s(11), s(13));
    let (lg, long) = club_long_name(club);
    let (sg, short) = club_short_name(club);
    let (m, ms, p) = (manager.ptr(), manager_short.ptr(), player.ptr());
    covered!("sx01e_3 FA complaint text body");
    match case {
        0 => media_text!(t, 0xa56984, lg, lg, long, m, p, ms), // "... stood by ... today."
        1 if games != -1 => media_text!(t, 0xa567e8, lg, lg, 0x64, games, sg, sg, games, long, m, p, games, short, p, games),
        1 => media_text!(t, 0xa5665c, lg, lg, 0x64, sg, sg, long, m, p, days, short, p, days), // "... day ban."
        2 => media_text!(t, 0xa564c4, lg, lg, sg, sg, long, m, ms, short), // "Outspoken ... manager ..."
        3 => media_text!(t, 0xa56360, lg, lg, long, m, ms), // "... a refereeing conspiracy against his side."
        4 => media_text!(t, 0xa561e0, lg, lg, long, m, ms), // "Sources at the FA have said that they are losing patience ..."
        5 => {
            let fine: u32 = 0x61a8;
            let amount = exe::cash_get_display_amount(&fine, 6);
            let mut money = [0u8; 0x1f4];
            exe::cash_format_money(money.as_mut_ptr() as usize, 0x1f4, amount, 6);
            media_text!(t, 0xa56064, lg, lg, 0x64, matches, long, money.as_ptr(), m, ms, matches); // "The Football Association have fined ..."
        }
        _ => t.unset(),
    }
    t.set();
    t.link_club_short(club);
    t.link(long, 0x7d5, club.addr());
    if player.matches() {
        player.link(t);
    }
    if manager.matches() {
        manager.link(t);
    }
}

/// Writes the headline of news item (6, 0x178e) (the manager's and the player's short names, 0x190, style 5): 0 the
/// manager defends the player, 1 clutches at straws, 2 criticises refereeing, 3 attacks a referee conspiracy, 4 the FA
/// losing patience, 5 the FA fine the club (short name) over his outburst; above 5 unwritten (`MEDIA_TEXT_UNSET`).
/// Links: the manager when the names match, the club's short name.
pub(crate) unsafe fn fa_complaint_headline(news: usize, t: &mut MediaText, club: Club) {
    let manager = NewsName::read(news, 1, 0x190, 5);
    let player = NewsName::read(news, 6, 0x190, 5);
    let case = exe::newsitem_get_slot(news, 5);
    let m = manager.ptr();
    match case {
        0 => media_text!(t, 0xa56018, m, player.ptr()), // "... defends ..."
        1 => media_text!(t, 0xa55fe0, m), // "... clutches at straws"
        2 => media_text!(t, 0xa55f98, m), // "... criticises poor refereeing standards"
        3 => media_text!(t, 0xa55f58, m), // "... attacks referee conspiracy"
        4 => media_text!(t, 0xa55f0c, m), // "FA rumoured to be losing patience with ..."
        5 => {
            let (g, short) = club_short_name(club);
            media_text!(t, 0xa55eac, g, g, 0x64, short, m); // "FA fine {}<club>{} over ...{s} outburst"
        }
        _ => t.unset(),
    }
    t.set();
    if manager.matches() {
        manager.link(t);
    }
    t.link_club_short(club);
}

/// Writes the body of news item 0xbcb, a player filmed making obscene gestures to the fans (into the shared buffer
/// 0xde1f64): slots 0..3 the player (full and short names, 0x190), 4 his club, 5 the form of the story, the match
/// record from slot 6 and the shoot-out after it. The score is "%d-%d" with the higher goals first. With slot 5 set:
/// "During {club}'s {score} {competition} draw / win / defeat against {opponent}, {player} incited fury ..."; without
/// it "{player} has been captured on camera making obscene gestures to {opponent} fans during ..."; a draw gets the
/// shoot-out sentence (`append_shootout`). Links: the club's long and short names, the opponent's, the competition
/// (0x7d0), the score (`NewsMatch::link_score`) and the player's two names when they match.
pub(crate) unsafe fn obscene_gesture_body(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 1);
    let club = club_at(exe::newsitem_get_slot(news, 4) as i32 as isize);
    let filmed_at_match = exe::newsitem_get_slot(news, 5) != 0;
    let mut k: u8 = 6;
    let m = NewsMatch::read(news, &mut k);
    let shootout = exe::newsitem_get_slot(news, k as u32);
    let short = player.restyled(0x190, 5);
    let (g1, g2) = m.goals();
    let mut score = [0u8; 0x20];
    story_crt!(score.as_mut_ptr(), 0x98c114, g1.max(g2) as i32, g1.min(g2) as i32); // "%d-%d"
    let comp = m.competition();
    let other = m.other_club();
    let (pg, own) = club_short_name(club);
    let (og, other_long) = club_long_name(other);
    let cg = read_i8(comp + competition::SHORT_GENDER_NAME) as i32;
    let comp_short = comp + competition::SHORT_NAME;
    let (full, sc) = (player.ptr(), score.as_ptr() as usize);
    if filmed_at_match {
        covered!("sx01e_4 obscene gesture text during the match");
        let tpl = if g1 == g2 { 0xa55d48 } else if g1 > g2 { 0xa55be4 } else { 0xa55a7c }; // draw / win / defeat
        media_text!(t, tpl, pg, pg, cg, cg, og, og, own, sc, comp_short, other_long, full, short.ptr());
    } else if g1 == g2 {
        media_text!(t, 0xa55924, 0x64, pg, pg, og, og, cg, cg, own, full, other_long, sc, comp_short);
    } else {
        let tpl = if g1 > g2 { 0xa557cc } else { 0xa55674 }; // win / defeat
        media_text!(t, tpl, 0x64, 0x64, og, og, pg, pg, 0x64, cg, cg, full, other_long, own, sc, comp_short);
    }
    if g1 == g2 {
        append_shootout(t, shootout, club);
    }
    t.set();
    t.link(club.addr() + club::NAME, 0x7d5, club.addr());
    t.link_club_short(club);
    t.link(other_long, 0x7d5, other.addr());
    t.link_club_short(other);
    t.link(comp_short, 0x7d0, comp);
    m.link_score(t, sc);
    if player.matches() {
        player.link(t);
        short.link(t);
    }
}

/// Writes the headline of news item 0xbcb (into 0xde1f64): the player's short name (0x190, style 5); "caught on camera"
/// when (slot 5 + 1) × his id mod 7 is above 3, otherwise "banned for gesture"; the name links to him with type
/// 0x7da when the names match.
pub(crate) unsafe fn obscene_gesture_headline(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 5);
    let form = exe::newsitem_get_slot(news, 5) as i32;
    let tpl = if form.wrapping_add(1).wrapping_mul(player.id as i32) % 7 > 3 { 0xa55640 } else { 0xa55608 };
    media_text!(t, tpl, 0x64, player.ptr());
    t.set();
    if player.matches() {
        t.link(player.ptr(), 0x7da, staff_at(player.id as i32 as isize).addr());
    }
}

/// Reads news item 0xbe4 and writes its outlet (`media_story_outlet`, which no template uses).
pub(crate) unsafe fn sale_unrest_read(news: usize) -> SaleUnrest {
    let s = |k: u32| exe::newsitem_get_slot(news, k) as i32;
    let player = NewsName::read(news, 4, 0x190, 1);
    let player_short = player.restyled(0x190, 5);
    let manager = NewsName::read(news, 0, 0x190, 1);
    let manager_short = manager.restyled(0x190, 5);
    let sold = NewsName::read(news, 8, 0x190, 1);
    let sold_short = sold.restyled(0x190, 5);
    let seller = club_at(s(12) as isize);
    let mut outlet = [0u8; 0x78];
    media_story_outlet(seller, s(12), s(15), s(16), &mut outlet);
    SaleUnrest { manager, manager_short, player, player_short, sold, sold_short, seller, buyer: club_at(s(13) as isize), case: s(14), story: s(17) == 2 }
}

/// Writes the body of news item 0xbe4: without the story form the tea lady's line ("Mary the tea-lady was upset by
/// the sale of Roy Keane ..."); otherwise by case: 0 several players declined to comment, 1 the manager's decision
/// sparked rumours of discontent, 2 the buyer's acquisition prompted the player to speak out against the manager,
/// other the player is unhappy that his former colleague was transferred. Links: the seller's and buyer's short and
/// long names and the player's two names when they match.
pub(crate) unsafe fn sale_unrest_body(u: &SaleUnrest, t: &mut MediaText) {
    let (sl, seller_long) = club_long_name(u.seller);
    let (ss, seller_short) = club_short_name(u.seller);
    let (bl, buyer_long) = club_long_name(u.buyer);
    let (bs, buyer_short) = club_short_name(u.buyer);
    if !u.story {
        covered!("sx01e_4 sale unrest text tea lady");
        story_crt!(t.buf(), 0xa5a304); // "Mary the tea-lady was upset by the sale of Roy Keane ..."
    } else {
        covered!("sx01e_4 sale unrest text body");
        match u.case {
            0 => media_text!(t, 0xa59e14, sl, sl, 0x64, bs, bs, seller_long, u.sold.ptr(), buyer_short), // "Several ... players have declined to comment ..."
            1 => media_text!(t, 0xa59f70, bl, bl, ss, ss, 0x64, u.manager.ptr(), u.sold.ptr(), buyer_long, seller_short), // "Manager ...{s} decision ..."
            2 => media_text!(t, 0xa5a080, bl, bl, ss, ss, 0x64, buyer_long, seller_short, u.sold.ptr(), u.player.ptr(), u.manager_short.ptr()),
            _ => media_text!(t, 0xa5a1ec, sl, sl, 0x64, 0x64, bs, bs, seller_long, u.player.ptr(), u.sold.ptr(), buyer_short), // "Worried ... star ..."
        }
    }
    t.set();
    t.link_club_short(u.seller);
    t.link(seller_long, 0x7d5, u.seller.addr());
    t.link_club_short(u.buyer);
    t.link(buyer_long, 0x7d5, u.buyer.addr());
    if u.player.matches() {
        u.player.link(t);
        u.player_short.link(t);
    }
}

/// Writes the headline of news item 0xbe4 (the player's name formatted again in style 5): without the story form "Mary
/// the tea lady celebrates victory"; cases 0 and 1 "{sold player} sale causes unrest", others "{player} worried by sale
/// of {sold player}". Links: the player's and the sold player's short names when they match.
pub(crate) unsafe fn sale_unrest_headline(news: usize, u: &SaleUnrest, t: &mut MediaText) {
    NewsName::read(news, 4, 0x190, 5);
    if !u.story {
        story_crt!(t.buf(), 0xa593a4); // "Mary the tea lady celebrates victory"
    } else if (0..=1).contains(&u.case) {
        media_text!(t, 0xa59dd4, u.sold_short.ptr());
    } else {
        media_text!(t, 0xa59d70, u.player_short.ptr(), u.sold_short.ptr());
    }
    t.set();
    if u.player.matches() {
        u.player_short.link(t);
    }
    if u.sold.matches() {
        u.sold_short.link(t);
    }
}

/// Writes the body of news item 0xbe6: slots 0..19 the people, 8 the form, 9 the player's club, 10 the other club, 11
/// his red cards, 20 the response, the match record from 21. The story (`sent_off_story`) and, with a response, the
/// reply (`sent_off_reply`) joined by "%s\n\n%s". Links: the other club's short and long names, the player's club's,
/// the player's two names, his club manager, the other player and the other manager, each when the names match.
pub(crate) unsafe fn sent_off_body(news: usize, t: &mut MediaText) {
    let names = SentOffNames {
        player: NewsName::read(news, 0, 0x190, 1),
        player_short: NewsName::read(news, 0, 0x190, 5),
        other_player: NewsName::read(news, 4, 0x190, 1),
        manager: NewsName::read(news, 12, 0x190, 5),
        other_manager: NewsName::read(news, 16, 0x190, 5),
    };
    let own = club_at(exe::newsitem_get_slot(news, 9) as i32 as isize);
    let other_id = exe::newsitem_get_slot(news, 10) as i32;
    let other = if other_id != -1 { club_at(other_id as isize) } else { Club(0) }; // the original keeps a stale register
    let mut k: u8 = 21;
    let m = NewsMatch::read(news, &mut k);
    covered!("sx01e_4 sending off text body");
    let mut story = [0u8; 0x1400];
    let mut reply = [0u8; 0x1400];
    sent_off_story(news, &mut story, &names, own, other, &m);
    if sent_off_reply(news, &mut reply, &names, own) {
        story_crt!(t.buf(), 0x991948, story.as_ptr(), reply.as_ptr()); // "%s\n\n%s"
    } else {
        story_crt!(t.buf(), 0x991944, story.as_ptr()); // "%s"
    }
    t.set();
    t.link_club_short(other);
    t.link(other.addr() + club::NAME, 0x7d5, other.addr());
    t.link_club_short(own);
    t.link(own.addr() + club::NAME, 0x7d5, own.addr());
    if names.player.matches() {
        names.player.link(t);
        names.player_short.link(t);
    }
    for n in [&names.manager, &names.other_player, &names.other_manager] {
        if n.matches() {
            n.link(t);
        }
    }
}

/// Writes the headline of news item 0xbe6 (the player's short name, 0x190, style 5): with slot 8 "{player} lashes out",
/// otherwise "{player} should be put on a leash"; the name links to the player when the names match.
pub(crate) unsafe fn sent_off_headline(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 5);
    covered!("sx01e_4 sending off text headline");
    let tpl = if exe::newsitem_get_slot(news, 8) != 0 { 0xa56ae4 } else { 0xa56aa4 };
    media_text!(t, tpl, player.ptr());
    t.set();
    if player.matches() {
        player.link(t);
    }
}

/// Reads news item 0xbe5 and writes the names, the position (`exe::write_position_name`) and the outlet
/// (`media_story_outlet`).
pub(crate) unsafe fn signing_text_read(news: usize) -> SigningText {
    let s = |k: u32| exe::newsitem_get_slot(news, k);
    let club_index = s(4) as i32;
    let who = s(9) as i32;
    let (spokesman_id, spokesman, k) = if who == 2 {
        (s(11) as i32, NewsName::read(news, 11, 0x190, 1), 15)
    } else {
        let mut n = NewsName { id: 0, names: [0; 3], text: [0; 0x190] };
        story_crt!(n.text.as_mut_ptr(), 0xa592c8); // "Jake Vaughan"
        (0, n, 11)
    };
    let named = s(k);
    let person = NewsName::new(s(k + 1), [s(k + 2), s(k + 3), s(k + 4)], 0x190, 5);
    let player = NewsName::read(news, 0, 0x190, 1);
    let player_short = player.restyled(0x190, 5);
    let mut t = SigningText {
        player, player_short, club: club_at(club_index as isize), form: s(5), who, spokesman_id, spokesman, named, person,
        position: [0; 0xc8], position_gender: 0, outlet: [0; 0x78], outlet_gender: 0,
    };
    t.position_gender = exe::write_position_name(s(8), t.position.as_mut_ptr() as usize, 0xc8, 1) as i8 as i32;
    t.outlet_gender = media_story_outlet(t.club, club_index, s(6) as i32, s(7) as i32, &mut t.outlet) as i8 as i32;
    t
}

/// Writes the body of news item 0xbe5: the squad (2) with or without a named spokesman and by the form, the stadium's
/// name in the texts; the fans (1) with the named person, or by the form with the position (and the outlet); others
/// the tea lady ("Mary the tea lady was pleased by signing of %s ..."). Links: the club's short and long names, the
/// spokesman (2) and the player's two names when they match.
pub(crate) unsafe fn signing_body(s: &SigningText, t: &mut MediaText) {
    let (lg, long) = club_long_name(s.club);
    let (sg, short) = club_short_name(s.club);
    let (p, spokes, person) = (s.player.ptr(), s.spokesman.ptr(), s.person.ptr());
    match s.who {
        2 => {
            covered!("sx01e_5 signing text squad");
            let (stg, stadium) = club_stadium_name(s.club);
            match (s.named != 0, s.form != 0) {
                (true, true) => media_text!(t, 0xa59144, lg, lg, 0x64, stg, stg, 0x64, long, spokes, stadium, p),
                (true, false) => media_text!(t, 0xa58fe4, lg, lg, 0x64, stg, stg, 0x64, sg, sg, long, spokes, stadium, p, short),
                (false, true) => media_text!(t, 0xa58df0, lg, lg, 0x64, stg, stg, 0x64, sg, sg, long, p, stadium, spokes, short),
                (false, false) => media_text!(t, 0xa58d0c, lg, lg, 0x64, 0x64, long, p, spokes),
            }
        }
        1 => {
            covered!("sx01e_5 signing text fans");
            let (pg, og) = (s.position_gender, s.outlet_gender);
            let pos = s.position.as_ptr() as usize;
            if s.named != 0 {
                media_text!(t, 0xa58b9c, lg, lg, 0x64, 0x64, long, person, p);
            } else if s.form != 0 {
                media_text!(t, 0xa58a78, lg, lg, 0x64, pg, pg, 0x64, sg, sg, long, person, pos, p, short);
            } else {
                media_text!(t, 0xa588cc, lg, lg, pg, pg, 0x64, og, og, 0x64, sg, sg, long, pos, p, s.outlet.as_ptr(), person, short);
            }
        }
        _ => story_crt!(t.buf(), 0xa5922c, p), // "Mary the tea lady was pleased by signing of %s ..."
    }
    t.set();
    t.link_club_short(s.club);
    t.link(long, 0x7d5, s.club.addr());
    if s.who == 2 && s.spokesman.matches() {
        s.spokesman.link(t);
    }
    if s.player.matches() {
        s.player.link(t);
        s.player_short.link(t);
    }
}

/// Writes the headline of news item 0xbe5 (the player's short name, and the spokesman's short name when there is one):
/// the fans celebrate (1), the players celebrate or the spokesman celebrates (2), or the tea lady is pleased. Links:
/// the spokesman (2) and the player when the names match.
pub(crate) unsafe fn signing_headline(s: &mut SigningText, t: &mut MediaText) {
    let player = s.player.restyled(0x190, 5);
    if s.who == 2 && s.spokesman_id != -1 {
        s.spokesman = s.spokesman.restyled(0x190, 5);
    }
    let p = player.ptr();
    match s.who {
        1 => media_text!(t, 0xa587b0, 0x64, p), // "Fans celebrate signing of ..."
        2 if s.spokesman_id == -1 => media_text!(t, 0xa5885c, 0x64, p), // "Players celebrate signing of ..."
        2 => media_text!(t, 0xa587f4, 0x64, s.spokesman.ptr(), p), // "... celebrates signing ..."
        _ => story_crt!(t.buf(), 0xa588a0, p), // "Mary the tea lady pleased by signing of %s"
    }
    t.set();
    if s.who == 2 && s.spokesman.matches() {
        s.spokesman.link(t);
    }
    if player.matches() {
        player.link(t);
    }
}

/// Reads news item (2, 0x2e) and writes the outlet (`media_story_outlet`, used by no template).
pub(crate) unsafe fn trophy_text_read(news: usize) -> TrophyText {
    let s = |k: u32| exe::newsitem_get_slot(news, k) as i32;
    let manager = NewsName::read(news, 0, 0x190, 1);
    let manager_short = manager.restyled(0x190, 5);
    let club = club_at(s(4) as isize);
    let mut outlet = [0u8; 0x78];
    media_story_outlet(club, s(4), s(7), s(8), &mut outlet);
    TrophyText {
        manager, manager_short, club,
        comp: read_usize(G_CLUB_COMP_TABLE).wrapping_add((s(5) as usize).wrapping_mul(0x6b)),
        who: s(9), before: s(10), mark: s(11) as u32, days: s(12), now: s(13),
    }
}

/// Writes the body of news item (2, 0x2e): the board (3) or the supporters (1) praise the manager after the title or
/// cup, with a second paragraph by his ratings and time at the club, joined by "%s\n\n%s"; others the tea lady.
/// Links: the club's short and long names, the manager's two names when they match and the competition's name (0x7d0).
pub(crate) unsafe fn trophy_body(s: &TrophyText, t: &mut MediaText) {
    let (lg, long) = club_long_name(s.club);
    let (sg, short) = club_short_name(s.club);
    let (kg, comp_short) = (read_i8(s.comp + competition::SHORT_GENDER_NAME) as i32, s.comp + competition::SHORT_NAME);
    let ms = s.manager_short.ptr();
    let mut head = [0u8; 0x1400];
    let mut second = [0u8; 0x1400];
    let (h, x) = (head.as_mut_ptr(), second.as_mut_ptr());
    let joined = match s.who {
        3 => {
            covered!("sx01e_5 trophy text board");
            let tpl = if s.mark != 0 { 0xa59c18 } else if s.before < 0x128e { 0xa5997c } else { 0xa598e8 };
            story_lang!(h, tpl, lg, lg, kg, kg, long, comp_short);
            let paragraph = trophy_board_second(s);
            match paragraph {
                Some((tpl, 0)) => story_lang!(x, tpl),
                Some((tpl, 1)) => story_lang!(x, tpl, ms),
                Some((tpl, _)) => story_lang!(x, tpl, sg, sg, short, ms),
                None => {}
            }
            paragraph.is_some()
        }
        1 => {
            covered!("sx01e_5 trophy text supporters");
            let tpl = if s.mark != 0 { 0xa59604 } else { 0xa5955c };
            story_lang!(h, tpl, lg, lg, 0x64, kg, kg, long, s.manager.ptr(), comp_short);
            if s.standing() > 10 && s.now < 0x1a5e && s.before > 0x1f40 {
                story_lang!(x, 0xa594e0, ms);
                true
            } else if s.now < 0x1c52 && s.before < 0x1a5e {
                story_lang!(x, 0xa59444, 0x64, ms);
                true
            } else if s.standing() > 10 && s.now < 0x1c52 && s.now > 0x1482 {
                story_lang!(x, 0xa593cc, 0x64, ms);
                true
            } else {
                false
            }
        }
        _ => {
            story_crt!(t.buf(), 0xa59cd0); // "Mary the tea lady was pleased by the team winning ..."
            t.set();
            trophy_body_links(s, t, long);
            return;
        }
    };
    if joined {
        story_crt!(t.buf(), 0x991948, h, x); // "%s\n\n%s"
    } else {
        story_crt!(t.buf(), 0x991944, h); // "%s"
    }
    t.set();
    trophy_body_links(s, t, long);
}

/// Writes the headline of news item (2, 0x2e) (the manager's short name formatted again): the fans celebrate winning
/// the competition (1), the board is pleased (before below 5250) or delighted (3), or the tea lady celebrates. Links:
/// the manager when the names match, the competition's short name (0x7d0).
pub(crate) unsafe fn trophy_headline(s: &TrophyText, t: &mut MediaText) {
    let manager = s.manager.restyled(0x190, 5);
    covered!("sx01e_5 trophy text headline");
    let (kg, comp_short) = (read_i8(s.comp + competition::SHORT_GENDER_NAME) as i32, s.comp + competition::SHORT_NAME);
    match s.who {
        1 => media_text!(t, 0xa592d8, kg, kg, comp_short), // "Fans celebrate winning the ..."
        3 => media_text!(t, if s.before < 0x1482 { 0xa59360 } else { 0xa5931c }, kg, kg, comp_short), // "Board pleased / delighted by ..."
        _ => story_crt!(t.buf(), 0xa593a4), // "Mary the tea lady celebrates victory"
    }
    t.set();
    if manager.matches() {
        manager.link(t);
    }
    t.link(comp_short, 0x7d0, s.comp);
}

/// Writes the body of news item 0xbda (into the shared buffer 0xde1f64), a player thanking the manager: slots 0..3 the
/// player (full and short), 4 the club, 5 the topic, 6 a mark, 7 the variant, 8..11 the manager (full and short), 12
/// 0x420e9 when slots 13..16 hold the assistant (full name; empty without one). By topic and variant (the
/// original's two jump tables): private meetings, the assistant's report, your dismissal of press criticism, the
/// club's youngster or starlet, the manager's response... Links: the player's and the manager's two names when they
/// match, the club's short and long names.
pub(crate) unsafe fn gratitude_body(news: usize, t: &mut MediaText) {
    let s = |k: u32| exe::newsitem_get_slot(news, k);
    let player = NewsName::read(news, 0, 0x190, 1);
    let player_short = player.restyled(0x190, 5);
    let manager = NewsName::read(news, 8, 0x190, 1);
    let manager_short = manager.restyled(0x190, 5);
    let club = club_at(s(4) as i32 as isize);
    let (topic, mark, variant) = (s(5), s(6), s(7));
    let assistant_id = if s(12) == 0x420e9 { s(13) as i32 } else { -1 };
    let mut assistant = NewsName { id: 0, names: [0; 3], text: [0; 0x190] };
    assistant.text[0] = read_u8(0xad9c64); // the empty string
    if assistant_id > -1 {
        assistant = NewsName::new(assistant_id as u32, [s(14), s(15), s(16)], 0x190, 1);
    }
    let (g, short) = club_short_name(club);
    let (p, m, ms, a, ps) = (player.ptr(), manager.ptr(), manager_short.ptr(), assistant.ptr(), player_short.ptr());
    covered!("sx01e_5 gratitude text body");
    match topic {
        0x82 => media_text!(t, 0xa25de8, p), // "After training today ..."
        0x13 => media_text!(t, 0xa25d30, p),
        5 | 7 => match variant {
            0 => media_text!(t, 0xa2596c, p, m),
            1 => media_text!(t, 0xa25a78, g, g, short, p, m), // "... youngster ..."
            2 => media_text!(t, 0xa25b40, g, g, p, short, m), // "Press speculation that ..."
            _ => media_text!(t, 0xa25c58, g, g, 0x64, short, p, m), // "... starlet ..."
        },
        9 => match variant {
            0 => media_text!(t, 0xa25730, p),
            1 => media_text!(t, 0xa257cc, p), // "Your rebuttal of press criticism of your new ..."
            _ => media_text!(t, 0xa258a0, p),
        },
        2 if variant != 0 => media_text!(t, 0xa2568c, g, g, p, short),
        2 => media_text!(t, 0xa2558c, 0x64, g, g, p, m, short),
        4 if mark == 1 => media_text!(t, 0xa254cc, p), // "In a private meeting ..."
        4 => match variant {
            0 => media_text!(t, 0xa251e0, 0x64, 0x64, m, p, ms), // "...{s} response ..."
            1 => media_text!(t, 0xa252f4, p, m),
            _ => media_text!(t, 0xa253b0, 0x64, p, m, ms), // "Press speculation that ..."
        },
        0x23 => media_text!(t, 0xa25120, p),
        0 | 6 | 0xd | 0xe | 0x11 if mark == 1 => media_text!(t, 0xa25060, p),
        0 | 6 | 0xd | 0xe | 0x11 => match variant {
            0 if assistant_id > -1 => media_text!(t, 0xa24f80, a, p), // "Your assistant ..."
            0 => media_text!(t, 0xa24eb4, p), // "A member of your coaching staff reported that ..."
            1 if assistant_id > -1 => media_text!(t, 0xa24ddc, a, p),
            1 => media_text!(t, 0xa24d1c, p),
            2 => media_text!(t, 0xa24c5c, 0x64, p), // "Your dismissal of press criticism of ..."
            3 => media_text!(t, 0xa24b90, 0x64, p, m),
            _ => media_text!(t, 0xa24ad0, p),
        },
        0x21 => match variant {
            0 => media_text!(t, 0xa248c0, 0x64, p, m),
            1 => media_text!(t, 0xa24950, 0x64, m, p), // "In the wake of ..."
            _ => media_text!(t, 0xa24a60, p),
        },
        0xc | 0x12 | 0x22 => media_text!(t, 0xa24a60, p),
        3 => media_text!(t, 0xa247ec, p),
        0x25 => media_text!(t, 0xa24750, p),
        0x1e if variant == 0 => media_text!(t, 0xa244d8, 0x64, g, g, m, p, short, ps),
        0x1e if variant == 1 => media_text!(t, 0xa24638, p, m, ps), // "... is pleased ..."
        0x28..=0x34 => media_text!(t, 0xa24474, p),
        _ => media_text!(t, 0xa243f8, p), // "In a private meeting ..."
    }
    t.set();
    if player.matches() {
        player.link(t);
        player_short.link(t);
    }
    if manager.matches() {
        manager.link(t);
        manager_short.link(t);
    }
    if club.addr() != 0 {
        t.link_club_short(club);
        t.link(club.addr() + club::NAME, 0x7d5, club.addr());
    }
}

/// Writes the headline of news item 0xbda (into 0xde1f64; the player's short name): topic 0x13 he accepts your
/// decision; 0, 6, 0xd, 0xe, 0x11 and 0x23 with the mark he reacts to the manager, with variant 0 or 1 the "Report from
/// assistant manager"; 0x12, 0x21 and 0x22 he acknowledges support; otherwise he thanks the manager. The name links to
/// him when the names match.
pub(crate) unsafe fn gratitude_headline(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 5);
    let (topic, mark, variant) = (exe::newsitem_get_slot(news, 5), exe::newsitem_get_slot(news, 6), exe::newsitem_get_slot(news, 7));
    let p = player.ptr();
    covered!("sx01e_5 gratitude text headline");
    match topic {
        0x13 => media_text!(t, 0xa243bc, p), // "... accepts your decision"
        0 | 6 | 0xd | 0xe | 0x11 | 0x23 if mark == 1 => media_text!(t, 0xa24384, p), // "... reacts to manager"
        0 | 6 | 0xd | 0xe | 0x11 | 0x23 if variant <= 1 => media_text!(t, 0xa24364), // "Report from assistant manager"
        0x12 | 0x21 | 0x22 => media_text!(t, 0xa24328, p), // "... acknowledges support"
        _ => media_text!(t, 0xa242f0, p), // "... thanks manager"
    }
    t.set();
    if player.matches() {
        player.link(t);
    }
}

/// The body of news item 0xbe8 by the case (slot 15): 2 your empty promises (with a promise and a reassurance 1..3
/// dismissed 0xa586fc; a rating above 25 unconvinced by your sincerity 0xa58688; else 0xa585c8); 1 your reassurance
/// (0xa58520 first with a reassurance of 1 or 2, then by the second rating: below 21 0xa58490, above 34 0xa58414, else
/// 0xa58520); 0 the story (`wants_first_team_story`) and, with a reply, your reply (`wants_first_team_reply`) after a
/// blank line; other cases leave the text unwritten. Links: the club's short and long names, the player's two names
/// and the manager when the names match.
pub(crate) unsafe fn wants_first_team_body(w: &WantsFirstTeam, t: &mut MediaText) {
    let (lg, long) = club_long_name(w.club);
    let p = w.player.ptr();
    covered!("sxB_2 wants first team body");
    match w.s[15] {
        2 => {
            if w.s[20] != 0 && matches!(w.s[19], 1 | 2 | 3) {
                story_lang!(t.buf(), 0xa586fc, lg, lg, p, long); // "... angrily dismissed your empty promises ..."
            } else if w.s[16] > 0x19 {
                story_lang!(t.buf(), 0xa58688, p);
            } else {
                story_lang!(t.buf(), 0xa585c8, lg, lg, p, long);
            }
        }
        1 => {
            if matches!(w.s[19], 1 | 2) {
                story_lang!(t.buf(), 0xa58520, lg, lg, p, long); // overwritten below, as in the original
            }
            if w.s[17] < 0x15 {
                story_lang!(t.buf(), 0xa58490, p);
            } else if w.s[17] > 0x22 {
                story_lang!(t.buf(), 0xa58414, p);
            } else {
                story_lang!(t.buf(), 0xa58520, lg, lg, p, long);
            }
        }
        0 => {
            let mut para = [0u8; 0x1388];
            let mut reply = [0u8; 0x1388];
            wants_first_team_story(w, para.as_mut_ptr() as usize);
            if w.s[18] == 0 {
                story_crt!(t.buf(), 0x991944, para.as_ptr()); // "%s"
            } else if wants_first_team_reply(w, reply.as_mut_ptr() as usize) {
                story_crt!(t.buf(), 0x991948, para.as_ptr(), reply.as_ptr()); // "%s\n\n%s"
            } else {
                t.unset(); // the original joins its unwritten reply buffer
            }
        }
        _ => t.unset(),
    }
    t.set();
    t.link_club_short(w.club);
    t.link(long, 0x7d5, w.club.addr());
    if w.player.matches() {
        w.player.link(t);
        w.player_short.link(t);
    }
    if w.manager.matches() {
        w.manager.link(t);
    }
}

/// The headline of news item 0xbe8 (the player's short name, 0x190, style 5): case 0 "desperate to play" (variant
/// set) or "wants first team football", 1 "thanks his manager", 2 "unconvinced by his manager"; other cases leave it
/// unwritten. The name links to the player when the names match.
pub(crate) unsafe fn wants_first_team_headline(w: &WantsFirstTeam, t: &mut MediaText) {
    let short = w.player.restyled(0x190, 5);
    let tpl = match w.s[15] {
        0 if w.s[10] != 0 => 0xa57878, // "... desperate to play"
        0 => 0xa57838, // "... wants first team football"
        1 => 0xa578b0, // "... thanks his manager"
        2 => 0xa578e8, // "... unconvinced by his manager"
        _ => 0,
    };
    covered!("sxB_2 wants first team headline");
    if tpl != 0 {
        story_lang!(t.buf(), tpl, short.ptr());
    } else {
        t.unset();
    }
    t.set();
    if short.matches() {
        short.link(t);
    }
}

/// The body of news item 0xbd9 (the player's full name twice, 0x78, style 1; the score "%d-%d" of the match, more
/// first): the lack of service (with the media story 0xa271e0, else 0xa270f0); the assistant's report
/// (`outburst_assistant_report`, the assistant's full name, 0x190); else unhappy with his team-mates (captain: media
/// story 0xa262bc, else 0xa261d4; not captain 0xa260f8, else 0xa2601c). Then your reply, or his manager's when the
/// human does not manage the club (slot 10: 1 the player may have a point, 2 dealt with internally, other the empty
/// text 0xad9c64), after a blank line. Links: the player's two names when the names match, the assistant when set and
/// his names match, the club's short name, the club's nation (`exe::database_get_national_team`: its name, short name
/// and nationality adjectives of forms 0x16..0x1f), and with a match the score when the fixture matches and the
/// opponent's long name.
pub(crate) unsafe fn outburst_body(o: &Outburst, t: &mut MediaText) {
    let name = o.name(1);
    let name2 = o.name(1);
    let mut score = [0u8; 0x14];
    let sp = score.as_mut_ptr() as usize;
    if o.has_match {
        let (g1, g2) = o.m.goals();
        story_crt!(sp, 0x98c114, g1.max(g2) as i32, g1.min(g2) as i32); // "%d-%d"
    }
    let (cs, short) = club_short_name(o.club);
    let og = o.outlet_gender as i8 as i32;
    let (p, outlet) = (name.ptr(), o.outlet.as_ptr());
    let mut assistant = [0u8; 0x190];
    let mut para = [0u8; 0x1388];
    let pp = para.as_mut_ptr() as usize;
    let mut reply = [0u8; 0x1f4];
    covered!("sxB_2 outburst body");
    if o.kind == 0x52 {
        if o.media != 0 {
            story_lang!(pp, 0xa271e0, og, og, cs, cs, outlet, short, p, name2.ptr());
        } else {
            story_lang!(pp, 0xa270f0, cs, cs, og, og, short, p, outlet);
        }
    } else if o.assistant_report != 0 && o.assistant[0] > -1 {
        let [id, a, b, c] = o.assistant;
        exe::database_format_name_from_ids(a as u32, b as u32, c as u32, assistant.as_mut_ptr(), 0x190, 1, id as u32);
        outburst_assistant_report(o, pp, p, assistant.as_ptr() as usize, sp);
    } else {
        let tpl = match (o.captain != 0, o.media != 0) {
            (true, true) => 0xa262bc,
            (true, false) => 0xa261d4,
            (false, true) => 0xa260f8,
            (false, false) => 0xa2601c,
        };
        if o.media != 0 {
            story_lang!(pp, tpl, og, og, cs, cs, outlet, short, p);
        } else {
            story_lang!(pp, tpl, cs, cs, og, og, short, p, outlet);
        }
    }
    let rp = reply.as_mut_ptr() as usize;
    let mine = o.human == o.manager;
    match o.reply {
        1 => story_lang!(rp, if mine { 0xa25f7c } else { 0xa25eec }), // "... the player may have a point."
        2 => story_lang!(rp, if mine { 0xa25fc0 } else { 0xa25f28 }), // "... dealt with internally by the club."
        _ => story_crt!(rp, 0xad9c64),
    }
    story_crt!(t.buf(), 0x991948, pp, rp); // "%s\n\n%s"
    t.set();
    if name.matches() {
        name.link(t);
        name2.link(t);
    }
    if o.assistant[0] > -1 {
        let [id, a, b, c] = o.assistant;
        if exe::database_staff_matches_names(staff_at(id as isize), a as u32, b as u32, c as u32, 0usize) != 0 {
            t.link(assistant.as_ptr() as usize, 0x7d7, staff_at(id as isize).addr());
        }
    }
    t.link_club_short(o.club);
    let nation = o.club.nation();
    t.link(nation.addr() + 4, 0x7d5, exe::database_get_national_team(nation)); // the nation's name
    t.link(nation.addr() + nation::SHORT_NAME, 0x7d5, exe::database_get_national_team(nation));
    let mut adjective = [0u8; 0x78];
    for form in 0x16..=0x1f {
        exe::nation_get_nationality_adjective(nation, adjective.as_mut_ptr() as usize, 0x78, form);
        t.link(adjective.as_ptr() as usize, 0x7d5, exe::database_get_national_team(nation));
    }
    if o.has_match {
        let m = &o.m;
        if exe::match_stats_fixture_entry_matches(read_usize(G_MATCH_STATS), m.fixture() as i32, read_i32(m.at(0x11)),
            read_i32(m.at(0x15)), read_i32(m.at(0)), read_i32(m.at(2))) != 0 {
            t.link(sp, 0x7d3, m.fixture() as usize);
        }
        let opponent = club_at(read_i32(m.at(0x15)) as isize);
        t.link(opponent.addr() + club::NAME, 0x7d5, opponent.addr());
    }
}

/// The headline of news item 0xbd9 (the player's short name, 0x78, style 5): the lack of service "blasts lack of
/// service"; the assistant's report "Feedback from Assistant Manager"; a media story when not captain "blast at club";
/// else "disheartened". When the assistant reports to the human who manages the club, no link; otherwise, when the
/// player's names match, the player's and the club's short name's links.
pub(crate) unsafe fn outburst_headline(o: &Outburst, t: &mut MediaText) {
    let name = o.name(5);
    covered!("sxB_2 outburst headline");
    if o.kind == 0x52 {
        story_lang!(t.buf(), 0xa273d4, name.ptr()); // "... blasts lack of service"
    } else if o.assistant_report != 0 && o.assistant[0] > -1 {
        story_lang!(t.buf(), 0xa273b4); // "Feedback from Assistant Manager"
    } else if o.media != 0 && o.captain == 0 {
        story_lang!(t.buf(), 0xa27380, 0x64, name.ptr()); // "...{s} blast at club"
    } else {
        story_lang!(t.buf(), 0xa27350, name.ptr()); // "... disheartened"
    }
    t.set();
    if o.report_to_human() {
        return;
    }
    if name.matches() {
        name.link(t);
        t.link_club_short(o.club);
    }
}

/// The praise topics (0x28..0x3b): the media praised the subject.
pub(crate) fn praise_topic(t: i32) -> bool {
    (0x28..=0x3b).contains(&t)
}

/// The board on the subject's outburst (topic 33): believes you were right to admit he is unhappy (answer 2) or are
/// handling it correctly; when surprised, distressed or disappointed, worried your reaction unsettles him further or
/// disappointed by your defence of him.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x739f41..0x73a08e).
pub(crate) unsafe fn reaction_board_outburst(s: &ReactionText) {
    covered!("sx01b_1 reaction board outburst");
    let a = s.args();
    let two = s.variant == 2;
    if !matches!(s.degree, 9 | 5 | 4) {
        match (s.named, two) {
            (true, true) => reaction!(0xa35974, 0x64, a.chair, a.subj, a.chair_s),
            (true, false) => reaction!(0xa35898, 0x64, a.chair, a.subj, a.chair_s),
            (false, true) => reaction!(0xa357b0, 0x64, a.subj),
            (false, false) => reaction!(0xa35720, 0x64, a.subj),
        }
        return;
    }
    match (s.named, two) {
        (true, true) => reaction!(0xa3562c, 0x64, a.chair, a.subj, a.chair_s),
        (false, true) => reaction!(0xa35530, 0x64, a.subj_s),
        (true, false) => reaction!(0xa3548c, 0x64, a.chair, a.subj),
        (false, false) => reaction!(0xa35414, 0x64, a.subj_s),
    }
}

/// The board on the rumours that the subject is not settling in the area (topic 1): pleased with your handling, or
/// (surprised, distressed, disappointed) worried, and with answer 2 that admitting it attracts more attention.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73a08e..0x73a172).
pub(crate) unsafe fn reaction_board_unsettled(s: &ReactionText) {
    covered!("sx01b_1 reaction board unsettled");
    let a = s.args();
    if !matches!(s.degree, 9 | 5 | 4) {
        if s.named {
            reaction!(0xa3530c, 0x64, a.chair, a.subj, a.chair_s);
        } else {
            reaction!(0xa3525c, 0x64, a.subj_s);
        }
    } else if !s.named {
        reaction!(0xa35008, 0x64, a.subj_s);
    } else if s.variant == 2 {
        reaction!(0xa35108, 0x64, a.chair, a.subj, a.chair_s);
    } else {
        reaction!(0xa35070, 0x64, a.chair, a.subj);
    }
}

/// The board on the media's praise of the subject (topics 0x28..0x3b, with or without a subject). Pleased or
/// delighted: your praise (answer 1: a role model when a senior squad member with professionalism, commended when in
/// form, loyal and professional, otherwise building his confidence), your words of wisdom (answer 2; without the
/// chairman's name the template still names "Marc Vaughan"), or not pandering to the media. Surprised, distressed or
/// disappointed: over-confidence, dented self-belief, or the media turning on you. Another degree writes nothing.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73a172..0x73a352).
pub(crate) unsafe fn reaction_board_praise(s: &ReactionText) {
    covered!("sx01b_1 reaction board praise");
    let a = s.args();
    match (s.degree, s.variant) {
        (2 | 3, 1) if s.named => {
            if s.status_flag != 0 && s.professionalism_flag != 0 {
                reaction!(0xa34f10, 0x64, a.chair, a.subj);
            } else if s.form_flag != 0 && s.loyalty_flag != 0 && s.professionalism_flag != 0 {
                reaction!(0xa34e18, 0x64, a.chair, a.subj);
            } else {
                reaction!(0xa34d4c, 0x64, a.chair, a.subj);
            }
        }
        (2 | 3, 1) => reaction!(0xa34cb4, 0x64, a.subj_s),
        // (the original writes "Marc Vaughan", one of its programmers, when the chairman is not named: 0x73a28a)
        (2 | 3, 2) if !s.chairman.is_null() => reaction!(0xa34bd0, 0x64, a.chair_s, a.subj_s),
        (2 | 3, _) => reaction!(0xa34b6c),
        (9 | 5 | 4, 1) if s.named => reaction!(0xa34aa4, 0x64, a.chair, a.subj),
        (9 | 5 | 4, 1) => reaction!(0xa34a3c, 0x64, a.subj_s),
        (9 | 5 | 4, 2) if s.named => reaction!(0xa34960, 0x64, a.chair, a.subj),
        (9 | 5 | 4, 2) => reaction!(0xa34890, 0x64, a.subj_s, a.subj_s),
        (9 | 5 | 4, _) => reaction!(0xa34820),
        _ => {} // writes nothing: the shared buffer keeps its last text
    }
}

/// The board surprised (degree 9). About the subject: by your defence of his performances (the money invested for
/// topic 9) or of his actions (wages and training for topic 8), by your lack of support (rest for topic 7, a special
/// talent for topic 6 with the reputation flag), by your criticism, or "career effectively over" (topic 3) when the
/// manager is not on screen. Otherwise: your lack of optimism (answer 2), false hopes (1), your silence.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73a352..0x73aaf8).
pub(crate) unsafe fn reaction_board_surprised(s: &ReactionText) {
    covered!("sx01b_1 reaction board surprised");
    let a = s.args();
    let t = s.topic;
    let act = actions_topic(t);
    if !s.about_subject() {
        match (s.variant, s.on_screen) {
            (2, true) => s.to_you_plain(0xa33160, 0xa33100),
            (2, false) => s.of_manager_plain(0xa33044, 0xa32fa0),
            (1, true) => s.to_you_plain(0xa32e8c, 0xa32d94),
            (1, false) => s.of_manager_plain(0xa31844, 0xa31764),
            (_, true) => s.to_you_plain(0xa32cb8, 0xa32bec),
            (_, false) => s.of_manager_plain(0xa32b34, 0xa32a8c),
        }
        return;
    }
    match (s.variant, s.on_screen) {
        (1, true) if !act => {
            if !s.named {
                reaction!(0xa3455c, 0x64, a.subj);
            } else if t == 9 {
                reaction!(0xa346f8, 0x64, a.chair, a.subj);
            } else {
                reaction!(0xa34628, 0x64, a.chair, a.subj);
            }
        }
        (1, true) => match (s.named, t == 8) {
            (true, true) => reaction!(0xa34440, 0x64, a.chair, a.subj),
            (true, false) => reaction!(0xa343b0, 0x64, a.chair, a.subj),
            (false, true) => reaction!(0xa342a8, 0x64, a.subj),
            (false, false) => reaction!(0xa34230, 0x64, a.subj),
        },
        (1, false) if !act => s.of_manager(0xa3417c, 0xa340d4),
        (1, false) => s.of_manager(0xa34024, 0xa33f90),
        (2, true) if t == 7 => s.to_you(0xa33eb0, 0xa33e34),
        (2, true) if t == 6 => {
            if !s.named {
                reaction!(0xa33c64, 0x64, a.subj);
            } else if s.reputation_flag != 0 {
                reaction!(0xa33d5c, 0x64, a.chair, a.subj);
            } else {
                reaction!(0xa33cd4, 0x64, a.chair, a.subj);
            }
        }
        (2, true) if !act => s.to_you(0xa33b68, 0xa33ad0),
        (2, true) => s.to_you(0xa33a30, 0xa33400),
        (2, false) if !act => s.of_manager(0xa33938, 0xa33860),
        (2, false) => match (s.named, t == 3) {
            (true, true) => reaction!(0xa3371c, a.cg, a.cg, 0x64, a.cg, a.cg, a.cs, a.chair, a.mgr, a.subj, a.cs),
            (true, false) => reaction!(0xa33634, a.cg, a.cg, 0x64, 0x64, a.cs, a.chair, a.mgr, a.subj),
            (false, true) => reaction!(0xa33560, a.cg, a.cg, 0x64, a.cs, a.mgr, a.subj),
            (false, false) => s.club_manager_subject(0xa33490),
        },
        (_, true) => s.subject_line(if act { 0xa33400 } else { 0xa33ad0 }),
        (_, false) => s.club_manager_subject(if act { 0xa33248 } else { 0xa33318 }),
    }
}

/// The board distressed (degree 5): extremely disappointed by your defence of the subject, upset by your lack of
/// support (rest for topic 7, special talent for topic 6) or angry at your criticism; otherwise angered by your lack
/// of optimism, concerned by false hopes (the degree-9 text when on screen) or by your lack of comment.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73aaf8..0x73b1de).
pub(crate) unsafe fn reaction_board_distressed(s: &ReactionText) {
    covered!("sx01b_1 reaction board distressed");
    let a = s.args();
    let t = s.topic;
    let act = actions_topic(t);
    if !s.about_subject() {
        match (s.variant, s.on_screen) {
            (2, true) => s.to_you_plain(0xa31b04, 0xa31aa4),
            (2, false) => s.of_manager_plain(0xa319e4, 0xa31940),
            (1, true) => s.to_you_plain(0xa32e8c, 0xa32d94),
            (1, false) => s.of_manager_plain(0xa31844, 0xa31764),
            (_, true) => s.to_you_plain(0xa3168c, 0xa315bc),
            (_, false) => s.of_manager_plain(0xa31504, 0xa3145c),
        }
        return;
    }
    match (s.variant, s.on_screen) {
        (1, true) if !act => s.to_you(0xa329f4, 0xa32974),
        (1, true) => s.to_you(0xa328e0, 0xa32864),
        (1, false) if !act => s.of_manager(0xa32784, 0xa326bc),
        (1, false) => s.of_manager(0xa325e0, 0xa3251c),
        (2, true) if t == 7 => s.to_you(0xa33eb0, 0xa33e34),
        (2, true) if t == 6 => {
            if !s.named {
                reaction!(0xa323d0, 0x64, a.subj);
            } else if s.reputation_flag != 0 {
                reaction!(0xa32440, 0x64, a.chair, a.subj);
            } else {
                reaction!(0xa33cd4, 0x64, a.chair, a.subj);
            }
        }
        (2, true) if !act => s.to_you(0xa3231c, 0xa31da8),
        (2, true) => s.to_you(0xa32280, 0xa321f0),
        (2, false) if !act => s.of_manager(0xa320f4, 0xa32010),
        (2, false) => s.of_manager(0xa31f20, 0xa31e44),
        (_, true) => s.subject_line(if act { 0xa321f0 } else { 0xa31da8 }),
        (_, false) => s.club_manager_subject(if act { 0xa31bec } else { 0xa31cc0 }),
    }
}

/// The board disappointed (degree 4): somewhat disappointed by your defence of the subject, upset by your refusal to
/// back him, surprised at your lack of support; otherwise surprised at your lack of optimism, a little concerned by
/// false hopes, a little surprised at your lack of comment.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73b1de..0x73b845).
pub(crate) unsafe fn reaction_board_disappointed(s: &ReactionText) {
    covered!("sx01b_1 reaction board disappointed");
    let a = s.args();
    let act = actions_topic(s.topic);
    if !s.about_subject() {
        match (s.variant, s.on_screen) {
            (2, true) => s.to_you_plain(0xa30500, 0xa30438),
            (2, false) if s.named => reaction!(0xa302f4, a.cg, a.cg, 0x64, a.cs, a.chair, a.mgr, a.chair_s),
            (2, false) => s.club_manager(0xa30250),
            (1, true) => s.to_you_plain(0xa3013c, 0xa30048),
            (1, false) => s.of_manager_plain(0xa2ff4c, 0xa2fe64),
            (_, true) => reaction!(0xa2fdfc),
            (_, false) => s.club_manager(0xa2fd4c),
        }
        return;
    }
    match (s.variant, s.on_screen) {
        (1, true) if !act => s.to_you(0xa313c8, 0xa31348),
        (1, true) => s.to_you(0xa312b8, 0xa3123c),
        (1, false) if !act => s.of_manager(0xa3115c, 0xa31094),
        (1, false) => s.of_manager(0xa30fbc, 0xa30ef8),
        (2, true) if !act => s.to_you(0xa30e58, 0xa30dd0),
        (2, true) => s.to_you(0xa30d3c, 0xa30cb8),
        (2, false) if !act => s.of_manager(0xa30bc8, 0xa30af4),
        (2, false) => s.of_manager(0xa30a14, 0xa30948),
        (_, true) if !act => s.to_you(0xa308a4, 0xa30814),
        (_, true) => s.subject_line(0xa3078c),
        (_, false) => s.club_manager_subject(if act { 0xa305d8 } else { 0xa306b0 }),
    }
}

/// The board delighted (degree 2): by your defence of the subject, in agreement with your criticism, happy at your
/// lack of support (the club's boss criticising him, with the chairman's name, when not on screen); otherwise
/// approving your caution (a title or promotion bid for topics 63 and 96), delighted with your optimism or your
/// unwillingness to comment.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73b845..0x73bf4b).
pub(crate) unsafe fn reaction_board_delighted(s: &ReactionText) {
    covered!("sx01b_1 reaction board delighted");
    let a = s.args();
    let bid = matches!(s.topic, 63 | 96);
    let act = actions_topic(s.topic);
    if !s.about_subject() {
        match (s.variant, s.on_screen) {
            (2, true) => s.to_you_plain(if bid { 0xa2ed90 } else { 0xa2ee6c }, 0xa2ed38),
            (2, false) if s.named => reaction!(if bid { 0xa2ead0 } else { 0xa2ec04 }, a.cg, a.cg, 0x64, a.cs, a.chair, a.mgr, a.chair_s),
            (2, false) => s.club_manager(0xa2ea30),
            (1, true) => s.to_you_plain(0xa2e9c4, 0xa2e96c),
            (1, false) if s.named && bid => reaction!(0xa2e710, a.cg, a.cg, 0x64, a.cs, a.chair, a.mgr, a.chair_s),
            (1, false) if s.named => reaction!(0xa2e834, a.cg, a.cg, 0x64, 0x64, a.cs, a.chair, a.mgr, a.chair_s, a.mgr_s),
            (1, false) => s.club_manager(0xa2e67c),
            (_, true) => reaction!(0xa2e614),
            (_, false) => s.club_manager(0xa2e564),
        }
        return;
    }
    match (s.variant, s.on_screen) {
        (1, true) if !act => s.to_you(0xa2fcc4, 0xa2fc50),
        (1, true) => s.to_you(0xa2fbcc, 0xa2fb5c),
        (1, false) if !act => s.of_manager(0xa2fa84, 0xa2f9c8),
        (1, false) => s.of_manager(0xa2f8f8, 0xa2f840),
        (2, true) if !act => s.to_you(0xa2f778, 0xa2f6d4),
        (2, true) => s.to_you(0xa2f5e4, 0xa2f50c),
        (2, false) if !act => s.of_manager(0xa2f424, 0xa2f350),
        (2, false) => s.club_manager_subject(0xa2f298),
        (_, true) => s.subject_line(if act { 0xa2f184 } else { 0xa2f20c }),
        (_, false) if !act => s.club_manager_subject(0xa2f0ac),
        (_, false) if s.named => reaction!(0xa2ef44, a.cg, a.cg, 0x64, 0x64, a.cs, a.mgr, a.subj, a.chair, a.chair_s),
        (_, false) => s.club_manager_subject(0xa2d8f8),
    }
}

/// The board pleased (degree 3 and any other): by your defence of the subject (the board's "we" by the draw's
/// parity; the chairman's personal backing above 7,500 confidence when not on screen), agreeing with your criticism,
/// unperturbed by your lack of support; otherwise glad you are not over-confident, pleased at your confidence,
/// reassured by your unwillingness to comment.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73bf4b..0x73c646).
pub(crate) unsafe fn reaction_board_pleased(s: &ReactionText) {
    covered!("sx01b_1 reaction board pleased");
    let a = s.args();
    let bid = matches!(s.topic, 63 | 96);
    let act = actions_topic(s.topic);
    if !s.about_subject() {
        match (s.variant, s.on_screen) {
            (2, true) if bid => s.to_you_plain(0xa2d744, 0xa2d6c8),
            (2, true) => s.to_you_plain(0xa2d860, 0xa2d7e4),
            (2, false) => s.of_manager_plain(0xa2d614, 0xa2d578),
            (1, true) if bid => s.to_you_plain(0xa2d40c, 0xa2d3ac),
            (1, true) => s.to_you_plain(0xa2d4f8, 0xa2d498),
            (1, false) => s.club_manager(0xa2d30c),
            (_, true) => reaction!(0xa2d298),
            (_, false) => s.of_manager_plain(0xa2d1c0, 0xa2d104),
        }
        return;
    }
    match (s.variant, s.on_screen) {
        (1, true) if act => s.subject_line(0xa2e290),
        (1, true) if s.named => reaction!(0xa2e464, 0x64, a.chair, a.subj),
        (1, true) => s.subject_line(if s.draw % 2 != 0 { 0xa2e3a0 } else { 0xa2e2fc }),
        (1, false) if act => s.club_manager_subject(0xa2dee4),
        (1, false) if !s.named => s.club_manager_subject(0xa2df9c),
        (1, false) if s.confidence > 7500 => reaction!(0xa2e12c, a.cg, a.cg, 0x64, 0x64, a.cs, a.chair, a.mgr, a.subj, a.chair_s),
        (1, false) => reaction!(0xa2e058, a.cg, a.cg, 0x64, 0x64, a.cs, a.chair, a.mgr, a.subj),
        (2, true) if !act => s.to_you(0xa2de28, 0xa2dd90),
        (2, true) => s.to_you(0xa2dc6c, 0xa2dbec),
        (2, false) if !act => s.club_manager_subject(0xa2f350),
        (2, false) => s.of_manager(0xa2db18, 0xa2f298),
        (_, true) => s.subject_line(if act { 0xa2d9c4 } else { 0xa2da84 }),
        (_, false) => s.club_manager_subject(if act { 0xa2d8f8 } else { 0xa2f0ac }),
    }
}

/// The supporters on the subject's future (topic 3): reassured he features in the manager's plans, pleased by the
/// announcement, or the supporters' club spokesman; when surprised, distressed or disappointed: unconvinced, shocked,
/// or the spokesman on the manager.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73c646..0x73c760).
pub(crate) unsafe fn reaction_fans_future(s: &ReactionText) {
    covered!("sx01b_1 reaction fans future");
    let a = s.args();
    match (matches!(s.degree, 9 | 5 | 4), s.variant) {
        (true, 1) => reaction!(0xa2cd4c, a.cg, a.cg, a.cs, a.subj),
        (true, 2) => reaction!(0xa2cc60, a.cg, a.cg, a.cs, a.subj),
        (true, _) => reaction!(0xa2cb24, a.cg, a.cg, a.cs, a.mgr),
        (false, 1) => reaction!(0xa2d058, a.cg, a.cg, a.cs, a.subj),
        (false, 2) => reaction!(0xa2cf60, a.cg, a.cg, a.cs, a.subj),
        (false, _) => reaction!(0xa2ce10, a.cg, a.cg, a.cs, a.mgr, a.subj),
    }
}

/// The supporters on the subject's outburst (topic 33): disgust, or (surprised, distressed, disappointed) disgust when
/// he is one of the club's disliked staff and disappointment otherwise.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73c760..0x73c814).
pub(crate) unsafe fn reaction_fans_outburst(s: &ReactionText) {
    covered!("sx01b_1 reaction fans outburst");
    if !matches!(s.degree, 9 | 5 | 4) {
        s.club_subject(0xa2ca2c);
    } else if !s.subject.is_null() && s.subject_in(club::DIS_STAFF1) {
        s.club_subject(0xa2c9a8);
    } else {
        s.club_subject(0xa2c91c);
    }
}

/// The supporters on the team's performances (topics 60, 61): appreciate the reassurances, or feel the manager is out
/// of touch; when surprised, distressed or disappointed: unconvinced, fed up with excuses, out of touch.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73df7e..0x73e048).
pub(crate) unsafe fn reaction_fans_performances(s: &ReactionText) {
    covered!("sx01b_1 reaction fans performances");
    let a = s.args();
    match (matches!(s.degree, 9 | 5 | 4), s.variant) {
        (true, 1) => reaction!(0xa28368, a.cg, a.cg, a.cs),
        (true, 2) => reaction!(0xa2828c, a.cg, a.cg, a.cs),
        (true, _) => reaction!(0xa281cc, a.cg, a.cg, a.cs),
        (false, 1) => s.club_manager(0xa28638),
        (false, 2) => s.club_manager(0xa28530),
        (false, _) => reaction!(0xa2844c, a.cg, a.cg, a.cs, a.mgr),
    }
}

/// The supporters on the media's praise of the subject (topics 0x28..0x3b with a subject). Pleased or delighted:
/// you acknowledged his contribution (by topic), your cautious reaction (by topic, a disliked player, his ambition,
/// loyalty and pressure), your non-reaction. Otherwise: your praise worries them (a disliked player by his work rate,
/// pressure, professionalism and aggression; a club reputation below 4,250 with a hard-working player), or your lack
/// of praise (a favourite with long service, a hard-working professional).
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73c848..0x73cd34).
pub(crate) unsafe fn reaction_fans_praise(s: &ReactionText) {
    covered!("sx01b_1 reaction fans praise");
    let a = s.args();
    let (t, p) = (s.topic, s.subject);
    if !matches!(s.degree, 9 | 5 | 4) {
        match s.variant {
            1 => match t {
                48 | 45 => s.club_subject_short(0xa2c294),
                46 => reaction!(0xa2c814, a.cg, a.cg, 0x64, a.cg, a.cg, a.cs, a.subj_s, a.cs),
                49 => reaction!(0xa2c720, a.cg, a.cg, 0x64, a.cg, a.cg, a.cs, a.subj_s, a.cs),
                50 => reaction!(0xa2c608, a.cg, a.cg, 0x64, a.cg, a.cg, a.cs, a.subj_s, a.cs),
                42 => s.club_subject_short(0xa2c518),
                41 | 44 => s.club_subject_short(0xa2c380),
                _ => s.club_subject_short(0xa2c47c),
            },
            2 => {
                let tpl = if t == 41 || t == 44 {
                    0xa2bd74
                } else if t == 42 {
                    0xa2be5c
                } else if s.subject_in(club::DIS_STAFF1) {
                    0xa2bf58
                } else if p.ambition() as i32 > 15 && (p.loyalty() as i32) < 6 {
                    0xa2c1a8
                } else if (p.pressure() as i32) < 6 {
                    0xa2c0c8
                } else {
                    0xa2c038
                };
                s.club_subject_short(tpl);
            }
            _ => s.club_subject_short(0xa2bce8),
        }
        return;
    }
    if s.variant == 1 {
        // (a player who retired and became a coach has no sheet: the original closes the game reading it, 0x73cbe0)
        let tpl = if s.subject_in(club::DIS_STAFF1) && !p.player().is_null() {
            let sheet = p.player();
            if (sheet.work_rate() as i32) < 6 {
                0xa2baec
            } else if ((p.pressure() as i32) < 10 || (p.professionalism() as i32) < 10) && sheet.aggression() as i32 > 15 {
                0xa2b9fc
            } else if p.professionalism() == 1 {
                0xa2b900
            } else {
                0xa2bbac
            }
        } else if (s.club.reputation() as i32) < 4250 && !p.player().is_null() && p.player().work_rate() as i32 > 15 {
            0xa2bc48
        } else {
            // the original also compares the sheet's work rate with 10 here and ignores the result
            0xa2bbac
        };
        reaction!(tpl, a.cg, a.cg, a.cs, a.subj_s);
    } else if s.subject_in(club::FAV_STAFF1) && s.days_flag != 0 {
        s.club_subject_short(0xa2b83c);
    } else if !p.player().is_null() && p.player().work_rate() as i32 > 15 && p.professionalism() as i32 > 10 {
        s.club_subject_short(0xa2b74c);
    } else {
        s.club_subject_short(0xa2b6a4);
    }
}

/// The supporters surprised (degree 9). About the subject: by the manager's backing (by the draw's parity; on
/// actions; a spokesman or spokeswoman by the club's id % 7), by his criticism, by his silence; topic 1 is the
/// representative echoing the disappointment at his not settling. Otherwise: his caution, his optimism, his silence.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73cd38..0x73d159).
pub(crate) unsafe fn reaction_fans_surprised(s: &ReactionText) {
    covered!("sx01b_1 reaction fans surprised");
    let a = s.args();
    let t = s.topic;
    let act = actions_topic(t);
    if !s.about_subject() {
        match s.variant {
            2 => s.club_manager(0xa2aecc),
            1 => reaction!(0xa2adb4, a.cg, a.cg, 0x64, a.cs, a.mgr, a.mgr_s),
            _ => s.club_manager(0xa2ad24),
        }
        return;
    }
    let echo = 0xa2b504;
    match s.variant {
        1 if s.draw % 2 != 0 => {
            if act {
                s.club_manager_subject(0xa2b450);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                s.club_manager_subject(0xa2b5f4);
            }
        }
        1 => {
            if act {
                s.club_manager_subject(0xa2b220);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                s.club_manager_subject(if read_i32(s.club.addr()) % 7 != 0 { 0xa2b39c } else { 0xa2b2e4 }); // the club's id
            }
        }
        2 => {
            if act {
                s.club_manager_subject(0xa2b000);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                reaction!(0xa2b0bc, a.cg, a.cg, 0x64, 0x64, a.cs, a.mgr, a.subj, a.mgr_s);
            }
        }
        _ => {
            if act {
                s.club_manager_subject(0xa29d24);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                s.club_manager_subject(0xa2af50);
            }
        }
    }
}

/// The supporters distressed (degree 5): extremely distressed by the manager's backing (spokesman or spokeswoman by
/// the club's id % 7), the spokesman criticising or slamming him; topic 1 is the representative echoing the
/// supporters. Otherwise: slammed lack of caution, mocked optimism, hit out at the silence.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73d159..0x73d4f8).
pub(crate) unsafe fn reaction_fans_distressed(s: &ReactionText) {
    covered!("sx01b_1 reaction fans distressed");
    let a = s.args();
    let t = s.topic;
    let act = actions_topic(t);
    if !s.about_subject() {
        match s.variant {
            2 => reaction!(0xa2a5bc, a.cg, a.cg, 0x64, a.cs, a.mgr, a.mgr_s),
            1 => reaction!(0xa2a4b8, a.cg, a.cg, 0x64, a.cs, a.mgr, a.mgr_s),
            _ => s.club_manager(0xa2a428),
        }
        return;
    }
    let echo = 0xa29e8c;
    match s.variant {
        1 if s.draw % 2 != 0 => {
            if act {
                s.club_manager_subject(0xa2abb0);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                s.club_manager_subject(0xa2ac68);
            }
        }
        1 => {
            if act {
                s.club_manager_subject(0xa2a980);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                s.club_manager_subject(if read_i32(s.club.addr()) % 7 != 0 { 0xa2aaf4 } else { 0xa2aa38 }); // the club's id
            }
        }
        2 => {
            if act {
                s.club_manager_subject(0xa2a6bc);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                reaction!(0xa2a820, a.cg, a.cg, 0x64, 0x64, a.cs, a.mgr, a.subj, a.mgr_s);
            }
        }
        _ => s.club_manager_subject(if act || t == 1 { 0xa2a6bc } else { 0xa2a770 }),
    }
}

/// The supporters disappointed (degree 4): somewhat disappointed or disillusioned by the manager's backing, the
/// spokesman (or spokeswoman, by the club's id % 7) criticising or questioning him; topic 1 is the representative
/// echoing the supporters. Otherwise: disappointment at the caution, expectations, concern (a title or promotion bid
/// for topics 63 and 96).
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73d4f8..0x73d912).
pub(crate) unsafe fn reaction_fans_disappointed(s: &ReactionText) {
    covered!("sx01b_1 reaction fans disappointed");
    let a = s.args();
    let t = s.topic;
    let act = actions_topic(t);
    if !s.about_subject() {
        match s.variant {
            2 => reaction!(0xa29c10, a.cg, a.cg, 0x64, a.cs, a.mgr, a.mgr_s),
            1 => s.club_manager(0xa29b40),
            _ => s.club_manager(if matches!(t, 96 | 63) { 0xa299f4 } else { 0xa29a9c }),
        }
        return;
    }
    let echo = 0xa29e8c;
    match s.variant {
        1 if s.draw % 2 != 0 => s.club_manager_subject(if act || t == 1 { 0xa2a2bc } else { 0xa2a36c }),
        1 => {
            if act {
                s.club_manager_subject(0xa2a08c);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                s.club_manager_subject(if read_i32(s.club.addr()) % 7 != 0 { 0xa2a200 } else { 0xa2a138 }); // the club's id
            }
        }
        2 => {
            if act {
                s.club_manager_subject(0xa29ddc);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                reaction!(0xa29f68, a.cg, a.cg, 0x64, 0x64, a.cs, a.mgr, a.subj, a.mgr_s);
            }
        }
        _ => {
            if act {
                s.club_manager_subject(0xa29d24);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                s.club_manager_subject(0xa2af50);
            }
        }
    }
}

/// The supporters delighted (degree 2): delighted by the manager's backing (a high-profile supporter for topic 82),
/// backing his criticism, pleased at his silence; topic 1 is the representative echoing the supporters. Otherwise:
/// the caution, the confidence (title or promotion bid for topics 63 and 96), delight.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73d912..0x73dc30).
pub(crate) unsafe fn reaction_fans_delighted(s: &ReactionText) {
    covered!("sx01b_1 reaction fans delighted");
    let t = s.topic;
    let act = actions_topic(t);
    if !s.about_subject() {
        match s.variant {
            2 => s.club_manager(0xa2922c),
            1 => s.club_manager(if matches!(t, 96 | 63) { 0xa29070 } else { 0xa29158 }),
            _ => s.club_manager(0xa28fd0),
        }
        return;
    }
    match s.variant {
        1 if t == 82 => s.club_manager_subject(0xa2987c),
        1 if act => s.club_manager_subject(0xa28d28),
        1 if t == s.variant => s.club_subject(0xa29748),
        1 => s.club_manager_subject(0xa29948),
        2 if act => s.club_manager_subject(0xa29490),
        2 if t == 1 => s.club_subject(0xa2954c),
        2 => s.club_manager_subject(0xa2967c),
        _ => s.club_manager_subject(if act || t == 1 { 0xa2930c } else { 0xa293cc }),
    }
}

/// The supporters pleased (degree 3 and any other): pleased at the manager's backing (a high-profile supporter on
/// actions), a telephone poll (65..84 percent, the confidence % 20 + 65) backing his criticism, pleased at his
/// silence; topic 1 is the representative. Otherwise: the caution, the confidence, reassured.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73dc30..0x73df7e).
pub(crate) unsafe fn reaction_fans_pleased(s: &ReactionText) {
    covered!("sx01b_1 reaction fans pleased");
    let a = s.args();
    let t = s.topic;
    let act = actions_topic(t);
    if !s.about_subject() {
        match s.variant {
            2 => s.club_manager(0xa2897c),
            1 => s.club_manager(if matches!(t, 96 | 63) { 0xa287b4 } else { 0xa28898 }),
            _ => s.club_manager(0xa28718),
        }
        return;
    }
    match s.variant {
        1 if act => s.club_manager_subject(if t == 82 { 0xa2987c } else { 0xa28d28 }),
        1 if t == s.variant => s.club_subject(0xa28dec),
        1 => s.club_manager_subject(0xa28f28),
        2 if act => {
            covered!("sx01b_1 reaction fans poll");
            reaction!(0xa28a48, a.cg, a.cg, 0x64, 0x64, s.confidence % 20 + 65, a.cs, a.mgr, a.subj);
        }
        2 if t == 1 => s.club_subject(0xa28b20),
        2 => s.club_manager_subject(0xa28c5c),
        _ if act => s.club_manager_subject(0xa2930c),
        _ if t == 1 => s.club_subject(0xa28b20),
        _ => s.club_manager_subject(0xa293cc),
    }
}

/// The template by the confidence % 3: 0, 1, or any other remainder (as the original's `sub`/`dec` chain).
pub(crate) fn by_confidence(c: i32, zero: usize, one: usize, other: usize) -> usize {
    match c {
        0 => zero,
        1 => one,
        _ => other,
    }
}

/// A club's long name and its gender byte (`club::NAME`, `.gender_name()`).
pub(crate) unsafe fn club_long_name(c: Club) -> (i32, usize) {
    (c.gender_name() as i32, c.addr() + club::NAME)
}

/// A club's short name and its gender byte (`club::SHORT_NAME`, `.short_gender_name()`).
pub(crate) unsafe fn club_short_name(c: Club) -> (i32, usize) {
    (c.short_gender_name() as i8 as i32, c.addr() + club::SHORT_NAME)
}

/// The penalty shoot-out sentence appended to a drawn match (`story_strcat` into the text): slot value 1 the club won
/// after a penalty shoot-out, 2 lost on penalties, 3 won after a shoot-out, 4 lost on a shoot-out (with the club's
/// short name); other values nothing.
pub(crate) unsafe fn append_shootout(t: &mut MediaText, result: u32, club: Club) {
    let tpl = match result {
        1 => 0xa21e0c,
        2 => 0xa21684,
        3 => 0xa21dc0,
        4 => 0xa21d74,
        _ => return,
    };
    covered!("sx01e_4 shoot-out sentence");
    let (g, short) = club_short_name(club);
    let mut line = [0u8; 0x200];
    story_lang!(line.as_mut_ptr(), tpl, g, g, short);
    story_strcat(t.buf(), line.as_ptr() as usize);
}

/// The media outlet of a story about `club` (its index, -1 none), written into `out` as the originals do before
/// choosing the text: with the club, the outlet type, the pundit, the club's nation and the human manager on screen at
/// home (his club job's nation, or his own nation without one, is the club's), the pundit's name
/// (`exe::punditlist_get_pundit_name`); otherwise by type the national or local newspaper, radio station, the
/// magazine, the sports paper or the website, plain at home or "{nationality} ..." abroad
/// (`exe::nation_get_nationality_adjective`). The gender byte: the pundit's, or 1 for the magazine in language 8.
pub(crate) unsafe fn media_story_outlet(club: Club, club_index: i32, outlet: i32, pundit: i32, out: &mut [u8; 0x78]) -> u8 {
    let human = Staff(read_usize(G_SCREEN_RECORDS_MANAGER.wrapping_add((read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300))));
    let nation = club.nation().addr();
    let home = !human.is_null() && if !human.club_job().is_null() { human.club_job().nation().addr() == nation } else { nation == human.nation().addr() };
    if club_index != -1 && outlet != -1 && pundit != -1 && nation != 0 && home {
        let mut gender = 0u8;
        exe::punditlist_get_pundit_name(read_usize(G_PUNDIT_LIST), outlet as u32, pundit as u32, out.as_mut_ptr() as usize, &mut gender);
        return gender;
    }
    let (plain, form, abroad) = match outlet.wrapping_sub(1) {
        0 => (0xa242cc, 0x16, 0xa24294), // national newspaper
        1 => (0xa24284, 0x17, 0xa24250), // local newspaper
        2 => (0xa24238, 0x18, 0xa24208), // national radio station
        3 => (0xa241f4, 0x18, 0xa241bc), // local radio station
        4 => (0xa241b0, 0x19, 0xa24184), // magazine
        5 => (0xa24174, 0x1a, 0xa24144), // sports paper
        _ => (0xa2413c, 0x1a, 0xa24110), // website
    };
    if home {
        story_lang!(out.as_mut_ptr(), plain);
    } else {
        let mut adjective = [0u8; 0x78];
        exe::nation_get_nationality_adjective(nation, adjective.as_mut_ptr() as usize, 0x78, form);
        story_lang!(out.as_mut_ptr(), abroad, 0x64, adjective.as_ptr());
    }
    if outlet.wrapping_sub(1) == 4 { (exe::langlib_get_language() == 8) as u8 } else { 0 }
}

/// The story paragraph of news item 0xbe6 (a sending off), into `story`: slot 8 picks the form (set: "{player}" with
/// the clubs, the score, the opponent and his red cards in slot 11; clear: with the ordinal of slot 11
/// (`exe::utils_format_ordinal`), the other club's manager and his own), the result picks the text (0 draw, 1 win,
/// other defeat). The result and the score come from the match record: when the player's club is the record's first
/// club, a win is 1 and "g1-g2", a draw 0, a defeat 0xff and "g2-g1"; when it is the second club, its win is 1 with
/// "g1-g2", a draw 0 and its defeat also 0 with "g2-g1" (a defect of the original: a defeat away reads as a draw).
pub(crate) unsafe fn sent_off_story(news: usize, story: &mut [u8; 0x1400], names: &SentOffNames, own: Club, other: Club, m: &NewsMatch) {
    let red_cards = exe::newsitem_get_slot(news, 11) as i32;
    let mut ordinal = [0u8; 0x80];
    praise_strcpy(ordinal.as_mut_ptr() as usize, exe::utils_format_ordinal(red_cards, -1));
    let (g1, g2) = m.goals();
    let first = m.dword(0x11) == read_i32(own.addr());
    let (result, high, low): (u8, i8, i8) = if first {
        if g1 > g2 { (1, g1, g2) } else if g1 == g2 { (0, g1, g2) } else { (0xff, g2, g1) }
    } else if g1 > g2 {
        (0, g2, g1)
    } else if g1 == g2 {
        (0, g1, g2)
    } else {
        (1, g1, g2)
    };
    let mut score = [0u8; 0x20];
    story_lang!(score.as_mut_ptr(), 0x9c116c, high as i32, low as i32); // "<%d - goals 1>-<%d - goals 2>"
    let (og, own_long) = club_long_name(own);
    let (tg, other_long) = club_long_name(other);
    let (sc, full) = (score.as_ptr() as usize, names.player.ptr());
    let s = story.as_mut_ptr();
    if exe::newsitem_get_slot(news, 8) != 0 {
        let tpl = match result { 0 => 0xa576a0, 1 => 0xa57504, _ => 0xa5736c };
        story_lang!(s, tpl, 0x64, og, og, tg, tg, full, own_long, sc, other_long, names.player_short.ptr(), red_cards);
    } else {
        let tpl = match result { 0 => 0xa5719c, 1 => 0xa56fcc, _ => 0xa56dfc };
        story_lang!(s, tpl, og, og, tg, tg, full, ordinal.as_ptr(), own_long, sc, other_long, names.other_manager.ptr(), names.manager.ptr());
    }
}

/// The reply paragraph of news item 0xbe6 (slot 20, the response), into `reply`. When the player himself is the human
/// manager on screen (the original compares the player, not his manager: a defect, the second person is never used
/// otherwise): 1 and 2 two answers in the second person, 3 "You have chosen to ignore this story"; otherwise the
/// manager's comment for 1 and 2, or 3 his club's short name and the manager. Another response leaves the reply
/// unwritten (`MEDIA_TEXT_UNSET`). False without a response (slot 20 = 0).
pub(crate) unsafe fn sent_off_reply(news: usize, reply: &mut [u8; 0x1400], names: &SentOffNames, own: Club) -> bool {
    let response = exe::newsitem_get_slot(news, 20) as i32;
    if response == 0 {
        return false;
    }
    let human = read_usize(G_SCREEN_RECORDS_MANAGER.wrapping_add((read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300)));
    let r = reply.as_mut_ptr();
    let (full, manager) = (names.player.ptr(), names.manager.ptr());
    if staff_at(names.player.id as i32 as isize).addr() == human {
        covered!("sx01e_4 sending off text your reply");
        match response {
            1 => story_lang!(r, 0xa56cf8, 0x64, full),
            2 => story_lang!(r, 0xa56d68, 0x64, full),
            3 => story_lang!(r, 0xa56dd4), // "You have chosen to ignore this story"
            _ => MEDIA_TEXT_UNSET.store(true, Relaxed),
        }
    } else {
        match response {
            1 => story_lang!(r, 0xa56b14, 0x64, 0x64, manager, full),
            2 => story_lang!(r, 0xa56bb8, 0x64, 0x64, manager, full),
            3 => {
                let (g, short) = (own.gender_name() as i32, own.addr() + club::SHORT_NAME);
                story_lang!(r, 0xa56c58, g, g, short, manager);
            }
            _ => MEDIA_TEXT_UNSET.store(true, Relaxed),
        }
    }
    true
}

/// The name of a club's stadium record (`club::STADIUM`: +4 the name, +0x37 its gender byte).
pub(crate) unsafe fn club_stadium_name(c: Club) -> (i32, usize) {
    let stadium = c.stadium().addr();
    (read_i8(stadium + stadium::GENDER_NAME) as i32, stadium + 4)
}

/// The board's second paragraph: the template and its arguments (0 none, 1 the manager's short name, 2 the club's
/// short name with its gender and the manager's short name); `None`: no second paragraph. With the mark: a first
/// season (under 365 days), a remarkable feat (now − 1500 below 500 × the standing), a rise (now below 7250, before
/// above 7250) or more of the same (now above 7250, before below 6750). Without it: the board's private praise (before
/// below 4750), a first season, a remarkable feat, a rise (now below 5250 or 7250, before above 7250), more of the
/// same (standing above 10, now above 7250, before below 6750) or "they expect" (now below 7250, before below 6750).
pub(crate) unsafe fn trophy_board_second(s: &TrophyText) -> Option<(usize, u8)> {
    let feat = s.now - 1500 < s.standing() * 500;
    let more_of_the_same = (0xa59a08, 0); // "They expect him to continue this success next season."
    if s.mark != 0 {
        if s.days < 365 {
            Some((0xa59b78, 1))
        } else if feat {
            Some((0xa59abc, 2))
        } else if s.now < 0x1c52 && s.before > 0x1c52 {
            Some((0xa59a40, 1))
        } else if s.now > 0x1c52 && s.before < 0x1a5e {
            Some(more_of_the_same)
        } else {
            None
        }
    } else if s.before < 0x128e {
        Some((0xa59874, 0))
    } else if s.days < 365 {
        Some((0xa59b78, 1))
    } else if feat {
        Some((0xa597bc, 2))
    } else if s.now < 0x1482 && s.before > 0x1c52 {
        Some((0xa59748, 1))
    } else if s.now < 0x1c52 && s.before > 0x1c52 {
        Some((0xa59a40, 1))
    } else if s.standing() > 10 && s.now > 0x1c52 && s.before < 0x1a5e {
        Some(more_of_the_same)
    } else if s.now < 0x1c52 && s.before < 0x1a5e {
        Some((0xa596c4, 1))
    } else {
        None
    }
}

/// The links of the trophy body: the club's short and long names, the manager's two names when they match and the
/// competition's long name (0x7d0).
pub(crate) unsafe fn trophy_body_links(s: &TrophyText, t: &MediaText, long: usize) {
    t.link_club_short(s.club);
    t.link(long, 0x7d5, s.club.addr());
    if s.manager.matches() {
        s.manager.link(t);
        s.manager_short.link(t);
    }
    t.link(s.comp + competition::NAME, 0x7d0, s.comp);
    // and the short name too (0x75ce7d, then 0x75cf7b; batch 356's real game)
    t.link(s.comp + competition::SHORT_NAME, 0x7d0, s.comp);
}

/// The story paragraph of case 0 into `para` (slot 9 bit 1, bit 4, else the variant of slot 10): the goalkeeper's
/// jersey competition (0xa58308), unease at the competitive atmosphere at the stadium (0xa581b0, the club's stadium
/// `club::STADIUM`), or restless as a squad player (variant 0 0xa57c24, 1 0xa57dd4, other 0xa57f98, with the position).
pub(crate) unsafe fn wants_first_team_story(w: &WantsFirstTeam, para: usize) {
    let c = w.club;
    let (cs, short) = club_short_name(c);
    let stadium = c.stadium();
    let (sg, ground) = (stadium.gender_name() as i8 as i32, stadium.addr() + stadium::NAME);
    let og = w.outlet_gender as i8 as i32;
    let pg = w.position_gender as i8 as i32;
    let (outlet, p, pos, ms) = (w.outlet.as_ptr(), w.player.ptr(), w.position.as_ptr(), w.manager.ptr());
    let flags = w.s[9] as u8;
    if flags & 1 != 0 {
        story_lang!(para, 0xa58308, og, og, cs, cs, outlet, p, short); // "... the first team goalkeeper's jersey ..."
    } else if flags & 4 != 0 {
        story_lang!(para, 0xa581b0, cs, cs, sg, sg, og, og, short, p, ground, outlet); // "... unease at the furiously competitive atmosphere ..."
    } else {
        match w.s[10] {
            0 => story_lang!(para, 0xa57c24, 0x64, sg, sg, cs, cs, og, og, p, ground, short, outlet, ms),
            1 => story_lang!(para, 0xa57dd4, og, og, cs, cs, pg, pg, sg, sg, outlet, short, pos, p, ground, ms),
            _ => story_lang!(para, 0xa57f98, og, og, cs, cs, pg, pg, sg, sg, cs, cs, outlet, short, pos, p, ground, short, ms, p),
        }
    }
}

/// Your reply (slot 18, 1..3) into `reply`, false when none was written: when the player is the human manager on
/// screen (the original compares the player, not the manager), "You have indicated that ..." (1 part of your plans
/// 0xa57adc, 2 surplus 0xa57bc8 or learn to handle the pressure 0xa57b3c by slot 21, 3 you ignored the story
/// 0xa56dd4); otherwise the manager's (1 0xa57928, 2 0xa57a60 or 0xa579b0, 3 the press officer 0xa56c58).
pub(crate) unsafe fn wants_first_team_reply(w: &WantsFirstTeam, reply: usize) -> bool {
    let human = read_usize(G_SCREEN_RECORDS_MANAGER + (read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300));
    let (p, ms) = (w.player.ptr(), w.manager.ptr());
    let surplus = w.s[21] != 0;
    if staff_at(w.s[0] as isize).addr() == human {
        match w.s[18] {
            1 => story_lang!(reply, 0xa57adc, 0x64, p),
            2 => story_lang!(reply, if surplus { 0xa57bc8 } else { 0xa57b3c }, p),
            3 => story_lang!(reply, 0xa56dd4), // "You have chosen to ignore this story"
            _ => return false,
        }
    } else {
        match w.s[18] {
            1 => story_lang!(reply, 0xa57928, 0x64, 0x64, ms, p),
            2 => story_lang!(reply, if surplus { 0xa57a60 } else { 0xa579b0 }, 0x64, 0x64, ms, p),
            3 => {
                let g = w.club.gender_name() as i8 as i32;
                story_lang!(reply, 0xa56c58, g, g, w.club.addr() + club::SHORT_NAME, ms); // the press officer
            }
            _ => return false,
        }
    }
    true
}

/// The assistant manager's report on the player (slot 8 with an assistant id): as captain (strip him of the
/// captaincy) or not, his own words (slot 7: "Your assistant manager blames ...") or "Your assistant <name> believes
/// ...", with a match by the club's result (draw, win, defeat: the score and the opponent's long name), without one
/// "in the last match".
pub(crate) unsafe fn outburst_assistant_report(o: &Outburst, para: usize, p: usize, assistant: usize, score: usize) {
    let (g1, g2) = o.m.goals();
    let result = if g1 == g2 { 0 } else if g1 > g2 { 1 } else { 2 };
    let opponent = club_at(read_i32(o.m.at(0x15)) as isize);
    let (og, opp) = club_long_name(opponent);
    // [blames: draw, win, defeat, last match], [believes: draw, win, defeat, last match]
    let forms: [[usize; 4]; 2] = if o.captain != 0 {
        [[0xa27004, 0xa26f18, 0xa26e2c, 0xa26d84], [0xa26c6c, 0xa26b54, 0xa26a38, 0xa26954]]
    } else {
        [[0xa268a8, 0xa267fc, 0xa2674c, 0xa266d8], [0xa265fc, 0xa26520, 0xa26444, 0xa263a0]]
    };
    if o.media != 0 {
        if o.has_match {
            story_lang!(para, forms[0][result], 0x64, og, og, p, score, opp);
        } else {
            story_lang!(para, forms[0][3], 0x64, p);
        }
    } else if o.has_match {
        story_lang!(para, forms[1][result], og, og, assistant, p, score, opp);
    } else {
        story_lang!(para, forms[1][3], assistant, p);
    }
}

/// The topics about the subject's recent actions rather than his performances.
pub(crate) fn actions_topic(t: i32) -> bool {
    matches!(t, 30 | 31 | 32 | 3 | 8 | 10 | 11 | 82 | 35 | 34)
}

/// What `write_board_fans_reaction_news_text` reads from the news item and prepares before writing (the original's
/// frame). The news is posted by `adjust_board_confidence` (board) and `adjust_supporter_confidence` (supporters).
pub(crate) struct ReactionText {
    pub(crate) board: bool,
    pub(crate) topic: i32,
    pub(crate) variant: i32,
    pub(crate) draw: i32,
    pub(crate) club: Club,
    pub(crate) degree: i32,
    pub(crate) manager: Staff,
    pub(crate) manager_ids: [u32; 3],
    pub(crate) subject: Staff,
    pub(crate) subject_ids: [u32; 3],
    pub(crate) chairman: Staff,
    pub(crate) chairman_ids: [u32; 3],
    pub(crate) confidence: i32,
    pub(crate) expectations: u32,
    pub(crate) status_flag: u32,
    pub(crate) form_flag: u32,
    pub(crate) loyalty_flag: u32,
    pub(crate) professionalism_flag: u32,
    pub(crate) days_flag: u32,
    pub(crate) reputation_flag: u32,
    pub(crate) on_screen: bool,
    pub(crate) named: bool,
    pub(crate) subject_name: [u8; 0x78],
    pub(crate) subject_short: [u8; 0x78],
    pub(crate) chairman_name: [u8; 0x78],
    pub(crate) chairman_short: [u8; 0x78],
    pub(crate) manager_name: [u8; 0x78],
    pub(crate) manager_short: [u8; 0x78],
}

impl ReactionText {
    pub(crate) fn args(&self) -> ReactionArgs {
        let p = |b: &[u8; 0x78]| b.as_ptr() as usize;
        ReactionArgs {
            cg: unsafe { self.club.short_gender_name() as i8 as i32 },
            cs: self.club.addr() + club::SHORT_NAME,
            chair: p(&self.chairman_name),
            chair_s: p(&self.chairman_short),
            subj: p(&self.subject_name),
            subj_s: p(&self.subject_short),
            mgr: p(&self.manager_name),
            mgr_s: p(&self.manager_short),
        }
    }
    /// The reaction is about the subject (there is one and the topic is not a team story).
    pub(crate) fn about_subject(&self) -> bool {
        !self.subject.is_null() && !team_story_kind(self.topic)
    }
    /// The subject is one of the club's three favoured (`club::FAV_STAFF1`) or disliked (`club::DIS_STAFF1`) staff.
    pub(crate) unsafe fn subject_in(&self, first: usize) -> bool {
        (0..3).any(|k| read_usize(self.club.addr() + first + 4 * k) == self.subject.addr())
    }
    /// The chairman's name to you, or the board: `named` (0x64, chairman, subject) or `board` (0x64, subject).
    pub(crate) unsafe fn to_you(&self, named: usize, board: usize) {
        let a = self.args();
        if self.named {
            reaction!(named, 0x64, a.chair, a.subj);
        } else {
            reaction!(board, 0x64, a.subj);
        }
    }
    /// As `to_you` without the subject: `named` (chairman) or `board` ().
    pub(crate) unsafe fn to_you_plain(&self, named: usize, board: usize) {
        let a = self.args();
        if self.named {
            reaction!(named, a.chair);
        } else {
            reaction!(board);
        }
    }
    /// The club's chairman or board on the manager and the subject (another club's manager on the screen).
    pub(crate) unsafe fn of_manager(&self, named: usize, board: usize) {
        let a = self.args();
        if self.named {
            reaction!(named, a.cg, a.cg, 0x64, 0x64, a.cs, a.chair, a.mgr, a.subj);
        } else {
            self.club_manager_subject(board);
        }
    }
    /// As `of_manager` without the subject.
    pub(crate) unsafe fn of_manager_plain(&self, named: usize, board: usize) {
        let a = self.args();
        if self.named {
            reaction!(named, a.cg, a.cg, 0x64, a.cs, a.chair, a.mgr);
        } else {
            self.club_manager(board);
        }
    }
    /// A line with (0x64, subject).
    pub(crate) unsafe fn subject_line(&self, tpl: usize) {
        let a = self.args();
        reaction!(tpl, 0x64, a.subj);
    }
    /// A line with (club gender ×2, 0x64 ×2, club, manager, subject).
    pub(crate) unsafe fn club_manager_subject(&self, tpl: usize) {
        let a = self.args();
        reaction!(tpl, a.cg, a.cg, 0x64, 0x64, a.cs, a.mgr, a.subj);
    }
    /// A line with (club gender ×2, 0x64, club, manager).
    pub(crate) unsafe fn club_manager(&self, tpl: usize) {
        let a = self.args();
        reaction!(tpl, a.cg, a.cg, 0x64, a.cs, a.mgr);
    }
    /// A line with (club gender ×2, 0x64, club, subject): the supporters' club representative.
    pub(crate) unsafe fn club_subject(&self, tpl: usize) {
        let a = self.args();
        reaction!(tpl, a.cg, a.cg, 0x64, a.cs, a.subj);
    }
    /// A line with (club gender ×2, 0x64, club, subject's short name).
    pub(crate) unsafe fn club_subject_short(&self, tpl: usize) {
        let a = self.args();
        reaction!(tpl, a.cg, a.cg, 0x64, a.cs, a.subj_s);
    }
}

/// The match of a media story, as `exe::read_match_record_from_news` reads it from the news slots (0x1f bytes, after
/// `exe::date_date_54a110`): +0 and +2 the date, +8 the competition index, +0x11 the first club's id, +0x15 the other
/// club's id, +0x19 and +0x1a the goals, +0x1b the match statistics index.
pub(crate) struct NewsMatch {
    pub(crate) record: [u8; 0x20],
}

impl NewsMatch {
    /// Reads the record from slot `k` on; `k` is left on the slot after it.
    pub(crate) unsafe fn read(news: usize, k: &mut u8) -> Self {
        let mut m = NewsMatch { record: [0; 0x20] };
        exe::date_date_54a110(m.record.as_mut_ptr() as usize);
        exe::read_match_record_from_news(news, k, m.record.as_mut_ptr());
        m
    }
    pub(crate) fn dword(&self, at: usize) -> i32 {
        i32::from_le_bytes([self.record[at], self.record[at + 1], self.record[at + 2], self.record[at + 3]])
    }
    pub(crate) fn goals(&self) -> (i8, i8) {
        (self.record[0x19] as i8, self.record[0x1a] as i8)
    }
    pub(crate) unsafe fn competition(&self) -> usize {
        read_usize(G_CLUB_COMP_TABLE).wrapping_add((self.dword(8) as usize).wrapping_mul(0x6b)) // the 0x6b-byte competition records
    }
    pub(crate) unsafe fn other_club(&self) -> Club {
        club_at(self.dword(0x15) as isize)
    }
    /// Links the score text to the match (0x7d3, the statistics index) when `Match_Stats::fixture_entry_matches` finds
    /// it.
    pub(crate) unsafe fn link_score(&self, t: &MediaText, score: usize) {
        if exe::match_stats_fixture_entry_matches(read_usize(G_MATCH_STATS), self.dword(0x1b), self.dword(0x11), self.dword(0x15), self.dword(0), self.dword(2)) != 0 {
            t.link(score, 0x7d3, self.dword(0x1b) as u32 as usize);
        }
    }
}

/// The people and clubs of news item 0xbe4 (a player unhappy at a team mate's sale): slots 0..3 the manager, 4..7 the
/// player, 8..11 the sold player (all full and short names, 0x190), 12 the selling club, 13 the buying club, 14 the
/// case, 15 the outlet type, 16 the pundit, 17 the form (2 the story, otherwise the tea lady).
pub(crate) struct SaleUnrest {
    pub(crate) manager: NewsName,
    pub(crate) manager_short: NewsName,
    pub(crate) player: NewsName,
    pub(crate) player_short: NewsName,
    pub(crate) sold: NewsName,
    pub(crate) sold_short: NewsName,
    pub(crate) seller: Club,
    pub(crate) buyer: Club,
    pub(crate) case: i32,
    pub(crate) story: bool,
}

/// The names of news item 0xbe6 (0x190 each): slots 0..3 the player (full and short), 4..7 the other player (full),
/// 12..15 the player's club manager (short), 16..19 the other club's manager (short).
pub(crate) struct SentOffNames {
    pub(crate) player: NewsName,
    pub(crate) player_short: NewsName,
    pub(crate) other_player: NewsName,
    pub(crate) manager: NewsName,
    pub(crate) other_manager: NewsName,
}

/// What news item 0xbe5 (a new signing welcomed) holds: slots 0..3 the player (full and short, 0x190), 4 the club, 5
/// the form, 6 the outlet type, 7 the pundit, 8 his position, 9 who welcomes him (1 the fans, 2 a squad spokesman,
/// other the tea lady); with 2, slots 11..14 the spokesman (full name), otherwise the name "Jake Vaughan"; then, from
/// slot 11 or 15, the mark of a named person, the person and his names (short).
pub(crate) struct SigningText {
    pub(crate) player: NewsName,
    pub(crate) player_short: NewsName,
    pub(crate) club: Club,
    pub(crate) form: u32,
    pub(crate) who: i32,
    pub(crate) spokesman_id: i32,
    pub(crate) spokesman: NewsName,
    pub(crate) named: u32,
    pub(crate) person: NewsName,
    pub(crate) position: [u8; 0xc8],
    pub(crate) position_gender: i32,
    pub(crate) outlet: [u8; 0x78],
    pub(crate) outlet_gender: i32,
}

/// What news item (2, 0x2e) (a trophy won) holds: slots 0..3 the manager (full and short, 0x190), 4 the club, 5 the
/// competition index (records of 0x6b bytes in `G_CLUB_COMP_TABLE`; its word +0x69 [inference: its standing]), 7
/// and 8 the outlet type and pundit, 9 who praises (1 the fans, 3 the board, other the tea lady), 10 and 13 two ratings
/// [inference: his reputation before and now], 11 a mark, 12 his days at the club.
pub(crate) struct TrophyText {
    pub(crate) manager: NewsName,
    pub(crate) manager_short: NewsName,
    pub(crate) club: Club,
    pub(crate) comp: usize,
    pub(crate) who: i32,
    pub(crate) before: i32,
    pub(crate) mark: u32,
    pub(crate) days: i32,
    pub(crate) now: i32,
}

impl TrophyText {
    pub(crate) unsafe fn standing(&self) -> i32 {
        read_i16(self.comp + competition::REPUTATION) as i32
    }
}

/// What the text writer of news item 0xbe8 (a player wants first team football) reads and prepares for both parts:
/// slots 0..3 the player (full and short names, 0x190), 4..7 the manager (short name), 8 the club, 9 the story flags,
/// 10 the variant, 11 the outlet type, 12 the pundit, 14 the player's position (`exe::write_position_name`, 200
/// bytes, its gender), 15 the case, 16 and 17 two ratings, 18 your reply, 19 the reassurance, 20 a promise made, 21
/// "surplus to requirements"; slot 13 is read and dropped. The outlet (`media_outlet_name`) uses the pundit when the
/// club, the outlet and the pundit are set, the club has a nation and the media is local.
pub(crate) struct WantsFirstTeam {
    pub(crate) player: NewsName,
    pub(crate) player_short: NewsName,
    pub(crate) manager: NewsName,
    pub(crate) club: Club,
    pub(crate) s: [i32; 22],
    pub(crate) position: [u8; 200],
    pub(crate) position_gender: u8,
    pub(crate) outlet: [u8; 0x1f4],
    pub(crate) outlet_gender: u8,
}

impl WantsFirstTeam {
    pub(crate) unsafe fn read(news: usize) -> Self {
        let s: [i32; 22] = core::array::from_fn(|k| exe::newsitem_get_slot(news, k as u32) as i32);
        let club = club_at(s[8] as isize);
        let player = NewsName::new(s[0] as u32, [s[1] as u32, s[2] as u32, s[3] as u32], 0x190, 1);
        let player_short = player.restyled(0x190, 5);
        let manager = NewsName::new(s[4] as u32, [s[5] as u32, s[6] as u32, s[7] as u32], 0x190, 5);
        let mut w = WantsFirstTeam { player, player_short, manager, club, s, position: [0; 200], position_gender: 0, outlet: [0; 0x1f4], outlet_gender: 0 };
        w.position_gender = exe::write_position_name(s[14] as u32, w.position.as_mut_ptr() as usize, 200, 1);
        let nation = club.nation().addr();
        let local = media_is_local(nation);
        let pundit = (s[8] != -1 && s[11] != -1 && s[12] != -1 && nation != 0 && local).then_some(s[12]);
        w.outlet_gender = media_outlet_name(s[11], pundit, nation, local, w.outlet.as_mut_ptr() as usize);
        w
    }
}

/// What the text writer of news item 0xbd9 (a player's outburst) reads and prepares: slots 0..3 the player, 4 the
/// club, 5 the captain, 6 the kind (0x52 the lack of service), 7 the media story, 8 the assistant manager's report, 10
/// your reply, 11..14 the assistant (id and names), 15 the match flag; with a match its record
/// (`read_match_record_from_news`, the slot index moving on) and one more slot; then the outlet type and the pundit
/// (slot 9 is skipped). The media nation is the club's, or, for the lack of service and a draw (`exe::utils_random(2)`)
/// when the player's nation has a reputation above 5000, the player's. The outlet uses the pundit when the club has a
/// nation, the outlet and the pundit are set and the media is local (for the media nation); the club's manager is
/// `club::MANAGER` (0 none).
pub(crate) struct Outburst {
    pub(crate) player: [u32; 4],
    pub(crate) club: Club,
    pub(crate) captain: u8,
    pub(crate) kind: i32,
    pub(crate) media: u32,
    pub(crate) assistant_report: u32,
    pub(crate) reply: u32,
    pub(crate) assistant: [i32; 4],
    pub(crate) has_match: bool,
    pub(crate) m: BanMatch,
    pub(crate) outlet: [u8; 0x1f4],
    pub(crate) outlet_gender: u8,
    pub(crate) manager: usize,
    pub(crate) human: usize,
}

impl Outburst {
    pub(crate) unsafe fn read(news: usize) -> Self {
        let slot = |k: u8| exe::newsitem_get_slot(news, k as u32);
        let player = [slot(0), slot(1), slot(2), slot(3)];
        let club_id = slot(4) as i32;
        let captain = slot(5) as u8;
        let kind = slot(6) as i32;
        let media = slot(7);
        let assistant_report = slot(8);
        let reply = slot(10);
        let assistant = [slot(11) as i32, slot(12) as i32, slot(13) as i32, slot(14) as i32];
        let has_match = slot(15) != 0;
        let mut m = BanMatch([0; 0x20]);
        m.0[..8].copy_from_slice(&BAN_DEFAULT_DATE);
        let mut next: u8 = 16;
        if has_match {
            exe::read_match_record_from_news(news, &mut next, m.0.as_mut_ptr());
            slot(next);
            next = next.wrapping_add(1);
        }
        let outlet_type = slot(next) as i32;
        let pundit = slot(next.wrapping_add(1)) as i32;
        let club = club_at(club_id as isize);
        let human = read_usize(G_SCREEN_RECORDS_MANAGER + (read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300));
        let mut nation = club.nation().addr();
        if kind == 0x52 && exe::utils_random(2) != 0 {
            let own = staff_at(player[0] as i32 as isize).nation();
            if own.reputation() > 0x1388 {
                nation = own.addr();
            }
        }
        let local = media_is_local(nation);
        let mut o = Outburst { player, club, captain, kind, media, assistant_report, reply, assistant, has_match, m, outlet: [0; 0x1f4], outlet_gender: 0, manager: 0, human };
        let pundit = (club.nation().addr() != 0 && outlet_type != -1 && pundit != -1 && local).then_some(pundit);
        o.outlet_gender = media_outlet_name(outlet_type, pundit, nation, local, o.outlet.as_mut_ptr() as usize);
        o.manager = club.manager().addr();
        o
    }
    pub(crate) unsafe fn name(&self, style: u32) -> NewsName {
        NewsName::new(self.player[0], [self.player[1], self.player[2], self.player[3]], 0x78, style)
    }
    /// The assistant reports and the human manages the club.
    pub(crate) fn report_to_human(&self) -> bool {
        self.assistant_report != 0 && self.human == self.manager
    }
}

/// The arguments the templates take: the club's short name and its gender byte, and the six names.
#[derive(Clone, Copy)]
pub(crate) struct ReactionArgs {
    pub(crate) cg: i32,
    pub(crate) cs: usize,
    pub(crate) chair: usize,
    pub(crate) chair_s: usize,
    pub(crate) subj: usize,
    pub(crate) subj_s: usize,
    pub(crate) mgr: usize,
    pub(crate) mgr_s: usize,
}

/// A person named in a media text: his staff id and three name ids from the news slots, and the name written by
/// `exe::database_format_name_from_ids` (style 1 the full name, 5 the short one) into a buffer of the original's size.
pub(crate) struct NewsName {
    pub(crate) id: u32,
    pub(crate) names: [u32; 3],
    pub(crate) text: [u8; 0x190],
}

impl NewsName {
    /// The person of slots k (id) and k + 1..k + 3 (names), formatted with the buffer size and style.
    pub(crate) unsafe fn read(news: usize, k: u32, size: u32, style: u32) -> Self {
        let s = |i: u32| exe::newsitem_get_slot(news, k + i);
        Self::new(s(0), [s(1), s(2), s(3)], size, style)
    }
    pub(crate) unsafe fn new(id: u32, names: [u32; 3], size: u32, style: u32) -> Self {
        let mut n = NewsName { id, names, text: [0; 0x190] };
        exe::database_format_name_from_ids(names[0], names[1], names[2], n.text.as_mut_ptr(), size, style, id);
        n
    }
    pub(crate) fn ptr(&self) -> usize {
        self.text.as_ptr() as usize
    }
    /// The same person in another style (the original formats a second buffer from the same slots).
    pub(crate) unsafe fn restyled(&self, size: u32, style: u32) -> Self {
        Self::new(self.id, self.names, size, style)
    }
    /// The person still bears the names (`exe::database_staff_matches_names`).
    pub(crate) unsafe fn matches(&self) -> bool {
        exe::database_staff_matches_names(staff_at(self.id as i32 as isize), self.names[0], self.names[1], self.names[2], 0usize) != 0
    }
    /// Links the name to the person (0x7d7).
    pub(crate) unsafe fn link(&self, t: &MediaText) {
        t.link(self.ptr(), 0x7d7, staff_at(self.id as i32 as isize).addr());
    }
}

/// The team media story kinds (0x3c..0x44, 0x5a..0x63; the original's byte-indexed jump tables).
pub(crate) fn team_story_kind(t: i32) -> bool {
    matches!(t, 0x3c..=0x44 | 0x5a..=0x63)
}

/// The media is local when `nation` is the nation of the human manager on screen: his club's nation, or his own
/// nation without a club; never without a human.
pub(crate) unsafe fn media_is_local(nation: usize) -> bool {
    let human = Staff(read_usize(G_SCREEN_RECORDS_MANAGER + (read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300)));
    if human.is_null() {
        return false;
    }
    let job = human.club_job();
    if !job.is_null() { job.nation().addr() == nation } else { nation == human.nation().addr() }
}

/// The name of the media outlet a story quotes into `out`, returning its grammar mark: the pundit's name and mark
/// (`exe::punditlist_get_pundit_name`) when `pundit` is given; otherwise by the outlet type (1 national newspaper, 2
/// local newspaper, 3 national radio station, 4 local radio station, 5 magazine, 6 sports paper, other website), the
/// plain name when the media is local, else "<nationality> ..." with the adjective of `nation` (forms 0x16..0x1a,
/// `exe::nation_get_nationality_adjective`, 0x78 bytes); the mark is 1 for a magazine in language 8, else 0.
pub(crate) unsafe fn media_outlet_name(outlet: i32, pundit: Option<i32>, nation: usize, local: bool, out: usize) -> u8 {
    let mut mark = 0u8;
    if let Some(p) = pundit {
        exe::punditlist_get_pundit_name(read_usize(G_PUNDIT_LIST), outlet as u32, p as u32, out, &mut mark);
        return mark;
    }
    let (plain, form, foreign) = match outlet {
        1 => (0xa242cc, 0x16, 0xa24294), // national newspaper
        2 => (0xa24284, 0x17, 0xa24250), // local newspaper
        3 => (0xa24238, 0x18, 0xa24208), // national radio station
        4 => (0xa241f4, 0x18, 0xa241bc), // local radio station
        5 => (0xa241b0, 0x19, 0xa24184), // magazine
        6 => (0xa24174, 0x1a, 0xa24144), // sports paper
        _ => (0xa2413c, 0x1a, 0xa24110), // website
    };
    if local {
        story_lang!(out, plain);
    } else {
        let mut adjective = [0u8; 0x78];
        exe::nation_get_nationality_adjective(nation, adjective.as_mut_ptr() as usize, 0x78, form);
        story_lang!(out, foreign, 0x64, adjective.as_ptr());
    }
    if outlet == 5 { (exe::langlib_get_language() == 8) as u8 } else { 0 }
}

/// The media text a copy writes: its own buffer (the originals' frame buffers hold 0x400 to 0x4000 bytes) or, as some
/// originals do, the shared buffer `PRAISE_TEXT_BUFFER` (0xde1f64), and the Text.
pub(crate) struct MediaText {
    pub(crate) out: usize,
    pub(crate) shared: bool,
    pub(crate) text: [u8; 0x4000],
}

impl MediaText {
    pub(crate) fn new(out: usize) -> Self {
        MediaText { out, shared: false, text: [0; 0x4000] }
    }
    /// A text formatted in the shared buffer 0xde1f64.
    pub(crate) fn shared(out: usize) -> Self {
        MediaText { out, shared: true, text: [0; 0x4000] }
    }
    pub(crate) fn buf(&mut self) -> usize {
        if self.shared { PRAISE_TEXT_BUFFER } else { self.text.as_mut_ptr() as usize }
    }
    /// The original copies its unwritten frame buffer: an empty text here (`MEDIA_TEXT_UNSET`).
    pub(crate) unsafe fn unset(&mut self) {
        MEDIA_TEXT_UNSET.store(true, Relaxed);
        write_u8(self.buf(), 0);
    }
    /// Puts the text into the Text (`exe::text_set_string`).
    pub(crate) unsafe fn set(&mut self) {
        let b = self.buf();
        exe::text_set_string(self.out, b as *const u8);
    }
    /// Links a text to a record (`exe::text_add_link`: 0x7d5 club, 0x7d7 person...).
    pub(crate) unsafe fn link(&self, text: usize, kind: u32, record: usize) {
        exe::text_add_link(self.out, text as *const u8, kind, record);
    }
    /// Links a club's short name to the club (0x7d5).
    pub(crate) unsafe fn link_club_short(&self, c: Club) {
        self.link(c.addr() + club::SHORT_NAME, 0x7d5, c.addr());
    }
}

/// Set by a media text copy where the original hands the Text its frame buffer without writing a template into it (a
/// kind or variant with no case: the text is whatever the stack held). The copy writes an empty text there and
/// `compare_media_text_writer` accepts any text.
pub(crate) static MEDIA_TEXT_UNSET: AtomicBool = AtomicBool::new(false);

/// Applies your reply to the story about one of your players sent off.
///
/// Nothing without the player, his `.club_job()`, his `.player()` sheet, `club` with a `.manager()` or his contract at
/// his club (`exe::contract_manager_get_contract_for_club`). The bonus: for a `.current_reputation()` above 7250, 3 for
/// a `.temperament()` of 1 (1 below 5), plus 5 for a `.professionalism()` of 1 (3 below 5, 1 below 10). By the reply:
/// - 2 (you criticise him): the aggression may drop (`sent_off_nudge_aggression`), the `.dirtiness()` drops by one
///   above 1 when draw(professionalism) is not zero; then, when draw(`.loyalty()` + 5) is below draw(6) + the bonus,
///   he stops favouring the manager (`exe::staff_remove_favoured_staff`) or, when he did not favour him, comes to
///   dislike him (`exe::staff_add_disliked_staff`), and the contract takes flag 0x1000 (`exe::staff_contract_set_flags`);
/// - 1 (you back him): the other club's manager dislikes yours; aggression and dirtiness may rise, the
///   `.sportsmanship()` drops by one above 1 when draw(professionalism) is zero; when draw(loyalty) beats draw(10) he
///   stops disliking the manager (`exe::staff_remove_disliked_staff`) or comes to favour him
///   (`exe::staff_add_favoured_staff`) and thanks him (`queue_player_gratitude_news`, kind 0x82); then, when
///   draw(professionalism) is below the bonus + 5, he dislikes the other club's manager;
/// - 3: aggression and dirtiness may rise.
/// Original: `Media::apply_sent_off_story_response` (0x75a340, media.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn apply_sent_off_story_response(this: usize, player: usize, club: usize, other_club: usize, reply: u32) {
    let (player, club, other_club) = (Staff(player), Club(club), Club(other_club));
    if player.is_null() || player.club_job().is_null() || player.player().is_null() || club.is_null() || club.manager().is_null() {
        return;
    }
    let contract = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), player, player.club_job()));
    if contract.is_null() {
        return;
    }
    let sheet = player.player();
    let manager = club.manager();
    let mut bonus: i8 = 0;
    if sheet.current_reputation() as i16 > 0x1c52 {
        let t = player.temperament();
        if t == 1 {
            bonus = 3;
        } else if t < 5 {
            bonus = 1;
        }
        let p = player.professionalism();
        if p == 1 {
            bonus += 5;
        } else if p < 5 {
            bonus += 3;
        } else if p < 10 {
            bonus += 1;
        }
    }
    match reply as u8 {
        2 => {
            covered!("sx01d_6 sent off criticised");
            sent_off_nudge_aggression(sheet, true);
            if sheet.dirtiness() > 1 && exe::utils_random(player.professionalism() as i32) != 0 {
                sheet.set_dirtiness(sheet.dirtiness().wrapping_sub(1));
            }
            let a = exe::utils_random(player.loyalty() as i32 + 5);
            if a >= exe::utils_random(6) + bonus as i32 {
                return;
            }
            if exe::staff_is_favoured_by(player, manager) != 0 {
                exe::staff_remove_favoured_staff(player, manager);
            } else {
                exe::staff_add_disliked_staff(player, manager, 1);
            }
            exe::staff_contract_set_flags(contract, 0x1000);
        }
        1 => {
            covered!("sx01d_6 sent off backed");
            if !other_club.is_null() && !other_club.manager().is_null() {
                exe::staff_add_disliked_staff(other_club.manager(), manager, 1);
            }
            sent_off_nudge_aggression(sheet, false);
            sent_off_raise_dirtiness(player);
            if player.sportsmanship() > 1 && exe::utils_random(player.professionalism() as i32) == 0 {
                player.set_sportsmanship(player.sportsmanship().wrapping_sub(1));
            }
            let a = exe::utils_random(player.loyalty() as i32);
            if a > exe::utils_random(10) {
                if exe::staff_is_disliked_by(player, manager) != 0 {
                    exe::staff_remove_disliked_staff(player, manager);
                } else {
                    exe::staff_add_favoured_staff(player, manager, 1);
                }
                queue_player_gratitude_news(this, player.addr(), club.addr(), 0x82, 0);
            }
            if !other_club.is_null() && !other_club.manager().is_null()
                && exe::utils_random(player.professionalism() as i32) < bonus as i32 + 5 {
                exe::staff_add_disliked_staff(player, other_club.manager(), 1);
            }
        }
        3 => {
            sent_off_nudge_aggression(sheet, false);
            sent_off_raise_dirtiness(player);
        }
        _ => {}
    }
}

/// Comparer for `apply_sent_off_story_response`: it draws, changes the player's character and relations and may post
/// news, so it cannot run twice; only the original runs (the reply on the media response screen).
pub(crate) unsafe extern "thiscall" fn compare_apply_sent_off_story_response(this: usize, player: usize, club: usize, other_club: usize, reply: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32)>(IDX_APPLY_SENT_OFF_STORY_RESPONSE)(this, player, club, other_club, reply)
}

/// Applies your reply to a player who wants first team football.
///
/// Nothing without the player, his `.club_job()`, his `.player()` sheet, `club` with a `.manager()` or his contract at
/// his club (`exe::contract_manager_get_contract_for_club`). By the reply (the contract's `.morale()` always kept
/// between -100 and 100, `add_contract_morale`):
/// - 2: when the `.pressure()` is above 1 and draw(pressure) is not zero, the pressure drops by one and the morale by
///   25; otherwise, below 20, the pressure rises by one, the sheet's `.work_rate()` may rise (below 20, a zero draw) and
///   the morale drops by 5;
/// - 1 (you promise him football): transfer listed or asking to be (`exe::staff_is_transfer_listed_or_requested`):
///   the morale drops by 25. Otherwise with the contract's `.unhappy_flag()` above 1, unless the media's first logged
///   story is a 0xbe8 of this club with person 0, the contract takes the event 0x8000000
///   (`exe::staff_contract_apply_event_flags`), his reaction story is queued (`queue_wants_first_team_story`, 2) and the
///   morale drops by 15; in the other case, with a `.loyalty()` above 5 and a non-zero draw(loyalty), the reaction 1 is
///   queued and the contract flag 0x200 cleared (`exe::staff_contract_clear_flags`), then the morale rises by 15;
/// - 3: when draw(`.pressure()`) is below draw(`.temperament()`), the contract takes flag 0x80; the morale drops by 5.
///
/// Defect of the original: the test of the logged story looks only at the media log's first record.
/// Original: `Media::apply_wants_first_team_response` (0x75b440, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn apply_wants_first_team_response(this: usize, player: usize, club: usize, reply: u32) {
    let (player, club) = (Staff(player), Club(club));
    if player.is_null() || player.club_job().is_null() || player.player().is_null() || club.is_null() || club.manager().is_null() {
        return;
    }
    let contract = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), player, player.club_job()));
    if contract.is_null() {
        return;
    }
    let queue = |reaction: u32| {
        // Media::queue_wants_first_team_story (0x75a640, thiscall, ret 8) by address: it is ported in sx01d_2
        exe::media_queue_wants_first_team_story(read_usize(G_MEDIA), player, reaction)
    };
    match reply as u8 {
        2 => {
            covered!("sx01d_6 first team refused");
            let p = player.pressure();
            if p > 1 && exe::utils_random(p as i32) != 0 {
                player.set_pressure(p - 1);
                add_contract_morale(contract.addr(), -25);
                return;
            }
            if p >= 20 {
                return;
            }
            player.set_pressure(p + 1);
            let sheet = player.player();
            let w = sheet.work_rate();
            if w < 20 && exe::utils_random(w as i32) == 0 {
                sheet.set_work_rate(w + 1);
            }
            add_contract_morale(contract.addr(), -5);
        }
        1 => {
            covered!("sx01d_6 first team promised");
            if exe::staff_is_transfer_listed_or_requested(player, 0) != 0 {
                add_contract_morale(contract.addr(), -25);
                return;
            }
            let log = read_usize(this + media_fields::STORY_LOG);
            let already = read_i32(this + media_fields::STORY_LOG_COUNT) > 0
                && read_u32(log + story_log_entry::TYPE) == 0xbe8
                && read_i16(log + story_log_entry::SUBTYPE) as i32 == read_i32(club.addr())
                && read_u32(log + story_log_entry::PERSON_A) == 0;
            if contract.unhappy_flag() > 1 && !already {
                exe::staff_contract_apply_event_flags(contract, 0x8000000, 0);
                queue(2);
                add_contract_morale(contract.addr(), -15);
                return;
            }
            let l = player.loyalty();
            if l > 5 && exe::utils_random(l as i32) != 0 {
                queue(1);
                if exe::staff_contract_get_flags(contract) & 0x200 != 0 {
                    exe::staff_contract_clear_flags(contract, 0x200);
                }
            }
            add_contract_morale(contract.addr(), 15);
        }
        3 => {
            let t = exe::utils_random(player.temperament() as i32);
            if exe::utils_random(player.pressure() as i32) < t {
                exe::staff_contract_set_flags(contract, 0x80);
            }
            add_contract_morale(contract.addr(), -5);
        }
        _ => {}
    }
}

/// Comparer for `apply_wants_first_team_response`: it draws, changes the contract and may queue news, so it cannot run
/// twice; only the original runs (the reply on the media response screen).
pub(crate) unsafe extern "thiscall" fn compare_apply_wants_first_team_response(this: usize, player: usize, club: usize, reply: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32)>(IDX_APPLY_WANTS_FIRST_TEAM_RESPONSE)(this, player, club, reply)
}

/// Lowers the player record's `.aggression()` by one when it is above 10 and draw(aggression) is zero (the answer 2
/// of `apply_sent_off_story_response`), or raises it when it is below 20 and the draw is zero (answers 1 and 3).
pub(crate) unsafe fn sent_off_nudge_aggression(sheet: PlayerSheet, calm: bool) {
    let a = sheet.aggression();
    if calm {
        if a > 10 && exe::utils_random(a as i32) == 0 {
            sheet.set_aggression(a.wrapping_sub(1));
        }
    } else if a < 20 && exe::utils_random(a as i32) == 0 {
        sheet.set_aggression(a.wrapping_add(1));
    }
}

/// Raises the player record's `.dirtiness()` by one when it is below 20 and draw(`.professionalism()`) is zero.
pub(crate) unsafe fn sent_off_raise_dirtiness(player: Staff) {
    let sheet = player.player();
    if sheet.dirtiness() < 20 && exe::utils_random(player.professionalism() as i32) == 0 {
        sheet.set_dirtiness(sheet.dirtiness().wrapping_add(1));
    }
}

/// A club's long name and its gender byte (signed), as the finance news texts pass them.
pub(crate) unsafe fn club_long_name_by_id(id: u32) -> (usize, u32) {
    let club = club_at(id as i32 as isize);
    (club.addr() + club::NAME, club.gender_name() as i8 as i32 as u32)
}
