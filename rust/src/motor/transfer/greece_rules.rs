use super::*;

/// Greece's transfer windows: two windows, from 22 May (moved to the Sunday [inference]) to 29 August (moved to the
/// Saturday [inference]); from 1 January to 20 January.
pub(crate) const GREECE_TRANSFER_WINDOWS: [[u8; 6]; 4] = [
    [0x0b, 0x00, 0x00, 0x16, 0x04, 0x01],
    [0x0b, 0x00, 0x06, 0x1d, 0x07, 0x00], // cqn2: a Grécia
    [0x0b, 0x01, 0xff, 0x01, 0x00, 0x01],
    [0x0b, 0x01, 0xff, 0x14, 0x00, 0x00],
];

/// the Greece rule (11): two windows, from 22 May (moved to the Sunday [inference]) to 29 August (moved to the Saturday
/// [inference]); from 1 January to 20 January
/// Original: `GREECE_RULES::init_transfer_windows` (0x5ecf20, greece_rules.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn greece_rules_init_transfer_windows(this: usize) {
    covered!("cqn_2 greece");
    set_transfer_windows(this, 2, &GREECE_TRANSFER_WINDOWS, 0x9cdbc8, 0x51);
}

/// Russia's transfer windows: two windows, from 15 December to 24 March (moved to the Thursday [inference]); and from
/// 28 June (moved to the Tuesday [inference]) to 4 August.
pub(crate) const RUSSIA_TRANSFER_WINDOWS: [[u8; 6]; 4] = [
    [0x14, 0x00, 0xff, 0x0f, 0x0b, 0x01],
    [0x14, 0x00, 0x04, 0x18, 0x02, 0x00],
    [0x14, 0x01, 0x02, 0x1c, 0x05, 0x01],
    [0x14, 0x01, 0xff, 0x04, 0x07, 0x00], // cqn2: a Rússia
];

/// As janelas da Bélgica: três janelas, de 1º de junho a 30 de junho; de 1º de junho a 31 de dezembro; de 1º de junho a 31 de março.
pub(crate) const BELGIUM_TRANSFER_WINDOWS: [[u8; 6]; 6] = [
    [0x03, 0x00, 0xff, 0x01, 0x05, 0x01],
    [0x03, 0x00, 0xff, 0x1e, 0x05, 0x00],
    [0x03, 0x01, 0xff, 0x01, 0x05, 0x01],
    [0x03, 0x01, 0xff, 0x1f, 0x0b, 0x00], // cqn2: a Bélgica
    [0x03, 0x02, 0xff, 0x01, 0x05, 0x01],
    [0x03, 0x02, 0xff, 0x1f, 0x02, 0x00],
];

/// Builds Greece's transfer rules: two windows and a non-EU limit of 6.
///
/// `GREECE_RULES::GREECE_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments, the vtable 0x96b784, the two windows (`greece_rules_init_transfer_windows`) and
/// `transfer_rules::NON_EU_PLAYER_LIMIT` 6. Returns the object.
/// Original: `GREECE_RULES::GREECE_RULES` (0x5eceb0, greece_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_greece_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_7 greece rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96b784, greece_rules_init_transfer_windows);
    write_u8(this + transfer_rules::NON_EU_PLAYER_LIMIT, 6); // sx21_7: six non-EU players in Greece
    this
}

/// Comparer for `construct_greece_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_greece_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_GREECE_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_greece_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_greece_rules(s, a1, a2, a3, a4, a5);
    });
    r
}
