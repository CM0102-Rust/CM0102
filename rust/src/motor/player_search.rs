use super::*;

/// Person -> club of their contract (stored in G_CONTRACT_LOOKUP_RESULT), or 0.
pub(crate) unsafe fn player_search_contract_club(person: Staff) -> usize {
    // 0x4cf5a0: push person; mov ecx, [0xae1050] -> thiscall, ret 4
    let c = Contract(exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), person));
    write_usize(G_CONTRACT_LOOKUP_RESULT, c.addr());
    if !c.is_null() { (friendly_club_by_id(c.club())).addr() } else { 0 }
}

/// `player_search_record_scouted_club_match(game, result)`, called by the watched match (`player_search_scout_match`)
/// when the list follows a club (+0x190) that plays in it: records the match in the watched club's player histories.
/// `this` is the record of the watched club ([list+0x170]: +0 the club id, 50 slots of 0x1a2 bytes from +4). First the
/// slots of those who left the club are cleared (id −1, the counter +4 and bytes
/// `scouted_player_slot::HISTORY_START`/`scouted_player_slot::HISTORY_COUNT` zeroed); then, on the club's side of the
/// result (`match_record::ROW_STAFF_ID`, 20 records of `match_record_row::SIZE`, the away side at
/// `match_record::SIDE_SIZE`), each player who played (+4 ≠ −1; substitutes beyond the 11th only with a rating,
/// `minute_on()`) gets a line in the 10-match history of his slot (`player_search_find_or_claim_player_slot` with 1;
/// without a slot, the box of line 0x2065): goals, rating, date, opponent, score, competition, the side
/// (`comp_util_get_fixture_venue_side`) and the statistics; the type +0x2e (1 starter, 2 substitute, 5/6 with the
/// rating from `minute_off()`) and the rating +0x15. With the manager of a human club and the attribute masks set, the
/// manager comes to know the player (`exe::fog_of_war_map_raise_knowledge`, which draws).
/// Original: `player_search_record_scouted_club_match` (0x7bd310, player_search.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn player_search_record_scouted_club_match(this: usize, game: usize, result: usize) {
    let result = MatchRecord(result);
    let game = Fixture(game);
    let club_obs = friendly_club_by_id(read_usize(this));
    for i in 0..0x32usize {
        let v = this + 4 + i * 0x1a2;
        let id = read_i32(v);
        if id == -1 {
            continue;
        }
        let p = staff_records_staff_by_id(id as usize);
        if !p.is_null() && read_i32(p.addr()) >= read_i32(G_STAFF_COUNT) {
            continue;
        }
        let c = p.club_job().addr();
        if c != 0 && read_usize(c) == read_usize(this) {
            continue;
        }
        write_i32(v, -1);
        write_u16(v + 4, 0);
        write_u8(v + scouted_player_slot::HISTORY_START, 0);
        write_u8(v + scouted_player_slot::HISTORY_COUNT, 0);
    }
    // the club’s side: 0 if it is the match’s +0xc (the opponent is +0x10), otherwise 1 (opponent +0xc)
    let (lado, adversario): (i8, u32) = if game.home_club_id() == read_usize(this) {
        (0, game.away_club_id() as u32)
    } else {
        (1, game.home_club_id() as u32)
    };
    // 0x600a50: 5 pushes (club, 0, 1, 0, 0); add esp, 0x14 -> cdecl; 0x5afde0: push manager; mov ecx, [0xae2a60] ->
    // thiscall; 0x5b09d0: push 0; push player; mov ecx, eax -> thiscall, ret 8; 0x7bd700: push 1; push player; mov ecx,
    // this -> thiscall, ret 8; 0x4afa80: push jogo; push clube; add esp, 8 -> cdecl
    for j in 0..0x14i8 {
        let e = MatchRecordRow(result.addr() + match_record::ROW_STAFF_ID + lado as usize * match_record::SIDE_SIZE + j as usize * match_record_row::SIZE);
        let id = read_i32(e.addr());
        if id == -1 || read_i32(e.addr() + 4) == -1 {
            continue;
        }
        if j > 10 && (e.minute_on() as u8) == 0xff {
            continue;
        }
        let p = staff_records_staff_by_id(id as usize);
        if !p.is_null() && read_i32(p.addr()) >= read_i32(G_STAFF_COUNT) {
            continue;
        }
        if club_obs.manager().addr() != 0 && exe::human_manager_is_human_club(club_obs, 0, 1, 0, 0) != 0 && read_u8(G_ATTRIBUTE_MASKING_ENABLED) != 0 {
            let q = exe::fog_of_war_get_manager_map(read_usize(G_FOG_OF_WAR), club_obs.manager().addr());
            if q != 0 {
                exe::fog_of_war_map_raise_knowledge(q, p, 0);
            }
        }
        let r = exe::player_search_find_or_claim_player_slot(this, p, 1);
        if r == 0 {
            show_error_at(0xa701b0, 0x2065);
            return;
        }
        let how_many = read_u8(r + scouted_player_slot::HISTORY_COUNT);
        write_u16(r + 4, (read_i16(r + 4) as u16).wrapping_add(1));
        let mut k = read_u8(r + scouted_player_slot::HISTORY_START);
        if how_many == 0xa {
            // the history is full: the oldest row (+0x1a0) is the current one, and the start moves
            let n = k.wrapping_add(1);
            write_u8(r + scouted_player_slot::HISTORY_START, if n == 0xa { 0 } else { n });
        } else {
            k = k.wrapping_add(how_many);
            if (k as i8) >= 0xa {
                k = k.wrapping_add(0xf6);
            }
            write_u8(r + scouted_player_slot::HISTORY_COUNT, how_many.wrapping_add(1));
        }
        let l = r.wrapping_add((k as i8 as isize * 0x29) as usize);
        let por = |o: usize, v: u8| write_u8(l + o, v);
        por(0x17, e.assists());
        por(0x18, e.goals_conceded() as u8);
        write_u16(l + 6, (game.day() as i16) as u16);
        write_u16(l + 8, (game.year() as i16) as u16);
        por(0x16, e.goals());
        por(0x1b, e.match_grade());
        por(0x1a, e.red_card());
        por(0x19, e.yellow_cards());
        let (m, n) = if lado == 0 { (0x43, 0x44) } else { (0x44, 0x43) };
        por(0xe, read_u8(game.addr() + m));
        por(0xf, read_u8(game.addr() + n));
        write_u32(l + 0x10, game.match_stats_slot() as u32);
        por(0x14, exe::comp_util_get_fixture_venue_side(friendly_club_by_id(read_usize(this)), game) as u8);
        for t in 0..10 {
            por(0x1c + t, read_u8(e.addr() + match_record_row::PASS_TACKLE_COUNTS + t));
        }
        por(0x26, e.dribbles());
        por(0x27, e.shots());
        por(0x28, e.shots_on_target());
        por(0x29, e.fouls());
        por(0x2a, e.fouls_suffered());
        por(0x2b, e.offsides());
        por(0x2c, e.penalties_taken());
        por(0x2d, e.penalties_scored());
        por(0x2e, 0);
        let adv = if read_usize(game.addr()) == read_usize(KEY_CLUB_COMP_RESERVE) { adversario.wrapping_neg() } else { adversario };
        write_u32(l + 0xa, adv);
        if j < 0xb {
            por(0x2e, 1);
            let a = e.minute_left_pitch();
            if (a as i8) > -1 {
                por(0x15, a);
            } else if ((e.minute_off() as u8) as i8) > -1 {
                por(0x2e, 5);
                por(0x15, e.minute_off() as u8);
            } else {
                por(0x15, result.minute() as u8);
            }
        } else {
            por(0x2e, 2);
            let c = e.minute_on() as u8;
            if c == 0xff {
                por(0x15, 0);
            } else {
                let a = e.minute_left_pitch();
                if (a as i8) > -1 {
                    por(0x15, a.wrapping_sub(c));
                } else if ((e.minute_off() as u8) as i8) > -1 {
                    por(0x2e, 6);
                    por(0x15, (e.minute_off() as u8).wrapping_sub(c));
                } else {
                    por(0x15, (result.minute() as u8).wrapping_sub(c));
                }
            }
        }
    }
}

/// The dry run of `player_search_scout_match` (only in the comparer): the copy decides everything up to the report without the effects
/// (the history `player_search_record_scouted_club_match` and the report do not run) and notes whether it would reach the report.
pub(crate) static SCOUT_MATCH_DRY_RUN: AtomicBool = AtomicBool::new(false);
pub(crate) static SCOUT_MATCH_WOULD_REPORT: AtomicBool = AtomicBool::new(false);

/// `PLAYER_SEARCH::scout_match(match, result, out)` (SEH frame for the local list and dates), called by the watched
/// match (`scout_manager_scout_match`): the matching scout list (type 4) watches the played match and produces reports.
///
/// `this` is the scout's search list: +0 the owner, +0xa the type (4 = watch matches), +0x170 the watched club's
/// record, +0x174..+0x184 the scout's names, +0x180 his id, +0x190 the followed club, +0x195 the followed player,
/// +0x1a5/+0x1ad the start and the end. Without a match or result: the box of line 0xef1. Of type 4, with a scout that
/// checks out (`database_staff_matches_names`) and the result of a played match (+0x4c zero): the followed club, if it plays, gets the
/// history (`player_search_record_scouted_club_match`); within the dates (before the end only with a followed player), if the match is the followed
/// player's, it reports; otherwise the search must cover the competition's nation (`scout_covers_nation`) and the scout's club must
/// have asked for (`collect_club_scout_targets`, `has_scout_request` with 1) some player of one of the two clubs.
///
/// The report: the list's start moves to tomorrow; on both sides (+0x1c0 / +0x1c0+0x625, 20 records of 0x49), each
/// valid player of another club (substitutes beyond the 11th only with a rating) becomes known to the owner (`exe::fog_of_war_map_raise_knowledge`,
/// with the masks) and, if asked for (`has_scout_request` with 0), followed or with a seen reputation below 4000 (`database_get_staff_reputation_for_viewer`) and a
/// rating of at least 15 (90 with a result without ratings), becomes a report (`exe::player_search_report_on_player`, mode 0 followed, 1 asked for,
/// 2 with +5 ≥ 8) that goes into the output (0x68d0d0, 0x67 bytes) if byte +0x66 ended up ≥ 0. Returns 1 with a report,
/// otherwise 0.
/// Original: `PLAYER_SEARCH::scout_match` (0x7b5be0, player_search.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn player_search_scout_match(this: usize, game: usize, result: usize, out: usize) -> u32 {
    // 0x68d020 / 0x68d040: lea ecx, local -> thiscall
    let mut list = [0u8; 16];
    let l = list.as_mut_ptr() as usize;
    exe::new_llist(l);
    let r = scout_match_body(this, Fixture(game), result, out, l);
    exe::drop_llist(l);
    r
}

/// Body of player_search_scout_match over a built local list: checks the scout/search and produces scouting reports for
/// the match.
pub(crate) unsafe fn scout_match_body(this: usize, game: Fixture, result: usize, out: usize, l: usize) -> u32 {
    let result = MatchRecord(result);
    if game.is_null() || result.is_null() {
        show_error_at(0xa701b0, 0xef1);
        return 0;
    }
    let owner = staff_records_staff_by_id(read_usize(this));
    // the nation of the match’s competition (+0x18 → +0x38 → +0x1f) or the home club’s (+0x1c → +0x53)
    let mut nation = 0usize;
    let t = Stadium(game.stadium());
    if !t.is_null() && t.city() != 0 && read_usize(t.city() + city::NATION) != 0 {
        nation = read_usize(t.city() + city::NATION);
    }
    if nation == 0 {
        nation = game.home_club().nation().addr();
    }
    if read_u8(this + player_search_fields::LIST_TYPE) != 4 {
        return 0;
    }
    let id_scout = read_i32(this + player_search_fields::SCOUT_ID);
    if id_scout <= -1 {
        return 0;
    }
    // 0x53e990: 5 pushes; add esp, 0x14 -> cdecl
    if exe::database_staff_matches_names(staff_records_staff_by_id(id_scout as usize), read_usize(this + player_search_fields::SCOUT_NAME_REF) as u32, read_usize(this + player_search_fields::SCOUT_NAME_REF + 4) as u32, read_usize(this + player_search_fields::SCOUT_NAME_REF + 8) as u32, this + player_search_fields::SCOUT_NAME_REF + player_search_fields::SCOUT_NAME_REF + 0x10) == 0 {
        return 0;
    }
    let scout = Staff((staff_records_staff_by_id(read_i32(this + player_search_fields::SCOUT_ID) as usize)).addr());
    if scout.is_null() || result.no_statistics() != 0 {
        return 0;
    }
    let followed = read_i32(this + player_search_fields::ASSIGNED_CLUB);
    if followed > -1 && read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD) != 0 && ((game.home_club_id() as i32) == followed || (game.away_club_id() as i32) == followed) {
        if !SCOUT_MATCH_DRY_RUN.load(Relaxed) {
            covered!("cqf_10 club history");
            // 0x7bd310: push resultado; push jogo; mov ecx, [this+0x170] -> thiscall, ret 8
            exe::player_search_record_scouted_club_match(read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD), game, result);
        }
    }
    // the dates: today before the start (+0x1a5: day, +0x1a7: year) leaves; before the end (+0x1ad/+0x1af) only with a player
    // accompanied; year unsigned, day signed, like the original
    let (dia, ano) = (read_i16(G_CURRENT_DATE), read_i16(G_CURRENT_DATE_YEAR) as u16);
    let (dia_ini, ano_ini) = (read_i16(this + player_search_fields::SCOUTING_START_DATE), read_i16(this + player_search_fields::SCOUTING_START_YEAR) as u16);
    if ano < ano_ini || (ano == ano_ini && dia < dia_ini) {
        return 0;
    }
    let (dia_fim, ano_fim) = (read_i16(this + player_search_fields::SCOUTING_END_DATE), read_i16(this + player_search_fields::SCOUTING_END_YEAR) as u16);
    let before_of_end = ano < ano_fim || (ano == ano_fim && dia < dia_fim);
    if before_of_end && read_i32(this + player_search_fields::ASSIGNED_COMP) == -1 {
        return 0;
    }
    let target = read_i32(this + player_search_fields::ASSIGNED_COMP);
    let of_target = target > -1 && read_i32(game.addr()) == target;
    if !of_target {
        // 0x7b7490: push nation; mov ecx, this -> thiscall, ret 4
        if exe::player_search_scout_covers_nation(this, nation) == 0 {
            return 0;
        }
        let request: unsafe extern "thiscall" fn(usize, usize, usize, u32) -> u32 = core::mem::transmute(FN_SCOUT_MANAGER_HAS_SCOUT_REQUEST);
        // 0x7f9690: push &list; push scout’s club; mov ecx, [0xb74448] -> thiscall, ret 8; 0x68d1b0: lea ecx, list
        // -> thiscall; 0x7f8d70: push 1; push club; push player; mov ecx, [0xb74448] -> thiscall, ret 0xc
        exe::scout_manager_collect_club_scout_targets(read_usize(G_SCOUT_MANAGER), scout.club_job(), l);
        let count = read_i16(l);
        if count == 0 {
            return 0;
        }
        write_usize(l + llist::CURSOR, read_usize(l + 2)); // the cursor goes back to the head
        let mut free = true; // the original’s ebp: no request found
        // simplification: the original uses the same register (edi) to count the items and the 20 slots of each side; after
        // an item from one of the clubs the counter becomes the number of slots looked at in the last pass (the outer loop ends first)
        let mut i: i32 = 0;
        if count > 0 {
            loop {
                let item = Staff(exe::llist_get_next(l));
                if !item.is_null() {
                    let (m, v) = (game.home_club(), game.away_club());
                    let c39 = item.club_job();
                    let c24 = item.national_job();
                    if c39 == m || c39 == v || c24 == m || c24 == v {
                        let mut side: i8 = 0;
                        while free {
                            i = 0;
                            let mut k = 0usize;
                            while free {
                                let id = read_i32(result.addr() + match_record::ROW_STAFF_ID + side as usize * match_record::SIDE_SIZE + k);
                                if id != -1 && request(read_usize(G_SCOUT_MANAGER), (staff_records_staff_by_id(id as usize)).addr(), scout.club_job().addr(), 1) != 0 {
                                    free = false;
                                }
                                k += 0x49;
                                i += 1;
                                if k >= 0x5b4 {
                                    break;
                                }
                            }
                            side += 1;
                            if side >= 2 {
                                break;
                            }
                        }
                    }
                }
                i += 1;
                if i >= read_i16(l) as i32 {
                    break;
                }
            }
        }
        if free {
            return 0;
        }
    }
    covered!("cqf_10 report");
    // the start of the list goes to tomorrow (0x54c5b0 with 1, 0x417c10 writes at +0x1a5); the low byte of the copied date dword
    // becomes the counter of both sides and goes whole as the 7th argument of 0x7b62a0
    // 0x54c5b0: push 1; push &tmp; mov ecx, 0xae2c90 -> thiscall, ret 8; 0x417c10: push data; push &copia; lea ecx,
    // [this+0x1a5] -> thiscall, ret 8
    let (mut tmp, mut copia) = ([0u32; 2], [0u32; 2]);
    let tomorrow = exe::date_add_days(G_CURRENT_DATE, tmp.as_mut_ptr() as usize, 1); // cqf10: amanhã
    if SCOUT_MATCH_DRY_RUN.load(Relaxed) {
        SCOUT_MATCH_WOULD_REPORT.store(true, Relaxed);
        return 1;
    }
    exe::date_operator_3d(this + player_search_fields::SCOUTING_START_DATE, copia.as_mut_ptr() as usize, tomorrow);
    let mut mark = copia[0] & !0xff;
    let request: unsafe extern "thiscall" fn(usize, usize, usize, u32) -> u32 = core::mem::transmute(FN_SCOUT_MANAGER_HAS_SCOUT_REQUEST);
    // 0x5afde0: push owner; mov ecx, [0xae2a60] -> thiscall, ret 4; 0x5b09d0: push scout; push player; mov ecx, eax ->
    // thiscall, ret 8; 0x7f8d70: push 0; push club; push player; mov ecx, [0xb74448] -> thiscall, ret 0xc; 0x5407e0:
    // push 0; push olheiro; push jogador; add esp, 0xc -> cdecl; 0x7b62a0: 7 pushes; mov ecx, this -> thiscall, ret 0x1c;
    // 0x68d0d0: push 0x67; push &record; mov ecx, output -> thiscall, ret 8
    // the local record (0x67 bytes), reused between players as in the original, with the parts that the constructor of the
    // original builds on entry: the date at +0 (0x54a110) and the two record holders at +0x1f and +0x37 (0x450d40); the rest
    // starts zeroed (in the original, a stack leftover that 0x7b62a0 overwrites)
    let mut record = [0u8; 0x68];
    let reg = record.as_mut_ptr() as usize;
    // lea ecx, local -> thiscall in both
    exe::date_date_54a110(reg);
    exe::record_holder_construct(reg + scout_report::PLAYER_NAME_REF);
    exe::record_holder_construct(reg + scout_report::SCOUT_NAME_REF);
    let club_scout = scout.club_job();
    for side in 0..2usize {
        let mut e = result.addr() + match_record::ROW_MINUTE_OFF + side * match_record::SIDE_SIZE;
        for j in 0..0x14i32 {
            let current = e;
            e += 0x49;
            if j > 10 && read_u8(current + 2) == 0xff {
                continue;
            }
            let id = read_i32(current - 0x30);
            if id == -1 {
                continue;
            }
            let p = Staff((staff_records_staff_by_id(id as usize)).addr());
            if !p.is_null() && read_i32(p.addr()) >= read_i32(G_STAFF_COUNT) {
                continue;
            }
            if player_search_contract_club(p) == club_scout.addr() || p.player().is_null() {
                continue;
            }
            if read_u8(G_ATTRIBUTE_MASKING_ENABLED) != 0 {
                let q = exe::fog_of_war_get_manager_map(read_usize(G_FOG_OF_WAR), owner);
                if q != 0 {
                    exe::fog_of_war_map_raise_knowledge(q, p, scout);
                }
            }
            let pediu = request(read_usize(G_SCOUT_MANAGER), p.addr(), club_scout.addr(), 0);
            if pediu == 0 {
                let target = read_i32(this + player_search_fields::ASSIGNED_COMP);
                if !(target != -1 && read_i32(game.addr()) == target) && exe::database_get_staff_reputation_for_viewer(p, scout, 0) >= 0xfa0 { // cqf10: perceived reputation
                    continue;
                }
            }
            // the rating: starters (up to the 11th) by rating +4, else +0, else the result’s (+0x4d); substitutes deduct the
            // entry (+2); result without ratings (+0x4c): a starter counts 90
            let rating_of = |x: usize| -> u8 {
                let a = read_u8(x + 4);
                if (a as i8) > -1 { a } else if (read_u8(x) as i8) > -1 { read_u8(x) } else { result.minute() as u8  }
            };
            let rating: u8 = if j < 0xb {
                if result.no_statistics() != 0 { 0x5a } else { rating_of(current) }
            } else {
                let s = read_u8(current + 2);
                if s == 0xff {
                    continue;
                }
                rating_of(current).wrapping_sub(s)
            };
            if (rating as i8) < 0xf { // cqf10: a nota mínima
                continue;
            }
            let target = read_i32(this + player_search_fields::ASSIGNED_COMP);
            let mode: u32 = if target > -1 && target == read_i32(game.addr()) {
                0
            } else if pediu != 0 {
                1
            } else {
                if read_u8(current + 5) < 8 {
                    continue;
                }
                2
            };
            covered!("cqf_10 evaluate player");
            let n = ((read_u8(current + 5) as i32 * 0x28 - 0x104).wrapping_mul(rating as i8 as i32)) / 2;
            exe::player_search_report_on_player(this, p, reg, n, mode, game, result, mark);
            if (read_u8(reg + scout_report::REPORT_MODE) as i8) > -1 {
                exe::llist_add_tail(out, reg, 0x67);
            }
        }
        mark = (mark & !0xff) | ((mark as u8).wrapping_add(1)) as u32;
    }
    1
}

/// `PLAYER_SEARCH::contains_player(person)` (SEH frame only for the two local dates, no destructor), called from the
/// human manager's scout list (`is_player_shortlisted`, which the player assessment and the interested clubs consult
/// every day) and from screens: looks the player up in the search results and returns 1 when found and not marked as
/// removed. The local 0x2d-byte key starts with the two default dates (+0x10 and `search_result::LAST_UPDATE_DATE`,
/// `exe::date_date_54a110`); a null person: the box of line 0x33e and 0. Without results
/// (`player_search_fields::RESULT_COUNT` = count): 0. The reference to the person's name in the key
/// (`exe::fill_staff_name_ref`: +0xc the id, the only field the comparison 0x7bce50 reads) and the binary search in the
/// results (`exe::crt_bsearch` with the vector `player_search_fields::RESULTS`, the count, 0x2d and 0x7bce50); found
/// and without the removed flag (`search_result_flags::PENDING_REPORT` of `search_result::FLAGS`), 1; otherwise 0.
/// Original: `PLAYER_SEARCH::contains_player` (0x7af600, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn contains_player(this: usize, person: usize) -> u32 {
    let mut key = [0u8; 0x30];
    let k = key.as_mut_ptr() as usize;
    exe::date_date_54a110(k + search_result::NAME_REF_DATE);
    exe::date_date_54a110(k + search_result::LAST_UPDATE_DATE);
    if person == 0 {
        show_error_at(0xa701b0, 0x33e);
        return 0;
    }
    if read_usize(this + player_search_fields::RESULT_COUNT) == 0 {
        covered!("cqa_6 empty search");
        return 0; // cqa6: without results, it is not there
    }
    exe::fill_staff_name_ref(person, k);
    let r = exe::crt_bsearch(k, read_usize(this + player_search_fields::RESULTS), read_usize(this + player_search_fields::RESULT_COUNT) as u32, 0x2d, 0x7bce50);
    if r == 0 {
        return 0;
    }
    if read_u8(r + search_result::FLAGS) & (search_result_flags::PENDING_REPORT as u8) != 0 { // cqa6: the removed one does not count
        covered!("cqa_6 removed");
        return 0;
    }
    covered!("cqa_6 found");
    1 // cqa6: achado
}

/// SCOUT_MANAGER get_search(i, manager).
pub(crate) unsafe fn get_search(this: usize, i: u8, m: Staff) -> usize {
    exe::scout_manager_get_search(this, i as u32, m)
}

/// PLAYER_SEARCH get_scout of the search.
pub(crate) unsafe fn search_scout(l: usize) -> usize {
    exe::player_search_get_scout(l)
}

/// PLAYER_SEARCH set_scout(search, scout).
pub(crate) unsafe fn set_search_scout(l: usize, scout: usize) {
    exe::player_search_set_scout(l, scout);
}

/// `player_search_find_or_claim_player_slot(person, reservar)`: returns the player's slot among the 50 of the watched
/// club's record (0x1a2 bytes from +4: +0 the id, −1 free), called by its match
/// (`player_search_record_scouted_club_match`) and by the screens (`find_club_search_entry`). The slot with the
/// person's id; otherwise, with `reservar`, the first free one gets the id (null person: −1), zeroes word +4 and bytes
/// +0x1a0 and +0x1a1 and is returned (none free: the box of line 0x210d and 0); without `reservar`, 0.
/// Original: `player_search_find_or_claim_player_slot` (0x7bd700, player_search.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn player_search_find_or_claim_player_slot(this: usize, person: usize, reservar: u32) -> usize {
    if person == 0 {
        // simplification: the original reads the person’s id before checking the pointer (it would crash); kept as in the original
        return original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> usize>(IDX_PLAYER_SEARCH_FIND_OR_CLAIM_PLAYER_SLOT)(this, person, reservar);
    }
    let id = read_usize(person) as i32;
    let slot = |i: i8| this + 4 + i as usize * 0x1a2;
    let mut free: i8 = -1;
    for i in 0..0x32i8 {
        let v = read_usize(slot(i)) as i32;
        if v == id {
            return slot(i);
        }
        if reservar != 0 && free == -1 && v == -1 {
            free = i;
        }
    }
    if reservar == 0 {
        return 0;
    }
    if free == -1 {
        show_error_at(0xa701b0, 0x210d);
        return 0;
    }
    let a = slot(free);
    write_i32(a, id);
    write_u16(a + 4, 0);
    write_u8(a + scouted_player_slot::HISTORY_START, 0);
    write_u8(a + scouted_player_slot::HISTORY_COUNT, 0);
    a
}

/// `player_search_get_club_target_rating(club, *base, *forced)` (cdecl): the rating the club looks for in players: a
/// base from reputation, minimum attendance, division and continental competition, by bands, and adjustments for squad
/// size and wealth; at least 500. The base (without `forced`): the reputation (`reputation()`), the attendance one
/// (`min_attendance()` × 0.43 − 430, up to 10000, if greater than the reputation), the division one (`division()`:
/// `competition::REPUTATION` × 500, if greater than reputation / 500) and the continental one (`continental_comp_id()`
/// in `G_CLUB_COMP_TABLE`, 0x6b bytes: `reputation()` × 600, likewise), weighted and / 16; half at a non-professional
/// club (`professional_status()` ≠ `professional_status::PROFESSIONAL`). The rating comes from the base by bands (up to
/// 3000, 5000, 7000, 9000 and above). Without `forced`, by the squad (`database_count_club_squad`) and the wealth band
/// of the finances (`exe::financetable_get_club_finance` of `G_FINANCE_TABLE`, `exe::finance_get_wealth_band`) for
/// clubs whose division is in `G_COMP_OBJECT_TABLE`: a short squad (< 16) halves; < 20 halves, or 2/3 for the poor;
/// otherwise it shrinks by the shortage of players compared with the division (its `competition::REPUTATION` × 1.35 +
/// 20) and wealth pulls it (−2..2: × 0.909 or − 1000, × 0.952 or − 500, nothing, × 1.0125 or + 125, × 1.025 or + 250).
/// At least 500. The base goes into `*base` (if not null). The floating-point arithmetic is in f64 (the game's x87 at
/// 53 bits).
/// Original: `player_search_get_club_target_rating` (0x7bca90, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_get_club_target_rating(club: usize, base: *mut i32, forced: *const i16) -> i32 {
    let club = Club(club);
    let li = club.continental_comp_id() as i32;
    let league = Competition(if li > -1 { (read_i32(G_CLUB_COMP_TABLE) as usize).wrapping_add((li as usize).wrapping_mul(0x6b)) } else { 0 });
    let nation = (club.division().addr() as i32) as usize;
    let mut esi: i32;
    if !forced.is_null() {
        esi = *forced as i32;
    } else {
        let rep = club.reputation() as i32;
        let t = ftol(club.min_attendance() as f64 * read_f64(rdata::F64_0_43) - read_f64(rdata::F64_430)) as i16 as i32;
        let ebx = (if rep > t { rep } else if t > 10000 { 10000 } else { t }) as i16 as i32;
        let mut n = rep;
        let mut l = rep;
        if nation != 0 {
            let c = read_i16(nation + competition::REPUTATION) as i32;
            if c > rep / 500 {
                n = c * 500;
                l = n;
            }
        }
        if !league.is_null() {
            let c = league.reputation() as i32;
            if c > rep / 500 {
                l = c * 600;
            }
        }
        let sum = if n < 8000 {
            covered!("cpu_13 base by reputation");
            n.wrapping_mul(3).wrapping_add(ebx).wrapping_add(l.wrapping_add(rep.wrapping_mul(2)).wrapping_mul(4))
        } else {
            ebx.wrapping_add(rep.wrapping_mul(7)).wrapping_add(n.wrapping_add(l).wrapping_mul(4))
        };
        esi = sum / 16; // cpu13: a base
    }
    if club.professional_status() != professional_status::PROFESSIONAL {
        esi /= 2;
    }
    let mut edi: i32 = if esi > 9000 {
        esi.wrapping_mul(3).wrapping_add(7500)
    } else if esi > 7000 {
        ftol(esi as f64 * read_f64(rdata::F64_4_75) - read_f64(rdata::F64_8250))
    } else if esi > 5000 {
        ftol(esi as f64 * read_f64(rdata::F64_2_5) + read_f64(rdata::F64_7500))
    } else if esi > 3000 {
        covered!("cpu_13 band from 3000 to 5000");
        esi.wrapping_mul(5).wrapping_sub(5000) // cpu13: the middle band
    } else {
        ftol(esi as f64 * read_f64(rdata::F64_1_6) + read_f64(rdata::F64_5000))
    };
    if forced.is_null() {
        let squad = exe::database_count_club_squad(club, 0, 0) as i8;
        let with_nation = |c: usize| c != 0 && read_i32((read_i32(G_COMP_OBJECT_TABLE) as usize).wrapping_add(read_i32(c) as usize * 4)) != 0;
        if squad < 16 && with_nation(nation) {
            edi /= 2;
        } else if squad < 20 && with_nation(nation) {
            let fin = exe::financetable_get_club_finance(read_i32(G_FINANCE_TABLE) as usize, club);
            if fin != 0 {
                match exe::finance_get_wealth_band(fin) as i8 {
                    -2 => edi /= 2,
                    -1 => edi = ftol(edi as f64 * read_f64(rdata::F64_0_6666666667)),
                    _ => {}
                }
            }
        } else {
            let nation = (club.division().addr() as i32) as usize;
            if with_nation(nation) {
                let t2 = ftol(read_i16(nation + competition::REPUTATION) as i32 as f64 * read_f64(rdata::F64_1_35) + read_f64(rdata::F64_20)) as u8;
                let foul = (squad as u8).wrapping_sub(t2) as i8;
                if foul < 0 {
                    let v = if foul > -10 { foul as i32 } else { -10 };
                    edi = ftol((v as f64 * read_f64(rdata::F64_0_05) + read_f64(rdata::F64_1)) * edi as f64);
                }
            }
            let fin = exe::financetable_get_club_finance(read_i32(G_FINANCE_TABLE) as usize, club);
            if fin != 0 {
                let v = edi as f64;
                match exe::finance_get_wealth_band(fin) as i8 {
                    -2 => {
                        let (x, y) = (v * read_f64(rdata::F64_0_9090909091), edi.wrapping_sub(1000) as f64);
                        edi = ftol(if x < y { x } else { y });
                    }
                    -1 => {
                        let (x, y) = (v * read_f64(rdata::F64_0_9523809524), edi.wrapping_sub(500) as f64);
                        edi = ftol(if x < y { x } else { y });
                    }
                    1 => {
                        let (x, y) = (v * read_f64(rdata::F64_1_0125), edi.wrapping_add(125) as f64);
                        edi = ftol(if x > y { x } else { y });
                    }
                    2 => {
                        covered!("cpu_13 rich club");
                        let (x, y) = (v * read_f64(rdata::F64_1_025), edi.wrapping_add(250) as f64); // cpu13: o rico;
                        edi = ftol(if x > y { x } else { y });
                    }
                    _ => {}
                }
            }
        }
    }
    if edi < 500 {
        edi = 500;
    }
    if !base.is_null() {
        *base = esi;
    }
    edi
}

/// match entry i (0x29 bytes) of the tracked player's ring of 10, or 0 past the count
/// Original: `player_search_slot_get_match_entry` (0x7bd830, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_search_slot_get_match_entry(this: usize, i: u32) -> usize {
    let i = i as u8 as i8;
    if i >= read_i8(this + scouted_player_slot::HISTORY_COUNT) {
        return 0;
    }
    let mut k = read_i8(this + scouted_player_slot::HISTORY_START) as i32 + i as i32;
    if k >= 10 {
        k -= 10;
    }
    (this as isize + k as isize * 0x29 + 6) as usize
}

/// the sum of the goals of the matches stored in the ring
/// Original: `player_search_slot_sum_goals` (0x7bd870, player_search.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn player_search_slot_sum_goals(this: usize) -> u16 {
    let n = *((this + scouted_player_slot::HISTORY_COUNT) as *const i8);
    let mut k = *((this + scouted_player_slot::HISTORY_START) as *const u8);
    let mut s: u16 = 0;
    for _ in 0..n.max(0) {
        let g = *((this as isize + (k as i8) as isize * 0x29 + 0x16) as *const i8);
        s = s.wrapping_add(g as i16 as u16);
        k = k.wrapping_add(1);
        if k == 10 {
            k = 0;
        }
    }
    s
}

/// `PLAYER_SEARCH::get_scout`: returns the search's scout: the index at `player_search_fields::SCOUT_ID` (> −1) in the
/// people vector `G_STAFF_TABLE` (`staff::SIZE` bytes), if it still matches the stored names and date
/// (`exe::database_staff_matches_names` with `player_search_fields::SCOUT_NAME_REF`, `SCOUT_NAME_REF` + 4,
/// `SCOUT_NAME_REF` + 8 and the date at `SCOUT_NAME_REF` + 0x10); otherwise 0.
/// Original: `PLAYER_SEARCH::get_scout` (0x7ae950, player_search.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn get_scout(this: usize) -> usize {
    let i = read_u32(this + player_search_fields::SCOUT_ID) as i32;
    if i <= -1 {
        return 0;
    }
    let person = (read_u32(G_STAFF_TABLE) as usize).wrapping_add((i as usize).wrapping_mul(staff::SIZE));
    if exe::database_staff_matches_names(person, read_u32(this + player_search_fields::SCOUT_NAME_REF), read_u32(this + player_search_fields::SCOUT_NAME_REF + 4), read_u32(this + player_search_fields::SCOUT_NAME_REF + 8), this + player_search_fields::SCOUT_NAME_REF + player_search_fields::SCOUT_NAME_REF + 0x10) == 0 {
        return 0; // the slot changed person
    }
    person
}

/// Rival club's manager (+0xcf) passes the draws: random(+0x5c) == 0 and random(+0x57) > 5.
pub(crate) unsafe fn rival_manager_passes_draws(c: Club) -> bool {
    friendly_random(read_i8((c.manager().addr() as u32) as usize + staff::SPORTSMANSHIP) as i32) == 0
        && friendly_random(read_i8((c.manager().addr() as u32) as usize + staff::AMBITION) as i32) > 5
}

// 0x53e990 only reads: compare the value
compare_value!(compare_get_scout, get_scout, IDX_GET_SCOUT, () -> usize);

/// stores the player search slot (0 to 9)
/// Original: `PLAYER_SEARCH::set_slot_index` (0x7ae640, player_search.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn set_slot_index(search: usize, slot: i8) -> u32 {
    if !(0..=9).contains(&slot) {
        return original_fn::<unsafe extern "thiscall" fn(usize, i8) -> u32>(IDX_SET_SLOT_INDEX)(search, slot);
    }
    write_i8(search + 4, slot);
    1
}

/// stores the player search list type (1 to 4)
/// Original: `PLAYER_SEARCH::set_list_type` (0x7ae6e0, player_search.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn set_list_type(search: usize, kind: i8) -> u32 {
    if !(1..=4).contains(&kind) {
        return original_fn::<unsafe extern "thiscall" fn(usize, i8) -> u32>(IDX_SET_LIST_TYPE)(search, kind);
    }
    write_i8(search + player_search_fields::LIST_TYPE, kind);
    1
}

/// `PLAYER_SEARCH::set_scout(scout)`: sets a new scout. If the scout changes (the current one through `get_scout`), it
/// stores his ids at `player_search_fields::SCOUT_NAME_REF` (`exe::fill_staff_name_ref`) or, without a scout, the index
/// `player_search_fields::SCOUT_ID` = −1; and the nation (`player_search_fields::ASSIGNED_NATION`), region
/// (`player_search_fields::ASSIGNED_REGION`) and competition (`player_search_fields::ASSIGNED_COMP`) assignments go
/// back to −1. Returns 1.
/// Original: `PLAYER_SEARCH::set_scout` (0x7ae8a0, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn set_scout(this: usize, scout: usize) -> u32 {
    if scout == get_scout(this) {
        return 1; // o mesmo olheiro
    }
    if scout != 0 {
        exe::fill_staff_name_ref(scout, this + player_search_fields::SCOUT_NAME_REF);
    } else {
        write_u32(this + player_search_fields::SCOUT_ID, u32::MAX);
    }
    write_u32(this + player_search_fields::ASSIGNED_NATION, u32::MAX);
    write_u8(this + player_search_fields::ASSIGNED_REGION, 0xff);
    write_u32(this + player_search_fields::ASSIGNED_COMP, u32::MAX);
    1
}

/// stores the human manager id in the player search
/// Original: `PLAYER_SEARCH::set_manager` (0x7ae570, player_search.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn set_manager(search: usize, person: usize) -> u32 {
    if person == 0 || read_i32(person) < read_i32(G_STAFF_COUNT) - 0x10 {
        return original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_SET_MANAGER)(search, person);
    }
    write_i32(search, read_i32(person));
    1
}

/// `PLAYER_SEARCH::get_scout_assignment(club, nation, region, comp, base, opponent)`: with the scout checked, if any
/// assignment is set (club `player_search_fields::ASSIGNED_CLUB`, nation `player_search_fields::ASSIGNED_NATION`,
/// region `player_search_fields::ASSIGNED_REGION` byte, competition `player_search_fields::ASSIGNED_COMP` above −1;
/// base `player_search_fields::ASSIGNED_BASE`, opponent `player_search_fields::ASSIGNED_OPPONENT` non-null), copies the
/// six to the outputs and returns 1; none: 0. A scout that does not check out: the original routine ("Error" box and
/// 0).
/// Original: `PLAYER_SEARCH::get_scout_assignment` (0x7aefd0, player_search.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn get_scout_assignment(this: usize, club: *mut u32, nation: *mut u32, region: *mut u8, comp: *mut u32, base: *mut u32, opponent: *mut u32) -> u32 {
    if check_search_scout(this).is_none() {
        return original_fn::<unsafe extern "thiscall" fn(usize, *mut u32, *mut u32, *mut u8, *mut u32, *mut u32, *mut u32) -> u32>(IDX_GET_SCOUT_ASSIGNMENT)(this, club, nation, region, comp, base, opponent); // message box: original only
    }
    let marked = read_usize(this + player_search_fields::ASSIGNED_CLUB) as i32 > -1
        || read_usize(this + player_search_fields::ASSIGNED_NATION) as i32 > -1
        || read_i8(this + player_search_fields::ASSIGNED_REGION) > -1
        || read_usize(this + player_search_fields::ASSIGNED_COMP) as i32 > -1 // the competition
        || read_usize(this + player_search_fields::ASSIGNED_BASE) != 0
        || read_usize(this + player_search_fields::ASSIGNED_OPPONENT) != 0;
    if !marked {
        return 0;
    }
    club.write_unaligned(read_usize(this + player_search_fields::ASSIGNED_CLUB) as u32);
    nation.write_unaligned(read_usize(this + player_search_fields::ASSIGNED_NATION) as u32);
    *region = read_u8(this + player_search_fields::ASSIGNED_REGION);
    comp.write_unaligned(read_usize(this + player_search_fields::ASSIGNED_COMP) as u32);
    base.write_unaligned(read_usize(this + player_search_fields::ASSIGNED_BASE) as u32);
    opponent.write_unaligned(read_usize(this + player_search_fields::ASSIGNED_OPPONENT) as u32);
    1
}

/// `PLAYER_SEARCH::scout_covers_nation(nation)`: tells whether the scout search (type `player_search_fields::LIST_TYPE`
/// = 4) with the scout checked (index `player_search_fields::SCOUT_ID` > −1 and `exe::database_staff_matches_names`
/// with the names `player_search_fields::SCOUT_NAME_REF`..`SCOUT_NAME_REF` + 8 and the date `SCOUT_NAME_REF` + 0x10)
/// and with a club (`staff::CLUB_JOB`) covers `nation`. With an assignment set
/// (`exe::player_search_get_scout_assignment`, which copies the assignments
/// `player_search_fields::ASSIGNED_CLUB`..`player_search_fields::ASSIGNED_OPPONENT` onto themselves): the nation of the
/// assignment's club (`club::NATION` of club `player_search_fields::ASSIGNED_CLUB`), the assignment's nation
/// (`player_search_fields::ASSIGNED_NATION` = id +0 of the nation), the region
/// (`player_search_fields::ASSIGNED_REGION`, signed byte, = `actual_region()` of the nation), or with the base
/// (`player_search_fields::ASSIGNED_BASE`) the same region. Without an assignment: both nations with
/// `group_membership()` = `nation_group::EEC`, the same region (`actual_region()`) as the club's nation, the nation not
/// foreign to the scout (`database_is_staff_foreign` with 1) or the club's scouts covering the nation
/// (`exe::scout_manager_can_club_scout_nation` of `G_SCOUT_MANAGER`). Returns 1 or 0.
/// Original: `PLAYER_SEARCH::scout_covers_nation` (0x7b7490, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn scout_covers_nation(this: usize, nation: usize) -> u32 {
    let nation = Nation(nation);
    let mut person = 0usize;
    let i = read_usize(this + player_search_fields::SCOUT_ID) as i32;
    if i > -1 {
        let p = read_usize(G_STAFF_TABLE).wrapping_add((i as usize).wrapping_mul(staff::SIZE));
        if exe::database_staff_matches_names(p, read_usize(this + player_search_fields::SCOUT_NAME_REF) as u32, read_usize(this + player_search_fields::SCOUT_NAME_REF + 4) as u32, read_usize(this + player_search_fields::SCOUT_NAME_REF + 8) as u32, this + player_search_fields::SCOUT_NAME_REF + player_search_fields::SCOUT_NAME_REF + 0x10) != 0 {
            person = read_usize(G_STAFF_TABLE).wrapping_add(read_usize(this + player_search_fields::SCOUT_ID).wrapping_mul(staff::SIZE));
        }
    }
    if read_u8(this + player_search_fields::LIST_TYPE) != 4 || person == 0 || nation.is_null() {
        return 0;
    }
    let club = Club(read_usize(person + staff::CLUB_JOB));
    if club.is_null() {
        return 0;
    }
    if exe::player_search_get_scout_assignment(this, this + player_search_fields::ASSIGNED_CLUB, this + player_search_fields::ASSIGNED_NATION, this + player_search_fields::ASSIGNED_REGION, this + player_search_fields::ASSIGNED_COMP, this + player_search_fields::ASSIGNED_BASE, this + player_search_fields::ASSIGNED_OPPONENT) != 0 {
        let c = read_usize(this + player_search_fields::ASSIGNED_CLUB) as i32;
        if c > -1 && read_usize(read_usize(G_CLUB_TABLE).wrapping_add((c as usize).wrapping_mul(club::SIZE)) + club::NATION) == nation.addr() {
            return 1;
        }
        let n = read_usize(this + player_search_fields::ASSIGNED_NATION) as i32;
        if n > -1 && read_usize(nation.addr()) as i32 == n {
            return 1;
        }
        let r = read_u8(this + player_search_fields::ASSIGNED_REGION);
        if (r as i8) > -1 && nation.actual_region() == r {
            return 1;
        }
        // the original compares the same byte again when there is a base
        if read_usize(this + player_search_fields::ASSIGNED_BASE) != 0 && nation.actual_region() == r {
            return 1;
        }
        return 0;
    }
    let nc = club.nation();
    if nc.group_membership() == nation_group::EEC && nation.group_membership() == nation_group::EEC {
        return 1;
    }
    if nc.actual_region() == nation.actual_region() {
        covered!("cpn_7 same region");
        return 1; // the same region as the club’s nation
    }
    if exe::database_is_staff_foreign(person, nation, 1) == 0 {
        covered!("cpn_7 scout nation");
        return 1; // the nation is not foreign for the scout
    }
    (exe::scout_manager_can_club_scout_nation(read_usize(G_SCOUT_MANAGER), nation, club) != 0) as u32
}

/// The scout's working day for a human manager's search list (list type 4).
///
/// `PLAYER_SEARCH::run_scout_day()`, called by the scouts' day (`scout_manager.rs`) for each of the human managers'
/// lists. 0 when the list is not of type 4, without a scout (`player_search_fields::SCOUT_ID`) whose name still matches
/// (`exe::database_staff_matches_names`) or without any assignment (nation, region, competition, base, opposition). 1
/// without doing anything until the day of `player_search_fields::SCOUTING_END_DATE`. On that day: the first day
/// (`SCOUT_DAY_REPORTS_DONE` 0) is the news 0x1389 (slot, the scout and the four assignment fields). Then: the days of
/// the assignment are 1 (competition or opposition) or 8; the results are tidied (0x7b1520); each result shows the
/// player to the manager's fog of war (`G_ATTRIBUTE_MASKING_ENABLED`) and stays only when `scout_day_keeps` (otherwise
/// the last one takes its place); the kept ones with bit 0 of `search_result::FLAGS` are the flagged; sorted (qsort with
/// 0x7bce50), or the array freed when empty. How many to report today: before the last day (50 + 75..124)% × results /
/// (days × 100), on the last day all the flagged; at least 1 and at most the flagged. Each: a random flagged result
/// (`exe::utils_random` of the count until one with the bit), `scout_day_report`, and every other flagged result of the
/// same club right after it (even past the number). On the last day the summary (`scout_day_final_report`); halfway
/// (days / 2) the news 0x138a with the count, 0 and the six assignment fields. In the end the next working day: two
/// days after `SCOUT_DAY_COMPETITION_DATE` for a competition, otherwise in 2..8 days (`exe::utils_random`(7) + 2); one
/// more day done; 1.
/// Original: `PLAYER_SEARCH::run_scout_day` (0x7b3e20, player_search.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn run_scout_day(this: usize) -> u32 {
    let mut run = ScoutDayRun { dry: false, news: Vec::new(), knowledge: Vec::new(), reassigned: false };
    scout_day(this, &mut run)
}

/// Comparer of `run_scout_day` (comparison mode: see the header of motor.rs), as a dry run (model
/// `compare_post_recovery_news`).
///
/// The copy runs first from the state of the moment as a dry run: on a copy of the result array (allocated by the game's
/// malloc, which the routine may free), keeping the news items instead of delivering them, saving each fog of war
/// record before it changes and without restarting or ending the assignment. Then the PLAYER_SEARCH object, the
/// records, the random generator and `G_CONTRACT_LOOKUP_RESULT` go back and the original runs. Compared: the return;
/// each news item the original delivered into the manager's inbox ring (kind and data) against the dry run's, in order;
/// the fog of war records; and, unless the assignment was restarted or ended, the object (all but the array pointer),
/// the result array, the generator and the contract lookup.
pub(crate) unsafe extern "thiscall" fn compare_run_scout_day(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_RUN_SCOUT_DAY);
    let mut regions: Vec<(usize, usize)> = Vec::from(crate::rng::STATE_REGIONS);
    regions.push((G_CONTRACT_LOOKUP_RESULT, 4));
    regions.push((this, SCOUT_DAY_OBJECT_SIZE));
    let before = crate::comparison::MemorySnapshot::read(&regions);
    let results = read_usize(this + player_search_fields::RESULTS);
    if results != 0 {
        let n = read_i32(this + player_search_fields::RESULT_COUNT).max(1) as usize * SCOUT_DAY_RESULT_SIZE;
        let copy = exe::crt_malloc(n as u32);
        core::ptr::copy_nonoverlapping(results as *const u8, copy as *mut u8, n);
        write_usize(this + player_search_fields::RESULTS, copy);
    }
    let mut run = ScoutDayRun { dry: true, news: Vec::new(), knowledge: Vec::new(), reassigned: false };
    let rd = crate::rng::pause_trace(|| crate::rng::without_counting(|| scout_day(this, &mut run)));
    let dry_state = crate::comparison::MemorySnapshot::read(&regions);
    let dry_results: Vec<u8> = {
        let a = read_usize(this + player_search_fields::RESULTS);
        let n = read_i32(this + player_search_fields::RESULT_COUNT).max(0) as usize * SCOUT_DAY_RESULT_SIZE;
        let v = if a != 0 { core::slice::from_raw_parts(a as *const u8, n).to_vec() } else { Vec::new() };
        if a != 0 {
            exe::crt_free(a);
        }
        v
    };
    let dry_knowledge: Vec<[u8; 9]> = run.knowledge.iter().map(|(a, _)| {
        let mut b = [0u8; 9];
        core::ptr::copy_nonoverlapping(*a as *const u8, b.as_mut_ptr(), 9);
        b
    }).collect();
    for (a, b) in run.knowledge.iter().rev() {
        core::ptr::copy_nonoverlapping(b.as_ptr(), *a as *mut u8, 9);
    }
    before.write_back();
    let news = read_usize(G_NEWS);
    let manager = read_i32(this + SCOUT_DAY_OWNER);
    let idx = manager.wrapping_sub(read_i32(G_STAFF_COUNT)).wrapping_add(0x10);
    let inbox = if idx >= 0 && news != 0 { read_usize(news + news_fields::HUMAN_INBOXES) + idx as usize * 12 } else { 0 };
    let next_before = if inbox != 0 && read_i32(inbox) != -1 { Some(read_i32(inbox + 4)) } else { None };
    let r = o(this);
    let mut wrong: Vec<String> = Vec::new();
    if r != rd {
        wrong.push(format!("returned {} x {}", r, rd));
    }
    if !run.news.is_empty() {
        if inbox == 0 || read_i32(inbox) == -1 {
            wrong.push(format!("{} news items expected, no inbox", run.news.len()));
        } else {
            let start = read_i32(inbox);
            let mut slot = next_before.unwrap_or(start);
            for (k, expected) in run.news.iter().enumerate() {
                let item = read_usize(news).wrapping_add((slot as usize).wrapping_mul(NEWS_NEWS_RECORD_SIZE));
                let got = core::slice::from_raw_parts(item as *const u8, 0xcd);
                if got[0..4] != expected[0..4] || got[5..] != expected[5..] {
                    let field = (5..0xcd).find(|&j| got[j] != expected[j]).map(|j| (j - 5) / 4);
                    wrong.push(format!("news {} kind {:#x} x {:#x}, first different field {:?}", k, read_u32(item), u32::from_le_bytes([expected[0], expected[1], expected[2], expected[3]]), field));
                }
                slot += 1;
                if slot == start + 0x64 {
                    slot = start;
                }
            }
        }
    }
    for (k, (a, _)) in run.knowledge.iter().enumerate() {
        if core::slice::from_raw_parts(*a as *const u8, 9) != dry_knowledge[k] {
            wrong.push(format!("fog of war record {:#x}", a));
        }
    }
    if !run.reassigned {
        let after = crate::comparison::MemorySnapshot::read(&regions);
        let pointer = this + player_search_fields::RESULTS;
        for ((a, o), (_, d)) in after.0.iter().zip(dry_state.0.iter()) {
            let differs = (0..o.len()).any(|j| o[j] != d[j] && !(*a == this && (pointer - this..pointer - this + 4).contains(&j)));
            if differs {
                wrong.push(format!("region {:#x}", a));
            }
        }
        let a = read_usize(pointer);
        let n = read_i32(this + player_search_fields::RESULT_COUNT).max(0) as usize * SCOUT_DAY_RESULT_SIZE;
        let got: Vec<u8> = if a != 0 { core::slice::from_raw_parts(a as *const u8, n).to_vec() } else { Vec::new() };
        if got != dry_results {
            wrong.push("the result array".into());
        }
    }
    SCOREBOARD.record(wrong.is_empty(), || format!("run_scout_day(search {:#x}, day {}) {:?}", this, read_i8(this + SCOUT_DAY_REPORTS_DONE), wrong));
    r
}

/// Whether result `r` stays in the scout's list: the scout has a club and the player a player sheet; with the
/// opposition flag, always; otherwise the player's nation (that of his club, or his own) has to be the assigned nation
/// and region; for the base region only players under 20 without a club, from the region of the scout club's nation
/// or worth more than 40000 (+0x25); from the scout club's nation, only those below 4000 of reputation for the scout
/// (`exe::database_get_staff_reputation_for_viewer`); never a player of the scout's own club (`scout_day_contract_club`)
/// nor one about to retire (`exe::player_regen_get_retirement_status`).
pub(crate) unsafe fn scout_day_keeps(this: usize, r: usize, player: Staff, scout: Staff) -> bool {
    let mut nation = Nation(0);
    let club = player.club_job();
    if !club.is_null() {
        nation = club.nation();
    }
    if nation.is_null() {
        nation = player.nation();
    }
    let scout_club = scout.club_job();
    if scout_club.is_null() || player.player().is_null() {
        return false;
    }
    if read_u32(this + player_search_fields::ASSIGNED_OPPONENT) != 0 {
        return true;
    }
    let assigned = read_i32(this + player_search_fields::ASSIGNED_NATION);
    if assigned > -1 && !nation.is_null() && read_i32(nation.addr()) != assigned {
        return false;
    }
    let region = read_i8(this + player_search_fields::ASSIGNED_REGION);
    if region > -1 && !nation.is_null() && nation.actual_region() as i8 != region {
        return false;
    }
    if read_u32(this + player_search_fields::ASSIGNED_BASE) != 0 {
        if player.age() as i8 >= 20 {
            return false;
        }
        let same_region = !nation.is_null() && nation.actual_region() == scout_club.nation().actual_region();
        if !same_region && read_i32(r + search_result::POTENTIAL_WORTH) <= 40000 {
            return false;
        }
        if !player.club_job().is_null() {
            return false;
        }
    }
    if nation == scout.club_job().nation() && exe::database_get_staff_reputation_for_viewer(player, scout, 0) >= 4000 {
        return false;
    }
    let club = scout_day_contract_club(player);
    if club == scout.club_job() {
        return false;
    }
    exe::player_regen_get_retirement_status(read_usize(G_PLAYER_REGEN), player) == 0
}

/// One player reported (results `r` with bit 0 of `search_result::FLAGS`): the result is dated today and loses the bit;
/// one fewer to report, one more reported. The work permit for the scout's club (`exe::transfer_manager_player_needs_work_permit`
/// and, when needed, `exe::transfer_manager_is_work_permit_granted` in the club nation). Without the opposition flag,
/// a player graded 4 or more (now or potential, +0x29/+0x2a) gets the report news 0x138b in `item`: slot, the scout,
/// age, positions, the player, his club id (−1 none), the two grades, the assignment (nation, region, competition,
/// base), three zeros, the work permit (1 and the answer when needed; otherwise 2 for a player of membership group 2
/// by his second nation when the scout club's region is 14, else 0, and 0), the two words of 0x7bd9d0, 0x420e9 and the
/// player's strength flags (`exe::staff_get_player_strength_flags`); delivered to the manager. `SCOUT_DAY_REPORT_MARK`
/// is cleared.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn scout_day_report(this: usize, run: &mut ScoutDayRun, r: usize, player: Staff, club: Club, scout: Staff, manager: Staff, left: &mut i32, reported: &mut i32) {
    exe::date_operator_3d(r + search_result::LAST_UPDATE_DATE, [0u32; 2].as_mut_ptr() as usize, G_CURRENT_DATE);
    write_u8(r + search_result::FLAGS, read_u8(r + search_result::FLAGS) & 0xfe);
    *left -= 1; // gra_26 one fewer to report
    *reported += 1;
    let scout_club = scout.club_job();
    let needed = exe::transfer_manager_player_needs_work_permit(read_usize(G_TRANSFER_MANAGER), player, scout_club, 1);
    let granted = if needed == 0 { 1 } else { (exe::transfer_manager_is_work_permit_granted(read_usize(G_TRANSFER_MANAGER), player, scout_club.nation(), 0, 0, 1) != 0) as u32 };
    if read_u32(this + player_search_fields::ASSIGNED_OPPONENT) == 0 {
        let (now, potential) = (read_i8(r + search_result::CURRENT_GRADE), read_i8(r + search_result::POTENTIAL_GRADE));
        if (granted == 0 && now >= 5) || potential >= 5 || now >= 4 || potential >= 4 {
            covered!("gra_26 player report");
            let mut item = [0u8; 0x100];
            let it = item.as_mut_ptr() as usize;
            exe::new_newsitem(it, 0x138b, 0);
            let mut n: u8 = 0;
            let age = player.age() as i8;
            let positions = exe::formation_get_position_mask(player.player()) as i16;
            let mut name = [0u8; 0x20];
            exe::fill_staff_name_ref(player, name.as_mut_ptr() as usize);
            let club_id = if club.is_null() { -1 } else { read_i32(club.addr()) };
            let slot = |n: &mut u8, v: u32| {
                exe::newsitem_set_slot(it, *n as i8, v);
                *n = n.wrapping_add(1);
            };
            slot(&mut n, read_i8(this + SCOUT_DAY_SLOT) as i32 as u32);
            exe::write_staff_name_ref_to_news(this + player_search_fields::SCOUT_NAME_REF, it, &mut n);
            slot(&mut n, age as i32 as u32);
            slot(&mut n, positions as i32 as u32);
            exe::write_staff_name_ref_to_news(name.as_ptr() as usize, it, &mut n);
            slot(&mut n, club_id as u32);
            slot(&mut n, now as i32 as u32);
            slot(&mut n, potential as i32 as u32);
            slot(&mut n, read_u32(this + player_search_fields::ASSIGNED_NATION));
            slot(&mut n, read_i8(this + player_search_fields::ASSIGNED_REGION) as i32 as u32);
            slot(&mut n, read_u32(this + player_search_fields::ASSIGNED_COMP));
            slot(&mut n, read_u32(this + player_search_fields::ASSIGNED_BASE));
            slot(&mut n, 0);
            slot(&mut n, 0);
            slot(&mut n, 0);
            if needed != 0 {
                slot(&mut n, 1);
                slot(&mut n, granted);
            } else {
                let second = player.second_nation();
                let group2 = player.nation().group_membership() != 2 && !second.is_null() && second.group_membership() == 2 && scout_club.nation().actual_region() == 0xe;
                slot(&mut n, if group2 { 2 } else { 0 });
                slot(&mut n, 0);
            }
            let mut words = [0i16; 2];
            exe::player_search_assess_player_traits(player, scout, words.as_mut_ptr().add(1), words.as_mut_ptr());
            slot(&mut n, words[1] as i32 as u32);
            slot(&mut n, words[0] as i32 as u32);
            slot(&mut n, 0x420e9);
            // the index byte is taken before the strength flags are asked (the original bumps it first; nothing reads it after)
            exe::newsitem_set_slot(it, n as i8, exe::staff_get_player_strength_flags(player, club));
            run.deliver(it, manager);
        }
    }
    write_u32(this + SCOUT_DAY_REPORT_MARK, 0);
}

/// The last day of the assignment: the summary news 0x138a (slot, the scout, players reported, 1, the assignment's six
/// fields and the target club); with a target club its best players (`scout_day_best_players`) and, when the manager
/// has a club, fifteen answers about the target club (eleven Database.cpp questions 0x549100..0x5493c0, the manager's
/// club id, the target's reputation, 0x549a30 between the two, byte +4 of its club state row); otherwise fourteen zeros.
/// Delivered when there are results (and, with the opposition flag, a target club); otherwise the scout starts the same
/// assignment again (`exe::player_search_start_scout_assignment`); without the opposition flag the assignment then
/// ends (0x7aee80). `None`: out of memory, the day ends with 0.
pub(crate) unsafe fn scout_day_final_report(this: usize, run: &mut ScoutDayRun, manager: Staff, own: Club, reported: i32, permit_club: usize) -> Option<()> {
    covered!("gra_26 final report");
    let mut item = [0u8; 0x100];
    let it = item.as_mut_ptr() as usize;
    exe::new_newsitem(it, 0x138a, 0);
    exe::newsitem_set_slot(it, 0, read_i8(this + SCOUT_DAY_SLOT) as i32 as u32);
    let mut n: u8 = 1;
    exe::write_staff_name_ref_to_news(this + player_search_fields::SCOUT_NAME_REF, it, &mut n);
    let opponent = read_u32(this + player_search_fields::ASSIGNED_OPPONENT);
    for v in [
        reported as u32,
        1,
        read_u32(this + player_search_fields::ASSIGNED_NATION),
        read_i8(this + player_search_fields::ASSIGNED_REGION) as i32 as u32,
        read_u32(this + player_search_fields::ASSIGNED_COMP),
        read_u32(this + player_search_fields::ASSIGNED_BASE),
        opponent,
        read_u32(this + SCOUT_DAY_TARGET_CLUB),
    ] {
        exe::newsitem_set_slot(it, n as i8, v);
        n = n.wrapping_add(1);
    }
    let mut target = Club(0);
    let target_id = read_i32(this + SCOUT_DAY_TARGET_CLUB);
    if target_id != -1 {
        target = club_at(target_id as isize);
        // the club the work permit is asked for is whatever the original left in [esp+0x30]: the club of the last
        // player reported today, or (with nobody reported) the count of flagged results, 0 then
        scout_day_best_players(this, it, &mut n, permit_club)?;
    }
    if target_id != -1 && !own.is_null() {
        covered!("gra_26 target club answers");
        let q = |a: usize| -> u32 {
            let f: unsafe extern "C" fn(usize) -> u8 = core::mem::transmute(a);
            f(target.addr()) as i8 as i32 as u32
        };
        let mut answers = [0u32; 15];
        for (k, a) in [0x549100usize, 0x5492c0, 0x549200, 0x549470, 0x5495b0, 0x5494d0, 0x549690, 0x549770, 0x549940, 0x549850, 0x5493c0].iter().enumerate() {
            answers[k] = q(*a);
        }
        answers[11] = read_u32(own.addr());
        answers[12] = target.reputation() as i32 as u32;
        answers[13] = exe::club_squad_strength_band(target, own) as i8 as i32 as u32;
        answers[14] = read_i8(read_usize(G_CLUB_STATE_TABLE).wrapping_add((read_i32(target.addr()) as usize).wrapping_mul(6)) + 4) as i32 as u32;
        for v in answers {
            exe::newsitem_set_slot(it, n as i8, v);
            n = n.wrapping_add(1);
        }
    } else {
        for _ in 0..14 {
            exe::newsitem_set_slot(it, n as i8, 0);
            n = n.wrapping_add(1);
        }
    }
    if (opponent == 0 || !target.is_null()) && read_i32(this + player_search_fields::RESULT_COUNT) != 0 {
        run.deliver(it, manager);
    } else if run.dry {
        run.reassigned = true;
    } else {
        covered!("gra_26 assignment started again");
        exe::player_search_start_scout_assignment(
            this,
            read_u32(this + player_search_fields::ASSIGNED_NATION),
            read_u8(this + player_search_fields::ASSIGNED_REGION) as u32,
            read_u32(this + player_search_fields::ASSIGNED_COMP),
            read_u32(this + player_search_fields::ASSIGNED_BASE),
            opponent,
        );
    }
    if read_u32(this + player_search_fields::ASSIGNED_OPPONENT) == 0 {
        if run.dry {
            run.reassigned = true;
        } else {
            exe::player_search_clear_scout_assignment(this);
        }
    }
    Some(())
}

/// The working day itself (`run_scout_day`), for the game or as the comparer's dry run.
pub(crate) unsafe fn scout_day(this: usize, run: &mut ScoutDayRun) -> u32 {
    if read_u8(this + player_search_fields::LIST_TYPE) != 4 {
        return 0;
    }
    let scout_id = read_i32(this + player_search_fields::SCOUT_ID);
    if scout_id <= -1 {
        return 0;
    }
    let scout = staff_at(scout_id as isize);
    if exe::database_staff_matches_names(scout, read_u32(this + player_search_fields::SCOUT_NAME_REF), read_u32(this + player_search_fields::SCOUT_NAME_REF + 4), read_u32(this + player_search_fields::SCOUT_NAME_REF + 8), this + player_search_fields::SCOUT_NAME_REF + 0x10) == 0 || scout.is_null() {
        return 0;
    }
    if read_i32(this + player_search_fields::ASSIGNED_NATION) == -1
        && read_u8(this + player_search_fields::ASSIGNED_REGION) == 0xff
        && read_i32(this + player_search_fields::ASSIGNED_COMP) == -1
        && read_u32(this + player_search_fields::ASSIGNED_BASE) == 0
        && read_u32(this + player_search_fields::ASSIGNED_OPPONENT) == 0
    {
        return 0;
    }
    let manager = staff_at(read_i32(this + SCOUT_DAY_OWNER) as isize);
    let own = manager.club_job();
    if read_u16(this + player_search_fields::SCOUTING_END_YEAR) != read_u16(G_CURRENT_DATE_YEAR) || read_u16(this + player_search_fields::SCOUTING_END_DATE) != read_u16(G_CURRENT_DATE) {
        return 1;
    }
    let done = read_i8(this + SCOUT_DAY_REPORTS_DONE);
    if done == 0 {
        covered!("gra_26 first day");
        let mut item = [0u8; 0x100];
        let it = item.as_mut_ptr() as usize;
        exe::new_newsitem(it, 0x1389, 0);
        exe::newsitem_set_slot(it, 0, read_i8(this + SCOUT_DAY_SLOT) as i32 as u32);
        let mut n: u8 = 1;
        exe::write_staff_name_ref_to_news(this + player_search_fields::SCOUT_NAME_REF, it, &mut n);
        for v in [
            read_u32(this + player_search_fields::ASSIGNED_NATION),
            read_i8(this + player_search_fields::ASSIGNED_REGION) as i32 as u32,
            read_u32(this + player_search_fields::ASSIGNED_COMP),
            read_u32(this + player_search_fields::ASSIGNED_BASE),
        ] {
            exe::newsitem_set_slot(it, n as i8, v);
            n = n.wrapping_add(1);
        }
        run.deliver(it, manager);
        return scout_day_next_day(this);
    }
    let days: i32 = if read_i32(this + player_search_fields::ASSIGNED_COMP) > -1 || read_u32(this + player_search_fields::ASSIGNED_OPPONENT) != 0 { 1 } else { 8 };
    let mut flagged = 0i32;
    // the original's [esp+0x30]: the count of flagged results, then the club of each reported player's run; the final
    // report asks the work permit for it
    let mut permit_club = 0usize;
    exe::player_search_purge_invalid_results(this, 0);
    let count = || read_i32(this + player_search_fields::RESULT_COUNT);
    let result = |j: i32| read_usize(this + player_search_fields::RESULTS).wrapping_add((j as usize).wrapping_mul(SCOUT_DAY_RESULT_SIZE));
    if count() != 0 {
        let mut i = 0;
        while i < count() {
            let r = result(i);
            let player = staff_at(read_i32(r + search_result::STAFF_ID) as isize);
            if read_u8(G_ATTRIBUTE_MASKING_ENABLED) != 0 {
                let map = exe::fog_of_war_get_manager_map(read_usize(G_FOG_OF_WAR), manager);
                if map != 0 {
                    run.raise_knowledge(map, player, scout);
                }
            }
            if scout_day_keeps(this, r, player, scout) {
                if read_u8(r + search_result::FLAGS) & 1 != 0 {
                    flagged += 1;
                    permit_club = permit_club.wrapping_add(1);
                }
            } else {
                covered!("gra_26 result dropped");
                scout_day_remove_result(this, r);
                i -= 1;
            }
            i += 1;
        }
        if count() != 0 {
            exe::crt_qsort(read_usize(this + player_search_fields::RESULTS), count() as u32, SCOUT_DAY_RESULT_SIZE as u32, 0x7bce50);
        } else {
            exe::crt_free(read_usize(this + player_search_fields::RESULTS));
            write_usize(this + player_search_fields::RESULTS, 0);
            write_u32(this + SCOUT_DAY_RESULT_CAPACITY, 0);
        }
    }
    let wanted = if (done as i32) < days {
        (exe::utils_random(50) + 0x4b).wrapping_mul(count()) / (days * 100) // gra_26 how many today
    } else {
        flagged
    };
    let mut left = if wanted.max(1) >= flagged {
        flagged
    } else if wanted <= 1 {
        1
    } else {
        wanted
    };
    let mut reported = count() - flagged;
    while left > 0 {
        let (r, player, club) = loop {
            let r = result(exe::utils_random(count()));
            let player = staff_at(read_i32(r + search_result::STAFF_ID) as isize);
            let club = scout_day_contract_club(player);
            if read_u8(r + search_result::FLAGS) & 1 != 0 {
                break (r, player, club);
            }
        };
        scout_day_report(this, run, r, player, club, scout, manager, &mut left, &mut reported);
        let same = scout_day_contract_club(staff_at(read_i32(r + search_result::STAFF_ID) as isize));
        permit_club = same.addr();
        if same.is_null() {
            continue;
        }
        let mut j = 0;
        while j < count() {
            let rj = result(j);
            if scout_day_contract_club(staff_at(read_i32(rj + search_result::STAFF_ID) as isize)).addr() == same.addr() {
                let pj = staff_at(read_i32(rj + search_result::STAFF_ID) as isize);
                let cj = scout_day_contract_club(pj);
                if read_u8(rj + search_result::FLAGS) & 1 != 0 {
                    covered!("gra_26 same club reported");
                    scout_day_report(this, run, rj, pj, cj, scout, manager, &mut left, &mut reported);
                }
            }
            j += 1;
        }
    }
    if done as i32 == days {
        if scout_day_final_report(this, run, manager, own, reported, permit_club).is_none() {
            return 0;
        }
    } else if done as i32 == days / 2 {
        covered!("gra_26 halfway news");
        let mut item = [0u8; 0x100];
        let it = item.as_mut_ptr() as usize;
        exe::new_newsitem(it, 0x138a, 0);
        exe::newsitem_set_slot(it, 0, read_i8(this + SCOUT_DAY_SLOT) as i32 as u32);
        let mut n: u8 = 1;
        exe::write_staff_name_ref_to_news(this + player_search_fields::SCOUT_NAME_REF, it, &mut n);
        for v in [
            reported as u32,
            0,
            read_u32(this + player_search_fields::ASSIGNED_NATION),
            read_i8(this + player_search_fields::ASSIGNED_REGION) as i32 as u32,
            read_u32(this + player_search_fields::ASSIGNED_COMP),
            read_u32(this + player_search_fields::ASSIGNED_BASE),
            read_u32(this + player_search_fields::ASSIGNED_OPPONENT),
            read_u32(this + SCOUT_DAY_TARGET_CLUB),
        ] {
            exe::newsitem_set_slot(it, n as i8, v);
            n = n.wrapping_add(1);
        }
        run.deliver(it, manager);
    }
    scout_day_next_day(this)
}

/// The player's club by his contract (`exe::contract_manager_get_contract` on `G_CONTRACT_MANAGER`, the answer kept in
/// `G_CONTRACT_LOOKUP_RESULT`): the club of the contract's `contract::CLUB` id, or null.
pub(crate) unsafe fn scout_day_contract_club(player: Staff) -> Club {
    let c = Contract(exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), player));
    write_usize(G_CONTRACT_LOOKUP_RESULT, c.addr());
    if !c.is_null() { club_at((c.club() as i32) as isize) } else { Club(0) }
}

/// Removes result `r` by copying the last one over it (the two dates by `exe::date_operator_3d`); one result fewer.
pub(crate) unsafe fn scout_day_remove_result(this: usize, r: usize) {
    let n = read_i32(this + player_search_fields::RESULT_COUNT);
    let last = read_usize(this + player_search_fields::RESULTS).wrapping_add(((n - 1) as usize).wrapping_mul(SCOUT_DAY_RESULT_SIZE));
    for off in [0usize, 4, 8, 0xc] {
        write_u32(r + off, read_u32(last + off));
    }
    let mut tmp = [0u32; 2];
    exe::date_operator_3d(r + search_result::NAME_REF_DATE, tmp.as_mut_ptr() as usize, last + search_result::NAME_REF_DATE);
    exe::date_operator_3d(r + search_result::LAST_UPDATE_DATE, tmp.as_mut_ptr() as usize, last + search_result::LAST_UPDATE_DATE);
    write_u8(r + search_result::FLAGS, read_u8(last + search_result::FLAGS));
    write_u32(r + search_result::CURRENT_WORTH, read_u32(last + search_result::CURRENT_WORTH));
    write_u32(r + search_result::POTENTIAL_WORTH, read_u32(last + search_result::POTENTIAL_WORTH));
    for off in 0x29..0x2d {
        write_u8(r + off, read_u8(last + off));
    }
    write_i32(this + player_search_fields::RESULT_COUNT, n - 1);
}

/// The final report's best players of the target club's search: how many there are (only those
/// `scout_day_shortlisted` for `club`), the first two after the sort (qsort with 0x7be640) as seven slots each (+0x21 of
/// the result, 0 when the player's contract happiness is below 25; the player; the first three dwords of the result; the
/// flags of `scout_day_player_flags`; his current ability). Out of memory: the error box (line 0xd72) and the day ends
/// with 0 (`None`).
pub(crate) unsafe fn scout_day_best_players(this: usize, item: usize, n: &mut u8, club: usize) -> Option<()> {
    let count = || read_i32(this + player_search_fields::RESULT_COUNT);
    let result = |j: i32| read_usize(this + player_search_fields::RESULTS).wrapping_add((j as usize).wrapping_mul(SCOUT_DAY_RESULT_SIZE));
    let mut found = 0i32;
    let mut j = 0;
    while j < count() {
        if scout_day_shortlisted(result(j), club) {
            found += 1;
        }
        j += 1;
    }
    let mut shown = found;
    if found != 0 {
        let buf = exe::crt_malloc((found as u32).wrapping_mul(0x1a));
        if buf == 0 {
            show_error_at(0xa701b0, 0xd72);
            return None;
        }
        let mut filled = 0i32;
        let mut j = 0;
        while j < count() && filled < found {
            let r = result(j);
            if scout_day_shortlisted(r, club) {
                let p = staff_at(read_i32(r + search_result::STAFF_ID) as isize);
                let e = buf + filled as usize * 0x1a;
                write_u32(e, read_u32(r + search_result::CURRENT_WORTH));
                let c = Contract(exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), p));
                if !c.is_null() && c.happiness() < 0x19 {
                    write_u32(e, 0);
                }
                write_u32(e + 4, read_u32(r + search_result::STAFF_ID));
                write_u32(e + 8, read_u32(r));
                write_u32(e + report_player_entry::SECOND_NAME_ID, read_u32(r + 4));
                write_u32(e + report_player_entry::COMMON_NAME_ID, read_u32(r + 8));
                write_u16(e + report_player_entry::CURRENT_ABILITY, read_u16(p.player().addr() + player_sheet::CURRENT_ABILITY));
                write_u32(e + report_player_entry::PLAYER_FLAGS, 0);
                let pd = p.player().addr();
                if pd != 0 {
                    covered!("gra_26 best players of the club");
                    write_u32(e + report_player_entry::PLAYER_FLAGS, scout_day_player_flags(p, pd));
                }
                filled += 1;
            }
            j += 1;
        }
        if filled != found {
            show_error_at(0xa701b0, 0xe36);
        }
        exe::crt_qsort(buf, found as u32, 0x1a, 0x7be640);
        if shown > 2 {
            shown = 2;
        }
        exe::newsitem_set_slot(item, *n as i8, shown as u32);
        *n = n.wrapping_add(1);
        let mut k = 0;
        while k < shown && k < 2 {
            let e = buf + k as usize * 0x1a;
            for off in [0usize, 4, 8, 0xc, 0x10, 0x14] {
                exe::newsitem_set_slot(item, *n as i8, read_u32(e + off));
                *n = n.wrapping_add(1);
            }
            exe::newsitem_set_slot(item, *n as i8, read_i16(e + report_player_entry::CURRENT_ABILITY) as i32 as u32);
            *n = n.wrapping_add(1);
            k += 1;
        }
        exe::crt_free(buf);
    } else {
        exe::newsitem_set_slot(item, *n as i8, 0);
        *n = n.wrapping_add(1);
    }
    Some(())
}

/// The next working day: two days after `SCOUT_DAY_COMPETITION_DATE` for a competition assignment, otherwise
/// `exe::utils_random`(7) + 2 days from today (`exe::date_add_days`, copied into
/// `player_search_fields::SCOUTING_END_DATE`); one more day done (`SCOUT_DAY_REPORTS_DONE`). Returns 1.
pub(crate) unsafe fn scout_day_next_day(this: usize) -> u32 {
    let mut out = [0u32; 2];
    let mut tmp = [0u32; 2];
    let d = if read_i32(this + player_search_fields::ASSIGNED_COMP) > -1 {
        exe::date_add_days(this + SCOUT_DAY_COMPETITION_DATE, out.as_mut_ptr() as usize, 2)
    } else {
        let n = exe::utils_random(7) + 2; // gra_26 the next working day
        exe::date_add_days(G_CURRENT_DATE, out.as_mut_ptr() as usize, n as u32)
    };
    exe::date_operator_3d(this + player_search_fields::SCOUTING_END_DATE, tmp.as_mut_ptr() as usize, d);
    write_u8(this + SCOUT_DAY_REPORTS_DONE, read_u8(this + SCOUT_DAY_REPORTS_DONE).wrapping_add(1));
    1
}

/// Whether result `r` goes into the final report's best players: a player with a player sheet graded above 3 now (or 3
/// with a reputation above 0x1a5e) who needs no work permit for `club`.
pub(crate) unsafe fn scout_day_shortlisted(r: usize, club: usize) -> bool {
    let p = staff_at(read_i32(r + search_result::STAFF_ID) as isize);
    if p.is_null() || p.player().is_null() {
        return false;
    }
    let grid = read_i8(r + search_result::CURRENT_GRADE);
    let good = (read_i16(p.player().addr() + player_sheet::CURRENT_REPUTATION) > 0x1a5e && grid == 3) || grid > 3;
    good && exe::transfer_manager_player_needs_work_permit(read_usize(G_TRANSFER_MANAGER), p, club, 0) == 0
}

/// The 0x1a-byte flags of a shortlisted player (attributes 20 marks positions, the extremes of the attributes, the
/// goals per game in the attack, the form against the average rating, youth, age, a new arrival and injury).
pub(crate) unsafe fn scout_day_player_flags(p: Staff, pd: usize) -> u32 {
    let pd = PlayerSheet(pd);
    let b = |o: usize| read_i8(pd.addr() + o);
    let mut f = 0u32;
    if b(player_sheet::DEFENDER) == 20 {
        f = 0x200;
    }
    if b(player_sheet::ATTACKER) == 20 {
        f |= if b(player_sheet::CENTRAL) == 20 {
            0x100
        } else if b(player_sheet::ATTACKING_MIDFIELDER) == 20 || b(player_sheet::MIDFIELDER) == 20 {
            0x1000
        } else if b(player_sheet::DEFENDER) == 20 || b(player_sheet::DEFENSIVE_MIDFIELDER) == 20 {
            0x2000
        } else {
            0x100
        };
    }
    if b(player_sheet::ATTACKING_MIDFIELDER) == 20 || b(player_sheet::DEFENSIVE_MIDFIELDER) == 20 || b(player_sheet::MIDFIELDER) == 20 {
        f |= if b(player_sheet::DEFENDER) == 20 { 0x2000 } else { 0x400 };
        if b(player_sheet::LEFT_SIDE) == 20 || b(player_sheet::RIGHT_SIDE) == 20 {
            f |= 0x1000;
        }
    }
    if b(player_sheet::GOALKEEPER) == 20 {
        f |= 0x800;
    }
    let jumping = b(player_sheet::JUMPING);
    if jumping > 18 && b(player_sheet::HEADING) > 14 && b(player_sheet::STRENGTH) > 15 {
        f |= 0x20;
    } else if jumping < 6 {
        f |= 0x10;
    }
    if b(player_sheet::WORK_RATE) > 14 && b(player_sheet::AGGRESSION) > 10 && b(player_sheet::TACKLING) > 14 {
        f |= 2;
    }
    let pace = b(player_sheet::PLAYER_PACE);
    if pace > 18 {
        f |= 4;
    } else if pace < 6 {
        f |= 8;
    }
    let consistency = b(player_sheet::CONSISTENCY);
    if consistency > 15 {
        f |= 0x80000;
    } else if consistency < 5 {
        f |= 0x400000;
    }
    if b(player_sheet::LEADERSHIP) > 14 {
        f |= 0x80;
    }
    let stats = read_usize(G_PLAYER_STATS);
    let games = exe::playerstats_get_stat(stats, pd, 6, 1, 6.5);
    if games > read_f32(rdata::F32_5) as f64 {
        let games = if games > 1.0 { games } else { 1.0 };
        let goals = exe::playerstats_get_stat(stats, pd, 6, 2, 6.5);
        let ratio = goals / games;
        if b(player_sheet::ATTACKER) > 15 {
            if ratio < read_f64(rdata::F64_0_25) {
                f |= 0x200000;
            } else if ratio > read_f64(rdata::F64_0_65) {
                f |= 0x100000;
            }
        }
        exe::playerstats_get_stat(stats, pd, 6, 0x11, 6.5);
        let count = read_f64(stats + player_stats_fields::RATED_COUNT);
        let average = if count == 0.0 || count.is_nan() { read_f64(rdata::F64_6_8) } else { read_f64(stats + player_stats_fields::RATING_SUM) / count } as f32;
        let form = exe::playerstats_get_recent_form(stats, pd) as i32 as f64 * read_f64(rdata::F64_0_2);
        if form > average as f64 + read_f64(rdata::F64_0_25) {
            f |= 0x800000;
        } else if form < average as f64 - read_f64(rdata::F64_0_35) {
            f |= 0x1000000;
        }
    }
    if b(player_sheet::VISION) > 14 {
        f |= 1;
    }
    if b(player_sheet::STRENGTH) > 14 {
        f |= 0x4000;
    }
    if (p.age() as i8) < 22 && pd.current_reputation() < 0x1676 {
        f |= 0x8000;
    }
    if p.age() as i8 > 34 {
        f |= 0x10000;
    }
    if exe::date_days_since(G_CURRENT_DATE, p.date_joined_club() as u32, p.date_joined_club_leap_year() as u32) < 0x41 {
        f |= 0x20000;
    }
    if exe::injury_get_player_injury_status(read_usize(G_INJURY), p) == 2 {
        f |= 0x40000;
    }
    f
}

/// Owner of the search: the manager's staff index (dword at +0 of PLAYER_SEARCH).
pub(crate) const SCOUT_DAY_OWNER: usize = 0x0;

/// Signed byte at +4: the list's slot, the first field of every scout news item.
pub(crate) const SCOUT_DAY_SLOT: usize = 0x4;

/// Assignment: the club to report on (id, −1 none).
pub(crate) const SCOUT_DAY_TARGET_CLUB: usize = 0x1a1;

/// Reports already made in this assignment (byte, counts the scout's working days).
pub(crate) const SCOUT_DAY_REPORTS_DONE: usize = 0x1b5;

/// The date the competition assignment watches next (TCMDate).
pub(crate) const SCOUT_DAY_COMPETITION_DATE: usize = 0x1be;

/// Capacity of the result array (`player_search_fields::RESULTS`).
pub(crate) const SCOUT_DAY_RESULT_CAPACITY: usize = 0x1f2;

/// Dword the working day clears after every report.
pub(crate) const SCOUT_DAY_REPORT_MARK: usize = 0x2a4;

/// The PLAYER_SEARCH bytes the comparer saves (the routine writes up to +0x2a7).
pub(crate) const SCOUT_DAY_OBJECT_SIZE: usize = 0x2a8;

/// Size of a search result.
pub(crate) const SCOUT_DAY_RESULT_SIZE: usize = 0x2d;

/// How one working day runs: for the game, or as the comparer's dry run (news kept instead of delivered, the knowledge
/// records saved before they change, the reassignment not made).
pub(crate) struct ScoutDayRun {
    pub(crate) dry: bool,
    /// The news items the dry run would deliver: kind (+0..+3) and data (+5..+0xcc).
    pub(crate) news: Vec<[u8; 0xcd]>,
    /// The fog of war records the dry run touched, with their bytes before.
    pub(crate) knowledge: Vec<(usize, [u8; 9])>,
    /// The dry run reached the end of the assignment (start_scout_assignment or 0x7aee80).
    pub(crate) reassigned: bool,
}

impl ScoutDayRun {
    /// Delivers the news item to the manager (`exe::news_deliver_to_manager` on `G_NEWS`, free 0); dry: keeps it.
    pub(crate) unsafe fn deliver(&mut self, item: usize, manager: Staff) {
        if self.dry {
            let mut b = [0u8; 0xcd];
            core::ptr::copy_nonoverlapping(item as *const u8, b.as_mut_ptr(), 0xcd);
            self.news.push(b);
            return;
        }
        exe::news_deliver_to_manager(read_usize(G_NEWS), item, manager, 0);
    }

    /// The manager's fog of war gets to know the player through the scout (`exe::fog_of_war_map_raise_knowledge`); dry:
    /// the 9-byte record is saved first.
    pub(crate) unsafe fn raise_knowledge(&mut self, map: usize, player: Staff, scout: Staff) {
        if self.dry && !player.is_null() && read_i32(player.addr()) < read_i32(G_STAFF_COUNT) {
            let rec = read_usize(map).wrapping_add((read_i32(player.addr()) as usize).wrapping_mul(9));
            let mut b = [0u8; 9];
            core::ptr::copy_nonoverlapping(rec as *const u8, b.as_mut_ptr(), 9);
            self.knowledge.push((rec, b));
        }
        exe::fog_of_war_map_raise_knowledge(map, player, scout);
    }
}

/// Builds an empty player search: the dates (+0x184, the scouting start and end, +0x1b6, the competition date) and the
/// two filter records constructed, then the owner −1, the slot −1, the saved file magic +5 = 0x24a9e and format version
/// +9 = 1 (`player_search_read_file_header` checks both), the list type 4, +0xb 0, the manager name (+0x70) and password (+0x139) empty, +0x16c the game's random seed, no scout, no
/// assignment (nation, club, region, competition, target club −1; base and opponent flags 0), the scouting start
/// 27/04/1969 [inference: the date constructor's arguments are day 27, month 4, year 1969], no reports, no results
/// (array, capacity and count 0), the report mark 1, +0x2a8 and +0x2ac 0 and no scouted club record. Returns `this`.
/// Original: `PLAYER_SEARCH::PLAYER_SEARCH` (0x7ae390, player_search.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn new_player_search(this: usize) -> usize {
    for date in [0x184, player_search_fields::SCOUTING_START_DATE, player_search_fields::SCOUTING_END_DATE, 0x1b6, SCOUT_DAY_COMPETITION_DATE] {
        exe::date_date_54a110(this + date);
    }
    finder_call0(FINDER_FILTERS_SET_DEFAULTS, this + player_search_fields::SEARCH_FILTERS); // the SearchFilters record (0x99 bytes)
    search_filter_record_init(this + player_search_fields::FILTER_RECORD);
    write_i32(this + SCOUT_DAY_OWNER, -1);
    write_i8(this + SCOUT_DAY_SLOT, -1);
    write_u32(this + 5, 0x24a9e); // the saved file magic
    write_u8(this + 9, 1); // the saved file format version
    write_u8(this + player_search_fields::LIST_TYPE, 4); // sx17_1: the default list type
    write_u8(this + player_search_fields::TITLE, 0);
    write_u8(this + player_search_fields::MANAGER_NAME, 0); // the manager's name (201 bytes)
    write_u8(this + player_search_fields::PASSWORD, 0); // the manager's password
    write_u32(this + player_search_fields::GAME_SEED, read_u32(G_GAME_RANDOM_SEED));
    write_i32(this + player_search_fields::SCOUT_ID, -1);
    write_i32(this + player_search_fields::ASSIGNED_NATION, -1);
    write_i8(this + player_search_fields::ASSIGNED_REGION, -1);
    write_i32(this + player_search_fields::ASSIGNED_CLUB, -1);
    write_i32(this + player_search_fields::ASSIGNED_COMP, -1);
    write_u32(this + player_search_fields::ASSIGNED_BASE, 0);
    write_u32(this + player_search_fields::ASSIGNED_OPPONENT, 0);
    write_i32(this + SCOUT_DAY_TARGET_CLUB, -1);
    let mut date = [0u16; 4];
    let start = exe::date_date_549f70(&mut date, 0x1b, 4, 0x7b1, u32::MAX);
    let mut copy = [0u8; 8];
    exe::date_operator_3d(this + player_search_fields::SCOUTING_START_DATE, copy.as_mut_ptr() as usize, start);
    write_u8(this + SCOUT_DAY_REPORTS_DONE, 0);
    write_usize(this + player_search_fields::RESULTS, 0);
    write_u32(this + SCOUT_DAY_RESULT_CAPACITY, 0);
    write_u32(this + player_search_fields::RESULT_COUNT, 0);
    write_u32(this + SCOUT_DAY_REPORT_MARK, 1);
    write_u32(this + player_search_fields::HAS_PASSWORD, 0);
    write_u32(this + player_search_fields::FILE_LINKED, 0);
    write_usize(this + player_search_fields::SCOUTED_CLUB_RECORD, 0);
    this
}

/// Comparer for `new_player_search`: side by side over the whole record (0x2b0 bytes) and the return; the bytes the
/// constructor does not write keep what was there on both sides.
pub(crate) unsafe extern "thiscall" fn compare_new_player_search(this: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_NEW_PLAYER_SEARCH);
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(&[(this, 0x2b0)], || o(this), || new_player_search(this));
    SCOREBOARD.record(same && r == n, || format!("new_player_search({:#x}) {:?}", this, first_differences(&mo, &mr)));
    r
}

/// Writes one search into the saved game (`zwrite` to the open item `save`): no item, the player_search.cpp "Error"
/// box (line 0x905) and 0. The fields of `PLAYER_SEARCH_SAVED_HEAD` in order (+5..+0x16f is the header a saved search
/// file also starts with); then the invalid results are dropped
/// (`purge_invalid_results` without relinking), the result capacity and count, the results themselves (0x2d bytes
/// each) when there are any, and the fields of `PLAYER_SEARCH_SAVED_TAIL`. A short write shows the box with the field's
/// line and answers 0. Last, with an assigned club (> −1) and its scouted club record, the record (0x51a8 bytes); a short
/// write there shows the box (line 0x1ffb) but still answers 1.
/// Original: `PLAYER_SEARCH::save` (0x7b2360, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_search_save(this: usize, save: usize) -> u32 {
    let fail = |line: u32| {
        show_error_box(0xa701b0, line); // player_search.cpp
        0
    };
    if save == 0 {
        return fail(0x905);
    }
    for (offset, size, count, line) in PLAYER_SEARCH_SAVED_HEAD {
        if exe::zwrite(this + offset, size, count, save) != count {
            return fail(line);
        }
    }
    exe::player_search_purge_invalid_results(this, 0);
    if exe::zwrite(this + SCOUT_DAY_RESULT_CAPACITY, 4, 1, save) != 1 {
        return fail(0x987);
    }
    let count = this + player_search_fields::RESULT_COUNT;
    if exe::zwrite(count, 4, 1, save) != 1 {
        return fail(0x98e);
    }
    if read_i32(count) > 0 {
        covered!("sx17_1 save the results");
        if exe::zwrite(read_usize(this + player_search_fields::RESULTS), SCOUT_DAY_RESULT_SIZE as u32, read_u32(count), save) != read_u32(count) {
            return fail(0x998);
        }
    }
    for (offset, size, count, line) in PLAYER_SEARCH_SAVED_TAIL {
        if exe::zwrite(this + offset, size, count, save) != count {
            return fail(line);
        }
    }
    let record = read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD);
    if read_i32(this + player_search_fields::ASSIGNED_CLUB) > -1 && record != 0 {
        covered!("sx17_1 save the scouted club record");
        if exe::zwrite(record, PLAYER_SEARCH_CLUB_RECORD_SIZE, 1, save) != 1 {
            show_error_box(0xa701b0, 0x1ffb); // player_search.cpp
        }
    }
    1
}

/// Comparer for `player_search_save`: it writes into the save item, so it cannot run twice; only the original runs.
/// The copy is proven by the save proof (the .qst written with and without the batch).
pub(crate) unsafe extern "thiscall" fn compare_player_search_save(this: usize, save: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_PLAYER_SEARCH_SAVE)(this, save)
}

/// Reads one search from the saved game (`zread` from the open item `save`): no item, the player_search.cpp "Error"
/// box (line 0x7fd) and 0. In order: the owner, the slot, +5 (0x16b bytes), the scout's name ref, the assigned club
/// (below −1 becomes −1), nation, region and competition; the base flag only from game data 0x3e011 on, the opponent
/// flag and the target club only from 0x3e03a on; the scouting end, the start (from 0x3e011 on), the reports, +0x1b6,
/// the competition date and the ten dwords at +0x1c6; the result capacity and count. The old result array is freed;
/// with a capacity, a new one (`malloc`, 0x2d bytes each; when it fails: the box, line 0x89f, `game_fatal_cleanup` and
/// `exit(-1)`), and with a count the results: 0x2d bytes each from game data 0x3e033 on, else the old 0x2c-byte
/// entries converted (`player_search_load_old_results`). Then the SearchFilters record, the filter record, the report
/// mark, +0x2a8 and +0x2ac. A short read shows the box with the field's line and answers 0. Last, with an assigned club
/// (> −1): a new scouted club record (`operator new`, 0x51a8 bytes) read from the save and added to the global list of
/// club records (`G_SCOUT_CLUB_TABLE_LIST`); a short read shows the box (line 0x1fc3) and the record is kept but not
/// listed; a failed allocation leaves 0. Answers 1.
/// Original: `PLAYER_SEARCH::load` (0x7b17e0, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_search_load(this: usize, save: usize) -> u32 {
    let fail = |line: u32| {
        show_error_box(0xa701b0, line); // player_search.cpp
        0
    };
    if save == 0 {
        return fail(0x7fd);
    }
    let read = |offset: usize, size: u32, count: u32| exe::zread(this + offset, size, count, save) == count;
    let head = [(SCOUT_DAY_OWNER, 4, 0x804), (SCOUT_DAY_SLOT, 1, 0x80b), (5, 0x16b, 0x812),
                (player_search_fields::SCOUT_NAME_REF, 0x18, 0x819), (player_search_fields::ASSIGNED_CLUB, 4, 0x820)];
    for (offset, size, line) in head {
        if !read(offset, size, 1) {
            return fail(line);
        }
    }
    if read_i32(this + player_search_fields::ASSIGNED_CLUB) < -1 {
        write_i32(this + player_search_fields::ASSIGNED_CLUB, -1);
    }
    let assignment = [(player_search_fields::ASSIGNED_NATION, 4, 0x82a), (player_search_fields::ASSIGNED_REGION, 1, 0x831),
                      (player_search_fields::ASSIGNED_COMP, 4, 0x838)];
    for (offset, size, line) in assignment {
        if !read(offset, size, 1) {
            return fail(line);
        }
    }
    if player_search_data_newer_than(0x3e010) && !read(player_search_fields::ASSIGNED_BASE, 4, 1) {
        return fail(0x841);
    }
    if player_search_data_newer_than(0x3e039) {
        if !read(player_search_fields::ASSIGNED_OPPONENT, 4, 1) {
            return fail(0x84b);
        }
        if !read(SCOUT_DAY_TARGET_CLUB, 4, 1) {
            return fail(0x851);
        }
    }
    if !read(player_search_fields::SCOUTING_END_DATE, 8, 1) {
        return fail(0x859);
    }
    if player_search_data_newer_than(0x3e010) && !read(player_search_fields::SCOUTING_START_DATE, 8, 1) {
        return fail(0x862);
    }
    let middle = [(SCOUT_DAY_REPORTS_DONE, 1, 1, 0x86a), (0x1b6, 8, 1, 0x871), (SCOUT_DAY_COMPETITION_DATE, 8, 1, 0x878),
                  (0x1c6, 4, 10, 0x87f), (SCOUT_DAY_RESULT_CAPACITY, 4, 1, 0x886), (player_search_fields::RESULT_COUNT, 4, 1, 0x88d)];
    for (offset, size, count, line) in middle {
        if !read(offset, size, count) {
            return fail(line);
        }
    }
    let results = this + player_search_fields::RESULTS;
    if read_usize(results) != 0 {
        exe::crt_free(read_usize(results));
        write_usize(results, 0);
    }
    if read_i32(this + SCOUT_DAY_RESULT_CAPACITY) > 0 {
        let array = exe::crt_malloc(read_u32(this + SCOUT_DAY_RESULT_CAPACITY).wrapping_mul(SCOUT_DAY_RESULT_SIZE as u32));
        write_usize(results, array);
        if array == 0 {
            show_error_box(0xa701b0, 0x89f); // player_search.cpp
            exe::game_fatal_cleanup();
            exe::shared_noop_ret0_5a8f60();
            exe::crt_exit(-1);
        }
        let n = read_u32(this + player_search_fields::RESULT_COUNT);
        if (n as i32) > 0 {
            covered!("sx17_1 load the results");
            if player_search_data_newer_than(0x3e032) {
                if exe::zread(array, SCOUT_DAY_RESULT_SIZE as u32, n, save) != n {
                    return fail(0x8a9);
                }
            } else if !player_search_load_old_results(this, save) {
                return fail(0x8b3);
            }
        }
    }
    let tail = [(0x1fa, 0x99, 0x8ce), (0x293, 0x11, 0x8d5), (SCOUT_DAY_REPORT_MARK, 4, 0x8dc), (0x2a8, 4, 0x8e3), (0x2ac, 4, 0x8ea)];
    for (offset, size, line) in tail {
        if !read(offset, size, 1) {
            return fail(line);
        }
    }
    if read_i32(this + player_search_fields::ASSIGNED_CLUB) > -1 {
        covered!("sx17_1 load the scouted club record");
        let record = exe::crt_operator_new(PLAYER_SEARCH_CLUB_RECORD_SIZE);
        if record != 0 {
            if exe::zread(record, PLAYER_SEARCH_CLUB_RECORD_SIZE, 1, save) != 1 {
                show_error_box(0xa701b0, 0x1fc3); // player_search.cpp
            } else {
                exe::llist_add_tail(G_SCOUT_CLUB_TABLE_LIST, record, 4); // sx17_1: the record joins the global list
            }
        }
        write_usize(this + player_search_fields::SCOUTED_CLUB_RECORD, record);
    }
    1
}

/// Comparer for `player_search_load`: it reads the save item and allocates, so it cannot run twice; only the original
/// runs. The copy is proven by loading the holiday save in the save proof (levas/N/CARGA).
pub(crate) unsafe extern "thiscall" fn compare_player_search_load(this: usize, save: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_PLAYER_SEARCH_LOAD)(this, save)
}

/// True when the absolute game data version (`G_GAME_DATA_VERSION`) is above `version`: the fields added later are
/// only in saves from then on.
pub(crate) unsafe fn player_search_data_newer_than(version: i32) -> bool {
    read_i32(G_GAME_DATA_VERSION).wrapping_abs() > version
}

/// Reads the results of an old save (game data up to 0x3e032), 0x2c bytes each, into the 0x2d-byte entries: the
/// name ref (+0..+0xc), the two dates (`Date::operator=`), the flags +0x20, the ratings +0x21 and +0x25 and the bytes
/// +0x29..+0x2b; the new byte +0x2c is 0xff. The old buffer (`malloc`, not checked) is freed after the conversion;
/// answers false on a short read (the buffer is then left allocated, like the original).
pub(crate) unsafe fn player_search_load_old_results(this: usize, save: usize) -> bool {
    let old = exe::crt_malloc(read_u32(this + SCOUT_DAY_RESULT_CAPACITY).wrapping_mul(0x2c));
    let n = read_u32(this + player_search_fields::RESULT_COUNT);
    if exe::zread(old, 0x2c, n, save) != n {
        return false;
    }
    let mut k = 0usize;
    while (k as i32) < read_i32(this + player_search_fields::RESULT_COUNT) {
        let (from, to) = (old + k * 0x2c, read_usize(this + player_search_fields::RESULTS) + k * SCOUT_DAY_RESULT_SIZE);
        let mut copy = [0u8; 8];
        write_u8(to + search_result::CURRENT_GRADE, read_u8(from + search_result::CURRENT_GRADE));
        write_u32(to + search_result::CURRENT_WORTH, read_u32(from + search_result::CURRENT_WORTH));
        exe::date_operator_3d(to + search_result::LAST_UPDATE_DATE, copy.as_mut_ptr() as usize, from + search_result::LAST_UPDATE_DATE);
        write_u8(to + search_result::POTENTIAL_GRADE, read_u8(from + search_result::POTENTIAL_GRADE));
        write_u32(to + search_result::POTENTIAL_WORTH, read_u32(from + search_result::POTENTIAL_WORTH));
        for d in [0, 4, 8, 0xc] {
            write_u32(to + d, read_u32(from + d));
        }
        exe::date_operator_3d(to + search_result::NAME_REF_DATE, copy.as_mut_ptr() as usize, from + search_result::NAME_REF_DATE);
        write_u8(to + search_result::STATUS_CODE, read_u8(from + search_result::STATUS_CODE));
        write_u8(to + search_result::FLAGS, read_u8(from + search_result::FLAGS));
        write_u8(to + search_result::CURRENT_GRADE, read_u8(from + search_result::CURRENT_GRADE));
        write_u8(to + search_result::NOTE_REASON, 0xff); // the byte old saves did not have
        k += 1;
    }
    exe::crt_free(old);
    true
}

/// The size of the scouted club record (+0x170): the club id and 50 scouted player slots of 0x1a2 bytes.
pub(crate) const PLAYER_SEARCH_CLUB_RECORD_SIZE: u32 = 0x51a8;

/// The fields `player_search_save` writes before the result list, in order.
pub(crate) const PLAYER_SEARCH_SAVED_HEAD: [PlayerSearchSaveField; 17] = [
    (SCOUT_DAY_OWNER, 4, 1, 0x90c), (SCOUT_DAY_SLOT, 1, 1, 0x913), (5, 0x16b, 1, 0x91a),
    (player_search_fields::SCOUT_NAME_REF, 0x18, 1, 0x921), (player_search_fields::ASSIGNED_CLUB, 4, 1, 0x928),
    (player_search_fields::ASSIGNED_NATION, 4, 1, 0x92f), (player_search_fields::ASSIGNED_REGION, 1, 1, 0x936),
    (player_search_fields::ASSIGNED_COMP, 4, 1, 0x93d), (player_search_fields::ASSIGNED_BASE, 4, 1, 0x944),
    (player_search_fields::ASSIGNED_OPPONENT, 4, 1, 0x94b), (SCOUT_DAY_TARGET_CLUB, 4, 1, 0x953),
    (player_search_fields::SCOUTING_END_DATE, 8, 1, 0x95a), (player_search_fields::SCOUTING_START_DATE, 8, 1, 0x961),
    (SCOUT_DAY_REPORTS_DONE, 1, 1, 0x968), (0x1b6, 8, 1, 0x96f), (SCOUT_DAY_COMPETITION_DATE, 8, 1, 0x976),
    (0x1c6, 4, 10, 0x97d), // ten dwords
];

/// The fields `player_search_save` writes after the result list: the SearchFilters record, the filter record, the
/// report mark, +0x2a8 and +0x2ac.
pub(crate) const PLAYER_SEARCH_SAVED_TAIL: [PlayerSearchSaveField; 5] = [
    (0x1fa, 0x99, 1, 0x9a0), (0x293, 0x11, 1, 0x9a7), (SCOUT_DAY_REPORT_MARK, 4, 1, 0x9ae), (0x2a8, 4, 1, 0x9b5),
    (0x2ac, 4, 1, 0x9bc),
];

/// A field of the PLAYER_SEARCH record as the saved game stores it: offset, element size, element count and the
/// player_search.cpp "Error" box line of a short write (`player_search_save`) or read (`player_search_load`).
pub(crate) type PlayerSearchSaveField = (usize, u32, u32, u32);

/// Destroys a player search: the result array is freed (pointer zeroed) and the scouted club record, if any, leaves
/// the global list of club records and is deleted. The capacity and count stay.
/// Original: `PLAYER_SEARCH::~PLAYER_SEARCH` (0x7ae4f0, player_search.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn drop_player_search(this: usize) {
    let results = read_usize(this + player_search_fields::RESULTS);
    if results != 0 {
        exe::crt_free(results);
        write_usize(this + player_search_fields::RESULTS, 0);
    }
    let record = read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD);
    if record != 0 {
        covered!("sx17_2 drop the club record");
        player_search_delete_club_record(this, record);
    }
}

/// Comparer for `drop_player_search`: it frees, so it cannot run twice; only the original runs and the plan is
/// checked afterwards (no result array and no club record).
pub(crate) unsafe extern "thiscall" fn compare_drop_player_search(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_PLAYER_SEARCH)(this);
    let (results, record) = (read_usize(this + player_search_fields::RESULTS), read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD));
    SCOREBOARD.record(results == 0 && record == 0, || format!("drop_player_search({:#x}) results {:#x} record {:#x}", this, results, record));
}

/// Copies one search result (0x2d bytes) field by field: the name ref (+0..+0xc), the two dates (`Date::operator=`),
/// the flags, the two ratings (+0x21, +0x25) and the bytes +0x29..+0x2c. Returns the destination.
/// Original: `search_result_copy` (0x7af580, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn search_result_copy(this: usize, from: usize) -> usize {
    for d in [0, 4, 8, 0xc] {
        write_u32(this + d, read_u32(from + d));
    }
    let mut copy = [0u8; 8];
    exe::date_operator_3d(this + search_result::NAME_REF_DATE, copy.as_mut_ptr() as usize, from + search_result::NAME_REF_DATE);
    exe::date_operator_3d(this + search_result::LAST_UPDATE_DATE, copy.as_mut_ptr() as usize, from + search_result::LAST_UPDATE_DATE);
    write_u8(this + search_result::FLAGS, read_u8(from + search_result::FLAGS));
    write_u32(this + search_result::CURRENT_WORTH, read_u32(from + search_result::CURRENT_WORTH));
    write_u32(this + search_result::POTENTIAL_WORTH, read_u32(from + search_result::POTENTIAL_WORTH));
    for b in 0x29..=0x2c {
        write_u8(this + b, read_u8(from + b));
    }
    this
}

/// Comparer for `search_result_copy`: side by side over the destination entry and the return.
pub(crate) unsafe extern "thiscall" fn compare_search_result_copy(this: usize, from: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_SEARCH_RESULT_COPY);
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(&[(this, SCOUT_DAY_RESULT_SIZE)], || o(this, from), || search_result_copy(this, from));
    SCOREBOARD.record(same && r == n, || format!("search_result_copy({:#x}, {:#x}) {:?}", this, from, first_differences(&mo, &mr)));
    r
}

/// Adds a player to the search, dated today: the entry gets his name ref (`fill_staff_name_ref`), today as the last
/// update, flags, ratings and the bytes +0x29 and +0x2a at 0, and as +0x2c the note rating of the owning manager's note
/// on him (`Notes::find_note`, byte +0x113; 0xff without a note), and goes in through `add_result`. Without a player:
/// the player_search.cpp "Error" box (line 0x369) and 0; otherwise what `add_result` answers.
/// Defect of the original: the byte +0x2b of the entry is never set (the stack's leftover goes into the list); the copy
/// writes 0 there and the comparer ignores it.
/// Original: `PLAYER_SEARCH::add_player` (0x7af720, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_search_add_player(this: usize, person: Staff) -> u32 {
    let mut entry = [0u8; SCOUT_DAY_RESULT_SIZE];
    let e = entry.as_mut_ptr() as usize;
    exe::date_date_54a110(e + search_result::NAME_REF_DATE);
    exe::date_date_54a110(e + search_result::LAST_UPDATE_DATE);
    if person.is_null() {
        show_error_box(0xa701b0, 0x369); // player_search.cpp
        return 0;
    }
    exe::fill_staff_name_ref(person, e);
    let mut copy = [0u8; 8];
    exe::date_operator_3d(e + search_result::LAST_UPDATE_DATE, copy.as_mut_ptr() as usize, G_CURRENT_DATE);
    let note = exe::notes_find_note(read_usize(G_NOTES), staff_at(read_i32(this + SCOUT_DAY_OWNER) as isize), person) as usize;
    write_u8(e + search_result::NOTE_REASON, if note != 0 { read_u8(note + note::REASON) } else { 0xff }); // sx17_2: the note rating
    player_search_add_result(this, e)
}

/// Comparer for `player_search_add_player`: side by side over the result list (`player_search_compare_results`),
/// ignoring the byte +0x2b of the player's entry (the original's uninitialised stack byte); only the original runs
/// without a player (the box) or when the list grows (the array is reallocated).
pub(crate) unsafe extern "thiscall" fn compare_player_search_add_player(this: usize, person: Staff) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, Staff) -> u32>(IDX_PLAYER_SEARCH_ADD_PLAYER);
    if person.is_null() {
        return o(this, person);
    }
    player_search_compare_results(this, || format!("player_search_add_player({:#x}, person {:#x})", this, person.addr()),
        &[], |e| player_search_entry_person(e) == read_i32(person.addr()), || o(this, person), || player_search_add_player(this, person),
        |(_, capacity, count)| read_i32(this + SCOUT_DAY_RESULT_CAPACITY) == capacity + 250 && read_i32(this + player_search_fields::RESULT_COUNT) == count + 1)
}

/// Adds or updates an entry of the sorted result list: without an entry, the player_search.cpp "Error" box (line
/// 0x394) and 0. When the person is already listed (binary search by person), his entry is overwritten
/// (`search_result_copy`). Otherwise, with the array full the capacity grows by 250 (`realloc`; when it fails: the box,
/// line 0x3b5, `game_fatal_cleanup` and `exit(-1)`); without a note of the owning manager on the person
/// (`Notes::find_note`) the given entry's byte +0x2c becomes 0xff; the entry is copied to the end and the list sorted.
/// Either way the report mark is cleared; answers 1.
/// Original: `PLAYER_SEARCH::add_result` (0x7af870, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_search_add_result(this: usize, entry: usize) -> u32 {
    if entry == 0 {
        show_error_box(0xa701b0, 0x394); // player_search.cpp
        return 0;
    }
    let count = this + player_search_fields::RESULT_COUNT;
    if read_u32(count) != 0 {
        let found = exe::crt_bsearch(entry, read_usize(this + player_search_fields::RESULTS), read_u32(count), SCOUT_DAY_RESULT_SIZE as u32,
                                     player_search_compare_results_by_person as *const () as usize);
        if found != 0 {
            covered!("sx17_2 update a result");
            search_result_copy(found, entry);
            write_u32(this + SCOUT_DAY_REPORT_MARK, 0);
            return 1;
        }
    }
    let capacity = this + SCOUT_DAY_RESULT_CAPACITY;
    if read_u32(count) == read_u32(capacity) {
        covered!("sx17_2 grow the results");
        write_i32(capacity, read_i32(capacity) + 250); // sx17_2: the growth step
        let array = exe::crt_realloc(read_usize(this + player_search_fields::RESULTS), read_u32(capacity).wrapping_mul(SCOUT_DAY_RESULT_SIZE as u32));
        write_usize(this + player_search_fields::RESULTS, array);
        if array == 0 {
            show_error_box(0xa701b0, 0x3b5); // player_search.cpp
            exe::game_fatal_cleanup();
            exe::shared_noop_ret0_5a8f60();
            exe::crt_exit(-1);
        }
    }
    let owner = staff_at(read_i32(this + SCOUT_DAY_OWNER) as isize);
    if exe::notes_find_note(read_usize(G_NOTES), owner, staff_at(read_i32(entry + search_result::STAFF_ID) as isize)) == 0 {
        write_u8(entry + search_result::NOTE_REASON, 0xff);
    }
    search_result_copy(player_search_result_at(this, read_i32(count)), entry);
    write_i32(count, read_i32(count) + 1);
    player_search_sort_results(this);
    write_u32(this + SCOUT_DAY_REPORT_MARK, 0);
    1
}

/// Comparer for `player_search_add_result`: side by side over the result list and the given entry; only the original
/// runs without an entry (the box) or when the array is reallocated (then the capacity must have grown by 250 and the
/// count by one).
pub(crate) unsafe extern "thiscall" fn compare_player_search_add_result(this: usize, entry: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_PLAYER_SEARCH_ADD_RESULT);
    if entry == 0 {
        return o(this, entry);
    }
    player_search_compare_results(this, || format!("player_search_add_result({:#x}, person {})", this, read_i32(entry + search_result::STAFF_ID)),
        &[(entry, SCOUT_DAY_RESULT_SIZE)], |_| false, || o(this, entry), || player_search_add_result(this, entry),
        |(_, capacity, count)| read_i32(this + SCOUT_DAY_RESULT_CAPACITY) == capacity + 250 && read_i32(this + player_search_fields::RESULT_COUNT) == count + 1)
}

/// Removes the own squad entries (flag bit 1 of `search_result::FLAGS`) from the result list, each replaced by the
/// last entry; then the list is sorted again or, empty, freed. An empty list stays as it is. Answers 1.
/// Original: `PLAYER_SEARCH::remove_own_squad` (0x7b11b0, player_search.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn player_search_remove_own_squad(this: usize) -> u32 {
    if read_u32(this + player_search_fields::RESULT_COUNT) == 0 {
        return 1;
    }
    let mut k = 0;
    while k < read_i32(this + player_search_fields::RESULT_COUNT) {
        let entry = player_search_result_at(this, k);
        if read_u8(entry + search_result::FLAGS) & 2 != 0 { // sx17_2: the own squad flag
            player_search_drop_result(this, entry);
            k -= 1;
        }
        k += 1;
    }
    player_search_sort_or_free_results(this);
    1
}

/// Comparer for `player_search_remove_own_squad`: side by side over the result list; when every entry is of the own
/// squad the array is freed, so only the original runs and the plan (no array, capacity and count 0) is checked.
pub(crate) unsafe extern "thiscall" fn compare_player_search_remove_own_squad(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_PLAYER_SEARCH_REMOVE_OWN_SQUAD);
    player_search_compare_results(this, || format!("player_search_remove_own_squad({:#x})", this), &[], |_| false,
        || o(this), || player_search_remove_own_squad(this), |_| player_search_results_freed(this))
}

/// Removes a person from the result list: the entry found by binary search is replaced by the last one, then the list
/// is sorted again or, empty, freed, and the report mark is cleared; answers 1. Without a person, with an empty list or
/// when the person is not listed: the player_search.cpp "Error" box (lines 0x733, 0x73d, 0x747) and 0.
/// Original: `PLAYER_SEARCH::remove_player` (0x7b1260, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_search_remove_player(this: usize, person: Staff) -> u32 {
    let found = match player_search_find_result(this, person) {
        Ok(entry) => entry,
        Err(line) => {
            show_error_box(0xa701b0, line); // player_search.cpp
            return 0;
        }
    };
    player_search_drop_result(this, found);
    player_search_sort_or_free_results(this);
    write_u32(this + SCOUT_DAY_REPORT_MARK, 0);
    1
}

/// Comparer for `player_search_remove_player`: side by side over the result list; only the original runs when it shows
/// the box (no person, empty list, not listed) and when the last entry goes (the array is freed; plan: no array,
/// capacity and count 0).
pub(crate) unsafe extern "thiscall" fn compare_player_search_remove_player(this: usize, person: Staff) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, Staff) -> u32>(IDX_PLAYER_SEARCH_REMOVE_PLAYER);
    if player_search_find_result(this, person).is_err() {
        return o(this, person);
    }
    player_search_compare_results(this, || format!("player_search_remove_player({:#x}, person {:#x})", this, person.addr()), &[], |_| false,
        || o(this, person), || player_search_remove_player(this, person), |_| player_search_results_freed(this))
}

/// Empties the result list: the array is freed (pointer zeroed), the capacity, count and report mark are zeroed. With
/// `drop_club` set and an assigned club (> −1) that has a scouted club record, the assignment is cleared (−1) and the
/// record leaves the global list of club records and is deleted. Answers 1.
/// Original: `PLAYER_SEARCH::clear_results` (0x7b14a0, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_search_clear_results(this: usize, drop_club: u32) -> u32 {
    let results = read_usize(this + player_search_fields::RESULTS);
    if results != 0 {
        exe::crt_free(results);
        write_usize(this + player_search_fields::RESULTS, 0);
    }
    write_u32(this + SCOUT_DAY_RESULT_CAPACITY, 0);
    write_u32(this + player_search_fields::RESULT_COUNT, 0);
    write_u32(this + SCOUT_DAY_REPORT_MARK, 0);
    let record = read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD);
    if read_i32(this + player_search_fields::ASSIGNED_CLUB) > -1 && drop_club != 0 && record != 0 {
        covered!("sx17_2 clear the assigned club");
        write_i32(this + player_search_fields::ASSIGNED_CLUB, -1);
        player_search_delete_club_record(this, record);
    }
    1
}

/// Comparer for `player_search_clear_results`: it frees, so only the original runs, and the plan is checked: no array,
/// capacity, count and mark 0 and, when the club was to be dropped, no assigned club and no record.
pub(crate) unsafe extern "thiscall" fn compare_player_search_clear_results(this: usize, drop_club: u32) -> u32 {
    let drops = read_i32(this + player_search_fields::ASSIGNED_CLUB) > -1 && drop_club != 0
        && read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD) != 0;
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_PLAYER_SEARCH_CLEAR_RESULTS)(this, drop_club);
    let cleared = player_search_results_freed(this) && read_u32(this + SCOUT_DAY_REPORT_MARK) == 0
        && (!drops || (read_i32(this + player_search_fields::ASSIGNED_CLUB) == -1 && read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD) == 0));
    SCOREBOARD.record(r == 1 && cleared, || format!("player_search_clear_results({:#x}, {}) returned {} cleared {}", this, drop_club, r, cleared));
    r
}

/// Drops the results whose person is gone: for each entry (with `relink` set, its last update becomes today), the
/// person at its index (below the staff count − 16) must still fit it (`player_search_result_still_fits`). When not,
/// with `relink` the whole staff table is searched for the first person who fits the entry, and his index replaces the
/// entry's; otherwise (or when nobody fits) the entry is replaced by the last one. The list is then sorted again or,
/// empty, freed (an empty list from the start stays as it is). Answers 1.
/// Original: `PLAYER_SEARCH::purge_invalid_results` (0x7b1520, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_search_purge_invalid_results(this: usize, relink: u32) -> u32 {
    let count = this + player_search_fields::RESULT_COUNT;
    if read_i32(count) == 0 {
        return 1;
    }
    let mut k = 0;
    while k < read_i32(count) {
        let entry = player_search_result_at(this, k);
        if relink != 0 {
            let mut copy = [0u8; 8];
            exe::date_operator_3d(entry + search_result::LAST_UPDATE_DATE, copy.as_mut_ptr() as usize, G_CURRENT_DATE);
        }
        let id = read_i32(entry + search_result::STAFF_ID);
        let person = staff_at(id as isize);
        let fits = id >= 0 && id < read_i32(G_STAFF_COUNT) - 0x10 && !person.is_null() && player_search_result_still_fits(this, entry, person);
        if !fits && !(relink != 0 && player_search_relink_result(this, entry)) {
            covered!("sx17_2 drop an invalid result");
            player_search_drop_result(this, entry); // sx17_2: the invalid entry goes
            k -= 1;
        }
        k += 1;
    }
    player_search_sort_or_free_results(this);
    1
}

/// Comparer for `player_search_purge_invalid_results`: side by side over the result list; when every entry goes the
/// array is freed, so only the original's outcome is checked (no array, capacity and count 0).
pub(crate) unsafe extern "thiscall" fn compare_player_search_purge_invalid_results(this: usize, relink: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_PLAYER_SEARCH_PURGE_INVALID_RESULTS);
    player_search_compare_results(this, || format!("player_search_purge_invalid_results({:#x}, {})", this, relink), &[], |_| false,
        || o(this, relink), || player_search_purge_invalid_results(this, relink), |_| player_search_results_freed(this))
}

/// The order of the result list: by person index (+0xc), a null entry after everything.
/// Original: `player_search_compare_results_by_person` (0x7bce50, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_compare_results_by_person(a: usize, b: usize) -> i32 {
    if a == 0 {
        return 1;
    }
    if b == 0 {
        return -1;
    }
    read_i32(a + search_result::STAFF_ID).wrapping_sub(read_i32(b + search_result::STAFF_ID))
}

/// Comparer for `player_search_compare_results_by_person`: both run, the answers must match.
pub(crate) unsafe extern "C" fn compare_player_search_compare_results_by_person(a: usize, b: usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_PLAYER_SEARCH_COMPARE_RESULTS_BY_PERSON)(a, b);
    let n = player_search_compare_results_by_person(a, b);
    SCOREBOARD.record(r == n, || format!("player_search_compare_results_by_person({:#x}, {:#x}) original={} rust={}", a, b, r, n));
    r
}

/// Writes the formatted name of `person`, or of the owning manager when null, into the 201-byte name field at +0x70
/// (`database_format_staff_name`, style 1). Answers 1.
/// Original: `PLAYER_SEARCH::set_manager_name` (0x7ae780, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_search_set_manager_name(this: usize, person: Staff) -> u32 {
    let person = if person.is_null() { staff_at(read_i32(this + SCOUT_DAY_OWNER) as isize) } else { person };
    exe::database_format_staff_name(person, this + player_search_fields::MANAGER_NAME, 0xc9, 1); // sx17_3: the name field, 201 bytes
    1
}

/// Comparer for `player_search_set_manager_name`: side by side over the name field and the return.
pub(crate) unsafe extern "thiscall" fn compare_player_search_set_manager_name(this: usize, person: Staff) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, Staff) -> u32>(IDX_PLAYER_SEARCH_SET_MANAGER_NAME);
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(&[(this + player_search_fields::MANAGER_NAME, 0xc9)], || o(this, person),
        || player_search_set_manager_name(this, person));
    SCOREBOARD.record(same && r == n, || format!("player_search_set_manager_name({:#x}, {:#x}) {:?}", this, person.addr(), first_differences(&mo, &mr)));
    r
}

/// Copies the password of the human manager `person` (`HUMAN_MANAGER::get_password`) into the search at +0x139 and
/// answers 1; without a password (null or empty), the player_search.cpp "Error" box (line 0x131) and 0.
/// Original: `PLAYER_SEARCH::set_password` (0x7ae7d0, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_search_set_password(this: usize, person: Staff) -> u32 {
    let password = exe::human_manager_get_password(read_usize(G_HUMAN_MANAGER), person);
    if password == 0 || read_u8(password) == 0 {
        show_error_box(0xa701b0, 0x131); // player_search.cpp
        return 0;
    }
    praise_strcpy(this + player_search_fields::PASSWORD, password);
    1
}

/// Comparer for `player_search_set_password`: side by side over the password field (up to +0x16c) and the return;
/// without a password only the original runs (the box).
pub(crate) unsafe extern "thiscall" fn compare_player_search_set_password(this: usize, person: Staff) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, Staff) -> u32>(IDX_PLAYER_SEARCH_SET_PASSWORD);
    let password = exe::human_manager_get_password(read_usize(G_HUMAN_MANAGER), person);
    if password == 0 || read_u8(password) == 0 {
        return o(this, person);
    }
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(&[(this + player_search_fields::PASSWORD, 0x33)], || o(this, person),
        || player_search_set_password(this, person));
    SCOREBOARD.record(same && r == n, || format!("player_search_set_password({:#x}) {:?}", this, first_differences(&mo, &mr)));
    r
}

/// Sets the club a scout list watches: a scouted club record of another club leaves the global list of club records
/// and is deleted; the club is stored (`player_search_fields::ASSIGNED_CLUB`); with a club (> −1) and no record, a new
/// one (`operator new`, 0x51a8 bytes: the club id and the 50 player slots free, −1) joins the global list. A failed
/// allocation leaves no record.
/// Original: `PLAYER_SEARCH::set_assigned_club` (0x7b3d50, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_search_set_assigned_club(this: usize, club: i32) {
    let record = read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD);
    if record != 0 && club != read_i32(this + player_search_fields::ASSIGNED_CLUB) {
        covered!("sx17_3 replace the club record");
        exe::llist_remove(G_SCOUT_CLUB_TABLE_LIST, record);
        exe::crt_operator_delete(record);
        write_usize(this + player_search_fields::SCOUTED_CLUB_RECORD, 0);
    }
    write_i32(this + player_search_fields::ASSIGNED_CLUB, club);
    if club > -1 && read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD) == 0 {
        let record = exe::crt_operator_new(0x51a8);
        if record != 0 {
            write_i32(record, read_i32(this + player_search_fields::ASSIGNED_CLUB));
            for slot in 0..0x32 {
                write_i32(record + 4 + slot * 0x1a2, -1); // sx17_3: the slot is free
            }
            exe::llist_add_tail(G_SCOUT_CLUB_TABLE_LIST, record, 4);
        }
        write_usize(this + player_search_fields::SCOUTED_CLUB_RECORD, record);
    }
}

/// Comparer for `player_search_set_assigned_club`: it allocates and frees, so only the original runs, and the plan is
/// checked: the club stored and, with a club, a record of that club with its 50 slots free (when it is new).
pub(crate) unsafe extern "thiscall" fn compare_player_search_set_assigned_club(this: usize, club: i32) {
    let fresh = club > -1 && (read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD) == 0 || club != read_i32(this + player_search_fields::ASSIGNED_CLUB));
    original_fn::<unsafe extern "thiscall" fn(usize, i32)>(IDX_PLAYER_SEARCH_SET_ASSIGNED_CLUB)(this, club);
    let record = read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD);
    let ok = read_i32(this + player_search_fields::ASSIGNED_CLUB) == club
        && (!fresh || record == 0 || (read_i32(record) == club && (0..0x32).all(|k| read_i32(record + 4 + k * 0x1a2) == -1)));
    SCOREBOARD.record(ok, || format!("player_search_set_assigned_club({:#x}, {}) record {:#x}", this, club, record));
}

/// Copies a whole player search: the own result array is freed and the own scouted club record leaves the global list
/// and is deleted; the 0x2b0 bytes of `other` are copied over; with a capacity, a new result array (`malloc`; when it
/// fails: the box, line 0x127f, `game_fatal_cleanup` and `exit(-1)`) with `other`'s results copied; with a club record,
/// a new copy of it (`operator new`, 0x51a8 bytes) that joins the global list (0 when the allocation fails).
/// Defect of the original: without a capacity the copy keeps `other`'s result array pointer (both searches then share
/// and free the same array).
/// Original: `PLAYER_SEARCH::operator=` (0x7b7690, player_search.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn player_search_assign(this: usize, other: usize) {
    let results = read_usize(this + player_search_fields::RESULTS);
    if results != 0 {
        exe::crt_free(results);
        write_usize(this + player_search_fields::RESULTS, 0);
    }
    let record = read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD);
    if record != 0 {
        exe::llist_remove(G_SCOUT_CLUB_TABLE_LIST, record);
        exe::crt_operator_delete(record);
        write_usize(this + player_search_fields::SCOUTED_CLUB_RECORD, 0);
    }
    core::ptr::copy_nonoverlapping(other as *const u8, this as *mut u8, 0x2b0);
    let capacity = read_i32(this + SCOUT_DAY_RESULT_CAPACITY);
    if capacity > 0 {
        let array = exe::crt_malloc((capacity as u32).wrapping_mul(SCOUT_DAY_RESULT_SIZE as u32));
        write_usize(this + player_search_fields::RESULTS, array);
        if array == 0 {
            show_error_box(0xa701b0, 0x127f); // player_search.cpp
            exe::game_fatal_cleanup();
            exe::shared_noop_ret0_5a8f60();
            exe::crt_exit(-1);
        }
        let count = read_i32(this + player_search_fields::RESULT_COUNT);
        if count > 0 {
            core::ptr::copy_nonoverlapping(read_usize(other + player_search_fields::RESULTS) as *const u8, array as *mut u8,
                                           count as usize * SCOUT_DAY_RESULT_SIZE);
        }
    }
    if read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD) != 0 {
        covered!("sx17_3 copy the club record");
        let copy = exe::crt_operator_new(0x51a8);
        if copy != 0 {
            core::ptr::copy_nonoverlapping(read_usize(other + player_search_fields::SCOUTED_CLUB_RECORD) as *const u8, copy as *mut u8, 0x51a8);
            exe::llist_add_tail(G_SCOUT_CLUB_TABLE_LIST, copy, 4);
        }
        write_usize(this + player_search_fields::SCOUTED_CLUB_RECORD, copy);
    }
}

/// Comparer for `player_search_assign`: it allocates and frees, so only the original runs, and the plan is checked:
/// the record equal to `other` outside the two pointers, the results and the club record copied (own arrays when the
/// capacity is positive).
pub(crate) unsafe extern "thiscall" fn compare_player_search_assign(this: usize, other: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_PLAYER_SEARCH_ASSIGN)(this, other);
    let same_bytes = |a: usize, b: usize, n: usize| core::slice::from_raw_parts(a as *const u8, n) == core::slice::from_raw_parts(b as *const u8, n);
    let mut ok = same_bytes(this, other, player_search_fields::SCOUTED_CLUB_RECORD)
        && same_bytes(this + player_search_fields::SCOUT_NAME_REF, other + player_search_fields::SCOUT_NAME_REF, player_search_fields::RESULTS - 0x174)
        && same_bytes(this + player_search_fields::RESULT_CAPACITY, other + player_search_fields::RESULT_CAPACITY, 0x2b0 - 0x1f2);
    let count = read_i32(this + player_search_fields::RESULT_COUNT);
    if read_i32(this + SCOUT_DAY_RESULT_CAPACITY) > 0 && count > 0 {
        ok &= same_bytes(read_usize(this + player_search_fields::RESULTS), read_usize(other + player_search_fields::RESULTS), count as usize * SCOUT_DAY_RESULT_SIZE);
    }
    let (mine, theirs) = (read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD), read_usize(other + player_search_fields::SCOUTED_CLUB_RECORD));
    if mine != 0 {
        ok &= same_bytes(mine, theirs, 0x51a8);
    }
    SCOREBOARD.record(ok, || format!("player_search_assign({:#x}, {:#x})", this, other));
}

/// Reads the 0x16b-byte header of a saved search file into `out` (zeroed first) and answers whether it is a search file
/// of the list type `kind`: the magic 0x24a9e, version 1 and the type byte. Without a path, the player_search.cpp
/// "Error" box (line 0x1ef6) and 0; a file that does not open ("rb") or a short read, 0.
/// Original: `player_search_read_file_header` (0x7bcee0, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_read_file_header(path: usize, out: usize, kind: u32) -> u32 {
    core::ptr::write_bytes(out as *mut u8, 0, PLAYER_SEARCH_FILE_HEADER_SIZE);
    if path == 0 {
        show_error_box(0xa701b0, 0x1ef6); // player_search.cpp
        return 0;
    }
    let file = exe::crt_fopen(path, BADGE_OPEN_MODE);
    if file == 0 {
        return 0;
    }
    let read = exe::crt_fread(out, PLAYER_SEARCH_FILE_HEADER_SIZE as u32, 1, file);
    exe::crt_fclose(file);
    if read != 1 || read_u32(out) != PLAYER_SEARCH_FILE_MAGIC || read_u8(out + 4) != 1 {
        return 0;
    }
    (read_u8(out + 5) == kind as u8) as u32 // sx17_3: the list type must match
}

/// Comparer for `player_search_read_file_header`: the file is only read, so both run side by side over the header and
/// the answer; without a path only the original runs (the box).
pub(crate) unsafe extern "C" fn compare_player_search_read_file_header(path: usize, out: usize, kind: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, u32) -> u32>(IDX_PLAYER_SEARCH_READ_FILE_HEADER);
    if path == 0 {
        return o(path, out, kind);
    }
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(&[(out, PLAYER_SEARCH_FILE_HEADER_SIZE)], || o(path, out, kind),
        || player_search_read_file_header(path, out, kind));
    SCOREBOARD.record(same && r == n, || format!("player_search_read_file_header(kind {}) original={} rust={} {:?}", kind, r, n, first_differences(&mo, &mr)));
    r
}

/// The load dialog's filter for saved short lists (list type 1): see `player_search_filter_file`.
/// Original: `player_search_filter_short_list_file` (0x7bd010, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_filter_short_list_file(path: usize) -> u32 {
    player_search_filter_file(path, 1)
}

/// The load dialog's filter for saved quick searches (list type 2): see `player_search_filter_file`.
/// Original: `player_search_filter_quick_search_file` (0x7bd0d0, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_filter_quick_search_file(path: usize) -> u32 {
    player_search_filter_file(path, 2)
}

/// The load dialog's filter for saved staff searches (list type 3): see `player_search_filter_file`.
/// Original: `player_search_filter_staff_search_file` (0x7bd190, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_filter_staff_search_file(path: usize) -> u32 {
    player_search_filter_file(path, 3)
}

/// The load dialog's filter for saved scout searches (list type 4): see `player_search_filter_file`.
/// Original: `player_search_filter_scout_search_file` (0x7bd250, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_filter_scout_search_file(path: usize) -> u32 {
    player_search_filter_file(path, 4)
}

/// Comparer for `player_search_filter_short_list_file`.
pub(crate) unsafe extern "C" fn compare_player_search_filter_short_list_file(path: usize) -> u32 {
    player_search_compare_filter("player_search_filter_short_list_file", path, original_fn::<unsafe extern "C" fn(usize) -> u32>(IDX_PLAYER_SEARCH_FILTER_SHORT_LIST_FILE),
                                 player_search_filter_short_list_file)
}

/// Comparer for `player_search_filter_quick_search_file`.
pub(crate) unsafe extern "C" fn compare_player_search_filter_quick_search_file(path: usize) -> u32 {
    player_search_compare_filter("player_search_filter_quick_search_file", path, original_fn::<unsafe extern "C" fn(usize) -> u32>(IDX_PLAYER_SEARCH_FILTER_QUICK_SEARCH_FILE),
                                 player_search_filter_quick_search_file)
}

/// Comparer for `player_search_filter_staff_search_file`.
pub(crate) unsafe extern "C" fn compare_player_search_filter_staff_search_file(path: usize) -> u32 {
    player_search_compare_filter("player_search_filter_staff_search_file", path, original_fn::<unsafe extern "C" fn(usize) -> u32>(IDX_PLAYER_SEARCH_FILTER_STAFF_SEARCH_FILE),
                                 player_search_filter_staff_search_file)
}

/// Comparer for `player_search_filter_scout_search_file`.
pub(crate) unsafe extern "C" fn compare_player_search_filter_scout_search_file(path: usize) -> u32 {
    player_search_compare_filter("player_search_filter_scout_search_file", path, original_fn::<unsafe extern "C" fn(usize) -> u32>(IDX_PLAYER_SEARCH_FILTER_SCOUT_SEARCH_FILE),
                                 player_search_filter_scout_search_file)
}

/// Sets a scout list to an assignment and builds its targets. The list needs its scout (`get_scout`, else 0 with no
/// box) and must be a scout list (type 4, else the player_search.cpp "Error" box, line 0x18e, and 0). The assignment
/// is the first valid argument (`player_search_pick_assignment`; none: the box, line 0x21d, and 0); the title is
/// written (`player_search_write_assignment_title`) and the nation, region and competition fields set (the others −1).
/// A nation, region or youth assignment ends in 1..3 days, a competition one as `player_search_watch_competition`
/// says; the youth flag (+0x199) or the next opponent (+0x19d) are stored for those; the next opposition ends
/// tomorrow and counts one report already done, the others none. Then the targets are built
/// (`PLAYER_SEARCH::build_scout_targets`) and the SearchFilters record reset to its defaults. Answers 1.
/// Original: `PLAYER_SEARCH::start_scout_assignment` (0x7ae9c0, player_search.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn player_search_start_scout_assignment(this: usize, nation: u32, region: u32, comp: u32, youth: u32, opponent: u32) -> u32 {
    if get_scout(this) == 0 {
        return 0;
    }
    if read_u8(this + player_search_fields::LIST_TYPE) != 4 {
        show_error_box(0xa701b0, 0x18e); // player_search.cpp
        return 0;
    }
    let Some(assignment) = player_search_pick_assignment(nation, region, comp, youth, opponent) else {
        show_error_box(0xa701b0, 0x21d); // player_search.cpp
        return 0;
    };
    player_search_write_assignment_title(this + player_search_fields::TITLE, assignment);
    let (n, r, c) = match assignment {
        ScoutAssignment::Nation(k) => (k, -1, -1),
        ScoutAssignment::Region(k) => (-1, k as u8 as i8, -1),
        ScoutAssignment::Competition(k) => (-1, -1, k),
        _ => (-1, -1, -1),
    };
    write_i32(this + player_search_fields::ASSIGNED_NATION, n);
    write_i8(this + player_search_fields::ASSIGNED_REGION, r);
    write_i32(this + player_search_fields::ASSIGNED_COMP, c);
    let mut reports = 0;
    match assignment {
        ScoutAssignment::Competition(k) => player_search_watch_competition(this, k),
        ScoutAssignment::Youth(flag) => {
            write_u32(this + player_search_fields::ASSIGNED_BASE, flag);
            player_search_end_in_a_few_days(this);
        }
        ScoutAssignment::NextOpposition(flag) => {
            covered!("sx17_4 next opposition");
            write_u32(this + player_search_fields::ASSIGNED_OPPONENT, flag);
            let (mut date, mut copy) = ([0u8; 8], [0u8; 8]);
            let end = exe::date_add_days(G_CURRENT_DATE, date.as_mut_ptr() as usize, 1);
            exe::date_operator_3d(this + player_search_fields::SCOUTING_END_DATE, copy.as_mut_ptr() as usize, end);
            reports = 1;
        }
        _ => player_search_end_in_a_few_days(this),
    }
    write_u8(this + SCOUT_DAY_REPORTS_DONE, reports);
    let build: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_PLAYER_SEARCH_BUILD_SCOUT_TARGETS);
    build(this);
    finder_call0(FINDER_FILTERS_SET_DEFAULTS, this + player_search_fields::SEARCH_FILTERS);
    1
}

/// Comparer for `player_search_start_scout_assignment`: it draws the days and builds the targets (allocates and draws),
/// so only the original runs, and the plan is checked: the title the copy writes for the arguments
/// (`player_search_write_assignment_title` into a local buffer), the nation, region and competition fields, the youth
/// or opponent flag, the reports done and, outside the competition, the scouting end 1..3 days away (1 for the next
/// opposition).
pub(crate) unsafe extern "thiscall" fn compare_player_search_start_scout_assignment(this: usize, nation: u32, region: u32, comp: u32, youth: u32, opponent: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> u32>(IDX_PLAYER_SEARCH_START_SCOUT_ASSIGNMENT);
    let plan = if get_scout(this) != 0 && read_u8(this + player_search_fields::LIST_TYPE) == 4 {
        player_search_pick_assignment(nation, region, comp, youth, opponent)
    } else {
        None
    };
    let r = o(this, nation, region, comp, youth, opponent);
    let Some(assignment) = plan else {
        SCOREBOARD.record(r == 0, || format!("player_search_start_scout_assignment({:#x}) without an assignment returned {}", this, r));
        return r;
    };
    let mut title = [0u8; 0x100];
    player_search_write_assignment_title(title.as_mut_ptr() as usize, assignment);
    let len = c_string_len(title.as_ptr() as usize) + 1;
    let mut ok = r == 1 && core::slice::from_raw_parts((this + player_search_fields::TITLE) as *const u8, len) == &title[..len];
    let fields = (read_i32(this + player_search_fields::ASSIGNED_NATION), read_i8(this + player_search_fields::ASSIGNED_REGION),
                  read_i32(this + player_search_fields::ASSIGNED_COMP));
    let end = read_u32(this + player_search_fields::SCOUTING_END_DATE);
    let days = (1..=3).find(|&d| {
        let mut date = [0u8; 8];
        read_u32(exe::date_add_days(G_CURRENT_DATE, date.as_mut_ptr() as usize, d)) == end
    }).unwrap_or(0);
    ok &= match assignment {
        ScoutAssignment::Nation(k) => fields == (k, -1, -1) && (1..=3).contains(&days),
        ScoutAssignment::Region(k) => fields == (-1, k as u8 as i8, -1) && (1..=3).contains(&days),
        ScoutAssignment::Competition(k) => fields == (-1, -1, k),
        ScoutAssignment::Youth(flag) => fields == (-1, -1, -1) && read_u32(this + player_search_fields::ASSIGNED_BASE) == flag && (1..=3).contains(&days),
        ScoutAssignment::NextOpposition(flag) => fields == (-1, -1, -1) && read_u32(this + player_search_fields::ASSIGNED_OPPONENT) == flag && days == 1,
    };
    let reports = read_u8(this + SCOUT_DAY_REPORTS_DONE);
    ok &= reports == matches!(assignment, ScoutAssignment::NextOpposition(_)) as u8;
    SCOREBOARD.record(ok, || format!("player_search_start_scout_assignment({:#x}, {:?}) returned {} fields {:?} days {} reports {}", this, assignment, r, fields, days, reports));
    r
}

/// Ends a scout list's assignment: it must be a scout list (type 4) with its scout (`get_scout`), else the
/// player_search.cpp "Error" box (line 0x237) and 0. The assigned club becomes −1 and its scouted club record leaves the
/// global list and is deleted; the nation, region, competition and target club become −1, the youth and opponent
/// flags 0. Answers 1.
/// Original: `PLAYER_SEARCH::clear_scout_assignment` (0x7aee80, player_search.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn player_search_clear_scout_assignment(this: usize) -> u32 {
    if read_u8(this + player_search_fields::LIST_TYPE) != 4 || get_scout(this) == 0 {
        show_error_box(0xa701b0, 0x237); // player_search.cpp
        return 0;
    }
    write_i32(this + player_search_fields::ASSIGNED_CLUB, -1);
    let record = read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD);
    if record != 0 {
        exe::llist_remove(G_SCOUT_CLUB_TABLE_LIST, record);
        exe::crt_operator_delete(record);
        write_usize(this + player_search_fields::SCOUTED_CLUB_RECORD, 0);
    }
    write_i32(this + player_search_fields::ASSIGNED_NATION, -1);
    write_i8(this + player_search_fields::ASSIGNED_REGION, -1);
    write_i32(this + player_search_fields::ASSIGNED_COMP, -1);
    write_u32(this + player_search_fields::ASSIGNED_BASE, 0);
    write_u32(this + player_search_fields::ASSIGNED_OPPONENT, 0);
    write_i32(this + SCOUT_DAY_TARGET_CLUB, -1); // sx17_4: no target club
    1
}

/// Comparer for `player_search_clear_scout_assignment`: it deletes the club record, so only the original runs, and the
/// plan is checked: with a scout list and its scout, every assignment field cleared and no record; otherwise 0.
pub(crate) unsafe extern "thiscall" fn compare_player_search_clear_scout_assignment(this: usize) -> u32 {
    let clears = read_u8(this + player_search_fields::LIST_TYPE) == 4 && get_scout(this) != 0;
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_PLAYER_SEARCH_CLEAR_SCOUT_ASSIGNMENT)(this);
    let cleared = read_i32(this + player_search_fields::ASSIGNED_CLUB) == -1 && read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD) == 0
        && read_i32(this + player_search_fields::ASSIGNED_NATION) == -1 && read_i8(this + player_search_fields::ASSIGNED_REGION) == -1
        && read_i32(this + player_search_fields::ASSIGNED_COMP) == -1 && read_u32(this + player_search_fields::ASSIGNED_BASE) == 0
        && read_u32(this + player_search_fields::ASSIGNED_OPPONENT) == 0 && read_i32(this + SCOUT_DAY_TARGET_CLUB) == -1;
    SCOREBOARD.record(if clears { r == 1 && cleared } else { r == 0 }, || format!("player_search_clear_scout_assignment({:#x}) returned {} cleared {}", this, r, cleared));
    r
}

/// The assists of all the stored matches of a watched player's ring.
/// Original: `player_search_slot_sum_assists` (0x7bd8c0, player_search.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn player_search_slot_sum_assists(this: usize) -> u16 {
    player_search_slot_sum(this, scouted_match_entry::ASSISTS)
}

/// Comparer for `player_search_slot_sum_assists`: both run, the sums must match.
pub(crate) unsafe extern "thiscall" fn compare_player_search_slot_sum_assists(this: usize) -> u16 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u16>(IDX_PLAYER_SEARCH_SLOT_SUM_ASSISTS)(this);
    let n = player_search_slot_sum_assists(this);
    SCOREBOARD.record(r == n, || format!("player_search_slot_sum_assists({:#x}) original={} rust={}", this, r, n));
    r
}

/// The goals conceded in all the stored matches of a watched player's ring.
/// Original: `player_search_slot_sum_goals_conceded` (0x7bd910, player_search.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn player_search_slot_sum_goals_conceded(this: usize) -> u16 {
    player_search_slot_sum(this, scouted_match_entry::GOALS_CONCEDED)
}

/// Comparer for `player_search_slot_sum_goals_conceded`: both run, the sums must match.
pub(crate) unsafe extern "thiscall" fn compare_player_search_slot_sum_goals_conceded(this: usize) -> u16 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u16>(IDX_PLAYER_SEARCH_SLOT_SUM_GOALS_CONCEDED)(this);
    let n = player_search_slot_sum_goals_conceded(this);
    SCOREBOARD.record(r == n, || format!("player_search_slot_sum_goals_conceded({:#x}) original={} rust={}", this, r, n));
    r
}

/// The average match grade (`scouted_match_entry::MATCH_GRADE`, unsigned) of a watched player's stored matches: the
/// sum as a 16-bit signed number over the count, in the x87; `rdata::F64_0` without matches.
/// Original: `player_search_slot_average_rating` (0x7bd960, player_search.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn player_search_slot_average_rating(this: usize) -> f64 {
    let count = read_i8(this + scouted_player_slot::HISTORY_COUNT);
    let mut k = read_u8(this + scouted_player_slot::HISTORY_START);
    let mut sum = 0i32;
    for _ in 0..count.max(0) {
        sum += read_u8(player_search_slot_match(this, k) + scouted_match_entry::MATCH_GRADE) as i32;
        k = k.wrapping_add(1);
        if k == 10 {
            k = 0;
        }
    }
    if count == 0 {
        return read_f64(rdata::F64_0);
    }
    sum as i16 as f64 / count as f64 // sx17_4: the average grade
}

/// Comparer for `player_search_slot_average_rating`: both run, the averages must be the same bits.
pub(crate) unsafe extern "thiscall" fn compare_player_search_slot_average_rating(this: usize) -> f64 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> f64>(IDX_PLAYER_SEARCH_SLOT_AVERAGE_RATING)(this);
    let n = player_search_slot_average_rating(this);
    SCOREBOARD.record(r.to_bits() == n.to_bits(), || format!("player_search_slot_average_rating({:#x}) original={} rust={}", this, r, n));
    r
}

/// Adds the players of the owning manager's club squad (`database_collect_club_squad`, 50 slots) to the result list as
/// own squad entries (flag 2), unless the filters leave the own club out (`FILTER_EXCLUDE_OWN_CLUB`; then 0) or the
/// manager has no club (0). With a reserve squad (`database_club_has_reserve_squad`) the filters may leave out the
/// reserve (playing squad bit 2) or the first team (bit 1); otherwise, with a linked B team (`club_get_linked_b_team`),
/// the players contracted to the B team or to the club. Each entry is built by `player_search_fill_result` and, when the
/// person is not listed yet (binary search), appended (the box line 0x6e0 when the array cannot grow) and the list
/// sorted. Answers 1.
/// Defect of the original: the entry's byte +0x2b is never set (the stack leftover goes into the list).
/// Original: `PLAYER_SEARCH::add_own_squad` (0x7b0e40, player_search.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn player_search_add_own_squad(this: usize) -> u32 {
    let mut entry = [0u8; SCOUT_DAY_RESULT_SIZE];
    let e = entry.as_mut_ptr() as usize;
    exe::date_date_54a110(e + search_result::NAME_REF_DATE);
    exe::date_date_54a110(e + search_result::LAST_UPDATE_DATE);
    if read_u32(this + PLAYER_SEARCH_FILTERS + 4) & FILTER_EXCLUDE_OWN_CLUB != 0 {
        return 0;
    }
    let club = staff_at(read_i32(this + SCOUT_DAY_OWNER) as isize).club_job();
    if club.is_null() {
        return 0;
    }
    let b_team = exe::club_get_linked_b_team(club, core::ptr::null_mut(), 1);
    let mut squad = [0usize; 0x32];
    exe::database_collect_club_squad(club, squad.as_mut_ptr(), 0);
    for &slot in squad.iter() {
        if slot == 0 {
            continue;
        }
        let player = Staff(slot);
        let masks = read_u32(this + PLAYER_SEARCH_FILTERS + 4);
        let excluded = if exe::database_club_has_reserve_squad(club) != 0 {
            (masks & FILTER_EXCLUDE_RESERVES != 0 && player.playing_squad() & 2 != 0)
                || (masks & FILTER_EXCLUDE_FIRST_TEAM != 0 && player.playing_squad() & 1 != 0)
        } else if b_team != 0 {
            (masks & FILTER_EXCLUDE_RESERVES != 0 && player.club_job().addr() == b_team)
                || (masks & FILTER_EXCLUDE_FIRST_TEAM != 0 && player.club_job() == club)
        } else {
            false
        };
        if excluded {
            continue;
        }
        player_search_fill_result(this, e, player, 2, 0); // the own squad flag
        let count = read_u32(this + player_search_fields::RESULT_COUNT);
        if count != 0 && exe::crt_bsearch(e, read_usize(this + player_search_fields::RESULTS), count, SCOUT_DAY_RESULT_SIZE as u32,
                                          player_search_compare_results_by_person as *const () as usize) != 0 {
            continue;
        }
        covered!("sx17_5 add an own squad player");
        player_search_append_result(this, e, 0x6e0);
        player_search_sort_results(this);
    }
    1
}

/// Comparer for `player_search_add_own_squad`: side by side over the result list (`player_search_compare_results`),
/// ignoring the byte +0x2b of the own squad entries (the original's stack leftover); when the array grows (realloc)
/// only the original runs and the capacity must have grown by steps of 250.
pub(crate) unsafe extern "thiscall" fn compare_player_search_add_own_squad(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_PLAYER_SEARCH_ADD_OWN_SQUAD);
    player_search_compare_results(this, || format!("player_search_add_own_squad({:#x})", this), &[], |e| e[0x20] & 2 != 0,
        || o(this), || player_search_add_own_squad(this), |(_, capacity, _)| {
            let now = read_i32(this + SCOUT_DAY_RESULT_CAPACITY);
            now >= read_i32(this + player_search_fields::RESULT_COUNT) && (now - capacity) % 250 == 0
        })
}

/// Refreshes the search results and hands them to the screen: without a list, the player_search.cpp "Error" box
/// (line 0x29a) and 0. The list is emptied (`LLIST::clear`). A quick or staff search (types 2, 3) collects the known
/// people again when it is empty or its first result was not updated today. With an assigned club and its scouted
/// club record, the departed players are dropped from the record (`player_search_forget_departed`) and the result
/// list emptied. The own squad is added (`add_own_squad`) and, with the club record, each recorded player
/// (`add_player`). With results: the invalid ones dropped (`purge_invalid_results`), those that pass the filters copied
/// (`player_search_filter_results`; `outside_own_squad` set when one is not of the own squad), filled for the order and
/// sorted with `order` when given, and each appended to `list` (0x2d bytes); a failed copy buffer shows the box (line
/// 0x2dc) and exits. Last, the own squad entries leave the result list (`remove_own_squad`). Answers how many results
/// were looked at.
/// Original: `PLAYER_SEARCH::get_result_list` (0x7af160, player_search.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn player_search_get_result_list(this: usize, list: usize, outside_own_squad: *mut u32, order: usize) -> u32 {
    if list == 0 {
        show_error_box(0xa701b0, 0x29a); // player_search.cpp
        return 0;
    }
    exe::llist_clear(list);
    if matches!(read_u8(this + player_search_fields::LIST_TYPE), 2 | 3) {
        let results = read_usize(this + player_search_fields::RESULTS);
        if read_u32(this + player_search_fields::RESULT_COUNT) == 0
            || exe::date_operator_3d_3d(results + search_result::LAST_UPDATE_DATE, read_u32(G_CURRENT_DATE), read_u32(G_CURRENT_DATE + 4)) == 0 {
            covered!("sx17_5 collect the known people again");
            player_search_collect_known_people(this);
        }
    }
    let watches_club = || read_i32(this + player_search_fields::ASSIGNED_CLUB) > -1 && read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD) != 0;
    if watches_club() {
        player_search_forget_departed(read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD));
        let results = read_usize(this + player_search_fields::RESULTS);
        if results != 0 {
            exe::crt_free(results);
            write_usize(this + player_search_fields::RESULTS, 0);
        }
        write_u32(this + SCOUT_DAY_RESULT_CAPACITY, 0);
        write_u32(this + player_search_fields::RESULT_COUNT, 0);
        write_u32(this + SCOUT_DAY_REPORT_MARK, 0);
    }
    player_search_add_own_squad(this);
    *outside_own_squad = 0;
    if watches_club() {
        let record = read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD);
        for k in 0..0x32 {
            let id = read_i32(record + 4 + k * 0x1a2);
            if id != -1 {
                player_search_add_player(this, staff_at(id as isize));
            }
        }
    }
    let mut seen = 0;
    let count = read_u32(this + player_search_fields::RESULT_COUNT);
    if count != 0 {
        let copy = exe::crt_malloc(count.wrapping_mul(SCOUT_DAY_RESULT_SIZE as u32));
        if copy == 0 {
            show_error_box(0xa701b0, 0x2dc); // player_search.cpp
            exe::game_fatal_cleanup();
            exe::shared_noop_ret0_5a8f60();
            exe::crt_exit(-1);
        }
        exe::player_search_purge_invalid_results(this, 0);
        let (n, looked_at) = player_search_filter_results(this, copy, outside_own_squad);
        seen = looked_at;
        if n > 0 {
            if order != 0 {
                player_search_prepare_order(this, copy, n, order);
                exe::crt_qsort(copy, n as u32, SCOUT_DAY_RESULT_SIZE as u32, order);
            }
            for k in 0..n as usize {
                exe::llist_add_tail(list, copy + k * SCOUT_DAY_RESULT_SIZE, SCOUT_DAY_RESULT_SIZE as u32);
            }
        }
        exe::crt_free(copy);
    }
    player_search_remove_own_squad(this);
    seen as u32
}

/// Comparer for `player_search_get_result_list`: it fills the screen's list (allocates), may collect the people again
/// and frees, so only the original runs, and the plan is checked: the list holds at most the results looked at and no
/// own squad entry is left in the result list.
pub(crate) unsafe extern "thiscall" fn compare_player_search_get_result_list(this: usize, list: usize, outside_own_squad: *mut u32, order: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, *mut u32, usize) -> u32>(IDX_PLAYER_SEARCH_GET_RESULT_LIST)(this, list, outside_own_squad, order);
    if list == 0 {
        return r;
    }
    let listed = Llist(list).count() as i32;
    let own_left = (0..read_i32(this + player_search_fields::RESULT_COUNT)).any(|k| {
        read_u8(read_usize(this + player_search_fields::RESULTS) + k as usize * SCOUT_DAY_RESULT_SIZE + search_result::FLAGS) & 2 != 0
    });
    SCOREBOARD.record(listed <= r as i32 && !own_left, || format!("player_search_get_result_list({:#x}) returned {} listed {} own squad left {}", this, r, listed, own_left));
    r
}

/// Rebuilds the result list with the people the owning manager knows: no manager, the player_search.cpp "Error" box
/// (line 0x3eb) and 0; no nation to look from (`player_search_viewing_nation`), the box (line 0x3fd) and 0. The list is
/// emptied; every person outside the manager's club (by contract, `player_search_contract_club`) and not listed yet
/// (`contains_player`) is taken when a staff search (type 3) finds a non-player, or another search a player the manager
/// knows (`player_search_knows_player`): the entry (`player_search_fill_result`) has as rating the reputation the
/// manager sees of a non-player (0 for others) and is appended (the box line 0x470 when the array cannot grow). The
/// list is sorted; then the results of the manager's other lists (`SCOUT_MANAGER::get_edit_session`: 10 searches from
/// +1, types other than 2 and 3) outside his club go in through `add_result`, and the list is sorted again. Answers 1.
/// Defect of the original: the entries' byte +0x2b is never set (the stack leftover goes into the list).
/// Original: `PLAYER_SEARCH::collect_known_people` (0x7afa70, player_search.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn player_search_collect_known_people(this: usize) -> u32 {
    let mut entry = [0u8; SCOUT_DAY_RESULT_SIZE];
    let e = entry.as_mut_ptr() as usize;
    exe::date_date_54a110(e + search_result::NAME_REF_DATE);
    exe::date_date_54a110(e + search_result::LAST_UPDATE_DATE);
    let owner = staff_at(read_i32(this + SCOUT_DAY_OWNER) as isize);
    if owner.is_null() {
        show_error_box(0xa701b0, 0x3eb); // player_search.cpp
        return 0;
    }
    let own_club = owner.club_job();
    let view = player_search_viewing_nation(owner);
    if view == 0 {
        show_error_box(0xa701b0, 0x3fd); // player_search.cpp
        return 0;
    }
    let results = read_usize(this + player_search_fields::RESULTS);
    if results != 0 {
        exe::crt_free(results);
        write_usize(this + player_search_fields::RESULTS, 0);
    }
    write_u32(this + SCOUT_DAY_RESULT_CAPACITY, 0);
    write_u32(this + player_search_fields::RESULT_COUNT, 0);
    write_u32(this + SCOUT_DAY_REPORT_MARK, 0);
    let staff_search = read_u8(this + player_search_fields::LIST_TYPE) == 3;
    for id in 0..read_i32(G_STAFF_COUNT) {
        let person = staff_at(id as isize);
        let club = player_search_contract_club(person);
        if !own_club.is_null() && club == own_club.addr() {
            continue;
        }
        let known = if staff_search {
            if person.non_player().is_null() { None } else { Some(true) }
        } else if person.player().is_null() {
            None
        } else {
            player_search_knows_player(owner, own_club, view, person, club)
        };
        let Some(known) = known else { continue };
        if contains_player(this, person.addr()) != 0 || !known {
            continue;
        }
        let rating = if person.non_player().is_null() { 0 } else { exe::database_get_staff_reputation_for_viewer(person, owner, 1) as i32 };
        player_search_fill_result(this, e, person, 0, rating);
        player_search_append_result(this, e, 0x470);
    }
    player_search_sort_results(this);
    let session = get_edit_session(read_usize(G_SCOUT_MANAGER), owner.addr());
    for k in 0..10 {
        let list = session + 1 + k * 0x2b0;
        if matches!(read_u8(list + player_search_fields::LIST_TYPE), 2 | 3) {
            continue;
        }
        let mut j = 0;
        while j < read_i32(list + player_search_fields::RESULT_COUNT) {
            let entry = read_usize(list + player_search_fields::RESULTS) + j as usize * SCOUT_DAY_RESULT_SIZE;
            let club = player_search_contract_club(staff_at(read_i32(entry + search_result::STAFF_ID) as isize));
            if own_club.is_null() || club != own_club.addr() {
                player_search_add_result(this, entry);
            }
            j += 1;
        }
    }
    if read_u32(this + player_search_fields::RESULT_COUNT) != 0 {
        player_search_sort_results(this);
    }
    1
}

/// Comparer for `player_search_collect_known_people`: the original builds its list first; then the copy builds its own
/// from the same empty start (the original already freed the old array), the two lists are compared (the byte +0x2b
/// left aside: the original leaves it unset), the copy's array is freed and the original's put back. Without a manager
/// or a nation to look from only the original runs (the box).
pub(crate) unsafe extern "thiscall" fn compare_player_search_collect_known_people(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_PLAYER_SEARCH_COLLECT_KNOWN_PEOPLE);
    let owner = staff_at(read_i32(this + SCOUT_DAY_OWNER) as isize);
    if owner.is_null() || player_search_viewing_nation(owner) == 0 {
        return o(this);
    }
    let r = o(this);
    let header = crate::comparison::MemorySnapshot::read(&[(this + player_search_fields::RESULTS, 0xc), (this + SCOUT_DAY_REPORT_MARK, 4)]);
    let list = |this: usize| -> Vec<u8> {
        let n = read_i32(this + player_search_fields::RESULT_COUNT).max(0) as usize * SCOUT_DAY_RESULT_SIZE;
        let mut v = core::slice::from_raw_parts(read_usize(this + player_search_fields::RESULTS) as *const u8, n).to_vec();
        v.chunks_exact_mut(SCOUT_DAY_RESULT_SIZE).for_each(|e| e[0x2b] = 0);
        v
    };
    let original_list = list(this);
    write_usize(this + player_search_fields::RESULTS, 0);
    write_u32(this + SCOUT_DAY_RESULT_CAPACITY, 0);
    write_u32(this + player_search_fields::RESULT_COUNT, 0);
    let n = crate::rng::pause_trace(|| player_search_collect_known_people(this));
    let copy_list = list(this);
    let capacity = read_u32(this + SCOUT_DAY_RESULT_CAPACITY);
    exe::crt_free(read_usize(this + player_search_fields::RESULTS));
    header.write_back();
    let same = r == n && original_list == copy_list && capacity == read_u32(this + SCOUT_DAY_RESULT_CAPACITY);
    SCOREBOARD.record(same, || {
        let k = original_list.iter().zip(copy_list.iter()).position(|(a, b)| a != b);
        format!("player_search_collect_known_people({:#x}) original={} rust={} lengths {}/{} first difference at {:?}", this, r, n,
                original_list.len(), copy_list.len(), k)
    });
    r
}

/// Saves the search to a file ("wb"): the header (+5, 0x16b bytes); for lists other than quick and staff searches,
/// the result capacity, count and results; the SearchFilters record; its nationality and based-in nations as names
/// (`player_search_write_nation_filter`); the filter record; the assigned club and, with one (> −1), the scouted club
/// record (0x51a8 bytes, unchecked); and the Windows end marker (`utils_append_u32_to_file`). The file is closed, the
/// title becomes the file's name and the flags are set (`player_search_file_flags`); answers 1. No path, a file that
/// does not open or a short write: unless `quiet`, the player_search.cpp "Error" box (lines 0xad2, 0xaf3, 0xaf6, 0xafc,
/// 0xaff, 0xb06, 0xb0b, 0xb13/0xb14/0xb19, 0xb20/0xb21/0xb26, 0xb2a, 0xb2d); the file closed and 0.
/// Original: `PLAYER_SEARCH::save_to_file` (0x7b3660, player_search.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn player_search_save_to_file(this: usize, path: usize, quiet: u32) -> u32 {
    if path == 0 {
        return player_search_file_failed(0, quiet, 0xad2);
    }
    let file = exe::crt_fopen(path, WRITE_BINARY_MODE);
    if file == 0 {
        return player_search_file_failed(0, quiet, 0xaf3);
    }
    let write = |offset: usize, size: u32, count: u32| exe::crt_fwrite(this + offset, size, count, file) == count;
    if !write(5, SEARCH_FILE_HEADER_SIZE as u32, 1) {
        return player_search_file_failed(file, quiet, 0xaf6);
    }
    if !matches!(read_u8(this + player_search_fields::LIST_TYPE), 2 | 3) {
        if !write(SCOUT_DAY_RESULT_CAPACITY, 4, 1) {
            return player_search_file_failed(file, quiet, 0xafc);
        }
        if !write(player_search_fields::RESULT_COUNT, 4, 1) {
            return player_search_file_failed(file, quiet, 0xaff);
        }
        let count = read_i32(this + player_search_fields::RESULT_COUNT);
        if count > 0 && exe::crt_fwrite(read_usize(this + player_search_fields::RESULTS), SCOUT_DAY_RESULT_SIZE as u32, count as u32, file) != count as u32 {
            return player_search_file_failed(file, quiet, 0xb06);
        }
    }
    if !write(SEARCH_FILE_FILTERS, 0x99, 1) {
        return player_search_file_failed(file, quiet, 0xb0b);
    }
    let filters = this + SEARCH_FILE_FILTERS;
    let nations = player_search_write_nation_filter(file, read_i32(filters + SEARCH_FILTER_NATIONALITY), (0xb13, 0xb14, 0xb19))
        .and_then(|()| player_search_write_nation_filter(file, read_i32(filters + SEARCH_FILTER_BASED_IN), (0xb20, 0xb21, 0xb26)));
    if let Err(line) = nations {
        return player_search_file_failed(file, quiet, line);
    }
    if !write(0x293, 0x11, 1) {
        return player_search_file_failed(file, quiet, 0xb2a);
    }
    if !write(player_search_fields::ASSIGNED_CLUB, 4, 1) {
        return player_search_file_failed(file, quiet, 0xb2d);
    }
    if read_i32(this + player_search_fields::ASSIGNED_CLUB) > -1 {
        covered!("sx17_6 save the club record");
        exe::crt_fwrite(read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD), 0x51a8, 1, file);
    }
    let append: unsafe extern "C" fn(usize, u32) = core::mem::transmute(FN_UTILS_APPEND_U32_TO_FILE);
    append(file, SEARCH_FILE_WINDOWS_MARKER);
    exe::crt_fclose(file);
    player_search_title_from_path(this, path);
    player_search_file_flags(this);
    1
}

/// Comparer for `player_search_save_to_file`: it writes a file, so only the original runs, and the plan is checked when
/// it answers 1: the file starts with the search's header (+5, 0x16b bytes) and the flags are set.
pub(crate) unsafe extern "thiscall" fn compare_player_search_save_to_file(this: usize, path: usize, quiet: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_PLAYER_SEARCH_SAVE_TO_FILE)(this, path, quiet);
    if r == 0 {
        return r;
    }
    let mut header = [0u8; SEARCH_FILE_HEADER_SIZE];
    let file = exe::crt_fopen(path, BADGE_OPEN_MODE);
    let read = file != 0 && exe::crt_fread(header.as_mut_ptr() as usize, SEARCH_FILE_HEADER_SIZE as u32, 1, file) == 1;
    if file != 0 {
        exe::crt_fclose(file);
    }
    let ok = read && header[..] == *core::slice::from_raw_parts((this + 5) as *const u8, SEARCH_FILE_HEADER_SIZE)
        && read_u32(this + SCOUT_DAY_REPORT_MARK) == 1 && read_u32(this + player_search_fields::FILE_LINKED) == 1 && read_u32(this + player_search_fields::HAS_PASSWORD) == (read_u8(this + player_search_fields::PASSWORD) != 0) as u32;
    SCOREBOARD.record(ok, || format!("player_search_save_to_file({:#x}) header written {} flags {:?}", this, read,
                                     (read_u32(this + SCOUT_DAY_REPORT_MARK), read_u32(this + player_search_fields::HAS_PASSWORD), read_u32(this + player_search_fields::FILE_LINKED))));
    r
}

/// Loads a search from a file ("rb"): a Mac file (`SEARCH_FILE_MAC_MARKER`) shows, unless `quiet`, its own "Error" box
/// and answers 0. The header must have the magic 0x24a9e, version 1 and this search's list type; it replaces +5..+0x16f
/// and the stored game seed (+0x16c) is compared with this game's (`G_GAME_RANDOM_SEED`, then stored). For lists other
/// than quick and staff searches: the result capacity and count, the old results freed and the new ones read (a failed
/// allocation shows the box, line 0xa25, and exits). The SearchFilters record, its nationality and based-in nations by
/// name (`player_search_read_nation_filter`, `SearchFilters::set_nationality_nation` / `set_based_nation`), the filter
/// record and the assigned club: below −1 none; a club another search of the session watches
/// (`is_club_in_session_searches`) none; a club from another game (another seed) none. With a club a new scouted club
/// record is read (listed when it reads whole); without one the old record is deleted. The file is closed, the title
/// becomes its name, the region and competition are cleared and, for lists other than quick and staff searches, the
/// invalid results dropped (relinked when the file is from another game); the flags are set; answers 1. No path, a
/// file that does not open, a bad header or a short read: unless `quiet` the player_search.cpp "Error" box (lines
/// 0x9e2, 0x9e6, 0x9f8, 0x9fc, 0xa00, 0xa04, 0xa11, 0xa14, 0xa2c, 0xa32, 0xa35, 0xa3b, 0xa45, 0xa4b, 0xa57, 0xa5d); the
/// file closed and 0.
/// Original: `PLAYER_SEARCH::load_from_file` (0x7b2bf0, player_search.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn player_search_load_from_file(this: usize, path: usize, quiet: u32) -> u32 {
    if path == 0 {
        return player_search_file_failed(0, quiet, 0x9e2);
    }
    let file = exe::crt_fopen(path, BADGE_OPEN_MODE);
    if file == 0 {
        return player_search_file_failed(0, quiet, 0x9e6);
    }
    if exe::utils_read_file_format_marker(file) == SEARCH_FILE_MAC_MARKER {
        if quiet == 0 {
            exe::gui_show_message_box(0x9870e0usize, 0xa70260usize, 0); // "Error", "Can't load a Mac format search file..."
        }
        exe::crt_fclose(file);
        return 0;
    }
    let mut header = [0u8; SEARCH_FILE_HEADER_SIZE];
    let h = header.as_mut_ptr() as usize;
    if exe::crt_fread(h, SEARCH_FILE_HEADER_SIZE as u32, 1, file) != 1 {
        return player_search_file_failed(file, quiet, 0x9f8);
    }
    if read_u32(h) != 0x24a9e {
        return player_search_file_failed(file, quiet, 0x9fc);
    }
    if read_u8(h + 4) != 1 {
        return player_search_file_failed(file, quiet, 0xa00);
    }
    if read_u8(h + 5) != read_u8(this + player_search_fields::LIST_TYPE) {
        return player_search_file_failed(file, quiet, 0xa04);
    }
    core::ptr::copy_nonoverlapping(h as *const u8, (this + 5) as *mut u8, SEARCH_FILE_HEADER_SIZE);
    let same_game = read_u32(this + player_search_fields::GAME_SEED) == read_u32(G_GAME_RANDOM_SEED);
    write_u32(this + player_search_fields::GAME_SEED, read_u32(G_GAME_RANDOM_SEED));
    let read = |offset: usize, size: u32, count: u32| exe::crt_fread(this + offset, size, count, file) == count;
    let keeps_results = !matches!(read_u8(this + player_search_fields::LIST_TYPE), 2 | 3);
    if keeps_results {
        if !read(SCOUT_DAY_RESULT_CAPACITY, 4, 1) {
            return player_search_file_failed(file, quiet, 0xa11);
        }
        if !read(player_search_fields::RESULT_COUNT, 4, 1) {
            return player_search_file_failed(file, quiet, 0xa14);
        }
        let results = read_usize(this + player_search_fields::RESULTS);
        if results != 0 {
            exe::crt_free(results);
            write_usize(this + player_search_fields::RESULTS, 0);
        }
        if read_i32(this + SCOUT_DAY_RESULT_CAPACITY) > 0 {
            let array = exe::crt_malloc(read_u32(this + SCOUT_DAY_RESULT_CAPACITY).wrapping_mul(SCOUT_DAY_RESULT_SIZE as u32));
            write_usize(this + player_search_fields::RESULTS, array);
            if array == 0 {
                show_error_box(0xa701b0, 0xa25); // player_search.cpp
                exe::game_fatal_cleanup();
                exe::shared_noop_ret0_5a8f60();
                exe::crt_exit(-1);
            }
            let count = read_i32(this + player_search_fields::RESULT_COUNT);
            if count > 0 && exe::crt_fread(array, SCOUT_DAY_RESULT_SIZE as u32, count as u32, file) != count as u32 {
                return player_search_file_failed(file, quiet, 0xa2c);
            }
        }
    }
    if !read(SEARCH_FILE_FILTERS, 0x99, 1) {
        return player_search_file_failed(file, quiet, 0xa32);
    }
    let nation = match player_search_read_nation_filter(file, 0xa35, 0xa3b) {
        Ok(n) => n,
        Err(line) => return player_search_file_failed(file, quiet, line),
    };
    search_filters_call1(SEARCH_FN_FILTERS_SET_NATIONALITY_NATION, this + SEARCH_FILE_FILTERS, nation as u32);
    let based = match player_search_read_nation_filter(file, 0xa45, 0xa4b) {
        Ok(n) => n,
        Err(line) => return player_search_file_failed(file, quiet, line),
    };
    search_filters_call1(SEARCH_FN_FILTERS_SET_BASED_NATION, this + SEARCH_FILE_FILTERS, based as u32);
    if !read(0x293, 0x11, 1) {
        return player_search_file_failed(file, quiet, 0xa57);
    }
    let mut club = 0i32;
    if exe::crt_fread(&mut club as *mut i32 as usize, 4, 1, file) != 1 {
        return player_search_file_failed(file, quiet, 0xa5d);
    }
    let watched = club > -1 && exe::scout_manager_is_club_in_session_searches(read_usize(G_SCOUT_MANAGER), club_at(club as isize)) != 0;
    let assigned = if club < -1 || watched || !same_game { -1 } else { club }; // sx17_6: a club only from the same game
    write_i32(this + player_search_fields::ASSIGNED_CLUB, assigned);
    let record = read_usize(this + player_search_fields::SCOUTED_CLUB_RECORD);
    if record != 0 {
        exe::llist_remove(G_SCOUT_CLUB_TABLE_LIST, record);
        exe::crt_operator_delete(record);
        write_usize(this + player_search_fields::SCOUTED_CLUB_RECORD, 0);
    }
    if assigned > -1 {
        covered!("sx17_6 load the club record");
        let record = exe::crt_operator_new(0x51a8);
        if record != 0 && exe::crt_fread(record, 0x51a8, 1, file) == 1 {
            exe::llist_add_tail(G_SCOUT_CLUB_TABLE_LIST, record, 4);
        }
        write_usize(this + player_search_fields::SCOUTED_CLUB_RECORD, record);
    }
    exe::crt_fclose(file);
    player_search_title_from_path(this, path);
    write_i8(this + player_search_fields::ASSIGNED_REGION, -1);
    write_i32(this + player_search_fields::ASSIGNED_COMP, -1);
    if keeps_results {
        exe::player_search_purge_invalid_results(this, (!same_game) as u32);
    }
    player_search_file_flags(this);
    1
}

/// Comparer for `player_search_load_from_file`: it reads a file and allocates, so only the original runs, and the plan
/// is checked when it answers 1: the title is the file's name, no region or competition, the flags set.
pub(crate) unsafe extern "thiscall" fn compare_player_search_load_from_file(this: usize, path: usize, quiet: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> u32>(IDX_PLAYER_SEARCH_LOAD_FROM_FILE)(this, path, quiet);
    if r == 0 {
        return r;
    }
    let mut name = [0u8; 0x100];
    exe::crt_strtok(path, 0usize, 0usize, name.as_mut_ptr(), core::ptr::null_mut());
    let ok = guio_same_c_string(name.as_ptr() as usize, this + player_search_fields::TITLE) && read_i8(this + player_search_fields::ASSIGNED_REGION) == -1
        && read_i32(this + player_search_fields::ASSIGNED_COMP) == -1 && read_u32(this + SCOUT_DAY_REPORT_MARK) == 1 && read_u32(this + player_search_fields::FILE_LINKED) == 1;
    SCOREBOARD.record(ok, || format!("player_search_load_from_file({:#x}) returned {}", this, r));
    r
}

/// Sets the strength and weakness bits a judge (scout, coach or physio, with a club) notices in a player. Both words
/// are zeroed first; a judge without a club: 0. In languages 4 and 5 nothing is assessed (1). A player without a sheet:
/// 0. With the judge's offset (`player_search_judging_offset`), each attribute above 14 + offset (consistency above 15)
/// is a strength when the judge notices it (`player_search_judge_notices_trait`): leadership, consistency, loyalty,
/// pressure, determination, work rate, professionalism, temperament, bravery and, unless a goalkeeper, corners, free
/// kicks and penalties. Only a regen (`staff_state_status_flags::REGEN_MARK`) has weaknesses: loyalty (with the judge's
/// club below reputation 4750), consistency, pressure, determination, work rate, professionalism, temperament and
/// bravery below 6 + offset, when noticed. Answers 1.
/// Defect of the original: for work rate and professionalism as strengths the judge is asked about the player's
/// determination value instead of the attribute's own.
/// Original: `player_search_assess_player_traits` (0x7bd9d0, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_assess_player_traits(player: Staff, judge: Staff, strengths: *mut u16, weaknesses: *mut u16) -> u8 {
    let judge_club = judge.club_job();
    *strengths = 0;
    *weaknesses = 0;
    if judge_club.is_null() {
        return 0;
    }
    if matches!(exe::langlib_get_language(), 4 | 5) {
        return 1;
    }
    let offset = player_search_judging_offset(judge, player) as i32;
    let sheet = player.player();
    if sheet.is_null() {
        return 0;
    }
    let notices = |value: i8| player_search_judge_notices_trait(judge, player, value as u32) != 0;
    let high = offset + 14; // sx17_7: the strength threshold
    let mut found = 0u16;
    let mut strong = |attribute: i8, threshold: i32, asked: i8, bit: u16| {
        if attribute as i32 > threshold && notices(asked) {
            found |= bit;
        }
    };
    strong(sheet.leadership(), high, sheet.leadership(), TRAIT_LEADERSHIP);
    strong(sheet.consistency(), offset + 15, sheet.consistency(), TRAIT_CONSISTENCY);
    strong(player.loyalty(), high, player.loyalty(), TRAIT_LOYALTY);
    strong(player.pressure(), high, player.pressure(), TRAIT_PRESSURE);
    strong(player.determination(), high, player.determination(), TRAIT_DETERMINATION);
    strong(sheet.work_rate(), high, player.determination(), TRAIT_WORK_RATE);
    strong(player.professionalism(), high, player.determination(), TRAIT_PROFESSIONALISM);
    strong(player.temperament(), high, player.temperament(), TRAIT_TEMPERAMENT);
    strong(sheet.bravery(), high, sheet.bravery(), TRAIT_BRAVERY);
    if sheet.goalkeeper() != GOALKEEPER_RATING {
        strong(sheet.corners(), high, sheet.corners(), TRAIT_CORNERS);
    }
    if sheet.goalkeeper() != GOALKEEPER_RATING {
        strong(sheet.free_kicks(), high, sheet.free_kicks(), TRAIT_FREE_KICKS);
    }
    if sheet.goalkeeper() != GOALKEEPER_RATING {
        strong(sheet.penalties(), high, sheet.penalties(), TRAIT_PENALTIES);
    }
    *strengths = found;
    let state = read_usize(G_STAFF_STATE_TABLE).wrapping_add((read_i32(player.addr()) as usize).wrapping_mul(staff_state::SIZE));
    if read_u8(state + staff_state::STATUS_FLAGS) & staff_state_status_flags::REGEN_MARK == 0 {
        *weaknesses = 0;
        return 1;
    }
    covered!("sx17_7 a regen's weaknesses");
    let low = offset + 6;
    let mut weak = 0u16;
    if judge_club.reputation() < 0x128e && (player.loyalty() as i32) < low && notices(player.loyalty()) {
        weak |= TRAIT_LOYALTY;
    }
    for (attribute, bit) in [(sheet.consistency(), TRAIT_INCONSISTENT), (player.pressure(), TRAIT_PRESSURE),
                             (player.determination(), TRAIT_DETERMINATION), (sheet.work_rate(), TRAIT_WORK_RATE),
                             (player.professionalism(), TRAIT_PROFESSIONALISM), (player.temperament(), TRAIT_TEMPERAMENT),
                             (sheet.bravery(), TRAIT_BRAVERY)] {
        if (attribute as i32) < low && notices(attribute) {
            weak |= bit;
        }
    }
    *weaknesses = weak;
    1
}

/// Comparer for `player_search_assess_player_traits`: it only reads, so both run and the two words and the answer must
/// match.
pub(crate) unsafe extern "C" fn compare_player_search_assess_player_traits(player: Staff, judge: Staff, strengths: *mut u16, weaknesses: *mut u16) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(Staff, Staff, *mut u16, *mut u16) -> u8>(IDX_PLAYER_SEARCH_ASSESS_PLAYER_TRAITS)(player, judge, strengths, weaknesses);
    let (s, w) = (*strengths, *weaknesses);
    let (mut s2, mut w2) = (0u16, 0u16);
    let n = player_search_assess_player_traits(player, judge, &mut s2, &mut w2);
    SCOREBOARD.record(r == n && s == s2 && w == w2, || format!("player_search_assess_player_traits(player {:#x}, judge {:#x}) original=({}, {:#x}, {:#x}) rust=({}, {:#x}, {:#x})",
        player.addr(), judge.addr(), r, s, w, n, s2, w2));
    r
}

/// Whether a judge notices an attribute `value` of a player. Without a judge or one who is not a non-player: no. The
/// bar starts at 35 − value, plus 2 a year under 22. The player's reputation as the judge sees it
/// (`database_get_staff_reputation_for_viewer`), when both have been at the same club over 150 days, becomes the larger
/// of 1.5 × it and (days the player has been there + 1300) × 5; above 5000 the bar drops by (10000 − reputation) / 1000.
/// The judge's eye: (both ids' sum mod 17) + 4 × |his judging rating (`non_player_attribute_rating` of non-player
/// byte +0x19) − 10| − 8 must pass the bar.
/// Original: `player_search_judge_notices_trait` (0x7bdd70, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_judge_notices_trait(judge: Staff, player: Staff, value: u32) -> u8 {
    if judge.is_null() || judge.non_player().is_null() {
        return 0;
    }
    let mut bar = 35 - value as u8 as i8 as i32;
    let age = player.age() as i8;
    if age < 22 {
        bar += (22 - age as i32) * 2; // sx17_7: the young player is harder to read
    }
    let mut reputation = exe::database_get_staff_reputation_for_viewer(player, judge, 0) as i32;
    let days_at_club = |p: Staff| exe::date_days_since(G_CURRENT_DATE, p.date_joined_club() as u32 , p.date_joined_club_leap_year() as u32);
    if judge.club_job() == player.club_job() && days_at_club(judge) > 150 && days_at_club(player) > 150 {
        covered!("sx17_7 the judge knows him from his club");
        let seen = reputation as i16 as f64 * read_f64(rdata::F64_1_5);
        let known = ((days_at_club(player) + 1300) * 5) as f64;
        reputation = ftol(if known > seen { ((days_at_club(player) + 1300) * 5) as f64 } else { seen });
    }
    let reputation = reputation as i16 as i32;
    if reputation > 5000 {
        bar += (10000 - reputation) / -1000;
    }
    let np = judge.non_player();
    let eye = (exe::non_player_attribute_rating(np, read_i8(np.addr() + non_player::MAN_HANDLING)) as i32 - 10).abs(); // +0x19: the judging attribute
    let roll = (read_i32(judge.addr()).wrapping_add(read_i32(player.addr()))) % 17;
    (roll + eye * 4 - 8 > bar) as u8
}

/// Comparer for `player_search_judge_notices_trait`: it only reads, so both run and the answers must match.
pub(crate) unsafe extern "C" fn compare_player_search_judge_notices_trait(judge: Staff, player: Staff, value: u32) -> u8 {
    let r = original_fn::<unsafe extern "C" fn(Staff, Staff, u32) -> u8>(IDX_PLAYER_SEARCH_JUDGE_NOTICES_TRAIT)(judge, player, value);
    let n = player_search_judge_notices_trait(judge, player, value);
    SCOREBOARD.record(r == n, || format!("player_search_judge_notices_trait(judge {:#x}, player {:#x}, {}) original={} rust={}", judge.addr(), player.addr(), value as u8 as i8, r, n));
    r
}

/// Writes the report sentences about a player's set pieces and good or bad points into `out`; with no trait at all, or
/// when nothing is said, `out` is emptied (without `out`, nothing). The phrases (`trait_specialities`,
/// `trait_positives`, `trait_negatives`) are joined into the speciality sentences (with the player's name, and with
/// "the player"), the good points ("X" or "X and his Y") and the bad points ("X" or "X and Y"), then into the sentence
/// the combination calls for: with good points, with or without bad points and set pieces (four formats naming the
/// scout and the player); without good points, the bad points with or without the set pieces, or the set pieces alone.
/// Defect of the original: in the "good and bad points, no set pieces" sentence the speciality count (always 0 there)
/// is passed where the other formats pass a gender value.
/// Original: `player_search_write_traits_report_text` (0x7bdee0, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_write_traits_report_text(strengths: u32, weaknesses: u32, club_reputation: u32, age: u32,
                                                                      out: usize, scout: usize, player: usize) {
    if out == 0 {
        return;
    }
    let (strengths, weaknesses) = (strengths as u16, weaknesses as u16);
    if strengths == 0 && weaknesses == 0 {
        write_u8(out, 0);
        return;
    }
    let mut p = TraitPhrases { specialities: [[0; 0x64]; 2], positives: [[0; 0x64]; 2], negatives: [[0; 0x64]; 2],
                               speciality_count: 0, positive_count: 0, negative_count: 0 };
    trait_specialities(&mut p, strengths);
    trait_positives(&mut p, strengths);
    trait_negatives(&mut p, weaknesses, club_reputation as i16, age as u8 as i8);
    let (mut named, mut plain, mut good, mut bad) = ([0u8; 0x3e8], [0u8; 0x3e8], [0u8; 0x3e8], [0u8; 0x3e8]);
    let (spec0, spec1) = (p.specialities[0].as_ptr(), p.specialities[1].as_ptr());
    match p.speciality_count {
        1 => {
            story_lang!(named.as_mut_ptr(), 0xa75604, player, spec0); // "<player> <speciality>"
            story_lang!(plain.as_mut_ptr(), 0xa755e0, spec0); // "the player <speciality>"
        }
        2 => {
            story_lang!(named.as_mut_ptr(), 0xa75680, player, spec0, spec1);
            story_lang!(plain.as_mut_ptr(), 0xa7563c, spec0, spec1);
        }
        _ => {}
    }
    match p.positive_count {
        1 => story_lang!(good.as_mut_ptr(), 0xa75548, p.positives[0].as_ptr()),
        2 => story_lang!(good.as_mut_ptr(), 0xa75578, p.positives[0].as_ptr(), p.positives[1].as_ptr()),
        _ => {}
    }
    match p.negative_count {
        1 => story_lang!(bad.as_mut_ptr(), 0xa754b4, p.negatives[0].as_ptr()),
        2 => story_lang!(bad.as_mut_ptr(), 0xa754e4, p.negatives[0].as_ptr(), p.negatives[1].as_ptr()),
        _ => {}
    }
    let (named, plain, good, bad) = (named.as_ptr(), plain.as_ptr(), good.as_ptr(), bad.as_ptr());
    let has_specialities = p.speciality_count != 0;
    match (p.positive_count != 0, p.negative_count != 0, has_specialities) {
        (true, false, true) => story_lang!(out, 0xa753d0, 0x64, 0x64, 0x64, scout, player, good, plain),
        (true, false, false) => story_lang!(out, 0xa75360, 0x64, 0x64, player, good),
        (true, true, true) => story_lang!(out, 0xa7522c, 0x64, 0x64, 0x64, player, good, bad, scout, plain),
        (true, true, false) => story_lang!(out, 0xa75150, 0x64, 0x64, 0x64, p.speciality_count as i32, scout, player, good, bad),
        (false, true, true) => story_lang!(out, 0xa750b0, named, bad), // sx17_7: the set pieces and the bad points
        (false, true, false) => story_lang!(out, 0xa75048, scout, bad),
        (false, false, true) => story_lang!(out, 0xa74fec, named),
        (false, false, false) => write_u8(out, 0),
    }
}

/// Comparer for `player_search_write_traits_report_text`: it only writes `out`, so the original writes first, then the
/// copy, the two texts are compared and the original's is put back.
pub(crate) unsafe extern "C" fn compare_player_search_write_traits_report_text(strengths: u32, weaknesses: u32, club_reputation: u32, age: u32,
                                                                              out: usize, scout: usize, player: usize) {
    original_fn::<unsafe extern "C" fn(u32, u32, u32, u32, usize, usize, usize)>(IDX_PLAYER_SEARCH_WRITE_TRAITS_REPORT_TEXT)(strengths, weaknesses, club_reputation, age, out, scout, player);
    if out == 0 {
        return;
    }
    let original = c_string_bytes(out);
    player_search_write_traits_report_text(strengths, weaknesses, club_reputation, age, out, scout, player);
    let copy = c_string_bytes(out);
    core::ptr::copy_nonoverlapping(original.as_ptr(), out as *mut u8, original.len());
    write_u8(out + original.len(), 0);
    SCOREBOARD.record(original == copy, || format!("player_search_write_traits_report_text({:#x}, {:#x}) original={:?} rust={:?}", strengths, weaknesses,
        String::from_utf8_lossy(&original), String::from_utf8_lossy(&copy)));
}

/// The order of search results by current rating (+0x21), highest first; a null entry after everything.
/// Original: `player_search_compare_results_by_current_rating` (0x7bce80, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_compare_results_by_current_rating(a: usize, b: usize) -> i32 {
    player_search_order_by_field_desc(a, b, 0x21) // sx17_8: the current rating
}

/// The order of search results by potential rating (+0x25), highest first; a null entry after everything.
/// Original: `player_search_compare_results_by_potential_rating` (0x7bceb0, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_compare_results_by_potential_rating(a: usize, b: usize) -> i32 {
    player_search_order_by_field_desc(a, b, 0x25)
}

/// The order of the scout report's player entries: by rating (+0), then by staff id (+4), highest first; a null entry
/// after everything.
/// Original: `player_search_compare_report_entries` (0x7be640, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_compare_report_entries(a: usize, b: usize) -> i32 {
    if a == 0 {
        return 1;
    }
    if b == 0 {
        return -1;
    }
    if read_i32(b) != read_i32(a) {
        return read_i32(b).wrapping_sub(read_i32(a));
    }
    read_i32(b + 4).wrapping_sub(read_i32(a + 4))
}

/// Comparer for `player_search_compare_results_by_current_rating`.
pub(crate) unsafe extern "C" fn compare_player_search_compare_results_by_current_rating(a: usize, b: usize) -> i32 {
    player_search_compare_order("player_search_compare_results_by_current_rating", a, b,
        original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_PLAYER_SEARCH_COMPARE_RESULTS_BY_CURRENT_RATING), player_search_compare_results_by_current_rating)
}

/// Comparer for `player_search_compare_results_by_potential_rating`.
pub(crate) unsafe extern "C" fn compare_player_search_compare_results_by_potential_rating(a: usize, b: usize) -> i32 {
    player_search_compare_order("player_search_compare_results_by_potential_rating", a, b,
        original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_PLAYER_SEARCH_COMPARE_RESULTS_BY_POTENTIAL_RATING), player_search_compare_results_by_potential_rating)
}

/// Comparer for `player_search_compare_report_entries`.
pub(crate) unsafe extern "C" fn compare_player_search_compare_report_entries(a: usize, b: usize) -> i32 {
    player_search_compare_order("player_search_compare_report_entries", a, b,
        original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_PLAYER_SEARCH_COMPARE_REPORT_ENTRIES), player_search_compare_report_entries)
}

/// The opposition report's midfielders: `player_search_collect_report_position` with the midfielder flag (0x400).
/// Original: `player_search_collect_report_midfielders` (0x7bfbd0, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_collect_report_midfielders(count: u32, entries: usize, club: usize, out: usize) -> u8 {
    player_search_collect_report_position(count, entries, club, out, REPORT_ENTRY_MIDFIELDER)
}

/// The opposition report's strikers: `player_search_collect_report_position` with the striker flag (0x100).
/// Original: `player_search_collect_report_strikers` (0x7bfc50, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_collect_report_strikers(count: u32, entries: usize, club: usize, out: usize) -> u8 {
    player_search_collect_report_position(count, entries, club, out, REPORT_ENTRY_STRIKER)
}

/// The opposition report's defenders: `player_search_collect_report_position` with the defender flag (0x200).
/// Original: `player_search_collect_report_defenders` (0x7bfcd0, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_collect_report_defenders(count: u32, entries: usize, club: usize, out: usize) -> u8 {
    player_search_collect_report_position(count, entries, club, out, REPORT_ENTRY_DEFENDER)
}

/// Comparer for `player_search_collect_report_midfielders`.
pub(crate) unsafe extern "C" fn compare_player_search_collect_report_midfielders(count: u32, entries: usize, club: usize, out: usize) -> u8 {
    player_search_compare_pick("player_search_collect_report_midfielders", count, entries, club, out,
        original_fn::<unsafe extern "C" fn(u32, usize, usize, usize) -> u8>(IDX_PLAYER_SEARCH_COLLECT_REPORT_MIDFIELDERS), player_search_collect_report_midfielders)
}

/// Comparer for `player_search_collect_report_strikers`.
pub(crate) unsafe extern "C" fn compare_player_search_collect_report_strikers(count: u32, entries: usize, club: usize, out: usize) -> u8 {
    player_search_compare_pick("player_search_collect_report_strikers", count, entries, club, out,
        original_fn::<unsafe extern "C" fn(u32, usize, usize, usize) -> u8>(IDX_PLAYER_SEARCH_COLLECT_REPORT_STRIKERS), player_search_collect_report_strikers)
}

/// Comparer for `player_search_collect_report_defenders`.
pub(crate) unsafe extern "C" fn compare_player_search_collect_report_defenders(count: u32, entries: usize, club: usize, out: usize) -> u8 {
    player_search_compare_pick("player_search_collect_report_defenders", count, entries, club, out,
        original_fn::<unsafe extern "C" fn(u32, usize, usize, usize) -> u8>(IDX_PLAYER_SEARCH_COLLECT_REPORT_DEFENDERS), player_search_collect_report_defenders)
}

/// Fills a scout list with the players its assignment points to (the list's scout through `get_scout`; without one, or
/// without a club, the player_search.cpp box of line 0x4bc / 0x4c6 and 0). The target is the scout club's
/// (`player_search_get_club_target_rating`) held between 1750 and 35000. The old results are freed, capacity, count and
/// `SCOUT_DAY_REPORT_MARK` zeroed and the ten marks (`SCOUT_TARGET_MARKS`) set to `i32::MAX`. Following the next
/// opposition (`ASSIGNED_OPPONENT`), the opponent is that of the scout club's first unplayed fixture in the next 8 weeks
/// (`scout_next_opponent`; none: 0) and becomes `SCOUT_DAY_TARGET_CLUB`. Every person who may be a target
/// (`scout_target_candidate`) is rated and appended (`scout_target_add`). Then the results are sorted by current and by
/// potential worth; without an opponent, those the assignment does not keep (`scout_target_keeps`) are replaced by the
/// last one. Finally the list is cut at random to 50 + random(current ability of the scout / 3 + 2 × his
/// professionalism + 20), each cut replacing a random result by the last; what is left is sorted by person, or the
/// array is freed. Returns 1.
/// Original: `PLAYER_SEARCH::build_scout_targets` (0x7b0050, player_search.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn player_search_build_scout_targets(this: usize) -> u32 {
    let mut default_date = [0u8; 8];
    exe::date_date_54a110(default_date.as_mut_ptr() as usize);
    let scout = Staff(get_scout(this));
    if scout.is_null() {
        show_error_at(0xa701b0, 0x4bc);
        return 0;
    }
    let scout_club = scout.club_job();
    if scout_club.is_null() {
        show_error_at(0xa701b0, 0x4c6);
        return 0;
    }
    let target = player_search_get_club_target_rating(scout_club.addr(), core::ptr::null_mut(), core::ptr::null()).clamp(1750, 35000);
    if read_usize(this + player_search_fields::RESULTS) != 0 {
        exe::crt_free(read_usize(this + player_search_fields::RESULTS));
        write_usize(this + player_search_fields::RESULTS, 0);
    }
    write_u32(this + SCOUT_DAY_RESULT_CAPACITY, 0);
    write_u32(this + player_search_fields::RESULT_COUNT, 0);
    write_u32(this + SCOUT_DAY_REPORT_MARK, 0);
    for k in 0..10 {
        write_i32(this + SCOUT_TARGET_MARKS + 4 * k, i32::MAX);
    }
    let mut opponent = Club(0);
    if read_u32(this + player_search_fields::ASSIGNED_OPPONENT) != 0 {
        opponent = scout_next_opponent(scout_club);
        if opponent.is_null() {
            return 0;
        }
        covered!("rx06_2 the next opponent");
        write_u32(this + SCOUT_DAY_TARGET_CLUB, read_u32(opponent.addr()));
    }
    let mut i = 0;
    while i < read_i32(G_STAFF_COUNT) {
        let person = staff_at(i as isize);
        if scout_target_candidate(person, scout_club, opponent) {
            scout_target_add(this, person, scout, scout_club, opponent, target, default_date.as_ptr() as usize);
        }
        i += 1;
    }
    let count = || read_i32(this + player_search_fields::RESULT_COUNT);
    if count() == 0 {
        return 1;
    }
    let results = read_usize(this + player_search_fields::RESULTS);
    exe::crt_qsort(results, count() as u32, SCOUT_DAY_RESULT_SIZE as u32, ORDER_BY_CURRENT_RATING);
    exe::crt_qsort(results, count() as u32, SCOUT_DAY_RESULT_SIZE as u32, ORDER_BY_POTENTIAL_RATING);
    let at = |k: i32| read_usize(this + player_search_fields::RESULTS).wrapping_add((k as usize).wrapping_mul(SCOUT_DAY_RESULT_SIZE));
    let mut k = 0;
    while k < count() {
        // the original weighs every result, and removes only without an opponent
        let keeps = scout_target_keeps(this, at(k), scout, scout_club);
        if opponent.is_null() && !keeps {
            scout_day_remove_result(this, at(k));
            k -= 1;
        }
        k += 1;
    }
    let range = (scout.non_player().current_ability() as i32 / 3) + (scout.professionalism() as i32) * 2 + 20;
    let keep = exe::utils_random(range) + 50; // rx06_2: how many the scout keeps
    while count() > keep {
        let j = exe::utils_random(count());
        scout_day_remove_result(this, at(j));
    }
    player_search_sort_or_free_results(this);
    1
}

/// Comparer for `PLAYER_SEARCH::build_scout_targets` (model `compare_run_scout_day`): it frees the old results,
/// allocates and draws, so the copy runs first as a dry run on a duplicate of the old array; its list object, result
/// array, random generator and contract lookup are kept, the state goes back and the original runs. Compared: the
/// return, the object (all but the array pointer), the result array (each result's unset byte +0x2b ignored, the
/// original's stack leftover), the generator and the contract lookup.
pub(crate) unsafe extern "thiscall" fn compare_player_search_build_scout_targets(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_PLAYER_SEARCH_BUILD_SCOUT_TARGETS);
    let mut regions: Vec<(usize, usize)> = Vec::from(crate::rng::STATE_REGIONS);
    regions.push((G_CONTRACT_LOOKUP_RESULT, 4));
    regions.push((this, SCOUT_DAY_OBJECT_SIZE));
    let before = crate::comparison::MemorySnapshot::read(&regions);
    let old = read_usize(this + player_search_fields::RESULTS);
    if old != 0 {
        let n = read_i32(this + SCOUT_DAY_RESULT_CAPACITY).max(1) as usize * SCOUT_DAY_RESULT_SIZE;
        let copy = exe::crt_malloc(n as u32);
        core::ptr::copy_nonoverlapping(old as *const u8, copy as *mut u8, n);
        write_usize(this + player_search_fields::RESULTS, copy);
    }
    let rd = crate::rng::pause_trace(|| crate::rng::without_counting(|| player_search_build_scout_targets(this)));
    let array = |this: usize| -> Vec<u8> {
        let a = read_usize(this + player_search_fields::RESULTS);
        let n = read_i32(this + player_search_fields::RESULT_COUNT).max(0) as usize * SCOUT_DAY_RESULT_SIZE;
        let mut v = if a != 0 { core::slice::from_raw_parts(a as *const u8, n).to_vec() } else { Vec::new() };
        for entry in v.chunks_exact_mut(SCOUT_DAY_RESULT_SIZE) {
            entry[RESULT_UNSET_BYTE] = 0;
        }
        v
    };
    let mut dry_state = crate::comparison::MemorySnapshot::read(&regions);
    let dry_results = array(this);
    let dry_array = read_usize(this + player_search_fields::RESULTS);
    if dry_array != 0 && dry_array != old {
        exe::crt_free(dry_array);
    }
    before.write_back();
    let r = o(this);
    let mut after = crate::comparison::MemorySnapshot::read(&regions);
    let pointer = this + player_search_fields::RESULTS - this;
    for snapshot in [&mut after, &mut dry_state] {
        if let Some((_, object)) = snapshot.0.last_mut() {
            object[pointer..pointer + 4].fill(0);
        }
    }
    let results = array(this);
    let same = r == rd && after == dry_state && results == dry_results;
    SCOREBOARD.record(same, || format!("build_scout_targets(search {:#x}) original={} rust={} results {} x {} {:?}", this, r, rd,
        results.len() / SCOUT_DAY_RESULT_SIZE, dry_results.len() / SCOUT_DAY_RESULT_SIZE, first_differences(&after, &dry_state)));
    r
}

/// Judges a player the scout saw (in a watched match, on a request or for the list) for the manager: the scout (a
/// scout without a club: the player_search.cpp box of line 0x1015), the report record's mode set to 0xff (no report
/// yet), the scout club's target (`player_search_get_club_target_rating`, between 1750 and 35000) and the player's
/// contract club. A player without a sheet: nothing more. One report more on a request (`record_scout_report`), the
/// manager comes to know the player (fog of war, with attribute masking) and the stored fixture of a reserve match gets
/// category 2. The two worths (`scout_report_worths`, with `bias`); unless `mode` is 1, nothing more when both are at
/// most 0.6 × the target or the player's interest in coming is below 3.15. His result is brought up to date or added
/// (`scout_report_update_result`); a grade above 2 may start a transfer rumour (`scout_report_rumour`). With a mode and
/// a record, the record is filled (`scout_report_fill_record`); otherwise, for a player who did not already have a 5,
/// outside opposition scouting and with a grade 5, the recommendation news (`scout_report_news`). Last,
/// `SCOUT_DAY_REPORT_MARK` is cleared.
/// Defects of the original: a list whose scout is gone is read at address 0x39 (the club of a null scout) and the game
/// falls; the new result's byte +0x2b is the stack's leftover (here 0); the rumour's guessed valuation random(40000) is
/// kept as a 16-bit value, so above 32767 it turns negative; the flag byte of a found result is or-ed with 0.
/// Original: `PLAYER_SEARCH::report_on_player` (0x7b62a0, player_search.cpp, thiscall, ret 0x1c).
pub(crate) unsafe extern "thiscall" fn player_search_report_on_player(this: usize, player: Staff, record: usize, bias: i32, mode: u32, fixture: Fixture,
                                                                       result: usize, side: u32) {
    let mut run = ScoutReportRun::new(false);
    scout_report(&mut run, this, player, record, bias, mode as u8, fixture, result, side as u8);
}

/// Comparer for `PLAYER_SEARCH::report_on_player` (model `compare_run_scout_day`). The copy runs first as a dry run:
/// on a duplicate of the result array, keeping the news and the media interests instead of giving them, saving the fog
/// of war records and the fixture categories before they change. Its regions (the random generator, the contract
/// lookup, the list object, the report record and the scout requests), result array, fog records and categories are
/// kept, everything goes back and the original runs. Compared: the regions (but the array pointer), the result array
/// (each result's +0x2b ignored), the fog records, the categories, each interest the dry run would add (present in the
/// media afterwards) and each news item the original delivered against the dry run's.
pub(crate) unsafe extern "thiscall" fn compare_player_search_report_on_player(this: usize, player: Staff, record: usize, bias: i32, mode: u32,
                                                                               fixture: Fixture, result: usize, side: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, Staff, usize, i32, u32, Fixture, usize, u32)>(IDX_PLAYER_SEARCH_REPORT_ON_PLAYER);
    let mut regions: Vec<(usize, usize)> = Vec::from(crate::rng::STATE_REGIONS);
    regions.push((G_CONTRACT_LOOKUP_RESULT, 4));
    regions.push((this, SCOUT_DAY_OBJECT_SIZE));
    if record != 0 {
        regions.push((record, 0x67));
    }
    let sm = read_usize(G_SCOUT_MANAGER);
    let requests = read_usize(sm + scout_manager_fields::SCOUT_REQUESTS);
    if requests != 0 {
        regions.push((requests, read_u32(sm + scout_manager_fields::SCOUT_REQUEST_COUNT) as usize * 0x11));
    }
    let before = crate::comparison::MemorySnapshot::read(&regions);
    let old = read_usize(this + player_search_fields::RESULTS);
    if old != 0 {
        let n = read_i32(this + SCOUT_DAY_RESULT_CAPACITY).max(1) as usize * SCOUT_DAY_RESULT_SIZE;
        let copy = exe::crt_malloc(n as u32);
        core::ptr::copy_nonoverlapping(old as *const u8, copy as *mut u8, n);
        write_usize(this + player_search_fields::RESULTS, copy);
    }
    let mut run = ScoutReportRun::new(true);
    crate::rng::pause_trace(|| crate::rng::without_counting(|| scout_report(&mut run, this, player, record, bias, mode as u8, fixture, result, side as u8)));
    let array = || -> Vec<u8> {
        let a = read_usize(this + player_search_fields::RESULTS);
        let n = read_i32(this + player_search_fields::RESULT_COUNT).max(0) as usize * SCOUT_DAY_RESULT_SIZE;
        let mut v = if a != 0 { core::slice::from_raw_parts(a as *const u8, n).to_vec() } else { Vec::new() };
        for entry in v.chunks_exact_mut(SCOUT_DAY_RESULT_SIZE) {
            entry[RESULT_UNSET_BYTE] = 0;
        }
        v
    };
    let mut dry_state = crate::comparison::MemorySnapshot::read(&regions);
    let dry_results = array();
    let dry_array = read_usize(this + player_search_fields::RESULTS);
    if dry_array != 0 && dry_array != old {
        exe::crt_free(dry_array);
    }
    let dry_knowledge: Vec<[u8; 9]> = run.day.knowledge.iter().map(|(a, _)| core::array::from_fn(|k| read_u8(*a + k))).collect();
    for (a, b) in run.day.knowledge.iter().rev() {
        core::ptr::copy_nonoverlapping(b.as_ptr(), *a as *mut u8, 9);
    }
    for (a, b) in run.categories.iter().rev() {
        write_u8(*a + fixture::CATEGORY, *b);
    }
    before.write_back();
    let owner = read_i32(this + SCOUT_DAY_OWNER);
    let news = read_usize(G_NEWS);
    let idx = owner.wrapping_sub(read_i32(G_STAFF_COUNT)).wrapping_add(0x10);
    let inbox = if idx >= 0 && news != 0 { read_usize(news + news_fields::HUMAN_INBOXES) + idx as usize * 12 } else { 0 };
    let next_before = if inbox != 0 && read_i32(inbox) != -1 { Some(read_i32(inbox + 4)) } else { None };
    o(this, player, record, bias, mode, fixture, result, side);
    let mut wrong = scout_report_news_differences(owner, next_before, &run.day.news);
    let mut after = crate::comparison::MemorySnapshot::read(&regions);
    let pointer = player_search_fields::RESULTS;
    for snapshot in [&mut after, &mut dry_state] {
        if let Some((_, object)) = snapshot.0.iter_mut().find(|(a, _)| *a == this) {
            object[pointer..pointer + 4].fill(0);
        }
    }
    if after != dry_state {
        wrong.push(format!("regions {:?}", first_differences(&after, &dry_state)));
    }
    if array() != dry_results {
        wrong.push(format!("the result array ({} x {} results)", read_i32(this + player_search_fields::RESULT_COUNT), dry_results.len() / SCOUT_DAY_RESULT_SIZE));
    }
    for (k, (a, _)) in run.day.knowledge.iter().enumerate() {
        if core::slice::from_raw_parts(*a as *const u8, 9) != dry_knowledge[k] {
            wrong.push(format!("fog of war record {:#x}", a));
        }
    }
    for (a, _) in run.categories.iter() {
        if read_u8(*a + fixture::CATEGORY) != 2 {
            wrong.push(format!("fixture {:#x} category {}", a, read_u8(*a + fixture::CATEGORY)));
        }
    }
    for (p, c, _, _) in run.interests.iter() {
        if !has_interest(read_usize(G_MEDIA), &interest_key(p.addr(), c.addr())) {
            wrong.push(format!("no transfer interest of club {:#x} in player {:#x}", c.addr(), p.addr()));
        }
    }
    SCOREBOARD.record(wrong.is_empty(), || format!("report_on_player(search {:#x}, player {:#x}, mode {}, bias {}) {:?}", this, player.addr(), mode as u8, bias, wrong));
}

/// Writes the headline or the body of the news "scout search started" (news 0x1389: slot 0 the search's slot, then the
/// scout's name reference, the nation, the region, the competition and the youth flag). Without a news item or a text:
/// the player_search.cpp box of line 0x12a5 and 0. The text is cleared first. The headline: "<nationality> search
/// started", "<region> search started", "<competition> search started" (the subject linked to the search when the scout
/// is still the search's) or "Youth search started" (no link). The body names the scout (style 1, linked when he is
/// still that person) and the subject the same way ("search for youth players" for the youth search, also linked).
/// A news item with no subject: the box of line 0x139f (headline) or 0x133e (body) and 0; otherwise 1.
/// Original: `player_search_write_search_started_news_text` (0x7b7840, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn player_search_write_search_started_news_text(news: usize, full: u32, out: usize) -> u32 {
    if news == 0 || out == 0 {
        show_error_at(0xa701b0, 0x12a5);
        return 0;
    }
    let item = scout_search_news(news);
    exe::text_clear(out as *mut usize);
    let fmt = news_text_format();
    let buf = NEWS_TEXT_BUFFER;
    let mut what = [0u8; 0xc8];
    if full == 0 {
        let Some(subject) = item.subject else {
            show_error_at(0xa701b0, 0x139f);
            return 0;
        };
        let g = scout_search_subject_name(subject, &mut what);
        let w = what.as_ptr() as usize;
        match subject {
            ScoutSearchSubject::Nation(_) => fmt(buf, 0xa70304, g, g, w), // "{}<%s - nationality>{} search started" (rx06_4)
            ScoutSearchSubject::Region(_) => fmt(buf, 0xa702dc, g, g, w), // "{}<%s - regionality>{} search started"
            ScoutSearchSubject::Competition(_) => fmt(buf, 0xa702b4, g, g, w), // "{}<%s - competition>{} search started"
            ScoutSearchSubject::Youth => {
                fmt(buf, 0xa7029c); // "Youth search started"
                exe::text_set_string(out, buf as *const u8);
                return 1;
            }
        };
        exe::text_set_string(out, buf as *const u8);
        if let Some(scout) = item.scout() {
            item.link_search(out, scout, &what);
        }
        return 1;
    }
    let mut name = [0u8; 0xc8];
    item.scout_name(&mut name);
    let Some(subject) = item.subject else {
        show_error_at(0xa701b0, 0x133e);
        return 0;
    };
    covered!("rx06_4 search started body");
    let g = scout_search_subject_name(subject, &mut what);
    let (n, w) = (name.as_ptr() as usize, what.as_ptr() as usize);
    match subject {
        ScoutSearchSubject::Nation(_) => fmt(buf, 0xa7048c, g, g, n, w),
        ScoutSearchSubject::Region(_) => fmt(buf, 0xa70420, g, g, n, w),
        ScoutSearchSubject::Competition(_) => fmt(buf, 0xa703b4, g, g, n, w),
        ScoutSearchSubject::Youth => {
            story_lang!(w, 0xa70398); // "search for youth players"
            fmt(buf, 0xa7032c, n, w)
        }
    };
    exe::text_set_string(out, buf as *const u8);
    if let Some(scout) = item.scout() {
        exe::text_add_link(out, name.as_ptr(), 0x7d7, scout);
        item.link_search(out, scout, &what);
    }
    1
}

/// Comparer for `player_search_write_search_started_news_text`: the original writes into the real text and the copy
/// into a local one; text, links and generator must match (`compare_text_writer`).
pub(crate) unsafe extern "C" fn compare_player_search_write_search_started_news_text(news: usize, full: u32, out: usize) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize) -> u32>(IDX_PLAYER_SEARCH_WRITE_SEARCH_STARTED_NEWS_TEXT);
    if news == 0 || out == 0 {
        return o(news, full, out);
    }
    let mut r = 0;
    let mut n = 0;
    compare_text_writer(out, || r = o(news, full, out), |t| n = player_search_write_search_started_news_text(news, full, t),
        || format!("write_search_started_news_text(news {:#x}, full {})", news, full));
    SCOREBOARD.record(r == n, || format!("write_search_started_news_text(news {:#x}, full {}) returned {} x {}", news, full, r, n));
    r
}

/// Writes the headline or body of a scout search news item (0x138a): how many suitable players the scout has found
/// in his nation, region, competition or youth search, or his report on a scouted club.
///
/// `player_search_write_search_update_news_text(news, body, out)` reads the slots (`SearchUpdateNews`) and clears
/// `out`. The assignment decides the wording, in this order: a nation (its nationality adjective, form 1), a region
/// (`exe::get_region_name`, form 1), a competition (its name), a youth search ("youth search"), club scouting (the
/// scouted club's short name); none of them: the box of line 0x1570 (body) or 0x15f0 (headline) and 0.
/// - Headline: "<place> search completed" / "<place> search update" ("Youth search completed" / "Youth scout update",
///   "<club> scouting completed").
/// - Body: the search sentence (`search_sentence`) with the scout's full name; for club scouting the opposition
///   report (`FN_PLAYER_SEARCH_WRITE_OPPOSITION_REPORT_TEXT`) instead, then a link (0x7d7) for each of the scouted
///   club's best players the report names, when his names still match (an id below 0 or above the person count: the
///   box of line 0x1540).
/// - Links (`link_search`): in the body the scout's full name (0x7d7) when his names match; for a nation, region or
///   competition headline and every body, the place's text to the search (0x7e4) when the search's scout is the
///   news item's scout.
/// Without the news item or the Text: the box of line 0x13c5 and 0. Otherwise 1.
/// Original: `player_search_write_search_update_news_text` (0x7b81f0, player_search.cpp, cdecl). Defect of the
/// original: a best player's id equal to the person count passes the check (one past the table).
pub(crate) unsafe extern "C" fn write_search_update_news_text(news: usize, body: u32, out: usize) -> u32 {
    if news == 0 || out == 0 {
        show_error_at(0xa701b0, 0x13c5);
        return 0;
    }
    let r = SearchUpdateNews::read(news);
    exe::text_clear(out as *mut usize);
    let buf = NEWS_TEXT_BUFFER;
    let mut place = [0u8; 0xc8];
    let pl = place.as_mut_ptr() as usize;
    let done = r.completed != 0;
    if body == 0 {
        covered!("rxt_1 search headline");
        if r.nation > -1 {
            let n = read_usize(G_NATION_TABLE).wrapping_add((r.nation as usize).wrapping_mul(nation::SIZE));
            exe::nation_get_nationality_adjective(n, pl, 0xc8, 1);
            let g = read_i8(n + nation::GENDER_NAME) as i32;
            story_lang!(buf, if done { 0xa70614 } else { 0xa705ec }, g, g, pl);
        } else if r.region > -1 {
            exe::get_region_name(r.region as u32, pl, 0xc8, 1);
            story_lang!(buf, if done { 0xa705c4 } else { 0xa7059c }, 0x64, 0x64, pl);
        } else if r.comp > -1 {
            let c = read_usize(G_CLUB_COMP_TABLE).wrapping_add((r.comp as usize).wrapping_mul(0x6b));
            copy_c_string(pl, c + competition::NAME);
            let g = read_i8(c + competition::GENDER_NAME) as i32;
            story_lang!(buf, if done { 0xa70574 } else { 0xa7054c }, g, g, pl);
        } else {
            if r.youth != 0 {
                story_lang!(buf, if done { 0xa70534 } else { 0xa70520 }); // "Youth search completed" / "Youth scout update"
            } else if r.club_scouting != 0 {
                let c = club_at(r.target_club as isize);
                let g = (c.short_gender_name() as i8) as i32;
                story_lang!(buf, 0xa704f8, g, g, c.addr() + club::SHORT_NAME); // "<club> scouting completed"
            } else {
                show_error_at(0xa701b0, 0x15f0);
                return 0;
            }
            exe::text_set_string(out, buf as *const u8);
            return 1;
        }
        exe::text_set_string(out, buf as *const u8);
        if r.scout_matches() {
            link_search(&r, pl, out);
        }
        return 1;
    }
    covered!("rxt_1 search body");
    let mut name = [0u8; 0xc8];
    r.scout_name(&mut name);
    let sc = name.as_ptr() as usize;
    if r.nation > -1 {
        let n = read_usize(G_NATION_TABLE).wrapping_add((r.nation as usize).wrapping_mul(nation::SIZE));
        exe::nation_get_nationality_adjective(n, pl, 0xc8, 1);
        search_sentence(out, &NATION_SEARCH_TEXTS, done, r.found, Some(read_i8(n + nation::GENDER_NAME) as i32), sc, pl);
    } else if r.region > -1 {
        exe::get_region_name(r.region as u32, pl, 0xc8, 1);
        search_sentence(out, &REGION_SEARCH_TEXTS, done, r.found, Some(0x64), sc, pl);
    } else if r.comp > -1 {
        let c = read_usize(G_CLUB_COMP_TABLE).wrapping_add((r.comp as usize).wrapping_mul(0x6b));
        copy_c_string(pl, c + competition::NAME);
        search_sentence(out, &COMP_SEARCH_TEXTS, done, r.found, Some(read_i8(c + competition::GENDER_NAME) as i32), sc, pl);
    } else if r.youth != 0 {
        story_lang!(pl, 0xa7088c); // "youth search"
        search_sentence(out, &YOUTH_SEARCH_TEXTS, done, r.found, None, sc, pl);
    } else if r.club_scouting != 0 {
        covered!("rxt_1 club scouting report");
        copy_c_string(pl, club_at(r.target_club as isize).addr() + club::SHORT_NAME);
        club_scouting_report(&r, out);
    } else {
        show_error_at(0xa701b0, 0x1570);
        return 0;
    }
    if r.scout_matches() {
        exe::text_add_link(out, name.as_ptr(), 0x7d7, staff_at(r.scout_id() as isize));
        link_search(&r, pl, out);
    }
    1
}

/// Comparer for `write_search_update_news_text` (`compare_text_writer`); the answers must agree too.
pub(crate) unsafe extern "C" fn compare_write_search_update_news_text(news: usize, body: u32, out: usize) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize) -> u32>(IDX_WRITE_SEARCH_UPDATE_NEWS_TEXT);
    let (mut ro, mut rr) = (0, 0);
    compare_text_writer(out, || ro = o(news, body, out), |t| rr = write_search_update_news_text(news, body, t),
        || format!("write_search_update_news_text(body {}, search {})", body, exe::newsitem_get_slot(news, 0) as i8));
    SCOREBOARD.record(ro == rr, || format!("write_search_update_news_text(body {}): original {} rust {}", body, ro, rr));
    ro
}

/// Writes the scout's opposition report on a club into `out`: its formation and style, its strength, then its weak
/// point (a weak team) or its key players, which go to `ids` (`n` of them, for the links).
///
/// `player_search_write_opposition_report_text(out, own, target, band, answers, count, players, ids, n)`: `own` is the
/// manager's club, `target` the scouted one, `band` its squad strength band (`exe::club_squad_strength_band`, 0..6),
/// `answers` the thirteen bytes of the club scouting news item, `players` its `count` best players (0x1a bytes each).
/// Without `out`: the box of line 0x24b6. Without `own`, `target`, `players` or `ids`: "Unfortunately I couldn't find
/// their training ground..." The paragraphs (`opposition_formation`, `opposition_strength`, `opposition_weak_point`
/// below band 2, `opposition_key_players` from band 2) are joined by blank lines (0xa6a4e0, 0x991948, 0x991944).
/// Original: `player_search_write_opposition_report_text` (0x7be670, player_search.cpp, cdecl). Defects of the
/// original: a manager without a staff sheet gets a formation from an uninitialised buffer; the winger sentence reads
/// the second midfielder's flags with one midfielder; a weak-point paragraph without a strength one (a band below 0)
/// prints whatever langlib left in edx; the key-player checks test the first best player's position, not the pick's;
/// the "no obvious weakness" sentences overwrite the strength paragraph.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "C" fn write_opposition_report_text(out: usize, own: Club, target: Club, band: u32, answers: usize, count: u32,
                                                             players: usize, ids: *mut i32, n: *mut i8) {
    if out == 0 {
        show_error_at(0xa701b0, 0x24b6);
        return;
    }
    if own.is_null() || target.is_null() || players == 0 || ids.is_null() {
        story_crt!(out, 0xa759b4); // "Unfortunately I couldn't find their training ground..."
        return;
    }
    covered!("rxt_3 opposition report");
    write_i8(n as usize, 0);
    OPPOSITION_REPORT_UNSET.store(false, Relaxed);
    let mut r = OppositionReport { own, target, answers: [0; 0xd], players, count, defenders: [[0; REPORT_PLAYER_SIZE]; REPORT_PICK_ENTRIES],
        midfielders: [[0; REPORT_PLAYER_SIZE]; REPORT_PICK_ENTRIES], strikers: [[0; REPORT_PLAYER_SIZE]; REPORT_PICK_ENTRIES], n_def: 0, n_mid: 0, n_str: 0 };
    for (k, v) in r.answers.iter_mut().enumerate() {
        *v = read_u8(answers + k);
    }
    let (mut formation, mut strength, mut weak) = ([0u8; 0x400], [0u8; 0x400], [0u8; 0x400]);
    let (p1, p2, p3) = (formation.as_mut_ptr() as usize, strength.as_mut_ptr() as usize, weak.as_mut_ptr() as usize);
    opposition_formation(&r, p1);
    let band = band as i8;
    let strong = opposition_strength(&r, band, p2);
    r.n_def = collect_report_pick(FN_PLAYER_SEARCH_COLLECT_REPORT_DEFENDERS, count, players, target, &mut r.defenders);
    r.n_mid = collect_report_pick(FN_PLAYER_SEARCH_COLLECT_REPORT_MIDFIELDERS, count, players, target, &mut r.midfielders);
    r.n_str = collect_report_pick(FN_PLAYER_SEARCH_COLLECT_REPORT_STRIKERS, count, players, target, &mut r.strikers);
    let weak_written = if band < 2 {
        opposition_weak_point(&r, p3)
    } else {
        match opposition_key_players(&r, p3, p2, ids, n) {
            KeyPlayers::Named => true,
            KeyPlayers::NoWeakness => {
                story_crt!(out, 0x991948, p1, p2); // "%s\n\n%s"
                return;
            }
            KeyPlayers::Nothing => false,
        }
    };
    match (strong, weak_written) {
        (true, true) => story_crt!(out, 0xa6a4e0, p1, p2, p3), // "%s\n\n%s\n\n%s"
        (true, false) => story_crt!(out, 0x991948, p1, p2),
        (false, true) => {
            OPPOSITION_REPORT_UNSET.store(true, Relaxed); // the original prints whatever langlib left in edx
            story_crt!(out, 0x991944, p1);
        }
        (false, false) => story_crt!(out, 0x991944, p1), // "%s"
    }
}

/// Comparer for `write_opposition_report_text`: the text, the players named and the generator side by side; the text
/// only when the copy met no uninitialised value (`OPPOSITION_REPORT_UNSET`).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "C" fn compare_write_opposition_report_text(out: usize, own: Club, target: Club, band: u32, answers: usize, count: u32,
                                                                     players: usize, ids: *mut i32, n: *mut i8) {
    type F = unsafe extern "C" fn(usize, Club, Club, u32, usize, u32, usize, *mut i32, *mut i8);
    let o = original_fn::<F>(IDX_WRITE_OPPOSITION_REPORT_TEXT);
    if out == 0 || n.is_null() || ids.is_null() {
        return o(out, own, target, band, answers, count, players, ids, n);
    }
    let mut regions = vec![(out, 0x1000), (ids as usize, 8), (n as usize, 1)];
    regions.extend_from_slice(&crate::rng::STATE_REGIONS);
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(out, own, target, band, answers, count, players, ids, n),
        || write_opposition_report_text(out, own, target, band, answers, count, players, ids, n));
    let unset = OPPOSITION_REPORT_UNSET.load(Relaxed);
    let text = |s: &crate::comparison::MemorySnapshot| {
        let b = &s.0[0].1;
        String::from_utf8_lossy(&b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())]).into_owned()
    };
    SCOREBOARD.record(same || (unset && mo.0[1..] == mr.0[1..]), || format!("write_opposition_report_text(band {}, count {}): original {:?} rust {:?} {:?}",
        band as i8, count as i32, text(&mo), text(&mr), first_differences(&mo, &mr)));
}

/// Writes the headline or the body of a scout's report on one player (news item 0x138b).
///
/// `player_search_write_player_report_news_text(news, body, out)` reads the slots (`PlayerReportNews`), clears `out`
/// and names the player (forms 5 and 1).
/// - Headline (`report_headline`): "Scout report on <player>" for a report the manager asked for; otherwise
///   "Recommended player in <place> search" by the search (nation, region, competition), "Recommended youth player"
///   or "Recommended player".
/// - Body: the scout's name (forms 1 and 5), the position (`exe::write_position_name`; when the slot after the record
///   is 0x420e9 and the ability is 3..5, `exe::write_player_description` instead, with its gender). Then the verdict
///   by the ability and potential ratings: from a watched match (`watched_report`) or without one (`plain_report`).
///   Then the work permit paragraph (`work_permit_paragraph`), appended when not empty; the links to the scout and
///   the player (0x7d7, both forms each) when their names still match.
/// Without the news item or the Text: the box of line 0x161b and 0. Otherwise 1.
/// Original: `player_search_write_player_report_news_text` (0x7b95c0, player_search.cpp, cdecl).
pub(crate) unsafe extern "C" fn write_player_report_news_text(news: usize, body: u32, out: usize) -> u32 {
    if news == 0 || out == 0 {
        show_error_at(0xa701b0, 0x161b);
        return 0;
    }
    let r = PlayerReportNews::read(news);
    exe::text_clear(out as *mut usize);
    let mut t = ReportTexts { scout: [0; 0xc8], scout_short: [0; 0xc8], player: [0; 0xc8], player_short: [0; 0xc8], position: [0; 0xc8],
        position_gender: 0, text: [0; 0x7d0] };
    r.player.format(&mut t.player_short, 5);
    r.player.format(&mut t.player, 1);
    if body == 0 {
        covered!("r7_03_1 report headline");
        report_headline(&r, &t, out);
        return 1;
    }
    r.scout.format(&mut t.scout, 1);
    r.scout.format(&mut t.scout_short, 5);
    let mut g = exe::write_position_name(r.position, ReportTexts::p(&t.position), 0xc8, 1);
    if r.describe && matches!(r.ability, 3..=5) {
        g = exe::write_player_description(r.player.id(), r.position, r.qualities, ReportTexts::p(&t.position), 0xc8, g as u32, 1);
    }
    t.position_gender = g as i8 as i32;
    if r.watched != 0 {
        covered!("r7_03_1 watched report");
        watched_report(&r, &mut t, out);
    } else {
        covered!("r7_03_1 plain report");
        plain_report(&r, &mut t, out);
    }
    work_permit_paragraph(&r, &t, out);
    if r.scout.matches() {
        let p = staff_at(r.scout.id() as isize);
        exe::text_add_link(out, t.scout.as_ptr(), 0x7d7, p);
        exe::text_add_link(out, t.scout_short.as_ptr(), 0x7d7, p);
    }
    if r.player.matches() {
        let p = staff_at(r.player.id() as isize);
        exe::text_add_link(out, t.player.as_ptr(), 0x7d7, p); // r7_03_1: the player's links
        exe::text_add_link(out, t.player_short.as_ptr(), 0x7d7, p);
    }
    1
}

/// Comparer for `write_player_report_news_text` (`compare_text_writer`); the answers must agree too.
pub(crate) unsafe extern "C" fn compare_write_player_report_news_text(news: usize, body: u32, out: usize) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize) -> u32>(IDX_WRITE_PLAYER_REPORT_NEWS_TEXT);
    let (mut ro, mut rr) = (0, 0);
    compare_text_writer(out, || ro = o(news, body, out), |t| rr = write_player_report_news_text(news, body, t),
        || format!("write_player_report_news_text(body {}, player {})", body, exe::newsitem_get_slot(news, 12) as i32));
    SCOREBOARD.record(ro == rr, || format!("write_player_report_news_text(body {}): original {} rust {}", body, ro, rr));
    ro
}

/// The search result at index `k` of the search's sorted result array (`player_search_fields::RESULTS`).
pub(crate) unsafe fn player_search_result_at(this: usize, k: i32) -> usize {
    read_usize(this + player_search_fields::RESULTS).wrapping_add((k as usize).wrapping_mul(SCOUT_DAY_RESULT_SIZE))
}

/// Sorts the result array by person (`player_search_compare_results_by_person`), as every list routine does after a change.
pub(crate) unsafe fn player_search_sort_results(this: usize) {
    exe::crt_qsort(read_usize(this + player_search_fields::RESULTS), read_u32(this + player_search_fields::RESULT_COUNT),
                   SCOUT_DAY_RESULT_SIZE as u32, player_search_compare_results_by_person as *const () as usize);
}

/// After entries were removed: with entries left, they are sorted again; with none, the array is freed and its
/// pointer and capacity zeroed.
pub(crate) unsafe fn player_search_sort_or_free_results(this: usize) {
    if read_u32(this + player_search_fields::RESULT_COUNT) != 0 {
        player_search_sort_results(this);
    } else {
        exe::crt_free(read_usize(this + player_search_fields::RESULTS));
        write_usize(this + player_search_fields::RESULTS, 0);
        write_u32(this + SCOUT_DAY_RESULT_CAPACITY, 0);
    }
}

/// Removes the entry `k` by copying the last entry over it and counting one less (the order is restored afterwards).
pub(crate) unsafe fn player_search_drop_result(this: usize, entry: usize) {
    let count = this + player_search_fields::RESULT_COUNT;
    search_result_copy(entry, player_search_result_at(this, read_i32(count) - 1));
    write_i32(count, read_i32(count) - 1);
}

/// The search's scouted club record (+0x170) leaves the global list of club records and is deleted.
pub(crate) unsafe fn player_search_delete_club_record(this: usize, record: usize) {
    exe::llist_remove(G_SCOUT_CLUB_TABLE_LIST, record);
    exe::crt_operator_delete(record);
    write_usize(this + player_search_fields::SCOUTED_CLUB_RECORD, 0);
}

/// The entry of `person` in the result list (binary search on the key `fill_staff_name_ref` builds), or the
/// "Error" box line `player_search_remove_player` shows: 0x733 without a person, 0x73d with an empty list, 0x747 when
/// the person is not listed.
pub(crate) unsafe fn player_search_find_result(this: usize, person: Staff) -> Result<usize, u32> {
    let mut key = [0u8; SCOUT_DAY_RESULT_SIZE];
    let k = key.as_mut_ptr() as usize;
    exe::date_date_54a110(k + search_result::NAME_REF_DATE);
    exe::date_date_54a110(k + search_result::LAST_UPDATE_DATE);
    if person.is_null() {
        return Err(0x733);
    }
    exe::fill_staff_name_ref(person, k);
    let count = read_u32(this + player_search_fields::RESULT_COUNT);
    if count == 0 {
        return Err(0x73d);
    }
    match exe::crt_bsearch(k, read_usize(this + player_search_fields::RESULTS), count, SCOUT_DAY_RESULT_SIZE as u32,
                           player_search_compare_results_by_person as *const () as usize) {
        0 => Err(0x747),
        entry => Ok(entry),
    }
}

/// The person `person` still fits a result of this search: he matches the entry's names (`database_staff_matches_names`)
/// and, for a staff search (list type 3), is a non-player who is not a manager, assistant or coach (job for the club
/// 1..3), otherwise a player; and he is not retired or retiring (`player_regen_get_retirement_status` ≠ 2).
pub(crate) unsafe fn player_search_result_still_fits(this: usize, entry: usize, person: Staff) -> bool {
    if exe::database_staff_matches_names(person, read_u32(entry), read_u32(entry + 4), read_u32(entry + 8), entry + search_result::NAME_REF_DATE) == 0 {
        return false;
    }
    let staff_search = read_u8(this + player_search_fields::LIST_TYPE) == 3;
    if !staff_search && person.player().is_null() {
        return false;
    }
    if staff_search && (person.non_player().is_null() || matches!(person.job_for_club(), 1..=3)) {
        return false;
    }
    exe::player_regen_get_retirement_status(read_usize(G_PLAYER_REGEN), person) != 2
}

/// Looks through the whole staff table for the first person who fits the entry (`player_search_result_still_fits`)
/// and gives the entry his index; false when nobody does.
pub(crate) unsafe fn player_search_relink_result(this: usize, entry: usize) -> bool {
    for id in 0..read_i32(G_STAFF_COUNT) {
        if player_search_result_still_fits(this, entry, staff_at(id as isize)) {
            covered!("sx17_2 relink a result");
            write_i32(entry + search_result::STAFF_ID, id);
            return true;
        }
    }
    false
}

/// The result list has no array, no capacity and no entries (what a routine that empties it leaves).
pub(crate) unsafe fn player_search_results_freed(this: usize) -> bool {
    read_usize(this + player_search_fields::RESULTS) == 0 && read_u32(this + SCOUT_DAY_RESULT_CAPACITY) == 0
        && read_u32(this + player_search_fields::RESULT_COUNT) == 0
}

/// The person index (+0xc) of a search result read from a memory copy.
pub(crate) fn player_search_entry_person(entry: &[u8]) -> i32 {
    i32::from_le_bytes([entry[0xc], entry[0xd], entry[0xe], entry[0xf]])
}

/// Runs a result list routine side by side over `player_search_result_regions`, the original first. When the original
/// moved or freed the array (realloc, free), the copy cannot run on the same memory: only `plan` (given the array,
/// capacity and count before) is checked. `unset_2b`: the entries whose byte +0x2b the original leaves unset (its
/// stack leftover), ignored on both sides.
pub(crate) unsafe fn player_search_compare_results<R: PartialEq + core::fmt::Debug>(this: usize, label: impl FnOnce() -> String,
        extra: &[(usize, usize)], unset_2b: impl Fn(&[u8]) -> bool, original: impl FnOnce() -> R, copy: impl FnOnce() -> R, plan: impl FnOnce((usize, i32, i32)) -> bool) -> R {
    let regions = player_search_result_regions(this, extra);
    let before = crate::comparison::MemorySnapshot::read(&regions);
    let header = (read_usize(this + player_search_fields::RESULTS), read_i32(this + SCOUT_DAY_RESULT_CAPACITY),
                  read_i32(this + player_search_fields::RESULT_COUNT));
    let r = original();
    if read_usize(this + player_search_fields::RESULTS) != header.0 {
        let ok = plan(header);
        SCOREBOARD.record(ok, || format!("{} (array moved: plan only) before {:x?}", label(), header));
        return r;
    }
    let mut after_original = crate::comparison::MemorySnapshot::read(&regions);
    before.write_back();
    let n = crate::rng::pause_trace(copy);
    let mut after_copy = crate::comparison::MemorySnapshot::read(&regions);
    after_original.write_back();
    for snapshot in [&mut after_original, &mut after_copy] {
        if let Some((address, array)) = snapshot.0.last_mut() {
            if *address != header.0 {
                continue;
            }
            for entry in array.chunks_exact_mut(SCOUT_DAY_RESULT_SIZE) {
                if unset_2b(entry) {
                    entry[0x2b] = 0;
                }
            }
        }
    }
    let same = after_original == after_copy && r == n;
    SCOREBOARD.record(same, || format!("{} original={:?} rust={:?} {:?}", label(), r, n, first_differences(&after_original, &after_copy)));
    r
}

/// The load dialog's answer for a file of the list type `kind`: 2 when it is not a search file of that type, 1 when it
/// has no owner password, 9 when the password is the current human manager's (`HUMAN_MANAGER::get_password`) and 5
/// when it is someone else's.
pub(crate) unsafe fn player_search_filter_file(path: usize, kind: u32) -> u32 {
    let mut header = [0u8; PLAYER_SEARCH_FILE_HEADER_SIZE + 1];
    let h = header.as_mut_ptr() as usize;
    if player_search_read_file_header(path, h, kind) == 0 {
        return 2;
    }
    if read_u8(h + PLAYER_SEARCH_FILE_PASSWORD) == 0 {
        return 1;
    }
    let password = exe::human_manager_get_password(read_usize(G_HUMAN_MANAGER), 0usize);
    if guio_same_c_string(password, h + PLAYER_SEARCH_FILE_PASSWORD) { 9 } else { 5 } // sx17_3: own file or someone else's
}

/// Runs a load dialog filter side by side (it only reads the file): the answers must match.
pub(crate) unsafe fn player_search_compare_filter(name: &str, path: usize, original: unsafe extern "C" fn(usize) -> u32, copy: unsafe extern "C" fn(usize) -> u32) -> u32 {
    if path == 0 {
        return original(path);
    }
    let r = original(path);
    let n = copy(path);
    SCOREBOARD.record(r == n, || format!("{} original={} rust={}", name, r, n));
    r
}

/// The assignment the arguments ask for: a nation (a valid index), else a region (1..14), else a club competition (a
/// valid index), else youth players (non-zero), else the next opposition (non-zero); none when nothing is valid.
pub(crate) unsafe fn player_search_pick_assignment(nation: u32, region: u32, comp: u32, youth: u32, opponent: u32) -> Option<ScoutAssignment> {
    let (nation, comp) = (nation as i32, comp as i32);
    if nation >= 0 && nation < read_i32(G_NATION_COUNT) {
        Some(ScoutAssignment::Nation(nation))
    } else if (1..=14).contains(&(region as u8 as i8)) {
        Some(ScoutAssignment::Region(region))
    } else if comp >= 0 && comp < read_i32(G_CLUB_COMP_COUNT) {
        Some(ScoutAssignment::Competition(comp))
    } else if youth != 0 {
        Some(ScoutAssignment::Youth(youth))
    } else if opponent != 0 {
        Some(ScoutAssignment::NextOpposition(opponent))
    } else {
        None
    }
}

/// Writes the list's title (+0xb) for the assignment: "{}<%s - nationality>{} search" with the nation's adjective
/// (`nation_get_nationality_adjective`, 200 bytes, style 1) and gender, "{}<%s - regionality>{} search" with the region's
/// name (`get_region_name`) and gender 0x64, "{}<%s - competition>{} search" with the competition's name and gender,
/// "Youth search" or "Next Opposition" (`langlib_sprintf`).
pub(crate) unsafe fn player_search_write_assignment_title(title: usize, assignment: ScoutAssignment) {
    let mut name = [0u8; 0xc8];
    let n = name.as_mut_ptr() as usize;
    match assignment {
        ScoutAssignment::Nation(k) => {
            let nation = Nation(read_usize(G_NATION_TABLE).wrapping_add(k as usize * nation::SIZE));
            exe::nation_get_nationality_adjective(nation, n, 0xc8, 1);
            let gender = nation.gender_name() as i8 as i32;
            story_lang!(title, 0xa70240, gender, gender, n); // "{}<%s - nationality>{} search"
        }
        ScoutAssignment::Region(r) => {
            exe::get_region_name(r, n, 0xc8, 1);
            story_lang!(title, 0xa70220, 0x64, 0x64, n); // "{}<%s - regionality>{} search"
        }
        ScoutAssignment::Competition(k) => {
            let comp = read_usize(G_CLUB_COMP_TABLE).wrapping_add(k as usize * 0x6b);
            praise_strcpy(n, comp + competition::NAME);
            let gender = read_i8(comp + competition::GENDER_NAME) as i32;
            story_lang!(title, 0xa70200, gender, gender, n); // "{}<%s - competition>{} search"
        }
        ScoutAssignment::Youth(_) => story_lang!(title, 0xa701f0), // "Youth search"
        ScoutAssignment::NextOpposition(_) => story_lang!(title, 0xa701e0), // "Next Opposition"
    }
}

/// The scouting end of an assignment that runs for a few days: today plus 1..3 days (`utils_random(3)` + 1).
pub(crate) unsafe fn player_search_end_in_a_few_days(this: usize) {
    let days = exe::utils_random(3) + 1; // sx17_4: the days of a nation, region, competition or youth assignment
    let mut date = [0u8; 8];
    let end = exe::date_add_days(G_CURRENT_DATE, date.as_mut_ptr() as usize, days as u32);
    let mut copy = [0u8; 8];
    exe::date_operator_3d(this + player_search_fields::SCOUTING_END_DATE, copy.as_mut_ptr() as usize, end);
}

/// A competition assignment watches its season: the first match date into +0x1b6 and the last into the competition
/// date (`Comp::build_match_date_list`, 20-byte entries with the day and year at +0xc/+0xe, freed after); the scouting
/// end is a few days away, or two days before the first match when that is later.
pub(crate) unsafe fn player_search_watch_competition(this: usize, k: i32) {
    let mut count = 0i32;
    let dates = exe::comp_build_match_date_list(read_usize(read_usize(G_COMP_OBJECT_TABLE) + k as usize * 4), &mut count);
    let first = this + player_search_fields::COMPETITION_FIRST_MATCH_DATE;
    let (mut date, mut copy) = ([0u8; 8], [0u8; 8]);
    let d = exe::new_date(date.as_mut_ptr() as usize, read_u16(dates + match_date_entry::DAY) as u32, read_u16(dates + match_date_entry::YEAR) as u32);
    exe::date_operator_3d(first, copy.as_mut_ptr() as usize, d);
    let last = dates + count as usize * 0x14;
    let d = exe::new_date(date.as_mut_ptr() as usize, read_u16(last - 8) as u32, read_u16(last - 6) as u32);
    exe::date_operator_3d(this + SCOUT_DAY_COMPETITION_DATE, copy.as_mut_ptr() as usize, d);
    exe::crt_free(dates);
    player_search_end_in_a_few_days(this);
    let end = this + player_search_fields::SCOUTING_END_DATE;
    let before = exe::date_sub_days(first, date.as_mut_ptr() as usize, 2);
    let (year, day) = (read_u16(before + 2), read_i16(before));
    if year > read_u16(end + 2) || (year == read_u16(end + 2) && day > read_i16(end)) {
        covered!("sx17_4 competition starts later");
        let before = exe::date_sub_days(first, date.as_mut_ptr() as usize, 2);
        exe::date_operator_3d(end, copy.as_mut_ptr() as usize, before);
    }
}

/// The match `k` of a watched player's 10-match ring (`scouted_player_slot`): the oldest is at the ring start.
pub(crate) unsafe fn player_search_slot_match(slot: usize, k: u8) -> usize {
    slot + 6 + k as i8 as usize * 0x29
}

/// Adds a byte field of every stored match of a watched player's ring (signed, as the original's `movsx`).
pub(crate) unsafe fn player_search_slot_sum(slot: usize, field: usize) -> u16 {
    let mut k = read_u8(slot + scouted_player_slot::HISTORY_START);
    let mut sum = 0i32;
    for _ in 0..read_i8(slot + scouted_player_slot::HISTORY_COUNT).max(0) {
        sum += read_i8(player_search_slot_match(slot, k) + field) as i32;
        k = k.wrapping_add(1);
        if k == 10 {
            k = 0;
        }
    }
    sum as u16
}

/// Appends `entry` to the result array without sorting, growing it by 250 when full (`realloc`; when it fails: the
/// player_search.cpp "Error" box at `line`, `game_fatal_cleanup` and `exit(-1)`).
pub(crate) unsafe fn player_search_append_result(this: usize, entry: usize, line: u32) {
    let (count, capacity) = (this + player_search_fields::RESULT_COUNT, this + SCOUT_DAY_RESULT_CAPACITY);
    if read_u32(count) == read_u32(capacity) {
        write_i32(capacity, read_i32(capacity) + 250);
        let array = exe::crt_realloc(read_usize(this + player_search_fields::RESULTS), read_u32(capacity).wrapping_mul(SCOUT_DAY_RESULT_SIZE as u32));
        write_usize(this + player_search_fields::RESULTS, array);
        if array == 0 {
            show_error_box(0xa701b0, line); // player_search.cpp
            exe::game_fatal_cleanup();
            exe::shared_noop_ret0_5a8f60();
            exe::crt_exit(-1);
        }
    }
    search_result_copy(read_usize(this + player_search_fields::RESULTS) + read_u32(count) as usize * SCOUT_DAY_RESULT_SIZE, entry);
    write_i32(count, read_i32(count) + 1);
}

/// A new result for `person` built on `entry`: his name ref, today as the last update, the flags, the ratings and the
/// bytes +0x29/+0x2a; the byte +0x2b is left as it was (the original's stack leftover) and +0x2c is the note rating.
pub(crate) unsafe fn player_search_fill_result(this: usize, entry: usize, person: Staff, flags: u8, rating: i32) {
    exe::fill_staff_name_ref(person, entry);
    let mut copy = [0u8; 8];
    exe::date_operator_3d(entry + search_result::LAST_UPDATE_DATE, copy.as_mut_ptr() as usize, G_CURRENT_DATE);
    write_u8(entry + search_result::FLAGS, flags);
    write_i32(entry + search_result::CURRENT_WORTH, rating);
    write_u32(entry + search_result::POTENTIAL_WORTH, 0);
    write_u8(entry + search_result::CURRENT_GRADE, 0);
    write_u8(entry + search_result::POTENTIAL_GRADE, 0);
    write_u8(entry + search_result::NOTE_REASON, player_search_note_rating(this, person));
}

/// Clears the slots of the scouted club record whose player is gone from the club: a slot keeps its player while the
/// person is outside the staff table or still has a job at the record's club; otherwise its id becomes −1 and its
/// match count and history ring are zeroed.
pub(crate) unsafe fn player_search_forget_departed(record: usize) {
    for k in 0..0x32 {
        let slot = record + 4 + k * 0x1a2;
        let id = read_i32(slot);
        if id == -1 {
            continue;
        }
        let person = staff_at(id as isize);
        if !person.is_null() && read_i32(person.addr()) >= read_i32(G_STAFF_COUNT) {
            continue;
        }
        let club = person.club_job();
        if !club.is_null() && read_i32(club.addr()) == read_i32(record) {
            continue;
        }
        write_i32(slot, -1);
        write_u16(slot + 4, 0);
        write_u8(slot + scouted_player_slot::HISTORY_START, 0);
        write_u8(slot + scouted_player_slot::HISTORY_COUNT, 0);
    }
}

/// Copies the results that pass the filters into `copy` (the entries removed by flag bit 0 skipped; with the filters
/// at their defaults every entry passes, otherwise `SearchFilters::player_matches_filter`); answers (how many were
/// copied, how many were looked at), and sets `outside_own_squad` when one of those is not of the own squad.
pub(crate) unsafe fn player_search_filter_results(this: usize, copy: usize, outside_own_squad: *mut u32) -> (i32, i32) {
    let filters = this + PLAYER_SEARCH_FILTERS;
    let at_defaults = (read_u32(filters), read_u32(filters + 4)) == SEARCH_FILTERS_DEFAULT_MASKS;
    let matches: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_SEARCH_FILTERS_PLAYER_MATCHES_FILTER);
    let (mut copied, mut seen) = (0, 0);
    let mut k = 0;
    while k < read_i32(this + player_search_fields::RESULT_COUNT) {
        let entry = read_usize(this + player_search_fields::RESULTS) + k as usize * SCOUT_DAY_RESULT_SIZE;
        k += 1;
        if read_u8(entry + search_result::FLAGS) & 1 != 0 {
            continue;
        }
        if at_defaults || matches(filters, entry) != 0 {
            search_result_copy(copy + copied as usize * SCOUT_DAY_RESULT_SIZE, entry);
            copied += 1;
        }
        seen += 1;
        if read_u8(entry + search_result::FLAGS) & 2 == 0 {
            *outside_own_squad = 1; // sx17_5: someone outside the own squad
        }
    }
    (copied, seen)
}

/// Fills the byte an order of the search screen sorts on: the status code (`get_player_status_code`) into +0x2b for
/// `SEARCH_ORDER_BY_STATUS_CODE`, the note rating into +0x2c for `SEARCH_ORDER_BY_NOTE_RATING`.
pub(crate) unsafe fn player_search_prepare_order(this: usize, copy: usize, n: i32, order: usize) {
    for k in 0..n as usize {
        let entry = copy + k * SCOUT_DAY_RESULT_SIZE;
        let person = staff_at(read_i32(entry + search_result::STAFF_ID) as isize);
        if order == SEARCH_ORDER_BY_STATUS_CODE {
            write_u8(entry + search_result::STATUS_CODE, exe::get_player_status_code(person, 0usize, 0usize));
        } else if order == SEARCH_ORDER_BY_NOTE_RATING {
            write_u8(entry + search_result::NOTE_REASON, player_search_note_rating(this, person));
        }
    }
}

/// The nation a manager looks from: his club's nation, else his national side's nation (when he has one), else his own.
pub(crate) unsafe fn player_search_viewing_nation(owner: Staff) -> usize {
    let club = owner.club_job();
    if !club.is_null() && !club.nation().is_null() {
        return club.nation().addr();
    }
    if !owner.national_job().is_null() {
        return owner.national_job().nation().addr();
    }
    owner.nation().addr()
}

/// Whether a quick search (any type but 3) knows the player: a reputation the manager sees of at least 4000
/// (`database_get_staff_reputation_for_viewer`), a scout request of the manager's club (`has_scout_request`), or, from
/// the manager's continent (`nation::ACTUAL_REGION`), a player who is transfer or loan listed or eligible for the
/// manager's national side.
pub(crate) unsafe fn player_search_knows_player(owner: Staff, own_club: Club, view: usize, person: Staff, club: usize) -> Option<bool> {
    if exe::database_get_staff_reputation_for_viewer(person, owner, 0) >= 4000 { // sx17_5: the famous players
        return Some(true);
    }
    if exe::scout_manager_has_scout_request(read_usize(G_SCOUT_MANAGER), person, own_club, 0) != 0 {
        return Some(true);
    }
    let nation = player_search_person_nation(person, club);
    if nation == 0 || Nation(nation).actual_region() != Nation(view).actual_region() {
        return None;
    }
    exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), person); // looked up again and dropped
    Some(exe::staff_is_transfer_listed_or_requested(person, 0usize) != 0 || exe::staff_is_loan_listed(person, 0usize) != 0
        || exe::national_teams_player_is_eligible(read_usize(G_NATIONAL_TEAMS), person, owner) != 0)
}

/// A file search answer that failed: unless `quiet`, the player_search.cpp "Error" box at `line`; the file (if open) is
/// closed and the answer is 0.
pub(crate) unsafe fn player_search_file_failed(file: usize, quiet: u32, line: u32) -> u32 {
    if quiet == 0 {
        show_error_box(0xa701b0, line); // player_search.cpp
    }
    if file != 0 {
        exe::crt_fclose(file);
    }
    0
}

/// After a search file was read or written: the title (+0xb) becomes the file's name (`_splitpath`).
pub(crate) unsafe fn player_search_title_from_path(this: usize, path: usize) {
    exe::crt_strtok(path, 0usize, 0usize, (this + player_search_fields::TITLE) as *mut u8, core::ptr::null_mut());
}

/// The search's flags after a file: the report mark and +0x2ac set, +0x2a8 = has a password (+0x139).
pub(crate) unsafe fn player_search_file_flags(this: usize) {
    write_u32(this + SCOUT_DAY_REPORT_MARK, 1);
    write_u32(this + player_search_fields::HAS_PASSWORD, (read_u8(this + player_search_fields::PASSWORD) != 0) as u32);
    write_u32(this + player_search_fields::FILE_LINKED, 1);
}

/// Writes one of the search's nation filters as a name: the length (with the NUL) and the nation's short name, or a
/// length 0 for no nation (−1). Answers the "Error" line of the write that failed: `lines` = (the length of a named
/// nation, its name, the length 0).
pub(crate) unsafe fn player_search_write_nation_filter(file: usize, nation: i32, lines: (u32, u32, u32)) -> Result<(), u32> {
    let (len_line, name_line, none_line) = lines;
    let mut len = 0u32;
    if nation == -1 {
        return if exe::crt_fwrite(&mut len as *mut u32 as usize, 4, 1, file) == 1 { Ok(()) } else { Err(none_line) };
    }
    let name = read_usize(G_NATION_TABLE).wrapping_add(nation as usize * nation::SIZE) + nation::SHORT_NAME;
    len = c_string_len(name) as u32 + 1;
    if exe::crt_fwrite(&mut len as *mut u32 as usize, 4, 1, file) != 1 {
        return Err(len_line);
    }
    if exe::crt_fwrite(name, len, 1, file) != 1 {
        return Err(name_line);
    }
    Ok(())
}

/// Reads one of the search's nation filters back: the length and, when it is 1..0x1a, the name, looked up among the
/// nations' short names (−1 when none matches); a length outside that range gives −1 without reading a name. Answers
/// the nation, or the failed line (`len_line` / `name_line`).
pub(crate) unsafe fn player_search_read_nation_filter(file: usize, len_line: u32, name_line: u32) -> Result<i32, u32> {
    let mut len = 0u32;
    if exe::crt_fread(&mut len as *mut u32 as usize, 4, 1, file) != 1 {
        return Err(len_line);
    }
    if len == 0 || len > SEARCH_FILE_NATION_NAME_MAX {
        return Ok(-1);
    }
    let mut name = [0u8; SEARCH_FILE_NATION_NAME_MAX as usize + 2];
    if exe::crt_fread(name.as_mut_ptr() as usize, len, 1, file) != 1 {
        return Err(name_line);
    }
    let table = read_usize(G_NATION_TABLE);
    Ok((0..read_i32(G_NATION_COUNT))
        .find(|&k| guio_same_c_string(name.as_ptr() as usize, table + k as usize * nation::SIZE + nation::SHORT_NAME))
        .unwrap_or(-1))
}

/// How far the judge's eye is off for this player: 0 when 30 − his judging ability (non-player attribute 5) is below
/// the player's id modulo 30; otherwise (30 − ability) mod 8 + id mod 7 − 3, negated when odd.
pub(crate) unsafe fn player_search_judging_offset(judge: Staff, player: Staff) -> i8 {
    let blind = 30i8.wrapping_sub(exe::staff_get_non_player_attribute(judge, 5)) as i32;
    let id = read_i32(player.addr());
    if blind < id % 30 {
        return 0;
    }
    let offset = ((blind % 8) as i8).wrapping_add((id % 7) as i8).wrapping_sub(3);
    if offset as i32 % 2 != 0 { offset.wrapping_neg() } else { offset }
}

/// The set-piece phrases: corners ("an expert in dead-ball situations" with free kicks too, else "an excellent corner
/// taker"), else free kicks ("a free-kick specialist"); then penalties ("an iron nerve" with pressure, else "takes an
/// excellent penalty").
pub(crate) unsafe fn trait_specialities(p: &mut TraitPhrases, strengths: u16) {
    if strengths & TRAIT_CORNERS != 0 {
        let text = if strengths & TRAIT_FREE_KICKS != 0 { 0xa7598c } else { 0xa7596c };
        trait_phrase(&mut p.specialities, &mut p.speciality_count, text);
    } else if strengths & TRAIT_FREE_KICKS != 0 {
        trait_phrase(&mut p.specialities, &mut p.speciality_count, 0xa75950);
    }
    if strengths & TRAIT_PENALTIES != 0 {
        let text = if strengths & TRAIT_PRESSURE != 0 { 0xa7591c } else { 0xa75900 };
        trait_phrase(&mut p.specialities, &mut p.speciality_count, text);
    }
}

/// The good points, two at most: "reliability" (consistency and professionalism) or "consistency", else "professional
/// approach"; then loyalty, leadership, pressure, determination, work rate, maturity and bravery in that order.
pub(crate) unsafe fn trait_positives(p: &mut TraitPhrases, strengths: u16) {
    if strengths & TRAIT_CONSISTENCY != 0 {
        let text = if strengths & TRAIT_PROFESSIONALISM != 0 { 0xa758f4 } else { 0xa758e8 };
        trait_phrase(&mut p.positives, &mut p.positive_count, text);
    } else if strengths & TRAIT_PROFESSIONALISM != 0 {
        trait_phrase(&mut p.positives, &mut p.positive_count, 0xa758d0);
    }
    for (bit, text) in [(TRAIT_LOYALTY, 0xa758c8), (TRAIT_LEADERSHIP, 0xa758bc), (TRAIT_PRESSURE, 0xa758a0), (TRAIT_DETERMINATION, 0xa75890),
                        (TRAIT_WORK_RATE, 0xa75880), (TRAIT_TEMPERAMENT, 0xa75874), (TRAIT_BRAVERY, 0xa7586c)] {
        if strengths & bit != 0 && p.positive_count < 2 {
            trait_phrase(&mut p.positives, &mut p.positive_count, text);
        }
    }
}

/// The bad points: low loyalty reads as ambition (under 23 and the club below reputation 3250 "ambitious...", below
/// 6250 "very ambitious..."; over 25 "loyal only to the highest paying club"; otherwise a good point, "hungry for
/// success"); then, as the first bad point only, "lazy", "inconsistent", "unprofessional"; "highly strung" up to two;
/// pressure as the first only ("too young..." under 21, else "unable to handle pressure"); determination up to two
/// ("lacking in determination", or "also lacks determination" after another).
pub(crate) unsafe fn trait_negatives(p: &mut TraitPhrases, weaknesses: u16, club_reputation: i16, age: i8) {
    if weaknesses & TRAIT_LOYALTY != 0 {
        if club_reputation < 0xcb2 && age < 23 {
            trait_phrase(&mut p.negatives, &mut p.negative_count, 0xa75820);
        } else if club_reputation < 0x186a && age < 23 {
            trait_phrase(&mut p.negatives, &mut p.negative_count, 0xa757c4);
        } else if age > 25 {
            trait_phrase(&mut p.negatives, &mut p.negative_count, 0xa7579c);
        } else if p.positive_count < 2 {
            trait_phrase(&mut p.positives, &mut p.positive_count, 0xa75788);
        }
    }
    for (bit, text) in [(TRAIT_WORK_RATE, 0xa75780), (TRAIT_INCONSISTENT, 0xa75770), (TRAIT_PROFESSIONALISM, 0xa75760)] {
        if weaknesses & bit != 0 && p.negative_count == 0 {
            trait_phrase(&mut p.negatives, &mut p.negative_count, text);
        }
    }
    if weaknesses & TRAIT_TEMPERAMENT != 0 && p.negative_count < 2 {
        trait_phrase(&mut p.negatives, &mut p.negative_count, 0xa75750);
    }
    if weaknesses & TRAIT_PRESSURE != 0 && p.negative_count == 0 {
        let text = if age < 0x15 { 0xa75728 } else { 0xa7570c };
        trait_phrase(&mut p.negatives, &mut p.negative_count, text);
    }
    if weaknesses & TRAIT_DETERMINATION != 0 && p.negative_count < 2 {
        let text = if p.negative_count == 0 { 0xa756f0 } else { 0xa756d4 };
        trait_phrase(&mut p.negatives, &mut p.negative_count, text);
    }
}

/// A qsort order over search results by a dword field, highest first; a null entry after everything.
pub(crate) unsafe fn player_search_order_by_field_desc(a: usize, b: usize, field: usize) -> i32 {
    if a == 0 {
        return 1;
    }
    if b == 0 {
        return -1;
    }
    read_i32(b + field).wrapping_sub(read_i32(a + field))
}

/// Runs an order side by side (it only reads): the answers must match.
pub(crate) unsafe fn player_search_compare_order(name: &str, a: usize, b: usize, original: unsafe extern "C" fn(usize, usize) -> i32, copy: unsafe extern "C" fn(usize, usize) -> i32) -> i32 {
    let r = original(a, b);
    let n = copy(a, b);
    SCOREBOARD.record(r == n, || format!("{}({:#x}, {:#x}) original={} rust={}", name, a, b, r, n));
    r
}

/// Copies the `count` report entries of `entries` that are flagged `position` and not excluded into `out`, in order,
/// and answers how many it copied (nothing without entries, an output or a positive count). An entry needs a staff id
/// from 0 to the staff count.
/// Defect of the original: the id equal to the staff count (one past the table) is accepted.
pub(crate) unsafe fn player_search_collect_report_position(count: u32, entries: usize, club: usize, out: usize, position: u32) -> u8 {
    let count = count as u8 as i8;
    // cdecl(count, entries, club, out): the club (3rd) is only checked against null; the output is the 4th
    // (0x7bfbe3, 0x7bfbf3; fixed 25/11/2026: the port had taken the club for the output)
    if count == 0 || entries == 0 || club == 0 || out == 0 {
        return 0;
    }
    let mut copied = 0u8;
    for k in 0..count.max(0) as usize {
        let entry = entries + k * REPORT_ENTRY_SIZE;
        let id = read_i32(entry + 4);
        if id < 0 || id > read_i32(G_STAFF_COUNT) { // sx17_8: the staff id range
            continue;
        }
        let flags = read_u32(entry + REPORT_ENTRY_FLAGS);
        if flags & REPORT_ENTRY_EXCLUDED != 0 || flags & position == 0 {
            continue;
        }
        core::ptr::copy_nonoverlapping(entry as *const u8, (out + copied as i8 as usize * REPORT_ENTRY_SIZE) as *mut u8, REPORT_ENTRY_SIZE);
        copied = copied.wrapping_add(1);
    }
    copied
}

/// Runs a position pick side by side over the output (as many entries as the input) and the answer.
pub(crate) unsafe fn player_search_compare_pick(name: &str, count: u32, entries: usize, club: usize, out: usize,
                                     original: unsafe extern "C" fn(u32, usize, usize, usize) -> u8, copy: unsafe extern "C" fn(u32, usize, usize, usize) -> u8) -> u8 {
    let n = (count as u8 as i8).max(0) as usize;
    if out == 0 || n == 0 {
        return original(count, entries, club, out);
    }
    let (r, c, same, mo, mr) = crate::comparison::side_by_side(&[(out, n * REPORT_ENTRY_SIZE)], || original(count, entries, club, out), || copy(count, entries, club, out));
    SCOREBOARD.record(same && r == c, || format!("{}({}) original={} rust={} {:?}", name, n, r, c, first_differences(&mo, &mr)));
    r
}

/// The opponent of the scout's club in its first unplayed fixture (home goals 0xff) from tomorrow to 8 weeks ahead
/// (`fixture_manager_find_fixtures` with every competition, side −2 and the reserves); 0 when there is none.
pub(crate) unsafe fn scout_next_opponent(scout_club: Club) -> Club {
    let mut list = [0u8; 0xe];
    let list = list.as_mut_ptr() as usize;
    exe::new_llist(list);
    let (mut tomorrow, mut later) = ([0u8; 8], [0u8; 8]);
    exe::date_add_days(G_CURRENT_DATE, tomorrow.as_mut_ptr() as usize, 1);
    exe::date_add_weeks(G_CURRENT_DATE, &mut later, 8);
    let (tomorrow, later) = (tomorrow.as_ptr() as usize, later.as_ptr() as usize);
    exe::fixture_manager_find_fixtures(read_usize(G_FIXTURE_MANAGER), read_u32(tomorrow), read_u32(tomorrow + 2), read_u16(later) as u32,
                                       read_u16(later + 2) as u32, read_u32(scout_club.addr()), list, u32::MAX, (-2i32) as u32, 1);
    let mut opponent = Club(0);
    if read_u16(list + llist::COUNT) != 0 {
        write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
        let mut fixture = Fixture(exe::llist_get_next(list));
        while !fixture.is_null() && fixture.home_goals() != -1 {
            fixture = Fixture(exe::llist_get_next(list));
        }
        if !fixture.is_null() {
            opponent = if fixture.home_club() == scout_club { fixture.away_club() } else { fixture.home_club() };
        }
    }
    exe::drop_llist(list);
    opponent
}

/// Whether a person may be on the scout list at all: a player (job player, player-manager, player-assistant or
/// player-coach) whose contract club is not the scout's, with a player sheet, not retiring, without a future transfer
/// and, when following an opponent, at that club.
pub(crate) unsafe fn scout_target_candidate(person: Staff, scout_club: Club, opponent: Club) -> bool {
    let club = player_search_contract_club(person);
    if !matches!(person.job_for_club(), job_kind::PLAYER | job_kind::PLAYER_COACH | job_kind::PLAYER_MANAGER | job_kind::PLAYER_ASSISTANT_MANAGER) {
        return false;
    }
    if club == scout_club.addr() || person.player().is_null() {
        return false;
    }
    if exe::player_regen_get_retirement_status(read_usize(G_PLAYER_REGEN), person) != 0 {
        return false;
    }
    if exe::transfer_manager_get_future_transfer(read_usize(G_TRANSFER_MANAGER), person, 0) != 0 {
        return false;
    }
    opponent.is_null() || person.club_job() == opponent
}

/// Rates one person for the scout list and appends him when he is worth it: the two worths (`scout_target_worths`; both 0
/// for a youth assignment over 24); without an opponent, only when one of them is above
/// 0.6 × the target and the player's interest in joining the scout's club is at least 3.15. The result: his name ref,
/// the default date, today, flag 1, the worths, their grades (the potential's 4 above 2 × reputation + 10500, the
/// current's above + 10750), the unset byte 0 and the owner's note rating.
pub(crate) unsafe fn scout_target_add(this: usize, person: Staff, scout: Staff, scout_club: Club, opponent: Club, target: i32, default_date: usize) {
    let (mut current, mut potential) = scout_target_worths(this, person, scout);
    if read_u32(this + player_search_fields::ASSIGNED_BASE) != 0 && (person.age() as i8) > 24 {
        current = 0;
        potential = 0;
    }
    if opponent.is_null() {
        let bar = target as f64 * read_f64(rdata::F64_0_6);
        if current as f64 <= bar && potential as f64 <= bar {
            return;
        }
        let interest = exe::shortlist_manager_staff_interest_in_joining_club(read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SHORTLIST_MANAGER), person, scout_club, 1, 0, 1, 0);
        if interest < read_f64(rdata::F64_3_15) {
            return; // rx06_2: he would not come
        }
    }
    let mut entry = [0u8; SCOUT_DAY_RESULT_SIZE];
    let e = entry.as_mut_ptr() as usize;
    exe::fill_staff_name_ref(person, e);
    let mut tmp = [0u32; 2];
    exe::date_operator_3d(e + search_result::NAME_REF_DATE, tmp.as_mut_ptr() as usize, default_date);
    exe::date_operator_3d(e + search_result::LAST_UPDATE_DATE, tmp.as_mut_ptr() as usize, G_CURRENT_DATE);
    write_u8(e + search_result::FLAGS, 1);
    write_i32(e + RESULT_CURRENT_WORTH, current);
    write_i32(e + RESULT_POTENTIAL_WORTH, potential);
    write_u8(e + RESULT_NOTE_RATING, player_search_note_rating(this, person));
    let reputation = scout_club.reputation() as i32;
    write_u8(e + RESULT_CURRENT_GRADE, scout_grade(current, target as f64, reputation, 10750));
    write_u8(e + RESULT_POTENTIAL_GRADE, scout_grade(potential, target as f64, reputation, 10500));
    write_u8(e + RESULT_UNSET_BYTE, 0); // the original leaves its stack leftover here
    player_search_append_result(this, e, 0x60c);
}

/// Whether result `r` stays on a scout list without an opponent: the player's nation (his club's, else his own) is the
/// assigned nation or its region the assigned region; or, on a youth assignment, a player under 20 from the region of
/// the scout club's nation or worth more than 33333 later, who is free or at least 3.5 interested in the scout's club.
/// Never one of the scout club's nation whom the scout already rates at 4000 or more. It is weighed for every result,
/// also when following an opponent (then nothing is removed).
pub(crate) unsafe fn scout_target_keeps(this: usize, r: usize, scout: Staff, scout_club: Club) -> bool {
    let person = staff_at(read_i32(r + search_result::STAFF_ID) as isize);
    let club = person.club_job();
    let mut nation = if !club.is_null() { club.nation() } else { Nation(0) };
    if nation.is_null() {
        nation = person.nation();
    }
    let assigned = read_i32(this + player_search_fields::ASSIGNED_NATION);
    let region = read_i8(this + player_search_fields::ASSIGNED_REGION);
    let keep = if assigned > -1 && !nation.is_null() && read_i32(nation.addr()) == assigned {
        true
    } else if region > -1 && !nation.is_null() && nation.actual_region() as i8 == region {
        true
    } else if read_u32(this + player_search_fields::ASSIGNED_BASE) != 0 && (person.age() as i8) < 20 {
        let near = !nation.is_null() && nation.actual_region() == scout_club.nation().actual_region();
        (near || read_i32(r + RESULT_POTENTIAL_WORTH) > 33333)
            && (club.is_null()
                || exe::shortlist_manager_staff_interest_in_joining_club(read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SHORTLIST_MANAGER), person, scout_club, 0, 0, 5, 0) >= read_f64(rdata::F64_3_5))
    } else {
        false
    };
    keep && !(nation == scout_club.nation() && exe::database_get_staff_reputation_for_viewer(person, scout, 0) >= 4000)
}

/// The two worths of a reported player: now, `bias` − random(500) + the role score `ROLE_REPORTED_CURRENT_WORTH` +
/// random(500), corrected (`scout_current_discounts`); under 25 the future one the same way with `ROLE_POTENTIAL_WORTH`,
/// with the low current correction (`scout_potential_discounts`); 0 from 25 on.
pub(crate) unsafe fn scout_report_worths(player: Staff, scout: Staff, bias: i32) -> (i32, i32) {
    let (speed, physique) = scout_speed_and_physique(player.player());
    let age = player.age() as i8;
    let judged = |role: u32| {
        let worth = bias.wrapping_sub(exe::utils_random(500)).wrapping_add(scout_role_score(player, scout, role));
        worth.wrapping_add(exe::utils_random(500))
    };
    let current = scout_current_discounts(judged(ROLE_REPORTED_CURRENT_WORTH), age, physique, speed);
    if age >= 25 {
        return (current, 0);
    }
    (current, scout_potential_discounts(judged(ROLE_POTENTIAL_WORTH), current, age, physique, speed, true))
}

/// The player's result is brought up to date, or added. Found (bsearch by person): today as the last update, the
/// worths, the grades and the note rating (the flag byte is or-ed with the new result's 0); answers whether it already
/// had a grade 5. Not found, with a grade above 0 and an assignment by nation, competition, youth or region: appended
/// (`player_search_append_result`, line 0x1131) and the array sorted by person.
pub(crate) unsafe fn scout_report_update_result(this: usize, entry: usize) -> bool {
    let count = read_u32(this + player_search_fields::RESULT_COUNT);
    let found = if count != 0 {
        exe::crt_bsearch(entry, read_usize(this + player_search_fields::RESULTS), count, SCOUT_DAY_RESULT_SIZE as u32, ORDER_BY_PERSON)
    } else {
        0
    };
    if found != 0 {
        let top = read_u8(found + RESULT_CURRENT_GRADE) == 5 || read_u8(found + RESULT_POTENTIAL_GRADE) == 5;
        exe::date_operator_3d(found + search_result::LAST_UPDATE_DATE, [0u32; 2].as_mut_ptr() as usize, G_CURRENT_DATE);
        write_u32(found + RESULT_CURRENT_WORTH, read_u32(entry + RESULT_CURRENT_WORTH));
        write_u32(found + RESULT_POTENTIAL_WORTH, read_u32(entry + RESULT_POTENTIAL_WORTH));
        write_u8(found + RESULT_CURRENT_GRADE, read_u8(entry + RESULT_CURRENT_GRADE));
        write_u8(found + RESULT_POTENTIAL_GRADE, read_u8(entry + RESULT_POTENTIAL_GRADE));
        write_u8(found + RESULT_NOTE_RATING, read_u8(entry + RESULT_NOTE_RATING));
        return top;
    }
    if read_u8(entry + RESULT_CURRENT_GRADE) == 0 && read_u8(entry + RESULT_POTENTIAL_GRADE) == 0 {
        return false;
    }
    if read_i32(this + player_search_fields::ASSIGNED_NATION) > -1 || read_i32(this + player_search_fields::ASSIGNED_COMP) > -1
        || read_u32(this + player_search_fields::ASSIGNED_BASE) != 0 || read_i8(this + player_search_fields::ASSIGNED_REGION) > -1 {
        covered!("rx06_3 a new result");
        player_search_append_result(this, entry, 0x1131);
        player_search_sort_results(this);
    }
    false
}

/// The transfer rumour of a well graded player (grade above 2): the scout club must have finances and not be a national
/// team; it happens 1 time in 37 − current reputation / 300; below a reputation of 5000 + random(2000), only for a
/// player at a human club. With an interest of 3.15 or more, the seller is the club of his contract (none on a type 5
/// contract), which becomes the club of the news' strength flags. A guessed shortlist slot (price random(20000), or
/// −10000 without budget or money; valuation random(40000), both as 16-bit values) decides whether it is a
/// compensation deal; otherwise the seller's asking price (the human asking price at a human club, else
/// `calc_asking_price` with 0, 1, 1). When the budget or the balance reaches 0.75 × the price, the media hears of the
/// interest.
pub(crate) unsafe fn scout_report_rumour(run: &mut ScoutReportRun, player: Staff, scout_club: Club, strength_club: &mut usize) {
    let finance = exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), scout_club);
    if finance == 0 || exe::database_is_national_team(scout_club) != 0 {
        return;
    }
    let reputation = read_i16(player.player().addr() + player_sheet::CURRENT_REPUTATION) as i32;
    if exe::utils_random(37 - reputation / 300) != 0 {
        return; // rx06_3: no rumour today
    }
    if reputation <= exe::utils_random(2000) + 5000 {
        let club = player.club_job();
        if club.is_null() || exe::human_manager_is_human_club(club, 0, 1, 0, 0) == 0 {
            return;
        }
    }
    if scout_report_interest(player, scout_club) < read_f64(rdata::F64_3_15) {
        return;
    }
    covered!("rx06_3 a transfer rumour");
    let contract = Contract(exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), player));
    write_usize(G_CONTRACT_LOOKUP_RESULT, contract.addr());
    let seller = if !contract.is_null() && contract.contract_type() & 0x3f != 5 { club_at(contract.club() as isize).addr() } else { 0 };
    *strength_club = seller;
    let contract = exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), player); // asked again, not kept
    let mut slot = [0u8; 0x25];
    let s = slot.as_mut_ptr() as usize;
    exe::date_date_54a110(s + shortlist_slot::DATE);
    write_i32(s + shortlist_slot::PRICE, exe::utils_random(20000) as i16 as i32);
    write_i32(s + shortlist_slot::VALUATION, exe::utils_random(40000) as i16 as i32);
    let budget = || exe::finance_get_transfer_budget(finance, player.addr() as u32, 1, 0usize, 1, 0);
    if budget() <= 0 || read_i64(finance + finance::BALANCE) <= 0 {
        write_i32(s + shortlist_slot::PRICE, -10000);
    }
    let mut fee = 0i32;
    let deal = exe::shortlist_manager_is_compensation_deal(read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SHORTLIST_MANAGER), s, contract, scout_club, &mut fee);
    let price = if seller != 0 && deal == 0 {
        if exe::human_manager_is_human_club(seller, 0, 1, 0, 0) != 0 {
            exe::contract_manager_get_human_asking_price(read_usize(G_CONTRACT_MANAGER), seller, scout_club, player)
        } else {
            exe::contract_manager_calc_asking_price(read_usize(G_CONTRACT_MANAGER), seller, scout_club, player, 0, 1, 1)
        }
    } else {
        0
    };
    let floor = price as f64 * read_f64(rdata::F64_0_75);
    if (budget() as f64) < floor && (read_i64(finance + finance::BALANCE) as f64) < floor {
        return;
    }
    let interest = scout_report_interest(player, scout_club);
    run.add_transfer_interest(player, scout_club, price, interest);
}

/// The report record the caller asked for (`mode` 1 requested or 2 general; mode 2 only with a grade of 4 or more):
/// the mode, the slot, the player's age, positions and grades, the scout club id, the player's and the scout's name
/// references, the watched match (side club from `result`) and the eligibility: 1 and the permit outcome when he needs a
/// work permit, else 2 through a second nationality or 0, and 0. A scout without a club: nothing. Answers whether the
/// record was filled.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn scout_report_fill_record(this: usize, record: usize, mode: u8, player: Staff, scout: Staff, grades: (u8, u8), fixture: Fixture,
                                   result: usize, side: u8, permit: (bool, bool)) -> bool {
    if mode == 2 && grades.0 < 4 && grades.1 < 4 {
        return false; // rx06_3: a general report needs a 4
    }
    if scout.club_job().is_null() {
        return false;
    }
    covered!("rx06_3 the report record");
    write_u8(record + scout_report::REPORT_MODE, mode);
    write_u8(record + SCOUT_REPORT_SLOT, read_u8(this + SCOUT_DAY_SLOT));
    write_u8(record + scout_report::PLAYER_AGE, player.age() as u8);
    write_u16(record + scout_report::POSITION_MASK, exe::formation_get_position_mask(player.player()));
    write_u8(record + scout_report::CURRENT_RATING, grades.0);
    write_u8(record + scout_report::POTENTIAL_RATING, grades.1);
    write_u32(record + scout_report::CLUB_ID, read_u32(scout.club_job().addr()));
    exe::fill_staff_name_ref(player, record + scout_report::PLAYER_NAME_REF);
    exe::fill_staff_name_ref(scout, record + scout_report::SCOUT_NAME_REF);
    if !fixture.is_null() {
        write_u32(record + scout_report::HAS_MATCH, 1);
        write_u32(record + scout_report::LEAGUE_MATCH, (fixture.home_side_mark() == 0) as u32);
        exe::fill_match_record_from_fixture(fixture, scout_report_side_club(result, side), record);
    } else {
        write_u32(record + scout_report::HAS_MATCH, 0);
    }
    let (needs, granted) = permit;
    if needs {
        write_u8(record + scout_report::ELIGIBILITY_NOTE, 1);
        write_u32(record + scout_report::WORK_PERMIT_GRANTED, granted as u32);
    } else {
        write_u8(record + scout_report::ELIGIBILITY_NOTE, if scout_report_second_nationality(player, scout) { 2 } else { 0 });
        write_u32(record + scout_report::WORK_PERMIT_GRANTED, 0);
    }
    true
}

/// The recommendation news 0x138b to the manager: slot, the scout, age, positions, the player, his club id (−1 none),
/// the two grades, the assignment (nation, region, competition, youth), whether from a match, whether a league match,
/// whether a record was asked, the work permit (1 and the outcome; else 2 through a second nationality or 0, and 0),
/// the strength and weakness words (`player_search_assess_player_traits`), the watched match, 0x420e9 and the player's
/// strength flags for `strength_club`.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn scout_report_news(run: &mut ScoutReportRun, this: usize, player: Staff, scout: Staff, owner: Staff, grades: (u8, u8), mode: u8,
                            fixture: Fixture, result: usize, side: u8, permit: (bool, bool), strength_club: usize) {
    covered!("rx06_3 the recommendation news");
    let mut item = [0u8; 0x100];
    let it = item.as_mut_ptr() as usize;
    exe::new_newsitem(it, 0x138b, 0);
    let mut n: u8 = 0;
    let age = player.age() as i8;
    let positions = exe::formation_get_position_mask(player.player()) as i16;
    let mut name = [0u8; 0x20];
    exe::fill_staff_name_ref(player, name.as_mut_ptr() as usize);
    let club_id = if strength_club != 0 { read_i32(strength_club) } else { -1 };
    let mut game = [0u8; MATCH_DATA_SIZE];
    if !fixture.is_null() {
        exe::date_date_54a110(game.as_mut_ptr() as usize);
        exe::fill_match_record_from_fixture(fixture, scout_report_side_club(result, side), game.as_mut_ptr() as usize);
    }
    let slot = |n: &mut u8, v: u32| {
        exe::newsitem_set_slot(it, *n as i8, v);
        *n = n.wrapping_add(1);
    };
    slot(&mut n, read_i8(this + SCOUT_DAY_SLOT) as i32 as u32);
    exe::write_staff_name_ref_to_news(this + player_search_fields::SCOUT_NAME_REF, it, &mut n);
    slot(&mut n, age as i32 as u32);
    slot(&mut n, positions as i32 as u32);
    exe::write_staff_name_ref_to_news(name.as_ptr() as usize, it, &mut n);
    slot(&mut n, club_id as u32);
    slot(&mut n, grades.0 as u32);
    slot(&mut n, grades.1 as u32);
    slot(&mut n, read_u32(this + player_search_fields::ASSIGNED_NATION));
    slot(&mut n, read_i8(this + player_search_fields::ASSIGNED_REGION) as i32 as u32);
    slot(&mut n, read_u32(this + player_search_fields::ASSIGNED_COMP));
    slot(&mut n, read_u32(this + player_search_fields::ASSIGNED_BASE));
    slot(&mut n, !fixture.is_null() as u32);
    slot(&mut n, (!fixture.is_null() && fixture.home_side_mark() == 0) as u32);
    slot(&mut n, (mode != 0) as u32);
    let (needs, granted) = permit;
    if needs {
        slot(&mut n, 1);
        slot(&mut n, granted as u32);
    } else {
        slot(&mut n, if scout_report_second_nationality(player, scout) { 2 } else { 0 });
        slot(&mut n, 0);
    }
    let mut words = [0i16; 2];
    exe::player_search_assess_player_traits(player, scout, words.as_mut_ptr().add(1), words.as_mut_ptr());
    slot(&mut n, words[1] as i32 as u32);
    slot(&mut n, words[0] as i32 as u32);
    if !fixture.is_null() {
        exe::write_match_record_to_news(game.as_ptr() as usize, it, &mut n);
    }
    slot(&mut n, 0x420e9);
    // the index byte is taken before the strength flags are asked (the original bumps it first; nothing reads it after)
    exe::newsitem_set_slot(it, n as i8, exe::staff_get_player_strength_flags(player, strength_club));
    run.day.deliver(it, owner);
}

/// The news items the original delivered into `owner`'s inbox ring since `next_before`, against the dry run's (kind
/// +0..+3 and data +5..+0xcc); the differences.
pub(crate) unsafe fn scout_report_news_differences(owner: i32, next_before: Option<i32>, expected: &[[u8; 0xcd]]) -> Vec<String> {
    let mut wrong = Vec::new();
    if expected.is_empty() {
        return wrong;
    }
    let news = read_usize(G_NEWS);
    let idx = owner.wrapping_sub(read_i32(G_STAFF_COUNT)).wrapping_add(0x10);
    let inbox = if idx >= 0 && news != 0 { read_usize(news + news_fields::HUMAN_INBOXES) + idx as usize * 12 } else { 0 };
    if inbox == 0 || read_i32(inbox) == -1 {
        wrong.push(format!("{} news items expected, no inbox", expected.len()));
        return wrong;
    }
    let start = read_i32(inbox);
    let mut slot = next_before.unwrap_or(start);
    for (k, e) in expected.iter().enumerate() {
        let item = read_usize(news).wrapping_add((slot as usize).wrapping_mul(NEWS_NEWS_RECORD_SIZE));
        let got = core::slice::from_raw_parts(item as *const u8, 0xcd);
        if got[0..4] != e[0..4] || got[5..] != e[5..] {
            wrong.push(format!("news {} kind {:#x} x {:#x}", k, read_u32(item), u32::from_le_bytes([e[0], e[1], e[2], e[3]])));
        }
        slot += 1;
        if slot == start + 0x64 {
            slot = start;
        }
    }
    wrong
}

/// Reads a scout search news item (`NewsItem::get_slot` and `read_staff_name_ref_from_news`).
pub(crate) unsafe fn scout_search_news(news: usize) -> ScoutSearchNews {
    let mut scout = [0u8; 0x18];
    exe::date_date_54a110(scout.as_mut_ptr() as usize + record_holder::DATE);
    let slot = exe::newsitem_get_slot(news, 0) as u8;
    let mut n: u8 = 1;
    exe::read_staff_name_ref_from_news(news, &mut n, scout.as_mut_ptr());
    let mut next = || {
        let v = exe::newsitem_get_slot(news, n as u32);
        n = n.wrapping_add(1);
        v
    };
    let nation = next() as i32;
    let region = next() as u8 as i8;
    let comp = next() as i32;
    let youth = next();
    let subject = if nation > -1 {
        Some(ScoutSearchSubject::Nation(nation_by_id(nation as usize)))
    } else if region > -1 {
        Some(ScoutSearchSubject::Region(region as u8))
    } else if comp > -1 {
        Some(ScoutSearchSubject::Competition(read_usize(G_CLUB_COMP_TABLE) + comp as usize * 0x6b)) // 0x6b: the competition record
    } else if youth != 0 {
        Some(ScoutSearchSubject::Youth)
    } else {
        None
    };
    ScoutSearchNews { slot, scout, subject }
}

/// The name of what a search looks at, into `out` (`nation_get_nationality_adjective`, `get_region_name` or the
/// competition name), with its gender (regions 0x64); the youth search has neither.
pub(crate) unsafe fn scout_search_subject_name(subject: ScoutSearchSubject, out: &mut [u8; 0xc8]) -> i32 {
    match subject {
        ScoutSearchSubject::Nation(nation) => {
            exe::nation_get_nationality_adjective(nation, out.as_mut_ptr() as usize, 0xc8, 1);
            read_i8(nation + nation::GENDER_NAME) as i32
        }
        ScoutSearchSubject::Region(region) => {
            exe::get_region_name(region as u32, out.as_mut_ptr() as usize, 0xc8, 1);
            0x64
        }
        ScoutSearchSubject::Competition(comp) => {
            let name = core::ffi::CStr::from_ptr((comp + competition::NAME) as *const core::ffi::c_char).to_bytes_with_nul();
            out[..name.len()].copy_from_slice(name);
            read_i8(comp + competition::GENDER_NAME) as i32
        }
        ScoutSearchSubject::Youth => 0,
    }
}

/// The search sentence into `NEWS_TEXT_BUFFER`, set as the text of `out`: "Scout <scout> has (completed his search
/// and) found no / one / <n> suitable players in his <place> search". `gender` is passed twice before the names (100 for none); a completed
/// sentence names the place before the number, one in progress after it.
pub(crate) unsafe fn search_sentence(out: usize, texts: &[u32; 6], completed: bool, found: i32, gender: Option<i32>, scout: usize, place: usize) {
    let buf = NEWS_TEXT_BUFFER;
    let k = match found { 0 => 0, 1 => 1, _ => 2 } + if completed { 0 } else { 3 }; // rxt_1: none, one, several
    let tpl = texts[k];
    match (gender, k) {
        (Some(g), 2) => story_lang!(buf, tpl, g, g, scout, place, found),
        (Some(g), 5) => story_lang!(buf, tpl, g, g, scout, found, place),
        (Some(g), _) => story_lang!(buf, tpl, g, g, scout, place),
        (None, 2) => story_lang!(buf, tpl, scout, place, found),
        (None, 5) => story_lang!(buf, tpl, scout, found, place),
        (None, _) => story_lang!(buf, tpl, scout, place),
    }
    exe::text_set_string(out, buf as *const u8);
}

/// The club scouting body: the opposition report into `NEWS_TEXT_BUFFER`, set as the text, then a link (0x7d7) for
/// each best player the report names (`ids`, `n` of them), when his names still match.
pub(crate) unsafe fn club_scouting_report(r: &SearchUpdateNews, out: usize) {
    let buf = NEWS_TEXT_BUFFER;
    let mut ids = [0i32; 0x85];
    let mut n: i8 = 0;
    let f: unsafe extern "C" fn(usize, Club, Club, u32, *const u8, i32, *const u8, *mut i32, *mut i8) =
        core::mem::transmute(FN_PLAYER_SEARCH_WRITE_OPPOSITION_REPORT_TEXT);
    f(buf, club_at(r.own_club as isize), club_at(r.target_club as isize), r.band as u32, r.answers.as_ptr(), r.shown,
        r.players.as_ptr() as *const u8, ids.as_mut_ptr(), &mut n);
    exe::text_set_string(out, buf as *const u8);
    let mut name = [0u8; 0xc8];
    for k in 0..r.shown.clamp(0, SEARCH_NEWS_PLAYERS as i32) as usize {
        let e = r.players[k].as_ptr() as usize;
        let id = read_i32(e + 4);
        for &named in ids.iter().take(n.max(0) as usize) {
            if id < 0 || id > read_i32(G_STAFF_COUNT) {
                show_error_at(0xa701b0, 0x1540);
                continue;
            }
            if id != named {
                continue;
            }
            let p = staff_at(id as isize);
            exe::database_format_name_from_ids(read_u32(e + 8), read_u32(e + report_player_entry::SECOND_NAME_ID), read_u32(e + report_player_entry::COMMON_NAME_ID), name.as_mut_ptr(), 0xc8, 1, id as u32);
            if exe::database_staff_matches_names(p, read_u32(e + 8), read_u32(e + report_player_entry::SECOND_NAME_ID), read_u32(e + report_player_entry::COMMON_NAME_ID), 0usize) != 0 {
                exe::text_add_link(out, name.as_ptr(), 0x7d7, p);
            }
        }
    }
}

/// The place's text links to the search (0x7e4, the search's slot) when the scout the search names (+0x180, while
/// his names +0x174..+0x17c and date +0x184 still match) is the news item's scout.
pub(crate) unsafe fn link_search(r: &SearchUpdateNews, place: usize, out: usize) {
    let s = exe::scout_manager_get_search(read_usize(0xb74448), r.search as i32 as u32, 0usize);
    let id = read_i32(s + player_search_fields::SCOUT_ID);
    let mut scout = Staff(0);
    if id > -1 {
        let p = staff_at(id as isize);
        if exe::database_staff_matches_names(p, read_u32(s + player_search_fields::SCOUT_NAME_REF), read_u32(s + player_search_fields::SCOUT_NAME_REF + 4), read_u32(s + player_search_fields::SCOUT_NAME_REF + 8), s + player_search_fields::SCOUT_NAME_REF + 0x10) != 0 {
            scout = p;
        }
    }
    if scout == staff_at(r.scout_id() as isize) {
        exe::text_add_link(out, place as *const u8, 0x7e4, r.search as i32 as usize); // rxt_1: the place to the search
    }
}

/// One position pick (`FN_PLAYER_SEARCH_COLLECT_REPORT_*`) into `out`.
pub(crate) unsafe fn collect_report_pick(f: usize, count: u32, players: usize, club: Club, out: &mut [[u8; REPORT_PLAYER_SIZE]; REPORT_PICK_ENTRIES]) -> i8 {
    let f: unsafe extern "C" fn(u32, usize, Club, usize) -> u8 = core::mem::transmute(f);
    f(count, players, club, out.as_mut_ptr() as usize) as i8
}

/// The scouted club's formation sentence into `para`: "<manager> normally prefers <club> to play <style> <formation>"
/// with the manager (+0xcf, else the assistant +0xd3) by name; without one, "<club> are expected to play a 4-4-2
/// formation." The formation by the manager's staff sheet (`formation()` 1..9, else "4-4-2") and the style by his
/// `attacking()` and `directness()` (15 and up / 5 and below).
pub(crate) unsafe fn opposition_formation(r: &OppositionReport, para: usize) {
    let t = r.target;
    let mut manager = t.manager();
    if manager.is_null() {
        manager = Staff(t.assistant_manager());
    }
    let (mut formation, mut style) = ([0u8; 0xc8], [0u8; 0xc8]);
    let (fp, sp) = (formation.as_mut_ptr() as usize, style.as_mut_ptr() as usize);
    let mut styled = false;
    let np = if manager.is_null() { NonPlayer(0) } else { manager.non_player() };
    if np.is_null() {
        story_lang!(para, 0xa78130); // "a 4-4-2"
        OPPOSITION_REPORT_UNSET.store(!manager.is_null(), Relaxed);
    } else {
        let name = match np.formation() {
            1 => 0xa782c0, // "5-3-2 Sweeper"
            2 => 0xa782b8, // "5-3-2"
            4 => 0xa782a8, // "4-3-3"
            5 => 0xa782a0, // "4-2-4"
            6 => 0xa78298, // "3-5-2"
            7 => 0xa7828c, // "4-1-2-1-2"
            8 => 0xa78284, // "4-5-1"
            9 => 0xa1594c, // "3-4-3"
            _ => 0xa782b0, // "4-4-2"
        };
        story_lang!(fp, name);
        let (att, dir) = (np.attacking(), np.directness());
        let tpl = if att >= 15 {
            Some(if dir <= 5 { 0xa78220 } else { 0xa78258 }) // "an attractive attacking" / "an attacking"
        } else if att <= 5 {
            Some(if dir >= 15 { 0xa781ec } else if dir <= 5 { 0xa781b4 } else { 0xa78188 }) // "a cautious but direct" / "a patient and defensive" / "a defensive"
        } else if dir >= 15 {
            Some(0xa78160) // "a direct"
        } else if dir <= 5 {
            Some(0xa78138) // "a patient"
        } else {
            None
        };
        if let Some(tpl) = tpl {
            story_lang!(sp, tpl, 0xad9c64);
            styled = true;
        }
    }
    let g = OppositionReport::gender(t);
    let club_name = OppositionReport::short(t);
    if manager.is_null() {
        story_lang!(para, 0xa77fa4, g, g, club_name);
        return;
    }
    let mut who = [0u8; 0x78];
    exe::database_format_staff_name(manager, who.as_mut_ptr() as usize, 0x78, 1);
    if styled {
        story_lang!(para, 0xa78084, 0x64, g, g, who.as_ptr(), club_name, sp, fp);
    } else {
        story_lang!(para, 0xa77ff4, 0x64, g, g, who.as_ptr(), club_name, fp);
    }
}

/// The squad strength sentence into `para` by the band (0 pathetic .. 6 world class), the answers +0xb (organised,
/// industrious, hard working) and +0xc (below −3: a poor league position) and the reputations of the two clubs; a band
/// outside 0..6 writes nothing (false).
pub(crate) unsafe fn opposition_strength(r: &OppositionReport, band: i8, para: usize) -> bool {
    let a = &r.answers;
    let (t, own) = (r.target, r.own);
    let poor = (a[0xc] as i8) < -3;
    let tpl = match band {
        0 => if a[0xb] == 0 && t.reputation() > own.reputation() { 0xa77adc } else { 0xa77a98 },
        1 => if poor { 0xa77bbc } else if a[0xb] == 0 && t.reputation() > own.reputation() { 0xa77b70 } else { 0xa77b2c },
        2 => 0xa77a54,
        3 => if a[0xb] != 0 { 0xa77c8c } else { 0xa77c48 },
        4 => if a[0xb] != 0 && t.reputation() < own.reputation() { 0xa77d8c } else if poor { 0xa77d10 } else { 0xa77cd4 },
        5 => if a[0xb] != 0 && t.reputation() < own.reputation() { 0xa77e90 } else if poor { 0xa77e14 } else { 0xa77dd0 },
        6 => if poor { 0xa77f30 } else { 0xa77eec },
        _ => return false,
    };
    let g = OppositionReport::gender(t);
    story_lang!(para, tpl, g, g, OppositionReport::short(t));
    true
}

/// The weak point of a weak team (band below 2) into `para`, by the answers: crosses (+5, with +0xb unset and a better
/// reputation than the manager's club), +5, pace (+7), +0 with +2, then +1 (with +0 and +2 unset: no creativity;
/// otherwise a reliable defence). None: false.
pub(crate) unsafe fn opposition_weak_point(r: &OppositionReport, para: usize) -> bool {
    let a = &r.answers;
    let own = r.own;
    let (g, name) = (OppositionReport::gender(own), OppositionReport::short(own));
    if a[5] != 0 && a[0xb] == 0 && r.target.reputation() > own.reputation() {
        story_lang!(para, 0xa77a1c);
    } else if a[5] != 0 {
        story_lang!(para, 0xa77998, g, g, name);
    } else if a[7] != 0 {
        story_lang!(para, 0xa77924, g, g, name);
    } else if a[0] != 0 && a[2] != 0 {
        story_lang!(para, 0xa778ac, g, g, name);
    } else if a[1] != 0 {
        story_lang!(para, if a[2] == 0 && a[0] == 0 { 0xa77858 } else { 0xa77828 });
    } else {
        return false;
    }
    true
}

/// The key players of a team of band 2 and up into `para` (the first match wins): the injured best player; the link-up
/// between the first midfielder and striker; two strikers, two midfielders, two defenders; one striker by his flags and
/// ability; a winger, a creative or a combative midfielder; one defender; one midfielder. The players named go to
/// `ids` (`n` of them). Without any, the "no obvious weakness" sentences by the answers +1, +2, +0, +4 and +9 go to
/// `strength`.
pub(crate) unsafe fn opposition_key_players(r: &OppositionReport, para: usize, strength: usize, ids: *mut i32, n: *mut i8) -> KeyPlayers {
    let (mut a, mut b) = ([0u8; 0xc8], [0u8; 0xc8]);
    let (ap, bp) = (a.as_ptr() as usize, b.as_ptr() as usize);
    let (own, t) = (r.own, r.target);
    let (go, gt) = (OppositionReport::gender(own), OppositionReport::gender(t));
    let (own_name, target_name) = (OppositionReport::short(own), OppositionReport::short(t));
    let first = r.first_flags();
    let (d0, d1) = (&r.defenders[0], &r.defenders[1]);
    let (m0, m1) = (&r.midfielders[0], &r.midfielders[1]);
    let (s0, s1) = (&r.strikers[0], &r.strikers[1]);
    let named = |list: &[i32]| {
        write_i8(n as usize, list.len() as i8);
        for (k, &id) in list.iter().enumerate() {
            write_i32(ids as usize + 4 * k, id);
        }
        KeyPlayers::Named
    };
    if r.count as u8 != 0 && first & 0x40000 != 0 {
        covered!("rxt_3 injured key player");
        report_player_name(r.players, &mut a, 1);
        let tpl = if first & 0x200 != 0 { 0xa777c8 } else if first & 0x400 != 0 { 0xa77764 } else if first & 0x100 != 0 { 0xa77704 } else { 0xa776a8 };
        story_lang!(para, tpl, ap);
        return named(&[read_i32(r.players + 4)]);
    }
    if r.n_str != 0 && r.n_mid != 0 && report_player_flags(m0) & 1 != 0 {
        covered!("rxt_3 link-up play");
        let (mut c, mut d) = ([0u8; 0xc8], [0u8; 0xc8]);
        report_player_name(m0.as_ptr() as usize, &mut a, 1);
        report_player_name(s0.as_ptr() as usize, &mut b, 1);
        report_player_name(m0.as_ptr() as usize, &mut c, 5);
        report_player_name(s0.as_ptr() as usize, &mut d, 5);
        let (mf, sf) = (report_player_flags(m0), report_player_flags(s0));
        if mf & 0x1000 != 0 && sf & 0x4000 != 0 {
            story_lang!(para, 0xa775e0, 0x64, go, go, bp, ap, own_name);
        } else if sf & 4 != 0 {
            story_lang!(para, 0xa774a0, 0x64, go, go, bp, ap, own_name, c.as_ptr(), d.as_ptr());
        } else {
            story_lang!(para, 0xa77410, ap, bp);
        }
        return named(&[report_player_id(m0), report_player_id(s0)]);
    }
    if r.n_str > 1 && first & 0x100 != 0 {
        report_player_name(s0.as_ptr() as usize, &mut a, 1);
        report_player_name(s1.as_ptr() as usize, &mut b, 1);
        story_lang!(para, 0xa7737c, ap, bp); // "Their strike force of <A> and <B>"
        return named(&[report_player_id(s0), report_player_id(s1)]);
    }
    if r.n_mid > 1 && first & 0x400 != 0 {
        report_player_name(m0.as_ptr() as usize, &mut a, 1);
        report_player_name(m1.as_ptr() as usize, &mut b, 1);
        let (f0, f1) = (report_player_flags(m0), report_player_flags(m1));
        if f0 & 0x1000 != 0 && f1 & 1 != 0 {
            story_lang!(para, if f0 & 0x2000 != 0 { 0xa772e0 } else { 0xa77244 }, bp, ap);
        } else if f1 & 0x1000 != 0 && f0 & 1 != 0 {
            if f1 & 0x2000 != 0 {
                story_lang!(para, 0xa772e0, bp, ap);
            } else {
                story_lang!(para, 0xa77244, ap, bp);
            }
        } else {
            story_lang!(para, 0xa771c0, ap, bp);
        }
        return named(&[report_player_id(m0), report_player_id(m1)]);
    }
    if r.n_def > 1 && first & 0x200 != 0 {
        report_player_name(d0.as_ptr() as usize, &mut a, 1);
        report_player_name(d1.as_ptr() as usize, &mut b, 1);
        story_lang!(para, 0xa7712c, gt, gt, ap, bp, target_name);
        return named(&[report_player_id(d0), report_player_id(d1)]);
    }
    if r.n_str != 0 && first & 0x100 != 0 {
        covered!("rxt_3 one striker");
        report_player_name(s0.as_ptr() as usize, &mut a, 1);
        lone_striker(s0, para, ap, (go, own_name), (gt, target_name));
        return named(&[report_player_id(s0)]);
    }
    if r.n_mid != 0 {
        let f0 = report_player_flags(m0);
        if f0 & 0x1000 != 0 && first & 0x400 != 0 {
            report_player_name(m0.as_ptr() as usize, &mut a, 1);
            if r.n_mid == 1 {
                OPPOSITION_REPORT_UNSET.store(true, Relaxed); // the second midfielder's flags are not written
            }
            story_lang!(para, if report_player_flags(m1) & 1 != 0 { 0xa76178 } else { 0xa760f8 }, ap); // "(Tricky) winger <A>"
            return named(&[report_player_id(m0)]);
        }
        if first & 0x400 != 0 && f0 & 3 != 0 {
            report_player_name(m0.as_ptr() as usize, &mut a, 1);
            story_lang!(para, if f0 & 1 != 0 { 0xa7607c } else { 0xa75fe8 }, ap); // creative / combative midfielder
            return named(&[report_player_id(m0)]);
        }
    }
    if r.n_def != 0 {
        report_player_name(d0.as_ptr() as usize, &mut a, 1);
        let f = report_player_flags(d0);
        let tpl = if f & 0x80 != 0 { 0xa75f5c } else if f & 0x80000 != 0 { 0xa75edc } else { 0xa75e70 };
        story_lang!(para, tpl, gt, gt, ap, target_name);
        return named(&[report_player_id(d0)]);
    }
    if r.n_mid != 0 {
        report_player_name(m0.as_ptr() as usize, &mut a, 1);
        story_lang!(para, 0xa75dec, gt, gt, ap, target_name); // "Midfielder <A> is a key player"
        return named(&[report_player_id(m0)]);
    }
    covered!("rxt_3 no weakness");
    let q = &r.answers;
    if q[1] != 0 && q[2] != 0 && q[0] != 0 {
        story_lang!(strength, 0xa75d48, gt, gt, target_name);
    } else if q[1] != 0 && q[2] == 0 && q[0] == 0 {
        story_lang!(strength, 0xa75cd0, gt, gt, target_name);
    } else if q[2] != 0 && q[0] != 0 && q[1] == 0 {
        story_lang!(strength, 0xa75bfc, gt, gt, go, go, target_name, own_name);
    } else if q[1] != 0 {
        story_lang!(strength, 0xa75b88, gt, gt, target_name);
    } else if q[4] != 0 {
        story_lang!(strength, 0xa75aec, gt, gt, target_name);
    } else if q[9] != 0 {
        story_lang!(strength, 0xa75a74, gt, gt, target_name);
    } else {
        return KeyPlayers::Nothing;
    }
    KeyPlayers::NoWeakness
}

/// The verdict after a watched match, set as the text: "Scout <scout> ... <age> year old <position> <player> ...,
/// after watching him in <club>'s <score> (<stage>) win against / draw with / defeat against <opponent>." The
/// score is "<higher>-<lower>"; win, draw or defeat by the player's club's goals (+0x19) against the opponent's
/// (+0x1a). Links: the stage to the record's competition (0x7d0), the player's club (0x7d5), the score to the
/// fixture (0x7d3, `RecordMatch::link_score`) and the opponent (0x7d5).
pub(crate) unsafe fn watched_report(r: &PlayerReportNews, t: &mut ReportTexts, out: usize) {
    let rec = r.rec();
    let (goals, against) = rec.goals();
    let mut score = [0u8; 0xc8];
    story_crt!(score.as_mut_ptr(), 0x98c114, goals.max(against) as i32, goals.min(against) as i32); // "%d-%d"
    let k = if goals > against { 0 } else if goals == against { 1 } else { 2 }; // r7_03_1: win, draw, defeat
    let team = club_at(read_i32(rec.0 + club_match_record::CLUB_ID) as isize);
    let opponent = rec.opponent();
    let verdict = watched_verdict(r.ability, r.potential);
    let (pg, tg, og) = (t.position_gender, team.gender_name() as i32, opponent.gender_name() as i32);
    let (sc, ps, pl, sp) = (ReportTexts::p(&t.scout), ReportTexts::p(&t.position), ReportTexts::p(&t.player), score.as_ptr() as usize);
    let buf = t.text.as_mut_ptr() as usize;
    let mut stage = [0u8; 0xc8];
    let staged = r.stage(&mut stage);
    match staged {
        None => story_lang!(buf, verdict[0][k], pg, pg, tg, tg, og, og, sc, r.age as i32, ps, pl, team.name_addr(), sp, opponent.name_addr()),
        Some(sg) => story_lang!(buf, verdict[1][k], pg, pg, tg, tg, sg, og, og, sc, r.age as i32, ps, pl, team.name_addr(), sp, stage.as_ptr() as usize,
                                opponent.name_addr()),
    }
    exe::text_set_string(out, t.text.as_ptr());
    if staged.is_some() {
        exe::text_add_link(out, stage.as_ptr(), 0x7d0, rec.comp());
    }
    exe::text_add_link(out, team.name_addr() as *const u8, 0x7d5, team);
    rec.link_score(out, &score);
    exe::text_add_link(out, opponent.name_addr() as *const u8, 0x7d5, opponent);
}

/// The verdict without a match: "Scout <scout> ... <age> year old <position> <player> (of <club>) ...". When the
/// club is not -1 and a strength or weakness is set (low words), the traits paragraph
/// (`FN_PLAYER_SEARCH_WRITE_TRAITS_REPORT_TEXT`, with the club's reputation and the short names) follows after a
/// blank line. The whole goes through the game's text buffer into `out`, and the club (when set) is linked (0x7d5).
pub(crate) unsafe fn plain_report(r: &PlayerReportNews, t: &mut ReportTexts, out: usize) {
    let verdict = plain_verdict(r.ability, r.potential);
    let pg = t.position_gender;
    let (sc, ps, pl) = (ReportTexts::p(&t.scout), ReportTexts::p(&t.position), ReportTexts::p(&t.player));
    let buf = t.text.as_mut_ptr() as usize;
    let club = club_at(r.club as isize);
    if r.club > -1 {
        let cg = club.gender_name() as i32;
        story_lang!(buf, verdict[0], pg, pg, cg, cg, sc, r.age as i32, ps, pl, club.name_addr());
    } else {
        story_lang!(buf, verdict[1], pg, pg, sc, r.age as i32, ps, pl);
    }
    let mut traits = [0u8; 0x400];
    if r.club != -1 && (r.strengths as u16 != 0 || r.weaknesses as u16 != 0) {
        exe::player_search_write_traits_report_text(r.strengths, r.weaknesses, (club.reputation() as u16) as u32, r.age as u8 as u32, traits.as_mut_ptr() as usize, ReportTexts::p(&t.scout_short), ReportTexts::p(&t.player_short));
    }
    if traits[0] != 0 {
        story_crt!(NEWS_TEXT_BUFFER, 0x991948, buf, traits.as_ptr() as usize); // "%s\n\n%s"
    } else {
        story_crt!(NEWS_TEXT_BUFFER, 0x991944, buf); // "%s"
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    if r.club > -1 {
        exe::text_add_link(out, club.name_addr() as *const u8, 0x7d5, club);
    }
}

/// The work permit paragraph into the game's text buffer, appended to `out` when not empty. 1: "no problem getting a
/// work permit" when the slot says so; otherwise "some problems" for a player rated 4 or 5 (ability or potential),
/// "difficulty" for the others. 2: "<player> would not require a work permit because he holds a(n) <nation>
/// passport", by his second nation ("British" for England, Wales, Scotland and Northern Ireland; the adjective, form
/// 0x15, otherwise). Any other value: no paragraph (the buffer is emptied).
pub(crate) unsafe fn work_permit_paragraph(r: &PlayerReportNews, t: &ReportTexts, out: usize) {
    let buf = NEWS_TEXT_BUFFER;
    match r.permit {
        1 => {
            let tpl = if r.permit_easy != 0 {
                0xa711d0 // "no problem"
            } else if matches!(r.ability, 4 | 5) || matches!(r.potential, 4 | 5) {
                0xa71124 // "some problems"
            } else {
                0xa71180 // "difficulty"
            };
            story_lang!(buf, tpl);
        }
        2 => {
            covered!("r7_03_1 passport");
            let nation = staff_at(r.player.id() as isize).second_nation();
            let id = read_u32(nation.addr());
            let mut adjective = [0u8; 0xc8];
            if [KEY_NATION_ENGLAND, KEY_NATION_WALES, KEY_NATION_SCOTLAND, KEY_NATION_NORTHERN_IRELAND].iter().any(|&k| id == read_u32(k)) {
                story_lang!(adjective.as_mut_ptr(), 0xa712ac, EMPTY_STRING); // "British"
            } else {
                exe::nation_get_nationality_adjective(nation, adjective.as_mut_ptr() as usize, 0xc8, 0x15);
            }
            story_lang!(buf, 0xa71224, 0x64, 0x64, ReportTexts::p(&t.player_short), adjective.as_ptr() as usize);
        }
        _ => {
            write_u8(buf, 0);
            return;
        }
    }
    if read_u8(buf) != 0 {
        exe::text_append_string(out, buf);
    }
}

/// The headline into the game's text buffer, set as the text of `out`: "Scout report on <player>" (short name) for a
/// report the manager asked for; otherwise by the search: "Recommended player in <nationality> search" (the
/// adjective, form 1), "... <region> search" (gender 100), "... <competition> search", "Recommended youth player" or
/// "Recommended player". For a nation, region or competition, when the scout's names still match, the place's text
/// links to the search (0x7e4) if the search's scout is this scout (`link_report_search`).
pub(crate) unsafe fn report_headline(r: &PlayerReportNews, t: &ReportTexts, out: usize) {
    let buf = NEWS_TEXT_BUFFER;
    let mut place = [0u8; 0xc8];
    let pl = place.as_mut_ptr() as usize;
    if r.direct != 0 {
        story_lang!(buf, 0xa710f4, ReportTexts::p(&t.player_short)); // "Scout report on <player>"
    } else if r.nation > -1 {
        let n = Nation(read_usize(G_NATION_TABLE).wrapping_add((r.nation as usize).wrapping_mul(nation::SIZE)));
        exe::nation_get_nationality_adjective(n, pl, 0xc8, 1);
        let g = n.gender_name() as i8 as i32;
        story_lang!(buf, 0xa710c0, g, g, pl);
    } else if r.region > -1 {
        exe::get_region_name(r.region as u32, pl, 0xc8, 1);
        story_lang!(buf, 0xa7108c, 0x64, 0x64, pl);
    } else if r.comp > -1 {
        let c = read_usize(G_CLUB_COMP_TABLE).wrapping_add((r.comp as usize).wrapping_mul(0x6b));
        copy_c_string(pl, c + competition::NAME);
        let g = read_i8(c + competition::GENDER_NAME) as i32;
        story_lang!(buf, 0xa71058, g, g, pl);
    } else {
        story_lang!(buf, if r.youth != 0 { 0xa7103c } else { 0xa71028 }); // "Recommended (youth) player"
    }
    exe::text_set_string(out, buf as *const u8);
    if r.direct == 0 && (r.nation > -1 || r.region > -1 || r.comp > -1) && r.scout.matches() {
        link_report_search(r, pl, out);
    }
}

/// The memory a result list routine changes: the array header (pointer, capacity, count), the report mark, the assigned
/// club, the club record pointer, the `extra` regions and, last, the array up to its capacity.
pub(crate) unsafe fn player_search_result_regions(this: usize, extra: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut regions = vec![(this + player_search_fields::RESULTS, 0xc), (this + SCOUT_DAY_REPORT_MARK, 4),
                           (this + player_search_fields::ASSIGNED_CLUB, 4), (this + player_search_fields::SCOUTED_CLUB_RECORD, 4)];
    regions.extend_from_slice(extra);
    let (array, capacity) = (read_usize(this + player_search_fields::RESULTS), read_i32(this + SCOUT_DAY_RESULT_CAPACITY));
    if array != 0 && capacity > 0 {
        regions.push((array, capacity as usize * SCOUT_DAY_RESULT_SIZE));
    }
    regions
}

/// The owning manager's note rating on `person` (`Notes::find_note`, byte +0x113), 0xff without a note.
pub(crate) unsafe fn player_search_note_rating(this: usize, person: Staff) -> u8 {
    let note = exe::notes_find_note(read_usize(G_NOTES), staff_at(read_i32(this + SCOUT_DAY_OWNER) as isize), person) as usize;
    if note != 0 { read_u8(note + note::REASON) } else { 0xff }
}

/// The nation a person belongs to for the continent test: his contract club's nation, else his national side's (unless
/// his national job is 0xb), else his own.
pub(crate) unsafe fn player_search_person_nation(person: Staff, club: usize) -> usize {
    if club != 0 && !Club(club).nation().is_null() {
        return Club(club).nation().addr();
    }
    if !person.national_job().is_null() && person.job_for_nation() != 0xb {
        return person.national_job().nation().addr();
    }
    person.nation().addr()
}

/// Writes the next phrase of a list (up to two) with `langlib_sprintf`.
pub(crate) unsafe fn trait_phrase(list: &mut [[u8; 0x64]; 2], count: &mut i8, text: usize) {
    story_lang!(list[*count as usize].as_mut_ptr(), text);
    *count += 1;
}

/// What the scout makes of a player in a role: `match_man_score_player_for_role(player, sheet, 0, 0, role, 0, 0, scout,
/// −1, 0 × 6)`.
pub(crate) unsafe fn scout_role_score(player: Staff, scout: Staff, role: u32) -> i32 {
    let score: unsafe extern "C" fn(usize, usize, usize, u32, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32) -> i32 =
        core::mem::transmute(FN_MATCH_MAN_SCORE_PLAYER_FOR_ROLE);
    score(player.addr(), player.player().addr(), 0, 0, role, 0, 0, scout.addr() as u32, u32::MAX, 0, 0, 0, 0, 0, 0)
}

/// The two byte sums a scout weighs a player sheet by: speed (pace + acceleration) and physique (work rate + teamwork +
/// strength + stamina + jumping), both wrapping as bytes.
pub(crate) unsafe fn scout_speed_and_physique(sheet: PlayerSheet) -> (i8, i8) {
    let speed = sheet.player_pace().wrapping_add(sheet.acceleration());
    let physique = sheet.work_rate().wrapping_add(sheet.teamwork()).wrapping_add(sheet.strength()).wrapping_add(sheet.stamina())
        .wrapping_add(sheet.jumping());
    (speed, physique)
}

/// The corrections of a player's current worth: the athlete bonus, × 0.75 with speed below 15 (× 0.95 below 20), × 0.85
/// with physique below 25 (× 0.95 below 40) and × 0.85 over 34 years.
pub(crate) unsafe fn scout_current_discounts(mut worth: i32, age: i8, physique: i8, speed: i8) -> i32 {
    worth = scout_athlete_bonus(worth, physique, speed);
    if speed < 15 {
        worth = scout_scaled(worth, rdata::F64_0_75);
    } else if speed < 20 {
        worth = scout_scaled(worth, rdata::F64_0_95);
    }
    if physique < 25 {
        worth = scout_scaled(worth, rdata::F64_0_85);
    } else if physique < 40 {
        worth = scout_scaled(worth, rdata::F64_0_95);
    }
    if age > 34 {
        worth = scout_scaled(worth, rdata::F64_0_85); // rx06_2: the veteran's discount
    }
    worth
}

/// The corrections of a player's future worth: with `low_current`, × 0.85 when the current worth is below 5250 (× 0.9
/// below 7000 when over 19); × 0.75 with speed below 15 (× 0.95 below 24), × 0.75 with physique below 30 (× 0.9 below
/// 45) and the athlete bonus.
pub(crate) unsafe fn scout_potential_discounts(mut worth: i32, current: i32, age: i8, physique: i8, speed: i8, low_current: bool) -> i32 {
    if low_current {
        if current < 5250 {
            worth = scout_scaled(worth, rdata::F64_0_85);
        } else if current < 7000 && age > 19 {
            worth = scout_scaled(worth, rdata::F64_0_9);
        }
    }
    if speed < 15 {
        worth = scout_scaled(worth, rdata::F64_0_75);
    } else if speed < 24 {
        worth = scout_scaled(worth, rdata::F64_0_95);
    }
    if physique < 30 {
        worth = scout_scaled(worth, rdata::F64_0_75);
    } else if physique < 45 {
        worth = scout_scaled(worth, rdata::F64_0_9);
    }
    scout_athlete_bonus(worth, physique, speed)
}

/// The scout list's two worths of a player: now, random(500) − random(500) + the role score `ROLE_CURRENT_WORTH`,
/// corrected (`scout_current_discounts`); under 25, the future one with `ROLE_POTENTIAL_WORTH` (on a youth assignment
/// first (worth + 100 × potential ability) × 2 / 3 and the low current correction), corrected
/// (`scout_potential_discounts`); 0 from 25 on.
pub(crate) unsafe fn scout_target_worths(this: usize, player: Staff, scout: Staff) -> (i32, i32) {
    let (speed, physique) = scout_speed_and_physique(player.player());
    let age = player.age() as i8;
    let luck = exe::utils_random(500);
    let luck = luck.wrapping_sub(exe::utils_random(500));
    let current = scout_current_discounts(luck.wrapping_add(scout_role_score(player, scout, ROLE_CURRENT_WORTH)), age, physique, speed);
    if age >= 25 {
        return (current, 0);
    }
    let luck = exe::utils_random(500);
    let luck = luck.wrapping_sub(exe::utils_random(500));
    let mut worth = luck.wrapping_add(scout_role_score(player, scout, ROLE_POTENTIAL_WORTH));
    let youth = read_u32(this + player_search_fields::ASSIGNED_BASE) != 0;
    if youth {
        worth = worth.wrapping_add(player.player().potential_ability() as i32 * 100).wrapping_mul(2) / 3;
    }
    (current, scout_potential_discounts(worth, current, age, physique, speed, youth))
}

/// The grade (0..5) of a worth against the scout club's target: 5 above 1.2 × target and 2 × club reputation + 12750;
/// 4 above the target and 2 × reputation + `four_bar`; 3, 2, 1 above 0.8, 0.7, 0.6 × target; else 0.
pub(crate) unsafe fn scout_grade(worth: i32, target: f64, reputation: i32, four_bar: i32) -> u8 {
    let w = worth as f64;
    if w > target * read_f64(rdata::F64_1_2) && worth > reputation * 2 + 12750 {
        5
    } else if w > target && worth > reputation * 2 + four_bar {
        4
    } else if w > target * read_f64(rdata::F64_0_8) {
        3
    } else if w > target * read_f64(rdata::F64_0_7) {
        2
    } else if w > target * read_f64(rdata::F64_0_6) {
        1
    } else {
        0
    }
}

/// The player's interest in joining `club` as the scout weighs it (`Shortlist_Manager::staff_interest_in_joining_club`
/// with 1, 0, 1, 0).
pub(crate) unsafe fn scout_report_interest(player: Staff, club: Club) -> f64 {
    exe::shortlist_manager_staff_interest_in_joining_club(read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SHORTLIST_MANAGER), player, club, 1, 0, 1, 0)
}

/// The club of the watched match's side: the second club id of the result (+4) when `side` is set, else the first.
pub(crate) unsafe fn scout_report_side_club(result: usize, side: u8) -> Club {
    club_at(read_i32(result + if side != 0 { 4 } else { 0 }) as isize)
}

/// Whether the player is eligible through a second nationality: his nation is not of membership group 2, his second
/// nation is, and the scout club's nation is in region 14.
pub(crate) unsafe fn scout_report_second_nationality(player: Staff, scout: Staff) -> bool {
    let second = player.second_nation();
    player.nation().group_membership() != 2 && !second.is_null() && second.group_membership() == 2
        && scout.club_job().nation().actual_region() == 0xe
}

/// The full (style 1) or short (style 5) name of a report entry into a 0xc8-byte buffer.
pub(crate) unsafe fn report_player_name(e: usize, buf: &mut [u8; 0xc8], style: u32) {
    exe::database_format_name_from_ids(read_u32(e + 8), read_u32(e + report_player_entry::SECOND_NAME_ID), read_u32(e + report_player_entry::COMMON_NAME_ID), buf.as_mut_ptr(), 0xc8, style, read_u32(e + 4));
}

pub(crate) fn report_player_flags(e: &[u8]) -> u32 {
    u32::from_le_bytes([e[0x14], e[0x15], e[0x16], e[0x17]])
}

pub(crate) fn report_player_id(e: &[u8]) -> i32 {
    i32::from_le_bytes([e[4], e[5], e[6], e[7]])
}

/// One striker (`e`, his full name at `name`) by his flags and current ability (over 160, below 100, below 125, the
/// rest): ageing, new signing, young, then pace, power, crosses, form and skill; the manager's club (`own`) or the
/// scouted one (`target`) as the template names them.
pub(crate) unsafe fn lone_striker(e: &[u8], para: usize, name: usize, own: (i32, usize), target: (i32, usize)) {
    let f = report_player_flags(e);
    let ability = i16::from_le_bytes([e[0x18], e[0x19]]);
    let (go, own_name) = own;
    let (gt, target_name) = target;
    let with_own = |tpl: u32| story_lang!(para, tpl, go, go, name, own_name);
    let alone = |tpl: u32| story_lang!(para, tpl, name);
    let powerful = f & 0x20 != 0 && f & 2 != 0;
    if f & 0x10000 != 0 {
        alone(0xa770a4); // "Ageing striker"
    } else if f & 0x20000 != 0 {
        with_own(0xa7700c); // "New signing"
    } else if f & 0x8000 != 0 {
        alone(0xa76fb8); // "Young striker"
    } else if ability > 0xa0 {
        if f & 0x1000000 != 0 && f & 0x200000 != 0 {
            story_lang!(para, 0xa76ea4, go, go, gt, gt, name, target_name, own_name);
        } else if f & 0x100000 != 0 {
            with_own(0xa76dec);
        } else if f & 4 != 0 {
            with_own(0xa76d34);
        } else if powerful {
            with_own(0xa76c94);
        } else if f & 0x20 != 0 {
            with_own(0xa76bdc);
        } else {
            with_own(0xa76b48);
        }
    } else if ability < 0x64 {
        let reliable = f & 0x80000 != 0;
        if reliable && f & 0x1000000 != 0 && f & 0x200000 != 0 {
            alone(0xa76ae0); // "Normally reliable striker"
        } else if reliable && f & 0x800000 != 0 && f & 0x200000 != 0 {
            with_own(0xa76a2c); // "Consistent striker"
        } else if reliable && f & 0x800000 != 0 {
            with_own(0xa7699c); // "Reliable striker"
        } else if f & 0x400000 != 0 && f & 0x1000000 != 0 {
            with_own(0xa768ec);
        } else if f & 4 != 0 {
            with_own(0xa76854);
        } else if powerful {
            with_own(0xa767ac);
        } else if f & 0x20 != 0 {
            story_lang!(para, 0xa766d8, 0x64, gt, gt, name, target_name);
        } else {
            alone(0xa7666c);
        }
    } else if ability < 0x7d {
        if f & 0x80000 != 0 {
            alone(0xa765f8);
        } else if powerful {
            with_own(0xa76564);
        } else if f & 0x20 != 0 {
            with_own(0xa76494);
        } else {
            alone(0xa7641c);
        }
    } else if f & 1 != 0 {
        alone(0xa763ac);
    } else if powerful {
        with_own(0xa76300);
    } else if f & 0x20 != 0 {
        with_own(0xa76230);
    } else {
        alone(0xa761c0);
    }
}

/// The verdict of a report from a watched match by the scout's ability and potential ratings (0..5; any other value
/// counts as none of them).
pub(crate) fn watched_verdict(ability: i8, potential: i8) -> &'static WatchedVerdict {
    match (ability, potential) {
        (5, _) | (4, 5) => &WATCHED_EXCELLENT_SIGNING,
        (4, _) | (3, 5) => &WATCHED_GOOD_SIGNING,
        (3, 4) => &WATCHED_GOOD_PROSPECT,
        (3, _) => &WATCHED_DECENT_PLAYER,
        (_, 5) => &WATCHED_EXCELLENT_PROSPECT,
        (_, 4) => &WATCHED_GOOD_PROSPECT,
        (2, _) => &WATCHED_MAY_STRUGGLE,
        (_, 3) => &WATCHED_SOME_POTENTIAL,
        (1, _) => &WATCHED_UNLIKELY_TO_IMPROVE,
        (0, 2) => &WATCHED_LITTLE_TO_OFFER,
        _ => &WATCHED_NOT_RECOMMENDED,
    }
}

/// The verdict of a report without a match by the same ratings.
pub(crate) fn plain_verdict(ability: i8, potential: i8) -> &'static PlainVerdict {
    match (ability, potential) {
        (5, _) => &PLAIN_EXCELLENT_SIGNING,
        (_, 5) => &PLAIN_EXCELLENT_PROSPECT,
        (4, _) => &PLAIN_GOOD_SIGNING,
        (_, 4) => &PLAIN_GOOD_PROSPECT,
        (3, _) => &PLAIN_POSSIBLE_GOOD_SIGNING,
        (_, 3) => &PLAIN_SOME_POTENTIAL,
        (2, _) => &PLAIN_USEFUL_ADDITION,
        (_, 2) => &PLAIN_USEFUL_IN_THE_FUTURE,
        (1, _) => &PLAIN_UNLIKELY_TO_IMPROVE,
        _ => &PLAIN_NOT_GOOD_ENOUGH,
    }
}

/// The place's text links to the search (0x7e4, the search's slot) when the scout the search names (+0x180, while
/// his names +0x174..+0x17c and date +0x184 still match) is the report's scout.
pub(crate) unsafe fn link_report_search(r: &PlayerReportNews, place: usize, out: usize) {
    let s = exe::scout_manager_get_search(read_usize(G_SCOUT_MANAGER), r.search as u32, 0usize);
    let id = read_i32(s + player_search_fields::SCOUT_ID);
    let mut scout = Staff(0);
    if id > -1 {
        let p = staff_at(id as isize);
        if exe::database_staff_matches_names(p, read_u32(s + player_search_fields::SCOUT_NAME_REF), read_u32(s + player_search_fields::SCOUT_NAME_REF + 4), read_u32(s + player_search_fields::SCOUT_NAME_REF + 8), s + player_search_fields::SCOUT_NAME_REF + 0x10) != 0 {
            scout = p;
        }
    }
    if scout == staff_at(r.scout.id() as isize) {
        exe::text_add_link(out, place as *const u8, 0x7e4, r.search as i32 as usize);
    }
}

/// `value` × `factor` (an f64 of the exe) through `_ftol`.
pub(crate) unsafe fn scout_scaled(value: i32, factor: usize) -> i32 {
    ftol(value as f64 * read_f64(factor))
}

/// The bonus of the athletes: with physique above 75 and speed above 30, × 1.2; above 65 and 24, × 1.1; above 50 and
/// 24, × 1.05.
pub(crate) unsafe fn scout_athlete_bonus(worth: i32, physique: i8, speed: i8) -> i32 {
    if physique > 75 && speed > 30 {
        scout_scaled(worth, rdata::F64_1_2)
    } else if physique > 65 && speed > 24 {
        scout_scaled(worth, rdata::F64_1_1)
    } else if physique > 50 && speed > 24 {
        scout_scaled(worth, rdata::F64_1_05)
    } else {
        worth
    }
}

/// The size of the header of a saved search file: the search from +5 (magic, version, list type, names...).
pub(crate) const PLAYER_SEARCH_FILE_HEADER_SIZE: usize = 0x16b;

/// The magic number at the start of a saved search file (+5 of the search).
pub(crate) const PLAYER_SEARCH_FILE_MAGIC: u32 = 0x24a9e;

/// The offset of the owner's password inside the file header (+0x139 of the search).
pub(crate) const PLAYER_SEARCH_FILE_PASSWORD: usize = 0x134;

/// `PLAYER_SEARCH::build_scout_targets` (0x7b0050, thiscall): fills a scout list with the players of its assignment.
pub(crate) const FN_PLAYER_SEARCH_BUILD_SCOUT_TARGETS: usize = 0x7b0050;

/// What a scout list is set to watch (`start_scout_assignment`, in the order it checks the arguments).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum ScoutAssignment {
    Nation(i32),
    /// The region argument as passed (a dword; its low byte is the region).
    Region(u32),
    Competition(i32),
    Youth(u32),
    NextOpposition(u32),
}

/// `SearchFilters::player_matches_filter` (0x807450, search_filters.cpp, thiscall, ret 4): whether a search result
/// passes every active filter.
pub(crate) const FN_SEARCH_FILTERS_PLAYER_MATCHES_FILTER: usize = 0x807450;

/// The two flag masks of a SearchFilters record at its defaults (`SearchFilters::set_defaults`): no filter is active.
pub(crate) const SEARCH_FILTERS_DEFAULT_MASKS: (u32, u32) = (0x14140081, 0x44aaa884);

/// The SearchFilters record of the search (0x99 bytes): +0 and +4 the flag masks.
pub(crate) const PLAYER_SEARCH_FILTERS: usize = 0x1fa;

/// Flag mask bit of the SearchFilters (+4): leave the own club's players out.
pub(crate) const FILTER_EXCLUDE_OWN_CLUB: u32 = 0x4000000;

/// Flag mask bits of the SearchFilters (+4): leave out the reserve players / the first team players.
pub(crate) const FILTER_EXCLUDE_RESERVES: u32 = 0x10000000;

pub(crate) const FILTER_EXCLUDE_FIRST_TEAM: u32 = 0x20000000;

/// The search screen's orders that need a byte filled first: by status code (+0x2b) and by note rating (+0x2c).
pub(crate) const SEARCH_ORDER_BY_STATUS_CODE: usize = 0x819870;

pub(crate) const SEARCH_ORDER_BY_NOTE_RATING: usize = 0x8189f0;

/// The size of a search file's header (the search from +5: magic, version, list type, names, password, seed...).
pub(crate) const SEARCH_FILE_HEADER_SIZE: usize = 0x16b;

/// The marker a Mac search file ends with (`utils_read_file_format_marker`); a Windows one ends with 0xf2fffff2.
pub(crate) const SEARCH_FILE_MAC_MARKER: u32 = 0xf1fffff1;

pub(crate) const SEARCH_FILE_WINDOWS_MARKER: u32 = 0xf2fffff2;

/// The longest nation name a search file stores (the nation's short name, `nation::SHORT_NAME`).
pub(crate) const SEARCH_FILE_NATION_NAME_MAX: u32 = 0x1a;

/// `utils_append_u32_to_file` (0x90c1a0, cdecl): seeks to the end of a file and writes four bytes there.
pub(crate) const FN_UTILS_APPEND_U32_TO_FILE: usize = 0x90c1a0;

/// "wb" (the mode of the files the game writes).
pub(crate) const WRITE_BINARY_MODE: usize = 0x9a7f28;

/// The SearchFilters record of the search and its two nation filters (nationality +0x18, based in +0x1e).
pub(crate) const SEARCH_FILE_FILTERS: usize = 0x1fa;

pub(crate) const SEARCH_FILTER_NATIONALITY: usize = 0x18;

pub(crate) const SEARCH_FILTER_BASED_IN: usize = 0x1e;

/// The trait bits of the strengths and weaknesses words (`player_search_assess_player_traits`); the set pieces and
/// consistency only as strengths, consistency as a weakness has its own bit.
pub(crate) const TRAIT_LEADERSHIP: u16 = 0x1;

pub(crate) const TRAIT_LOYALTY: u16 = 0x2;

pub(crate) const TRAIT_PRESSURE: u16 = 0x4;

pub(crate) const TRAIT_DETERMINATION: u16 = 0x8;

pub(crate) const TRAIT_WORK_RATE: u16 = 0x10;

pub(crate) const TRAIT_PROFESSIONALISM: u16 = 0x20;

pub(crate) const TRAIT_TEMPERAMENT: u16 = 0x40;

pub(crate) const TRAIT_BRAVERY: u16 = 0x80;

pub(crate) const TRAIT_CORNERS: u16 = 0x100;

pub(crate) const TRAIT_PENALTIES: u16 = 0x200;

pub(crate) const TRAIT_FREE_KICKS: u16 = 0x400;

pub(crate) const TRAIT_INCONSISTENT: u16 = 0x800;

pub(crate) const TRAIT_CONSISTENCY: u16 = 0x1000;

/// The goalkeeper rating of a player sheet that marks a goalkeeper (no set-piece strengths for him).
pub(crate) const GOALKEEPER_RATING: i8 = 0x14;

/// The phrases a traits report is made of (each up to 100 bytes, as the original's buffers).
pub(crate) struct TraitPhrases {
    pub(crate) specialities: [[u8; 0x64]; 2],
    pub(crate) positives: [[u8; 0x64]; 2],
    pub(crate) negatives: [[u8; 0x64]; 2],
    pub(crate) speciality_count: i8,
    pub(crate) positive_count: i8,
    pub(crate) negative_count: i8,
}

/// The size of a scout report player entry (`scout_day_best_players`): +0 rating, +4 staff id, +8..+0x13 name ref,
/// +0x14 flags (`scout_day_player_flags`), +0x18 current ability.
pub(crate) const REPORT_ENTRY_SIZE: usize = 0x1a;

/// The flags of a report entry (+0x14): left out of the report, and the positions the picks look for.
pub(crate) const REPORT_ENTRY_FLAGS: usize = 0x14;

pub(crate) const REPORT_ENTRY_EXCLUDED: u32 = 0x40000;

pub(crate) const REPORT_ENTRY_STRIKER: u32 = 0x100;

pub(crate) const REPORT_ENTRY_DEFENDER: u32 = 0x200;

pub(crate) const REPORT_ENTRY_MIDFIELDER: u32 = 0x400;

/// The ten marks the scout list starts with on a new assignment (+0x1c6, ten dwords set to `i32::MAX`) [inference: the
/// best-so-far marks of the scout's days].
pub(crate) const SCOUT_TARGET_MARKS: usize = 0x1c6;

/// The scout list's orders by rating, passed to qsort by address: current (+0x21) then potential (+0x25), highest first.
pub(crate) const ORDER_BY_CURRENT_RATING: usize = 0x7bce80;

pub(crate) const ORDER_BY_POTENTIAL_RATING: usize = 0x7bceb0;

/// The role codes `match_man_score_player_for_role` rates a player with: his current and his potential worth.
pub(crate) const ROLE_CURRENT_WORTH: u32 = 0x1e82;

pub(crate) const ROLE_POTENTIAL_WORTH: u32 = 0x1f00;

pub(crate) const RESULT_UNSET_BYTE: usize = 0x2b;

/// The role code `match_man_score_player_for_role` rates a reported player's current worth with (the list uses 0x1e82).
pub(crate) const ROLE_REPORTED_CURRENT_WORTH: u32 = 0x1e80;

/// The scout report record's slot byte (the search's slot, +4) [inference].
pub(crate) const SCOUT_REPORT_SLOT: usize = 0x4f;

/// The order by person (+0xc) the result array is kept in, passed to bsearch by address.
pub(crate) const ORDER_BY_PERSON: usize = 0x7bce50;

/// The size of the match data `fill_match_record_from_fixture` writes (the report record's +0..+0x1f).
pub(crate) const MATCH_DATA_SIZE: usize = 0x20;

/// What a scout search news item carries after the search's slot: the scout's name reference (ids +0..+8, staff
/// index +0xc, date +0x10), then the nation, the region, the competition and the youth flag.
pub(crate) struct ScoutSearchNews {
    pub(crate) slot: u8,
    pub(crate) scout: [u8; 0x18],
    pub(crate) subject: Option<ScoutSearchSubject>,
}

impl ScoutSearchNews {
    /// The scout the news names, when his staff index is valid and still matches the stored names and date.
    pub(crate) unsafe fn scout(&self) -> Option<Staff> {
        let r = self.scout.as_ptr() as usize;
        let idx = read_i32(r + record_holder::STAFF_ID);
        if idx <= -1 {
            return None;
        }
        let person = staff_at(idx as isize);
        let same = exe::database_staff_matches_names(person, read_u32(r), read_u32(r + 4), read_u32(r + 8), r + record_holder::DATE) != 0;
        same.then_some(person)
    }

    /// The scout's name in style 1 (`database_format_name_from_ids`).
    pub(crate) unsafe fn scout_name(&self, out: &mut [u8; 0xc8]) {
        let r = self.scout.as_ptr() as usize;
        exe::database_format_name_from_ids(read_u32(r), read_u32(r + 4), read_u32(r + 8), out.as_mut_ptr(), 0xc8, 1, read_u32(r + record_holder::STAFF_ID));
    }

    /// The link of the search (kind 0x7e4, the slot) on `text`, when the search in that slot (`SCOUT_MANAGER::get_search`
    /// of the current manager) is still this scout's.
    pub(crate) unsafe fn link_search(&self, out: usize, scout: Staff, text: &[u8]) {
        let search = exe::scout_manager_get_search(read_usize(G_SCOUT_MANAGER), self.slot as u32, 0usize);
        if get_scout(search) == scout.addr() {
            exe::text_add_link(out, text.as_ptr(), 0x7e4, self.slot as i8 as i32 as usize);
        }
    }
}

/// `player_search_write_opposition_report_text` (0x7be670): the opposition report the club scouting body hands over.
pub(crate) const FN_PLAYER_SEARCH_WRITE_OPPOSITION_REPORT_TEXT: usize = 0x7be670;

/// The slots of a scout search news item (0x138a), in the order `scout_day_final_report` (and the progress news)
/// writes them and `write_search_update_news_text` reads them.
pub(crate) struct SearchUpdateNews {
    /// slot 0: the search's slot of the scout manager (`exe::scout_manager_get_search`).
    pub(crate) search: i8,
    /// the scout's name ref (three name ids, his id) and the birth date behind it.
    pub(crate) scout: [u8; 0x18],
    /// players found so far.
    pub(crate) found: i32,
    /// the search is over.
    pub(crate) completed: u32,
    /// the assignment: nation id, region, competition id, youth search, club scouting (the opposition flag).
    pub(crate) nation: i32,
    pub(crate) region: i8,
    pub(crate) comp: i32,
    pub(crate) youth: u32,
    pub(crate) club_scouting: u32,
    /// the scouted club's id and how many best players follow.
    pub(crate) target_club: i32,
    pub(crate) shown: i32,
    /// club scouting only: the best players (7 slots each: +0 the rating, +4 the player's id, +8..+0x13 his name
    /// ids, +0x14 the flags, +0x18 the current ability as a word).
    pub(crate) players: [[u8; 0x1a]; SEARCH_NEWS_PLAYERS],
    /// club scouting only: the eleven answers about the scouted club at +0, +1, +2, +3, +4, +5, +6, +7, +9, +0xa,
    /// +0xb and its club state at +0xc (+8 is never written; the report does not read it).
    pub(crate) answers: [u8; 0xd],
    /// club scouting only: the manager's club id and the squad strength band between the clubs.
    pub(crate) own_club: i32,
    pub(crate) band: u8,
}

impl SearchUpdateNews {
    pub(crate) unsafe fn read(news: usize) -> Self {
        let mut idx: u8 = 1;
        let next = |idx: &mut u8| {
            let k = *idx;
            *idx = idx.wrapping_add(1);
            exe::newsitem_get_slot(news, k as u32)
        };
        let search = exe::newsitem_get_slot(news, 0) as i8;
        let mut scout = [0u8; 0x18];
        scout[0x10..].copy_from_slice(&BAN_DEFAULT_DATE);
        exe::read_staff_name_ref_from_news(news, &mut idx, scout.as_mut_ptr());
        let found = next(&mut idx) as i32;
        let completed = next(&mut idx);
        let nation = next(&mut idx) as i32;
        let region = next(&mut idx) as i8;
        let comp = next(&mut idx) as i32;
        let youth = next(&mut idx);
        let club_scouting = next(&mut idx);
        let target_club = next(&mut idx) as i32;
        let shown = next(&mut idx) as i32;
        let mut r = SearchUpdateNews { search, scout, found, completed, nation, region, comp, youth, club_scouting, target_club, shown,
            players: [[0; 0x1a]; SEARCH_NEWS_PLAYERS], answers: [0; 0xd], own_club: 0, band: 0 };
        if club_scouting == 0 {
            return r;
        }
        // ponytail: the original reads `shown` entries into a 13-entry frame array; the sender writes at most 2
        for k in 0..shown.clamp(0, SEARCH_NEWS_PLAYERS as i32) as usize {
            let e = r.players[k].as_mut_ptr() as usize;
            for off in [0usize, 4, 8, 0xc, 0x10, 0x14] {
                write_u32(e + off, next(&mut idx));
            }
            write_u16(e + report_player_entry::CURRENT_ABILITY, next(&mut idx) as u16);
        }
        for off in [1usize, 0, 2, 0xa, 5, 6, 7, 9, 3, 4, 0xb] { // rxt_1: where each answer goes
            r.answers[off] = next(&mut idx) as u8;
        }
        r.own_club = next(&mut idx) as i32;
        next(&mut idx); // the scouted club's reputation: not used
        r.band = next(&mut idx) as u8;
        r.answers[0xc] = next(&mut idx) as u8;
        r
    }

    pub(crate) fn scout_id(&self) -> i32 {
        i32::from_le_bytes([self.scout[0xc], self.scout[0xd], self.scout[0xe], self.scout[0xf]])
    }

    /// The scout's name in full (style 1) into a 0xc8-byte buffer.
    pub(crate) unsafe fn scout_name(&self, buf: &mut [u8; 0xc8]) {
        let p = self.scout.as_ptr() as usize;
        exe::database_format_name_from_ids(read_u32(p), read_u32(p + 4), read_u32(p + 8), buf.as_mut_ptr(), 0xc8, 1, read_u32(p + record_holder::STAFF_ID));
    }

    /// The scout's id is set and his names still match.
    pub(crate) unsafe fn scout_matches(&self) -> bool {
        let p = self.scout.as_ptr() as usize;
        self.scout_id() > -1 && exe::database_staff_matches_names(staff_at(self.scout_id() as isize), read_u32(p), read_u32(p + 4), read_u32(p + 8), p + record_holder::DATE) != 0
    }
}

/// The wording of a search sentence by the assignment: [completed: none, one, several; in progress: none, one,
/// several].
pub(crate) const NATION_SEARCH_TEXTS: [u32; 6] = [0xa70fb4, 0xa70f4c, 0xa70ed8, 0xa70e74, 0xa70e10, 0xa70da4];

pub(crate) const REGION_SEARCH_TEXTS: [u32; 6] = [0xa70d30, 0xa70cc8, 0xa70c54, 0xa70bf0, 0xa70b8c, 0xa70b20];

pub(crate) const COMP_SEARCH_TEXTS: [u32; 6] = [0xa70aac, 0xa70a44, 0xa709d0, 0xa7096c, 0xa70908, 0xa7089c];

pub(crate) const YOUTH_SEARCH_TEXTS: [u32; 6] = [0xa70828, 0xa707bc, 0xa70754, 0xa706f8, 0xa7069c, 0xa7063c];

/// The position picks of the report (sx17_8): cdecl(count (byte), entries, club (only checked for null), out) -> how many.
pub(crate) const FN_PLAYER_SEARCH_COLLECT_REPORT_MIDFIELDERS: usize = 0x7bfbd0;

pub(crate) const FN_PLAYER_SEARCH_COLLECT_REPORT_STRIKERS: usize = 0x7bfc50;

pub(crate) const FN_PLAYER_SEARCH_COLLECT_REPORT_DEFENDERS: usize = 0x7bfcd0;

/// The copy met a value the original reads from its uninitialised frame (the formation of a manager without a staff
/// sheet, the second midfielder's flags with one midfielder, the weak-point paragraph without the strength one): the
/// comparer then leaves the text alone (DEFEITOS_DO_ORIGINAL).
pub(crate) static OPPOSITION_REPORT_UNSET: AtomicBool = AtomicBool::new(false);

/// The report's words: the scouted club (`target`) and the manager's own club (`own`), each with its short name and
/// gender, and the eleven answers about the scouted club (`answers`: +0..+0xb, the club state at +0xc).
pub(crate) struct OppositionReport {
    pub(crate) own: Club,
    pub(crate) target: Club,
    pub(crate) answers: [u8; 0xd],
    /// the scouted club's best players and the position picks (`exe::player_search_collect_report_*`).
    pub(crate) players: usize,
    pub(crate) count: u32,
    pub(crate) defenders: [[u8; REPORT_PLAYER_SIZE]; REPORT_PICK_ENTRIES],
    pub(crate) midfielders: [[u8; REPORT_PLAYER_SIZE]; REPORT_PICK_ENTRIES],
    pub(crate) strikers: [[u8; REPORT_PLAYER_SIZE]; REPORT_PICK_ENTRIES],
    pub(crate) n_def: i8,
    pub(crate) n_mid: i8,
    pub(crate) n_str: i8,
}

impl OppositionReport {
    pub(crate) unsafe fn gender(c: Club) -> i32 {
        read_i8(c.addr() + club::SHORT_GENDER_NAME) as i32
    }
    pub(crate) unsafe fn short(c: Club) -> usize {
        c.addr() + club::SHORT_NAME
    }
    /// The first best player's flags (several sentences test his position, not the pick's).
    pub(crate) unsafe fn first_flags(&self) -> u32 {
        read_u32(self.players + report_player_entry::PLAYER_FLAGS)
    }
}

/// What the key player paragraph came to.
pub(crate) enum KeyPlayers {
    /// a sentence in the weak-point paragraph, naming one or two players.
    Named,
    /// no key player: the "no obvious weakness" sentences overwrite the strength paragraph and the report has two
    /// paragraphs.
    NoWeakness,
    Nothing,
}

pub(crate) const WATCHED_EXCELLENT_SIGNING: WatchedVerdict = [[0xa72100, 0xa72038, 0xa71f6c], [0xa71e94, 0xa71dbc, 0xa71ce0]];

pub(crate) const WATCHED_GOOD_SIGNING: WatchedVerdict = [[0xa74f28, 0xa72510, 0xa72448], [0xa72374, 0xa722a4, 0xa721cc]];

pub(crate) const WATCHED_GOOD_PROSPECT: WatchedVerdict = [[0xa74e58, 0xa74854, 0xa74780], [0xa746a0, 0xa745c4, 0xa744e4]];

pub(crate) const WATCHED_DECENT_PLAYER: WatchedVerdict = [[0xa74424, 0xa74364, 0xa742a0], [0xa741d0, 0xa74104, 0xa74030]];

pub(crate) const WATCHED_EXCELLENT_PROSPECT: WatchedVerdict = [[0xa74d84, 0xa74cb0, 0xa74bd8], [0xa74aec, 0xa74a08, 0xa74920]];

pub(crate) const WATCHED_MAY_STRUGGLE: WatchedVerdict = [[0xa73f4c, 0xa73e68, 0xa73d80], [0xa73c8c, 0xa73b9c, 0xa73aa4]];

pub(crate) const WATCHED_SOME_POTENTIAL: WatchedVerdict = [[0xa739e0, 0xa73920, 0xa73858], [0xa73784, 0xa736b4, 0xa735e0]];

pub(crate) const WATCHED_UNLIKELY_TO_IMPROVE: WatchedVerdict = [[0xa72f80, 0xa72eb0, 0xa72ddc], [0xa72cfc, 0xa72c20, 0xa72b3c]];

pub(crate) const WATCHED_LITTLE_TO_OFFER: WatchedVerdict = [[0xa734fc, 0xa73418, 0xa73330], [0xa7323c, 0xa73148, 0xa73050]];

pub(crate) const WATCHED_NOT_RECOMMENDED: WatchedVerdict = [[0xa72a5c, 0xa72980, 0xa728a0], [0xa727b0, 0xa726c4, 0xa725d4]];

pub(crate) const PLAIN_EXCELLENT_SIGNING: PlainVerdict = [0xa71c60, 0xa71bf0];

pub(crate) const PLAIN_EXCELLENT_PROSPECT: PlainVerdict = [0xa71b60, 0xa71ae0];

pub(crate) const PLAIN_GOOD_SIGNING: PlainVerdict = [0xa71a64, 0xa719fc];

pub(crate) const PLAIN_GOOD_PROSPECT: PlainVerdict = [0xa71970, 0xa718f8];

pub(crate) const PLAIN_POSSIBLE_GOOD_SIGNING: PlainVerdict = [0xa71874, 0xa71804];

pub(crate) const PLAIN_SOME_POTENTIAL: PlainVerdict = [0xa7177c, 0xa71708];

pub(crate) const PLAIN_USEFUL_ADDITION: PlainVerdict = [0xa7167c, 0xa71600];

pub(crate) const PLAIN_USEFUL_IN_THE_FUTURE: PlainVerdict = [0xa71564, 0xa714dc];

pub(crate) const PLAIN_UNLIKELY_TO_IMPROVE: PlainVerdict = [0xa71454, 0xa713e0];

pub(crate) const PLAIN_NOT_GOOD_ENOUGH: PlainVerdict = [0xa71354, 0xa712d8];

/// The slots of a scout report news item (0x138b), in the order `write_player_report_news_text` reads them.
pub(crate) struct PlayerReportNews {
    /// slot 0: the search's slot of the scout manager.
    pub(crate) search: i8,
    pub(crate) scout: ReportNameRef,
    pub(crate) age: i8,
    /// the position mask (`exe::write_position_name`).
    pub(crate) position: u32,
    pub(crate) player: ReportNameRef,
    /// the player's club id (-1: none).
    pub(crate) club: i32,
    /// the scout's ratings, 0..5: ability now and potential.
    pub(crate) ability: i8,
    pub(crate) potential: i8,
    /// the search the player came from: nation id, region, competition id, youth search.
    pub(crate) nation: i32,
    pub(crate) region: i8,
    pub(crate) comp: i32,
    pub(crate) youth: u32,
    /// the scout watched him in a match (`record` follows).
    pub(crate) watched: u32,
    /// that match was a reserve match.
    pub(crate) reserve: u32,
    /// a report the manager asked for on this player ("Scout report on ...").
    pub(crate) direct: u32,
    /// the work permit paragraph: 1 the outlook, 2 the passport that frees him from it, otherwise none.
    pub(crate) permit: i8,
    pub(crate) permit_easy: u32,
    /// the strengths and weaknesses the scout noticed (`FN_PLAYER_SEARCH_WRITE_TRAITS_REPORT_TEXT`).
    pub(crate) strengths: u32,
    pub(crate) weaknesses: u32,
    /// the match record (`exe::read_match_record_from_news`, 0x1f bytes; `RecordMatch`).
    pub(crate) record: [u8; 0x20],
    /// the slot after it is 0x420e9: the position is described by his strengths (`qualities`).
    pub(crate) describe: bool,
    pub(crate) qualities: u32,
}

impl PlayerReportNews {
    pub(crate) unsafe fn read(news: usize) -> Self {
        let mut idx: u8 = 1;
        let next = |idx: &mut u8| {
            let k = *idx;
            *idx = idx.wrapping_add(1);
            exe::newsitem_get_slot(news, k as u32)
        };
        let search = exe::newsitem_get_slot(news, 0) as i8;
        let scout = ReportNameRef::read(news, &mut idx);
        let age = next(&mut idx) as i8;
        let position = next(&mut idx);
        let player = ReportNameRef::read(news, &mut idx);
        let club = next(&mut idx) as i32;
        let ability = next(&mut idx) as i8;
        let potential = next(&mut idx) as i8;
        let nation = next(&mut idx) as i32;
        let region = next(&mut idx) as i8;
        let comp = next(&mut idx) as i32;
        let youth = next(&mut idx);
        let watched = next(&mut idx);
        let reserve = next(&mut idx);
        let direct = next(&mut idx);
        let permit = next(&mut idx) as i8;
        let permit_easy = next(&mut idx);
        let strengths = next(&mut idx);
        let weaknesses = next(&mut idx);
        let mut record = [0u8; 0x20];
        exe::date_date_54a110(record.as_mut_ptr() as usize);
        if watched != 0 {
            exe::read_match_record_from_news(news, &mut idx, record.as_mut_ptr());
        }
        let describe = next(&mut idx) == 0x420e9;
        let qualities = next(&mut idx);
        PlayerReportNews { search, scout, age, position, player, club, ability, potential, nation, region, comp, youth, watched, reserve,
            direct, permit, permit_easy, strengths, weaknesses, record, describe, qualities }
    }

    pub(crate) fn rec(&self) -> RecordMatch {
        RecordMatch(self.record.as_ptr() as usize)
    }

    /// The match's stage into `stage` and its gender: "reserve" (gender 100) for a reserve match; otherwise, when the
    /// record names a round or a stage (+0xc, +0xe), the label (form 1, no competition) with "Friendly" lowered;
    /// otherwise none.
    pub(crate) unsafe fn stage(&self, stage: &mut [u8; 0xc8]) -> Option<i32> {
        let s = stage.as_mut_ptr() as usize;
        let rec = self.rec().0;
        if self.reserve != 0 {
            story_lang!(s, 0xa74bd0); // "reserve"
            return Some(0x64);
        }
        if read_u16(rec + club_match_record::ROUND_PREFIX) == 0 && read_u16(rec + club_match_record::ROUND_NAME) == 0 {
            return None;
        }
        let (round, part) = (read_u32(rec + club_match_record::ROUND_PREFIX), read_u32(rec + club_match_record::ROUND_NAME));
        exe::comp_util_format_comp_stage_round_label(0usize, round, part, 1, stage.as_mut_ptr(), 0xc8);
        if praise_same_text(s, INTL_FRIENDLY) {
            write_u8(s, b'f'); // "Friendly"
        }
        Some(exe::comp_util_get_label_gender(0, round, part, 1) as i8 as i32)
    }
}

/// The names and texts both report bodies share.
pub(crate) struct ReportTexts {
    /// the scout's and the player's names, full (form 1) and short (form 5).
    pub(crate) scout: [u8; 0xc8],
    pub(crate) scout_short: [u8; 0xc8],
    pub(crate) player: [u8; 0xc8],
    pub(crate) player_short: [u8; 0xc8],
    /// the position (`exe::write_position_name`, or `exe::write_player_description`) and its gender.
    pub(crate) position: [u8; 0xc8],
    pub(crate) position_gender: i32,
    /// the verdict sentence.
    pub(crate) text: [u8; 0x7d0],
}

impl ReportTexts {
    pub(crate) fn p(b: &[u8]) -> usize {
        b.as_ptr() as usize
    }
}

/// The kind of a search as its news carries it (nation, region byte, competition, youth flag), in the order the
/// writers test them.
#[derive(Clone, Copy)]
pub(crate) enum ScoutSearchSubject {
    Nation(usize),
    Region(u8),
    Competition(usize),
    Youth,
}

/// How many best-player entries of 0x1a bytes the original's frame holds (0x158 bytes); the sender writes at most 2.
pub(crate) const SEARCH_NEWS_PLAYERS: usize = 13;

/// A best-player entry of the club scouting report (0x1a bytes): +0 the rating, +4 the player's id, +8/+0xc/+0x10 his
/// name ids, +0x14 the flags (`scout_day_player_flags`), +0x18 his current ability (word).
pub(crate) const REPORT_PLAYER_SIZE: usize = 0x1a;

/// How many entries each position pick's frame array holds (0x84 bytes).
pub(crate) const REPORT_PICK_ENTRIES: usize = 5;

/// One verdict of a report from a watched match: the templates [win, draw, defeat] of the player's club, without and
/// with the match's stage.
pub(crate) type WatchedVerdict = [[u32; 3]; 2];

/// One verdict of a report without a match: the templates [of <club>, without a club].
pub(crate) type PlainVerdict = [u32; 2];

/// A staff name reference as `read_staff_name_ref_from_news` leaves it: the three name ids, the staff id (+0xc) and
/// the date (+0x10).
pub(crate) struct ReportNameRef(pub(crate) [u8; 0x18]);

impl ReportNameRef {
    pub(crate) unsafe fn read(news: usize, idx: &mut u8) -> Self {
        let mut r = ReportNameRef([0; 0x18]);
        exe::date_date_54a110(r.at(0x10));
        exe::read_staff_name_ref_from_news(news, idx, r.0.as_mut_ptr());
        r
    }

    pub(crate) fn at(&self, k: usize) -> usize {
        self.0.as_ptr() as usize + k
    }

    pub(crate) unsafe fn id(&self) -> i32 {
        read_i32(self.at(0xc))
    }

    /// The name in form `form` (1 full, 5 short) into a 0xc8-byte buffer.
    pub(crate) unsafe fn format(&self, buf: &mut [u8; 0xc8], form: u32) {
        exe::database_format_name_from_ids(read_u32(self.at(0)), read_u32(self.at(4)), read_u32(self.at(8)), buf.as_mut_ptr(), 0xc8, form, self.id() as u32);
    }

    /// The id is set and the person's names and date still match.
    pub(crate) unsafe fn matches(&self) -> bool {
        self.id() > -1
            && exe::database_staff_matches_names(staff_at(self.id() as isize), read_u32(self.at(0)), read_u32(self.at(4)), read_u32(self.at(8)), self.at(0x10)) != 0
    }
}
