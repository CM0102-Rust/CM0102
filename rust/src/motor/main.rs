use super::*;

/// The list node (14 bytes: +0 the item, +4 the size as a signed word, +6 the next, +0xa the previous) whose item has
/// the same bytes as `dado`, starting from the head (+2); 0 if none.
///
/// The size is used as in the original routine (movsx into the ecx of repe cmpsb): 0 counts as equal (the repe does not
/// run and ZF comes from the earlier xor).
pub(crate) unsafe fn find_list_node_by_bytes(this: Llist, given: usize) -> usize {
    let mut in_the = read_usize(this.addr() + 2); // cqb10: the search starts at the head
    while in_the != 0 {
        let n = read_i16(in_the + 4) as i32 as u32;
        let item = read_usize(in_the);
        let mut k = 0u32;
        while k < n && *((item + k as usize) as *const u8) == read_u8(given + k as usize) {
            k += 1;
        }
        if k == n {
            return in_the;
        }
        in_the = read_usize(in_the + 6);
    }
    0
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

/// Copies `n` bytes from `from` to `to` (the `rep movsd`/`rep movsb` of the list routines); nothing for 0.
pub(crate) unsafe fn llist_copy_bytes(from: usize, to: usize, n: usize) {
    if n > 0 {
        core::ptr::copy_nonoverlapping(from as *const u8, to as *mut u8, n);
    }
}

/// One item of a list as `llist_assign` copies it: the bytes of the node's item.
pub(crate) unsafe fn llist_item_bytes(node: LlistNode) -> Vec<u8> {
    let n = node.data_size() as i32;
    if n <= 0 {
        return Vec::new();
    }
    core::slice::from_raw_parts(node.data() as u32 as *const u8, n as usize).to_vec()
}
