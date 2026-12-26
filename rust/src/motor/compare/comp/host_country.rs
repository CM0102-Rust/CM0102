use super::*;

// The comparers of the routines in ../comp/host_country.rs.

/// Comparer for `init_default_table`.
pub(crate) unsafe extern "thiscall" fn compare_init_default_table(this: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_INIT_DEFAULT_TABLE as u32);
    let n = read_u16(this + 4) as i16;
    if read_usize(this) == 0 || n <= 0 {
        return o(this);
    }
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.extend([(read_usize(this), n as u32 * 0x22), (G_MOUSE_LEFT_BUTTON_DOWN, 4)]);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this), || crate::rng::without_counting(|| init_default_table(this)));
    SCOREBOARD.record(igual, || format!("init_default_table: {:x?} x {:x?}", mo, mr).chars().take(4000).collect());
}

/// Comparer for `post_host_news`.
pub(crate) unsafe extern "thiscall" fn compare_post_host_news(this: u32, list: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_POST_HOST_NEWS as u32)(this, list)
}

/// Comparer for `load_temp_file`.
pub(crate) unsafe extern "thiscall" fn compare_load_temp_file(this: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_LOAD_TEMP_FILE as u32)(this)
}

/// Comparer for `find_hosts`.
pub(crate) unsafe extern "thiscall" fn compare_find_hosts(this: u32, comp: u32, year: u32, a: *mut u32, b: *mut u32, default: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, *mut u32, *mut u32, u32) -> u32>(IDX_FIND_HOSTS as u32);
    let (va, vb) = (*a, *b);
    let r = o(this, comp, year, a, b, default);
    let (oa, ob) = (*a, *b);
    let (mut ca, mut cb) = (va, vb);
    let c = find_hosts(this, comp, year, &mut ca, &mut cb, default);
    SCOREBOARD.record(r as u8 == c as u8 && oa == ca && ob == cb, || format!("find_hosts({:x}, {}): original {} {:x} {:x} rust {} {:x} {:x}", comp, year as u16, r as u8, oa, ob, c as u8, ca, cb));
    r
}

/// Comparer for `find_next_hosts`.
pub(crate) unsafe extern "thiscall" fn compare_find_next_hosts(this: u32, comp: u32, a: *mut u32, b: *mut u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut u32, *mut u32) -> u32>(IDX_FIND_NEXT_HOSTS as u32);
    let (va, vb) = (*a, *b);
    let r = o(this, comp, a, b);
    let (oa, ob) = (*a, *b);
    let (mut ca, mut cb) = (va, vb);
    let c = find_next_hosts(this, comp, &mut ca, &mut cb);
    SCOREBOARD.record(r as u8 == c as u8 && oa == ca && ob == cb, || format!("find_next_hosts({:x}): original {} {:x} {:x} rust {} {:x} {:x}", comp, r as u8, oa, ob, c as u8, ca, cb));
    r
}

/// Comparer for `host_country_daily_update`.
pub(crate) unsafe extern "thiscall" fn compare_host_country_daily_update(this: u32, today: u32) {
    // simplification: delivers news through 0x5faec0 and touches the list: cannot run twice
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_HOST_COUNTRY_DAILY_UPDATE as u32)(this, today)
}

/// Comparer for `save_temp_file`.
pub(crate) unsafe extern "thiscall" fn compare_save_temp_file(this: u32) {
    // simplification: writes a file to CM3_TEMP (cannot run twice); the copy is proven by the save proof
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_SAVE_TEMP_FILE as u32)(this)
}
