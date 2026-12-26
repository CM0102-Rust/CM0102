use super::*;

// The comparers of the routines in ../game.rs.

/// Comparer for `game_update_nation_coefficients`.
pub(crate) unsafe extern "C" fn compare_game_update_nation_coefficients() {
    let o = original_fn::<unsafe extern "C" fn()>(IDX_GAME_UPDATE_NATION_COEFFICIENTS as u32);
    let iniciar = read_u8(G_NATION_COEFFICIENT_HISTORY_NEEDS_INIT) != 0;
    let today = read_usize(G_CURRENT_DATE) as i16;
    let dez = read_i16(G_NATION_COEFFICIENT_UPDATE_DAY_TABLE + (current_month() * 2) as u32) == today && read_i16(G_NATION_COEFFICIENT_UPDATE_DAY_DECEMBER) == today;
    let n = read_usize(G_NATION_COUNT) as i32;
    let base = read_usize(G_NATION_TABLE);
    let mut plan = Vec::new();
    for k in 0..n.max(0) as u32 {
        let na = base + k * 0x122;
        let mut h = nation_coefficient_history(Nation(na));
        if iniciar {
            let v = read_f64(na + nation::FIFA_COEFFICIENT);
            for x in h.iter_mut().take(5) {
                *x = v;
            }
        }
        let mut mark = read_u8(na + nation::GAMES_PLAYED);
        if dez {
            roll_coefficient_year(Nation(na), &mut h, &mut mark);
        }
        plan.push((h, mark));
    }
    o();
    let mut error = None;
    for (k, (h, mark)) in plan.iter().enumerate() {
        let na = base + ((k * 0x122) as u32);
        let g = nation_coefficient_history(Nation(na));
        if (0..6).any(|j| g[j].to_bits() != h[j].to_bits()) || read_u8(na + nation::GAMES_PLAYED) != *mark {
            error = Some(format!("nation {} ({:x}): {:?}/{} x plan {:?}/{}", k, na, g, read_u8(na + nation::GAMES_PLAYED), h, mark));
            break;
        }
    }
    if read_u8(G_NATION_COEFFICIENT_HISTORY_NEEDS_INIT) != 0 {
        error = Some(format!("[0x9cd218] = {}", read_u8(G_NATION_COEFFICIENT_HISTORY_NEEDS_INIT)));
    }
    SCOREBOARD.record(error.is_none(), || format!("game_update_nation_coefficients(dezembro {}): {}", dez, error.clone().unwrap_or_default()));
}

/// Comparer for `is_player_regen_day`.
pub(crate) unsafe extern "C" fn compare_is_player_regen_day(day: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_IS_PLAYER_REGEN_DAY as u32)(day);
    let n = is_player_regen_day(day);
    SCOREBOARD.record(r as u8 == n as u8, || format!("is_player_regen_day({}) {} x {}", day as u16, r as u8, n as u8));
    r
}

/// Comparer for `clamp_char_sum`.
pub(crate) unsafe extern "C" fn compare_clamp_char_sum(a: u32, b: u32, min: u32, max: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32, u32, u32, u32) -> u32>(IDX_CLAMP_CHAR_SUM as u32)(a, b, min, max);
    let n = clamp_char_sum(a, b, min, max);
    SCOREBOARD.record(r as u16 == n as u16, || format!("clamp_char_sum({}, {}, {}, {}) {:x} x {:x}", a as u8 as i8, b as u8 as i8, min as u8 as i8, max as u8 as i8, r as u16, n as u16));
    r
}

/// Comparer for `game_update_squad_relationships`.
pub(crate) unsafe extern "C" fn compare_game_update_squad_relationships() {
    original_fn::<unsafe extern "C" fn()>(IDX_GAME_UPDATE_SQUAD_RELATIONSHIPS as u32)()
}

/// Comparer for `game_check_club_dressing_room_unrest`.
pub(crate) unsafe extern "C" fn compare_game_check_club_dressing_room_unrest(club: u32) {
    original_fn::<unsafe extern "C" fn(u32)>(IDX_GAME_CHECK_CLUB_DRESSING_ROOM_UNREST as u32)(club)
}

/// Comparer for `game_spread_squad_morale_by_leadership`.
pub(crate) unsafe extern "C" fn compare_game_spread_squad_morale_by_leadership() {
    original_fn::<unsafe extern "C" fn()>(IDX_GAME_SPREAD_SQUAD_MORALE_BY_LEADERSHIP as u32)()
}

/// Comparer for `game_check_players_missing_training`.
pub(crate) unsafe extern "C" fn compare_game_check_players_missing_training() {
    original_fn::<unsafe extern "C" fn()>(IDX_GAME_CHECK_PLAYERS_MISSING_TRAINING as u32)()
}

/// Comparer for `game_update_comps_for_date`.
pub(crate) unsafe extern "C" fn compare_game_update_comps_for_date(mark: u32) {
    original_fn::<unsafe extern "C" fn(u32)>(IDX_GAME_UPDATE_COMPS_FOR_DATE as u32)(mark)
}

/// Comparer for `manager_manager_adjust_board_confidence`.
pub(crate) unsafe extern "thiscall" fn compare_manager_manager_adjust_board_confidence(this: u32, club: u32, delta: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32)>(IDX_MANAGER_MANAGER_ADJUST_BOARD_CONFIDENCE as u32);
    if club == 0 {
        return o(this, club, delta);
    }
    let c = board_confidence_ptr(this, club);
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side_light(&[(c as usize as u32, 2)], || o(this, club, delta), || manager_manager_adjust_board_confidence(this, club, delta));
    SCOREBOARD.record(igual, || format!("manager_manager_adjust_board_confidence(club {:x}, {}) {:x?} x {:x?}", club, delta as i32, mo, mr));
}

/// Comparer for `transfer_manager_get_shortlist_manager`.
pub(crate) unsafe extern "thiscall" fn compare_transfer_manager_get_shortlist_manager(manager: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_TRANSFER_MANAGER_GET_SHORTLIST_MANAGER as u32)(manager);
    let n = transfer_manager_get_shortlist_manager(manager);
    SCOREBOARD.record(r == n, || format!("transfer_manager_get_shortlist_manager original={:#x} rust={:#x}", r, n));
    r
}

/// Comparer for `training_manager_get_player_entry`.
pub(crate) unsafe extern "thiscall" fn compare_training_manager_get_player_entry(training: u32, player: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_TRAINING_MANAGER_GET_PLAYER_ENTRY as u32)(training, player);
    let n = training_manager_get_player_entry(training, player);
    SCOREBOARD.record(r == n, || format!("training_manager_get_player_entry original={:#x} rust={:#x}", r, n));
    r
}

/// Comparer for `game_average`.
pub(crate) unsafe extern "thiscall" fn compare_game_average(t: u32, second: u8) -> f64 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u8) -> f64>(IDX_GAME_AVERAGE as u32)(t, second);
    let n = game_average(t, second);
    SCOREBOARD.record(o.to_bits() == n.to_bits(), || format!("game_average({:#x}, {}) original={} rust={}", t, second, o, n));
    o
}

/// Comparer for `pow_double`.
pub(crate) unsafe extern "C" fn compare_pow_double(base: f64, expoente: f64) -> f64 {
    let r = original_fn::<unsafe extern "C" fn(f64, f64) -> f64>(IDX_POW_DOUBLE as u32)(base, expoente);
    let n = pow_double(base, expoente);
    SCOREBOARD.record(r.to_bits() == n.to_bits(), || format!("pow_double({}, {}) original={} rust={}", base, expoente, r, n));
    r
}

/// Comparer for `compare_players_by_ability`.
pub(crate) unsafe extern "C" fn compare_compare_players_by_ability(a: *const u32, b: *const u32) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(*const u32, *const u32) -> i32>(IDX_COMPARE_PLAYERS_BY_ABILITY as u32)(a, b);
    let n = compare_players_by_ability(a, b);
    SCOREBOARD.record(r == n, || format!("compare_players_by_ability({:#x}, {:#x}) original={} rust={}", *a, *b, r, n));
    r
}
