use super::*;

/// The Brazilian transfer window: from 11 December (moving to the Wednesday [inference]) to 8 November (moving to the
/// Friday [inference]).
pub(crate) const BRAZIL_TRANSFER_WINDOWS: [[u8; 6]; 2] = [
    [0x04, 0x00, 0x03, 0x0b, 0x0b, 0x01], // cqk3: Brazil opens in December
    [0x04, 0x00, 0x05, 0x08, 0x0a, 0x00], // cqk3: Brazil closes in November
];

/// the Brazilian rule (4): one window, from 11 December (moved to the Wednesday [inference]) to 8 November (moved to
/// the Friday [inference]): closed only from November to December; +0x13 = 3 (default 50) [inference: the foreign
/// signing limit]
/// Original: `BRAZIL_RULES::BRAZIL_RULES` (0x43f0e0, brazil_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_brazil_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("cqk_3 brazil");
    construct_nation_rules(this, [a1, a2, a3, a4, a5], 0x968838, 1, &BRAZIL_TRANSFER_WINDOWS, 0x98b104, 0x50);
    write_u8(this + transfer_rules::FOREIGN_PLAYER_LIMIT, 3); // cqk3: the Brazil limit
    this
}

/// As janelas da Alemanha: de 1º de julho a 15 de agosto e de 1º de julho a 15 de janeiro.
pub(crate) const GERMANY_TRANSFER_WINDOWS: [[u8; 6]; 4] = [
    [0x0a, 0x00, 0xff, 0x01, 0x06, 0x01],
    [0x0a, 0x00, 0xff, 0x0f, 0x07, 0x00],
    [0x0a, 0x01, 0xff, 0x01, 0x06, 0x01],
    [0x0a, 0x01, 0xff, 0x0f, 0x00, 0x00],
];

/// Scotland's transfer window: from 30 May (moved to the Saturday [inference]) to 30 March (moved to the Thursday
/// [inference]).
pub(crate) const SCOTLAND_TRANSFER_WINDOWS: [[u8; 6]; 2] = [
    [0x15, 0x00, 0x06, 0x1e, 0x04, 0x01],
    [0x15, 0x00, 0x04, 0x1e, 0x02, 0x00],
];

/// Brazil's squad limits of a match: two foreign players (byte +2), except in reserve matches.
///
/// `BRAZIL_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and, with a fixture whose
/// `comp_id()` is not `KEY_CLUB_COMP_RESERVE`, byte +2 [inference: the foreign limit in the match squad] 2.
/// Original: `BRAZIL_RULES::fill_squad_restrictions` (0x43f2a0, brazil_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn brazil_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_13 brazil squad limits");
    fill_squad_restrictions_with(out, &[]);
    if fixture != 0 && Fixture(fixture).comp_id() as u32 != read_u32(KEY_CLUB_COMP_RESERVE) {
        write_u8(out + 2, 2); // sx21_13: two foreign players in Brazil
    }
}

/// Comparer for `brazil_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_brazil_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_BRAZIL_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("brazil_rules_fill_squad_restrictions", o, brazil_rules_fill_squad_restrictions, this, fixture, out);
}

/// Why a player may not play a Brazilian match, or 0: anyone may play friendlies and reserve matches (0), a player who
/// already played the competition for another club may not (4), otherwise the base rules.
///
/// `BRAZIL_RULES::get_ineligibility_code(player, fixture)`, the vtable slot
/// `transfer_rules_vtable::GET_INELIGIBILITY_CODE` of Brazil. 0 without the fixture's `competition()`, without the
/// player's sheet (`staff::PLAYER`), in `KEY_CLUB_COMP_RESERVE` or in a friendly (`exe::friendly_is_friendly_competition`
/// on `G_FRIENDLY`). His entry in the competition's statistics (`exe::comp_stats_find_player_entry` on the Comp_Stats
/// at +8 of its object in `G_COMP_OBJECT_TABLE`) with a club id (+8) other than his current club's (`club_job()`): 4.
/// Otherwise the base answer (`base_ineligibility_code`).
/// Original: `BRAZIL_RULES::get_ineligibility_code` (0x43f210, brazil_rules.cpp, thiscall, ret 8, al).
pub(crate) unsafe extern "thiscall" fn brazil_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let comp = Fixture(fixture).competition().addr();
    let sheet = Staff(player).player().addr();
    if comp == 0 || sheet == 0 || read_u32(comp) == read_u32(KEY_CLUB_COMP_RESERVE) || exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), comp) != 0 {
        return 0;
    }
    let id = read_u32(Fixture(fixture).competition().addr());
    let object = League(read_usize(read_usize(G_COMP_OBJECT_TABLE) + id as usize * 4));
    let entry = exe::comp_stats_find_player_entry(object.comp_stats(), Staff(player).player().addr());
    let club = Staff(player).club_job().addr();
    if entry != 0 && club != 0 && read_u32(entry + 8) != read_u32(club) { // entry +8: the club he played for
        covered!("sx21_13 brazil cup-tied");
        return 4; // sx21_13: played for another club
    }
    base_ineligibility_code(this, player, fixture)
}

/// Comparer for `brazil_rules_get_ineligibility_code` (`compare_ineligibility`).
pub(crate) unsafe extern "thiscall" fn compare_brazil_rules_get_ineligibility_code(this: usize, player: usize, fixture: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize) -> u32>(IDX_BRAZIL_RULES_GET_INELIGIBILITY_CODE);
    compare_ineligibility("brazil_rules_get_ineligibility_code", o, brazil_rules_get_ineligibility_code, this, player, fixture)
}
