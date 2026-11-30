// ---------- sx21b_15: the format marker at the end of a data file (utils.cpp) ----------

/// The file format markers the game recognises; any other read gives `MARKER_INVALID`.
const MARKER_A: u32 = 0xf1ff_fff1;
const MARKER_B: u32 = 0xf2ff_fff2;
const MARKER_INVALID: u32 = 0xf3ff_fff3;

/// Reads the four-byte format marker of a file and restores the file position: the marker when it reads whole and is
/// 0xf1fffff1 or 0xf2fffff2, otherwise 0xf3fffff3.
///
/// `utils_read_file_format_marker(file)`: the position (`ftell`), `fseek(file, 4, SEEK_END)`, `fread` of 4 bytes, back
/// to the position (`fseek`, SEEK_SET). The seek goes 4 bytes past the end (not before it), so the read fails on an
/// ordinary file and the answer is 0xf3fffff3 (as the original).
/// Original: `utils_read_file_format_marker` (0x90c140, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_read_file_format_marker(file: usize) -> u32 {
    let at = exe::crt_ftell(file);
    exe::crt_fseek(file, 4, 2);
    let mut marker = 0u32;
    let read = exe::crt_fread(&mut marker as *mut u32 as usize, 4, 1, file) == 1;
    exe::crt_fseek(file, at, 0);
    if read && (marker == MARKER_A || marker == MARKER_B) {
        covered!("sx21b_15 format marker found");
        marker
    } else {
        MARKER_INVALID // sx21b_15: no marker
    }
}

/// Comparer for `utils_read_file_format_marker`: the file goes back to its position, so the copy runs after the
/// original and the values are compared.
pub(crate) unsafe extern "C" fn compare_utils_read_file_format_marker(file: usize) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(usize) -> u32>(IDX_UTILS_READ_FILE_FORMAT_MARKER)(file);
    let c = utils_read_file_format_marker(file);
    SCOREBOARD.record(r == c, || format!("utils_read_file_format_marker original={:#x} rust={:#x}", r, c));
    r
}

// ---------- batch 357: the linked list node and the empty list (main.cpp) ----------

/// Copies `n` bytes from `from` to `to` (the `rep movsd`/`rep movsb` of the list routines); nothing for 0.
pub(crate) unsafe fn llist_copy_bytes(from: usize, to: usize, n: usize) {
    if n > 0 {
        core::ptr::copy_nonoverlapping(from as *const u8, to as *mut u8, n);
    }
}

/// Builds a list node that holds its own copy of an item: the next and previous links are cleared, a buffer of `size`
/// bytes (the signed word widened) is allocated with `operator new`, the size is kept as a word and the item's bytes are
/// copied into the buffer. Returns the node. Only `LLIST::add_tail` (0x68d0d0) builds nodes.
/// Defect of the original: the allocation is not checked, so a failed `operator new` copies into address 0.
/// Original: `LLIST_NODE::LLIST_NODE` (0x68cfc0, main.cpp, thiscall, ret 8; the size is read as a word).
pub(crate) unsafe extern "thiscall" fn llist_node_new(this: usize, data: usize, size: u32) -> usize {
    let node = LlistNode(this);
    covered!("sx13_1 node built");
    let size = size as i16;
    node.set_prev(0);
    node.set_next(0);
    let copy = exe::crt_operator_new(size as i32 as u32);
    node.set_data_size(size);
    node.set_data(copy as i32);
    llist_copy_bytes(data, copy, size as i32 as usize); // sx13_1: the whole item
    this
}

/// Frees the copy of the item that a list node owns (`operator delete` of the node's data). The data pointer stays in the
/// node: the callers free the node right after.
/// Original: `LLIST_NODE::~LLIST_NODE` (0x68d010, main.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn llist_node_drop(this: usize) {
    exe::crt_operator_delete(LlistNode(this).data() as u32 as usize);
}

/// Initialises an empty linked list: the head, the tail and the cursor are cleared and the count is zero. Returns the
/// list.
/// Original: `LLIST::LLIST` (0x68d020, main.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn llist_new(this: usize) -> usize {
    let list = Llist(this);
    list.set_head(0);
    list.set_tail(0);
    list.set_cursor(0); // sx13_1: the cursor cleared
    list.set_count(0);
    this
}

/// Comparer for `llist_node_new`: only the original (it allocates the copy); the node must hold cleared links, the size
/// and a buffer with the item's bytes.
pub(crate) unsafe extern "thiscall" fn compare_llist_node_new(this: usize, data: usize, size: u32) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> usize>(IDX_LLIST_NODE_NEW)(this, data, size);
    let node = LlistNode(this);
    let n = size as i16 as i32 as usize;
    let copy = node.data() as u32 as usize;
    let same_bytes = n == 0 || core::slice::from_raw_parts(copy as *const u8, n) == core::slice::from_raw_parts(data as *const u8, n);
    let ok = r == this && node.next() == 0 && node.prev() == 0 && node.data_size() == size as i16 && copy != 0 && same_bytes;
    SCOREBOARD.record(ok, || format!("llist_node_new(node {:#x}, data {:#x}, size {}) returned {:#x}: links {:#x}/{:#x}, size {}, copy {:#x}, same bytes {}",
        this, data, size as i16, r, node.next(), node.prev(), node.data_size(), copy, same_bytes));
    r
}

/// Comparer for `llist_node_drop`: only the original (it frees the copy); the node itself is not touched.
pub(crate) unsafe extern "thiscall" fn compare_llist_node_drop(this: usize) {
    let before: [u8; 14] = core::ptr::read_unaligned(this as *const [u8; 14]);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_LLIST_NODE_DROP)(this);
    let after: [u8; 14] = core::ptr::read_unaligned(this as *const [u8; 14]);
    SCOREBOARD.record(after == before, || format!("llist_node_drop(node {:#x}): node {:x?} -> {:x?}", this, before, after));
}

/// Comparer for `llist_new`: side by side over the 14-byte list header and the returned list.
pub(crate) unsafe extern "thiscall" fn compare_llist_new(this: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_LLIST_NEW);
    let (r, n, equal, mo, mr) = crate::comparison::side_by_side_light(&[(this, 14)], || o(this), || llist_new(this));
    SCOREBOARD.record(equal && r == n, || format!("llist_new({:#x}) original={:#x} rust={:#x}: differences in {:?}", this, r, n, first_differences(&mo, &mr)));
    r
}

// ---------- batch 357: freeing a list, walking it backwards and unlinking a node (main.cpp) ----------

/// Frees every node of a linked list, from the head: each node's item copy (`LLIST_NODE::~LLIST_NODE`) and the node
/// (`operator delete`), the head moving to the next one each time. The count, the tail and the cursor are left as they
/// were (the list is going away); the head ends null.
/// Original: `LLIST::~LLIST` (0x68d040, main.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn llist_free_nodes(this: usize) {
    let list = Llist(this);
    while list.head() != 0 {
        let node = list.head();
        let next = LlistNode(node).next();
        exe::drop_llist_node(node);
        exe::crt_operator_delete(node);
        list.set_head(next);
    }
}

/// Returns the item of the cursor node and moves the cursor to the previous node; with no cursor, 0 (the cursor stays
/// null).
/// Original: `LLIST::get_prev` (0x68d1d0, main.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn llist_prev_item(this: usize) -> u32 {
    let list = Llist(this);
    let node = LlistNode(list.cursor());
    if node.is_null() {
        return 0;
    }
    covered!("sx13_2 step back");
    list.set_cursor(node.prev()); // sx13_2: the cursor goes back
    node.data() as u32
}

/// Unlinks a given node from the list and frees it: the head (when it is the head) or the previous node's next link
/// skips it, the tail (when it is the tail) or the next node's previous link skips it, the count goes down by one, a
/// cursor on it moves to its next node, and the item copy and the node are freed. Returns 1.
/// Original: `LLIST::remove_node` (0x68d280, main.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn llist_unlink(this: usize, node: usize) -> u32 {
    let list = Llist(this);
    let n = LlistNode(node);
    if node == list.head() {
        list.set_head(n.next());
    } else {
        LlistNode(n.prev()).set_next(n.next());
    }
    if node == list.tail() {
        covered!("sx13_2 tail unlinked");
        list.set_tail(n.prev()); // sx13_2: the tail goes back
    } else {
        LlistNode(n.next()).set_prev(n.prev());
    }
    let cursor = list.cursor();
    list.set_count(list.count().wrapping_sub(1));
    if node == cursor {
        list.set_cursor(LlistNode(cursor).next());
    }
    if node != 0 {
        exe::drop_llist_node(node);
        exe::crt_operator_delete(node);
    }
    1
}

/// Comparer for `llist_free_nodes`: only the original (it frees the nodes); the head ends null and the count, the tail
/// and the cursor are untouched.
pub(crate) unsafe extern "thiscall" fn compare_llist_free_nodes(this: usize) {
    let list = Llist(this);
    let (count, tail, cursor) = (list.count(), list.tail(), list.cursor());
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_LLIST_FREE_NODES)(this);
    let ok = list.head() == 0 && list.count() == count && list.tail() == tail && list.cursor() == cursor;
    SCOREBOARD.record(ok, || format!("llist_free_nodes({:#x}): header {:x?}", this, core::ptr::read_unaligned(this as *const [u8; 14])));
}

/// Comparer for `llist_prev_item`: the cursor is saved and restored around each side (the game calls it very often).
pub(crate) unsafe extern "thiscall" fn compare_llist_prev_item(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_LLIST_PREV_ITEM);
    let list = Llist(this);
    let before = list.cursor();
    let r = o(this);
    let after = list.cursor();
    list.set_cursor(before);
    let v = llist_prev_item(this);
    let after_r = list.cursor();
    list.set_cursor(after);
    SCOREBOARD.record(after == after_r && r == v, || format!("llist_prev_item({:#x}) original={:#x} cursor {:#x} rust={:#x} cursor {:#x}", this, r, after, v, after_r));
    r
}

/// Comparer for `llist_unlink`: only the original (it frees the node), checked against the plan read before: the count
/// down by one, the head, the tail and the cursor, and the neighbours' links.
pub(crate) unsafe extern "thiscall" fn compare_llist_unlink(this: usize, node: usize) -> u32 {
    let list = Llist(this);
    let n = LlistNode(node);
    let before: [u8; 14] = core::ptr::read_unaligned(this as *const [u8; 14]);
    let (next, prev) = (n.next(), n.prev());
    let (count, head, tail, cursor) = (list.count(), list.head(), list.tail(), list.cursor());
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_LLIST_UNLINK)(this, node);
    let ok = r == 1
        && list.count() == count.wrapping_sub(1)
        && list.head() == if node == head { next } else { head }
        && list.tail() == if node == tail { prev } else { tail }
        && list.cursor() == if node == cursor { next } else { cursor }
        && (node == head || LlistNode(prev).next() == next)
        && (node == tail || LlistNode(next).prev() == prev);
    SCOREBOARD.record(ok, || format!("llist_unlink({:#x}, node {:#x}) returned {}: header {:x?} -> {:x?}", this, node, r, before,
        core::ptr::read_unaligned(this as *const [u8; 14])));
    r
}

// ---------- batch 357: copying a linked list (main.cpp) ----------

/// Empties the list (as `LLIST::clear`) and appends a copy of every item of the source list, in order
/// (`LLIST::add_tail` with the source node's size). The source is walked with its own cursor, which starts at its head
/// and moves on before each append; the copy stops at the end or at a node with a null item, where the source cursor
/// stays.
/// Original: `LLIST::copy_from` (0x68d2f0, main.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn llist_assign(this: usize, source: usize) {
    manager_manager_clear(this);
    let src = Llist(source);
    src.set_cursor(src.head()); // sx13_3: from the source's head
    loop {
        let node = LlistNode(src.cursor());
        if node.is_null() || node.data() == 0 {
            break;
        }
        covered!("sx13_3 item copied");
        src.set_cursor(node.next());
        // the original pushes the size as a word (the high half is stale); add_tail reads the word only
        exe::llist_add_tail(this, node.data() as u32 as usize, node.data_size() as u16 as u32);
    }
}

/// One item of a list as `llist_assign` copies it: the bytes of the node's item.
unsafe fn llist_item_bytes(node: LlistNode) -> Vec<u8> {
    let n = node.data_size() as i32;
    if n <= 0 {
        return Vec::new();
    }
    core::slice::from_raw_parts(node.data() as u32 as *const u8, n as usize).to_vec()
}

/// Comparer for `llist_assign`: only the original (it frees and allocates nodes), checked against the plan read from the
/// source before: the same items in the same order (bytes and sizes), the tail on the last node, the cursor of the copy
/// null and the source cursor where the walk stopped.
pub(crate) unsafe extern "thiscall" fn compare_llist_assign(this: usize, source: usize) {
    let src = Llist(source);
    let mut items = Vec::new();
    let mut stop = src.head();
    while stop != 0 && LlistNode(stop).data() != 0 {
        items.push((LlistNode(stop).data_size(), llist_item_bytes(LlistNode(stop))));
        stop = LlistNode(stop).next();
    }
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_LLIST_ASSIGN)(this, source);
    let list = Llist(this);
    let mut copied = Vec::new();
    let (mut node, mut last) = (list.head(), 0);
    while node != 0 && copied.len() <= items.len() {
        copied.push((LlistNode(node).data_size(), llist_item_bytes(LlistNode(node))));
        last = node;
        node = LlistNode(node).next();
    }
    let ok = this == source
        || (copied == items && list.count() as usize == items.len() && list.tail() == last && list.cursor() == 0 && src.cursor() == stop);
    SCOREBOARD.record(ok, || format!("llist_assign({:#x} <- {:#x}): {} items expected, {} copied (count {}), source cursor {:#x} (expected {:#x})",
        this, source, items.len(), copied.len(), list.count(), src.cursor(), stop));
}

// ---------- batch 357: the news of a postponed or abandoned match (weather.cpp) ----------

/// Posts the news item of kind `kind` about a league match the weather (or the floodlights) stopped: nothing for a null
/// fixture or before the news date (`G_GAME_START_DATE`: the year unsigned, then the day signed). The local news item
/// holds the home club's id (slot 0), the away club's (1), the competition's (2) and the reason bits (3, the signed
/// byte), and goes to the managers of the home club and then of the away club.
pub(crate) unsafe fn post_weather_news(kind: u32, fixture: usize, reason: u32) {
    let game = Fixture(fixture);
    if game.is_null() {
        return;
    }
    let day = read_i16(G_GAME_START_DATE);
    let year = read_u16(G_GAME_START_DATE_YEAR);
    let today_year = read_u16(G_CURRENT_DATE_YEAR);
    if year > today_year || (year == today_year && day > read_i16(G_CURRENT_DATE)) {
        return;
    }
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, kind, 0);
    exe::newsitem_set_slot(n, 0, read_u32(game.home_club().addr())); // the record's id (+0)
    exe::newsitem_set_slot(n, 1, read_u32(game.away_club().addr()));
    exe::newsitem_set_slot(n, 2, read_u32(game.competition().addr()));
    exe::newsitem_set_slot(n, 3, reason as i8 as i32 as u32);
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, game.home_club());
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, game.away_club()); // sx22_1: both managers
}

/// Posts the news that a league match was postponed (kind 2), for the managers of both clubs, from the match day's
/// set-up (`set_up_the_day`) when `Weather::check_postponement` stops the match: `post_weather_news`.
/// Original: `Weather::post_postponed_news` (0x923cc0, weather.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn post_postponed_news(_this: usize, fixture: usize, reason: u32) {
    covered!("sx22_1 postponed news");
    post_weather_news(2, fixture, reason);
}

/// Posts the news that a league match was abandoned (kind 0x2a), for the managers of both clubs, from the end of the
/// match day (`close_day_match`): `post_weather_news`.
/// Original: `Weather::post_abandoned_news` (0x924050, weather.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn post_abandoned_news(_this: usize, fixture: usize, reason: u32) {
    covered!("sx22_1 abandoned news");
    post_weather_news(0x2a, fixture, reason);
}

/// The clubs and the competition of a weather news item from its slots 0 (home club id), 1 (away) and 2 (competition).
unsafe fn weather_news_parties(home: u32, away: u32, comp: u32) -> (Club, Club, usize) {
    let competition = read_usize(G_CLUB_COMP_TABLE).wrapping_add((comp as usize).wrapping_mul(0x6b)); // 107-byte records
    (club_at(home as i32 as isize), club_at(away as i32 as isize), competition)
}

/// A gender byte of a name as the language table's `{}` reads it (sign-extended).
unsafe fn weather_news_gender(at: usize) -> u32 {
    read_i8(at) as i32 as u32
}

/// The headline of a weather news item ("<home> vs <away> <league> match postponed/abandoned", `format`): the clubs'
/// short names and the competition's name, each with its gender byte, into the shared buffer and then the text. The
/// headline links nothing.
pub(crate) unsafe fn weather_news_headline(news: usize, out: usize, format: usize) {
    let s: [u32; 3] = awol_news_slots(news);
    let (home, away, comp) = weather_news_parties(s[0], s[1], s[2]);
    let (h, a) = (home.addr(), away.addr());
    let (hg, ag, cg) = (weather_news_gender(h + club::SHORT_GENDER_NAME), weather_news_gender(a + club::SHORT_GENDER_NAME),
        weather_news_gender(comp + competition::GENDER_NAME));
    news_text_format()(NEWS_TEXT_BUFFER, format, hg, hg, ag, ag, cg, cg, h + club::SHORT_NAME, a + club::SHORT_NAME, comp + competition::NAME);
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
}

/// The body of a weather news item: with a `format` ("The <league> match between <home> and <away> has been ..."), the
/// competition's and the clubs' long names with their gender bytes into the shared buffer; the text takes the buffer
/// (without a format, whatever it last held) and links the home club and the away club (long names).
pub(crate) unsafe fn weather_news_body(s: [u32; 4], out: usize, format: Option<usize>) {
    let (home, away, comp) = weather_news_parties(s[0], s[1], s[2]);
    let (h, a) = (home.addr(), away.addr());
    if let Some(f) = format {
        let (cg, hg, ag) = (weather_news_gender(comp + competition::GENDER_NAME), weather_news_gender(h + club::GENDER_NAME),
            weather_news_gender(a + club::GENDER_NAME));
        news_text_format()(NEWS_TEXT_BUFFER, f, cg, cg, hg, hg, ag, ag, comp + competition::NAME, h + club::NAME, a + club::NAME);
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    exe::text_add_link(out, (h + club::NAME) as *const u8, 0x7d5, home);
    exe::text_add_link(out, (a + club::NAME) as *const u8, 0x7d5, away);
}

/// Writes the headline or the body of the postponed match news (slots: 0 home club, 1 away club, 2 competition, 3 the
/// reason bits).
///
/// The headline: "<home> vs <away> <league> match postponed". The body by the reason, in this order: 4 "has been
/// postponed due to bad weather", 8 "due to a water-logged pitch", 0x10 "due to flood-light failure"; then the links of
/// both clubs.
/// Defect of the original: with none of the three bits the body formats nothing, so the text is whatever the shared
/// buffer 0xde1f64 last held.
/// Original: `weather_write_postponed_news_text` (0x923dd0, weather.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_postponed_news_text(_this: usize, news: usize, full: u32, out: usize) {
    if full == 0 {
        weather_news_headline(news, out, 0xad5220); // sx22_1: "<home> vs <away> <league> match postponed"
        return;
    }
    let s: [u32; 4] = awol_news_slots(news);
    let format = if s[3] & 4 != 0 {
        Some(0xad5164) // bad weather
    } else if s[3] & 8 != 0 {
        Some(0xad50a0) // water-logged pitch
    } else if s[3] & 0x10 != 0 {
        Some(0xad4fdc) // flood-light failure
    } else {
        covered!("sx22_1 postponed body without a reason");
        None
    };
    weather_news_body(s, out, format);
}

/// Comparer for `post_postponed_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_post_postponed_news(this: usize, fixture: usize, reason: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_POST_POSTPONED_NEWS)(this, fixture, reason)
}

/// Comparer for `write_postponed_news_text`: side by side into two Texts (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_postponed_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_POSTPONED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_postponed_news_text(this, news, full, t),
        || format!("write_postponed_news_text(news {:#x}, full {})", news, full));
}

/// Comparer for `post_abandoned_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_post_abandoned_news(this: usize, fixture: usize, reason: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_POST_ABANDONED_NEWS)(this, fixture, reason)
}

// ---------- batch 357: the abandoned match news text and freeing the weather tables (weather.cpp) ----------

/// Writes the headline or the body of the abandoned match news (slots: 0 home club, 1 away club, 2 competition, 3 the
/// reason bits).
///
/// The headline: "<home> vs <away> <league> match abandoned". The body by the reason, in this order: 0x10 "has been
/// abandoned due to floodlight failure during the match", 4 "was abandoned due to excessive snowfall", 8 "due to a
/// water-logged condition of the pitch", otherwise "was abandoned and will be replayed at a later date"; then the links
/// of both clubs (`weather_news_body`).
/// Original: `weather_write_abandoned_news_text` (0x924160, weather.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_abandoned_news_text(_this: usize, news: usize, full: u32, out: usize) {
    if full == 0 {
        weather_news_headline(news, out, 0xad55f4); // "<home> vs <away> <league> match abandoned"
        return;
    }
    covered!("sx22_2 abandoned body");
    let s: [u32; 4] = awol_news_slots(news);
    let format = if s[3] & 0x10 != 0 {
        0xad5520 // floodlight failure
    } else if s[3] & 4 != 0 {
        0xad544c // snowfall
    } else if s[3] & 8 != 0 {
        0xad5378 // water-logged pitch
    } else {
        0xad52b0 // replayed at a later date
    };
    weather_news_body(s, out, Some(format)); // sx22_2: the body by the reason
}

/// Frees the weather's two tables (+0 and +4, each with the C runtime's `free` when not null) and clears both pointers.
/// Original: `Weather::~Weather` (0x9227d0, weather.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn weather_free_tables(this: usize) {
    for table in [this, this + 4] {
        let p = read_usize(table);
        if p != 0 {
            exe::crt_free(p);
            write_usize(table, 0);
        }
    }
}

/// Comparer for `write_abandoned_news_text`: side by side into two Texts (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_abandoned_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_ABANDONED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_abandoned_news_text(this, news, full, t),
        || format!("write_abandoned_news_text(news {:#x}, full {})", news, full));
}

/// Comparer for `weather_free_tables`: only the original (it frees); both pointers end null.
pub(crate) unsafe extern "thiscall" fn compare_weather_free_tables(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WEATHER_FREE_TABLES)(this);
    SCOREBOARD.record(read_usize(this) == 0 && read_usize(this + 4) == 0,
        || format!("weather_free_tables({:#x}): tables {:#x} {:#x}", this, read_usize(this), read_usize(this + 4)));
}

// ---------- sbA_1: the daily finance pass (fin_prm.cpp, finance.CPP) ----------

/// The size of a club's finance record in the finance table (`[G_FINANCE_TABLE]`, one per club, by club id).
pub(crate) const FINANCE_SIZE: usize = 0x167;

/// The club's finance record in the finance table `this`: the k-th one, in club order.
unsafe fn finance_at(this: usize, k: usize) -> Finance {
    Finance(read_usize(this).wrapping_add(k.wrapping_mul(FINANCE_SIZE)))
}

/// Subtracts `v` from the i64 balance at `finance::BALANCE` (the amount sign-extended).
unsafe fn sub_i32_from_balance(fin: Finance, v: i32) {
    add_i32_to_balance(fin.addr(), v.wrapping_neg());
}

/// Whether the finance pass runs a club's books: it has a division and a nation, and in a nation with its league
/// selected the division is not the lower division key (`KEY_CLUB_COMP_A_LOWER_DIVISION`); in a nation without it, the
/// club's reputation is at least 5000.
unsafe fn club_has_finances(club: Club) -> bool {
    let division = club.division();
    let nation = club.nation();
    if division.is_null() || nation.is_null() {
        return false;
    }
    if nation.league_selected() != 0 {
        read_i32(division.addr()) != read_i32(KEY_CLUB_COMP_A_LOWER_DIVISION)
    } else {
        club.reputation() >= 5000
    }
}

/// Runs the daily finance pass of every club.
///
/// Nothing before the game start date (`G_GAME_START_DATE`). On 16/05/2004 Brighton (key 0x9d025c) moves to
/// Falmer and Everton (`G_KEY_CLUB_EVERTON`) to the Kings Dock (`finance_move_to_new_stadium`). Then, club by club up
/// to the first national team: a club whose books do not run (`club_has_finances`) but has a nation gets its balance
/// clamped by the professional status (`finance_clamp_balance`); one whose books run pays the week on Sundays (weekday
/// 6, `finance_weekly_pass`). On the last day of a month every club with books runs the month end
/// (`finance_month_end`) and the whole pass ends at the first national team; on the other days the clubs in crisis or
/// in administration run their finance events (`finance_daily_events`).
/// Defect of the original: on 16/05/2004 the Kings Dock move looks for Southampton's fixtures (`[0x9d0260]`), not
/// Everton's, so Everton's home fixtures keep the old ground.
/// Original: `FinanceTable::daily_update` (0x59b9c0, fin_prm.cpp (finance.CPP), thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn finance_daily_update(this: usize, today: usize) {
    let (start_day, start_year) = (read_i16(G_GAME_START_DATE), read_u16(G_GAME_START_DATE + 2));
    let (day, year) = (read_i16(today), read_u16(today + 2));
    if start_year > year || (start_year == year && start_day > day) {
        return;
    }
    let mut moving_day = [0u16; 4];
    let d = exe::date_date_549f70(&mut moving_day, 16, 5, 2004, u32::MAX);
    if read_u16(d + 2) == year && read_i16(d) == day {
        finance_stadium_moves(today);
    }
    for k in 0..read_i32(G_CLUB_COUNT).max(0) as usize {
        let club = club_at(k as isize);
        if club.nation().is_null() {
            continue;
        }
        if exe::database_is_national_team(club) != 0 {
            break;
        }
        let fin = finance_at(this, k);
        if !club_has_finances(club) {
            finance_clamp_balance(club, fin);
        } else if exe::date_get_weekday(today) as u16 == 6 {
            finance_weekly_pass(this, club, fin);
        }
    }
    let mut tomorrow = [0u16; 4];
    let next = exe::date_add_days(today, &mut tomorrow as *mut [u16; 4] as usize, 1);
    let month_end = exe::date_get_month(today) != exe::date_get_month(next);
    for k in 0..read_i32(G_CLUB_COUNT).max(0) as usize {
        let club = club_at(k as isize);
        if exe::database_is_national_team(club) != 0 {
            return;
        }
        if !club_has_finances(club) {
            continue;
        }
        if month_end {
            finance_month_end(this, club, finance_at(this, k));
        } else {
            finance_daily_events(this, club, finance_at(this, k));
        }
    }
}

/// The two stadium moves of 16/05/2004: Brighton to the first stadium named "Falmer" (6 letters) and Everton to the
/// first not yet built (`stadium::CAPACITY` below -10000) named "Kings Do" (8 letters), each only when the key club
/// exists and is not there already.
unsafe fn finance_stadium_moves(today: usize) {
    let brighton = read_i32(0x9d025c); // the Brighton and Hove Albion key
    let everton = read_i32(G_KEY_CLUB_EVERTON);
    if brighton == -1 || everton == -1 {
        return;
    }
    let (count, stadiums) = (read_i32(G_STADIUM_COUNT), read_usize(G_STADIUM_TABLE));
    let stadium_at = |k: i32| Stadium(stadiums.wrapping_add((k as usize).wrapping_mul(stadium::SIZE)));
    let falmer = (0..count).find(|&k| exe::crt_strncmp(stadium_at(k).addr() + stadium::NAME, 0x9c87c8, 6) == 0); // "Falmer"
    if let Some(k) = falmer {
        let club = club_at(brighton as isize);
        if read_i32(club.stadium().addr()) != k {
            club.set_own_stadium(1);
            club.set_stadium(stadium_at(k));
            // (reputation above, attendance added, minimum attendance)
            finance_move_to_new_stadium(club, [(3000, 2750, 12500), (1500, 1750, 7500), (i16::MIN as i32, 1250, 5750)], 3750, 30000, brighton, today);
        }
    }
    let kings_dock = (0..count).find(|&k| stadium_at(k).capacity() < -10000 && exe::crt_strncmp(stadium_at(k).addr() + stadium::NAME, 0x9c87bc, 8) == 0); // "Kings Dock"
    if let Some(k) = kings_dock {
        let club = club_at(everton as isize);
        let old = club.stadium();
        if read_i32(old.addr()) != k {
            club.set_own_stadium(1);
            old.set_capacity(old.capacity().wrapping_neg());
            let new = stadium_at(k);
            club.set_stadium(new);
            if new.capacity() < 0 {
                new.set_capacity(new.capacity().wrapping_neg());
            }
            // the defect: the fixtures searched are Southampton's (`[0x9d0260]`)
            finance_move_to_new_stadium(club, [(6750, 7500, 35000), (5250, 5000, 22500), (i16::MIN as i32, 2750, 17750)], 4250, 55000, read_i32(0x9d0260), today);
        }
    }
}

/// After a club moved to a new stadium: its attendance grows by the first reputation step it passes (at least that
/// step's minimum), the minimum and maximum attendances are set, the manager gets the news 0x177f (slots: 0 the club,
/// 1 the stadium's city, 2 the stadium) and the home fixtures of `fixtures_club` from today to day 200 of next year
/// move to the new stadium (`FIXTURE_MANAGER::remove_fixture`, stadium and its id, `add_fixture` with 1).
unsafe fn finance_move_to_new_stadium(club: Club, steps: [(i32, i32, i32); 3], min: i32, max: i32, fixtures_club: i32, today: usize) {
    let rep = club.reputation() as i32;
    let &(_, add, floor) = steps.iter().find(|s| rep > s.0).unwrap_or(&steps[2]);
    club.set_attendance(club.attendance().wrapping_add(add).max(floor));
    club.set_min_attendance(min);
    club.set_max_attendance(max);
    let stadium = club.stadium();
    let mut item = [0u8; NEWS_NEWS_ITEM_SIZE + 1];
    let it = item.as_mut_ptr() as usize;
    exe::new_newsitem(it, 0x177f, 0);
    exe::newsitem_set_slot(it, 0, read_u32(club.addr()));
    exe::newsitem_set_slot(it, 1, read_u32(stadium.city()));
    exe::newsitem_set_slot(it, 2, read_u32(stadium.addr()));
    exe::news_send_to_club_manager(read_usize(G_NEWS), it, club);
    let mut list = [0u8; 0x10];
    let l = list.as_mut_ptr() as usize;
    exe::new_llist(l);
    let (day, year) = (read_u16(today) as u32, read_u16(today + 2) as u32);
    // simplification: the original pushes day and year with whatever its registers held above the low word
    exe::fixture_manager_find_fixtures(read_usize(G_FIXTURE_MANAGER), day, year, 200, year + 1, fixtures_club as u32, l, u32::MAX, (-2i32) as u32, u32::MAX);
    write_u32(l + llist::CURSOR, read_u32(l + llist::HEAD));
    loop {
        let f = exe::llist_get_next(l);
        if f == 0 {
            break;
        }
        if read_usize(f + fixture::HOME_CLUB) == club.addr() {
            exe::fixture_manager_remove_fixture(read_usize(G_FIXTURE_MANAGER), f);
            write_usize(f + fixture::STADIUM, club.stadium().addr());
            write_i32(f + fixture::STADIUM_ID, read_i32(club.stadium().addr()));
            exe::fixture_manager_add_fixture(read_usize(G_FIXTURE_MANAGER), f, 1);
        }
    }
    exe::drop_llist(l);
}

/// The balance of a club whose books do not run is kept in a band by its professional status
/// (`club::PROFESSIONAL_STATUS`): 2, ±250000 with a reputation above 2500, else ±25000; 3, from -10000 to 2500; any
/// other, ±2250000, but past either end a random(5) of 0 swaps it to the other side (175000 below, -175000 above).
unsafe fn finance_clamp_balance(club: Club, fin: Finance) {
    let b = read_i64(fin.addr() + finance::BALANCE);
    let set = |v: i64| write_i64(fin.addr() + finance::BALANCE, v);
    match club.professional_status() as i8 {
        2 => {
            let band = if club.reputation() > 2500 { 250_000 } else { 25_000 };
            if b < -band {
                set(-band);
            } else if b > band {
                set(band);
            }
        }
        3 => {
            if b < -10_000 {
                set(-10_000);
            } else if b > 2500 {
                set(2500);
            }
        }
        _ => {
            if b < -2_250_000 {
                covered!("sbA_1 balance below the band");
                set(if exe::utils_random(5) != 0 { -2_250_000 } else { 175_000 });
            } else if b > 2_250_000 {
                set(if exe::utils_random(5) != 0 { 2_250_000 } else { -175_000 });
            }
        }
    }
}

/// Sunday's books of a club: the wage bill is recalculated (`Finance::update_wage_bill`) and paid (season and month
/// wages, out of the balance); the weekly merchandising comes in; while the season is still to start
/// (`finance_get_days_to_season_start`) season tickets are sold with the days passed, else the tickets sold and the
/// sales step go back to 0.
unsafe fn finance_weekly_pass(this: usize, club: Club, fin: Finance) {
    update_wage_bill(fin.addr());
    let wages = fin.wage_bill();
    add_to_i32(fin.addr() + finance::SEASON_WAGES, wages);
    add_to_i32(fin.addr() + finance::MONTH_WAGES, wages);
    sub_i32_from_balance(fin, wages);
    add_weekly_merchandising_income(this, club.addr());
    // simplification: the original leaves its local unset (finance_get_days_to_season_start always writes it)
    let mut passed = 0u32;
    if finance_get_days_to_season_start(this, club.addr(), &mut passed) != 0 {
        sell_season_tickets(fin.addr(), passed as i32);
    } else {
        fin.set_season_tickets_sold(0);
        fin.set_season_ticket_step(0);
    }
}

/// The month end of a club with books, in order: the players' unrest of a club in crisis
/// (`finance_crisis_unrest`), the stadium's covered stands and undersoil heating, the training ground, the gate
/// receipts of a club in a division without a competition object, the bank interest (`finance_bank_interest`), the
/// board's other costs and the sponsorship (`finance_other_costs_and_sponsors`), the plc's other income, the ground
/// maintenance (`finance_ground_maintenance`), the finance events of the month (`FinanceTable::process_club_finance_events`
/// with 1) and the month rollover: the month block (`finance::MONTH_PLAYERS_BOUGHT`, 0x50 bytes) is copied to last
/// month's (+0x20) and zeroed.
unsafe fn finance_month_end(this: usize, club: Club, fin: Finance) {
    let mut b_team: u32 = 0;
    if exe::club_get_linked_b_team(club, &mut b_team, 1) != 0 && b_team == 0 {
        return;
    }
    let rep = club.reputation() as i32;
    if get_wealth_band(fin.addr()) == 0xfe && exe::utils_random(rep) > exe::utils_random(20000) {
        finance_crisis_unrest(club);
    }
    let stadium = club.stadium();
    if !stadium.is_null() {
        let mut cost = if stadium.covered() != 0 { 12500 } else { 0 };
        if stadium.under_soil_heating() != 0 {
            cost += if rep > 4500 { 12500 } else { 7500 };
        }
        if cost != 0 {
            finance_add_ground_cost(fin, cost);
        }
    }
    let t = club.training() as i32;
    let training = if t < 6 {
        t.wrapping_mul(400)
    } else if t < 16 {
        (t - 2).wrapping_mul(1000)
    } else if t >= 20 && rep >= 6250 {
        40000
    } else {
        (t - 12).wrapping_mul(4000)
    };
    finance_add_ground_cost(fin, training);
    let division_id = read_i32(club.division().addr()) as usize;
    if read_usize(read_usize(G_COMP_OBJECT_TABLE) + division_id * 4) == 0 {
        let v = ftol(rep.wrapping_mul(club.attendance()) as f64 * read_f64(rdata::F64_0_005));
        add_to_i32(fin.addr() + finance::SEASON_GATE_RECEIPTS, v);
        add_to_i32(fin.addr() + finance::MONTH_GATE_RECEIPTS, v);
        add_i32_to_balance(fin.addr(), v);
    }
    finance_bank_interest(club, fin);
    finance_other_costs_and_sponsors(club, fin);
    if club.plc() != 0 {
        let x = (exe::utils_random(100) + 1) as f64 * read_f64(rdata::F64_0_01) + read_f64(rdata::F64_0_75);
        let v = finance_reputation_income(rep, x, 5000);
        add_to_i32(fin.addr() + finance::MONTH_OTHER_INCOME, v);
        add_to_i32(fin.addr() + finance::SEASON_OTHER_INCOME, v);
        add_i32_to_balance(fin.addr(), v);
    }
    finance_ground_maintenance(club, fin);
    process_club_finance_events(this, club.addr(), 1);
    let block = fin.addr() + finance::MONTH_PLAYERS_BOUGHT;
    core::ptr::copy(block as *const u8, (fin.addr() + 0x20) as *mut u8, 0x50); // +0x20: last month's block
    core::ptr::write_bytes(block as *mut u8, 0, 0x50);
}

/// A ground cost: added to the season's and the month's ground costs and taken from the balance.
unsafe fn finance_add_ground_cost(fin: Finance, v: i32) {
    add_to_i32(fin.addr() + finance::SEASON_GROUND_COSTS, v);
    add_to_i32(fin.addr() + finance::MONTH_GROUND_COSTS, v);
    sub_i32_from_balance(fin, v);
}

/// An income by the reputation and a factor `x`: with the reputation above `above`, reputation × x; else
/// x × (reputation² × 0.0002 + 50), truncated.
unsafe fn finance_reputation_income(rep: i32, x: f64, above: i32) -> i32 {
    if rep > above {
        ftol(rep as f64 * x)
    } else {
        let r = rep as f64;
        ftol(x * (r * r * read_f64(rdata::F64_0_0002) + read_f64(rdata::F64_50)))
    }
}

/// The unrest of a club in crisis (wealth band -2, won by random(reputation) over random(20000)): the media post the
/// financial trouble news and each of the 50 squad slots whose player, under contract with the club, is not on loan
/// (`contract::SQUAD_STATUS` high nibble 0x70) nor listed may ask to leave: the weight starts at 10 (15 under 21, 13
/// under 24, 11 over 32; from 24 to 32, 5 for a first team, rotation or backup player of reputation above 3250 under
/// 4750 or under the club's), + 21 - loyalty and, when the manager dislikes him, + 20 - professionalism, with ambition
/// above 15; + loyalty × -0.5 when the manager favours him; - 3 with reputation above 5750 and ambition under 10;
/// - pressure (all in 16 bits); random(weight) over random(20) sets the contract's event flag 0x400000.
unsafe fn finance_crisis_unrest(club: Club) {
    post_financial_trouble_news(read_usize(G_MEDIA), club.addr());
    for i in 0..50 {
        let player = Staff(club.squad(i));
        if player.is_null() || player.player().is_null() {
            continue;
        }
        let contract = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), player, club));
        if contract.is_null() || contract.squad_status() & 0xf0 == 0x70 || exe::staff_is_transfer_listed_or_requested(player, club) != 0 {
            continue;
        }
        let age = read_i8(player.addr() + staff::AGE); // the original reads one byte
        let reputation = player.player().current_reputation();
        let mut w: i16 = if age < 21 {
            15
        } else if age < 24 {
            13
        } else if age > 32 {
            11
        } else if matches!(contract.squad_status() & 0xf0, 0x10 | 0x20 | 0x30) && reputation > 3250 && (reputation < 4750 || reputation < club.reputation()) {
            5
        } else {
            10
        };
        let manager = read_usize(club.addr() + club::MANAGER);
        if player.ambition() > 15 {
            w = w.wrapping_add(21 - player.loyalty() as i16);
            if exe::staff_is_disliked_by(manager, player) != 0 {
                w = w.wrapping_add(20 - player.professionalism() as i16);
            }
        }
        if exe::staff_is_favoured_by(manager, player) != 0 {
            w = w.wrapping_add(ftol(player.loyalty() as f64 * read_f64(rdata::F64_NEG_0_5)) as i16);
        }
        if reputation > 5750 && player.ambition() < 10 {
            w = w.wrapping_sub(3);
        }
        w = w.wrapping_sub(player.pressure() as i16);
        if exe::utils_random(w as i32) > exe::utils_random(20) {
            covered!("sbA_1 crisis unrest");
            exe::staff_contract_apply_event_flags(contract, 0x400000, 0);
        }
    }
}

/// The month's bank interest: a positive balance earns 0.25% (into +0xb0 and +0x150, the interest received); a
/// negative one or 0 pays 1.2% above -1000 × reputation, 1.8% above -2500 × reputation, else 2.4% (into +0x84 and
/// +0x124, the interest paid), truncated.
unsafe fn finance_bank_interest(club: Club, fin: Finance) {
    let b = read_i64(fin.addr() + finance::BALANCE);
    if b > 0 {
        let v = ftol(b as f64 * read_f64(rdata::F64_0_0025));
        add_to_i32(fin.addr() + 0x150, v); // season interest received
        add_to_i32(fin.addr() + 0xb0, v); // month interest received
        add_i32_to_balance(fin.addr(), v);
        return;
    }
    let rep = club.reputation() as i32;
    let rate = if b > rep.wrapping_mul(-1000) as i64 {
        0x96a718 // 0.012
    } else if b > rep.wrapping_mul(-2500) as i64 {
        0x96a710 // 0.018
    } else {
        0x96a708 // 0.024
    };
    let v = ftol(-(b as f64 * read_f64(rate)));
    add_to_i32(fin.addr() + 0x84, v); // month interest paid
    add_to_i32(fin.addr() + 0x124, v); // season interest paid
    sub_i32_from_balance(fin, v);
}

/// The board's other costs and the sponsorship of the month. A factor f (f32) = random(n) + 1, × 0.01 + 1.5, with n =
/// (31 - the chairman's business) × 10 (150 without a chairman with a non-player record), doubled when random(business
/// + 1) (random(11)) is 0: the costs are (reputation + 125) × f for a professional club (status 1), else (reputation +
/// 50) × f × 0.25, into the month's and season's other costs (+0x80, +0x120), out of the balance. Then x = random(m) +
/// 1, × 0.01 + 1.5, with m = business × 10 (100): the sponsorship is (reputation + 50) × x for a professional club of
/// reputation 5000 or more, else x × (reputation² × 0.0002 + 50), into +0xa4 and +0x144, onto the balance.
unsafe fn finance_other_costs_and_sponsors(club: Club, fin: Finance) {
    let rep = club.reputation() as i32;
    let chairman = club.chairman();
    let business = if !chairman.is_null() && !chairman.non_player().is_null() { Some(chairman.non_player().business() as i8 as i32) } else { None };
    let (n, odds) = match business {
        Some(b) => ((31 - b) * 10, b + 1),
        None => (150, 11),
    };
    let f = ((exe::utils_random(n) + 1) as f64 * read_f64(rdata::F64_0_01) + read_f64(rdata::F64_1_5)) as f32;
    let f = if exe::utils_random(odds) == 0 { f as f64 + f as f64 } else { f as f64 };
    let costs = if club.professional_status() == 1 {
        ftol((rep + 125) as f64 * f)
    } else {
        ftol((rep + 50) as f64 * f * read_f64(rdata::F64_0_25))
    };
    add_to_i32(fin.addr() + finance::MONTH_OTHER_COSTS, costs);
    add_to_i32(fin.addr() + finance::SEASON_OTHER_COSTS, costs);
    sub_i32_from_balance(fin, costs);
    let m = business.map_or(100, |b| b * 10);
    let x = (exe::utils_random(m) + 1) as f64 * read_f64(rdata::F64_0_01) + read_f64(rdata::F64_1_5);
    let sponsors = if club.professional_status() == 1 && rep >= 5000 {
        ftol((rep + 50) as f64 * x)
    } else {
        finance_reputation_income(rep, x, i32::MAX)
    };
    add_to_i32(fin.addr() + 0xa4, sponsors); // month sponsorship
    add_to_i32(fin.addr() + 0x144, sponsors); // season sponsorship
    add_i32_to_balance(fin.addr(), sponsors);
}

/// The stadium's capacity factor of a professional club that owns its ground, by the financial state
/// (`finance::CRISIS_STATE`) and the capacity steps 70000, 50000, 27500, 21000 and 10000 (0 = None: the capacity as it
/// is).
unsafe fn finance_ground_factor(state: u8, capacity: i32) -> Option<usize> {
    let step = [70000, 50000, 27500, 21000, 10000].iter().position(|&s| capacity > s).unwrap_or(5);
    let row: [usize; 6] = match state {
        0 => [0x96a700, 0x968fa8, 0x96a6f8, 0x96a5a8, 0, 0x96a678], // 1.425 1.375 1.325 1.125 (1) 0.875
        1 => [0x96a6f8, 0x96a6f0, 0x96a6e0, 0x96a6d8, 0x969520, 0x96a6a0], // 1.325 1.275 1.225 0.975 0.85 0.725
        _ => [0x968fa8, 0x96a6f8, 0x96a6f0, 0x968fa0, 0x9689d8, 0x96a6e8], // 1.375 1.325 1.275 1.025 0.9 0.775
    };
    if row[step] == 0 { None } else { Some(row[step]) }
}

/// The month's ground maintenance, x × A truncated, into the month's and season's ground costs, out of the balance.
/// A professional club (status 1): a ground it does not own costs capacity × 1.5, no ground 2500; its own ground the
/// capacity × the factor (`finance_ground_factor`), × 0.8 in Germany (`KEY_NATION_GERMANY`), × 1.35, 1.25, 1.15 or 1.05
/// with reputation above 7250, 5750, 4250 or 1250; x = (random(25) + 1) × 0.01 + 0.75. Any other: a ground it does
/// not own costs its capacity, its own the capacity × 0.45 in crisis (state 1) or × 0.5, no ground 1000; above 750 it
/// becomes 750 - (A - 750) × -0.1 truncated; x = (random(25) + 1) × 0.01 + 0.6.
unsafe fn finance_ground_maintenance(club: Club, fin: Finance) {
    let stadium = club.stadium();
    let rep = club.reputation() as i32;
    let state = fin.crisis_state();
    let (a, base) = if club.professional_status() == 1 {
        let a = if club.own_stadium() == 0 && !stadium.is_null() {
            ftol(stadium.capacity() as f64 * read_f64(rdata::F64_1_5))
        } else if stadium.is_null() {
            2500
        } else {
            let cap = stadium.capacity();
            let mut a = match finance_ground_factor(state, cap) {
                Some(f) => ftol(cap as f64 * read_f64(f)),
                None => cap,
            };
            let nation = club.nation();
            if !nation.is_null() && read_i32(nation.addr()) == read_i32(KEY_NATION_GERMANY) {
                a = ftol(a as f64 * read_f64(rdata::F64_0_8));
            }
            let tier = if rep > 7250 {
                rdata::F64_1_35
            } else if rep > 5750 {
                rdata::F64_1_25
            } else if rep > 4250 {
                rdata::F64_1_15
            } else if rep > 1250 {
                rdata::F64_1_05
            } else {
                0
            };
            if tier != 0 {
                a = ftol(a as f64 * read_f64(tier));
            }
            a
        };
        (a, rdata::F64_0_75)
    } else {
        let mut a = if club.own_stadium() == 0 && !stadium.is_null() {
            stadium.capacity()
        } else if !stadium.is_null() {
            ftol(stadium.capacity() as f64 * read_f64(if state == 1 { rdata::F64_0_45 } else { rdata::F64_0_5 }))
        } else {
            1000
        };
        if a > 750 {
            a = 750 - ftol((a - 750) as f64 * read_f64(rdata::F64_NEG_0_1));
        }
        (a, rdata::F64_0_6)
    };
    let x = (exe::utils_random(25) + 1) as f64 * read_f64(rdata::F64_0_01) + read_f64(base);
    finance_add_ground_cost(fin, ftol(x * a as f64));
}

/// A day that is not a month end: a club in crisis or in administration (`finance::CRISIS_STATE` 1 or 2) runs its
/// finance events, weekly with a chance of 1 in max((11000 - reputation) / 1000, 10)
/// (`FinanceTable::process_club_finance_events`). A club below 4250 of reputation in a division without a competition
/// object (id from 1 to the club competition count - 2) is left out.
unsafe fn finance_daily_events(this: usize, club: Club, fin: Finance) {
    let comps = read_usize(G_COMP_OBJECT_TABLE);
    let id = read_i32(club.division().addr());
    if comps != 0 && id > 0 && id < read_i32(G_CLUB_COMP_COUNT) - 1 && club.reputation() < 4250 && read_usize(comps + id as usize * 4) == 0 {
        return;
    }
    if matches!(fin.crisis_state(), 1 | 2) {
        let n = ((11000 - club.reputation() as i32) / 1000).max(10);
        let week = (exe::utils_random(n) == 0) as u32;
        process_club_finance_events(this, club.addr(), week);
    }
}

/// Comparer for `finance_daily_update`: only the original runs (the pass sends news, fixes contracts and runs every
/// club's finance events). On a month end it checks what no later call undoes: the last club that the month pass
/// reaches has its month block (`finance::MONTH_PLAYERS_BOUGHT`, 0x50 bytes) zeroed.
pub(crate) unsafe extern "thiscall" fn compare_finance_daily_update(this: usize, today: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_FINANCE_DAILY_UPDATE);
    let (start_day, start_year) = (read_i16(G_GAME_START_DATE), read_u16(G_GAME_START_DATE + 2));
    let (day, year) = (read_i16(today), read_u16(today + 2));
    let mut tomorrow = [0u16; 4];
    let next = exe::date_add_days(today, &mut tomorrow as *mut [u16; 4] as usize, 1);
    if start_year > year || (start_year == year && start_day > day) || exe::date_get_month(today) == exe::date_get_month(next) {
        return o(this, today);
    }
    let mut last = None;
    for k in 0..read_i32(G_CLUB_COUNT).max(0) as usize {
        let club = club_at(k as isize);
        if exe::database_is_national_team(club) != 0 {
            break;
        }
        let mut b_team: u32 = 0;
        if club_has_finances(club) && !(exe::club_get_linked_b_team(club, &mut b_team, 1) != 0 && b_team == 0) {
            last = Some(k);
        }
    }
    o(this, today);
    if let Some(k) = last {
        let block = finance_at(this, k).addr() + finance::MONTH_PLAYERS_BOUGHT;
        let zeroed = core::slice::from_raw_parts(block as *const u8, 0x50).iter().all(|&x| x == 0);
        SCOREBOARD.record(zeroed, || format!("finance_daily_update(day {}, year {}) club {}: the month block was not zeroed", day, year, k));
    }
}

// ---------- sbA_2: a club's starting finances, the finance table and the league's ground upgrade (fin_prm.cpp, finance.CPP) ----------

/// `finance_post_ground_upgrade_plans_news(club id, competition, kind)` (0x5a0410, thiscall on the finance table, ret
/// 0xc): the manager's news that the board plans the ground works a competition requires.
const FN_FINANCE_POST_GROUND_UPGRADE_PLANS_NEWS: usize = 0x5a0410;

/// The starting balance of a club by its reputation, from the table at 0x9c8290 (21 doubles, one per 500 of
/// reputation, from -450000 to 27500000): row reputation / 500 - 1, at least 0.
unsafe fn starting_balance_base(reputation: i16) -> f64 {
    let row = ((reputation as i32 / 500) as u8).wrapping_sub(1) as i8;
    read_f64(0x9c8290 + row.max(0) as usize * 8)
}

/// Sets up a club's finance record at the start of the game.
///
/// The club's id goes to `finance::CLUB_ID`; a national team gets a zero balance, highest wage, wage bill and
/// instalments and nothing else. A semi-professional club (status 3) whose division or reserve division has a
/// competition object becomes status 2. The season ticket ratio starts at 0.1. The balance: with cash
/// (`club::CASH`) under 1.5 × reputation², or for Rushden (the name's first 6 letters), the cash + random(cash / 10) -
/// random(cash / 10); otherwise the table by reputation (`starting_balance_base`; 0 without a nation) and, when
/// positive, league standard² / 19 × base × 0.05 / the state of development (from 1 to 3), at most reputation² × 0.5,
/// a third for status 2 and a fifth for status 3; a negative one becomes 50000 on random(2); then + random(B × 0.2) -
/// random(B × 0.2); in South Korea above 250000 the excess is halved. The squeeze counter starts at 10 without an own
/// ground or in wealth band 0, 5 in bands 1 and 2, else 15; the crisis state at 0; every month, last month, season and
/// last season total (+0x20 to +0x160) at 0; the season tickets at 0 with the sales step at 3. The wage ceiling: only
/// in England, Italy and Spain, reputation above 4750 and wealth band 1 or 2: v = 2 × reputation - 4750 (band 2),
/// 2 × reputation - 5250 above 5250 or reputation + 250 (band 1), in 16 bits; a plc (`club::PLC`) gets (v - 1250) × 6
/// under 5750, else v × 8 - 10000 in band 1 or (v - 1250) × 10; any other the same from 750 and 6000; else 0.
/// Without a club: the error box (finance.CPP 0x8e) and the game ends.
/// Original: `Finance::init_for_club` (0x5961d0, fin_prm.cpp (finance.CPP), thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn init_for_club(this: usize, club: usize) {
    let (fin, club) = (Finance(this), Club(club));
    if club.is_null() {
        fatal_error_at(0x9c8784, 0x8e);
    }
    fin.set_club_id(read_usize(club.addr()));
    if exe::database_is_national_team(club) != 0 {
        write_i64(fin.addr() + finance::BALANCE, 0);
        fin.set_highest_wage(0);
        fin.set_wage_bill(0);
        fin.set_instalment_balance(0);
        return;
    }
    let comps = read_usize(G_COMP_OBJECT_TABLE);
    let has_object = |c: Competition| !c.is_null() && comps != 0 && read_usize(comps + read_i32(c.addr()) as usize * 4) != 0;
    if club.professional_status() == 3 && (has_object(club.division()) || has_object(club.reserve_division())) {
        club.set_professional_status(2);
    }
    fin.set_season_ticket_ratio(0.1);
    let balance = starting_balance(fin, club);
    write_i64(fin.addr() + finance::BALANCE, ftol_i64(balance));
    let band = get_wealth_band(fin.addr()) as i8;
    fin.set_squeeze_counter(match band {
        _ if club.own_stadium() == 0 => 10,
        0 => 10,
        1 | 2 => 5,
        _ => 15,
    });
    fin.set_crisis_state(0);
    core::ptr::write_bytes((fin.addr() + 0x20) as *mut u8, 0, 0x140); // last month, month, season and last season totals
    fin.set_season_tickets_sold(0);
    fin.set_season_ticket_step(3);
    fin.set_instalment_balance(0);
    fin.set_wage_ceiling(starting_wage_ceiling(club, band));
}

/// The starting balance (before truncation): see `init_for_club`.
unsafe fn starting_balance(fin: Finance, club: Club) -> f64 {
    let cash = club.cash();
    let rep = club.reputation() as f64;
    let from_cash = |cash: i32| {
        let a = exe::utils_random(cash / 10);
        let b = exe::utils_random(cash / 10);
        b.wrapping_sub(a) as f64 + cash as f64
    };
    if cash != 0 && (cash as f64) < rep * rep * read_f64(rdata::F64_1_5) {
        return from_cash(cash);
    }
    if exe::crt_strncmp(club.addr() + club::NAME, 0x9c877c, 6) == 0 { // "Rushden"
        covered!("sbA_2 Rushden starting balance");
        return from_cash(cash);
    }
    let nation = club.nation();
    let mut b = 0.0;
    if !nation.is_null() {
        b = starting_balance_base(club.reputation());
        if b > 0.0 {
            let n = (nation.state_of_development() as i8 as f64).clamp(read_f64(rdata::F64_1), read_f64(rdata::F64_3));
            let standard = nation.league_standard() as i8 as i32;
            b = (standard.wrapping_mul(standard) as f64 * read_f64(rdata::F64_0_05263157895)) * (b * read_f64(rdata::F64_0_05)) / n;
            let own = club_at(fin.club_id() as isize).reputation() as i32;
            let most = ftol(own.wrapping_mul(own) as f64 * read_f64(rdata::F64_0_5)) as f64;
            if b > most {
                b = most;
            }
            match club.professional_status() as i8 {
                2 => b *= read_f64(rdata::F64_0_3333333333),
                3 => b *= read_f64(rdata::F64_0_2),
                _ => {}
            }
        }
        if b < 0.0 && exe::utils_random(2) != 0 {
            b = 50000.0;
        }
    }
    let spread = ftol(b * read_f64(rdata::F64_0_2));
    let r1 = exe::utils_random(spread);
    let r2 = exe::utils_random(spread);
    let mut v = r1.wrapping_sub(r2) as f64 + b;
    if !nation.is_null() && read_i32(nation.addr()) == read_i32(KEY_NATION_SOUTH_KOREA) && v > read_f64(rdata::F64_250000) {
        covered!("sbA_2 South Korea balance halved");
        let top = read_f64(rdata::F64_250000);
        v = ftol((v - top) * read_f64(rdata::F64_0_5) + top) as f64;
    }
    v
}

/// The starting wage ceiling: see `init_for_club`.
unsafe fn starting_wage_ceiling(club: Club, band: i8) -> i32 {
    let nation = club.nation();
    if nation.is_null() {
        return 0;
    }
    let id = read_i32(nation.addr());
    if id != read_i32(KEY_NATION_ENGLAND) && id != read_i32(KEY_NATION_ITALY) && id != read_i32(KEY_NATION_SPAIN) {
        return 0;
    }
    let rep = club.reputation();
    if rep <= 4750 || !matches!(band, 1 | 2) {
        return 0;
    }
    let v = if band == 2 {
        rep.wrapping_mul(2).wrapping_sub(4750)
    } else if rep > 5250 {
        rep.wrapping_mul(2).wrapping_sub(5250)
    } else {
        rep.wrapping_add(250)
    } as i32;
    let (low, high) = if club.plc() != 0 { (1250, 10000) } else { (750, 6000) };
    if v < 5750 {
        (v - low) * 6
    } else if band == 1 {
        v * 8 - high
    } else {
        (v - low) * 10
    }
}

/// Builds the finance table: after the CD check (`find_game_cd`; the no-CD patch of the running exe is honoured), one
/// finance record per club (`operator new`, the count in front, `FINANCE_SIZE` bytes each); without memory the error
/// box (finance.CPP 0xf1d) and the table stays empty. From a save (`save` not 0) the records are loaded
/// (`FinanceTable::load_from_save`); when that fails, or for a new game, each club's record is set up
/// (`Finance::init_for_club`), in club order. Returns `this`.
/// Original: `FinanceTable::FinanceTable` (0x59a370, fin_prm.cpp (finance.CPP), thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn new_finance_table(this: usize, save: usize) -> usize {
    find_game_cd(0x59a3c3, 0x59a406);
    let count = read_i32(G_CLUB_COUNT);
    let mem = exe::crt_operator_new((count as u32).wrapping_mul(FINANCE_SIZE as u32).wrapping_add(4));
    let mut table = 0;
    if mem != 0 {
        write_i32(mem, count);
        table = mem + 4;
        exe::crt_vector_constructor_iterator(table, FINANCE_SIZE as u32, count as u32, 0x5961c0, FN_SHARED_NOOP_RET0_5A8F60); // Finance::Finance, the empty destructor
    }
    write_usize(this, table);
    if table == 0 {
        show_error_at(0x9c8784, 0xf1d);
        return this;
    }
    if save != 0 && load_from_save(this, save) != 0 {
        return this;
    }
    for k in 0..read_i32(G_CLUB_COUNT).max(0) as usize {
        init_for_club(table + k * FINANCE_SIZE, club_at(k as isize).addr());
    }
    this
}

/// Raises a club's ground to a competition's minimum seats and capacity; returns 1 when done (or nothing to do), 0
/// when not done.
///
/// No national team, no stadium: 0. The seats to add are the minimum seats - the seating (`stadium::SEATING_CAPACITY`),
/// at least 0. An all-seater requirement (minimum seats = minimum capacity) adds also the standing places over the
/// minimum (capacity - seating, when the capacity is above the minimum) and no capacity; otherwise the capacity to add
/// is the minimum capacity - the capacity - the seats, at least 0. Nothing to add: 1. When the seats to add pass the
/// seating, the converted places are the excess, at most the standing places. The cost: (6000 × (seats / 1000 + 1) +
/// seats) × 125 + 75 × converted (16 bits) + 50 × capacity.
/// When optional, a ground above 120000 is not touched (0). The expansion capacity (`stadium::EXPANSION_CAPACITY`)
/// grows to at least capacity + capacity to add + seats. When optional: with a chairman with a non-player record, a
/// cost not under the balance must be under 500000 × his resources (`.resources()`), else his resources grow by 1 (up
/// to 20) and nothing more is done (0); without one, a cost not under the balance and of 1000000 or more is refused on
/// random(5) not 0. Done: the capacity grows by capacity to add + seats and the seating by seats + converted (16 bits); with the chairman, random(resources) = 0 with a cost above the
/// balance and under 500000 × resources makes the board pay it (other income, month and season, and the balance); the
/// cost goes to the month's and season's ground costs and out of the balance; the manager gets the plans news (kind 0
/// when only converting places, else 1), and an all-seater requirement makes the seating the whole capacity. The
/// mandatory way does it without asking.
/// Original: `Finance::upgrade_stadium_for_league` (0x599e00, fin_prm.cpp (finance.CPP), thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn upgrade_stadium_for_league(this: usize, min_seats: i32, min_capacity: i32, comp: u32, optional: u8) -> u8 {
    let fin = Finance(this);
    let club = club_at(fin.club_id() as isize);
    if exe::database_is_national_team(club) != 0 {
        return 0;
    }
    let stadium = club.stadium();
    if stadium.is_null() {
        return 0;
    }
    let seating = stadium.seating_capacity();
    let capacity = stadium.capacity();
    let mut seats = (min_seats - seating).max(0);
    let mut more = 0;
    if min_seats == min_capacity {
        if capacity > min_seats && capacity - seating > 0 {
            seats += capacity - seating;
        }
    } else {
        more = (min_capacity - capacity - seats).max(0);
    }
    if seats == 0 && more == 0 {
        return 1;
    }
    let mut converted = 0;
    if seats > seating && capacity - seating > 0 {
        converted = (seats - seating).min(capacity - seating);
    }
    if optional != 0 && capacity > 120000 {
        return 0;
    }
    let target = capacity.wrapping_add(more).wrapping_add(seats);
    if stadium.expansion_capacity() < target {
        stadium.set_expansion_capacity(target);
    }
    let cost = (6000i32.wrapping_mul(seats / 1000 + 1).wrapping_add(seats)).wrapping_mul(125)
        .wrapping_add(75 * converted as i16 as i32)
        .wrapping_add(more.wrapping_mul(50));
    let balance = read_i64(fin.addr() + finance::BALANCE);
    if optional != 0 {
        let chairman = club.chairman();
        let np = if !chairman.is_null() { chairman.non_player() } else { NonPlayer(0) };
        if !np.is_null() {
            if cost as i64 >= balance && cost >= 500000 * np.resources() as i32 {
                if np.resources() < 20 {
                    np.set_resources(np.resources() + 1);
                }
                return 0;
            }
        } else if cost as i64 >= balance && cost >= 1_000_000 && exe::utils_random(5) != 0 {
            return 0;
        }
        grow_stadium(stadium, more, seats, converted);
        if !np.is_null() && exe::utils_random(np.resources() as i32) == 0 && cost as i64 > balance && cost < 500000 * np.resources() as i32 {
            covered!("sbA_2 board pays the ground works");
            add_to_i32(fin.addr() + finance::SEASON_OTHER_INCOME, cost);
            add_to_i32(fin.addr() + finance::MONTH_OTHER_INCOME, cost);
            add_i32_to_balance(fin.addr(), cost);
        }
    } else {
        grow_stadium(stadium, more, seats, converted);
    }
    add_to_i32(fin.addr() + finance::MONTH_GROUND_COSTS, cost);
    add_to_i32(fin.addr() + finance::SEASON_GROUND_COSTS, cost);
    add_i32_to_balance(fin.addr(), cost.wrapping_neg());
    let kind = if converted as i16 != 0 && more == 0 { 0 } else { 1 };
    let news: unsafe extern "thiscall" fn(usize, u32, u32, u32) = core::mem::transmute(FN_FINANCE_POST_GROUND_UPGRADE_PLANS_NEWS);
    news(read_usize(G_FINANCE_TABLE), fin.club_id() as u32, comp, kind);
    if min_seats == min_capacity {
        let s = club.stadium();
        s.set_seating_capacity(s.capacity());
    }
    1
}

/// The ground works: the capacity grows by capacity + seats and the seating by seats + converted (each sum in 16
/// bits, sign-extended).
unsafe fn grow_stadium(stadium: Stadium, more: i32, seats: i32, converted: i32) {
    stadium.set_capacity(stadium.capacity().wrapping_add(more.wrapping_add(seats) as i16 as i32));
    stadium.set_seating_capacity(stadium.seating_capacity().wrapping_add(seats.wrapping_add(converted) as i16 as i32));
}

/// Comparer for `init_for_club`: side by side on the finance record, the club's professional status and the random
/// state (the copy without counting the draws). Without a club only the original runs (it ends the game).
pub(crate) unsafe extern "thiscall" fn compare_init_for_club(this: usize, club: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_INIT_FOR_CLUB);
    if club == 0 {
        return o(this, club);
    }
    let mut regions = vec![(this, FINANCE_SIZE), (club + club::PROFESSIONAL_STATUS, 1)];
    regions.extend(crate::rng::STATE_REGIONS);
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, club), || crate::rng::without_counting(|| init_for_club(this, club)));
    SCOREBOARD.record(equal, || format!("init_for_club(fin {:#x}, club {:#x}) original={:x?} rust={:x?}", this, club, mo, mr));
}

/// Comparer for `new_finance_table`: only the original runs (it allocates the table and draws each club's balance);
/// it checks the table it leaves: one record per club, the count in front.
pub(crate) unsafe extern "thiscall" fn compare_new_finance_table(this: usize, save: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_NEW_FINANCE_TABLE)(this, save);
    let table = read_usize(this);
    SCOREBOARD.record(r == this && table != 0 && read_i32(table - 4) == read_i32(G_CLUB_COUNT),
        || format!("new_finance_table(save {:#x}): table {:#x}, count {}", save, table, if table != 0 { read_i32(table - 4) } else { -1 }));
    r
}

/// Comparer for `upgrade_stadium_for_league`: side by side on the finance record, the stadium, the chairman's
/// resources and the random state (the copy without counting the draws), with the result. The plans news goes only to
/// a human manager: with one (or a national team, or no stadium) only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_upgrade_stadium_for_league(this: usize, min_seats: i32, min_capacity: i32, comp: u32, optional: u8) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, i32, i32, u32, u8) -> u8>(IDX_UPGRADE_STADIUM_FOR_LEAGUE);
    let club = club_at(Finance(this).club_id() as isize);
    let stadium = club.stadium();
    if stadium.is_null() || exe::database_is_national_team(club) != 0 || fin_prm_has_human_manager(club) {
        return o(this, min_seats, min_capacity, comp, optional);
    }
    let mut regions = vec![(this, FINANCE_SIZE), (stadium.addr(), stadium::SIZE)];
    let chairman = club.chairman();
    if !chairman.is_null() && !chairman.non_player().is_null() {
        regions.push((chairman.non_player().addr() + non_player::RESOURCES, 1));
    }
    regions.extend(crate::rng::STATE_REGIONS);
    let (ro, rr, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, min_seats, min_capacity, comp, optional),
        || crate::rng::without_counting(|| upgrade_stadium_for_league(this, min_seats, min_capacity, comp, optional)));
    SCOREBOARD.record(equal && ro == rr, || format!("upgrade_stadium_for_league(fin {:#x}, {}, {}, comp {}, optional {}) original={} {:x?} rust={} {:x?}",
        this, min_seats, min_capacity, comp, optional, ro, mo, rr, mr));
    ro
}

// ---------- sbA_4: the FIFA ranking's constructor and an international result (fifa_rankings.cpp) ----------

/// `FIFA_RANKINGS::load_dat(archive)` (0x58d7a0, thiscall, ret 4): reads the table from the saved game.
const FN_FIFA_RANKINGS_LOAD_DAT: usize = 0x58d7a0;

/// Builds the FIFA ranking: its date (+5) defaulted and then set to the game start date (`G_GAME_START_DATE`), whose
/// month goes to +4; from a saved game's archive the table is loaded (`FIFA_RANKINGS::load_dat`), and when that fails,
/// or for a new game, the default table is made (`FIFA_RANKINGS::create_default_table`). Returns `this`.
/// Original: `FIFA_RANKINGS::FIFA_RANKINGS` (0x58cea0, fifa_rankings.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn new_fifa_rankings(this: usize, archive: usize) -> usize {
    exe::date_date_54a110(this + 5); // +5: the date of the last update
    write_u8(this + 4, exe::date_get_month(G_GAME_START_DATE)); // +4: the rollover month
    let mut copy = [0u8; 8];
    exe::date_operator_3d(this + 5, copy.as_mut_ptr() as usize, G_GAME_START_DATE);
    let load: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_FIFA_RANKINGS_LOAD_DAT);
    if archive == 0 || load(this, archive) == 0 {
        create_default_table(this);
    }
    this
}

/// The FIFA points of an international result for both national sides, before they are appended: `Ok(None)` when the
/// result does not count, `Err(())` for a competition the ranking does not know.
///
/// It counts only with both clubs' nations in a continent and a competition. The weight F is 1, or the continent's
/// (+0xbe, double) when both nations are in the same one. The competition's weight W: 1.5 for the World Cup
/// (`KEY_CLUB_COMP_FIFA_WORLD_CUP`); 1.25 when `comp_active_key_nation_of_fixture` gives 0; for a finals competition
/// (`national_teams_is_finals_comp`, with a continent) 1.25 for the World Cup or the European Championship
/// (`KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP`) and else 1.1; 1.1 when the key nation is 1 or for a finals
/// competition without a continent; 1 for a friendly (`Friendly::is_friendly_competition`); else unknown. The base points
/// (home, away) by the strength tiers (`FIFA_RANKINGS::get_nation_strength_tier`; the home tier minus 1 above the
/// away one is 2, the away minus 1 above the home -2, then 1, 0 or -1) and the result (after extra time when played):
/// see the table in the code. Each base b becomes b + goals (at most 5) × 0.2 × b × 0.3 (f32); the away side gets
/// 0.3 more when the stadium's city is in the home club's nation. Home = W × F × home (not negative), away = f32(W × F)
/// × away (f32, not negative); a home nation of reputation under 3500 caps home at 3 and lifts away to 2.5; an away
/// nation under 3500 caps away at 3 and lifts home to 2.5. The points are × 1000, truncated.
unsafe fn fifa_result_points(this: usize, fixture: Fixture) -> Result<Option<[(usize, u32); 2]>, ()> {
    let (home, away) = (fixture.home_club(), fixture.away_club());
    let (hn, an) = (home.nation(), away.nation());
    if hn.is_null() || hn.continent() == 0 || an.is_null() || an.continent() == 0 || fixture.competition().is_null() {
        return Ok(None);
    }
    let comp = fixture.competition();
    let f = if hn.continent() == an.continent() { read_f64(hn.continent() + 0xbe) } else { 1.0 }; // the continent's weight
    let th = get_nation_strength_tier(this, hn.addr()) as i8 as i32;
    let ta = get_nation_strength_tier(this, an.addr()) as i8 as i32;
    let code = if th - 1 > ta {
        2
    } else if ta - 1 > th {
        -2
    } else if ta < th {
        1
    } else if ta == th {
        0
    } else {
        -1
    };
    let (hg, ag) = if fixture.home_goals_extra_time() == -1 {
        (fixture.home_goals(), fixture.away_goals())
    } else {
        (fixture.home_goals_extra_time(), fixture.away_goals_extra_time())
    };
    let id = read_i32(comp.addr());
    let w = if id == read_i32(KEY_CLUB_COMP_FIFA_WORLD_CUP) {
        read_f64(rdata::F64_1_5)
    } else if exe::comp_active_key_nation_of_fixture(comp, 0usize) == 0 {
        read_f64(rdata::F64_1_25)
    } else if comp.continent() != 0 && exe::national_teams_is_finals_comp(read_usize(G_NATIONAL_TEAMS), comp) != 0 {
        if id == read_i32(KEY_CLUB_COMP_FIFA_WORLD_CUP) || id == read_i32(KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP) {
            read_f64(rdata::F64_1_25)
        } else {
            read_f64(rdata::F64_1_1)
        }
    } else if exe::comp_active_key_nation_of_fixture(comp, 0usize) == 1
        || (comp.continent() == 0 && exe::national_teams_is_finals_comp(read_usize(G_NATIONAL_TEAMS), comp) != 0) {
        read_f64(rdata::F64_1_1)
    } else if exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), comp) != 0 {
        read_f64(rdata::F64_1)
    } else {
        return Err(());
    };
    // (away, home) base points by the tier code and the result
    let (away_base, home_base): (f32, f32) = match (code, hg.cmp(&ag)) {
        (2, core::cmp::Ordering::Greater) => (1.0, 1.0),
        (2, core::cmp::Ordering::Equal) => (2.0, 0.0),
        (2, core::cmp::Ordering::Less) => (3.0, -1.0),
        (1, core::cmp::Ordering::Greater) => (0.1, 1.9),
        (1, core::cmp::Ordering::Equal) => (1.1, 0.9),
        (1, core::cmp::Ordering::Less) => (2.1, -0.1),
        (0, core::cmp::Ordering::Greater) => (0.0, 2.0),
        (0, core::cmp::Ordering::Equal) => (1.0, 1.0),
        (0, core::cmp::Ordering::Less) => (2.0, 0.0),
        (-1, core::cmp::Ordering::Less) => (1.9, 0.1),
        (-1, core::cmp::Ordering::Equal) => (0.9, 1.1),
        (-1, core::cmp::Ordering::Greater) => (-0.1, 2.1),
        (_, core::cmp::Ordering::Less) => (1.0, 1.0),
        (_, core::cmp::Ordering::Equal) => (0.0, 2.0),
        (_, core::cmp::Ordering::Greater) => (-1.0, 3.0),
    };
    let goals = |g: i8, base: f32| (g.min(5) as f64 * read_f64(rdata::F64_0_2) * base as f64 * read_f64(rdata::F64_0_3) + base as f64) as f32;
    let home_pts = goals(hg, home_base);
    let mut away_pts = goals(ag, away_base);
    let stadium = read_usize(fixture.addr() + fixture::STADIUM);
    if stadium != 0 {
        let city = Stadium(stadium).city();
        if city != 0 && read_usize(city + city::NATION) == hn.addr() {
            covered!("sbA_4 away side in the home nation");
            away_pts = (away_pts as f64 + read_f32(0x96a324) as f64) as f32; // 0.3
        }
    }
    let wf = w * f;
    let mut h = wf * home_pts as f64;
    let mut a = ((wf as f32) as f64 * away_pts as f64) as f32;
    if h < 0.0 {
        h = 0.0;
    }
    if a < 0.0 {
        a = 0.0;
    }
    let (h_weak, a_weak) = (hn.reputation() < 3500, an.reputation() < 3500);
    if h_weak && h > 3.0 {
        h = 3.0;
    }
    if a_weak {
        if a > 3.0 {
            a = 3.0;
        }
        if h <= 2.5 {
            h = 2.5;
        }
    }
    if h_weak && a <= 2.5 {
        a = 2.5;
    }
    let ph = ftol(h * read_f64(rdata::F64_1000)) as u32;
    let pa = ftol(a as f64 * read_f64(rdata::F64_1000)) as u32;
    Ok(Some([(hn.addr(), ph), (an.addr(), pa)]))
}

/// Scores a finished international match for the FIFA ranking: each national side gets its points appended to its
/// history (`FIFA_RANKINGS::append_result`; see `fifa_result_points`). A competition the ranking does not know shows
/// the error box (fifa_rankings.cpp 0xde) and nothing is appended.
/// Original: `FIFA_RANKINGS::record_match_result` (0x58cf70, fifa_rankings.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn fifa_record_match_result(this: usize, fixture: usize) {
    match fifa_result_points(this, Fixture(fixture)) {
        Ok(Some(points)) => {
            for (nation, p) in points {
                append_result(this, nation, p, fixture);
            }
        }
        Ok(None) => {}
        Err(()) => show_error_at(0x9c74f4, 0xde), // fifa_rankings.cpp
    }
}

/// Comparer for `new_fifa_rankings`: only the original runs (it allocates or loads the table); it checks the month and
/// the date it leaves (the game start date).
pub(crate) unsafe extern "thiscall" fn compare_new_fifa_rankings(this: usize, archive: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_NEW_FIFA_RANKINGS)(this, archive);
    let date = core::slice::from_raw_parts((this + 5) as *const u8, 8) == core::slice::from_raw_parts(G_GAME_START_DATE as *const u8, 8);
    let month = read_u8(this + 4) == exe::date_get_month(G_GAME_START_DATE);
    SCOREBOARD.record(r == this && date && month && read_usize(this) != 0,
        || format!("new_fifa_rankings(archive {:#x}): date {} month {} table {:#x}", archive, date, month, read_usize(this)));
    r
}

/// Comparer for `fifa_record_match_result`: the history may be reallocated (it does not run twice), so the copy plans
/// the points beforehand, the original runs and each nation's new last entry (`fifa_ranking_entry::HISTORY_COUNT`, 5
/// bytes an entry at +4) must hold the planned points; with no points planned the counts must not change.
pub(crate) unsafe extern "thiscall" fn compare_fifa_record_match_result(this: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_FIFA_RECORD_MATCH_RESULT);
    let plan = fifa_result_points(this, Fixture(fixture));
    let Ok(Some(points)) = plan else {
        return o(this, fixture);
    };
    let before = points.map(|(n, _)| read_i16(ranking_entry(this, n) + fifa_ranking_entry::HISTORY_COUNT));
    o(this, fixture);
    for (k, &(nation, p)) in points.iter().enumerate() {
        let e = ranking_entry(this, nation);
        let count = read_i16(e + fifa_ranking_entry::HISTORY_COUNT);
        let last = read_u16(read_usize(e + 4).wrapping_add((count as isize as usize).wrapping_sub(1).wrapping_mul(5)));
        SCOREBOARD.record(count == before[k].wrapping_add(1) && last == p as u16,
            || format!("fifa_record_match_result(fixture {:#x}) nation {}: original {} points (count {}), rust {}", fixture, read_usize(nation), last, count, p as u16));
    }
}

// ---------- sbA_5: the linked lists kept in a file: building one and appending to it (file_llist.cpp) ----------

/// The source file named in FILE_LLIST's error boxes.
pub(crate) const FILE_LLIST_CPP: usize = 0x9c7540;
/// The "Disk I/O Error" box: (title, body).
pub(crate) const FILE_LLIST_DISK_IO: (usize, usize) = (0x9c7970, 0x9c78b0);
/// The "Disk Space Error" box: (title, body).
pub(crate) const FILE_LLIST_DISK_SPACE: (usize, usize) = (0x9c7774, 0x9c7680);

/// A FILE_LLIST error box, then the file is closed when given (0: left as it is). The text "v%s %s.%s %d (%s)"
/// (version, file_llist.CPP's name and extension, `row`, `text`) at 0xae24d0, the title translated at 0xae28bc, the
/// body (with the text) at 0xae26c4 and the box; the game continues.
pub(crate) unsafe fn file_llist_fail(row: u32, text: usize, (title, body): (usize, usize), file: usize) {
    let version: unsafe extern "C" fn(*mut u8, *mut u8, u32, usize) -> usize = core::mem::transmute(FN_UTILS_GET_VERSION_STRING);
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let translate: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let (mut name, mut ext) = ([0u8; 256], [0u8; 256]);
    exe::crt_strtok(FILE_LLIST_CPP, 0, 0, name.as_mut_ptr(), ext.as_mut_ptr());
    let s = version(name.as_mut_ptr(), ext.as_mut_ptr(), row, text);
    format(0xae24d0, 0x9a8120, s, name.as_ptr(), ext.as_ptr(), row, text);
    translate(0xae28bc, title);
    translate(0xae26c4, body, 0xae24d0usize);
    exe::gui_show_message_box(0xae28bc, 0xae26c4, 0);
    if file != 0 {
        exe::crt_fclose(file);
    }
}

/// Writes a 32-bit offset at the file's position; whether it went.
unsafe fn file_llist_write_offset(file: usize, v: i32) -> bool {
    exe::crt_fwrite(&v as *const i32 as usize, 4, 1, file) == 1
}

/// Builds a list kept in a file: the path copied (`_strdup`) to +0 and the record size to +4. Without memory for the
/// path, the error box (file_llist.CPP 0x2c) and the game ends. Returns `this`.
/// Original: `FILE_LLIST::FILE_LLIST` (0x58e280, file_llist.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn new_file_llist(this: usize, path: usize, record_size: u32) -> usize {
    let copy = exe::at_952f5b(path as *const u8); // _strdup
    write_usize(this, copy); // +0: the file's path
    if copy == 0 {
        fatal_error_at(FILE_LLIST_CPP, 0x2c);
    }
    write_u32(this + 4, record_size); // +4: the record size
    this
}

/// Appends a record to the list kept in the file at +0 (records of the size at +4, each followed by the offset of the
/// next one, -1 at the end), given the offsets of the first and the last node.
///
/// An empty list (both -1): the file is opened to append ("ab"; failing: "Cannot append to file", 0x58, Disk I/O); the
/// record and -1 go at its end, which becomes the first and the last offset. A first node and no last: the record
/// overwrites the first node ("r+b") and the last becomes the first. Otherwise, after the last record ("r+b") the next
/// offset is read: a next node that is already there (not negative) gets the record and becomes the last; else the
/// record and -1 go at the end of the file, the last node's next offset points to it and it becomes the last. Each
/// failure shows its box (Disk Space; the read of the next offset Disk I/O) and closes the file, except a failed open.
/// Defect of the original: when the seek to the last node fails (0xa8) the file is left open.
/// Original: `FILE_LLIST::add_node` (0x58e340, file_llist.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn file_llist_add_node(this: usize, first: *mut i32, last: *mut i32, record: usize) {
    let (path, size) = (read_usize(this), read_u32(this + 4));
    let ds = FILE_LLIST_DISK_SPACE;
    if *first == -1 && *last == -1 {
        let f = exe::crt_fopen(path, 0x9c79b0); // "ab"
        if f == 0 {
            return file_llist_fail(0x58, 0x9c7980, FILE_LLIST_DISK_IO, 0); // "Cannot append to file"
        }
        exe::crt_fseek(f, 0, 2);
        let end = exe::crt_ftell(f);
        *last = end;
        *first = end;
        if exe::crt_fwrite(record, size, 1, f) != 1 {
            return file_llist_fail(0x65, 0x9c7880, ds, f); // "Cannot write record"
        }
        if !file_llist_write_offset(f, -1) {
            return file_llist_fail(0x6e, 0x9c784c, ds, f); // "Cannot write next offset"
        }
        exe::crt_fclose(f);
        return;
    }
    let f = exe::crt_fopen(path, 0x9c7848); // "r+b"
    if *last == -1 {
        if f == 0 {
            return file_llist_fail(0x7f, 0x9c781c, ds, 0); // "Cannot open file"
        }
        if exe::crt_fseek(f, *first, 0) != 0 {
            return file_llist_fail(0x86, 0x9c77e8, ds, f); // "Cannot seek to first node"
        }
        if exe::crt_fwrite(record, size, 1, f) != 1 {
            return file_llist_fail(0x8e, 0x9c77bc, ds, f); // "Cannot write data"
        }
        *last = *first;
        exe::crt_fclose(f);
        return;
    }
    if f == 0 {
        return file_llist_fail(0xa1, 0x9c781c, ds, 0); // "Cannot open file"
    }
    if exe::crt_fseek(f, *last, 0) != 0 {
        return file_llist_fail(0xa8, 0x9c7788, ds, 0); // "Cannot seek to last offset" (the defect: left open)
    }
    exe::crt_fseek(f, size as i32, 1);
    let mut next = -1i32;
    if exe::crt_fread(&mut next as *mut i32 as usize, 4, 1, f) != 1 {
        return file_llist_fail(0xb1, 0x9c764c, FILE_LLIST_DISK_IO, f); // "Could not read next offset"
    }
    if next > -1 {
        covered!("sbA_5 add_node reuses the next slot");
        if exe::crt_fseek(f, next, 0) != 0 {
            return file_llist_fail(0xbc, 0x9c7614, ds, f); // "Could not seek to next record"
        }
        if exe::crt_fwrite(record, size, 1, f) != 1 {
            return file_llist_fail(0xc4, 0x9c75e4, ds, f); // "Could not write data"
        }
        *last = next;
        exe::crt_fclose(f);
        return;
    }
    exe::crt_fseek(f, 0, 2);
    let end = exe::crt_ftell(f);
    if exe::crt_fwrite(record, size, 1, f) != 1 {
        return file_llist_fail(0xdb, 0x9c75e4, ds, f); // "Could not write data"
    }
    if !file_llist_write_offset(f, -1) {
        return file_llist_fail(0xe2, 0x9c75ac, ds, f); // "Could not write next offset"
    }
    exe::crt_fseek(f, (*last).wrapping_add(size as i32), 0);
    if !file_llist_write_offset(f, end) {
        return file_llist_fail(0xec, 0x9c756c, ds, f); // "Could not write offset of new record"
    }
    *last = end;
    exe::crt_fclose(f);
}

/// Appends every record of an in-memory list (`LLIST`, from its head) to the list kept in the file, like
/// `file_llist_add_node` one by one, but with the file open once.
///
/// An empty in-memory list does nothing. An empty file list: appended ("ab"; failing, 0x132), each record followed by
/// the offset of the next (its position + 4, -1 after the last), the first offset the old end and the last the last
/// record's. A first node and no last: the in-memory head overwrites the first node, the last becomes the first, the
/// head is removed from the in-memory list (`LLIST::remove`) and the rest goes in again. Otherwise, for each record:
/// after the last node the next offset is read; a next node that is there (not -1) gets the record, becomes the last
/// and its next offset is set to -1; else the record and -1 go at the end and the last node points to it. Failures as
/// in `file_llist_add_node` (Disk Space; the read of the next offset Disk I/O), closing the file except a failed open.
/// Defect of the original: when the seek to the last node fails (0x1a3) the file is left open.
/// Original: `FILE_LLIST::add_node_list` (0x58e9b0, file_llist.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn file_llist_add_node_list(this: usize, first: *mut i32, last: *mut i32, list: usize) {
    write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
    if exe::llist_get_next(list) == 0 {
        return;
    }
    write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
    let (path, size) = (read_usize(this), read_u32(this + 4));
    let ds = FILE_LLIST_DISK_SPACE;
    if *first == -1 && *last == -1 {
        let f = exe::crt_fopen(path, 0x9c79b0); // "ab"
        if f == 0 {
            return file_llist_fail(0x132, 0x9c7980, ds, 0); // "Cannot append to file"
        }
        exe::crt_fseek(f, 0, 2);
        *first = exe::crt_ftell(f);
        let mut node = exe::llist_get_next(list);
        while node != 0 {
            *last = exe::crt_ftell(f);
            if exe::crt_fwrite(node, size, 1, f) != 1 {
                return file_llist_fail(0x146, 0x9c7880, ds, f); // "Cannot write record"
            }
            let after = exe::llist_get_next(list);
            let next = if after != 0 { exe::crt_ftell(f) + 4 } else { -1 };
            if !file_llist_write_offset(f, next) {
                return file_llist_fail(0x15d, 0x9c784c, ds, f); // "Cannot write next offset"
            }
            node = after;
        }
        exe::crt_fclose(f);
        return;
    }
    if *last == -1 {
        let f = exe::crt_fopen(path, 0x9c7848); // "r+b"
        if f == 0 {
            return file_llist_fail(0x16f, 0x9c781c, ds, 0); // "Cannot open file"
        }
        if exe::crt_fseek(f, *first, 0) != 0 {
            return file_llist_fail(0x176, 0x9c77e8, ds, f); // "Cannot seek to first node"
        }
        let node = exe::llist_get_next(list);
        if exe::crt_fwrite(node, size, 1, f) != 1 {
            return file_llist_fail(0x181, 0x9c77bc, ds, f); // "Cannot write data"
        }
        *last = *first;
        exe::crt_fclose(f);
        exe::llist_remove(list, node);
        return file_llist_add_node_list(this, first, last, list);
    }
    let f = exe::crt_fopen(path, 0x9c7848); // "r+b"
    if f == 0 {
        return file_llist_fail(0x199, 0x9c781c, ds, 0); // "Cannot open file"
    }
    let mut node = exe::llist_get_next(list);
    while node != 0 {
        if exe::crt_fseek(f, *last, 0) != 0 {
            return file_llist_fail(0x1a3, 0x9c7788, ds, 0); // "Cannot seek to last offset" (the defect: left open)
        }
        exe::crt_fseek(f, size as i32, 1);
        let mut next = -1i32;
        if exe::crt_fread(&mut next as *mut i32 as usize, 4, 1, f) != 1 {
            return file_llist_fail(0x1ac, 0x9c764c, FILE_LLIST_DISK_IO, f); // "Could not read next offset"
        }
        if next != -1 {
            if exe::crt_fseek(f, next, 0) != 0 {
                return file_llist_fail(0x1b7, 0x9c7614, ds, f); // "Could not seek to next record"
            }
            if exe::crt_fwrite(node, size, 1, f) != 1 {
                return file_llist_fail(0x1bf, 0x9c75e4, ds, f); // "Could not write data"
            }
            *last = next;
            if !file_llist_write_offset(f, -1) {
                return file_llist_fail(0x1cb, 0x9c75ac, ds, f); // "Could not write next offset"
            }
        } else {
            exe::crt_fseek(f, 0, 2);
            let end = exe::crt_ftell(f);
            if exe::crt_fwrite(node, size, 1, f) != 1 {
                return file_llist_fail(0x1dc, 0x9c75e4, ds, f); // "Could not write data"
            }
            if !file_llist_write_offset(f, -1) {
                return file_llist_fail(0x1e3, 0x9c75ac, ds, f); // "Could not write next offset"
            }
            exe::crt_fseek(f, (*last).wrapping_add(size as i32), 0);
            if !file_llist_write_offset(f, end) {
                return file_llist_fail(0x1ed, 0x9c756c, ds, f); // "Could not write offset of new record"
            }
            *last = end;
        }
        node = exe::llist_get_next(list);
    }
    exe::crt_fclose(f);
}

/// The `size` bytes of the file list's record at `offset`, read back ("rb"); empty when it cannot be read.
pub(crate) unsafe fn file_llist_read_back(this: usize, offset: i32) -> Vec<u8> {
    let size = read_u32(this + 4) as usize;
    let f = exe::crt_fopen(read_usize(this), 0x98f928); // "rb"
    if f == 0 {
        return Vec::new();
    }
    let mut v = vec![0u8; size];
    let ok = exe::crt_fseek(f, offset, 0) == 0 && exe::crt_fread(v.as_mut_ptr() as usize, size as u32, 1, f) == 1;
    exe::crt_fclose(f);
    if ok { v } else { Vec::new() }
}

/// Comparer for `new_file_llist`: only the original runs (it copies the path); it checks the copy and the size.
pub(crate) unsafe extern "thiscall" fn compare_new_file_llist(this: usize, path: usize, record_size: u32) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> usize>(IDX_NEW_FILE_LLIST)(this, path, record_size);
    let copy = read_usize(this);
    let same = copy != 0 && core::ffi::CStr::from_ptr(copy as *const core::ffi::c_char) == core::ffi::CStr::from_ptr(path as *const core::ffi::c_char);
    SCOREBOARD.record(r == this && same && read_u32(this + 4) == record_size,
        || format!("new_file_llist(size {}): path copied {}, size {}", record_size, same, read_u32(this + 4)));
    r
}

/// Comparer for `file_llist_add_node`: the file changes (it does not run twice), so only the original runs; it checks
/// that the record it was given is in the file at the new last offset.
pub(crate) unsafe extern "thiscall" fn compare_file_llist_add_node(this: usize, first: *mut i32, last: *mut i32, record: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, *mut i32, *mut i32, usize)>(IDX_FILE_LLIST_ADD_NODE)(this, first, last, record);
    let wanted = core::slice::from_raw_parts(record as *const u8, read_u32(this + 4) as usize);
    let found = file_llist_read_back(this, *last);
    SCOREBOARD.record(found == wanted, || format!("file_llist_add_node: the record at the last offset {} is not the one given", *last));
}

/// Comparer for `file_llist_add_node_list`: only the original runs (the file changes and the head may be removed from
/// the in-memory list); it checks that the in-memory list's last record is in the file at the new last offset.
pub(crate) unsafe extern "thiscall" fn compare_file_llist_add_node_list(this: usize, first: *mut i32, last: *mut i32, list: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, *mut i32, *mut i32, usize)>(IDX_FILE_LLIST_ADD_NODE_LIST);
    let size = read_u32(this + 4) as usize;
    write_u32(list + llist::CURSOR, read_u32(list + llist::HEAD));
    let mut tail = Vec::new();
    loop {
        let n = exe::llist_get_next(list);
        if n == 0 {
            break;
        }
        tail = core::slice::from_raw_parts(n as *const u8, size).to_vec();
    }
    o(this, first, last, list);
    if !tail.is_empty() {
        let found = file_llist_read_back(this, *last);
        SCOREBOARD.record(found == tail, || format!("file_llist_add_node_list: the last record at offset {} is not the list's last", *last));
    }
}

// ---------- sbA_6: the linked lists kept in a file: forgetting the last node and reading a chain (file_llist.cpp) ----------

/// Marks a file list as having no last node: -1 into the last offset (the first is not read).
/// Original: `FILE_LLIST::reset_last_offset` (0x58f110, file_llist.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn file_llist_reset_last_offset(_this: usize, _first: *mut i32, last: *mut i32) {
    *last = -1;
}

/// Reads a chain of records from the file into a new in-memory list (`LLIST`, 0xe bytes, `operator new`): from the
/// first offset, each record (`LLIST::add_tail` with the record size) and then its next offset, until -1 or the record
/// at the last offset; a single-node chain (first = last) reads only the first. A first offset of -1 gives 0. A record
/// buffer that cannot be allocated: "Could not allocate memory" (0x21f, Memory Allocation Error) and 0; the file that
/// does not open ("rb"; 0x22a) or a record that cannot be read (0x236, 0x250): the Disk I/O box, the file closed, the
/// list destroyed and freed, and 0. The buffer is freed at the end.
/// Original: `FILE_LLIST::get_nodes` (0x58f120, file_llist.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn file_llist_get_nodes(this: usize, first: i32, last: i32) -> usize {
    if first == -1 {
        return 0;
    }
    let size = read_u32(this + 4);
    let buf = exe::crt_malloc(size);
    if buf == 0 {
        file_llist_fail(0x21f, 0x9c7a14, (0x9a8108, 0x9a7ff8), 0); // "Could not allocate memory"
        return 0;
    }
    let mem = exe::crt_operator_new(0xe);
    let list = if mem != 0 { exe::new_llist(mem) } else { 0 };
    let give_up = || {
        if list != 0 {
            exe::drop_llist(list);
            exe::crt_operator_delete(list);
        }
        exe::crt_free(buf);
        0
    };
    let f = exe::crt_fopen(read_usize(this), 0x98f928); // "rb"
    if f == 0 {
        file_llist_fail(0x22a, 0x9c79e4, FILE_LLIST_DISK_IO, 0); // "Could not open file"
        return give_up();
    }
    exe::crt_fseek(f, first, 0);
    if exe::crt_fread(buf, size, 1, f) != 1 {
        file_llist_fail(0x236, 0x9c79b4, FILE_LLIST_DISK_IO, f); // "Could not read data"
        return give_up();
    }
    // simplification: the original adds the size as a word with leftovers above it (add_tail reads the word)
    exe::llist_add_tail(list, buf, size & 0xffff);
    // simplification: a failed read of the offset leaves the original's local unset; the copy reads -1
    let mut next = -1i32;
    exe::crt_fread(&mut next as *mut i32 as usize, 4, 1, f);
    while next != -1 && first != last {
        exe::crt_fseek(f, next, 0);
        if exe::crt_fread(buf, size, 1, f) != 1 {
            file_llist_fail(0x250, 0x9c79b4, FILE_LLIST_DISK_IO, f); // "Could not read data"
            return give_up();
        }
        exe::llist_add_tail(list, buf, size & 0xffff);
        if next == last {
            break;
        }
        exe::crt_fread(&mut next as *mut i32 as usize, 4, 1, f);
    }
    exe::crt_fclose(f);
    exe::crt_free(buf);
    list
}

/// Comparer for `file_llist_reset_last_offset`: the original on the offset, the copy on a local copy of it.
pub(crate) unsafe extern "thiscall" fn compare_file_llist_reset_last_offset(this: usize, first: *mut i32, last: *mut i32) {
    let mut copy = *last;
    original_fn::<unsafe extern "thiscall" fn(usize, *mut i32, *mut i32)>(IDX_FILE_LLIST_RESET_LAST_OFFSET)(this, first, last);
    file_llist_reset_last_offset(this, first, &mut copy);
    SCOREBOARD.record(copy == *last, || format!("file_llist_reset_last_offset: original {} rust {}", *last, copy));
}

/// Comparer for `file_llist_get_nodes`: both read the file; the lists must hold the same records in the same order
/// (the copy's list is then destroyed and freed).
pub(crate) unsafe extern "thiscall" fn compare_file_llist_get_nodes(this: usize, first: i32, last: i32) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, i32, i32) -> usize>(IDX_FILE_LLIST_GET_NODES)(this, first, last);
    let n = file_llist_get_nodes(this, first, last);
    let size = read_u32(this + 4) as usize;
    let records = |l: usize| {
        let mut v = Vec::new();
        if l != 0 {
            let cursor = read_u32(l + llist::CURSOR);
            write_u32(l + llist::CURSOR, read_u32(l + llist::HEAD));
            loop {
                let d = exe::llist_get_next(l);
                if d == 0 {
                    break;
                }
                v.push(core::slice::from_raw_parts(d as *const u8, size).to_vec());
            }
            write_u32(l + llist::CURSOR, cursor);
        }
        v
    };
    let (ro, rn) = (records(r), records(n));
    SCOREBOARD.record((r == 0) == (n == 0) && ro == rn,
        || format!("file_llist_get_nodes(first {}, last {}): original {} records, rust {}", first, last, ro.len(), rn.len()));
    if n != 0 {
        exe::drop_llist(n);
        exe::crt_operator_delete(n);
    }
    r
}

// ---------- sbA_7: a year of the fixture calendar: building it, destroying it and saving it (fix_man.cpp) ----------

/// The source file named in the fixture calendar's error boxes.
const FIX_MAN_CPP: usize = 0x9cc208;

/// Builds a year block of the fixture calendar.
///
/// The other year's block (`fixture_manager::OTHER_YEAR`) is the one given; without it the main block checks the CD
/// first (`find_game_cd`; the no-CD patch of the running exe is honoured). No moved news queue yet; the main flag
/// (`fixture_manager::IS_PRIMARY`); the main block loads the club dates (`fix_man_load_club_dates`) and, with a game
/// data version of at least 254000 either way (`G_GAME_DATA_VERSION`), the leg checks
/// (`fix_man_load_fixture_leg_checks`). The year and whether it is a leap year (`date_is_leap_year`). For each of the
/// 366 days, the three slices' arrays of one list per active key nation (`G_KEY_NATION_ACTIVE_COUNT`, malloc of 4 per
/// nation; failing: the error box 0xaf and the block stays half built) and the lists (`operator new` of 0xe and
/// `LLIST::LLIST`; failing: the box 0xba). Then the year's fixtures are loaded (`FIXTURE_MANAGER::load_fixtures`).
/// Returns `this`.
/// Original: `FIXTURE_MANAGER::FIXTURE_MANAGER` (0x5a9cf0, fix_man.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn new_fixture_manager(this: usize, year: u32, other: usize, is_main: u8) -> usize {
    if other == 0 && is_main != 0 {
        find_game_cd(0x5a9d65, 0x5a9da7);
    }
    write_usize(this + fixture_manager::OTHER_YEAR, other);
    write_usize(this + fixture_manager::MOVED_NEWS_QUEUE, 0);
    write_u8(this + fixture_manager::IS_PRIMARY, is_main);
    if is_main != 0 {
        fix_man_load_club_dates();
        if read_i32(G_GAME_DATA_VERSION).wrapping_abs() >= 254000 {
            fix_man_load_fixture_leg_checks();
        }
    }
    write_u16(this + fixture_manager::YEAR, year as u16);
    write_u8(this + fixture_manager::LEAP_YEAR, (exe::date_is_leap_year(year) != 0) as u8);
    let nations = || read_i8(G_KEY_NATION_ACTIVE_COUNT) as i32;
    for day in 0..0x16e {
        let slices = this + fixture_manager::DAY_LISTS + day * 0xc;
        for j in 0..3 {
            write_usize(slices + j * 4, exe::crt_malloc((nations() * 4) as u32));
        }
        if (0..3).any(|j| read_usize(slices + j * 4) == 0) {
            show_error_at(FIX_MAN_CPP, 0xaf);
            return this;
        }
        let mut k: i16 = 0;
        while (k as i32) < nations() {
            for j in 0..3 {
                let mem = exe::crt_operator_new(0xe);
                let list = if mem != 0 { exe::new_llist(mem) } else { 0 };
                write_usize(read_usize(slices + j * 4) + k as usize * 4, list);
            }
            if (0..3).any(|j| read_usize(read_usize(slices + j * 4) + k as usize * 4) == 0) {
                show_error_at(FIX_MAN_CPP, 0xba);
                return this;
            }
            k += 1;
        }
    }
    exe::fixture_manager_load_fixtures(this);
    this
}

/// Destroys a year block of the fixture calendar: the moved news queue (`LLIST::~LLIST` and delete), the year saved
/// (`FIXTURE_MANAGER::save_fixtures` with 0; failing: the error box 0xe3), every day's lists destroyed and their slots
/// cleared, the three arrays freed; the main block also destroys the other year's block and frees the club dates table
/// (`G_CLUB_FIXTURE_YEAR_TABLE`, then 0).
/// Original: `FIXTURE_MANAGER::~FIXTURE_MANAGER` (0x5aa0d0, fix_man.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_fixture_manager(this: usize) {
    let queue = read_usize(this + fixture_manager::MOVED_NEWS_QUEUE);
    if queue != 0 {
        exe::drop_llist(queue);
        exe::crt_operator_delete(queue);
    }
    if save_fixtures(this, 0) == 0 {
        show_error_at(FIX_MAN_CPP, 0xe3);
    }
    for day in 0..0x16e {
        let slices = this + fixture_manager::DAY_LISTS + day * 0xc;
        let mut k: i16 = 0;
        while (k as i32) < read_i8(G_KEY_NATION_ACTIVE_COUNT) as i32 {
            for j in 0..3 {
                let slot = read_usize(slices + j * 4) + k as usize * 4;
                let list = read_usize(slot);
                if list != 0 {
                    exe::drop_llist(list);
                    exe::crt_operator_delete(list);
                    write_usize(slot, 0);
                }
            }
            k += 1;
        }
        for j in 0..3 {
            exe::crt_free(read_usize(slices + j * 4));
        }
    }
    if read_u8(this + fixture_manager::IS_PRIMARY) != 0 {
        let other = read_usize(this + fixture_manager::OTHER_YEAR);
        if other != 0 {
            drop_fixture_manager(other);
            exe::crt_operator_delete(other);
            write_usize(this + fixture_manager::OTHER_YEAR, 0);
        }
        exe::crt_free(read_usize(G_CLUB_FIXTURE_YEAR_TABLE));
        write_usize(G_CLUB_FIXTURE_YEAR_TABLE, 0);
    }
}

/// Saves the year's fixtures into CM3_TEMP\fixtures_<year>.tmp (the name kept at `fixture_manager::FILE_NAME`): the
/// count, then every fixture (0x4f bytes) of every day, key nation and slice, and the count again at the start. Not
/// opened: the error box 0x69f and 0; a failed write of the count or the seek: the boxes 0x6ab, 0x6d2 and 0x6d8, the file
/// closed and 0 (the fixtures' writes are not checked). With no fixture the file is removed. With `save_all` the main
/// block also saves the other year (failing: 0), the club dates and the leg checks. Returns 1.
/// Defect of the original: the empty file is removed by its bare name (`remove("fixtures_<year>.tmp")`), not in
/// CM3_TEMP, so it stays.
/// Original: `FIXTURE_MANAGER::save_fixtures` (0x5ac060, fix_man.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn save_fixtures(this: usize, save_all: u32) -> u32 {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let name = this + fixture_manager::FILE_NAME;
    format(name, 0x9cc238, read_u16(this + fixture_manager::YEAR) as u32); // "fixtures_%d.tmp"
    let f = open_temp_file(name, 0x9a7f28); // "wb"
    if f == 0 {
        show_error_at(FIX_MAN_CPP, 0x69f);
        return 0;
    }
    let mut count: i32 = 0;
    let write_count = |count: i32| exe::crt_fwrite(&count as *const i32 as usize, 4, 1, f) == 1;
    let fail = |row: u32| {
        show_error_at(FIX_MAN_CPP, row);
        exe::crt_fclose(f);
        0
    };
    if !write_count(count) {
        return fail(0x6ab);
    }
    for day in 0..0x16e {
        let slices = this + fixture_manager::DAY_LISTS + day * 0xc;
        let mut k = 0;
        while k < read_i8(G_KEY_NATION_ACTIVE_COUNT) as i32 {
            for j in 0..3 {
                let list = read_usize(read_usize(slices + j * 4) + k as usize * 4);
                let mut fixture = list_first(list);
                while fixture != 0 {
                    exe::crt_fwrite(fixture, 0x4f, 1, f);
                    count += 1;
                    fixture = exe::llist_get_next(list);
                }
            }
            k += 1;
        }
    }
    if exe::crt_fseek(f, 0, 0) != 0 {
        return fail(0x6d2);
    }
    if !write_count(count) {
        return fail(0x6d8);
    }
    exe::crt_fclose(f);
    if count == 0 {
        covered!("sbA_7 empty fixtures file");
        exe::crt_remove(name as *const u8);
    }
    if save_all != 0 && read_u8(this + fixture_manager::IS_PRIMARY) != 0 {
        let other = read_usize(this + fixture_manager::OTHER_YEAR);
        if other != 0 && save_fixtures(other, 1) == 0 {
            return 0;
        }
        fix_man_save_club_dates();
        fix_man_save_fixture_leg_checks();
    }
    1
}

/// The whole of a CM3_TEMP file (empty when it does not open).
unsafe fn read_temp_file(name: usize) -> Vec<u8> {
    let f = open_temp_file(name, 0x98f928); // "rb"
    if f == 0 {
        return Vec::new();
    }
    exe::crt_fseek(f, 0, 2);
    let size = exe::crt_ftell(f).max(0) as usize;
    exe::crt_fseek(f, 0, 0);
    let mut v = vec![0u8; size];
    if size != 0 {
        exe::crt_fread(v.as_mut_ptr() as usize, size as u32, 1, f);
    }
    exe::crt_fclose(f);
    v
}

/// Comparer for `new_fixture_manager`: only the original runs (it allocates the lists and loads the year); it checks
/// the year, the leap year flag, the main flag, the other year and the first day's lists.
pub(crate) unsafe extern "thiscall" fn compare_new_fixture_manager(this: usize, year: u32, other: usize, is_main: u8) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize, u8) -> usize>(IDX_NEW_FIXTURE_MANAGER)(this, year, other, is_main);
    let ok = r == this && read_u16(this + fixture_manager::YEAR) == year as u16
        && read_u8(this + fixture_manager::LEAP_YEAR) == (exe::date_is_leap_year(year) != 0) as u8
        && read_u8(this + fixture_manager::IS_PRIMARY) == is_main && read_usize(this + fixture_manager::OTHER_YEAR) == other
        && (0..3).all(|j| read_usize(this + j * 4) != 0);
    SCOREBOARD.record(ok, || format!("new_fixture_manager(year {}, other {:#x}, main {}): the block is not as planned", year as u16, other, is_main));
    r
}

/// Comparer for `drop_fixture_manager`: only the original runs (it frees the block); a main block must leave the club
/// dates table freed (0) and no other year.
pub(crate) unsafe extern "thiscall" fn compare_drop_fixture_manager(this: usize) {
    let main = read_u8(this + fixture_manager::IS_PRIMARY) != 0;
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_FIXTURE_MANAGER)(this);
    if main {
        SCOREBOARD.record(read_usize(G_CLUB_FIXTURE_YEAR_TABLE) == 0 && read_usize(this + fixture_manager::OTHER_YEAR) == 0,
            || "drop_fixture_manager: the main block kept the club dates or the other year".to_string());
    }
}

/// Comparer for `save_fixtures`: both write the same file (the second write replaces the first); the year's file
/// after each and the results must be the same.
pub(crate) unsafe extern "thiscall" fn compare_save_fixtures(this: usize, save_all: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_SAVE_FIXTURES)(this, save_all);
    let name = this + fixture_manager::FILE_NAME;
    let original = read_temp_file(name);
    let n = save_fixtures(this, save_all);
    let copy = read_temp_file(name);
    SCOREBOARD.record(r == n && original == copy, || format!("save_fixtures(year {}, all {}): original {} ({} bytes) rust {} ({} bytes)",
        read_u16(this + fixture_manager::YEAR), save_all, r, original.len(), n, copy.len()));
    r
}

// ---------- sbA_8: scanning the fixture calendar from a date (fix_man.cpp) ----------

/// The key nations whose fixture lists a calendar scan reads: the competition's (`comp_key_nation`), or for club A a
/// national team's 0 and 1 or a club's own (`comp_active_key_nation_of_club`), its partner
/// (`fix_man_get_partner_key_nation_index`) and the continental entries of its nation's continent (the entries of
/// `G_LEAGUE_TABLE` without a nation whose +4 is that continent), then the same three for club B; a repeated nation is
/// left out (0xff).
unsafe fn scan_fixtures_nations(comp: i32, club_a: i32, club_b: i32) -> Vec<u8> {
    let mut nations = Vec::new();
    let club_nations = |club: Club, nations: &mut Vec<u8>| {
        nations.push(exe::comp_active_key_nation_of_club(club));
        nations.push(exe::fix_man_get_partner_key_nation_index(club));
        for e in 0..0x23 {
            let entry = G_LEAGUE_TABLE + e * 0x48;
            let nation = club.nation();
            if read_usize(entry) == 0 && !nation.is_null() && read_usize(entry + 4) == nation.continent() { // +4: the entry's continent
                nations.push(read_u8(entry + key_nation_record::ACTIVE_INDEX));
            }
        }
    };
    if comp != -1 {
        nations.push(comp_key_nation(comp as u32));
    } else {
        if club_a != -1 {
            let club = club_at(club_a as isize);
            if exe::database_is_national_team(club) != 0 {
                nations.extend_from_slice(&[0, 1]);
            } else {
                club_nations(club, &mut nations);
            }
        }
        if club_b != -1 {
            club_nations(club_at(club_b as isize), &mut nations);
        }
    }
    for i in 0..nations.len().saturating_sub(1) {
        for j in i + 1..nations.len() {
            if (nations[i] as i8) > -1 && nations[i] == nations[j] {
                nations[j] = 0xff;
            }
        }
    }
    nations
}

/// The filters of a calendar scan: the stage (+0x42; 0xfe any), the competition (+0; -1 any), the round (+0x34, word:
/// from `round_min` to `round_max`, or exactly `round_min` without a maximum; -1 any), clubs A and B (home +0xc or
/// away +0x10; -1 any), the side marks (`fixture::HOME_SIDE_MARK` and `AWAY_SIDE_MARK` both; 0xff any), played (0: not played yet, +0x43 = 0xff; 1: played;
/// other any) and, without `with_odd`, a result byte not under -1.
#[derive(Clone, Copy)]
struct ScanFilter {
    comp: i32,
    round_min: i32,
    round_max: i32,
    club_a: i32,
    club_b: i32,
    played: u8,
    stage: u8,
    side: u8,
    with_odd: u8,
}

unsafe fn scan_filter_matches(f: Fixture, s: &ScanFilter) -> bool {
    let a = f.addr();
    let mut ok = s.stage == 0xfe || s.stage == read_u8(a + fixture::STAGE_INDEX);
    if s.comp != -1 && s.comp != read_i32(a) {
        ok = false;
    }
    if s.round_min != -1 {
        let round = read_i16(a + fixture::ROUND_NUMBER) as i32;
        if s.round_max != -1 {
            if s.round_min > round || s.round_max < round {
                ok = false;
            }
        } else if s.round_min != round {
            ok = false;
        }
    }
    for club in [s.club_a, s.club_b] {
        if club != -1 && club != read_i32(a + fixture::HOME_CLUB_ID) && club != read_i32(a + fixture::AWAY_CLUB_ID) {
            ok = false;
        }
    }
    if s.side != 0xff && (s.side != read_u8(a + fixture::HOME_SIDE_MARK) || s.side != read_u8(a + fixture::AWAY_SIDE_MARK)) {
        ok = false;
    }
    let goals = read_u8(a + fixture::HOME_GOALS);
    if (s.played == 0 && goals != 0xff) || (s.played == 1 && goals == 0xff) {
        ok = false;
    }
    if s.with_odd == 0 && (goals as i8) < -1 {
        return false;
    }
    ok
}

/// Scans the fixture calendar from a date and slice, forwards or backwards, copying the fixtures that pass the filters
/// (`ScanFilter`) into `out` (`LLIST::add_tail`, 0x4f bytes); returns how many.
///
/// The lists read are those of the scan's key nations (`scan_fixtures_nations`) for each day and slice
/// (`FIXTURE_MANAGER::get_fixture_list`). With a maximum (`max`, word) the scan stops when it is reached, writing the
/// day, year and slice where it stopped; with -2 it stops after the first day with something copied (slice 0 forwards,
/// 2 backwards); with -1 it stops after one more year, otherwise after 5, writing the first (forwards) or last
/// (backwards) day of the year it reached, the year and the slice it had. Forwards the days run to 365 and the year
/// grows; backwards they run down to 0 and the year shrinks. A failed copy shows the error box (0xa54 forwards, 0xaf5
/// backwards) and returns the count without writing the position.
/// Original: `FIXTURE_MANAGER::scan_fixtures` (0x5acee0, fix_man.cpp, thiscall, ret 0x48).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn scan_fixtures(this: usize, year_at: *mut i16, day_at: *mut i16, slice_at: *mut u8, forward: u32,
                                                     comp: i32, round_min: i32, round_max: i32, club_a: i32, club_b: i32,
                                                     _a10: u32, _a11: u32, _a12: u32, max: u32, out: usize, played: u32,
                                                     stage: u32, leg: u32, with_odd: u32) -> u32 {
    let filter = ScanFilter { comp, round_min, round_max, club_a, club_b, played: played as u8, stage: stage as u8, side: leg as u8, with_odd: with_odd as u8 };
    let max = max as u16 as i16;
    let start_year = *year_at as i32;
    let (mut year, mut day, mut slice) = (*year_at, *day_at, *slice_at as i16);
    let nations = scan_fixtures_nations(comp, club_a, club_b);
    let mut count: u16 = 0;
    let stop = |year: i16, day: i16, slice: u8| {
        *day_at = day;
        *year_at = year;
        *slice_at = slice;
    };
    // the lists of one day and slice: Err(()) after the error box, Ok(true) when the maximum is reached
    let mut scan_slice = |year: i16, day: i16, slice: i16, count: &mut u16, row: u32| -> Result<bool, ()> {
        for &nation in &nations {
            if nation == 0xff {
                continue;
            }
            let list = exe::fixture_manager_get_fixture_list(this, year as u32, day as u32, slice as u32, nation as u32);
            if list == 0 {
                continue;
            }
            let mut f = list_first(list);
            while f != 0 {
                if scan_filter_matches(Fixture(f), &filter) {
                    if exe::llist_add_tail(out, f, 0x4f) == 0 {
                        show_error_at(0x9cc208, row);
                        return Err(());
                    }
                    *count = count.wrapping_add(1);
                    if max != -1 && *count as i32 == max as i32 {
                        return Ok(true);
                    }
                }
                f = exe::llist_get_next(list);
            }
        }
        Ok(false)
    };
    if forward != 0 {
        loop {
            while day < 0x16e {
                while slice < 3 {
                    match scan_slice(year, day, slice, &mut count, 0xa54) {
                        Err(()) => return count as u32,
                        Ok(true) => {
                            stop(year, day, slice as u8);
                            return count as u32;
                        }
                        Ok(false) => {}
                    }
                    slice += 1;
                }
                if max == -2 && count != 0 {
                    stop(year, day, 0);
                    return count as u32;
                }
                slice = 0;
                day += 1;
            }
            year += 1;
            day = 0;
            let years = year as i32 - start_year;
            if years >= 5 || (max == -1 && years > 1) {
                stop(year, 0, slice as u8);
                return count as u32;
            }
        }
    }
    loop {
        while day >= 0 {
            while slice >= 0 {
                match scan_slice(year, day, slice, &mut count, 0xaf5) {
                    Err(()) => return count as u32,
                    Ok(true) => {
                        stop(year, day, slice as u8);
                        return count as u32;
                    }
                    Ok(false) => {}
                }
                slice -= 1;
            }
            slice = 2;
            if max == -2 && count != 0 {
                stop(year, day, 2);
                return count as u32;
            }
            day -= 1;
        }
        year -= 1;
        day = 0x16d;
        let years = start_year - year as i32;
        if years >= 5 || (max == -1 && years > 1) {
            stop(year, 0x16d, slice as u8);
            return count as u32;
        }
    }
}

/// Comparer for `scan_fixtures`: the original on the real list and position; the copy on a temporary list and copies
/// of the position: the count, the copied fixtures and the position written must match.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_scan_fixtures(this: usize, year_at: *mut i16, day_at: *mut i16, slice_at: *mut u8, forward: u32,
                                                             comp: i32, round_min: i32, round_max: i32, club_a: i32, club_b: i32,
                                                             a10: u32, a11: u32, a12: u32, max: u32, out: usize, played: u32,
                                                             stage: u32, leg: u32, with_odd: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, *mut i16, *mut i16, *mut u8, u32, i32, i32, i32, i32, i32, u32, u32, u32, u32, usize, u32, u32, u32, u32) -> u32>(IDX_SCAN_FIXTURES);
    let (mut y, mut d, mut s) = (*year_at, *day_at, *slice_at);
    let (count_before, tail_before) = (read_u16(out), read_u32(out + llist::TAIL));
    let r = o(this, year_at, day_at, slice_at, forward, comp, round_min, round_max, club_a, club_b, a10, a11, a12, max, out, played, stage, leg, with_odd);
    let (n, equal) = run_with_temp_list(out, count_before, tail_before, |p| scan_fixtures(this, &mut y, &mut d, &mut s, forward, comp, round_min,
        round_max, club_a, club_b, a10, a11, a12, max, p, played, stage, leg, with_odd));
    let same_place = (y, d, s) == (*year_at, *day_at, *slice_at);
    SCOREBOARD.record(equal && same_place && r as u16 == n as u16,
        || format!("scan_fixtures(forward {}, comp {}, clubs {}/{}, max {}) original={} at {}/{}/{} rust={} at {}/{}/{} items equal {}",
            forward, comp, club_a, club_b, max as u16 as i16, r as u16, *year_at, *day_at, *slice_at, n as u16, y, d, s, equal));
    r
}

// --- sbB_1: the board's confidence in the manager, the sentence of the board report (manager_manager.cpp) ---

/// `build_board_confidence_text` before 30 days in charge: the template by the wealth band (−2..2).
const CONFIDENCE_FIRST_DAYS: [u32; 5] = [0xa0160c, 0xa016c8, 0xa0179c, 0xa01818, 0xa018bc];

/// `build_board_confidence_text` from 30 to 59 days in charge: [wealth band −2..2][board band 0..6][run kind 1..5].
const CONFIDENCE_EARLY_DAYS: [[[u32; 5]; 7]; 5] = [
    [ // wealth -2, deep in debt
        [0xa0036c, 0xa0036c, 0xa0036c, 0xa0036c, 0xa0036c], // board band 0
        [0xa00290, 0xa00290, 0xa00290, 0xa00290, 0xa00290], // board band 1
        [0x9fff00, 0x9fff00, 0x9fff00, 0x9fff00, 0x9fff00], // board band 2
        [0xa001dc, 0xa001dc, 0xa001dc, 0xa001dc, 0xa001dc], // board band 3
        [0xa00130, 0x9ffe3c, 0x9fff00, 0x9fff00, 0x9ffe3c], // board band 4
        [0x9fffb4, 0xa00064, 0x9fff00, 0x9fff00, 0xa00064], // board band 5
        [0x9ffd8c, 0x9ffe3c, 0x9fff00, 0x9fff00, 0x9ffe3c], // board band 6
    ],
    [ // wealth -1, in debt
        [0xa00910, 0xa00910, 0xa00910, 0xa00910, 0xa00910], // board band 0
        [0xa0081c, 0xa0081c, 0xa0081c, 0xa0081c, 0xa0081c], // board band 1
        [0xa00684, 0xa00684, 0xa00684, 0xa00684, 0xa00684], // board band 2
        [0xa00750, 0xa00750, 0xa00750, 0xa00750, 0xa00750], // board band 3
        [0xa005c0, 0xa005c0, 0xa00684, 0xa00684, 0xa00684], // board band 4
        [0xa004f8, 0xa004f8, 0xa00684, 0xa00684, 0xa00684], // board band 5
        [0xa00438, 0xa00438, 0xa00684, 0xa00684, 0xa00684], // board band 6
    ],
    [ // wealth 0, steady
        [0xa00cb0, 0xa00cb0, 0xa00cb0, 0xa00cb0, 0xa00cb0], // board band 0
        [0xa00c18, 0xa00c18, 0xa00c18, 0xa00c18, 0xa00c18], // board band 1
        [0xa00b34, 0xa00b34, 0xa00b34, 0xa00b34, 0xa00b34], // board band 2
        [0xa00ba4, 0xa00ba4, 0xa00ba4, 0xa00ba4, 0xa00ba4], // board band 3
        [0xa00acc, 0xa00acc, 0xa00b34, 0xa00b34, 0xa00b34], // board band 4
        [0xa00a60, 0xa00a60, 0xa00b34, 0xa00b34, 0xa00b34], // board band 5
        [0xa009f4, 0xa009f4, 0xa00b34, 0xa00b34, 0xa00b34], // board band 6
    ],
    [ // wealth 1, comfortable
        [0xa01194, 0xa010e4, 0xa010e4, 0xa010e4, 0xa010e4], // board band 0
        [0xa01194, 0xa01024, 0xa01024, 0xa01024, 0xa01024], // board band 1
        [0xa00e60, 0xa00e60, 0xa00e60, 0xa00e60, 0xa00e60], // board band 2
        [0xa00f88, 0xa00f88, 0xa00f88, 0xa00f88, 0xa00f88], // board band 3
        [0xa00ef8, 0xa00ef8, 0xa00e60, 0xa00e60, 0xa00e60], // board band 4
        [0xa00dcc, 0xa00dcc, 0xa00e60, 0xa00e60, 0xa00e60], // board band 5
        [0xa00d38, 0xa00d38, 0xa00e60, 0xa00e60, 0xa00e60], // board band 6
    ],
    [ // wealth 2, rich
        [0xa01194, 0xa01558, 0xa01558, 0xa01558, 0xa01558], // board band 0
        [0xa01194, 0xa01494, 0xa01494, 0xa01494, 0xa01494], // board band 1
        [0xa01194, 0xa01194, 0xa01194, 0xa01194, 0xa01194], // board band 2
        [0xa013f4, 0xa013f4, 0xa013f4, 0xa013f4, 0xa013f4], // board band 3
        [0xa01360, 0xa01360, 0xa01194, 0xa01194, 0xa01194], // board band 4
        [0xa012c8, 0xa012c8, 0xa01194, 0xa01194, 0xa01194], // board band 5
        [0xa01230, 0xa01230, 0xa01194, 0xa01194, 0xa01194], // board band 6
    ],
];

/// `build_board_confidence_text` from 60 days in charge: [wealth band −2..2][league band 0, 1, 2, 3..6][board band
/// 0..6][run kind 1..5].
const CONFIDENCE_LATER: [[[[u32; 5]; 7]; 4]; 5] = [
    [ // wealth -2, deep in debt
        [ // league band 0
            [0x9f47e4, 0x9f47e4, 0x9f47e4, 0x9f47e4, 0x9f47e4], // board band 0
            [0x9f45e4, 0x9f4704, 0x9f4704, 0x9f4704, 0x9f4704], // board band 1
            [0x9f43d8, 0x9f44f4, 0x9f44f4, 0x9f44f4, 0x9f44f4], // board band 2
            [0x9f4190, 0x9f42c0, 0x9f42c0, 0x9f42c0, 0x9f42c0], // board band 3
            [0x9f3f88, 0x9f4098, 0x9f4098, 0x9f4098, 0x9f4098], // board band 4
            [0x9f3d6c, 0x9f3e90, 0x9f3e90, 0x9f3e90, 0x9f3e90], // board band 5
            [0x9f3b58, 0x9f3c78, 0x9f3c78, 0x9f3c78, 0x9f3c78], // board band 6
        ],
        [ // league band 1
            [0x9f47e4, 0x9f47e4, 0x9f47e4, 0x9f47e4, 0x9f47e4], // board band 0
            [0x9f3968, 0x9f3a7c, 0x9f3a7c, 0x9f3a7c, 0x9f3a7c], // board band 1
            [0x9f376c, 0x9f387c, 0x9f387c, 0x9f387c, 0x9f387c], // board band 2
            [0x9f3548, 0x9f3668, 0x9f3668, 0x9f3668, 0x9f3668], // board band 3
            [0x9f3344, 0x9f3454, 0x9f3454, 0x9f3454, 0x9f3454], // board band 4
            [0x9f3230, 0x9f3e90, 0x9f3e90, 0x9f3e90, 0x9f3e90], // board band 5
            [0x9f3048, 0x9f3148, 0x9f3148, 0x9f3148, 0x9f3148], // board band 6
        ],
        [ // league band 2
            [0x9f47e4, 0x9f47e4, 0x9f47e4, 0x9f47e4, 0x9f47e4], // board band 0
            [0x9f2694, 0x9f2694, 0x9f2694, 0x9f2694, 0x9f2694], // board band 1
            [0x9f2e4c, 0x9f2f58, 0x9f2f58, 0x9f2f58, 0x9f2f58], // board band 2
            [0x9f2c2c, 0x9f2d48, 0x9f2d48, 0x9f2d48, 0x9f2d48], // board band 3
            [0x9f2b78, 0x9f2b78, 0x9f2a84, 0x9f2b78, 0x9f2b78], // board band 4
            [0x9f29d4, 0x9f29d4, 0x9f28e8, 0x9f29d4, 0x9f29d4], // board band 5
            [0x9f2834, 0x9f2834, 0x9f2744, 0x9f2834, 0x9f2834], // board band 6
        ],
        [ // league bands 3..6
            [0x9f47e4, 0x9f47e4, 0x9f47e4, 0x9f47e4, 0x9f47e4], // board band 0
            [0x9f2694, 0x9f2694, 0x9f2694, 0x9f2694, 0x9f2694], // board band 1
            [0x9f25dc, 0x9f25dc, 0x9f25dc, 0x9f25dc, 0x9f25dc], // board band 2
            [0x9f252c, 0x9f252c, 0x9f252c, 0x9f252c, 0x9f252c], // board band 3
            [0x9f29d4, 0x9f29d4, 0x9f2444, 0x9f29d4, 0x9f29d4], // board band 4
            [0x9f2390, 0x9f2390, 0x9f22a4, 0x9f2390, 0x9f2390], // board band 5
            [0x9f21f4, 0x9f21f4, 0x9f210c, 0x9f21f4, 0x9f21f4], // board band 6
        ],
    ],
    [ // wealth -1, in debt
        [ // league band 0
            [0x9f6988, 0x9f6988, 0x9f6988, 0x9f6988, 0x9f6988], // board band 0
            [0x9f67cc, 0x9f68bc, 0x9f68bc, 0x9f68bc, 0x9f68bc], // board band 1
            [0x9f65fc, 0x9f66f0, 0x9f66f0, 0x9f66f0, 0x9f66f0], // board band 2
            [0x9f6400, 0x9f6510, 0x9f6510, 0x9f6510, 0x9f6510], // board band 3
            [0x9f6224, 0x9f6324, 0x9f6324, 0x9f6324, 0x9f6324], // board band 4
            [0x9f6048, 0x9f6148, 0x9f6148, 0x9f6148, 0x9f6148], // board band 5
            [0x9f5e8c, 0x9f5f70, 0x9f5f70, 0x9f5f70, 0x9f5f70], // board band 6
        ],
        [ // league band 1
            [0x9f6988, 0x9f6988, 0x9f6988, 0x9f6988, 0x9f6988], // board band 0
            [0x9f5ce8, 0x9f5dc4, 0x9f5dc4, 0x9f5dc4, 0x9f5dc4], // board band 1
            [0x9f5b30, 0x9f5c20, 0x9f5c20, 0x9f5c20, 0x9f5c20], // board band 2
            [0x9f5978, 0x9f5a70, 0x9f5a70, 0x9f5a70, 0x9f5978], // board band 3
            [0x9f57cc, 0x9f58bc, 0x9f58bc, 0x9f58bc, 0x9f57cc], // board band 4
            [0x9f55f8, 0x9f56f0, 0x9f56f0, 0x9f56f0, 0x9f56f0], // board band 5
            [0x9f54fc, 0x9f56f0, 0x9f56f0, 0x9f56f0, 0x9f56f0], // board band 6
        ],
        [ // league band 2
            [0x9f6988, 0x9f6988, 0x9f6988, 0x9f6988, 0x9f6988], // board band 0
            [0x9f5460, 0x9f5460, 0x9f5460, 0x9f5460, 0x9f5460], // board band 1
            [0x9f5288, 0x9f5384, 0x9f5384, 0x9f5384, 0x9f5384], // board band 2
            [0x9f509c, 0x9f519c, 0x9f519c, 0x9f519c, 0x9f519c], // board band 3
            [0x9f4ff4, 0x9f4ff4, 0x9f4ff4, 0x9f4ff4, 0x9f4ff4], // board band 4
            [0x9f4f50, 0x9f4f50, 0x9f4f50, 0x9f4f50, 0x9f4f50], // board band 5
            [0x9f4eac, 0x9f4eac, 0x9f4eac, 0x9f4eac, 0x9f4eac], // board band 6
        ],
        [ // league bands 3..6
            [0x9f6988, 0x9f6988, 0x9f6988, 0x9f6988, 0x9f6988], // board band 0
            [0x9f5460, 0x9f5460, 0x9f5460, 0x9f5460, 0x9f5460], // board band 1
            [0x9f4e08, 0x9f4e08, 0x9f4e08, 0x9f4e08, 0x9f4e08], // board band 2
            [0x9f4d64, 0x9f4d64, 0x9f4c84, 0x9f4d64, 0x9f4d64], // board band 3
            [0x9f4f50, 0x9f4f50, 0x9f4ba8, 0x9f4f50, 0x9f4f50], // board band 4
            [0x9f4b00, 0x9f4b00, 0x9f4a1c, 0x9f4b00, 0x9f4b00], // board band 5
            [0x9f4978, 0x9f4978, 0x9f4898, 0x9f4978, 0x9f4978], // board band 6
        ],
    ],
    [ // wealth 0, steady
        [ // league band 0
            [0x9f9788, 0x9f9850, 0x9f9920, 0x9f9920, 0x9f9920], // board band 0
            [0x9f9508, 0x9f95fc, 0x9f96f4, 0x9f96f4, 0x9f96f4], // board band 1
            [0x9f9214, 0x9f933c, 0x9f9464, 0x9f9464, 0x9f9464], // board band 2
            [0x9f8ee0, 0x9f901c, 0x9f9158, 0x9f9158, 0x9f9158], // board band 3
            [0x9f8bd4, 0x9f8d04, 0x9f8e34, 0x9f8e34, 0x9f8e34], // board band 4
            [0x9f88cc, 0x9f89f8, 0x9f8b24, 0x9f8b24, 0x9f8b24], // board band 5
            [0x9f8620, 0x9f871c, 0x9f8824, 0x9f8824, 0x9f8824], // board band 6
        ],
        [ // league band 1
            [0x9f9920, 0x9f9920, 0x9f9920, 0x9f9920, 0x9f9920], // board band 0
            [0x9f8568, 0x9f8568, 0x9f8490, 0x9f83a8, 0x9f8318], // board band 1
            [0x9f8258, 0x9f8258, 0x9f8170, 0x9f8078, 0x9f7fd8], // board band 2
            [0x9f7e10, 0x9f7e10, 0x9f7ecc, 0x9f7d58, 0x9f7d58], // board band 3
            [0x9f7b04, 0x9f7cb0, 0x9f7bb4, 0x9f7cb0, 0x9f7cb0], // board band 4
            [0x9f77f0, 0x9f78a4, 0x9f7958, 0x9f7a58, 0x9f7a58], // board band 5
            [0x9f75c4, 0x9f774c, 0x9f7660, 0x9f774c, 0x9f774c], // board band 6
        ],
        [ // league band 2
            [0x9f9920, 0x9f9920, 0x9f9920, 0x9f9920, 0x9f9920], // board band 0
            [0x9f7560, 0x9f7560, 0x9f7560, 0x9f7560, 0x9f7560], // board band 1
            [0x9f73fc, 0x9f74bc, 0x9f74bc, 0x9f74bc, 0x9f74bc], // board band 2
            [0x9f7278, 0x9f7344, 0x9f7344, 0x9f7344, 0x9f7344], // board band 3
            [0x9f7208, 0x9f7208, 0x9f715c, 0x9f7208, 0x9f7208], // board band 4
            [0x9f70f4, 0x9f70f4, 0x9f7050, 0x9f70f4, 0x9f70f4], // board band 5
            [0x9f6fe4, 0x9f6fe4, 0x9f6f3c, 0x9f6fe4, 0x9f6fe4], // board band 6
        ],
        [ // league bands 3..6
            [0x9f6e8c, 0x9f9920, 0x9f9920, 0x9f9920, 0x9f9920], // board band 0
            [0x9f6de0, 0x9f7560, 0x9f7560, 0x9f7560, 0x9f7560], // board band 1
            [0x9f6cbc, 0x9f6d70, 0x9f6d70, 0x9f6d70, 0x9f6d70], // board band 2
            [0x9f6c50, 0x9f6c50, 0x9f6c50, 0x9f6c50, 0x9f6c50], // board band 3
            [0x9f70f4, 0x9f70f4, 0x9f7050, 0x9f70f4, 0x9f70f4], // board band 4
            [0x9f6be4, 0x9f6be4, 0x9f6b3c, 0x9f6be4, 0x9f6be4], // board band 5
            [0x9f6ad0, 0x9f6ad0, 0x9f6a28, 0x9f6ad0, 0x9f6ad0], // board band 6
        ],
    ],
    [ // wealth 1, comfortable
        [ // league band 0
            [0x9fca0c, 0x9fcb00, 0x9fcbf8, 0x9fcbf8, 0x9fcbf8], // board band 0
            [0x9fc70c, 0x9fc828, 0x9fc94c, 0x9fc94c, 0x9fc94c], // board band 1
            [0x9fc394, 0x9fc4e8, 0x9fc63c, 0x9fc63c, 0x9fc63c], // board band 2
            [0x9fbfc8, 0x9fc138, 0x9fc2a8, 0x9fc2a8, 0x9fc2a8], // board band 3
            [0x9fbc2c, 0x9fbd8c, 0x9fbeec, 0x9fbeec, 0x9fbeec], // board band 4
            [0x9fb890, 0x9fb9ec, 0x9fbb48, 0x9fbb48, 0x9fbb48], // board band 5
            [0x9fb550, 0x9fb680, 0x9fb7b8, 0x9fb7b8, 0x9fb7b8], // board band 6
        ],
        [ // league band 1
            [0x9fcbf8, 0x9fcbf8, 0x9fcbf8, 0x9fcbf8, 0x9fcbf8], // board band 0
            [0x9fb470, 0x9fb470, 0x9fb36c, 0x9fb258, 0x9fb19c], // board band 1
            [0x9fb0b4, 0x9fb0b4, 0x9fafa0, 0x9fae7c, 0x9fadb0], // board band 2
            [0x9fb0b4, 0x9fb0b4, 0x9fac74, 0x9fab8c, 0x9fab8c], // board band 3
            [0x9fa8a4, 0x9faab4, 0x9fa988, 0x9faab4, 0x9faab4], // board band 4
            [0x9fa4c8, 0x9fa5ac, 0x9fa690, 0x9fa7c4, 0x9fa7c4], // board band 5
            [0x9fa208, 0x9fa3f4, 0x9fa2d8, 0x9fa3f4, 0x9fa3f4], // board band 6
        ],
        [ // league band 2
            [0x9fcbf8, 0x9fcbf8, 0x9fcbf8, 0x9fcbf8, 0x9fcbf8], // board band 0
            [0x9fa178, 0x9fa178, 0x9fa178, 0x9fa178, 0x9fa178], // board band 1
            [0x9f9fbc, 0x9fa0a8, 0x9fa0a8, 0x9fa0a8, 0x9fa0a8], // board band 2
            [0x9f9dd8, 0x9f9ed4, 0x9f9ed4, 0x9f9ed4, 0x9f9ed4], // board band 3
            [0x9f9d38, 0x9f9d38, 0x9f9d38, 0x9f9d38, 0x9f9d38], // board band 4
            [0x9f9c9c, 0x9f9c9c, 0x9f9c9c, 0x9f9c9c, 0x9f9c9c], // board band 5
            [0x9f9c00, 0x9f9c00, 0x9f9c00, 0x9f9c00, 0x9f9c00], // board band 6
        ],
        [ // league bands 3..6
            [0x9fcbf8, 0x9fcbf8, 0x9fcbf8, 0x9fcbf8, 0x9fcbf8], // board band 0
            [0x9fa178, 0x9fa178, 0x9fa178, 0x9fa178, 0x9fa178], // board band 1
            [0x9f9b68, 0x9f9b68, 0x9f9b68, 0x9f9b68, 0x9f9b68], // board band 2
            [0x9f9ac8, 0x9f9ac8, 0x9f9ac8, 0x9f9ac8, 0x9f9ac8], // board band 3
            [0x9f9c9c, 0x9f9c9c, 0x9f9c9c, 0x9f9c9c, 0x9f9c9c], // board band 4
            [0x9f9a28, 0x9f9a28, 0x9f9a28, 0x9f9a28, 0x9f9a28], // board band 5
            [0x9f998c, 0x9f998c, 0x9f998c, 0x9f998c, 0x9f998c], // board band 6
        ],
    ],
    [ // wealth 2, rich
        [ // league band 0
            [0x9ffae8, 0x9ffbec, 0x9ffcf4, 0x9ffcf4, 0x9ffcf4], // board band 0
            [0x9ff7c8, 0x9ff8f4, 0x9ffa28, 0x9ffa28, 0x9ffa28], // board band 1
            [0x9ff450, 0x9ff5a4, 0x9ff6f8, 0x9ff6f8, 0x9ff6f8], // board band 2
            [0x9ff084, 0x9ff1f4, 0x9ff364, 0x9ff364, 0x9ff364], // board band 3
            [0x9fece4, 0x9fee44, 0x9fefa4, 0x9fefa4, 0x9fefa4], // board band 4
            [0x9fe948, 0x9feaa4, 0x9fec00, 0x9fec00, 0x9fec00], // board band 5
            [0x9fe5f8, 0x9fe72c, 0x9fe86c, 0x9fe86c, 0x9fe86c], // board band 6
        ],
        [ // league band 1
            [0x9ffcf4, 0x9ffcf4, 0x9ffcf4, 0x9ffcf4, 0x9ffcf4], // board band 0
            [0x9fe514, 0x9fe514, 0x9fe410, 0x9fe2fc, 0x9fe240], // board band 1
            [0x9fe154, 0x9fe154, 0x9fe040, 0x9fdf1c, 0x9fde50], // board band 2
            [0x9fe154, 0x9fe154, 0x9fdd14, 0x9fdc2c, 0x9fdc2c], // board band 3
            [0x9fd93c, 0x9fdb50, 0x9fda20, 0x9fdb50, 0x9fdb50], // board band 4
            [0x9fd768, 0x9fd768, 0x9fd808, 0x9fd688, 0x9fd688], // board band 5
            [0x9fd5ec, 0x9fd5ec, 0x9fd4cc, 0x9fd3f8, 0x9fd5ec], // board band 6
        ],
        [ // league band 2
            [0x9ffcf4, 0x9ffcf4, 0x9ffcf4, 0x9ffcf4, 0x9ffcf4], // board band 0
            [0x9fd368, 0x9fd368, 0x9fd368, 0x9fd368, 0x9fd368], // board band 1
            [0x9fd1ac, 0x9fd298, 0x9fd298, 0x9fd298, 0x9fd298], // board band 2
            [0x9fcfc4, 0x9fd0c0, 0x9fd0c0, 0x9fd0c0, 0x9fd0c0], // board band 3
            [0x9fcf24, 0x9fcf24, 0x9fcf24, 0x9fcf24, 0x9fcf24], // board band 4
            [0x9fce88, 0x9fce88, 0x9fce88, 0x9fce88, 0x9fce88], // board band 5
            [0x9fcde8, 0x9fcde8, 0x9fcde8, 0x9fcde8, 0x9fcde8], // board band 6
        ],
        [ // league bands 3..6
            [0x9ffcf4, 0x9ffcf4, 0x9ffcf4, 0x9ffcf4, 0x9ffcf4], // board band 0
            [0x9fd368, 0x9fd368, 0x9fd368, 0x9fd368, 0x9fd368], // board band 1
            [0x9fcd4c, 0x9fcd4c, 0x9fcd4c, 0x9fcd4c, 0x9fcd4c], // board band 2
            [0x9fccac, 0x9fccac, 0x9fccac, 0x9fccac, 0x9fccac], // board band 3
            [0x9fce88, 0x9fce88, 0x9fce88, 0x9fce88, 0x9fce88], // board band 4
            [0x9fd768, 0x9fd768, 0x9fd768, 0x9fd768, 0x9fd768], // board band 5
            [0x9fd5ec, 0x9fd5ec, 0x9fd5ec, 0x9fd5ec, 0x9fd5ec], // board band 6
        ],
    ],
];

/// The FA's verdict on a national team manager by the board confidence (above 9500, 8500, 6500, 4275, 3500, else).
const NATIONAL_CONFIDENCE_TEXTS: [(i16, u32); 6] =
    [(9500, 0x9f205c), (8500, 0x9f1fe8), (6500, 0x9f1f7c), (4275, 0x9f1f0c), (3500, 0x9f1e9c), (i16::MIN, 0x9f1e24)];

/// Writes the board's (or the FA's) opinion of the club's manager into `buf`: the sentence of the board confidence
/// news (`news_board_confidence_update_text`) and of the board confidence screen.
///
/// `MANAGER_MANAGER::build_board_confidence_text(club, days, buf, size)` (`days` the manager's days in charge; the size
/// is not used). Reads the league confidence band (`get_league_confidence_band`), the board confidence band
/// (`get_board_confidence_band`) and the club's current run (`get_current_run`: kind 1 won, 2 unbeaten, 3 lost, 4
/// without a win, 5 none, and its length). A club sentence is a language format with the club's gender twice and its
/// name, and the run's length for the templates that count it. By the days in charge:
/// - under 30: one sentence by the wealth band (`exe::finance_get_wealth_band` of the club's finance in
///   `G_FINANCE_TABLE`) straight into `buf` (`CONFIDENCE_FIRST_DAYS`); done;
/// - under 60: one sentence by the wealth band, the board band and the run kind straight into `buf`
///   (`CONFIDENCE_EARLY_DAYS`); done;
/// - from 60: the sentence by the wealth band, the league band (0, 1, 2, 3..6), the board band and the run kind
///   (`CONFIDENCE_LATER`), then the closing (`board_confidence_closing`).
/// A national team (`exe::database_is_national_team`) instead gets the FA's verdict by the board confidence
/// (`NATIONAL_CONFIDENCE_TEXTS`, with the nation's adjective, form 9, 100 bytes), then the closing.
/// The three tables were generated from the original by emulating it over every input; the "UNKNOWN ... STATE" texts
/// of the original are unreachable (the bands, the wealth band and the run kind never leave their ranges).
/// Original: `MANAGER_MANAGER::build_board_confidence_text` (0x690d80, manager_manager.cpp, thiscall, ret 0x10).
/// Defect of the original: a national team without a nation gets an adjective buffer never written (the copy writes
/// an empty one).
pub(crate) unsafe extern "thiscall" fn build_board_confidence_text(this: usize, club: usize, days: i32, buf: usize, _size: u32) {
    let club = Club(club);
    write_u8(buf, 0);
    let league = get_league_confidence_band(this, club.addr());
    let board = get_board_confidence_band(this, club.addr()) as usize;
    let (mut kind, mut run) = (0u8, 0u8);
    get_current_run(this, club.addr(), &mut kind, &mut run);
    let mut first = [0u8; 0x5dc];
    let fp = first.as_mut_ptr() as usize;
    if exe::database_is_national_team(club) != 0 {
        covered!("sbB_1 national team");
        national_confidence_sentence(this, club, fp);
    } else {
        let wealth = (exe::finance_get_wealth_band(exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), club)) as i8 + 2) as usize;
        let g = club.gender_name() as i32;
        // ponytail: the run's length goes to every template; only those with a %d read it
        let say = |dst: usize, tpl: u32| story_lang!(dst, tpl, g, g, club.addr() + club::NAME, run as i8 as i32);
        let k = kind as usize - 1;
        if days < 30 {
            covered!("sbB_1 first days");
            say(buf, CONFIDENCE_FIRST_DAYS[wealth]);
            return;
        }
        if days < 60 {
            covered!("sbB_1 early days");
            say(buf, CONFIDENCE_EARLY_DAYS[wealth][board][k]);
            return;
        }
        covered!("sbB_1 later");
        say(fp, CONFIDENCE_LATER[wealth][league.min(3) as usize][board][k]);
    }
    board_confidence_closing(this, club, fp, buf);
}

/// The FA's verdict on a national team manager into `first` (`NATIONAL_CONFIDENCE_TEXTS`, by the board confidence),
/// with the nation's adjective (`exe::nation_get_nationality_adjective`, form 9; only with a nation).
unsafe fn national_confidence_sentence(this: usize, club: Club, first: usize) {
    let mut adjective = [0u8; 100];
    let adj = adjective.as_mut_ptr() as usize;
    if club.nation().addr() != 0 {
        exe::nation_get_nationality_adjective(club.nation(), adj, 100, 9);
    }
    let confidence = BoardRecord(club_board_row(this, club)).confidence();
    let tpl = NATIONAL_CONFIDENCE_TEXTS.iter().find(|t| confidence > t.0).map_or(0x9f1e24, |t| t.1);
    story_lang!(first, tpl, 0x64, 0x64, adj);
}

/// The end of the board confidence text from 60 days in charge: `buf` = `first`, or `first` and a second paragraph.
///
/// With the manager's last ultimatum (`board_record::LAST_ULTIMATUM_DATE`) less than 120 days ago and the board
/// confidence under 6500, the sentence is replaced by the arrogance one: above 4275 "somewhat unsatisfied", above 3500
/// "(somewhat) disappointed", each with the fans' support clause when the favourites mood
/// (`board_record::FAVOURITES_MOOD`) is above 1500; at 3500 or less the sentence stays. Otherwise a second paragraph
/// by the favourites mood: under -750 the resignation calls (confidence under 3750: "if things don't improve"; under
/// 5500: "please ignore"; else none), under -500 the waning support, above 1500 the rapport with the fans.
unsafe fn board_confidence_closing(this: usize, club: Club, first: usize, buf: usize) {
    let row = BoardRecord(club_board_row(this, club));
    let mut second = [0u8; 0x3e8];
    let sp = second.as_mut_ptr() as usize;
    let date = row.last_ultimatum_date_addr();
    let confidence = row.confidence();
    if exe::date_days_since(G_CURRENT_DATE, read_u32(date), read_u32(date + 4)) < 120 && confidence < 6500 {
        let fans = row.favourites_mood() > 1500;
        let tpl = if confidence > 4275 {
            Some(if fans { 0x9f1cfc } else { 0x9f1c54 }) // "... somewhat unsatisfied ... recent arrogance towards the board."
        } else if confidence > 3500 {
            Some(if fans { 0x9f1b28 } else { 0x9f1a7c }) // "... (somewhat) disappointed ... recent arrogance ..."
        } else {
            None
        };
        if let Some(tpl) = tpl {
            covered!("sbB_1 arrogance");
            let g = club.gender_name() as i32;
            story_lang!(first, tpl, g, g, club.addr() + club::NAME);
        }
    } else {
        let mood = row.favourites_mood();
        let tpl = if mood < -750 {
            if confidence < 3750 {
                Some(0x9f1a00) // "If things don't improve then we may have to start listening to those supporters ..."
            } else if confidence < 5500 {
                Some(0x9f1988) // "Please ignore those supporters who have been calling for your resignation. ..."
            } else {
                None
            }
        } else if mood < -500 {
            Some(0x9f192c) // "We are sad to see that our fans' enthusiastic support for the team appears to be waning."
        } else if mood > 1500 {
            Some(0x9f18e8) // "We are pleased to see that you have built a rapport with the fans."
        } else {
            None
        };
        if let Some(tpl) = tpl {
            covered!("sbB_1 fans paragraph");
            story_lang!(sp, tpl);
        }
    }
    if second[0] != 0 {
        story_crt!(buf, 0x991948, first, sp); // "%s\n\n%s"
    } else {
        story_crt!(buf, 0x991944, first); // "%s"
    }
}

/// Comparer for `build_board_confidence_text`: side by side over the buffer (the size the caller gives, at most 0x1388).
pub(crate) unsafe extern "thiscall" fn compare_build_board_confidence_text(this: usize, club: usize, days: i32, buf: usize, size: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, i32, usize, u32)>(IDX_BUILD_BOARD_CONFIDENCE_TEXT);
    let n = (size as usize).clamp(1, 0x1388);
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side_light(&[(buf, n)], || o(this, club, days, buf, size), || build_board_confidence_text(this, club, days, buf, size));
    SCOREBOARD.record(equal, || format!("build_board_confidence_text(days {}) {:?} x {:?}", days,
        String::from_utf8_lossy(&mo.0[0].1[..0x100.min(n)]), String::from_utf8_lossy(&mr.0[0].1[..0x100.min(n)])));
}

// --- sbB_2: the text of a scout report news item (scout_manager.cpp) ---

/// The slots of a scout report news item (0x138e), in the order `send_scout_report_news` writes them and
/// `write_scout_report_news_text` reads them.
struct ScoutReportNews {
    /// slot 0: how many scouts report (up to 3 from the sender; the copy reads at most 10, the original's array).
    count: i32,
    /// slot 1: `scout_report::REPORT_MODE` (2: the player impressed).
    mode: i32,
    /// the player's name ref (four ids, `read_staff_name_ref_from_news`) and the birth date behind it.
    person: [u8; 0x18],
    age: i8,
    position: u32,
    /// the club the report is for (`scout_report::CLUB_ID`).
    club_id: i32,
    /// the match record (`read_match_record_from_news`) and whether there was a match.
    game: BanMatch,
    has_match: u32,
    /// `scout_report::LEAGUE_MATCH`: the match was a reserve one ("reserve" as its stage).
    reserve_match: u32,
    /// `scout_report::ELIGIBILITY_NOTE`: 1 the work permit, 2 the passport.
    eligibility: i8,
    work_permit: u32,
    /// each scout: his name ref (three name ids and his id).
    scouts: [[u32; 4]; 10],
    /// each scout's two verdicts: the report value / 8 and % 8 (signed).
    verdict: [i8; 10],
    other_verdict: [i8; 10],
    /// the slot after the scouts is not the 0x420e9 marker (an older news item).
    unmarked: bool,
    strengths: u32,
}

impl ScoutReportNews {
    unsafe fn read(news: usize) -> Self {
        let mut idx: u8 = 0;
        let next = |idx: &mut u8| {
            let k = *idx;
            *idx = idx.wrapping_add(1);
            exe::newsitem_get_slot(news, k as u32)
        };
        let count = next(&mut idx) as i32;
        let mode = next(&mut idx) as i32;
        let mut person = [0u8; 0x18];
        person[0x10..].copy_from_slice(&BAN_DEFAULT_DATE);
        exe::read_staff_name_ref_from_news(news, &mut idx, person.as_mut_ptr());
        let age = next(&mut idx) as i8;
        let position = next(&mut idx);
        let club_id = next(&mut idx) as i32;
        let mut game = BanMatch([0u8; 0x20]);
        game.0[..8].copy_from_slice(&BAN_DEFAULT_DATE);
        exe::read_match_record_from_news(news, &mut idx, game.0.as_mut_ptr());
        let has_match = next(&mut idx);
        let reserve_match = next(&mut idx);
        let eligibility = next(&mut idx) as i8;
        let work_permit = next(&mut idx);
        let mut r = ScoutReportNews { count, mode, person, age, position, club_id, game, has_match, reserve_match, eligibility,
            work_permit, scouts: [[0; 4]; 10], verdict: [0; 10], other_verdict: [0; 10], unmarked: false, strengths: 0 };
        // ponytail: the original's arrays hold 10 scouts; the sender writes at most 3
        for k in 0..count.clamp(0, 10) as usize {
            let id = next(&mut idx);
            r.scouts[k] = [next(&mut idx), next(&mut idx), next(&mut idx), id];
            let v = next(&mut idx) as i32;
            r.verdict[k] = (v / 8) as i8;
            r.other_verdict[k] = (v % 8) as i8;
        }
        r.unmarked = next(&mut idx) != 0x420e9;
        r.strengths = next(&mut idx);
        r
    }

    unsafe fn player(&self) -> Staff {
        staff_at(read_i32(self.person.as_ptr() as usize + 0xc) as isize)
    }

    /// The player's name (style 1 full, 5 short) into a 0xc8-byte buffer.
    unsafe fn player_name(&self, buf: &mut [u8; 0xc8], style: u32) {
        let p = self.person.as_ptr() as usize;
        exe::database_format_name_from_ids(read_u32(p), read_u32(p + 4), read_u32(p + 8), buf.as_mut_ptr(), 0xc8, style, read_u32(p + 0xc));
    }

    /// The player's id is set and his names still match.
    unsafe fn player_matches(&self) -> bool {
        let p = self.person.as_ptr() as usize;
        read_i32(p + 0xc) > -1 && exe::database_staff_matches_names(self.player(), read_u32(p), read_u32(p + 4), read_u32(p + 8), p + 0x10) != 0
    }

    /// Scout `k`'s name (style 1 full, 5 short) into a 0xc8-byte buffer.
    unsafe fn scout_name(&self, k: usize, buf: usize, style: u32) {
        let s = self.scouts[k];
        exe::database_format_name_from_ids(s[0], s[1], s[2], buf as *mut u8, 0xc8, style, s[3]);
    }

    /// The report's club (`club_id`).
    unsafe fn club(&self) -> Club {
        club_at(self.club_id as isize)
    }
}

/// The opinion of one scout of a category (`scout_category` 0..9) in a multi-scout report; category 10 is the "not
/// good enough" one.
const SCOUT_OPINION_TEXTS: [u32; 10] = [0xa7c4cc, 0xa7c458, 0xa7c3f8, 0xa7c3b0, 0xa7c358, 0xa7c308, 0xa7c2b8, 0xa7c258, 0xa7c1e8, 0xa7c18c];
/// The opinion of several scouts of a category (0..9): (two scouts, more than two).
const SCOUTS_OPINION_TEXTS: [(u32, u32); 10] = [(0xa7bc0c, 0xa7bc78), (0xa7bae0, 0xa7bb70), (0xa7b9dc, 0xa7ba58), (0xa7b904, 0xa7b968),
    (0xa7b80c, 0xa7b880), (0xa7b730, 0xa7b798), (0xa7b64c, 0xa7b6b8), (0xa7b548, 0xa7b5c4), (0xa7b41c, 0xa7b4a8), (0xa7b310, 0xa7b390)];

/// The list of 2, 3, 4, 5, 6 scout names ("A and B", "A, B and C", ...), and of 7 for any other number.
const SCOUT_NAME_LISTS: [u32; 5] = [0xa7c0c0, 0xa7c04c, 0xa7bfb4, 0xa7bef4, 0xa7be04];
const SCOUT_NAME_LIST_7: u32 = 0xa7bcf0;

/// The watch sentence by the result (win, draw, defeat) of a match without a stage: [one scout, several][mode 2 or not].
const SCOUT_MATCH_TEXTS: [[[u32; 3]; 2]; 2] = [
    [[0xa7dae4, 0xa7d7d8, 0xa7d4c0], [0xa7da34, 0xa7d728, 0xa7d404]], // "<player> was spotted / watched by scout <scout> during ..."
    [[0xa7d954, 0xa7d648, 0xa7d318], [0xa7d888, 0xa7d57c, 0xa7d240]], // "<three> of your scouts were impressed with / watched ..."
];

/// The same with the match's stage: [one scout, several][mode 2 or not].
const SCOUT_STAGE_MATCH_TEXTS: [[[u32; 3]; 2]; 2] = [
    [[0xa7d180, 0xa7ce34, 0xa7cae0], [0xa7d0c0, 0xa7cd74, 0xa7ca14]],
    [[0xa7cfd0, 0xa7cc88, 0xa7c918], [0xa7cef4, 0xa7cbac, 0xa7c830]],
];

/// Writes the headline or body of a scout report news item (0x138e): who watched the player and where, what each
/// scout thinks of him and whether he can play here.
///
/// `SCOUT_MANAGER::write_scout_report_news_text(news, body, out)` reads the slots (`ScoutReportNews`). The player's
/// name in full (style 1) and short (style 5), always. Headline (short name): one scout "<player> impresses scout"
/// (0xa7dd2c, mode 2) or "Scout report on <player>" (0xa710f4); otherwise "Scouts impressed by" (0xa7dcf8, mode 2)
/// or "Scouts watch" (0xa7dccc); the player's link (0x7d7) when his names match. Body, into `NEWS_TEXT_BUFFER`:
/// - the position's name (`exe::write_position_name`, its gender); for a news item with the 0x420e9 marker and the
///   first scout's verdicts 3..5, the player's description instead (`exe::write_player_description`);
/// - the watch sentence (`scout_watch_sentence`), set as the text; with a stage, the stage's link (0x7d0) to the
///   competition;
/// - the opinions, appended (`lone_scout_opinion`, `scouts_opinions`);
/// - the eligibility, appended when written (`scout_eligibility_note`);
/// - the links: the player in full and short (0x7d7) when his names match; with a match the first club (0x7d5), the
///   score (0x7d3) when the fixture still matches (`exe::match_stats_fixture_entry_matches`) and the second club;
///   each scout in full and short when his names match.
/// Original: `SCOUT_MANAGER::write_scout_report_news_text` (0x7f9d10, scout_manager.cpp, thiscall, ret 0xc; `this` is not
/// used). Defect of the original: with several scouts, only the first check of each scout's category (verdict 5)
/// reads his own verdicts; the others read the first scout's.
pub(crate) unsafe extern "thiscall" fn write_scout_report_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let r = ScoutReportNews::read(news);
    let buf = NEWS_TEXT_BUFFER;
    let (mut full, mut short) = ([0u8; 0xc8], [0u8; 0xc8]);
    r.player_name(&mut full, 1);
    r.player_name(&mut short, 5);
    let sp = short.as_ptr() as usize;
    if body == 0 {
        covered!("sbB_2 scout report headline");
        let tpl = match (r.count == 1, r.mode == 2) {
            (true, true) => 0xa7dd2c,   // "<player> impresses scout"
            (true, false) => 0xa710f4,  // "Scout report on <player>"
            (false, true) => 0xa7dcf8,  // "Scouts impressed by <player>"
            (false, false) => 0xa7dccc, // "Scouts watch <player>"
        };
        story_lang!(buf, tpl, sp);
        exe::text_set_string(out, buf as *const u8);
        if r.player_matches() {
            exe::text_add_link(out, short.as_ptr(), 0x7d7, r.player());
        }
        return;
    }
    covered!("sbB_2 scout report body");
    let mut position = [0u8; 0xc8];
    let pp = position.as_mut_ptr() as usize;
    let mut gender = exe::write_position_name(r.position, pp, 0xc8, 1);
    if !r.unmarked && ((3..=5).contains(&r.verdict[0]) || (3..=5).contains(&r.other_verdict[0])) {
        // the original passes a dword whose low byte is the gender and the rest the position mask's upper bytes
        gender = exe::write_player_description(read_i32(r.person.as_ptr() as usize + 0xc), r.position, r.strengths, pp, 0xc8,
            (r.position & 0xffff_ff00) | gender as u32, 1);
    }
    let words = ScoutWatchWords { full: full.as_ptr() as usize, position: pp, gender: gender as i8 as i32 };
    let mut score = [0u8; 0xc8];
    scout_watch_sentence(&r, &words, &mut score, out);
    if r.count == 1 {
        lone_scout_opinion(&r, out);
    } else {
        scouts_opinions(&r, sp, out);
    }
    scout_eligibility_note(&r, sp, out);
    if r.player_matches() {
        exe::text_add_link(out, full.as_ptr(), 0x7d7, r.player());
        exe::text_add_link(out, short.as_ptr(), 0x7d7, r.player());
    }
    if r.has_match != 0 {
        let (c1, c2) = (Club(r.game.club()), Club(r.game.opponent()));
        exe::text_add_link(out, (c1.addr() + club::NAME) as *const u8, 0x7d5, c1);
        let g = r.game.0.as_ptr() as usize;
        if exe::match_stats_fixture_entry_matches(read_usize(G_MATCH_STATS), r.game.fixture() as i32, read_i32(g + 0x11), read_i32(g + 0x15),
            read_i32(g), read_i32(g + 2)) != 0 {
            exe::text_add_link(out, score.as_ptr(), 0x7d3, r.game.fixture() as usize);
        }
        exe::text_add_link(out, (c2.addr() + club::NAME) as *const u8, 0x7d5, c2);
    }
    let (mut s_short, mut s_full) = ([0u8; 0xc8], [0u8; 0xc8]);
    for k in 0..r.count.clamp(0, 10) as usize {
        r.scout_name(k, s_short.as_mut_ptr() as usize, 5);
        r.scout_name(k, s_full.as_mut_ptr() as usize, 1);
        let s = r.scouts[k];
        let person = staff_at(s[3] as i32 as isize);
        if (s[3] as i32) > -1 && exe::database_staff_matches_names(person, s[0], s[1], s[2], 0usize) != 0 {
            exe::text_add_link(out, s_full.as_ptr(), 0x7d7, person);
            exe::text_add_link(out, s_short.as_ptr(), 0x7d7, person);
        }
    }
}

/// The player's full name, his position's text and its gender, for the watch sentence.
struct ScoutWatchWords {
    full: usize,
    position: usize,
    gender: i32,
}

/// The first paragraph of the body, set as the text: who watched the player, and the match (its score "<more>-<fewer>"
/// into `score`, for the link).
///
/// Without a match: "<scout> has been watching <age> year old <position> <player> during recent weeks." (0xa7dc34) or
/// "<three> of your scouts have been watching ..." (0xa7db94, the count in words, `exe::utils_number_to_words`). With a
/// match, the score and the result for the first club (win, draw, defeat; goals compared signed): without a round,
/// a stage or a reserve flag `SCOUT_MATCH_TEXTS`; otherwise the stage's name (reserve: "reserve" with gender 0x64; else
/// `exe::comp_util_format_comp_stage_round_label`, "Friendly" lower-cased, its gender
/// `exe::comp_util_get_label_gender`) and `SCOUT_STAGE_MATCH_TEXTS`, then the stage's link (0x7d0) to the competition.
/// The clubs by their gender and full name; one scout by his full name, several by the count in words with the age,
/// the position and its gender. The draws with a stage take the stage's gender twice, except the several-scouts mode 2
/// one.
unsafe fn scout_watch_sentence(r: &ScoutReportNews, w: &ScoutWatchWords, score: &mut [u8; 0xc8], out: usize) {
    let buf = NEWS_TEXT_BUFFER;
    let one = r.count == 1;
    let mut scout = [0u8; 0xc8];
    let mut count_words = [0u8; 0x32];
    let (sc, cw) = (scout.as_mut_ptr() as usize, count_words.as_mut_ptr() as usize);
    let who = |scout_name: bool| {
        if scout_name {
            r.scout_name(0, sc, 1);
        } else {
            exe::utils_number_to_words(r.count, cw as *mut u8, 0x32, 0);
        }
    };
    let (pg, age) = (w.gender, r.age as i32);
    if r.has_match == 0 {
        covered!("sbB_2 no match");
        if one {
            who(true);
            story_lang!(buf, 0xa7dc34, pg, pg, sc, age, w.position, w.full);
        } else {
            who(false);
            story_lang!(buf, 0xa7db94, pg, pg, cw, age, w.position, w.full);
        }
        exe::text_set_string(out, buf as *const u8);
        return;
    }
    let g = r.game.0.as_ptr() as usize;
    let staged = read_u16(g + 0xc) != 0 || read_u16(g + 0xe) != 0 || r.reserve_match != 0;
    let scp = score.as_mut_ptr() as usize;
    let (goals1, goals2) = r.game.goals();
    story_crt!(scp, 0x98c114, goals1.max(goals2) as i32, goals1.min(goals2) as i32); // "%d-%d"
    let (c1, c2) = (Club(r.game.club()), Club(r.game.opponent()));
    let (g1, g2) = (c1.gender_name() as i32, c2.gender_name() as i32);
    let (n1, n2) = (c1.addr() + club::NAME, c2.addr() + club::NAME);
    let result = if goals1 > goals2 { 0 } else if goals1 == goals2 { 1 } else { 2 };
    let mode = (r.mode != 2) as usize;
    if !staged {
        covered!("sbB_2 match");
        if one {
            who(true);
            story_lang!(buf, SCOUT_MATCH_TEXTS[0][mode][result], 0x64, 0x64, g1, g1, g2, g2, w.full, sc, n1, scp, n2);
        } else {
            who(false);
            story_lang!(buf, SCOUT_MATCH_TEXTS[1][mode][result], pg, pg, g1, g1, g2, g2, cw, age, w.position, w.full, n1, scp, n2);
        }
        exe::text_set_string(out, buf as *const u8);
        return;
    }
    covered!("sbB_2 match with a stage");
    let mut stage = [0u8; 0xc8];
    let stp = stage.as_mut_ptr() as usize;
    let sg = if r.reserve_match != 0 {
        story_lang!(stp, 0xa74bd0); // "reserve"
        0x64
    } else {
        let (round, phase) = (read_u32(g + 0xc), read_u32(g + 0xe));
        exe::comp_util_format_comp_stage_round_label(0usize, round, phase, 1, stage.as_mut_ptr(), 0xc8);
        if stage[..9] == *b"Friendly\0" {
            stage[0] = b'f'; // "Friendly" -> "friendly"
        }
        exe::comp_util_get_label_gender(0, round, phase, 1) as i8 as i32
    };
    let tpl = SCOUT_STAGE_MATCH_TEXTS[!one as usize][mode][result];
    if one {
        who(true);
        if result == 1 {
            story_lang!(buf, tpl, 0x64, 0x64, g1, g1, sg, sg, g2, g2, w.full, sc, n1, scp, stp, n2);
        } else {
            story_lang!(buf, tpl, 0x64, 0x64, g1, g1, sg, g2, g2, w.full, sc, n1, scp, stp, n2);
        }
    } else {
        who(false);
        if result == 1 && mode == 1 {
            story_lang!(buf, tpl, pg, pg, g1, g1, sg, sg, g2, g2, cw, age, w.position, w.full, n1, scp, stp, n2);
        } else {
            story_lang!(buf, tpl, pg, pg, g1, g1, sg, g2, g2, cw, age, w.position, w.full, n1, scp, stp, n2);
        }
    }
    exe::text_set_string(out, buf as *const u8);
    exe::text_add_link(out, stage.as_ptr(), 0x7d0, r.game.comp());
}

/// The opinion of a lone scout, appended, by his two verdicts (a = value / 8, c = value % 8), checked in this order: a 5
/// "recommended as an excellent signing"; c 5 (a 3 or more, or below 3); a 4; c 4; a 3; c 3; then with his short name a
/// 2, c 2, a 1; else "not good enough to play for <club>" with the report club's short gender and short name.
unsafe fn lone_scout_opinion(r: &ScoutReportNews, out: usize) {
    let buf = NEWS_TEXT_BUFFER;
    let mut scout = [0u8; 0xc8];
    let sc = scout.as_mut_ptr() as usize;
    r.scout_name(0, sc, 5);
    let (a, c) = (r.verdict[0], r.other_verdict[0]);
    covered!("sbB_2 lone scout opinion");
    let tpl = if a == 5 {
        0xa7c800 // "He is recommended as an excellent signing."
    } else if c == 5 {
        if a >= 3 { 0xa7c7ac } else { 0xa7c76c }
    } else if a == 4 {
        0xa7c744
    } else if c == 4 {
        0xa7c70c
    } else if a == 3 {
        0xa7c6dc
    } else if c == 3 {
        0xa7c6ac
    } else {
        let tpl = if a == 2 {
            0xa7c654 // "<scout> feels the player may be a useful addition to your squad."
        } else if c == 2 {
            0xa7c5ec
        } else if a == 1 {
            0xa7c598
        } else {
            let club = r.club();
            let g = club.short_gender_name() as i8 as i32;
            story_lang!(buf, 0xa7c51c, g, g, sc, club.addr() + club::SHORT_NAME); // "<scout> does not believe ... <club>"
            exe::text_append_string(out, buf);
            return;
        };
        story_lang!(buf, tpl, sc);
        exe::text_append_string(out, buf);
        return;
    };
    story_lang!(buf, tpl);
    exe::text_append_string(out, buf);
}

/// The category of each scout of a multi-scout report: 0 his verdict 5, then by the FIRST scout's verdicts (the
/// original's defect) 1 a ≥ 3 and c 5, 2 a < 3 and c 5, 3 a 4, 4 c 4, 5 a 3, 6 c 3, 7 a 2, 8 c 2, 9 a 1, 10 else.
unsafe fn scout_category(r: &ScoutReportNews, k: usize) -> u8 {
    if r.verdict[k] == 5 {
        return 0;
    }
    let (a, c) = (r.verdict[0], r.other_verdict[0]);
    match () {
        _ if a >= 3 && c == 5 => 1,
        _ if a < 3 && c == 5 => 2,
        _ if a == 4 => 3,
        _ if c == 4 => 4,
        _ if a == 3 => 5,
        _ if c == 3 => 6,
        _ if a == 2 => 7,
        _ if c == 2 => 8,
        _ if a == 1 => 9,
        _ => 10,
    }
}

/// The opinions of several scouts, one paragraph per category in order (`scout_category`), appended: one scout of
/// the category by his full name (`SCOUT_OPINION_TEXTS`; category 10 "not good enough to play for <club>", the report
/// club's short gender and short name); several by the list of their full names (`SCOUT_NAME_LISTS`) and
/// `SCOUTS_OPINION_TEXTS` (2 or more than 2; category 10: 0xa7b190 with 0x64 twice, 0xa7b254, with the player's short
/// name and the club). The lone scout's buffer is kept between categories, as the original's.
unsafe fn scouts_opinions(r: &ScoutReportNews, player: usize, out: usize) {
    let buf = NEWS_TEXT_BUFFER;
    let mut lone = [0u8; 0xc8];
    let scout = lone.as_mut_ptr() as usize;
    let n = r.count.clamp(0, 10) as usize;
    let mut category = [0u8; 10];
    let mut per = [0i8; 11];
    for k in 0..n {
        category[k] = scout_category(r, k);
        per[category[k] as usize] += 1;
    }
    let club = r.club();
    let (cg, cn) = (club.short_gender_name() as i8 as i32, club.addr() + club::SHORT_NAME);
    for cat in 0..11u8 {
        let many = per[cat as usize];
        if many == 1 {
            if let Some(k) = (0..n).find(|&k| category[k] == cat) {
                r.scout_name(k, scout, 1);
            }
            if cat < 10 {
                story_lang!(buf, SCOUT_OPINION_TEXTS[cat as usize], scout);
            } else {
                story_lang!(buf, 0xa7c10c, cg, cg, scout, cn); // "<scout> does not believe ... <club>"
            }
        } else if many > 1 {
            covered!("sbB_2 scouts opinions");
            let mut names = [[0u8; 0xc8]; 10];
            let mut j = 0;
            for k in (0..n).filter(|&k| category[k] == cat) {
                r.scout_name(k, names[j].as_mut_ptr() as usize, 1);
                j += 1;
            }
            let nm = |j: usize| names[j].as_ptr() as usize;
            let mut list = [0u8; 0x3e8];
            let lp = list.as_mut_ptr() as usize;
            match many {
                2 => story_lang!(lp, SCOUT_NAME_LISTS[0], nm(0), nm(1)),
                3 => story_lang!(lp, SCOUT_NAME_LISTS[1], nm(0), nm(1), nm(2)),
                4 => story_lang!(lp, SCOUT_NAME_LISTS[2], nm(0), nm(1), nm(2), nm(3)),
                5 => story_lang!(lp, SCOUT_NAME_LISTS[3], nm(0), nm(1), nm(2), nm(3), nm(4)),
                6 => story_lang!(lp, SCOUT_NAME_LISTS[4], nm(0), nm(1), nm(2), nm(3), nm(4), nm(5)),
                _ => story_lang!(lp, SCOUT_NAME_LIST_7, nm(0), nm(1), nm(2), nm(3), nm(4), nm(5), nm(6)),
            }
            if cat < 10 {
                let (two, more) = SCOUTS_OPINION_TEXTS[cat as usize];
                story_lang!(buf, if many > 2 { more } else { two }, lp);
            } else if many > 2 {
                story_lang!(buf, 0xa7b254, cg, cg, lp, player, cn);
            } else {
                story_lang!(buf, 0xa7b190, 0x64, 0x64, cg, cg, lp, player, cn);
            }
        } else {
            continue;
        }
        exe::text_append_string(out, buf);
    }
}

/// The eligibility paragraph, appended when written: 1 the work permit (granted or not; one scout without names,
/// several with the player's short name when granted); 2 the passport of the player's second nation ("British" for
/// England, Wales, Scotland and Northern Ireland, else its adjective, form 0x15) with his short name; else none.
unsafe fn scout_eligibility_note(r: &ScoutReportNews, player: usize, out: usize) {
    let buf = NEWS_TEXT_BUFFER;
    match r.eligibility {
        1 => {
            covered!("sbB_2 work permit");
            match (r.work_permit != 0, r.count == 1) {
                (true, true) => story_lang!(buf, 0xa711d0),
                (true, false) => story_lang!(buf, 0xa7b124, player),
                (false, true) => story_lang!(buf, 0xa71180),
                (false, false) => story_lang!(buf, 0xa7b0d8),
            }
        }
        2 => {
            covered!("sbB_2 passport");
            let nation = r.player().second_nation();
            let key = read_u32(nation.addr());
            let mut adjective = [0u8; 0xc8];
            let adj = adjective.as_mut_ptr() as usize;
            if [KEY_NATION_ENGLAND, KEY_NATION_WALES, KEY_NATION_SCOTLAND, KEY_NATION_NORTHERN_IRELAND].iter().any(|&k| key == read_u32(k)) {
                story_lang!(adj, 0xa712ac, 0xad9c64); // "British"
            } else {
                exe::nation_get_nationality_adjective(nation, adj, 0xc8, 0x15);
            }
            story_lang!(buf, 0xa71224, 0x64, 0x64, player, adj);
        }
        _ => write_u8(buf, 0),
    }
    if read_u8(buf) != 0 {
        exe::text_append_string(out, buf);
    }
}

/// Comparer for `write_scout_report_news_text` (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_scout_report_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_SCOUT_REPORT_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, body, out), |t| write_scout_report_news_text(this, news, body, t),
        || format!("write_scout_report_news_text(body {}, scouts {}, mode {})", body, exe::newsitem_get_slot(news, 0) as i32,
            exe::newsitem_get_slot(news, 1) as i32));
}

// ---------- sbD_1: the texts of the not-for-sale, dressing room unrest and unhappy-with-role stories (european_cup.cpp) ----------

/// A person written into four slots of a news item (as `set_news_person_slots` writes him): the id and the three name
/// ids (first, second, common).
#[derive(Clone, Copy)]
pub(crate) struct NewsPerson {
    pub(crate) id: u32,
    pub(crate) names: [u32; 3],
}

impl NewsPerson {
    /// Reads the person from slots `first`..`first + 3` of the news item (`exe::newsitem_get_slot`).
    pub(crate) unsafe fn read(news: usize, first: u32) -> Self {
        let slot = |k: u32| exe::newsitem_get_slot(news, k);
        NewsPerson { id: slot(first), names: [slot(first + 1), slot(first + 2), slot(first + 3)] }
    }

    /// Whether a person is there: the stories write −1 into the id slot for nobody.
    pub(crate) fn present(self) -> bool {
        self.id as i32 > -1
    }

    /// Formats the name into `buf` (`exe::database_format_name_from_ids`, room for the whole buffer): style 1 the full
    /// name, 5 the short one. Returns the buffer's address.
    pub(crate) unsafe fn format(self, buf: &mut [u8], style: u32) -> usize {
        exe::database_format_name_from_ids(self.names[0], self.names[1], self.names[2], buf.as_mut_ptr(), buf.len() as u32, style, self.id);
        buf.as_ptr() as usize
    }

    /// Links each of the formatted names to the person (`exe::text_add_link` with `kind`) when he still bears the names
    /// (`exe::database_staff_matches_names`).
    pub(crate) unsafe fn link(self, text: usize, names: &[usize], kind: u32) {
        let person = staff_at(self.id as i32 as isize);
        if exe::database_staff_matches_names(person, self.names[0], self.names[1], self.names[2], 0usize) != 0 {
            for &name in names {
                exe::text_add_link(text, name as *const u8, kind, person);
            }
        }
    }
}

/// Writes which newspaper carries a player's story into `buf`: the `local` template or the `national` one, with the
/// empty string for its comment. Returns the buffer's address.
pub(crate) unsafe fn story_newspaper(buf: &mut [u8; 0x34], local: bool, local_template: usize, national_template: usize) -> usize {
    story_lang!(buf.as_mut_ptr(), if local { local_template } else { national_template }, EMPTY_STRING);
    buf.as_ptr() as usize
}

/// Writes the text of a story about one player (slots 0..3) into the shared buffer [`PRAISE_TEXT_BUFFER`]: the body
/// with the full name (style 1) and the template `body_template` chooses from slot 5, or the headline with the short
/// name (style 5) and `headline`; the name is linked to the player (0x7da).
pub(crate) unsafe fn player_story_text(news: usize, body: u32, text: usize, body_template: impl FnOnce(u32) -> usize, headline: usize) {
    let player = NewsPerson::read(news, 0);
    let mut name = [0u8; 0x190];
    if body != 0 {
        exe::newsitem_get_slot(news, 4);
        let template = body_template(exe::newsitem_get_slot(news, 5));
        let full = player.format(&mut name, 1);
        story_lang!(PRAISE_TEXT_BUFFER, template, full);
    } else {
        let short = player.format(&mut name, 5);
        story_lang!(PRAISE_TEXT_BUFFER, headline, short);
    }
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    player.link(text, &[name.as_ptr() as usize], 0x7da);
}

/// Writes the headline or body of the story that a club will not sell a player (news 0xfbe): slots 0..3 the player,
/// 5 the club, 6 the wording and 7..10 the chairman (−1 in slot 7 when he is not quoted). The player's full name
/// (style 1) and short name (style 5) and, when quoted, the chairman's full name, each in 0x78 bytes; the text goes into
/// the shared buffer [`PRAISE_TEXT_BUFFER`] with the club's gender twice and short name first:
/// - headline: 0x9c4d00 ("<club> dismiss <player> transfer talk") with the short name;
/// - wording 0: with the chairman, 0x9c4ef4 (chairman, player) when his id is odd, otherwise 0x9c4df0 (player,
///   chairman, short name); without him 0x9c4d60 (player);
/// - wording 1: 0x9c5040 (chairman, player) or 0x9c4fb0 (player);
/// - any other wording: with the chairman, 0x9c52b8 with the gender of the club's stadium name, then the player, the
///   chairman, the short name and the stadium's name when the club has a stadium, otherwise 0x9c5184 (player,
///   chairman, short name); without him 0x9c5100 (player).
/// Links: both of the player's names to him (0x7d7, when he still bears the names), the chairman's name to him, and the
/// club's short name to the club (0x7d5).
/// Original: `news_not_for_sale_text` (0x587800, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_not_for_sale_text(news: usize, body: u32, text: usize) {
    let player = NewsPerson::read(news, 0);
    exe::newsitem_get_slot(news, 4);
    let club = club_at(exe::newsitem_get_slot(news, 5) as i32 as isize);
    let wording = exe::newsitem_get_slot(news, 6);
    let chairman = NewsPerson::read(news, 7);
    let (mut full_buf, mut short_buf, mut chairman_buf) = ([0u8; 0x78], [0u8; 0x78], [0u8; 0x78]);
    let full = player.format(&mut full_buf, 1);
    let short = player.format(&mut short_buf, 5);
    let quoted = chairman.present();
    let chair = if quoted { chairman.format(&mut chairman_buf, 1) } else { chairman_buf.as_ptr() as usize };
    let g = club.short_gender_name() as i8 as i32;
    let club_name = club.addr() + club::SHORT_NAME;
    let out = PRAISE_TEXT_BUFFER;
    if body == 0 {
        story_lang!(out, 0x9c4d00, g, g, club_name, short); // "<club> dismiss <player> transfer talk"
    } else {
        covered!("sbD_1 not for sale text body");
        match wording {
            0 if quoted && (chairman.id as i32) % 2 != 0 => story_lang!(out, 0x9c4ef4, g, g, club_name, chair, full),
            0 if quoted => story_lang!(out, 0x9c4df0, g, g, club_name, full, chair, short),
            0 => story_lang!(out, 0x9c4d60, g, g, club_name, full),
            1 if quoted => story_lang!(out, 0x9c5040, g, g, club_name, chair, full),
            1 => story_lang!(out, 0x9c4fb0, g, g, club_name, full),
            _ if quoted => {
                let stadium = club.stadium();
                if !stadium.is_null() {
                    let sg = stadium.gender_name() as i8 as i32;
                    story_lang!(out, 0x9c52b8, g, g, sg, club_name, full, chair, short, stadium.name_addr());
                } else {
                    story_lang!(out, 0x9c5184, g, g, club_name, full, chair, short);
                }
            }
            _ => story_lang!(out, 0x9c5100, g, g, club_name, full),
        }
    }
    exe::text_set_string(text, out as *const u8);
    player.link(text, &[full, short], 0x7d7);
    if quoted {
        chairman.link(text, &[chair], 0x7d7);
    }
    exe::text_add_link(text, club_name as *const u8, 0x7d5, club);
}

/// Writes the headline or body of the dressing room unrest story (news 0xbc7): slots 0..3 the player, 4..7 the other
/// party, 8 the kind and 9 the wording, into the shared buffer [`PRAISE_TEXT_BUFFER`].
/// - Body, with both full names (style 1, 0x190 bytes): kind 0 (a feud) the player alone in 0x9c5678, 0x9c55f0 or
///   0x9c5574 by the wording 0, 1 or 2, otherwise 0x9c550c; kind 1 0x9c5708 (player, other); any other kind, by the
///   wording, 0 0x9c5a3c (100, player, other), 1 0x9c59a4, 2 0x9c592c, 3 0x9c58a8, 4 0x9c5800, otherwise 0x9c577c
///   (player, other). Links: each name to its person (0x7da, when the names still match).
/// - Headline, with the player's short name (style 5): kind 0 "<player> in training ground bust-up" (0x9c5408) for
///   the wording 0 or 1, otherwise "<player> voices his concern" (0x9c5448); kind 1 "<player> speaks out on feud"
///   (0x9c5480); any other kind "<player> voices concern" (0x9c54b8) for the wording 1, 2 or 3, otherwise
///   "Dressing room unrest reported" (0x9c54ec). Link: the name to the player.
/// Original: `news_dressing_room_unrest_text` (0x587e90, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_dressing_room_unrest_text(news: usize, body: u32, text: usize) {
    let player = NewsPerson::read(news, 0);
    let out = PRAISE_TEXT_BUFFER;
    let mut player_buf = [0u8; 0x190];
    if body != 0 {
        let other = NewsPerson::read(news, 4);
        let kind = exe::newsitem_get_slot(news, 8);
        let wording = exe::newsitem_get_slot(news, 9);
        let mut other_buf = [0u8; 0x190];
        let a = player.format(&mut player_buf, 1);
        let b = other.format(&mut other_buf, 1);
        covered!("sbD_1 dressing room unrest text body");
        match kind {
            0 => {
                let template = match wording {
                    0 => 0x9c5678,
                    1 => 0x9c55f0,
                    2 => 0x9c5574,
                    _ => 0x9c550c,
                };
                story_lang!(out, template, a);
            }
            1 => story_lang!(out, 0x9c5708, a, b),
            _ if wording == 0 => story_lang!(out, 0x9c5a3c, 0x64, a, b),
            _ => {
                let template = match wording {
                    1 => 0x9c59a4,
                    2 => 0x9c592c,
                    3 => 0x9c58a8,
                    4 => 0x9c5800,
                    _ => 0x9c577c,
                };
                story_lang!(out, template, a, b);
            }
        }
        exe::text_set_string(text, out as *const u8);
        player.link(text, &[a], 0x7da);
        other.link(text, &[b], 0x7da);
    } else {
        let kind = exe::newsitem_get_slot(news, 8);
        let wording = exe::newsitem_get_slot(news, 9);
        let a = player.format(&mut player_buf, 5);
        match kind {
            0 if wording == 0 || wording == 1 => story_lang!(out, 0x9c5408, a), // "<player> in training ground bust-up"
            0 => story_lang!(out, 0x9c5448, a),                                 // "<player> voices his concern"
            1 => story_lang!(out, 0x9c5480, a),                                 // "<player> speaks out on feud"
            _ if (1..=3).contains(&wording) => story_lang!(out, 0x9c54b8, a),   // "<player> voices concern"
            _ => story_lang!(out, 0x9c54ec),                                    // "Dressing room unrest reported"
        }
        exe::text_set_string(text, out as *const u8);
        player.link(text, &[a], 0x7da);
    }
}

/// Writes the headline or body of the story that a player is unhappy with his role (news 0xbc8; slots 0..3 the player,
/// 5 whether he is transfer listed, read as a byte): the body 0x9c5b80 when he is listed, otherwise 0x9c5b00, with
/// his full name; the headline "<player> unhappy with role" (0x9c5ac8) with his short name (`player_story_text`).
/// Original: `news_unhappy_with_role_text` (0x5883f0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_unhappy_with_role_text(news: usize, body: u32, text: usize) {
    covered!("sbD_1 unhappy with role text");
    player_story_text(news, body, text, |listed| if listed as u8 != 0 { 0x9c5b80 } else { 0x9c5b00 }, 0x9c5ac8);
}

/// Comparers of the text writers: `compare_text_writer` (the original into the Text, the copy into a local one).
pub(crate) unsafe extern "C" fn compare_news_not_for_sale_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_NOT_FOR_SALE_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_not_for_sale_text(news, body, t), || format!("news_not_for_sale_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_dressing_room_unrest_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_DRESSING_ROOM_UNREST_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_dressing_room_unrest_text(news, body, t), || format!("news_dressing_room_unrest_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_unhappy_with_role_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_UNHAPPY_WITH_ROLE_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_unhappy_with_role_text(news, body, t), || format!("news_unhappy_with_role_text(body {})", body));
}

// ---------- sbD_2: the texts of the unhappy-with-training, feud settled and training report stories (european_cup.cpp) ----------

/// Writes the headline or body of the story that a player is unhappy with training (news 0xbcd; slots 0..3 the
/// player, 5 the drawn wording): the body 0x9c5ccc ("<player> is unhappy with his training schedule at the club.")
/// for a wording other than 0, otherwise 0x9c5c5c, with his full name; the headline "<player> unhappy with training"
/// (0x9c5c20) with his short name (`player_story_text`).
/// Original: `news_unhappy_with_training_text` (0x5886d0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_unhappy_with_training_text(news: usize, body: u32, text: usize) {
    covered!("sbD_2 unhappy with training text");
    player_story_text(news, body, text, |wording| if wording != 0 { 0x9c5ccc } else { 0x9c5c5c }, 0x9c5c20);
}

/// Writes the headline or body of the story that two feuding players settled their differences (news 0xbca; slots
/// 0..3 the player, 4..7 the other): both names, full (style 1) in the body 0x9c5d8c or short (style 5) in the headline
/// "<player> and <other> settle differences" (0x9c5d28), the other's formatted first; the text into the shared buffer
/// [`PRAISE_TEXT_BUFFER`]; each name linked to its person (0x7da, when the names still match).
/// Original: `news_feud_settled_text` (0x5889e0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_feud_settled_text(news: usize, body: u32, text: usize) {
    let player = NewsPerson::read(news, 0);
    let other = NewsPerson::read(news, 4);
    let style = if body != 0 { 1 } else { 5 };
    let (mut player_buf, mut other_buf) = ([0u8; 0x190], [0u8; 0x190]);
    let b = other.format(&mut other_buf, style);
    let a = player.format(&mut player_buf, style);
    let template = if body != 0 { 0x9c5d8c } else { 0x9c5d28 };
    covered!("sbD_2 feud settled text");
    story_lang!(PRAISE_TEXT_BUFFER, template, a, b);
    exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
    player.link(text, &[a], 0x7da);
    other.link(text, &[b], 0x7da);
}

/// Writes the headline or body of a coach's training report on a player (news 0x138d): slots 0..3 the player, 4..7
/// the reporting coach, 8 the assessment and 9 the kind (999 praise, otherwise criticism), into the shared buffer
/// [`PRAISE_TEXT_BUFFER`].
/// - Body, with both full names (style 1, 0x190 bytes, the coach's formatted first): praise, by the assessment, 0
///   0x9c5ea8 (100, coach, player), 1 0x9c5f64 (100, player, coach), otherwise 0x9c601c (coach, player); criticism,
///   by the assessment, 0 0x9c6454, 1 0x9c63b0, 2 0x9c62e0, 3 0x9c6234, 4 0x9c6154, otherwise 0x9c60d4, each with
///   (100, coach, player). Links: each name to its person (0x7da, when the names still match).
/// - Headline: when the player's id plus the assessment is even, "Training report from <coach>" (0x9c5e70) with
///   the coach's short name, linked to him; otherwise "<player> training report" (0x9c5e44) with the player's short
///   name, linked to him.
/// Original: `news_training_report_text` (0x588f00, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_training_report_text(news: usize, body: u32, text: usize) {
    let player = NewsPerson::read(news, 0);
    let coach = NewsPerson::read(news, 4);
    let assessment = exe::newsitem_get_slot(news, 8);
    let praise = exe::newsitem_get_slot(news, 9) == 0x3e7;
    let out = PRAISE_TEXT_BUFFER;
    let (mut coach_buf, mut player_buf) = ([0u8; 0x190], [0u8; 0x190]);
    if body != 0 {
        let c = coach.format(&mut coach_buf, 1);
        let p = player.format(&mut player_buf, 1);
        covered!("sbD_2 training report text body");
        if praise {
            match assessment {
                0 => story_lang!(out, 0x9c5ea8, 0x64, c, p),
                1 => story_lang!(out, 0x9c5f64, 0x64, p, c),
                _ => story_lang!(out, 0x9c601c, c, p),
            }
        } else {
            let template = match assessment {
                0 => 0x9c6454,
                1 => 0x9c63b0,
                2 => 0x9c62e0,
                3 => 0x9c6234,
                4 => 0x9c6154,
                _ => 0x9c60d4,
            };
            story_lang!(out, template, 0x64, c, p);
        }
        exe::text_set_string(text, out as *const u8);
        player.link(text, &[p], 0x7da);
        coach.link(text, &[c], 0x7da);
    } else if (assessment as i32).wrapping_add(player.id as i32) % 2 == 0 {
        let c = coach.format(&mut coach_buf, 5);
        story_lang!(out, 0x9c5e70, c); // "Training report from <coach>"
        exe::text_set_string(text, out as *const u8);
        coach.link(text, &[c], 0x7da);
    } else {
        let p = player.format(&mut player_buf, 5);
        story_lang!(out, 0x9c5e44, p); // "<player> training report"
        exe::text_set_string(text, out as *const u8);
        player.link(text, &[p], 0x7da);
    }
}

/// Comparers of the text writers: `compare_text_writer` (the original into the Text, the copy into a local one).
pub(crate) unsafe extern "C" fn compare_news_unhappy_with_training_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_UNHAPPY_WITH_TRAINING_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_unhappy_with_training_text(news, body, t), || format!("news_unhappy_with_training_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_feud_settled_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_FEUD_SETTLED_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_feud_settled_text(news, body, t), || format!("news_feud_settled_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_training_report_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_TRAINING_REPORT_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_training_report_text(news, body, t), || format!("news_training_report_text(body {})", body));
}

// ---------- sbD_3: the texts of the player-and-manager stories: thanks, turnaround and first-team chance (european_cup.cpp) ----------

/// Writes a headline about one player (slots 0..3) into `out`: his short name (style 5) in `template`, set into the
/// Text and linked to him (0x7da, when he still bears the names).
pub(crate) unsafe fn player_headline_text(news: usize, text: usize, out: &mut [u8], template: usize) {
    let player = NewsPerson::read(news, 0);
    let mut name = [0u8; 0x190];
    let short = player.format(&mut name, 5);
    story_lang!(out.as_mut_ptr(), template, short);
    exe::text_set_string(text, out.as_ptr());
    player.link(text, &[short], 0x7da);
}

/// Writes the headline or body of the story that a player credits his manager for his form (news 0xbde): slots 0..3
/// the player, 5 his fame (1 a local newspaper, otherwise a national one) and 6..9 the manager. Body: the template
/// 0x9c654c with (100, 0, 0, 100), the player's full name, the newspaper ("local"/"national", 0x9c666c/0x9c6640) and
/// the manager's full name, the player's name linked to him (0x7da, when the names still match). Headline:
/// "<player> thanks boss" (0x9c651c). The text goes into a frame buffer.
/// Original: `news_thanks_manager_text` (0x589480, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_thanks_manager_text(news: usize, body: u32, text: usize) {
    let mut out = [0u8; 0x1378];
    if body == 0 {
        player_headline_text(news, text, &mut out, 0x9c651c); // "<player> thanks boss"
        return;
    }
    let player = NewsPerson::read(news, 0);
    exe::newsitem_get_slot(news, 4);
    let fame = exe::newsitem_get_slot(news, 5);
    let manager = NewsPerson::read(news, 6);
    let (mut player_buf, mut manager_buf, mut paper_buf) = ([0u8; 0x190], [0u8; 0x190], [0u8; 0x34]);
    let p = player.format(&mut player_buf, 1);
    let m = manager.format(&mut manager_buf, 1);
    let paper = story_newspaper(&mut paper_buf, fame == 1, 0x9c666c, 0x9c6640);
    covered!("sbD_3 thanks manager text body");
    story_lang!(out.as_mut_ptr(), 0x9c654c, 0x64, 0, 0, 0x64, p, paper, m);
    exe::text_set_string(text, out.as_ptr());
    player.link(text, &[p], 0x7da);
}

/// Writes the headline or body of the story that a player is ecstatic at the win after a winless run (news 0xbe1):
/// slots 0..3 the player, 4 the club, 5 his fame, 6..9 the manager, 10 the opponent and 11 the length of the run.
/// Body: the run as a number (`FN_CRT_SPRINTF` "%d"), the player's and the manager's full names (the manager's is not
/// used) and the newspaper ("A local newspaper"/"A national newspaper", 0x9c6880/0x9c6844), then the template
/// 0x9c66d4 with the club's gender, short-name gender and the opponent's short-name gender (each twice), the
/// newspaper, the club's name, the player, the club's short name, the run and the opponent's short name. Links: the
/// player (0x7da, when the names still match), the club's short and long names to the club and the opponent's long
/// name to the opponent (0x7d5). Headline: "<player> ecstatic at turn of fortune" (0x9c6694). Frame buffers.
/// Original: `news_ecstatic_at_turnaround_text` (0x589880, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_ecstatic_at_turnaround_text(news: usize, body: u32, text: usize) {
    let mut out = [0u8; 0x1378];
    if body == 0 {
        player_headline_text(news, text, &mut out, 0x9c6694); // "<player> ecstatic at turn of fortune"
        return;
    }
    let player = NewsPerson::read(news, 0);
    let club = club_at(exe::newsitem_get_slot(news, 4) as i32 as isize);
    let fame = exe::newsitem_get_slot(news, 5);
    let manager = NewsPerson::read(news, 6);
    let opponent = club_at(exe::newsitem_get_slot(news, 10) as i32 as isize);
    let run = exe::newsitem_get_slot(news, 11);
    let mut number = [0u8; 0x64];
    story_crt!(number.as_mut_ptr(), 0x98806c, run); // "%d"
    let (mut player_buf, mut manager_buf, mut paper_buf) = ([0u8; 0x190], [0u8; 0x190], [0u8; 0x34]);
    let p = player.format(&mut player_buf, 1);
    manager.format(&mut manager_buf, 1);
    let paper = story_newspaper(&mut paper_buf, fame == 1, 0x9c6880, 0x9c6844);
    let g = club.gender_name() as i8 as i32;
    let sg = club.short_gender_name() as i8 as i32;
    let og = opponent.short_gender_name() as i8 as i32;
    let club_short = club.addr() + club::SHORT_NAME;
    covered!("sbD_3 ecstatic at turnaround text body");
    story_lang!(out.as_mut_ptr(), 0x9c66d4, g, g, sg, sg, og, og, paper, club.name_addr(), p, club_short, number.as_ptr(), opponent.addr() + club::SHORT_NAME);
    exe::text_set_string(text, out.as_ptr());
    player.link(text, &[p], 0x7da);
    exe::text_add_link(text, club_short as *const u8, 0x7d5, club);
    exe::text_add_link(text, club.name_addr() as *const u8, 0x7d5, club);
    exe::text_add_link(text, opponent.name_addr() as *const u8, 0x7d5, opponent);
}

/// Writes the headline or body of the story that a player is pleased with his first-team chance (news 0xbe2): slots
/// 0..3 the player, 4 the club, 5 his fame, 6..9 the manager and 10 the drawn wording (0 at smaller clubs). Body, with
/// the player's and the manager's full names and the newspaper ("a local newspaper"/"a national newspaper",
/// 0x9c6b8c/0x9c6b50): a drawn wording, 0x9c6a1c with the club's gender twice, its name, the player, the newspaper and
/// the manager; otherwise 0x9c68f0 with the club's gender and short-name gender (each twice), its name, the player,
/// the newspaper and its short name. Links: the player (0x7da, when the names still match) and the club's short and
/// long names to the club (0x7d5). Headline: "<player> pleased to have his chance" (0x9c68b4). Frame buffers.
/// Original: `news_pleased_with_chance_text` (0x589d60, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_pleased_with_chance_text(news: usize, body: u32, text: usize) {
    let mut out = [0u8; 0x1378];
    if body == 0 {
        player_headline_text(news, text, &mut out, 0x9c68b4); // "<player> pleased to have his chance"
        return;
    }
    let player = NewsPerson::read(news, 0);
    let club = club_at(exe::newsitem_get_slot(news, 4) as i32 as isize);
    let fame = exe::newsitem_get_slot(news, 5);
    let manager = NewsPerson::read(news, 6);
    let wording = exe::newsitem_get_slot(news, 10);
    let (mut player_buf, mut manager_buf, mut paper_buf) = ([0u8; 0x190], [0u8; 0x190], [0u8; 0x34]);
    let p = player.format(&mut player_buf, 1);
    let m = manager.format(&mut manager_buf, 1);
    let paper = story_newspaper(&mut paper_buf, fame == 1, 0x9c6b8c, 0x9c6b50);
    let g = club.gender_name() as i8 as i32;
    let club_short = club.addr() + club::SHORT_NAME;
    covered!("sbD_3 pleased with chance text body");
    if wording != 0 {
        story_lang!(out.as_mut_ptr(), 0x9c6a1c, g, g, club.name_addr(), p, paper, m);
    } else {
        let sg = club.short_gender_name() as i8 as i32;
        story_lang!(out.as_mut_ptr(), 0x9c68f0, g, g, sg, sg, club.name_addr(), p, paper, club_short);
    }
    exe::text_set_string(text, out.as_ptr());
    player.link(text, &[p], 0x7da);
    exe::text_add_link(text, club_short as *const u8, 0x7d5, club);
    exe::text_add_link(text, club.name_addr() as *const u8, 0x7d5, club);
}

/// Comparers of the text writers: `compare_text_writer` (the original into the Text, the copy into a local one).
pub(crate) unsafe extern "C" fn compare_news_thanks_manager_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_THANKS_MANAGER_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_thanks_manager_text(news, body, t), || format!("news_thanks_manager_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_ecstatic_at_turnaround_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_ECSTATIC_AT_TURNAROUND_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_ecstatic_at_turnaround_text(news, body, t), || format!("news_ecstatic_at_turnaround_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_pleased_with_chance_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_PLEASED_WITH_CHANCE_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_pleased_with_chance_text(news, body, t), || format!("news_pleased_with_chance_text(body {})", body));
}

// ---------- sbD_4: the texts of the award credit and FA fine stories (european_cup.cpp) ----------

/// Writes the headline or body of the story that a player credits his manager for an award (news 0xbe3): slots 0..3
/// the player, 4 the club, 5 his fame, 6..9 the manager and 10 the award (a 101-byte record of
/// [`G_STAFF_COMP_TABLE`]). Body, with the player's and the manager's full names and the newspaper ("a local
/// newspaper"/"a national newspaper", 0x9c6b8c/0x9c6b50): the template 0x9c6c0c with the club's gender twice, 0 twice,
/// the award's name gender twice, the club's name, the player, the newspaper, the manager and the award's name; links:
/// the player (0x7da, when the names still match) and the club's name to the club (0x7d5). Headline: "<player>
/// acknowledges his manager's contribution" (0x9c6bc0). Frame buffers.
/// Original: `news_credits_manager_for_award_text` (0x58a210, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_credits_manager_for_award_text(news: usize, body: u32, text: usize) {
    let mut out = [0u8; 0x1378];
    if body == 0 {
        player_headline_text(news, text, &mut out, 0x9c6bc0); // "<player> acknowledges his manager's contribution"
        return;
    }
    let player = NewsPerson::read(news, 0);
    let club = club_at(exe::newsitem_get_slot(news, 4) as i32 as isize);
    let fame = exe::newsitem_get_slot(news, 5);
    let manager = NewsPerson::read(news, 6);
    let award = read_usize(G_STAFF_COMP_TABLE).wrapping_add((exe::newsitem_get_slot(news, 10) as usize).wrapping_mul(0x65));
    let (mut player_buf, mut manager_buf, mut paper_buf) = ([0u8; 0x190], [0u8; 0x190], [0u8; 0x34]);
    let p = player.format(&mut player_buf, 1);
    let m = manager.format(&mut manager_buf, 1);
    let paper = story_newspaper(&mut paper_buf, fame == 1, 0x9c6b8c, 0x9c6b50);
    let g = club.gender_name() as i8 as i32;
    let ag = read_u8(award + 0x37) as i8 as i32; // the award's name gender
    covered!("sbD_4 credits manager for award text body");
    story_lang!(out.as_mut_ptr(), 0x9c6c0c, g, g, 0, 0, ag, ag, club.name_addr(), p, paper, m, award + 4); // +4: the award's name
    exe::text_set_string(text, out.as_ptr());
    player.link(text, &[p], 0x7da);
    exe::text_add_link(text, club.name_addr() as *const u8, 0x7d5, club);
}

/// Writes the headline or body of the story of the FA fining a club for its disciplinary record (news 0x178c): slots
/// 0 the club, 1..4 the manager, 5 the nation, 6 the kind and 7 the amount. Always first the nation's adjective
/// (`exe::nation_get_nationality_adjective`, 0x78 bytes, style 9) and the amount for display
/// (`exe::cash_get_display_amount` with 6, `exe::cash_format_money` into 500 bytes).
/// - Body: the manager's full name is formatted but not used; kind 0, the template 0x9c6ee0 with the nation's, the
///   club's and the club's short-name genders (each twice), the adjective, the club's name, the amount and its short
///   name; another kind, 0x9c6dac with the club's, the nation's and the short-name genders (each twice), the club's
///   name, the amount, the adjective and the short name. Links: the club's short and long names to the club (0x7d5).
/// - Headline: "<nationality> FA impose fine on <club>" (0x9c6d48) with the nation's and the short-name genders
///   (each twice), the nation's nationality and the club's short name; link: the club's name to the club.
/// Frame buffers.
/// Original: `news_fa_disciplinary_fine_text` (0x58a660, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_fa_disciplinary_fine_text(news: usize, body: u32, text: usize) {
    let club = club_at(exe::newsitem_get_slot(news, 0) as i32 as isize);
    let manager = NewsPerson::read(news, 1);
    let nation_id = exe::newsitem_get_slot(news, 5);
    let kind = exe::newsitem_get_slot(news, 6);
    let amount = exe::newsitem_get_slot(news, 7);
    let nation = Nation(read_usize(G_NATION_TABLE).wrapping_add((nation_id as usize).wrapping_mul(nation::SIZE)));
    let (mut adjective, mut money) = ([0u8; 0x78], [0u8; 0x1f4]);
    exe::nation_get_nationality_adjective(nation, adjective.as_mut_ptr() as usize, 0x78, 9);
    exe::cash_format_money(money.as_mut_ptr() as usize, 0x1f4, exe::cash_get_display_amount(&amount as *const u32, 6), 6);
    let ng = nation.gender_name() as i8 as i32;
    let sg = club.short_gender_name() as i8 as i32;
    let club_short = club.addr() + club::SHORT_NAME;
    let mut out = [0u8; 0x1378];
    let o = out.as_mut_ptr();
    if body != 0 {
        let mut name = [0u8; 0x190];
        manager.format(&mut name, 1);
        let g = club.gender_name() as i8 as i32;
        covered!("sbD_4 fa disciplinary fine text body");
        if kind == 0 {
            story_lang!(o, 0x9c6ee0, ng, ng, g, g, sg, sg, adjective.as_ptr(), club.name_addr(), money.as_ptr(), club_short);
        } else {
            story_lang!(o, 0x9c6dac, g, g, ng, ng, sg, sg, club.name_addr(), money.as_ptr(), adjective.as_ptr(), club_short);
        }
        exe::text_set_string(text, out.as_ptr());
        exe::text_add_link(text, club_short as *const u8, 0x7d5, club);
        exe::text_add_link(text, club.name_addr() as *const u8, 0x7d5, club);
    } else {
        story_lang!(o, 0x9c6d48, ng, ng, sg, sg, nation.addr() + nation::NATIONALITY, club_short); // "<nationality> FA impose fine on <club>"
        exe::text_set_string(text, out.as_ptr());
        exe::text_add_link(text, club.name_addr() as *const u8, 0x7d5, club);
    }
}

/// Comparers of the text writers: `compare_text_writer` (the original into the Text, the copy into a local one).
pub(crate) unsafe extern "C" fn compare_news_credits_manager_for_award_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_CREDITS_MANAGER_FOR_AWARD_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_credits_manager_for_award_text(news, body, t), || format!("news_credits_manager_for_award_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_fa_disciplinary_fine_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_FA_DISCIPLINARY_FINE_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_fa_disciplinary_fine_text(news, body, t), || format!("news_fa_disciplinary_fine_text(body {})", body));
}

// ---------- sbG_4: the replies to a friendly tournament's invitations (friendly.cpp) ----------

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
    if exe::friendly_is_club_free_on_date(this, (tournament + tournament_slot::START_DATE) as *mut [u8; 8], club, read_u8(tournament + tournament_slot::KIND) as u32) == 0 {
        return false;
    }
    let (theirs, ours) = (read_usize(club + club::NATION), read_usize(host + club::NATION));
    if theirs == 0 || ours == 0 {
        return false;
    }
    let mut pull = if theirs == ours { read_f64(rdata::F64_1_65) } else { read_f64(0x96af18) }; // sbG_4: 1.52625 abroad
    if read_u8(theirs + nation::ACTUAL_REGION) != read_u8(ours + nation::ACTUAL_REGION) {
        pull *= read_f64(rdata::F64_0_85);
    }
    if read_usize(theirs + nation::CONTINENT) != read_usize(ours + nation::CONTINENT) {
        pull *= read_f64(rdata::F64_0_85);
    }
    let city = |c: usize| if Club(c).stadium().0 != 0 { Club(c).stadium().city() } else { 0 };
    let (far, near) = (city(club), city(host));
    if far != 0 && near != 0 {
        let d_lon = City(far).longitude() - City(near).longitude();
        let d_lat = City(far).latitude() - City(near).latitude();
        let distance = (d_lat * d_lat + d_lon * d_lon).sqrt();
        let one = read_f64(rdata::F64_1);
        pull *= read_i32(club + club::MIN_ATTENDANCE) as f64 / ((distance * read_f64(rdata::F64_0_55) + one) * read_f64(0x96af10)) + one; // 60000
    }
    let (theirs, ours) = (read_i16(club + club::REPUTATION) as i32, read_i16(host + club::REPUTATION) as i32);
    let refuses = !(ours as f64 >= theirs as f64 / pull) && !(pull * read_f64(rdata::F64_600) >= theirs.wrapping_sub(ours) as f64);
    !refuses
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
    let host = read_usize(t + tournament_slot::HOST);
    let host_nation = read_usize(host + club::NATION);
    let continent = if host_nation != 0 { read_usize(host_nation + nation::CONTINENT) } else { 0 };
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
            let code: u8 = if friendly_tournament_reply_accepted(this, t, host, c) {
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
            exe::newsitem_set_slot(n, 0, read_u32(host));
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
        create_friendly_tournament_comp(this, t, host, host_nation, continent);
    }
}

/// The competition of a friendly tournament whose invitations were all accepted (the second half of
/// `friendly_process_tournament_replies`): its record filled, the MiniCup or MiniLeague built and registered.
pub(crate) unsafe fn create_friendly_tournament_comp(this: usize, t: usize, host: usize, host_nation: usize, continent: usize) {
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
    copy_c_string(record + 0x53, FRIENDLY_TOURNAMENT_TAG); // the short tag
    write_i32(record, id);
    write_usize(record + competition::CONTINENT, continent);
    write_usize(record + competition::NATION, common);
    write_u32(record + competition::FOREGROUND_COLOUR, read_u32(host + club::FORE_COLOUR1));
    write_u32(record + competition::BACKGROUND_COLOUR, read_u32(host + club::BACK_COLOUR1));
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
        let tiebreaks = [read_u8(t + 0xe), 1, 2, 3]; // +0xe: the first tie-break code
        let promotion = [0u8; 4];
        let p = exe::crt_operator_new(0xf6);
        let r = if p != 0 {
            let build: unsafe extern "thiscall" fn(usize, u32, usize, usize, usize, u32, u32, usize, usize, u32, u32, u32) -> usize = core::mem::transmute(FN_MINI_LEAGUE_AT);
            build(p, count as u16 as u32, places, record, start, read_u8(t + 0xd) as u32, 1, tiebreaks.as_ptr() as usize, promotion.as_ptr() as usize, year, sides, flags) // +0xd: the win points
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

// ---------- sbH_3: what a date holds for a club in the friendlies (friendly.cpp) ----------

/// The answers of Friendly::get_club_date_status: the date is free, taken (or too close to something), in a
/// tournament already created (2) or not yet (3), one of the chosen dates, the day of a friendly, or the day of a
/// scheduled request.
const DATE_FREE: u8 = 1;
const DATE_TAKEN: u8 = 2;
const DATE_CHOSEN: u8 = 4;
const DATE_FRIENDLY: u8 = 5;
const DATE_REQUEST: u8 = 6;
/// The tournament kind of a request for dates (`kind` 0xb): the chosen dates are checked instead of the club's own.
const KIND_DATE_REQUEST: u8 = 0xb;
/// A node of the scheduled slot list (`friendly::SCHEDULED_SLOT_LIST`): the club +0, the slot count +8 (a signed byte)
/// and the slots from +9, 0x19 bytes each (a date +0 and the requesting club +0xc, as a friendly match record).
const SCHEDULED_SLOT_COUNT: usize = 0x8;
const SCHEDULED_SLOTS: usize = 0x9;
const SCHEDULED_SLOT_SIZE: usize = 0x19;

/// `date` moved `days` back (Date::sub_days `exe::date_sub_days`, into a new date).
unsafe fn days_before(date: usize, days: u32) -> [u8; 8] {
    let mut out = [0u8; 8];
    exe::date_sub_days(date, out.as_mut_ptr() as usize, days);
    out
}

/// `date` moved `days` on (Date::add_days `exe::date_add_days`, into a new date).
unsafe fn days_after(date: usize, days: u32) -> [u8; 8] {
    let mut out = [0u8; 8];
    exe::date_add_days(date, out.as_mut_ptr() as usize, days);
    out
}

/// The address of a local date.
fn at(d: &[u8; 8]) -> usize {
    d.as_ptr() as usize
}

/// True if `date` lies strictly between `start` and `end` (`compare_dates`: the year unsigned, then the day signed).
unsafe fn strictly_between(date: usize, start: &[u8; 8], end: &[u8; 8]) -> bool {
    compare_dates(at(start), date) < 0 && compare_dates(at(end), date) > 0
}

/// True if `date` is less than a week ahead: today (`G_CURRENT_DATE`) after `date` − 7 days.
unsafe fn sooner_than_a_week(date: usize) -> bool {
    compare_dates(G_CURRENT_DATE, at(&days_before(date, 7))) > 0
}

/// The 8-byte date `k` of the chosen dates `chosen`.
fn chosen_date(chosen: usize, k: i32) -> usize {
    chosen.wrapping_add((k as usize).wrapping_mul(8))
}

/// The tournament slots (`friendly::TOURNAMENT_SLOTS`, 127 of `tournament_slot::SIZE`) in use (`tournament_slot::HOST`)
/// with `club` among their four invited clubs (`tournament_slot::INVITED_CLUBS`).
unsafe fn club_tournament_slots(this: Friendly, club: usize) -> impl Iterator<Item = usize> {
    (0..0x7f).map(move |i| this.addr() + friendly::TOURNAMENT_SLOTS + i * 0x69).filter(move |&slot| {
        read_usize(slot + tournament_slot::HOST) != 0 && (0..4).any(|j| read_usize(slot + tournament_slot::INVITED_CLUBS + 4 * j) == club)
    })
}

/// The rest days of a tournament kind byte (`friendly_get_rest_days_for_kind`: 2 for kinds 1 and 10, 3 for kind 2, 1
/// for kinds 0, 3, 4 and 11; any other: the friendly.cpp box of line 0xf18 and 1).
unsafe fn rest_days(kind: u8) -> u32 {
    friendly_get_rest_days_for_kind(kind as u32) as u32
}

/// What `friendly_get_club_date_status` answers, worked out without side effects but for the list cursors: the value
/// and the three outputs, or the friendly match to take out of the list before asking again (`retry`).
struct ClubDateStatus {
    value: u8,
    tournament: usize,
    friendly: usize,
    request: usize,
    retry: usize,
}

impl ClubDateStatus {
    fn answer(value: u8) -> Self {
        ClubDateStatus { value, tournament: 0, friendly: 0, request: 0, retry: 0 }
    }
}

/// The tournaments: first a tournament whose window (its start date − 1 to the start + its kind's rest days) holds the
/// date strictly: the slot, and 2 if its competition exists (`tournament_slot::COMPETITION`), 3 if not. Then the wider
/// windows (the start − the rest days of `kind` − 1 to the start + its kind's rest days + 1, strictly): 2.
unsafe fn tournament_status(this: Friendly, club: usize, date: usize, kind: u32) -> Option<ClubDateStatus> {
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
unsafe fn friendly_status(this: Friendly, club: usize, date: usize) -> Option<ClubDateStatus> {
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
        if same_date(m + friendly_match::DATE, date) && exe::friendly_is_club_free_on_date(this.addr(), date as *mut [u8; 8], other, 0) == 0 {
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
unsafe fn request_status(this: Friendly, club: usize, date: usize) -> Option<ClubDateStatus> {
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
unsafe fn date_request_status(this: Friendly, club: usize, date: usize, chosen: usize, n: i16) -> u8 {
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
            if exe::friendly_is_club_free_on_date(this.addr(), day.as_mut_ptr() as *mut [u8; 8], club, 0) == 0 {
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
unsafe fn club_date_status_plan(this: Friendly, club: usize, date: usize, chosen: usize, n: i16, kind: u32, check_stadium: u32) -> ClubDateStatus {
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
        if exe::friendly_is_club_free_on_date(this.addr(), date as *mut [u8; 8], club, 0) == 0 {
            return ClubDateStatus::answer(DATE_TAKEN);
        }
    } else {
        if exe::friendly_is_club_free_on_date(this.addr(), date as *mut [u8; 8], club, kind) == 0 {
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

// ---------- cx02_4: the round set-up of the League Cup and the Charity Shield, and the Auto Windscreens Shield progress (fra_cup.cpp, eng_fa_trophy.cpp, eng_auto_cup.cpp) ----------

/// The body of the cups' `set_up_rounds` (virtual `comp_vtable::SET_UP_RULES`) that only set the prize fund: the prize
/// fund (`cup::PRIZE_FUND`) first, then the round table of stage −1 built through the class's own virtual
/// `comp_vtable::CREATE_SCHEDULE` into `cup::ROUND_TABLE` (`build_cup_round_table_by_vtable`; the table is not
/// checked). The bench is not touched. Returns 1.
pub(crate) unsafe fn set_up_prize_rounds(this: Cup, prize: i32) -> i32 {
    this.set_prize_fund(prize);
    build_cup_round_table_by_vtable(this);
    1
}

/// Comparer of the `set_up_rounds` that build the round table: side by side over the prize fund, the stage label and
/// round count (the two words the virtual writes) and the bench bytes, the returns and the bytes the round tables
/// write (`eng_cc_cup_written_round_bytes`); the copy's table is freed and the original's kept.
pub(crate) unsafe fn compare_set_up_prize_rounds(name: &str, this: Cup, original: impl FnOnce() -> i32, copy: impl FnOnce() -> i32) -> i32 {
    let (to, tr) = (core::cell::Cell::new(0usize), core::cell::Cell::new(0usize));
    let before = this.round_table();
    let regions = [(this.addr() + cup::PRIZE_FUND, 4usize), (this.addr() + cup::STAGE_LABEL, 4), (this.addr() + cup::SUBSTITUTES_NAMED, 2)];
    let (a, b, same, _, _) = crate::comparison::side_by_side(&regions, || {
        let r = original();
        to.set(this.round_table());
        this.set_round_table(before);
        r
    }, || {
        let r = copy();
        tr.set(this.round_table());
        this.set_round_table(to.get());
        r
    });
    let (to, tr) = (to.get(), tr.get());
    let n = this.round_count();
    let table = if to != 0 && tr != 0 { eng_cc_cup_written_round_bytes(to, n) == eng_cc_cup_written_round_bytes(tr, n) } else { to == 0 && tr == 0 };
    if tr != 0 && tr != to {
        exe::crt_free(tr);
    }
    SCOREBOARD.record(same && a == b && table, || format!("{}({:#x}) returned {} x {} memory {} table {}", name, this.addr(), a, b, same, table));
    a
}

/// The rounds of the cups that share this virtual (the Coupe de France, the English League Cup, the German Cup, the
/// Scottish FA and League Cups, the Spanish Cup and the US Open Cup): a prize fund of 1,000,000 and the round table
/// (`set_up_prize_rounds`). Returns 1.
/// Original: `FraCup::set_up_rounds` (0x5bb000, fra_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fra_cup_set_up_rounds(this: usize) -> i32 {
    covered!("cx02_4 cup rounds with a 1,000,000 prize fund");
    set_up_prize_rounds(Cup(this), 1_000_000)
}

/// The rounds of the FA Trophy and the Charity Shield (the same virtual): a prize fund of 300,000 and the round table
/// (`set_up_prize_rounds`). Returns 1.
/// Original: `EngFaTrophy::set_up_rounds` (0x571650, eng_fa_trophy.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn eng_fa_trophy_set_up_rounds(this: usize) -> i32 {
    covered!("cx02_4 cup rounds with a 300,000 prize fund");
    set_up_prize_rounds(Cup(this), 300_000)
}

/// Stores a club's progress codes in its Auto Windscreens Shield statistics entry (`Comp_Stats::find_club_entry`, not
/// checked): in the sections (stage, a signed byte, below 1) each code n becomes 2n − 1 (byte arithmetic), the
/// section's place on the cup-wide scale [inference]; in the final the codes as they come. The current code goes to
/// `comp_stats_club::CURRENT_POSITION`, the best to `BEST_POSITION`, the worst to `WORST_POSITION`.
/// Original: `EngAutoCup::set_club_progress` (0x56c240, eng_auto_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn eng_auto_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let entry = CompStatsClub(exe::comp_stats_find_club_entry(League(this).comp_stats(), club));
    let (mut current, mut best, mut worst) = (current as u8, best as u8, worst as u8);
    if (stage as u8 as i8) < 1 {
        covered!("cx02_4 auto windscreens section progress");
        current = (current << 1).wrapping_sub(1);
        best = (best << 1).wrapping_sub(1);
        worst = (worst << 1).wrapping_sub(1);
    }
    entry.set_best_position(best);
    entry.set_current_position(current);
    entry.set_worst_position(worst);
}

pub(crate) unsafe extern "thiscall" fn compare_fra_cup_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_FRA_CUP_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("fra_cup_set_up_rounds", Cup(this), || o(this), || fra_cup_set_up_rounds(this))
}

pub(crate) unsafe extern "thiscall" fn compare_eng_fa_trophy_set_up_rounds(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_ENG_FA_TROPHY_SET_UP_ROUNDS);
    compare_set_up_prize_rounds("eng_fa_trophy_set_up_rounds", Cup(this), || o(this), || eng_fa_trophy_set_up_rounds(this))
}

/// Comparer of the `set_club_progress` routines: side by side over the club's three progress bytes in the statistics
/// (the entry looked up before; without statistics or entry, only the original).
pub(crate) unsafe fn compare_club_progress(name: &str, this: usize, club: usize, stage: u32, original: impl FnOnce(), copy: impl FnOnce()) {
    let stats = League(this).comp_stats();
    let entry = if stats != 0 { exe::comp_stats_find_club_entry(stats, club) } else { 0 };
    if entry == 0 {
        return original();
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(entry + comp_stats_club::CURRENT_POSITION, 3)], original, copy);
    SCOREBOARD.record(same, || format!("{}({:#x}, stage {}): original {:x?} copy {:x?}", name, club, stage as u8 as i8, mo, mr));
}

pub(crate) unsafe extern "thiscall" fn compare_eng_auto_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ENG_AUTO_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("eng_auto_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || eng_auto_cup_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx02_5: the Auto Windscreens Shield fate news (eng_auto_cup.cpp) ----------

/// Writes the news text of a club's fate in the Auto Windscreens Shield. With a news object (`news`), the cup tie
/// result news whatever the stage (`exe::comp_util_write_cup_tie_result_news`(club id, a5, a8, outcome, a6, text)).
/// Without one: a section winner (stage −1 or 0, outcome 1) gets the headline "{club} through to {competition} final"
/// (`FN_LANGLIB_SPRINTF` into the shared buffer 0xde1f64 with the template 0x9c41bc: the club's gender byte twice, the
/// competition's gender byte twice, the club's name and the competition's name), set into `text`
/// (`exe::text_set_string`) with a link to the club (0x7d5) and one to the competition (0x7d0); any other fate goes
/// to `Comp::build_fate_news_text` with the same arguments but a7 and the news object 0.
/// Original: `EngAutoCup::build_fate_news_text` (0x56b2b0, eng_auto_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn eng_auto_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    if news != 0 {
        return exe::comp_util_write_cup_tie_result_news(club_id, a5, a8, outcome, a6, text);
    }
    let section = stage as u8 == 0xff || stage as u8 == 0;
    if section && outcome as u8 == 1 {
        covered!("cx02_5 auto windscreens section winner");
        let competition = League(this).competition();
        let club = club_at(club_id as isize);
        let (club_gender, comp_gender) = (read_i8(club.addr() + 0x52) as i32, read_i8(competition.addr() + 0x52) as i32); // the names' gender bytes
        story_lang!(0xde1f64, 0x9c41bc, club_gender, club_gender, comp_gender, comp_gender, club.addr() + 0x38, competition.addr() + 0x38);
        exe::text_set_string(text, 0xde1f64usize as *const u8);
        let club = club_at(club_id as isize);
        exe::text_add_link(text, (club.addr() + 0x38) as *const u8, 0x7d5, club.addr());
        exe::text_add_link(text, (competition.addr() + 0x38) as *const u8, 0x7d0, competition.addr());
        return;
    }
    exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, a5 as usize, a6, 0, a8, 0, text);
}

/// Comparer for `eng_auto_cup_build_fate_news_text`: the section winner's headline (no news object) side by side with
/// `compare_text_writer` (the original into the caller's Text, the copy into a local one); the other paths, which pass
/// the news object or the text on to the generic news, only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_eng_auto_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_ENG_AUTO_CUP_BUILD_FATE_NEWS_TEXT);
    if news == 0 && (stage as u8 == 0xff || stage as u8 == 0) && outcome as u8 == 1 && text != 0 {
        return compare_text_writer(text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
            |t| eng_auto_cup_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t),
            || format!("eng_auto_cup_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, stage as u8 as i8));
    }
    o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)
}

// ---------- cx04_4: the Intertoto Cup's fate news text (intertoto_cup.cpp) ----------

/// Writes the news text of a club's fate in the Intertoto Cup. Outcome 1 (it goes through): with `news`, the cup tie
/// result news (`exe::comp_util_write_cup_tie_result_news`(club_id, fixture, a8, 1, a6, text)); without, the text
/// 0x9e9e54 ("{club} qualify for {competition}") with the UEFA Cup's short name and its link
/// (`european_cup_fate_text`, the UEFA Cup's record by `KEY_CLUB_COMP_UEFA_CUP`). Any other outcome: the base
/// competition's text (`exe::comp_build_fate_news_text` with the same arguments and 0 for a7).
/// Original: `IntertotoCup::build_fate_news_text` (0x633af0, intertoto_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn intertoto_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    if outcome as u8 != 1 {
        return exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, fixture, a6, 0, a8, news, text);
    }
    if news != 0 {
        return exe::comp_util_write_cup_tie_result_news(club_id, fixture as u32, a8, 1, a6, text);
    }
    covered!("cx04_4 intertoto qualify text");
    let uefa = read_usize(G_CLUB_COMP_TABLE).wrapping_add(read_usize(KEY_CLUB_COMP_UEFA_CUP).wrapping_mul(NEWS_COMP_SIZE));
    european_cup_fate_text(text, club_id, 0x9e9e54, read_u8(uefa + 0x52), uefa + 0x38, uefa);
}

/// Comparer for `intertoto_cup_build_fate_news_text`: the path that only writes the text (outcome 1 without `news`)
/// side by side with `compare_text_writer`; the others (the base text and the cup tie news) only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_intertoto_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, fixture: usize, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_INTERTOTO_CUP_BUILD_FATE_NEWS_TEXT);
    if outcome as u8 != 1 || news != 0 || text == 0 {
        return o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, text),
        |t| intertoto_cup_build_fate_news_text(this, club_id, outcome, stage, a4, fixture, a6, a7, a8, news, t),
        || format!("intertoto_cup_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, stage as u8 as i8));
}

// ---------- cx04_7: the scout watching, dressing room unrest and unhappy-with-role stories (european_cup.cpp) ----------

/// The size of a news item built on the stack (NewsItem::NewsItem, the frames' 0xe0 bytes).
const LOCAL_NEWS_WORDS: usize = 0x38;

/// Builds a news item of `kind` in `item` (`exe::new_newsitem`(item, kind, 0)) and returns its address.
unsafe fn new_local_news(item: &mut [u32; LOCAL_NEWS_WORDS], kind: u32) -> usize {
    let n = item.as_mut_ptr() as usize;
    exe::new_newsitem(n, kind, 0);
    n
}

/// Where a story goes: the club's manager (`exe::news_send_to_club_manager`, club scope 0), the nation's managers
/// (`exe::news_send_to_nation_managers`, scope 2) or every manager (`exe::news_send_to_all_managers`, scope 4).
#[derive(Clone, Copy)]
enum StoryTo {
    Club(usize),
    Nation(usize),
    All,
}

/// The rehearsal of the story posters' comparer: the copy builds the news item but, instead of sending it, keeps it with
/// its scope in `STORY_PLANNED`.
static STORY_DRY_RUN: AtomicBool = AtomicBool::new(false);
static mut STORY_PLANNED: Option<(u8, [u8; 0xe0])> = None;

/// Sends a story built on the stack (`n`) where `to` says; in the comparer's rehearsal, keeps it instead.
unsafe fn post_story(n: usize, to: StoryTo) {
    if STORY_DRY_RUN.load(Relaxed) {
        let mut item = [0u8; 0xe0];
        core::ptr::copy_nonoverlapping(n as *const u8, item.as_mut_ptr(), 0xe0);
        let reach = match to {
            StoryTo::Club(_) => 0,
            StoryTo::Nation(_) => 2,
            StoryTo::All => 4,
        };
        *core::ptr::addr_of_mut!(STORY_PLANNED) = Some((reach, item));
        return;
    }
    let news = read_usize(G_NEWS);
    match to {
        StoryTo::Club(c) => exe::news_send_to_club_manager(news, n, c),
        StoryTo::Nation(x) => exe::news_send_to_nation_managers(news, n, x),
        StoryTo::All => exe::news_send_to_all_managers(news, n),
    };
}

/// The comparer of the story posters: the copy runs first as a rehearsal (`STORY_DRY_RUN`: it builds the story without
/// sending it; its draws not counted), then the generator is put back and the original runs. Must hold: the copy's
/// draws are the beginning of the original's (a holiday auto-reply may draw after the delivery); each human manager's
/// inbox (News +8: 12 bytes per human, ring start at +0, next slot at +4) that advanced received the copy's story (type
/// +0..4, data and date +5..0xd6, scope +0xde); with no story planned, no inbox advances.
unsafe fn compare_story_post(name: &str, original: impl FnOnce(), copy: impl FnOnce()) {
    let news = read_usize(G_NEWS);
    let inboxes = if news != 0 { read_usize(news + 8) } else { 0 };
    let before_inboxes: Vec<(i32, i32)> = if inboxes != 0 { (0..0x10).map(|k| (read_i32(inboxes + 12 * k), read_i32(inboxes + 12 * k + 4))).collect() } else { Vec::new() };
    let rng = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS.to_vec());
    *core::ptr::addr_of_mut!(STORY_PLANNED) = None;
    STORY_DRY_RUN.store(true, Relaxed);
    let (_, rr) = crate::rng::trace(|| crate::rng::without_counting(copy));
    STORY_DRY_RUN.store(false, Relaxed);
    let planned = (*core::ptr::addr_of_mut!(STORY_PLANNED)).take();
    rng.write_back();
    let (_, ro) = crate::rng::trace(original);
    let (mut delivered, mut same_story) = (0, true);
    let inboxes = if news != 0 { read_usize(news + 8) } else { 0 };
    if inboxes != 0 && before_inboxes.len() == 0x10 {
        for (k, &(start, slot)) in before_inboxes.iter().enumerate() {
            let e = inboxes + 12 * k;
            if read_i32(e + 4) == slot && read_i32(e) == start {
                continue;
            }
            delivered += 1;
            let v = if start == -1 { read_i32(e) } else { slot }; // the first news item opens the ring at the start
            let g = core::slice::from_raw_parts(read_usize(news).wrapping_add((v as usize).wrapping_mul(0xdf)) as *const u8, 0xdf);
            same_story &= match &planned {
                Some((reach, item)) => g[0..4] == item[0..4] && g[5..0xd6] == item[5..0xd6] && g[0xde] == *reach,
                None => false,
            };
        }
    }
    let same = ro.len() >= rr.len() && ro[..rr.len()] == rr[..] && same_story && (planned.is_some() || delivered == 0);
    SCOREBOARD.record(same, || format!("{}: original draws {:?} rust draws {:?}; planned {} delivered {} same story {}", name, ro, rr, planned.is_some(), delivered, same_story));
}

/// Creates the story that a club's scout watched a player (news 0xfbd) and sends it to the manager of the player's club.
///
/// `news_create_scout_watching_story(player, club)`: nothing without a player, a player sheet (`.player()`), a club job
/// (`.club_job()`) or a watching club. The draw (`exe::utils_random`(3)) comes first; then the news: the player
/// (`set_news_person_slots`, slots 0..3), the watching club's id (4), the player's club id (5) and the draw (6). Sent
/// only when the watching club is in season (`exe::club_is_in_season` with `G_CURRENT_DATE`), the player is not injured
/// (`exe::injury_get_player_injury` on `G_INJURY`, when there is one) and he has a selection slot (signed
/// `exe::tactics_find_selection_slot`(`G_TACTICS`, club, player, 0) not negative): to the player's club manager
/// (`post_story`). SEH frame for the local news, no destructor.
/// Original: `news_create_scout_watching_story` (0x587220, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_create_scout_watching_story(player: usize, club: usize) {
    let player = Staff(player);
    if player.is_null() || player.player().is_null() || player.club_job().is_null() || club == 0 {
        return;
    }
    let draw = exe::utils_random(3);
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0xfbd);
    set_news_person_slots(n, 0, player);
    set_news_slot(n, 4, read_u32(club));
    set_news_slot(n, 5, read_u32(player.club_job().addr()));
    set_news_slot(n, 6, draw as u32);
    if exe::club_is_in_season(club, G_CURRENT_DATE) == 0 {
        return;
    }
    let injury = read_usize(G_INJURY);
    if injury != 0 && exe::injury_get_player_injury(injury, player) != 0 {
        return;
    }
    if (exe::tactics_find_selection_slot(read_usize(G_TACTICS), club, player, 0) as i8) < 0 {
        return;
    }
    covered!("cx04_7 scout watching story sent");
    post_story(n, StoryTo::Club(player.club_job().addr()));
}

/// The wording of the dressing room unrest story (slot 9) for a feud of `kind` 0: a player of professionalism 1 has a
/// 3 in 4 chance of wording 0; below 5, a player who favours his club (`exe::staff_favours_club`) gets wording 0 with
/// a 1 in 4 chance, and then wording 1 with a 3 in 4 chance; above 15, wording 2 with a 3 in 4 chance; otherwise 3.
unsafe fn unrest_wording_feud(player: Staff) -> u32 {
    if player.professionalism() == 1 && exe::utils_random(4) != 0 {
        return 0;
    }
    if player.professionalism() < 5 {
        if exe::staff_favours_club(player, player.club_job()) != 0 && exe::utils_random(4) == 0 {
            return 0;
        }
        if player.professionalism() < 5 && exe::utils_random(4) != 0 {
            return 1;
        }
    }
    if player.professionalism() > 0xf && exe::utils_random(4) != 0 {
        return 2;
    }
    3
}

/// The wording of the dressing room unrest story for a dispute with the manager (`kind` 2): with professionalism above
/// 15, an other party of professionalism below 5 gives 0, then the player's work rate below 5 gives 1 and his teamwork
/// below 5 gives 2 (both read from the other party's player sheet when it has one); otherwise 3 + a draw of 3.
unsafe fn unrest_wording_manager(player: Staff, other: Staff) -> u32 {
    if player.professionalism() > 0xf {
        if other.professionalism() < 5 {
            return 0;
        }
        let sheet = other.player();
        if !sheet.is_null() {
            if sheet.work_rate() < 5 {
                return 1;
            }
            if sheet.teamwork() < 5 {
                return 2;
            }
        }
    }
    exe::utils_random(3) as u32 + 3
}

/// Posts the dressing room unrest story (news 0xbc7) about a player and a team-mate or his manager to his club's manager.
///
/// `news_post_dressing_room_unrest(player, other, kind)`: nothing without a player, a player sheet or the other party;
/// with a club job, nothing unless a human manages that club (`exe::news_club_has_human_manager`). The news: the player
/// (slots 0..3), the other party (4..7), the kind (8, signed byte) and the wording (9): kind 0 `unrest_wording_feud`,
/// kind 2 `unrest_wording_manager`, any other kind a draw of 3. Sent to the player's club manager
/// (`post_story` with `.club_job()`, even when it is null). SEH frame for the local news.
/// Original: `news_post_dressing_room_unrest` (0x587c60, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_dressing_room_unrest(player: usize, other: usize, kind: u32) {
    let (player, other) = (Staff(player), Staff(other));
    if player.is_null() || player.player().is_null() || other.is_null() {
        return;
    }
    if !player.club_job().is_null() && exe::news_club_has_human_manager(read_usize(G_NEWS), player.club_job()) == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0xbc7);
    set_news_person_slots(n, 0, player);
    set_news_person_slots(n, 4, other);
    let kind = kind as u8;
    set_news_slot(n, 8, kind as i8 as i32 as u32);
    let wording = match kind {
        0 => unrest_wording_feud(player),
        2 => unrest_wording_manager(player, other),
        _ => exe::utils_random(3) as u32,
    };
    covered!("cx04_7 dressing room unrest story");
    set_news_slot(n, 9, wording);
    post_story(n, StoryTo::Club(player.club_job().addr()));
}

/// Posts the story that a player is unhappy with his role (news 0xbc8) to his club's manager.
///
/// `news_post_player_unhappy_with_role(player, club)`: nothing without a player, a player sheet or a club; with a club
/// job, nothing unless a human manages it (`exe::news_club_has_human_manager`). The news: the player (slots 0..3), the
/// club's id (4) and whether he is transfer listed (5: 1 or 0, `exe::staff_is_transfer_listed`(player, 0)). Sent to
/// the player's club manager (`.club_job()`). SEH frame for the local news.
/// Original: `news_post_player_unhappy_with_role` (0x5882d0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_player_unhappy_with_role(player: usize, club: usize) {
    let player = Staff(player);
    if player.is_null() || player.player().is_null() || club == 0 {
        return;
    }
    if !player.club_job().is_null() && exe::news_club_has_human_manager(read_usize(G_NEWS), player.club_job()) == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0xbc8);
    set_news_person_slots(n, 0, player);
    set_news_slot(n, 4, read_u32(club));
    covered!("cx04_7 unhappy with role story");
    set_news_slot(n, 5, (exe::staff_is_transfer_listed(player, 0) != 0) as u32);
    post_story(n, StoryTo::Club(player.club_job().addr()));
}

/// Comparers of the story posters (`compare_story_post`).
pub(crate) unsafe extern "C" fn compare_news_create_scout_watching_story(player: usize, club: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_NEWS_CREATE_SCOUT_WATCHING_STORY);
    compare_story_post("news_create_scout_watching_story", || o(player, club), || news_create_scout_watching_story(player, club));
}

pub(crate) unsafe extern "C" fn compare_news_post_dressing_room_unrest(player: usize, other: usize, kind: u32) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, u32)>(IDX_NEWS_POST_DRESSING_ROOM_UNREST);
    compare_story_post("news_post_dressing_room_unrest", || o(player, other, kind), || news_post_dressing_room_unrest(player, other, kind));
}

pub(crate) unsafe extern "C" fn compare_news_post_player_unhappy_with_role(player: usize, club: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_NEWS_POST_PLAYER_UNHAPPY_WITH_ROLE);
    compare_story_post("news_post_player_unhappy_with_role", || o(player, club), || news_post_player_unhappy_with_role(player, club));
}

// ---------- cx04_8: the unhappy-with-training, feud settled and training report stories (european_cup.cpp) ----------

/// Posts the story that a player is unhappy with training (news 0xbcd) to his club's human manager.
///
/// `news_post_player_unhappy_with_training(player)`: nothing without a player, a player sheet, a club job or a human
/// manager at that club (`exe::news_club_has_human_manager`). The news: the player (slots 0..3), his club's id (4) and
/// a wording drawn among 3 (5). Sent to the player's club manager (`post_story`). SEH frame for the local news.
/// Original: `news_post_player_unhappy_with_training` (0x5885c0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_player_unhappy_with_training(player: usize) {
    let player = Staff(player);
    if player.is_null() || player.player().is_null() || player.club_job().is_null() {
        return;
    }
    if exe::news_club_has_human_manager(read_usize(G_NEWS), player.club_job()) == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0xbcd);
    set_news_person_slots(n, 0, player);
    set_news_slot(n, 4, read_u32(player.club_job().addr()));
    covered!("cx04_8 unhappy with training story");
    set_news_slot(n, 5, exe::utils_random(3) as u32);
    post_story(n, StoryTo::Club(player.club_job().addr()));
}

/// Posts the story that two feuding players settle their differences (news 0xbca) to the first player's human manager.
///
/// `news_post_feud_settled(player, other)`: nothing without a player and his sheet or the other player and his sheet;
/// with a club job, nothing unless a human manages that club. The news: the player (slots 0..3) and the other player
/// (4..7). Sent to the player's club manager (`.club_job()`, even when null). SEH frame for the local news.
/// Original: `news_post_feud_settled` (0x5888a0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_feud_settled(player: usize, other: usize) {
    let (player, other) = (Staff(player), Staff(other));
    if player.is_null() || player.player().is_null() || other.is_null() || other.player().is_null() {
        return;
    }
    if !player.club_job().is_null() && exe::news_club_has_human_manager(read_usize(G_NEWS), player.club_job()) == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0xbca);
    set_news_person_slots(n, 0, player);
    covered!("cx04_8 feud settled story");
    set_news_person_slots(n, 4, other);
    post_story(n, StoryTo::Club(player.club_job().addr()));
}

/// The assessment in a critical training report (slot 8), from the player's contract (`exe::contract_manager_get_contract`
/// on `G_CONTRACT_MANAGER`) and the squad status he deserves (`exe::contract_manager_get_deserved_squad_status`, signed
/// byte). Below 4: professionalism below a draw of 7 gives 0; ambition below a draw of 7 gives 1; under 21, pressure
/// below a draw of 8 gives 2; a grievance among 0x30321 (`contract::GRIEVANCES`) gives 3; otherwise 5 + a draw of 4.
/// Status 7: 4. Others: 3 with such a grievance, else 5. Defect of the original: a player without a contract
/// (get_contract 0) has his grievances read from address 0x45 (a crash); the copy does the same.
unsafe fn training_report_assessment(player: Staff) -> u32 {
    let contract = exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), player);
    let aggrieved = |c: usize| read_u32(c + contract::GRIEVANCES) & 0x30321 != 0;
    if contract == 0 {
        return if aggrieved(contract) { 3 } else { 5 };
    }
    let status = exe::contract_manager_get_deserved_squad_status(read_usize(G_CONTRACT_MANAGER), player, contract) as i8;
    if status < 4 {
        if (player.professionalism() as i32) < exe::utils_random(7) {
            return 0;
        }
        if (player.ambition() as i32) < exe::utils_random(7) {
            return 1;
        }
        if read_i8(player.addr() + staff::AGE) < 0x15 && (player.pressure() as i32) < exe::utils_random(8) {
            return 2;
        }
        if aggrieved(contract) {
            return 3;
        }
        return exe::utils_random(4) as u32 + 5;
    }
    if status == 7 {
        return 4;
    }
    if aggrieved(contract) { 3 } else { 5 }
}

/// Posts an assistant's training report on a player (news 0x138d), praising or criticising him, to a club's manager.
///
/// `news_post_training_report(player, reporter, club, praise)`: nothing without a player and his sheet, a reporter with
/// a non-player sheet (`staff::NON_PLAYER`) or a club. The news: the player (slots 0..3) and the reporter (4..7); with
/// `praise`, a wording drawn among 2 (players over 24) or 3 (8) and 0x3e7 (9); otherwise
/// `training_report_assessment` (8) and 0 (9). Sent to `club`'s manager. SEH frame for the local news.
/// Original: `news_post_training_report` (0x588cd0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_training_report(player: usize, reporter: usize, club: usize, praise: u32) {
    let (player, reporter) = (Staff(player), Staff(reporter));
    if player.is_null() || player.player().is_null() || reporter.is_null() || read_usize(reporter.addr() + staff::NON_PLAYER) == 0 || club == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0x138d);
    set_news_person_slots(n, 0, player);
    set_news_person_slots(n, 4, reporter);
    let (wording, extra) = if praise != 0 {
        covered!("cx04_8 training report praise");
        (exe::utils_random(if read_i8(player.addr() + staff::AGE) > 0x18 { 2 } else { 3 }) as u32, 0x3e7)
    } else {
        covered!("cx04_8 training report criticism");
        (training_report_assessment(player), 0)
    };
    set_news_slot(n, 8, wording);
    set_news_slot(n, 9, extra);
    post_story(n, StoryTo::Club(club));
}

/// Comparers of the story posters (`compare_story_post`).
pub(crate) unsafe extern "C" fn compare_news_post_player_unhappy_with_training(player: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize)>(IDX_NEWS_POST_PLAYER_UNHAPPY_WITH_TRAINING);
    compare_story_post("news_post_player_unhappy_with_training", || o(player), || news_post_player_unhappy_with_training(player));
}

pub(crate) unsafe extern "C" fn compare_news_post_feud_settled(player: usize, other: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_NEWS_POST_FEUD_SETTLED);
    compare_story_post("news_post_feud_settled", || o(player, other), || news_post_feud_settled(player, other));
}

pub(crate) unsafe extern "C" fn compare_news_post_training_report(player: usize, reporter: usize, club: usize, praise: u32) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, usize, u32)>(IDX_NEWS_POST_TRAINING_REPORT);
    compare_story_post("news_post_training_report", || o(player, reporter, club, praise), || news_post_training_report(player, reporter, club, praise));
}
