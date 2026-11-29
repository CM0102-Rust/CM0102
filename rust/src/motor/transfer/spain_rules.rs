use super::*;

/// As janelas da Espanha: de 17 de junho a 20 de agosto e de 15 de dezembro a 31 de janeiro.
pub(crate) const SPAIN_TRANSFER_WINDOWS: [[u8; 6]; 4] = [
    [0x16, 0x00, 0x03, 0x11, 0x05, 0x01],
    [0x16, 0x00, 0x04, 0x14, 0x07, 0x00], // cqk2: Spain closes in August
    [0x16, 0x01, 0xff, 0x0f, 0x0b, 0x01],
    [0x16, 0x01, 0xff, 0x1f, 0x00, 0x00],
];

/// the Spanish rule (22): two windows, from 17 June (moved to the Wednesday [inference]) to 20 August (moved to the
/// Thursday [inference]) and from 15 December to 31 January
/// Original: `SPAIN_RULES::init_transfer_windows` (0x859470, spain_rules.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn spain_rules_init_transfer_windows(this: usize) {
    covered!("cqk_2 spain");
    set_transfer_windows(this, 2, &SPAIN_TRANSFER_WINDOWS, 0xa82ac8, 0x54);
}

/// Italy's transfer windows: from 1 July to 27 September (moved to the Thursday [inference]), from 2 to 31 January, and
/// a third one from 1 July to 30 April [inference: the one for players without a contract].
pub(crate) const ITALY_TRANSFER_WINDOWS: [[u8; 6]; 6] = [
    [0x0e, 0x00, 0xff, 0x01, 0x06, 0x01],
    [0x0e, 0x00, 0x04, 0x1b, 0x09, 0x00], // cqk2: Italy closes in September
    [0x0e, 0x01, 0xff, 0x02, 0x00, 0x01],
    [0x0e, 0x01, 0xff, 0x1f, 0x00, 0x00],
    [0x0e, 0x02, 0xff, 0x01, 0x06, 0x01],
    [0x0e, 0x02, 0xff, 0x1e, 0x03, 0x00],
];

/// France's transfer windows: from 30 May to 31 August, from 1 September to 20 December and from 21 December to 10
/// January (with the weekdays the dates are moved to [inference]).
pub(crate) const FRANCE_TRANSFER_WINDOWS: [[u8; 6]; 6] = [
    [0x09, 0x00, 0x06, 0x1e, 0x04, 0x01],
    [0x09, 0x00, 0x03, 0x1f, 0x07, 0x00], // cqk2: France closes in August
    [0x09, 0x01, 0x04, 0x01, 0x08, 0x01],
    [0x09, 0x01, 0x04, 0x14, 0x0b, 0x00],
    [0x09, 0x02, 0x05, 0x15, 0x0b, 0x01],
    [0x09, 0x02, 0x04, 0x0a, 0x00, 0x00],
];

/// Decides whether a Spanish loan is allowed: refuses outside the window (9) and between clubs of the same division
/// after five league games of the player (0x1f).
///
/// `SPAIN_RULES::can_loan_player(club, player, msg, reason)`: outside the window
/// (`exe::transfer_rules_find_open_window`): 9; with a contract, between clubs of the same division (`.division()`)
/// after more than `rdata::F32_5` league matches of the player (`exe::playerstats_get_stat` of record `.player()`, type
/// 2, 1, 6.5): 0x1f.
/// Original: `SPAIN_RULES::can_loan_player` (0x859630, spain_rules.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn spain_rules_can_loan_player(this: usize, club: usize, player: usize, msg: usize, reason: *mut u16) -> u32 {
    let player = Staff(player);
    let club = Club(club);
    // 0x8e8e50: push 0; push 0xae2c90; mov ecx, edi (this) -> thiscall, ret 8
    if exe::transfer_rules_find_open_window(this, G_CURRENT_DATE, 0) == 0 {
        covered!("cqe_6 spain outside the window");
        return refuse_outside_window(this, msg, reason);
    }
    let owner = Club(match loan_owner_club(player.addr()) {
        None => return 1,
        Some(d) => d,
    });
    if club.division() == owner.division() {
        // 0x7c1e30: push 6,5f; push 1; push 2; push record; mov ecx, [0xb74350] -> thiscall, ret 0x10 (returns in st0)
        let v = exe::playerstats_get_stat(read_usize(G_PLAYER_STATS), player.player(), 2, 1, 6.5);
        if v > read_f32(rdata::F32_5) as f64 {
            covered!("cqe_6 spain same division");
            return refuse_loan(msg, reason, 0xa82b00, read_usize(this + 0xa), 0x1f);
        }
    }
    1
}

/// Builds Spain's transfer rules: two windows and a non-EU limit of 6.
///
/// `SPAIN_RULES::SPAIN_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments, the vtable 0x96fdec, the two windows (`spain_rules_init_transfer_windows`) and
/// `transfer_rules::NON_EU_PLAYER_LIMIT` 6. Returns the object.
/// Original: `SPAIN_RULES::SPAIN_RULES` (0x859400, spain_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_spain_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_9 spain rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96fdec, spain_rules_init_transfer_windows);
    write_u8(this + transfer_rules::NON_EU_PLAYER_LIMIT, 6); // sx21_9: six non-EU players in Spain
    this
}

/// Comparer for `construct_spain_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_spain_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_SPAIN_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_spain_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_spain_rules(s, a1, a2, a3, a4, a5);
    });
    r
}
