use super::*;

// The comparers of the routines in ../news.rs.

/// Comparer for `mark_item_read`.
pub(crate) unsafe extern "thiscall" fn compare_mark_item_read(this: u32, manager: u32, id: u32, sincronizar: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u32>(IDX_MARK_ITEM_READ as u32);
    if manager == 0 || id == 0 || read_i32(manager).wrapping_sub(read_i32(G_STAFF_COUNT)).wrapping_add(0x10) < 0 || read_usize(this) == 0 {
        return o(this, manager, id, sincronizar);
    }
    let regions = [
        (read_usize(this), read_i32(this + news_fields::SLOT_COUNT).max(0) as u32 * STORED_NEWS_SIZE),
        (read_usize(this + news_fields::HUMAN_INBOXES), 0x10 * 12),
        (0xde1f64, 0x7d0),
    ];
    let (r, n, igual, _, _) = crate::comparison::side_by_side(&regions, || o(this, manager, id, sincronizar), || mark_item_read(this, manager, id, sincronizar));
    SCOREBOARD.record(igual && r == n, || format!("mark_item_read(id {}, sincronizar {}) original={} rust={} memory equal {}", id, sincronizar, r, n, igual));
    r
}

/// Comparer for `find_item_by_id`.
pub(crate) unsafe extern "thiscall" fn compare_find_item_by_id(this: u32, manager: u32, id: u32, out: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u32>(IDX_FIND_ITEM_BY_ID as u32);
    if id == 0 || out == 0 || (manager != 0 && read_i32(manager).wrapping_sub(read_i32(G_STAFF_COUNT)).wrapping_add(0x10) < 0) {
        return o(this, manager, id, out);
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&[(out as usize as u32, STORED_NEWS_SIZE as usize as u32)], || o(this, manager, id, out), || find_item_by_id(this, manager, id, out));
    SCOREBOARD.record(igual && r == n, || format!("find_item_by_id(id {}) original={} rust={} {:x?} x {:x?}", id, r, n, mo.0[0].1, mr.0[0].1));
    r
}

/// Comparer for `send_by_scope`.
pub(crate) unsafe extern "thiscall" fn compare_send_by_scope(this: u32, news: u32, club: u32, competition: u32, nation: u32, continent: u32, reach: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32, u32, u32) -> u32>(IDX_SEND_BY_SCOPE as u32)(this, news, club, competition, nation, continent, reach);
    let away = !(0..=5).contains(&(reach as u8 as i8));
    SCOREBOARD.record(!away || r == 0, || format!("send_by_scope reach {} returned {}", reach as u8 as i8, r));
    r
}

/// Comparer for `send_to_club_manager`.
pub(crate) unsafe extern "thiscall" fn compare_send_to_club_manager(this: u32, news: u32, club: u32) -> u32 {
    let _texts = news_texts_posting(news); // CM_TEXTO_NOTICIAS
    let club = Club(club);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_SEND_TO_CLUB_MANAGER as u32);
    if news == 0 || club.is_null() {
        return o(this, news, club.addr());
    }
    let manager = club.manager().addr();
    let human = manager != 0 && read_i32(manager) >= read_i32(G_STAFF_COUNT).wrapping_sub(0x10);
    let r = o(this, news, club.addr());
    let ok = read_u8(news + news_item::REACH) == 0 && (human || r == 0) && r <= 1;
    SCOREBOARD.record(ok, || format!("send_to_club_manager(club {:x}, manager {:x}, human {}) returned {}", club.addr(), manager, human, r));
    r
}

/// Comparer for `deliver_to_manager`.
pub(crate) unsafe extern "thiscall" fn compare_deliver_to_manager(this: u32, news: u32, manager: u32, free: u32) -> u32 {
    let _texts = news_texts_posting(news); // CM_TEXTO_NOTICIAS
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u32>(IDX_DELIVER_TO_MANAGER as u32);
    if news == 0 || manager == 0 || news_human_manager_index(manager) < 0 {
        return o(this, news, manager, free);
    }
    let idx = news_human_manager_index(manager) as u32;
    let e = read_usize(this + news_fields::HUMAN_INBOXES) + idx * 12;
    // o plano
    let new = read_i32(e) == -1;
    let (inicio, atual, conta) = if new { (read_i32(this + news_fields::SLOT_COUNT), read_i32(this + news_fields::SLOT_COUNT), read_i32(e + 8)) } else { (read_i32(e), read_i32(e + 4), read_i32(e + 8)) };
    let counter = read_usize(this + news_fields::LAST_ID);
    let (id, contador_depois) = if read_usize(news + news_item::ID) == 0 { (counter.wrapping_add(1), counter.wrapping_add(1)) } else { (read_usize(news + news_item::ID), counter) };
    let mut previous = atual - 1;
    if previous < inicio {
        previous = inicio + 0x63;
    }
    let (repetida, livre_atual) = if new {
        (id == 0, true)
    } else {
        let v = |k: i32| read_usize(this).wrapping_add((k as u32).wrapping_mul(NEWS_NEWS_RECORD_SIZE));
        (read_usize(v(previous) + news_item::ID) == id, read_usize(v(atual) + news_item::READ) != 0)
    };
    let (prox, conta_depois) = if repetida {
        (atual, conta)
    } else {
        let p = if atual + 1 == inicio + 0x64 { inicio } else { atual + 1 };
        (p, conta + if livre_atual { 1 } else { 0 })
    };
    // with the manager on holiday the automatic reply (0x784100) may deliver another news item to the same human: the ring moves
    // more slots and the count together (found on 31/10/2026, when the routine left DESLIGADAS)
    let responde = !repetida && (read_i16(G_NEWS_SCREEN_AUTO_OPEN_BLOCKED_FLAG) != 0 || exe::human_manager_is_on_holiday(read_usize(G_HUMAN_MANAGER), manager) != 0);
    let r = o(this, news, manager, free);
    if r == 0 {
        SCOREBOARD.record(new, || format!("deliver_to_manager returned 0 without anel new")); // only without memory
        return r;
    }
    let extra = if responde { (read_i32(e + 4) - prox).rem_euclid(0x64) } else { 0 };
    let slot = read_usize(this).wrapping_add((atual as u32).wrapping_mul(NEWS_NEWS_RECORD_SIZE));
    let ok = r == 1 && read_i32(e) == inicio && read_i32(e + 4) == if extra == 0 { prox } else { read_i32(e + 4) }
        && read_i32(e + 8) >= conta_depois && read_i32(e + 8) <= conta_depois + extra
        && (read_usize(this + news_fields::LAST_ID) == contador_depois || (extra > 0 && read_usize(this + news_fields::LAST_ID) > contador_depois))
        && read_usize(news + news_item::ID) == id && read_usize(news + news_item::READ) == 0
        && (repetida || read_usize(slot + news_item::ID) == id);
    SCOREBOARD.record(ok, || format!("deliver_to_manager(human {}) id {} (esperava {}), anel {}/{}/{} (esperava {}/{}/{}), repeated {}",
        idx, read_usize(news + news_item::ID), id, read_i32(e), read_i32(e + 4), read_i32(e + 8), inicio, prox, conta_depois, repetida));
    r
}

/// Comparer for `auto_respond_all`.
pub(crate) unsafe extern "thiscall" fn compare_auto_respond_all(this: u32, manager: u32, club: u32) -> u32 {
    let human = manager != 0 && read_i32(manager).wrapping_sub(read_i32(G_STAFF_COUNT)).wrapping_add(0x10) >= 0;
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_AUTO_RESPOND_ALL as u32)(this, manager, club);
    SCOREBOARD.record(r == human as u32, || format!("auto_respond_all(manager {:x}, human {}) returned {}", manager, human, r));
    r
}

/// Comparer for `has_urgent_items`.
pub(crate) unsafe extern "thiscall" fn compare_has_urgent_items(this: u32, manager: u32, so_urgentes: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_HAS_URGENT_ITEMS as u32);
    if so_urgentes != 0 && read_i32(manager).wrapping_sub(read_i32(G_STAFF_COUNT)).wrapping_add(0x10) < 0 {
        return o(this, manager, so_urgentes); // a caixa "Error"
    }
    let reg = [(0xde1f64u32, 0x7d0u32)];
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, manager, so_urgentes), || has_urgent_items(this, manager, so_urgentes));
    SCOREBOARD.record(igual && r == n, || format!("has_urgent_items(urgentes {}) {} x {} {:x?} x {:x?}", so_urgentes, r, n, mo, mr));
    r
}

/// Comparer for `set_slot_string`.
pub(crate) unsafe extern "thiscall" fn compare_set_slot_string(this: u32, field: u32, text: *const u8, next: *mut u8) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *const u8, *mut u8) -> u32>(IDX_SET_SLOT_STRING as u32);
    if !(0..0x32).contains(&(field as u8 as i8)) || text.is_null() {
        return o(this, field, text, next); // a caixa "Error"
    }
    let mut reg = vec![(this + 5, 0xc8u32)];
    if !next.is_null() {
        reg.push((next as u32, 1));
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, field, text, next), || set_slot_string(this, field, text, next));
    SCOREBOARD.record(igual && r == n, || format!("set_slot_string(field {}) {:x?} x {:x?}", field as u8 as i8, mo, mr));
    r
}

/// Comparer for `send_to_continent_managers`.
pub(crate) unsafe extern "thiscall" fn compare_send_to_continent_managers(this: u32, news: u32, continent: u32) -> u32 {
    let _texts = news_texts_posting(news); // CM_TEXTO_NOTICIAS
    covered!("send_to_continent_managers");
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_SEND_TO_CONTINENT_MANAGERS as u32)(this, news, continent)
}

/// Comparer for `send_to_comp_region`.
pub(crate) unsafe extern "thiscall" fn compare_send_to_comp_region(this: u32, news: u32, comp: u32) -> u32 {
    let _texts = news_texts_posting(news); // CM_TEXTO_NOTICIAS
    covered!("send_to_comp_region");
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_SEND_TO_COMP_REGION as u32)(this, news, comp)
}

/// Comparer for `is_important_for`.
pub(crate) unsafe extern "thiscall" fn compare_is_important_for(news: u32, person: u32) -> u8 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u8>(IDX_IS_IMPORTANT_FOR as u32)(news, person);
    let t = read_usize(news) as i32;
    if person == 0 || !(1..=0x1790).contains(&t) {
        return r;
    }
    let n = is_important_for(news, person);
    SCOREBOARD.record(r == n, || format!("is_important_for(kind {:#x}, {:x}) original={} rust={}", t, person, r, n));
    r
}

/// Comparador: lado a lado pelos `n` bytes do destino.
pub(crate) unsafe extern "thiscall" fn compare_get_slot_string(news: u32, given: u32, target: *mut u8, n: i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut u8, i32) -> u32>(IDX_GET_SLOT_STRING as u32);
    let k = given as u8 as i8;
    if !(0..0x32).contains(&k) || target.is_null() || n < 1 {
        return o(news, given, target, n);
    }
    let reg = [(target as u32, n as u32)];
    let (r, m, igual, mo, mr) = crate::comparison::side_by_side_light(&reg, || o(news, given, target, n), || get_slot_string(news, given, target, n));
    SCOREBOARD.record(igual && r == m, || format!("get_slot_string({}, {}) {:x?} x {:x?}", k, n, mo, mr));
    r
}

/// Comparer for `send_to_all_managers`.
pub(crate) unsafe extern "thiscall" fn compare_send_to_all_managers(this: u32, news: u32) -> u32 {
    let _texts = news_texts_posting(news); // CM_TEXTO_NOTICIAS
    covered!("send_to_all_managers");
    original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_SEND_TO_ALL_MANAGERS as u32)(this, news)
}

/// Comparer for `send_to_division_managers`.
pub(crate) unsafe extern "thiscall" fn compare_send_to_division_managers(this: u32, news: u32, division: u32) -> u32 {
    let _texts = news_texts_posting(news); // CM_TEXTO_NOTICIAS
    covered!("send_to_division_managers");
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_SEND_TO_DIVISION_MANAGERS as u32)(this, news, division)
}

/// Comparer for `send_to_nation_managers`.
pub(crate) unsafe extern "thiscall" fn compare_send_to_nation_managers(this: u32, news: u32, nation: u32) -> u32 {
    let _texts = news_texts_posting(news); // CM_TEXTO_NOTICIAS
    covered!("send_to_nation_managers");
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_SEND_TO_NATION_MANAGERS as u32)(this, news, nation)
}

/// Comparer for `send_to_nation_club_managers`.
pub(crate) unsafe extern "thiscall" fn compare_send_to_nation_club_managers(this: u32, news: u32, nation: u32) -> u32 {
    let _texts = news_texts_posting(news); // CM_TEXTO_NOTICIAS
    covered!("send_to_nation_club_managers");
    original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_SEND_TO_NATION_CLUB_MANAGERS as u32)(this, news, nation)
}

/// Comparer for `count_unread`.
pub(crate) unsafe extern "thiscall" fn compare_count_unread(news: u32, manager: u32, category: u32) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> i32>(IDX_COUNT_UNREAD as u32);
    let entry = if manager == 0 { None } else { manager_inbox_entry(news, manager) };
    let Some(entry) = entry else {
        return o(news, manager, category);
    };
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[((entry + 8) as usize as u32, 4)], || o(news, manager, category),
        || count_unread(news, manager, category));
    SCOREBOARD.record(igual && r == n, || format!("count_unread(category {}) original={} rust={} {:x?} x {:x?}", category as u8, r, n, mo, mr));
    r
}

/// Comparer for `set_item_slot`.
pub(crate) unsafe extern "thiscall" fn compare_set_item_slot(news: u32, manager: u32, id: u32, slot: i32, value: u32, copy: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, i32, u32, u32) -> u32>(IDX_SET_ITEM_SLOT as u32);
    let Ok(target) = set_slot_target(news, manager, id, slot, copy) else {
        return o(news, manager, id, slot, value, copy);
    };
    let mut regions = vec![];
    if copy != 0 {
        regions.push((copy + 5 + 4 * slot as u32, 4));
    }
    if let Some(a) = target {
        regions.push((a + 5 + 4 * slot as u32, 4));
    }
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&regions, || o(news, manager, id, slot, value, copy),
        || set_item_slot(news, manager, id, slot, value, copy));
    SCOREBOARD.record(igual && r == n, || format!("set_item_slot(slot {}) original={} rust={} {:x?} x {:x?}", slot, r, n, mo, mr));
    r
}

/// Comparer for `news_club_has_human_manager`.
pub(crate) unsafe extern "stdcall" fn compare_news_club_has_human_manager(club: u32) -> u32 {
    // queries only: both run again with no effect
    let r = original_fn::<unsafe extern "stdcall" fn(u32) -> u32>(IDX_NEWS_CLUB_HAS_HUMAN_MANAGER as u32)(club);
    let n = news_club_has_human_manager(club);
    SCOREBOARD.record(r == n, || format!("news_club_has_human_manager original={} rust={}", r, n));
    r
}

/// Comparer for `clear_inbox`.
pub(crate) unsafe extern "thiscall" fn compare_clear_inbox(this: u32, manager: u32) {
    let manager = Staff(manager);
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_CLEAR_INBOX as u32);
    if manager.is_null() {
        return o(this, manager.addr());
    }
    let h = read_i32(manager.addr()).wrapping_sub(read_i32(G_STAFF_COUNT)).wrapping_add(0x10);
    if h < 0 {
        return o(this, manager.addr());
    }
    let caixa = (read_i32(this + news_fields::HUMAN_INBOXES) as u32).wrapping_add((h as u32).wrapping_mul(12)) as u32;
    if (manager.club_job().addr() as i32) != 0 || (manager.national_job().addr() as i32) != 0 {
        o(this, manager.addr());
        let first = read_i32(caixa);
        let news = news_box_regions(this, caixa);
        let ok = read_i32(caixa + 4) == first && read_i32(caixa + 8) == 0
            && news[1..].iter().all(|&(n, _)| read_i32(n) == 0 && read_i32(n + 4) == 1);
        SCOREBOARD.record(ok, || format!("clear_inbox({:x}) plan: box {:x?}", manager.addr(), (first, read_i32(caixa + 4), read_i32(caixa + 8))));
        return;
    }
    let reg = news_box_regions(this, caixa);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, manager.addr()), || clear_inbox(this, manager.addr()));
    SCOREBOARD.record(igual, || format!("clear_inbox({:x}) {:x?} x {:x?}", manager.addr(), mo, mr));
}

/// Comparer for `construct_news_item`.
pub(crate) unsafe extern "thiscall" fn compare_construct_news_item(this: u32, kind: u32, importante: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CONSTRUCT_NEWS_ITEM as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&[(this as usize as u32, 0xde)], || o(this, kind, importante), || construct_news_item(this, kind, importante));
    SCOREBOARD.record(igual && r == n, || format!("construct_news_item(kind {:#x}, {}) {:x?} x {:x?}", kind, importante as u8, mo.0[0].1, mr.0[0].1));
    r
}

/// Comparer for `get_inbox_items`.
pub(crate) unsafe extern "thiscall" fn compare_get_inbox_items(this: u32, manager: u32, count: *mut i32, category: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i32, u32) -> u32>(IDX_GET_INBOX_ITEMS as u32);
    if manager == 0 || read_i32(manager).wrapping_sub(read_i32(G_STAFF_COUNT)).wrapping_add(0x10) < 0 {
        return o(this, manager, count, category);
    }
    let e = read_usize(this + news_fields::HUMAN_INBOXES) + (read_i32(manager).wrapping_sub(read_i32(G_STAFF_COUNT)).wrapping_add(0x10)) as u32 * 12;
    let mut ids = Vec::new();
    if read_i32(e) != -1 {
        let mut k = read_i32(e + 4) - 1;
        loop {
            if k < read_i32(e) {
                k = read_i32(e) + 0x63;
            }
            let slot = read_usize(this).wrapping_add((k as u32).wrapping_mul(MEDIA_NEWS_ITEM_SIZE));
            if read_usize(slot + news_item::ID) == 0 {
                break;
            }
            if category as u8 == 0 || (exe::newsitem_get_category(slot) as u32) as u8 == category as u8 {
                ids.push(read_usize(slot + news_item::ID));
            }
            k -= 1;
            if k == read_i32(e + 4) - 1 {
                break;
            }
        }
    }
    let r = o(this, manager, count, category);
    let ok = if ids.is_empty() {
        r == 0
    } else {
        r == 0 || (*count as u32 == (ids.len() as u32) && ids.iter().enumerate().all(|(i, &id)| read_usize(r + ((i * (MEDIA_NEWS_ITEM_SIZE as usize)) as u32) + news_item::ID) == id))
    };
    SCOREBOARD.record(ok, || format!("get_inbox_items(category {}) {} news, esperava {:?}", category as u8, if r == 0 { 0 } else { *count }, ids));
    r
}

/// Comparer for `get_category`.
pub(crate) unsafe extern "thiscall" fn compare_get_category(news: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_GET_CATEGORY as u32);
    let t = read_i32(news);
    if !(1..=0x1790).contains(&t) {
        return o(news);
    }
    let r = o(news);
    let n = get_category(news);
    SCOREBOARD.record(r == n, || format!("get_category({}) original={:x} rust={:x}", t, r, n));
    r
}

/// Comparer for `get_slot`.
pub(crate) unsafe extern "thiscall" fn compare_get_slot(news: u32, slot: i8) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, i8) -> u32>(IDX_GET_SLOT as u32)(news, slot);
    if !(0..0x32).contains(&slot) {
        return r;
    }
    let n = get_slot(news, slot);
    SCOREBOARD.record(r == n, || format!("get_slot({}) original={:#x} rust={:#x}", slot, r, n));
    r
}

/// Comparer for `set_news_field`.
pub(crate) unsafe extern "thiscall" fn compare_set_news_field(t: u32, k: i8, value: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i8, u32) -> u32>(IDX_SET_NEWS_FIELD as u32);
    let reg = if (0..0x32).contains(&k) { vec![(t + 5 + 4 * k as u32, 4)] } else { vec![] };
    let (r, v, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(t, k, value), || set_news_field(t, k, value));
    SCOREBOARD.record(igual && r == v, || format!("set_news_field({:#x}, {}, {:#x}) original={} {:x?} rust={} {:x?}", t, k, value, r, mo, v, mr));
    r
}

/// Comparer for `news_operator`.
pub(crate) unsafe extern "thiscall" fn compare_news_operator(this: u32, source: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_NEWS_OPERATOR as u32);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side_light(&[(this as usize as u32, 0xdf)], || o(this, source), || news_operator(this, source));
    SCOREBOARD.record(igual && r == n, || format!("news_operator {:x?} x {:x?}", mo, mr));
    r
}
