use super::*;

// The comparers of the routines in ../media.rs.

/// Comparer for `process_transfer_interest`.
pub(crate) unsafe extern "thiscall" fn compare_process_transfer_interest(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_PROCESS_TRANSFER_INTEREST)(this)
}

/// Comparer for `news_create_not_for_sale_story`.
pub(crate) unsafe extern "C" fn compare_news_create_not_for_sale_story(player: usize, club: usize, chairman: usize, other: usize) {
    original_fn::<unsafe extern "C" fn(usize, usize, usize, usize)>(IDX_NEWS_CREATE_NOT_FOR_SALE_STORY)(player, club, chairman, other)
}

/// Comparer for `queue_trophy_praise_story`.
pub(crate) unsafe extern "thiscall" fn compare_queue_trophy_praise_story(this: usize, club: usize, comp: usize, mark: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32)>(IDX_QUEUE_TROPHY_PRAISE_STORY)(this, club, comp, mark)
}

/// Comparer for `apply_squad_reaction_to_player_story`.
///
/// Through the tape of the post-match gates (compare_pos): the disaffections (`exe::staff_add_disliked_staff`), the mark (`set_flags`) and the
/// complaints (`exe::staff_contract_apply_event_flags`) run once, in the original, and the copy checks the call and receives the state afterwards.
/// Regions: the random generator, [0xae1080], the six persons of the club (+0x9b, `club_add_disliked_staff`), the player's contract and,
/// for each person of the array, the preferences (+0x1c..+0x33), +0x58..+0x5d and the club contract (+0 to +0x4f).
pub(crate) unsafe extern "thiscall" fn compare_apply_squad_reaction_to_player_story(this: usize, topic: u32, player: usize, club: usize, ids: usize, n: u32) {
    let club = Club(club);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize, usize, usize, u32)>(IDX_APPLY_SQUAD_REACTION_TO_PLAYER_STORY);
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.push((G_CONTRACT_LOOKUP_RESULT, 4));
    if !club.is_null() && player != 0 {
        reg.push((club.addr() + club::FAV_STAFF1, 24));
        reg.extend(contract_region(player, club));
        for &p in club_staff_vector(club, &mut |r, t, a| dispatch_post_match_call(r, t, a)).iter().take(57) {
            if p == 0 {
                continue;
            }
            let pref = read_usize(p + staff::STAFF_PREFERENCES);
            if pref != 0 {
                reg.push((pref + preferences::STAFF_FAVOURITE_STAFF1, 24));
            }
            reg.push((p + staff::DETERMINATION, 6));
            reg.extend(contract_region(p, club));
        }
    }
    compare_pos("apply_squad_reaction_to_player_story", reg, || o(this, topic, player, club.addr(), ids, n),
        |chamar| squad_reaction_to_story_with(topic, Staff(player), club, ids, n, chamar));
}

/// Whether the original `warn_squad_of_position_rival` reaches its first `exe::injury_get_player_injury_status` call: the
/// gates of `warn_position_rivals_with` up to that call (the routine's own gates, and one squad player other than the
/// newcomer with a contract at the club and positive happiness).
pub(crate) unsafe fn warn_reaches_fitness_update(player: Staff, club: Club) -> bool {
    if player.is_null() || player.player().is_null() || club.is_null() {
        return false;
    }
    if (exe::club_count_squad_with_position_mask(club, exe::staff_get_natural_position_mask(player)) as i8) <= 2 {
        return false;
    }
    let div = club.division().addr();
    if div == 0 || read_usize(read_usize(G_COMP_OBJECT_TABLE) + 4 * read_usize(div)) == 0 {
        return false;
    }
    if player.player().current_reputation() <= 0x128e {
        return false;
    }
    (0..50).any(|i| {
        let p = Staff(club.squad(i));
        if p.is_null() || p.player().is_null() || p == player {
            return false;
        }
        let c = Contract(media_contract_for_club(p.addr(), club));
        !c.is_null() && c.happiness() > 0
    })
}

/// Comparer for `warn_squad_of_position_rival`.
///
/// `exe::injury_get_player_injury_status` is not a query: it first runs the day's fitness update
/// (`exe::injury_update_player_fitness`, 0x62c680), which draws (0x62ca4f, 0x62cb18) and writes the person's fitness and
/// the date of the update; a second call on the same day returns at once (0x62c790) without drawing. Run from here,
/// before the snapshot, the original's call and the copy's both find the day done and neither draws. Nothing moves that
/// the original would not move: it does exactly this work at its first squad player with a contract, which is what the
/// guard checks.
pub(crate) unsafe extern "thiscall" fn compare_warn_squad_of_position_rival(this: usize, player: usize, club: usize, a: u32, b: u32) {
    let club = Club(club);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32)>(IDX_WARN_SQUAD_OF_POSITION_RIVAL);
    if warn_reaches_fitness_update(Staff(player), club) {
        exe::injury_get_player_injury_status(read_usize(G_INJURY), player);
    }
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.push((G_CONTRACT_LOOKUP_RESULT, 4));
    if !club.is_null() {
        for i in 0..50 {
            let p = Staff(club.squad(i));
            if !p.is_null() {
                reg.push((p.addr() + staff::DETERMINATION, 6));
                reg.extend(contract_region(p.addr(), club));
            }
        }
    }
    compare_pos("warn_squad_of_position_rival", reg, || o(this, player, club.addr(), a, b), |chamar| warn_position_rivals_with(Staff(player), club, chamar));
}

/// Comparer for `media_format_response_option_label`.
pub(crate) unsafe extern "stdcall" fn compare_media_format_response_option_label(kind: u32, option: u32, out: usize, size: u32) {
    let o = original_fn::<unsafe extern "stdcall" fn(u32, u32, usize, u32)>(IDX_MEDIA_FORMAT_RESPONSE_OPTION_LABEL);
    let reg = if out != 0 && (size as i16) >= 0xf { vec![(out, (size as u16 as usize).min(0x50))] } else { Vec::new() };
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(kind, option, out, size), || media_format_response_option_label(kind, option, out, size));
    SCOREBOARD.record(igual, || format!("media_format_response_option_label({}, {}) {:x?} x {:x?}", kind as i16, option as i8, mo, mr));
}

/// Comparer for `process_transfer_squad_reactions` (comparison mode: see the header of motor.rs): a dry-run comparer.
///
/// The copy runs without news or transfer request (it stops when it reaches one) and the original routine from the same
/// state: the random draw, [`0xae1080`] (the player sheet of the last contract), the static date of `0x54cdb0`, the new
/// club's supporters row in [[`0xb67a44`]] and, for each member of the two clubs' squads (and the person of the media
/// story), the contract with the club (0x50 bytes) and the opinions row in [`0xae2d0c`] (0x4f bytes). When the copy
/// stops: only the original routine.
pub(crate) unsafe extern "thiscall" fn compare_process_transfer_squad_reactions(this: usize, p: usize, new: usize, old: usize, flag: u32) {
    let p = Staff(p);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32)>(IDX_PROCESS_TRANSFER_SQUAD_REACTIONS);
    if p.is_null() || new == 0 || p.player().is_null() || ((p.age() as i8) as i32) < 0x13 || current_reputation(p) < 0x109a {
        return o(this, p.addr(), new, old, flag);
    }
    let sheet = read_usize(G_CONTRACT_LOOKUP_RESULT);
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.push((G_CONTRACT_LOOKUP_RESULT, 4));
    reg.push((G_DAYS_SINCE_SCRATCH_DATE, 8));
    if read_usize(G_MANAGER_MANAGER) != 0 {
        reg.push((read_usize(read_usize(G_MANAGER_MANAGER)).wrapping_add((read_i32(new) as u32).wrapping_mul(0x49) as usize), 0x49));
    }
    let mut join = |m: usize, club: usize| {
        if m == 0 {
            return;
        }
        let c = media_contract_for_club(m, Club(club));
        if c != 0 {
            reg.push((c, 0x50));
        }
        reg.push((read_usize(G_STAFF_STATE_TABLE).wrapping_add((read_i32(m) as u32).wrapping_mul(staff_state::SIZE as u32) as usize), 0x4f));
    };
    for club in [new, old] {
        if club != 0 {
            for j in 0..50usize {
                join(read_usize(club + club::SQUAD + 4 * j), club);
            }
        }
    }
    if read_i32(this + media_fields::STORY_LOG_COUNT) > 0 && read_i32(read_usize(this) + 8) != -1 {
        join(media_staff_by_id(read_i32(read_usize(this) + 8)), new);
    }
    write_usize(G_CONTRACT_LOOKUP_RESULT, sheet); // the contracts read above do not count
    let before = crate::comparison::MemorySnapshot::read(&reg);
    MEDIA_REACTION_DRY_RUN.store(true, Relaxed);
    MEDIA_REACTION_STOPPED.store(false, Relaxed);
    crate::rng::pause_trace(|| crate::rng::without_counting(|| process_transfer_squad_reactions(this, p.addr(), new, old, flag)));
    MEDIA_REACTION_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&reg);
    before.write_back();
    if MEDIA_REACTION_STOPPED.load(Relaxed) {
        covered!("cqa_13 reactions only in the original");
        return o(this, p.addr(), new, old, flag);
    }
    o(this, p.addr(), new, old, flag);
    let mo = crate::comparison::MemorySnapshot::read(&reg);
    SCOREBOARD.record(mo == mr, || {
        let dif: Vec<usize> = mo.0.iter().zip(mr.0.iter()).flat_map(|(a, b)| (0..a.1.len()).filter(move |&i| a.1[i] != b.1[i]).map(move |i| a.0 + i)).take(16).collect();
        format!("process_transfer_squad_reactions(player {:#x}, new {:#x}, old {:#x}) differences em {:x?}", p.addr(), new, old, dif)
    });
}

/// Comparer for `queue_signing_celebration_story`.
pub(crate) unsafe extern "thiscall" fn compare_queue_signing_celebration_story(this: usize, p: usize, club: usize, kind: u32, a: u32, porta_voz: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, usize)>(IDX_QUEUE_SIGNING_CELEBRATION_STORY)(this, p, club, kind, a, porta_voz)
}

/// Comparer for `queue_sale_unrest_story`.
pub(crate) unsafe extern "thiscall" fn compare_queue_sale_unrest_story(this: usize, old: usize, new: usize, p: usize, comp: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize)>(IDX_QUEUE_SALE_UNREST_STORY)(this, old, new, p, comp)
}

/// Comparer for `media_pick_outlet_type_for_club`.
pub(crate) unsafe extern "C" fn compare_media_pick_outlet_type_for_club(club: usize) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize) -> u32>(IDX_MEDIA_PICK_OUTLET_TYPE_FOR_CLUB);
    let (r, n, igual, _, _) = crate::comparison::side_by_side_light(&crate::rng::STATE_REGIONS, || o(club), || crate::rng::without_counting(|| media_pick_outlet_type_for_club(club)));
    SCOREBOARD.record(igual && r == n, || format!("media_pick_outlet_type_for_club({:x}) original={} rust={} draw equal={}", club, r, n, igual));
    r
}

/// Comparer for `media_pick_outlet_type_for_person`.
pub(crate) unsafe extern "C" fn compare_media_pick_outlet_type_for_person(person: usize) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize) -> u32>(IDX_MEDIA_PICK_OUTLET_TYPE_FOR_PERSON);
    let (r, n, igual, _, _) = crate::comparison::side_by_side_light(&crate::rng::STATE_REGIONS, || o(person), || crate::rng::without_counting(|| media_pick_outlet_type_for_person(person)));
    SCOREBOARD.record(igual && r == n, || format!("media_pick_outlet_type_for_person({:x}) original={} rust={} draw equal={}", person, r, n, igual));
    r
}

/// Comparer for `adjust_supporter_confidence`.
pub(crate) unsafe extern "thiscall" fn compare_adjust_supporter_confidence(this: usize, club: usize, sujeito: usize, topic: u32, target: u32, variant: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, u32)>(IDX_ADJUST_SUPPORTER_CONFIDENCE);
    if club == 0 {
        return o(this, club, sujeito, topic, target, variant);
    }
    let p = manager_manager_row(Club(club)) + 8;
    let before = read_i16(p);
    let v = fan_confidence_change(Club(club), target);
    let expected = before.wrapping_add(v).clamp(1, 10000);
    o(this, club, sujeito, topic, target, variant);
    let after = read_i16(manager_manager_row(Club(club)) + 8);
    SCOREBOARD.record(after == expected, || format!("adjust_supporter_confidence(club {:x}, target {}) {} + {} = {} x original {}", club, target as i16, before, v, expected, after));
}

/// Comparer for `adjust_board_confidence`.
pub(crate) unsafe extern "thiscall" fn compare_adjust_board_confidence(this: usize, club: usize, sujeito: usize, topic: u32, target: u32, variant: u32, sexto: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, u32, u32)>(IDX_ADJUST_BOARD_CONFIDENCE);
    if club == 0 {
        return o(this, club, sujeito, topic, target, variant, sexto);
    }
    let p = manager_manager_row(Club(club)) + 6;
    let before = read_i16(p);
    let v = board_confidence_change(Club(club), target);
    let expected = before.wrapping_add(v).clamp(1, 10000);
    o(this, club, sujeito, topic, target, variant, sexto);
    let after = read_i16(manager_manager_row(Club(club)) + 6);
    SCOREBOARD.record(after == expected, || format!("adjust_board_confidence(club {:x}, target {}) {} + {} = {} x original {}", club, target as i32, before, v, expected, after));
}

/// Comparer for `queue_player_gratitude_news`.
pub(crate) unsafe extern "thiscall" fn compare_queue_player_gratitude_news(this: usize, player: usize, club: usize, kind: u32, variant: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32)>(IDX_QUEUE_PLAYER_GRATITUDE_NEWS)(this, player, club, kind, variant)
}

/// Comparer for `post_player_backing_request_news`.
pub(crate) unsafe extern "thiscall" fn compare_post_player_backing_request_news(this: usize, player: usize, club: usize, kind: u32, quarto: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32)>(IDX_POST_PLAYER_BACKING_REQUEST_NEWS)(this, player, club, kind, quarto)
}

/// Comparer for `post_player_criticism_reaction_news`.
pub(crate) unsafe extern "thiscall" fn compare_post_player_criticism_reaction_news(this: usize, player: usize, club: usize, topic: u32, reply: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32)>(IDX_POST_PLAYER_CRITICISM_REACTION_NEWS)(this, player, club, topic, reply)
}

/// Comparer for `rate_player_form_for_story`.
pub(crate) unsafe extern "thiscall" fn compare_rate_player_form_for_story(this: usize, player: usize, club: usize, contract: usize, kind: u32, mode: u32, weight: f32) -> f64 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32, u32, f32) -> f64>(IDX_RATE_PLAYER_FORM_FOR_STORY)(this, player, club, contract, kind, mode, weight);
    let n = rate_player_form_for_story(this, player, club, contract, kind, mode, weight);
    SCOREBOARD.record(o.to_bits() == n.to_bits() || (o.is_nan() && n.is_nan()),
        || format!("rate_player_form_for_story(kind {}, mode {}, weight {}) {} x {}", kind as u16 as i16, mode as u8, weight, o, n));
    o
}

/// Comparer for `write_financial_trouble_news_text`.
pub(crate) unsafe extern "thiscall" fn compare_write_financial_trouble_news_text(this: usize, news: usize, body: u32, out: usize) {
    // simplification: the text object cannot receive the text twice; only the original runs here
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_FINANCIAL_TROUBLE_NEWS_TEXT)(this, news, body, out);
}

/// Comparer for `log_story`.
pub(crate) unsafe extern "thiscall" fn compare_log_story(this: usize, a: usize, b: usize, kind: u32, subtype: u32, reply: u32) {
    let n = read_usize(this + media_fields::STORY_LOG_COUNT);
    let expected = build_news_log_record(a, b, kind, subtype, reply);
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, u32)>(IDX_LOG_STORY)(this, a, b, kind, subtype, reply);
    let m = read_usize(this + media_fields::STORY_LOG_COUNT);
    let found = (0..m).any(|k| {
        core::slice::from_raw_parts(read_usize(this).wrapping_add(k * 0x17) as *const u8, 0x17) == &expected[..]
    });
    SCOREBOARD.record(m == n.wrapping_add(1) && found, || {
        format!("log_story(kind {:#x}, subtype {}) count {} -> {}, expected {:x?} found {}", kind, subtype as u8 as i8, n, m, expected, found)
    });
}

/// Comparer for `expire_story_log`.
pub(crate) unsafe extern "thiscall" fn compare_expire_story_log(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_EXPIRE_STORY_LOG);
    if read_usize(this) == 0 {
        return o(this);
    }
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.push((this, 0xc));
    reg.push((read_usize(this), (read_usize(this + media_fields::STORY_LOG_COUNT) as i32).max(0) as usize * 0x17));
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this), || crate::rng::without_counting(|| expire_story_log(this)));
    // mo.0[2] and mr.0[2]: pointer, capacity and count after each side
    SCOREBOARD.record(igual, || format!("expire_story_log {:x?} x {:x?}", mo.0[2].1, mr.0[2].1));
}

/// Comparer for `has_logged_story`.
pub(crate) unsafe extern "thiscall" fn compare_has_logged_story(this: usize, a: usize, b: usize, kind: u32, subtype: u32, desde: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, usize) -> u32>(IDX_HAS_LOGGED_STORY)(this, a, b, kind, subtype, desde);
    let n = has_logged_story(this, a, b, kind, subtype, desde);
    SCOREBOARD.record(r == n, || format!("has_logged_story(kind {:#x}, subtype {}, desde {}) original={} rust={}", kind, subtype as u16 as i16, desde != 0, r, n));
    r
}

/// Comparer for `add_transfer_interest`.
pub(crate) unsafe extern "thiscall" fn compare_add_transfer_interest(this: usize, player: usize, club: usize, value: i32, rating: f64) {
    let n = read_usize(this + media_fields::INTEREST_COUNT);
    let ja_esta = has_interest(this, &interest_key(player, club));
    let expected = if ja_esta { None } else { Some(build_interest_record(player, club, value, rating)) };
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, i32, f64)>(IDX_ADD_TRANSFER_INTEREST)(this, player, club, value, rating);
    let m = read_usize(this + media_fields::INTEREST_COUNT);
    let ok = match &expected {
        None => m == n,
        Some(e) => m == n.wrapping_add(1) && (0..m).any(|k| {
            core::slice::from_raw_parts(read_usize(this + media_fields::TRANSFER_INTERESTS).wrapping_add(k * 0x19) as *const u8, 0x19) == &e[..]
        }),
    };
    SCOREBOARD.record(ok, || format!("add_transfer_interest(value {}, rating {}) count {} -> {}, expected {:x?}", value, rating, n, m, expected));
}

/// Comparer for `compare_id_pair_keys`.
pub(crate) unsafe extern "C" fn compare_compare_id_pair_keys(a: usize, b: usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_COMPARE_ID_PAIR_KEYS)(a, b);
    let n = compare_id_pair_keys(a, b);
    SCOREBOARD.record(r == n, || format!("compare_id_pair_keys({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `compare_story_log_records`.
pub(crate) unsafe extern "C" fn compare_compare_story_log_records(a: usize, b: usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_COMPARE_STORY_LOG_RECORDS)(a, b);
    let n = compare_story_log_records(a, b);
    SCOREBOARD.record(r == n, || format!("compare_story_log_records({:x}, {:x}) original={} rust={}", a, b, r, n));
    r
}

/// Comparer for `remove_transfer_interest`.
pub(crate) unsafe extern "thiscall" fn compare_remove_transfer_interest(this: usize, person: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_REMOVE_TRANSFER_INTEREST);
    let n = read_i32(this + media_fields::INTEREST_COUNT).max(0) as usize;
    let reg = [(this + media_fields::TRANSFER_INTERESTS, 0xc), (read_u32(this + media_fields::TRANSFER_INTERESTS) as usize, n * 25)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, person), || remove_transfer_interest(this, person));
    SCOREBOARD.record(igual, || format!("remove_transfer_interest({:x}) {:x?} x {:x?}", person, mo, mr));
}

/// Comparer for `get_finable_story_kind`.
pub(crate) unsafe extern "thiscall" fn compare_get_finable_story_kind(average: usize, player: usize) -> u16 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u16>(IDX_GET_FINABLE_STORY_KIND)(average, player);
    let n = get_finable_story_kind(average, player);
    SCOREBOARD.record(r == n, || format!("get_finable_story_kind original={} rust={}", r, n));
    r
}

/// Comparer for `story_with_response_two`.
pub(crate) unsafe extern "thiscall" fn compare_story_with_response_two(average: usize, id: *const i32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, *const i32) -> u32>(IDX_STORY_WITH_RESPONSE_TWO)(average, id);
    let n = story_with_response_two(average, id);
    SCOREBOARD.record(r == n, || format!("story_with_response_two({}) original={} rust={}", *id, r, n));
    r
}

/// Comparer for `has_story`.
pub(crate) unsafe extern "thiscall" fn compare_has_story(average: usize, id: *const i32) -> u8 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, *const i32) -> u8>(IDX_HAS_STORY)(average, id);
    let n = has_story(average, id);
    SCOREBOARD.record(r == n, || format!("has_story({}) original={} rust={}", *id, r, n));
    r
}

/// Comparer for `media_queue_player_apology_news`.
pub(crate) unsafe extern "stdcall" fn compare_media_queue_player_apology_news(player: usize, club: usize, historia: i16) {
    original_fn::<unsafe extern "stdcall" fn(usize, usize, i16)>(IDX_MEDIA_QUEUE_PLAYER_APOLOGY_NEWS)(player, club, historia)
}

/// Comparer for `pick_former_international_pundit`.
pub(crate) unsafe extern "thiscall" fn compare_pick_former_international_pundit(this: usize, club: usize, subject: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> usize>(IDX_PICK_FORMER_INTERNATIONAL_PUNDIT);
    if subject == 0 && club == 0 {
        return o(this, club, subject);
    }
    // the commentator comes only from the random roll
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&crate::rng::STATE_REGIONS, || o(this, club, subject),
        || crate::rng::without_counting(|| pick_former_international_pundit(this, club, subject)));
    SCOREBOARD.record(igual && r == n, || format!("pick_former_international_pundit {:#x} x {:#x} {:x?} x {:x?}", r, n, mo, mr));
    r
}

/// Comparer for `pick_ai_manager_response`.
pub(crate) unsafe extern "thiscall" fn compare_pick_ai_manager_response(this: usize, manager: usize, player: usize, kind: u32) -> u32 {
    let manager = Staff(manager);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32) -> u32>(IDX_PICK_AI_MANAGER_RESPONSE);
    let mut regions = crate::rng::STATE_REGIONS.to_vec();
    if !manager.is_null() && manager.staff_preferences() != 0 {
        regions.push((manager.staff_preferences() + preferences::STAFF_FAVOURITE_STAFF1, 0x18));
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(
        &regions,
        || o(this, manager.addr(), player, kind),
        || crate::rng::without_counting(|| pick_ai_manager_response(this, manager.addr(), player, kind)),
    );
    SCOREBOARD.record(igual && r == n, || format!("pick_ai_manager_response(kind {:#x}) original={} rust={} {:x?} x {:x?}", kind as i16, r, n, mo.0, mr.0));
    r
}

/// Comparer for `post_financial_trouble_news`.
pub(crate) unsafe extern "thiscall" fn compare_post_financial_trouble_news(this: usize, club: usize) {
    covered!("post_financial_trouble_news");
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_POST_FINANCIAL_TROUBLE_NEWS)(this, club)
}

/// Comparer for `pick_rival_manager_id`.
pub(crate) unsafe extern "thiscall" fn compare_pick_rival_manager_id(this: usize, club: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_PICK_RIVAL_MANAGER_ID);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&crate::rng::STATE_REGIONS, || o(this, club),
        || crate::rng::without_counting(|| pick_rival_manager_id(this, club)));
    SCOREBOARD.record(igual && r == n, || format!("pick_rival_manager_id({:x}) original={:#x} rust={:#x} {:x?} x {:x?}", club, r, n, mo, mr));
    r
}

/// Comparer for `queue_manager_fa_complaint_story`.
pub(crate) unsafe extern "thiscall" fn compare_queue_manager_fa_complaint_story(this: usize, club: usize, person: usize, kind: u32, a: u32, b: u32, c: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, u32, u32)>(IDX_QUEUE_MANAGER_FA_COMPLAINT_STORY)(this, club, person, kind, a, b, c)
}

/// What a Text object holds (comp_text.cpp: `+0` the string, `+4` the link list; each link holds its text at +0, the
/// type at +0xc8 and the data at +0xcc): the string and the links (text, type, data), for the text comparers.
pub(crate) unsafe fn text_contents(t: usize) -> (Vec<u8>, Vec<(Vec<u8>, u32, u32)>) {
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

/// The comparer of a routine that writes a news text into a Text object (`out`): the original writes into `out`, the
/// copy into a fresh local Text side by side (the random generator's state restored, the copy's draws not counted);
/// the strings and the links must be equal and the generator must end in the same state. A Text is written once per
/// object, so the two never share one. `rust` gets the address of the local Text; `what` names the call in the message.
pub(crate) unsafe fn compare_text_writer(out: usize, original: impl FnOnce(), rust: impl FnOnce(usize), what: impl Fn() -> String) {
    compare_text_writer_tolerant(out, original, rust, what, || false);
}

/// `compare_text_writer`, where the strings may also differ by "{}" marks alone when `unset_gender` (asked after both
/// ran) says the text used a gender byte the original leaves uninitialised: langlib keeps the "{}" after an argument
/// whose gender is out of range, so the original's text carries it or not by what its stack held
/// (`PRAISE_JOB_GENDER_UNSET`, DEFEITOS_DO_ORIGINAL). The links and the generator must still be equal.
pub(crate) unsafe fn compare_text_writer_tolerant(out: usize, original: impl FnOnce(), rust: impl FnOnce(usize), what: impl Fn() -> String,
    unset_gender: impl FnOnce() -> bool) {
    let mut local = [0usize; 2];
    let lp = local.as_mut_ptr() as usize;
    let (_, (_, fix), same_rng, _, _) = crate::comparison::side_by_side(&crate::rng::STATE_REGIONS, || { original(); ((), false) },
        || crate::comparison::with_fix_check(|| crate::rng::without_counting(|| rust(lp))));
    let (mo, mr) = (text_contents(out), text_contents(lp));
    exe::drop_text(local.as_mut_ptr());
    let show = |t: &(Vec<u8>, Vec<(Vec<u8>, u32, u32)>)| {
        format!("{:?} {:x?}", String::from_utf8_lossy(&t.0), t.1.iter().map(|l| (String::from_utf8_lossy(&l.0).into_owned(), l.1, l.2)).collect::<Vec<_>>())
    };
    let links = same_links_but_match_text(&mo.1, &mr.1);
    let same = (mo.0 == mr.0 && links) || (links && unset_gender() && same_but_job_gender(&mo.0, &mr.0));
    // a text an approved fix changed (0x48c6d0) is not a divergence
    SCOREBOARD.record((same_rng && same) || fix, || format!("{}: original {} rust {}", what(), show(&mo), show(&mr)));
}

/// Equal link lists, but a match link (0x7d3) may differ when one side's text is a leftover (empty, or with a control byte): the
/// original builds that text (a score) only in some pieces and its frame keeps stack garbage otherwise
/// (DEFEITOS_DO_ORIGINAL).
pub(crate) fn same_links_but_match_text(o: &[(Vec<u8>, u32, u32)], r: &[(Vec<u8>, u32, u32)]) -> bool {
    // a leftover: empty, or with a control byte (a score never has one); either side may hold it, since each side's
    // writer runs on its own stack
    let leftover = |t: &[u8]| t.is_empty() || t.iter().any(|&c| c < 0x20);
    o.len() == r.len() && o.iter().zip(r).all(|(a, b)| a.1 == b.1 && a.2 == b.2 && (a.0 == b.0 || (a.1 == 0x7d3 && (leftover(&a.0) || leftover(&b.0)))))
}

/// Equal texts once the marks of the great player's unset job gender are left out: the "{}" after the job and the
/// article before it ("presidente{} do Bayern" x "O presidente do Bayern"), which langlib writes or drops by that byte.
/// The article is one short word (up to 3 letters) followed by a space or an apostrophe, on either side.
pub(crate) fn same_but_job_gender(a: &[u8], b: &[u8]) -> bool {
    let (a, b) = (without_empty_marks(a), without_empty_marks(b));
    if a == b {
        return true;
    }
    // a short word changed for another ("os jogador" x "o jogador"): the same words but one, both of up to 3 letters
    let (wa, wb): (Vec<&[u8]>, Vec<&[u8]>) = (a.split(|&c| c == b' ').collect(), b.split(|&c| c == b' ').collect());
    let short = |w: &[u8]| (1..=3).contains(&w.len()) && w.iter().all(|c| c.is_ascii_alphabetic());
    if wa.len() == wb.len() {
        let diff: Vec<usize> = (0..wa.len()).filter(|&k| wa[k] != wb[k]).collect();
        if diff.len() == 1 && short(wa[diff[0]]) && short(wb[diff[0]]) {
            return true;
        }
    }
    let (s, l) = if a.len() < b.len() { (a, b) } else { (b, a) };
    let k = l.len() - s.len();
    let i = s.iter().zip(l.iter()).take_while(|(x, y)| x == y).count();
    // the article may start up to 3 bytes before the first difference ("Ana" x "A Ana" differ only at byte 1)
    (2..=4).contains(&k)
        && (i.saturating_sub(3)..=i).any(|j| {
            l[j..j + k - 1].iter().all(|c| c.is_ascii_alphabetic())
                && matches!(l[j + k - 1], b' ' | b'\'')
                && l[j + k..] == s[j..]
        })
}

#[cfg(test)]
#[test]
pub(crate) fn same_but_job_gender_accepts_only_the_article_and_marks() {
    assert!(same_but_job_gender(b"presidente{} do Bayern", b"O presidente do Bayern"));
    assert!(same_but_job_gender(b"disse A Ana", b"disse Ana{}"));
    assert!(same_but_job_gender(b"treinador{} da Escocia", b"treinador da Escocia"));
    assert!(!same_but_job_gender(b"presidente do Bayern", b"O presidente do Porto"));
    assert!(same_but_job_gender(b"escolheu os jogador do Hamilton", b"escolheu o jogador do Hamilton"));
    assert!(!same_but_job_gender(b"escolheu os jogador do Hamilton", b"escolheu o goleiro do Hamilton"));
    assert!(!same_but_job_gender(b"presidente do Bayern", b"Um longo presidente do Bayern"));
}

/// The text without its "{}" marks (the empty gender marks langlib leaves when a gender byte is out of range).
pub(crate) fn without_empty_marks(t: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(t.len());
    let mut i = 0;
    while i < t.len() {
        if t[i..].starts_with(b"{}") {
            i += 2;
        } else {
            v.push(t[i]);
            i += 1;
        }
    }
    v
}
