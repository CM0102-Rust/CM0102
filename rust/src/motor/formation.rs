use super::*;

/// formation.cpp's path, for the error boxes.
pub(crate) const FORMATION_CPP: u32 = 0x9cc3dc;

/// Returns the tactical grid cell code of formation slot 0..10 (word array +0x12d, or the second set at +0x14e when
/// `segunda` is set). Out-of-range slots: the error box (`formation.cpp 258`) and 1.
/// Original: `slot_code` (0x5b2ae0, formation.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn slot_code(this: u32, slot: i8, second: u32) -> u16 {
    if !(0..=10).contains(&slot) {
        show_error_at(FORMATION_CPP, 0x102);
        return 1;
    }
    let base = if second != 0 { 0x14e } else { 0x12d };
    read_u16(this + base + 2 * slot as u32)
}

/// Returns a grammatical attribute of a competition name [inference: its gender]: from the stage name id in the low
/// word of `b` (or else of `a`) via the comp_util name routine `exe::comp_util_get_stage_name_gender`; without either, the byte +0x37 (when `tipo` is
/// 1) or +0x52 of the competition record; with no record, 1.
pub(crate) unsafe extern "C" fn competition_criterion(record: u32, a: u32, b: u32, kind: u8) -> u8 {
    if b as u16 != 0 {
        return exe::comp_util_get_stage_name_gender(b, 0);
    }
    if a as u16 != 0 {
        return exe::comp_util_get_stage_name_gender(a, 0);
    }
    if record == 0 {
        return 1;
    }
    read_u8(record + if kind == 1 { 0x37 } else { 0x52 })
}

/// With attribute masking enabled and a valid person, resets that person's knowledge level (9-byte record) in each of
/// the 16 knowledge maps of `this` that exist and are active (+4), so every manager forgets him.
pub(crate) unsafe extern "thiscall" fn forget_person(this: u32, person: u32) {
    let valid = || read_i32(person) < read_i32(G_STAFF_COUNT) && *(G_ATTRIBUTE_MASKING_ENABLED as *const u8) != 0;
    if person == 0 || !valid() {
        return;
    }
    for k in 0..16u32 {
        let q = read_usize(this + 4 * k);
        if q != 0 && *((q + 4) as *const u32) != 0 && valid() {
            write_u8(read_usize(q).wrapping_add((read_i32(person) as u32).wrapping_mul(9)), 0);
        }
    }
}

/// Fog of war: returns the knowledge map of manager `tecnico` (pointer table indexed backwards from the staff count:
/// [this + (staff_count - id) x 4 - 4]); 0 with no manager.
pub(crate) unsafe extern "thiscall" fn manager_table(this: u32, manager: u32) -> u32 {
    if manager == 0 {
        return 0;
    }
    let k = read_i32(G_STAFF_COUNT).wrapping_sub(read_i32(manager)) as u32;
    read_usize(this.wrapping_add(k.wrapping_mul(4)).wrapping_sub(4))
}

/// Splits the position mask into sector and side (`exe::formation_split_position_code`), finds the first of the 11 formation slots (+0x12d) of that
/// sector flagged 0x200 and returns 0 if none; with no player list returns 1, otherwise 1 if any of the 20 players
/// (0x1be-byte records, slot in +0x19, or +0x1a when +0x19 is 0xfe) occupies that slot.
pub(crate) unsafe extern "thiscall" fn sector_slot_taken(this: u32, mask: u32, players: u32) -> u32 {
    let players = MatchPlayer(players);
    let (mut setor, mut side) = (0u16, 0u16);
    exe::formation_split_position_code(mask, &mut setor, &mut side);
    let home = |k: u32| read_u16(this + formation_fields::SLOT_CELLS + 2 * k);
    let k = match (0..11u32).find(|&k| home(k) & setor != 0 && home(k) & (slot_cells::CENTRE as u16) != 0) {
        Some(k) => k as u8,
        None => return 0,
    };
    if players.is_null() {
        return 1;
    }
    (0..20u32).any(|i| {
        let p = players.addr() + match_player::POSITION + i * 0x1be;
        let c = read_u8(p);
        c == k || (c == 0xfe && *((p + 1) as *const u8) == k)
    }) as u32
}

/// Formation: returns the slot (0..10) whose 16-bit position code among the 11 at +0x12d equals `codigo`, or 0xff if
/// none.
pub(crate) unsafe extern "thiscall" fn slot_of_code(this: u32, code: u16) -> u32 {
    (0..11u32).find(|&k| read_u16(this + formation_fields::SLOT_CELLS + 2 * k as u32) == code).unwrap_or(0xff)
}

/// marks (`formation_fields::MARKING_TYPES`) with 4 and 8 become 2; assigned records
/// (`formation_fields::DESIGNATED_PEOPLE`) go back to −1; returns 1
/// Original: `clear_assigned` (0x5b5960, formation.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn clear_assigned(this: u32) -> u32 {
    for k in 0..11u32 {
        let b = (this + formation_fields::MARKING_TYPES + k) as *mut u8;
        if *b & 4 != 0 && *b & 8 != 0 {
            *b = 2;
        }
        write_i32(this + formation_fields::DESIGNATED_PEOPLE + 4 * k, -1);
    }
    1
}

/// `formation_fields::FORMATION_MASK` = OR of the bits of the 11 slots (`exe::formation_position_to_shape_bit`), with
/// 11 masks swapped for 4 reference formations
/// Original: `formation_mask` (0x5b59a0, formation.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn formation_mask(this: u32) -> u32 {
    let m = (this + formation_fields::FORMATION_MASK) as *mut u32;
    core::ptr::write_unaligned(m, 0);
    for k in 0..11u32 {
        let c = read_i16(this + formation_fields::SLOT_CELLS + 2 * k);
        let v = core::ptr::read_unaligned(m) | exe::formation_position_to_shape_bit(c);
        core::ptr::write_unaligned(m, v);
    }
    let v = core::ptr::read_unaligned(m);
    let swap = match v {
        0x101176c1 | 0x101b26c1 => 0x101f06c1,
        0x38115381 | 0x3a242381 => 0x381b0381,
        0x280e07c1 | 0x091a07c1 | 0x2884ab81 | 0x280aab81 | 0x288c07c1 | 0x281507c1 => 0x280e8b81,
        0x288a8b81 => 0x281b2381,
        _ => v,
    };
    core::ptr::write_unaligned(m, swap);
    v
}

/// Formation: returns the person record designated for position `posicao` (index at +0x5bf + 4 x position into the
/// person table at 0xae23bc, 110 bytes each), or 0 when the index is negative.
pub(crate) unsafe extern "thiscall" fn designated_for_position(this: u32, position: i8) -> u32 {
    let i = *((this as i32 + (formation_fields::DESIGNATED_PEOPLE as i32) + 4 * position as i32) as u32 as *const i32);
    if i > -1 {
        (*(G_STAFF_TABLE as *const u32)).wrapping_add(staff::SIZE * i as u32)
    } else {
        0
    }
}

/// Formation: sets one instruction bit `mascara` in the 64-bit instruction mask of position `posicao` (+0x188b + 8 x
/// position), first clearing the mutually exclusive bits of its group, and clears the changed flag (+0x187f). Returns
/// 1; position outside 0..=10 or unknown bit: clears the mouse-button global and returns 0 (the original also shows an
/// error box).
pub(crate) unsafe extern "thiscall" fn set_square(this: u32, position: i8, mask: u64) -> u32 {
    let group: u64 = match mask {
        0x1 | 0x2 | 0x4 | 0x8 | 0x10 => 0x1f,
        0x20 | 0x40 | 0x80 | 0x100 => 0x1e0,
        0x200 | 0x400 | 0x800 | 0x1000 => 0x1e00,
        0x2000 | 0x4000 | 0x8000 => 0xe000,
        0x10000 | 0x20000 | 0x4000_0000 => 0x4003_0000,
        0x40000 | 0x80000 | 0x8000_0000 => 0x800c_0000,
        0x10_0000 | 0x20_0000 => 0x30_0000,
        0x40_0000 | 0x80_0000 => 0xc0_0000,
        0x100_0000 | 0x200_0000 => 0x300_0000,
        0x400_0000 | 0x800_0000 => 0xc00_0000,
        0x1000_0000 | 0x2000_0000 => 0x3000_0000,
        0x1_0000_0000 | 0x2_0000_0000 => 0x3_0000_0000,
        0x4_0000_0000 | 0x8_0000_0000 => 0xc_0000_0000,
        _ => 0,
    };
    if !(0..=10).contains(&position) || group == 0 {
        write_u32(G_MOUSE_LEFT_BUTTON_DOWN, 0);
        return 0;
    }
    let home = (this + 0x188b + 8 * position as u32) as *mut u64;
    *home = (*home & !group) | mask;
    write_u32(this + formation_fields::CHANGED_FLAG, 0);
    1
}

/// Marks the standout players of side `lado` in the side's formation (instruction bit 0x800000): each active outfield
/// player scores 10 x (three person attributes +0x43, +0x33, +0x27) plus current form (+0x4d), adjusted by role
/// (defenders down, attacking roles up); those above 8500 are flagged. Goalkeepers are skipped.
pub(crate) unsafe extern "thiscall" fn mark_stars(this: u32, side: i8) {
    for k in 0..20 {
        let j = Engine(this).player(side, k);
        if j.position() < 0 {
            continue;
        }
        let pd = j.player();
        let sum = 10 * (pd.vision() as i32 + pd.movement() as i32 + pd.finishing() as i32);
        let mut v = ftol(sum as f64 + j.stamina() as f64);
        // simplification: the original calls 0x717410 on every test; it only reads the player
        let r = match_player_position(j);
        if r & 1 != 0 {
            continue;
        }
        if r & 2 != 0 {
            v += 500;
        } else if r & 4 != 0 {
            v -= if r & 0x800 != 0 || r & 0x80 != 0 { 500 } else { 1000 };
        } else if r & 8 != 0 {
            if r & 0x800 == 0 && r & 0x80 == 0 {
                v -= 300;
            }
        } else if r & 0x10 != 0 {
            v += 1000;
        } else if r & 0x20 != 0 {
            v += 2000;
        }
        if v as i16 > 8500 {
            exe::formation_set_player_instruction((this as i32 + (engine::TACTICS as i32) + (formation_fields::SIZE as i32) * side as i32) as u32, j.position(), player_instructions::STANDOUT_PLAYER as u64);
        }
    }
}

/// Builds the player's strong-position mask from the position ratings and the sides rated 15; returns only `ax`.
/// (cdecl) The mask of the strong positions of player `p` from the position ratings (signed bytes): from 15, going down
/// to 10, the first level at which any rating passes gives the sector bits (`player_sheet::GOALKEEPER` 1,
/// `player_sheet::SWEEPER` 2, `player_sheet::DEFENDER` 4, `player_sheet::DEFENSIVE_MIDFIELDER` 8 or, without it,
/// `player_sheet::ATTACKING_MIDFIELDER` 0x20 or `player_sheet::MIDFIELDER` 0x10, `player_sheet::ATTACKER` 0x40); the
/// sides (`player_sheet::RIGHT_SIDE` 0x800, `player_sheet::LEFT_SIDE` 0x80, `player_sheet::CENTRAL` 0x200) only count
/// with a rating of 15 or more (the original repeats the same test at each level). Returns only `ax` (the callers use
/// 16 bits). Null `p`: the error box (`formation.cpp 3764`) and 0.
/// Original: `position_mask` (0x5b7d20, formation.cpp, cdecl).
pub(crate) unsafe extern "C" fn position_mask(p: u32) -> u16 {
    let p = PlayerSheet(p);
    if p.is_null() {
        show_error_at(FORMATION_CPP, 0xeb4);
        return 0;
    }
    let mut m = 0u16;
    let mut level = 15i8;
    loop {
        if p.goalkeeper() >= level {
            m |= 1;
        }
        if p.defender() >= level {
            m |= 4;
        }
        if p.sweeper() >= level {
            m |= 2;
        }
        if p.defensive_midfielder() >= level {
            m |= 8;
        } else if p.attacking_midfielder() >= level {
            m |= 0x20;
        } else if p.midfielder() >= level {
            m |= 0x10;
        }
        if p.attacker() >= level {
            m |= 0x40;
        }
        level -= 1;
        if level < 10 || m != 0 {
            break;
        }
    }
    if p.right_side() >= 15 {
        m |= 0x800;
    }
    if p.left_side() >= 15 {
        m |= 0x80;
    }
    if p.central() >= 15 {
        m |= 0x200;
    }
    m
}

/// Returns the pitch cell (column 0..26, row 0..35) of a position by attack and band.
///
/// (cdecl) The pitch cell (`out[0]` = column 0..26, `out[1]` = row 0..35) of position `mask` (split by `exe::formation_split_position_code` into
/// sector and side), with `attack` 0/1 and `band` = low word 0..2 (left, centre, right) and high word 0..3 (the height
/// in the formation). The row comes from the sector (tables of 4 by height; in attack, the full-backs 0x80/0x800 move
/// up 1, or 1/4 in sectors 2 and 4); the column, from the side (tables of 5); then the nudges (of 1 or 5) in the bands
/// and the limits. Arguments out of range: the error box (`formation.cpp 3865`) and 0. Returns 1.
/// Original: `pitch_cell` (0x5b7e60, formation.cpp, cdecl).
pub(crate) unsafe extern "C" fn pitch_cell(mask: u32, attack: i8, band: u32, out: *mut i16) -> u32 {
    let low = band as u16 as i16;
    let high = (band >> 16) as u16 as i16;
    if !(0..=1).contains(&attack) || !(0..=2).contains(&low) || !(0..=3).contains(&high) {
        show_error_at(FORMATION_CPP, 0xf19);
        return 0;
    }
    let (mut setor, mut lado) = (0u16, 0u16);
    exe::formation_split_position_code(mask, &mut setor, &mut lado);
    let a = high as u32;
    let throw_in = lado & 0x80 != 0 || lado & 0x800 != 0;
    let at = attack != 0;
    // the row (output[1])
    let row: i16 = if setor & 1 != 0 {
        if at { [0, 2, 4, 6][a as usize] } else { [0, 1, 2, 3][a as usize] }
    } else if setor & 2 != 0 {
        if !at {
            [1, 3, 5, 9][a as usize]
        } else {
            let v = [2, 4, 13, 15][a as usize];
            if throw_in { v + if high != 3 { 1 } else { 4 } } else { v }
        }
    } else if setor & 4 != 0 {
        if !at {
            [2, 7, 9, 13][a as usize]
        } else {
            let v = [4, 9, 17, 17][a as usize];
            if throw_in { v + if high != 3 { 1 } else { 4 } } else { v }
        }
    } else {
        let (sem, com): ([i16; 4], [i16; 4]) = if setor & 8 != 0 {
            ([4, 9, 13, 18], [7, 11, 20, 22])
        } else if setor & 0x10 != 0 {
            ([6, 11, 16, 22], [9, 14, 23, 26])
        } else if setor & 0x20 != 0 {
            ([9, 13, 19, 26], [12, 19, 27, 30])
        } else {
            ([13, 15, 23, 31], [15, 24, 31, 34])
        };
        if !at {
            sem[a as usize]
        } else if throw_in {
            com[a as usize] + 1
        } else {
            com[a as usize]
        }
    };
    *out.add(1) = row;
    // the column (saida[0]), by side
    let l = if lado & 0x80 != 0 {
        0
    } else if lado & 0x100 != 0 {
        1
    } else if lado & 0x200 != 0 {
        2
    } else if lado & 0x400 != 0 {
        3
    } else {
        4
    };
    let table: [i16; 5] = if setor & 1 != 0 {
        [13; 5]
    } else if setor & 6 != 0 || setor & 0x38 != 0 {
        match (at, high == 0, setor & 6 != 0) {
            (false, true, _) => [9, 11, 13, 15, 17],
            (false, false, _) => [7, 11, 13, 15, 19],
            (true, true, true) => [6, 11, 13, 15, 20],
            (true, _, _) => [3, 10, 13, 16, 23],
        }
    } else if !at {
        [7, 11, 13, 15, 19]
    } else if high == 0 || high == 1 {
        [2, 8, 13, 18, 24]
    } else if high == 2 {
        [3, 10, 13, 16, 23]
    } else {
        [6, 11, 13, 15, 20]
    };
    *out = table[l];
    // the cushions: with `perto`, one step in the band; without, five (except the goalkeeper)
    let near = (setor & 1 != 0 && high > 0)
        || (setor & 6 != 0 && high == 0)
        || (setor & 0x40 != 0 && lado & 0x700 != 0 && high == 3 && attack == 1);
    let step_towards = if near { 1 } else if setor & 1 == 0 { 5 } else { 0 };
    if step_towards != 0 {
        let v = *out as i32;
        if low == 0 {
            *out = (v - step_towards).clamp(2, 0x11) as i16;
        } else if low == 2 {
            *out = (v + step_towards).clamp(9, 0x18) as i16;
        }
    }
    *out = (*out).clamp(0, 0x1a);
    *out.add(1) = (*out.add(1)).clamp(0, 0x23);
    1
}

/// Checks the 11 formation slots for conflicts: 0 if any slot with an open side is also a striker's, midfielder's,
/// defensive or attacking midfielder's; returns only `al`.
///
/// (thiscall) The 11 slots of formation `this` without conflict: returns 0 if any slot with an open side (0x880 in cell
/// +0x12d or +0x14e, see `exe::formation_get_slot_position`) is also a striker's (0x40, in both), a midfielder's (0x20 in +0x12d and in +0x14e
/// through `exe::formation_get_slot_position`) or a defensive midfielder's and attacking midfielder's through `exe::formation_get_slot_position` (8 and 0x10); otherwise 1.
/// Returns only `al`.
/// Original: `slots_without_conflict` (0x5b8960, formation.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn slots_without_conflict(this: u32) -> u8 {
    for i in 0..=10u32 {
        let a = read_u16(this + (0x12d + 2 * i as u32));
        let b = read_u16(this + (0x14e + 2 * i as u32));
        if a & 0x880 != 0 && a & 0x40 != 0 {
            return 0;
        }
        if b & 0x880 != 0 && b & 0x40 != 0 {
            return 0;
        }
        if a & 0x880 != 0 && a & 0x20 != 0 {
            return 0;
        }
        if b & 0x880 != 0 && exe::formation_get_slot_position(this, i, 1) & 0x20 != 0 {
            return 0;
        }
        if exe::formation_get_slot_position(this, i, 0) & 0x880 != 0 && exe::formation_get_slot_position(this, i, 0) & 8 != 0 {
            return 0;
        }
        if exe::formation_get_slot_position(this, i, 0) & 0x880 != 0 && exe::formation_get_slot_position(this, i, 0) & 0x10 != 0 {
            return 0;
        }
        if exe::formation_get_slot_position(this, i, 1) & 0x880 != 0 && exe::formation_get_slot_position(this, i, 1) & 0x10 != 0 {
            return 0;
        }
    }
    1
}

compare_value!(compare_slots_without_conflict, slots_without_conflict, IDX_SLOTS_WITHOUT_CONFLICT as u32, () -> u8);

/// Stores the slot coordinate for the phase and ball zone and picks the general and extra positions closest to the
/// slot's 12 coordinates. `Formation::set_slot_coordinate(home, stage, band, coord)` (cell, phase, band, coord): writes
/// the coordinate (dword: x 0..0x1a, y 0..0x23) of the cell for the phase and the ball band
/// (`formation_fields::SLOT_COORDINATES`, 11 × 2 × 3 × 4 dwords) and, for each phase, finds the positions of table
/// 0x9cc368 (words up to 0xffff) closest to the cell's 12 coordinates in that phase (|Δx·9/27| + |Δy·12/36| against
/// each position's cell through `exe::formation_get_default_coordinate`; doubled for positions with bit 2; ties go into
/// the phase's list, up to 11 contiguous at [esp+0x64]). The general position (`formation_fields::SLOT_CELLS`) stays if
/// it is in one of the lists; otherwise it becomes the first of the phase with the smallest distance
/// (`exe::formation_update_shape_code` redoes the mask, the cell gets the flag `formation_fields::DISPLAY_ORDER` and
/// the other cells with the same position lose it). The extra position (`formation_fields::EXTRA_SLOT_CELLS`) comes
/// from the other phase's list: the same position, or one with the same side (`exe::formation_split_position_code`), or
/// the first, or, with two, the middle of the two's bits. Zeroes `formation_fields::CHANGED_FLAG`. Arguments out of
/// range: the error box (`formation.cpp` 693 for the slot, 701 the phase, 710 the band, 719 the coordinate) and 0.
/// Returns 1.
/// Original: `Formation::set_slot_coordinate` (0x5b3560, formation.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn set_slot_coordinate(this: u32, home: u32, stage: u32, band: u32, coord: u32) -> u32 {
    let (s, f) = (home as u8 as i8, stage as u8 as i8);
    let (zx, zy) = (band as u16 as i16, (band >> 16) as u16 as i16);
    let (cx, cy) = (coord as u16 as i16, (coord >> 16) as u16 as i16);
    let bad_line = if !(0..=10).contains(&s) {
        0x2b5
    } else if !(0..=1).contains(&f) {
        0x2bd
    } else if !(0..=2).contains(&zx) || !(0..=3).contains(&zy) {
        0x2c6
    } else if !(0..=0x1a).contains(&cx) || !(0..=0x23).contains(&cy) {
        0x2cf
    } else {
        0
    };
    if bad_line != 0 {
        show_error_at(FORMATION_CPP, bad_line);
        return 0;
    }
    let su = s as u32;
    let cel = this + formation_fields::SLOT_COORDINATES + 4 * (zy as u32 + 4 * (zx as u32 + 3 * (f as u32 + 2 * su)));
    covered!("cpu_11 coordinate recorded");
    write_u32(cel, coord); // cpu11: a coordenada
    // the output of 0x5b7e60 is the coord argument itself in the original (a single slot, for the whole function)
    let mut out: [i16; 2] = [cx, cy];
    // simplification: the lists of the two stages stay contiguous as at [esp+0x64]; indexes beyond 0xea do not happen
    let mut cand = [0u16; 0xea];
    let mut count = [0i8; 2]; // uninitialized in the original; the first position always zeroes it
    let mut best = [0i32; 2];
    let mut last_dy: i32 = 0; // [esp+0x60], read only by the indices outside the table at the end
    for p in 0..2u32 {
        best[p as usize] = 0x7fffffff;
        let mut list = 0x9cc368u32;
        while read_i16(list) != -1 {
            let pos = read_i16(list) as u16;
            let base = this + formation_fields::SLOT_COORDINATES + su * 0x60 + p * 0x30;
            let mut dist: i32 = 0;
            for zx in 0..3u32 {
                for zy in 0..4u32 {
                    // the mask goes with the band height in the upper 16 bits (the original’s ecx); 0x5b7e60 does not read them
                    exe::formation_get_default_coordinate(pos as u32 | zy << 16, p as i8, zx | zy << 16, out.as_mut_ptr());
                    let c = base + 4 * (zx as u32 * 4 + zy as u32);
                    let dy = ((read_i16(c + 2) as i32 * 12) / 36 - (out[1] as i32 * 12) / 36).wrapping_abs();
                    let dx = ((read_i16(c) as i32 * 9) / 27 - (out[0] as i32 * 9) / 27).wrapping_abs();
                    last_dy = dy;
                    dist = dx.wrapping_add(dist).wrapping_add(dy);
                }
            }
            if pos & 2 != 0 {
                covered!("cpu_11 distance doubled");
                dist = dist.wrapping_add(dist); // cpu11: o dobro
            }
            if dist <= best[p as usize] { // cpu11: the tie goes into the list
                if dist < best[p as usize] {
                    count[p as usize] = 0;
                } else {
                    covered!("cpu_11 tie in the list");
                }
                best[p as usize] = dist;
                cand[(count[p as usize] as i32 + p as i32 * 11) as u32 as usize] = pos;
                count[p as usize] = count[p as usize].wrapping_add(1);
            }
            list += 2;
        }
    }
    write_u32(this + formation_fields::CHANGED_FLAG, 0);
    let general = this + formation_fields::SLOT_CELLS + su * 2;
    let mut sf: i8 = (best[0] > best[1]) as i8;
    let mut si: i8 = 0;
    for q in 0..2i8 {
        let mut a: i8 = 0;
        while a < count[q as u32 as usize] {
            if cand[(a as i32 + q as i32 * 11) as u32 as usize] == read_i16(general) as u16 {
                sf = q;
                si = a;
                break;
            }
            a += 1;
        }
    }
    let new = cand[(sf as i32 * 11 + si as i32) as u32 as usize];
    if read_i16(general) as u16 != new {
        write_u16(general, new);
        exe::formation_update_shape_code(this);
        write_u8(this + formation_fields::DISPLAY_ORDER + su, 1);
        for k in 0..11i8 {
            if k != s && read_i16(this + formation_fields::SLOT_CELLS + k as u32 * 2) as u16 == new {
                write_u8(this + formation_fields::DISPLAY_ORDER + k as u32, 0);
            }
        }
    }
    let extra = this + formation_fields::EXTRA_SLOT_CELLS + su * 2;
    let o = (1 - sf as i32) * 11; // the start of the other stage’s list
    let in_the = count[(1 - sf) as u32 as usize];
    let current = read_i16(general) as u16;
    for a in 0..in_the.max(0) as i32 {
        if cand[(o + a) as u32 as usize] == current {
            write_u16(extra, cand[(o + a) as u32 as usize]);
            return 1;
        }
    }
    // simplification: the outputs of 0x5b73a0 are uninitialized in the original if it fails (position without a side); here 0
    let (mut setor, mut lado_c, mut lado_a) = (0u16, 0u16, 0u16);
    for b in 0..in_the.max(0) as i32 {
        exe::formation_split_position_code(cand[(o + b) as u32 as usize] as u32, &mut setor, &mut lado_c);
        exe::formation_split_position_code(read_i16(general) as u16 as u32, &mut setor, &mut lado_a);
        if lado_c == lado_a {
            write_u16(extra, cand[(o + b) as u32 as usize]);
            return 1;
        }
    }
    if in_the != 2 {
        write_u16(extra, cand[o as u32 as usize]);
        return 1;
    }
    // two in the other stage: the middle of the sector bits (1..0x40) and side bits (0x80..0x800) of both. The frame words
    // from [esp+0x38]: the sides table and 0xffff, the band (3) and 0, the best-distance pointer (uninitialized
    // reproducible: 0), this, the sector table and 0xffff, the last |Δy| and the lists.
    let (c0, c1) = (cand[o as u32 as usize], cand[(o + 1) as u32 as usize]);
    let mut q = [0u16; 0x100];
    q[..6].copy_from_slice(&[0x80, 0x100, 0x200, 0x400, 0x800, 0xffff]);
    q[6] = 3;
    q[10] = this as u16;
    q[11] = (this >> 16) as u16;
    q[12..20].copy_from_slice(&[1, 2, 4, 8, 0x10, 0x20, 0x40, 0xffff]);
    q[20] = last_dy as u16;
    q[21] = (last_dy >> 16) as u16;
    q[22..].copy_from_slice(&cand[..0xea]);
    let mut v1a: i8 = count[0]; // [esp+0x1a]
    let mut v12: i8 = in_the; // [esp+0x12]
    for k in 0..7u32 {
        if q[(12 + k) as usize] & c0 != 0 {
            v1a = k as i8;
        }
        if q[(12 + k) as usize] & c1 != 0 {
            v12 = k as i8;
        }
    }
    let mut v13: i8 = si; // [esp+0x13]
    let mut dl: i8 = v1a;
    for k in 0..5u32 {
        if q[k as usize] & c0 != 0 {
            v13 = k as i8;
        }
        if q[k as usize] & c1 != 0 {
            dl = k as i8;
        }
    }
    let ib = (v13 as i32 + dl as i32) / 2;
    let ia = (v12 as i32 + v1a as i32) / 2;
    write_u16(extra, q[(ib as u32 & 0xff) as usize] | q[((12 + ia) as u32 & 0xff) as usize]);
    1
}

/// Finds another slot with the same general position and sets the output when its flag is lower.
/// `Formation::check_duplicate_position(home, out)` (cell, *out): zeroes the output; the first other cell with the same
/// general position (`formation_fields::SLOT_CELLS`) decides: with a flag (`formation_fields::DISPLAY_ORDER`, signed
/// byte) lower than the cell's, output 1 and returns 1; otherwise returns 0. With no duplicate, 1. Cell outside 0..10:
/// the error box (`formation.cpp 635`) and 0, the output untouched.
/// Original: `Formation::check_duplicate_position` (0x5b3460, formation.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn check_duplicate_position(this: u32, home: u32, out: *mut u32) -> u32 {
    let s = home as u8 as i8;
    if !(0..=10).contains(&s) {
        show_error_at(FORMATION_CPP, 0x27b);
        return 0;
    }
    *out = 0;
    let su = s as u32;
    for k in 0..11u32 {
        if k != su && read_i16(this + formation_fields::SLOT_CELLS + k * 2) == read_i16(this + formation_fields::SLOT_CELLS + su * 2) {
            if read_i8(this + formation_fields::DISPLAY_ORDER + k) < read_i8(this + formation_fields::DISPLAY_ORDER + su) {
                *out = 1;
                return 1;
            }
            return 0;
        }
    }
    1
}

/// Sets one marking type of the slot (bits 0..2 or 3..4 of byte `formation_fields::MARKING_TYPES`) and clears
/// `formation_fields::CHANGED_FLAG`. `Formation::set_marking_type(home, mark)` (cell, marking): markings 1, 2 and 4
/// replace bits 0..2 of the cell's byte `formation_fields::MARKING_TYPES`; 8 and 0x10, bits 3..4; it zeroes
/// `formation_fields::CHANGED_FLAG` and returns 1. Any other marking: the error box (`formation.cpp 1983`) and 0. The cell is not
/// checked.
/// Original: `Formation::set_marking_type` (0x5b57d0, formation.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn set_marking_type(this: u32, home: u32, mark: u32) -> u32 {
    let m = mark as u8;
    let limpa = match m {
        1 | 2 | 4 => 0xf8u8,
        8 | 0x10 => 0xe7,
        _ => {
            show_error_at(FORMATION_CPP, 0x7bf);
            return 0;
        }
    };
    let b = (this as i32 + home as u8 as i8 as i32 + (formation_fields::MARKING_TYPES as i32)) as u32 as *mut u8;
    *b = *b & limpa | m;
    write_u32(this + formation_fields::CHANGED_FLAG, 0);
    1
}

/// Formation memory regions the three slot setters write: positions/marks/coordinates (+0x12d..+0x584), marking types
/// (+0x5b4) and the mask (+0x187b).
pub(crate) fn formation_regions(this: u32) -> [(u32, u32); 3] {
    [(this + formation_fields::SLOT_CELLS, 0x584 - 0x12d), (this + formation_fields::MARKING_TYPES, 11), (this + formation_fields::FORMATION_MASK, 8)]
}

/// Expands each formation slot's positions into the pitch cell tables and their mirrored copy. (thiscall) The
/// formation's cell map. For each of the 22 lines k (11 cells × 2 phases) and 3 × 4 block (a18, a14) with the position
/// (i = 12k + 4·a18 + a14) at `formation_fields::SLOT_COORDINATES` (column, word) and
/// `formation_fields::SLOT_COORDINATES` + 2 (row), the 3 × 3 cells of the block get the column × 9 / 27 in the low
/// nibble and the row × 12 / 36 in the high nibble of table `formation_fields::POSITION_LOOKUP` (12 per row, 9 rows per
/// k); the mirror at `formation_fields::POSITION_LOOKUP` + 0x9b3 (row and column inverted) receives (0xb0 − row × 16)
/// with (0xf8 − column) & 0xf. Returns 1.
/// Original: `Formation::build_position_lookup` (0x5b7160, formation.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn build_position_lookup(this: u32) -> u32 {
    for k in 0..22i32 {
        for a18 in 0..3i32 {
            for a14 in 0..4i32 {
                let i = (12 * k + 4 * a18 + a14) as u32;
                for y in 3 * a18..3 * a18 + 3 {
                    for x in 3 * a14..3 * a14 + 3 {
                        let column = read_i16(this + i * 4 + formation_fields::SLOT_COORDINATES) as i32;
                        let c = (column * 9 / 27) as u8;
                        let p = (this as i32 + (formation_fields::POSITION_LOOKUP as i32) + ((9 * k + y) * 12 + x) as i32) as u32 as *mut u8;
                        *p = (*p & 0xf0) | (c & 0xf);
                        let row = read_i16(this + i * 4 + formation_fields::SLOT_COORDINATES + 2) as i32;
                        let d = ((row * 12 / 36) as u8) << 4;
                        *p = (c & 0xf) | d;
                        let q = (this as i32 + (formation_fields::POSITION_LOOKUP as i32) + 0x9b3 + ((9 * k - y) * 12 - x) as i32) as u32 as *mut u8;
                        *q = 0xb0u8.wrapping_sub(d) ^ (0xf8u8.wrapping_sub(c) & 0xf); // espelho
                    }
                }
            }
        }
    }
    1
}

/// Record (42735 bytes in [this]) of the match the human manager (or the on-screen one) is watching: Ok(0) without
/// human, Err when the index is out of range.
pub(crate) unsafe fn formation_watched_match_record(this: u32, human: u32) -> Result<u32, ()> {
    let h = if human != 0 {
        human
    } else {
        *((0xb74c26 + 0x300 * *(0xb77c7a as u32 as *const i16) as i32) as u32 as *const u32)
    };
    if h == 0 {
        return Ok(0);
    }
    let i = (*(h as *const i32)).wrapping_sub(*(G_STAFF_COUNT as *const i32)).wrapping_add(0x10);
    if i < 0 || i > (*((this + 4) as *const i32)).wrapping_sub(1) {
        return Err(());
    }
    Ok((*(this as *const u32)).wrapping_add((i as u32).wrapping_mul(42735)))
}

/// Returns the stored cell of the slot by attack and band. The stored cell of slot `slot` 0..10 with `attack` 0/1 and
/// `band` (low word 0..2, high word 0..3): the dword `formation_fields::SLOT_COORDINATES` + 4×(high + 4×(low +
/// 3×(attack + 2×slot))) goes to `*out`. Returns 1. Out of range: the error box (`formation.cpp` 854 for the slot, 862
/// the attack, 871 the band) and 0.
/// Original: `stored_cell` (0x5b3c70, formation.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn stored_cell(t: u32, slot: i8, attack: i8, band: u32, out: *mut u32) -> u32 {
    let low = band as u16 as i16;
    let high = (band >> 16) as u16 as i16;
    if !(0..=10).contains(&slot) || !(0..=1).contains(&attack) || !(0..=2).contains(&low) || !(0..=3).contains(&high) {
        let line = if !(0..=10).contains(&slot) { 0x356 } else if !(0..=1).contains(&attack) { 0x35e } else { 0x367 };
        show_error_at(FORMATION_CPP, line);
        return 0;
    }
    let i = high as u32 + 4 * (low as u32 + 3 * (attack as u32 + 2 * slot as u32));
    *out = read_u32(t + formation_fields::SLOT_COORDINATES + 4 * i);
    1
}

/// Sets a formation flag in `formation_fields::FLAGS`, clearing the others of the same group, and zeroes
/// `formation_fields::CHANGED_FLAG`. Sets flag `m` in `formation_fields::FLAGS`, first clearing those of the same group
/// (1/2/4/8; 0x10/0x20/0x40; 0x80/0x100; 0x200/0x400; 0x800/0x1000; 0x2000/0x4000; 0x8000/0x10000/0x20000) and zeroes
/// `formation_fields::CHANGED_FLAG`. Returns 1. Flag outside the groups: the error box (`formation.cpp 1661`) and 0.
/// Original: `set_formation_flag` (0x5b50d0, formation.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn set_formation_flag(t: u32, m: u32) -> u32 {
    let group: u32 = match m {
        1 | 2 | 4 | 8 => 0xf,
        0x10 | 0x20 | 0x40 => 0x70,
        0x80 | 0x100 => 0x180,
        0x200 | 0x400 => 0x600,
        0x800 | 0x1000 => 0x1800,
        0x2000 | 0x4000 => 0x6000,
        0x8000 | 0x10000 | 0x20000 => 0x38000,
        _ => {
            show_error_at(FORMATION_CPP, 0x67d);
            return 0;
        }
    };
    let marks = (t + formation_fields::FLAGS) as *mut u32;
    let v = core::ptr::read_unaligned(marks) & !group | m;
    write_u32(t + formation_fields::CHANGED_FLAG, 0);
    core::ptr::write_unaligned(marks, v);
    1
}

/// Reads a formation from a .pct file, fixes the instructions of old versions, redoes the positions of the 11 slots
/// from the coordinates and builds the coordinate map. `Formation::load_from_disk(path, quiet, dimmed)`, from the
/// creation of the tactics (0x893dc0: the AI formations and the predefined ones, 45 in a career) and from the tactics
/// screens. Null path (line 0x8d8) or a file that does not open (0x8e0): 0 (without `quiet`, the box). It reads the
/// identifier (4 bytes; byte-swapped if the file's marker `exe::utils_read_file_format_marker` is not the native one;
/// minus 123456789 if obfuscated (`dimmed`)): outside 0x98ec54..0x98ec5e "not a formation" (0x8f7), below 0x98ec59 "old
/// version" (0x900). Then, in order: the password (`formation_fields::PASSWORD`, 50 bytes, each byte inverted, 0xff
/// stays), the creator (`formation_fields::CREATOR`, 200), the mask (`formation_fields::FORMATION_MASK`, from 0x98ec5a;
/// before that 0), the 11 general positions (`formation_fields::SLOT_CELLS`, words) and the mask redone
/// (`exe::formation_update_shape_code`), the display order (`formation_fields::DISPLAY_ORDER`, 11 bytes, from 0x98ec5c;
/// before that zeros), the 11 extra positions (`formation_fields::EXTRA_SLOT_CELLS`), the cells
/// (`formation_fields::SLOT_COORDINATES`, 0x420 bytes = 0x210 words), in versions 0x98ec59/0x98ec5a 0x108 bytes
/// discarded, the team instructions (`formation_fields::FLAGS`, dword), the player instructions (below 0x98ec5e 11
/// dwords, each with 10 alongside, at +0x188b every 8; after that 0x58 bytes at +0x188b) and the marking types
/// (`formation_fields::MARKING_TYPES`, 11 bytes); the last three, if they fail, only show the box. The team
/// instructions get 0x2000 (without 0x4000) and, below 0x98ec5d, 0x20000. The 11 slots redo their positions from the
/// stored cell (`exe::formation_get_slot_coordinate` and `exe::formation_set_slot_coordinate` with phase 0 and band 0);
/// the name (+0) is the file's (_splitpath `exe::crt_strtok`); the cell map (`exe::formation_build_position_lookup`);
/// `formation_fields::CHANGED_FLAG` = 1, `formation_fields::HAS_PASSWORD` = password not empty, +0x1887 = 1. Closes and
/// returns 1. Non-native files swap the byte order (`exe::swap_bytes_16_array` words, `exe::swap_bytes_32_array`
/// dwords, `exe::swap_bytes_64_array` qwords).
/// Original: `Formation::load_from_disk` (0x5b5d10, formation.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn load_from_disk(this: u32, path: u32, quiet: u32, dimmed: u32) -> u32 {
    if path == 0 {
        if quiet == 0 {
            formation_error_box(0x8d8);
        }
        return 0;
    }
    let f = exe::crt_fopen(path, 0x98f928);
    if f == 0 {
        if quiet == 0 {
            formation_error_box(0x8e0);
        }
        return 0;
    }
    let nativo = exe::utils_read_file_format_marker(f) != 0xf1ff_fff1;
    let mut id_ = [0u8; 4];
    if crt_fread_one(id_.as_mut_ptr() as u32, 4, f) != 1 {
        return fail_read(quiet, 0x8ea, f);
    }
    let mut id = u32::from_le_bytes(id_);
    if !nativo {
        id = swap_bytes_u32(id);
    }
    if dimmed != 0 {
        id = id.wrapping_sub(0x75bcd15);
    }
    let id = id as i32;
    if !(0x98ec54..=0x98ec5e).contains(&id) {
        return fail_read(quiet, 0x8f7, f);
    }
    if id < 0x98ec59 {
        return fail_read(quiet, 0x900, f);
    }
    let senha = this + formation_fields::PASSWORD;
    if crt_fread_one(senha, 0x32, f) != 1 {
        return fail_read(quiet, 0x909, f);
    }
    let strlen = |a: u32| (0..).take_while(|&k| read_u8(a + k) != 0).count();
    if strlen(senha) != 0 {
        let mut k = 0u32;
        loop {
            let b = read_u8(senha + k);
            write_u8(senha + k, if b == 0xff { 0xff } else { !b }); // cqg8: a senha invertida
            k += 1;
            if k >= (strlen(senha) as u32) {
                break;
            }
        }
    }
    if crt_fread_one(this + formation_fields::CREATOR, 200, f) != 1 {
        return fail_read(quiet, 0x915, f);
    }
    if id >= 0x98ec5a {
        if crt_fread_one(this + formation_fields::FORMATION_MASK, 4, f) != 1 {
            return fail_read(quiet, 0x920, f);
        }
        if !nativo {
            write_u32(this + formation_fields::FORMATION_MASK, swap_bytes_u32(read_u32(this + formation_fields::FORMATION_MASK)));
        }
    } else {
        write_u32(this + formation_fields::FORMATION_MASK, 0);
    }
    if crt_fread_one(this + formation_fields::SLOT_CELLS, 0x16, f) != 1 {
        return fail_read(quiet, 0x930, f);
    }
    if !nativo {
        exe::swap_bytes_16_array(this + formation_fields::SLOT_CELLS, 0xb);
    }
    exe::formation_update_shape_code(this);
    if id >= 0x98ec5c {
        if crt_fread_one(this + formation_fields::DISPLAY_ORDER, 0xb, f) != 1 {
            return fail_read(quiet, 0x940, f);
        }
    } else {
        core::ptr::write_bytes((this + formation_fields::DISPLAY_ORDER) as *mut u8, 0, 0xb);
    }
    if crt_fread_one(this + formation_fields::EXTRA_SLOT_CELLS, 0x16, f) != 1 {
        return fail_read(quiet, 0x94f, f);
    }
    if !nativo {
        exe::swap_bytes_16_array(this + formation_fields::EXTRA_SLOT_CELLS, 0xb);
    }
    if crt_fread_one(this + formation_fields::SLOT_COORDINATES, 0x420, f) != 1 {
        return fail_read(quiet, 0x959, f);
    }
    if !nativo {
        exe::swap_bytes_16_array(this + formation_fields::SLOT_COORDINATES, 0x210);
    }
    if id == 0x98ec59 || id == 0x98ec5a {
        let mut descarte = [0u8; 0x108];
        if crt_fread_one(descarte.as_mut_ptr() as u32, 0x108, f) != 1 {
            return fail_read(quiet, 0x968, f);
        }
        if !nativo {
            exe::swap_bytes_16_array(descarte.as_mut_ptr() as u32, 0x84);
        }
    }
    let team = this + formation_fields::FLAGS;
    if crt_fread_one(team, 4, f) == 1 {
        if !nativo {
            write_u32(team, swap_bytes_u32(read_u32(team)));
        }
    } else if quiet == 0 {
        formation_error_box(0x971);
    }
    if id < 0x98ec5e {
        // simplification: the original copies the local array even when the read fails (stack leftover in a truncated file);
        // the copy starts with zeros
        let mut v = [0u32; 11];
        if crt_fread_one(v.as_mut_ptr() as u32, 0x2c, f) == 1 {
            if !nativo {
                exe::swap_bytes_32_array(v.as_mut_ptr() as u32, 0xb);
            }
        } else if quiet == 0 {
            formation_error_box(0x97b);
        }
        for (k, x) in v.iter().enumerate() {
            write_u32(this + 0x188b + ((8 * k) as u32), *x);
            write_u32(this + 0x188b + ((8 * k) as u32) + 4, 0xa); // cqg8: the default instruction of the old versions
        }
        covered!("cqg_8 old instructions");
    } else if crt_fread_one(this + 0x188b, 0x58, f) == 1 {
        if !nativo {
            exe::swap_bytes_64_array(this + 0x188b, 0xb);
        }
    } else if quiet == 0 {
        formation_error_box(0x988);
    }
    if crt_fread_one(this + formation_fields::MARKING_TYPES, 0xb, f) != 1 && quiet == 0 {
        formation_error_box(0x98f);
    }
    let mut v = read_u32(team);
    if v & 0x4000 == 0 {
        v |= 0x2000; // cqg8: instruction 0x2000 without 0x4000
        write_u32(team, v);
        covered!("cqg_8 instruction 0x2000");
    }
    if id < 0x98ec5d {
        write_u32(team, read_u32(team) | 0x20000);
    }
    let mut c = 0u32;
    for slot in 0..0xbi32 {
        exe::formation_get_slot_coordinate(this, slot as i8, 0, 0, &mut c); // cqg8: the stored home side of stage 0
        covered!("cqg_8 positions redone");
        exe::formation_set_slot_coordinate(this, slot, 0, 0, c); // cqg8: the positions redone by home side
    }
    exe::crt_strtok(path, 0, 0, (this) as *mut u8, (0) as *mut u8);
    exe::formation_build_position_lookup(this);
    write_u32(this + formation_fields::CHANGED_FLAG, 1);
    write_u32(this + formation_fields::HAS_PASSWORD, (read_u8(this + formation_fields::PASSWORD) != 0) as u32);
    write_u32(this + formation_fields::SAVED, 1);
    cash_crt_fclose(f);
    1
}

/// Checks the centre-backs for conflicts: 0 if any slot with an open side is a centre-back's or defensive midfielder's;
/// returns only `al`.
///
/// (thiscall) Like `slots_without_conflict`, for the centre-backs: returns 0 if any of the 11 slots with an open side (0x880) is a
/// centre-back's (4, in cell +0x12d or +0x14e) or a defensive midfielder's (8 in +0x12d; in +0x14e through `exe::formation_get_slot_position`);
/// otherwise 1. Returns only `al`.
/// Original: `centre_backs_without_conflict` (0x5b8dc0, formation.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn centre_backs_without_conflict(this: u32) -> u8 {
    for i in 0..=10u32 {
        let a = read_u16(this + (0x12d + 2 * i as u32));
        let b = read_u16(this + (0x14e + 2 * i as u32));
        if a & 0x880 != 0 && a & (slot_cells::DEFENDER as u16) != 0 {
            return 0;
        }
        if b & 0x880 != 0 && b & 4 != 0 {
            return 0;
        }
        if a & 0x880 != 0 && a & (slot_cells::DEFENSIVE_MIDFIELDER as u16) != 0 {
            return 0;
        }
        if b & 0x880 != 0 && exe::formation_get_slot_position(this, i, 1) & 8 != 0 {
            return 0;
        }
    }
    1
}

/// Stores the general or extra position of the slot, the flags, and recomputes the pitch cells without and with the
/// ball (`exe::formation_get_default_coordinate`). `Formation::set_slot_position(home, position, extra)` (cell,
/// position, extra): without `extra`, the cell's general position (`formation_fields::SLOT_CELLS`, words) changes to
/// `position` (if it changes: the mask `exe::formation_update_shape_code`, the cell's flag
/// `formation_fields::DISPLAY_ORDER` = 1 and that of the other cells with the same position = 0); with or without it,
/// the extra position (`formation_fields::EXTRA_SLOT_CELLS`) = `position`. Then, for each band 0..2 and height 0..3
/// (the low and high word of `exe::formation_get_default_coordinate`'s argument), the pitch cells without and with the
/// ball (`formation_fields::SLOT_COORDINATES` and `formation_fields::SLOT_COORDINATES` + 0x30, + 4 × (height + 4 × band
/// + 24 × cell)): with general = extra, both from the general one; otherwise, by sectors
/// (`exe::formation_split_position_code`): an extra in a sector below the general's gives the extra without the ball
/// and the general with the ball; otherwise the reverse. Finally `formation_fields::CHANGED_FLAG` = 0. Returns 1. Cell
/// outside 0..10: the error box (`formation.cpp 287`) and 0.
/// Original: `Formation::set_slot_position` (0x5b2ba0, formation.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn set_slot_position(this: u32, home: u32, position: u32, extra: u32) -> u32 {
    let k = home as u8 as i8;
    if !(0..=10).contains(&k) {
        show_error_at(FORMATION_CPP, 0x11f);
        return 0;
    }
    let s = k as u32;
    let p = position as u16 as i16;
    let general = this + formation_fields::SLOT_CELLS + 2 * s;
    let extra_of_home = this + formation_fields::EXTRA_SLOT_CELLS + 2 * s;
    if extra == 0 && read_i16(general) != p {
        write_i16(general, p);
        exe::formation_update_shape_code(this);
        write_u8(this + formation_fields::DISPLAY_ORDER + s, 1);
        for j in 0..11u32 {
            if j != s && read_i16(this + formation_fields::SLOT_CELLS + 2 * j) == p {
                write_u8(this + formation_fields::DISPLAY_ORDER + j, 0); // the other square with the same position
            }
        }
    }
    write_i16(extra_of_home, p);
    // 0x5b7e60 and 0x5b73a0 only read the low word of the mask (the original pushes eax with whatever high part it has)
    // the outputs carry over from one iteration to the next, like the original’s locals (uninitialized only if 0x5b73a0 fails
    // right on the first one: zero here)
    let (mut setor_geral, mut setor_extra, mut side, mut out) = (0u16, 0u16, 0u16, 0u32);
    if read_i16(general) == read_i16(extra_of_home) {
        covered!("cpk_7 formation same position");
    } else {
        covered!("cpk_7 formation extra position");
    }
    for band in 0..3u32 {
        for altura in 0..4u32 {
            let arg = band as u32 | (altura as u32) << 16;
            let i = altura + 4 * (band + 6 * s);
            let (sem_bola, com_bola) = (this + formation_fields::SLOT_COORDINATES + 4 * i, this + formation_fields::SLOT_COORDINATES + 0x30 + 4 * i);
            let (g, e) = (read_i16(general) as u16 as u32, read_i16(extra_of_home) as u16 as u32);
            let (a, b) = if g == e {
                (g, g) // the same position with and without the ball
            } else {
                exe::formation_split_position_code(g, &mut setor_geral, &mut side);
                exe::formation_split_position_code(e, &mut setor_extra, &mut side);
                if (setor_extra as i16) < (setor_geral as i16) { // the rearmost extra
                    (e, g)
                } else {
                    (g, e)
                }
            };
            exe::formation_get_default_coordinate(a, (0) as u32 as i8, arg, (&mut out) as *mut u32 as *mut i16);
            write_u32(sem_bola, out);
            exe::formation_get_default_coordinate(b, (1) as u32 as i8, arg, (&mut out) as *mut u32 as *mut i16);
            write_u32(com_bola, out);
        }
    }
    write_u32(this + formation_fields::CHANGED_FLAG, 0);
    1
}

/// Formation: returns byte `i` of the per-position table at `formation_fields::MARKING_TYPES` [inference: the role
/// flags of position `i`; bit 1 marks the goalkeeper].
/// Original: `position_byte` (0x5b57c0, formation.cpp).
pub(crate) unsafe extern "thiscall" fn position_byte(this: u32, i: i8) -> u8 {
    *((this as i32 + (formation_fields::MARKING_TYPES as i32) + i as i32) as u32 as *const u8)
}

/// Builds an empty formation: a 4-4-2 with the default instructions.
///
/// `Formation::Formation()`: the whole record (`formation_fields::SIZE` bytes) zeroed; the name "Uninitialised"; the
/// password (`formation_fields::PASSWORD`) and creator (`formation_fields::CREATOR`) empty and the display order
/// (`formation_fields::DISPLAY_ORDER`, 11 bytes) zeroed; the 11 slots get the default 4-4-2 through
/// `Formation::set_slot_position` (general position, not the extra one: GK; D R, D L, D CL, D CR; M CL, M R, M CR; F CL,
/// F CR; M L), which also sets each slot's pitch coordinates from its positions; the team instructions
/// (`formation_fields::FLAGS`) 0x22a91; each player's instructions (`formation_fields::PLAYER_INSTRUCTIONS`) 0x15552221
/// with 0xa in the high dword; marking types 0x12; no designated people (-1); the position lookup rebuilt
/// (`Formation::build_position_lookup`); changed = 1, no password, not saved. Returns `this`. Runs for the two
/// formations of each side when a match is set up (match_day.cpp, a vector constructor), for each tactics record and for
/// the human manager's own formation.
/// Original: `Formation::Formation` (0x5b27c0, formation.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn formation_new(this: u32) -> u32 {
    core::ptr::write_bytes(this as *mut u8, 0, formation_fields::SIZE as usize);
    copy_c_string(this, FORMATION_UNINITIALISED_NAME);
    write_u8(this + formation_fields::PASSWORD, 0);
    write_u8(this + formation_fields::CREATOR, 0);
    core::ptr::write_bytes((this + formation_fields::DISPLAY_ORDER) as *mut u8, 0, 11);
    for (slot, position) in FORMATION_DEFAULT_POSITIONS.iter().enumerate() {
        exe::formation_set_slot_position(this, slot as u32, *position, 0); // sx10_6: the default 4-4-2
    }
    write_u32(this + formation_fields::FLAGS, FORMATION_DEFAULT_TEAM_INSTRUCTIONS); // sx10_6: default team instructions
    formation_reset_instructions(this);
    covered!("sx10_6 default formation");
    this
}

/// Comparer for `formation_new`: side by side over the whole record.
pub(crate) unsafe extern "thiscall" fn compare_formation_new(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_FORMATION_NEW as u32);
    let reg = [(this, formation_fields::SIZE)];
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(&reg, || o(this), || formation_new(this));
    SCOREBOARD.record(same && r == n, || format!("Formation::Formation({:#x}) {:#x}/{:#x} {:?}", this, r, n, first_differences(&mo, &mr)));
    r
}

/// The common tail of both formation constructors: the default player instructions, marking types 0x12, no designated
/// people (-1), the position lookup rebuilt, then changed = 1, no password and not saved.
pub(crate) unsafe fn formation_reset_instructions(this: u32) {
    for k in 0..11u32 {
        write_u64(this + formation_fields::PLAYER_INSTRUCTIONS + 8 * k, FORMATION_DEFAULT_PLAYER_INSTRUCTIONS); // sx10_6: default player instructions
        write_u8(this + formation_fields::MARKING_TYPES + k, FORMATION_DEFAULT_MARKING_TYPE);
        write_i32(this + formation_fields::DESIGNATED_PEOPLE + 4 * k, -1); // sx10_6: nobody designated
    }
    exe::formation_build_position_lookup(this);
    write_u32(this + formation_fields::CHANGED_FLAG, 1);
    write_u32(this + formation_fields::HAS_PASSWORD, 0);
    write_u32(this + FORMATION_SAVED, 0);
}

/// The name of a formation nothing has named yet: "Uninitialised".
pub(crate) const FORMATION_UNINITIALISED_NAME: u32 = 0x9cc3a8;

/// The default 4-4-2 of slots 0..10 (general position codes): GK; D R, D L, D CL, D CR; M CL, M R, M CR; F CL, F CR;
/// M L.
pub(crate) const FORMATION_DEFAULT_POSITIONS: [u32; 11] = [0x1, 0x804, 0x84, 0x104, 0x404, 0x110, 0x810, 0x410, 0x140, 0x440, 0x90];

/// The team instructions of a new formation.
pub(crate) const FORMATION_DEFAULT_TEAM_INSTRUCTIONS: u32 = 0x22a91;

/// The instructions of each player of a new formation (the low dword 0x15552221, the high dword 0xa).
pub(crate) const FORMATION_DEFAULT_PLAYER_INSTRUCTIONS: u64 = 0x0000_000a_1555_2221;

/// The marking type of each slot of a new formation.
pub(crate) const FORMATION_DEFAULT_MARKING_TYPE: u8 = 0x12;

/// The dword after `formation_fields::HAS_PASSWORD`: 1 once the formation was read from or written to a file
/// [inference: "saved"].
pub(crate) const FORMATION_SAVED: u32 = 0x1887;

/// Builds a formation from one side of a match record, named after the opposing club.
///
/// `Formation::Formation(record, side)`: no record: the formation.cpp 0xb5 box and the record is left as it was (not
/// even cleared: a defect of the original). Otherwise the name is "Formation vs <club>" with the short name of the other
/// side's club (side 0 gives the away club, `match_record::AWAY_CLUB_ID`; any other the home club) and its gender twice
/// (`langlib_sprintf`); the password and creator empty and the display order zeroed; each of the 11 slots gets the
/// side's general position (the word at side block +0x154 + 2 × slot) and then its extra position (+0x16a + 2 × slot)
/// through `Formation::set_slot_position`; the team instructions from the side block +0x180; then, as in the default
/// constructor, each player's instructions 0x15552221 with 0xa, marking types 0x12, no designated people, the position
/// lookup rebuilt, no password, not saved and changed = 1. The rest of the record is not touched. Returns `this`.
/// Used by the tactics screens to show the opposition's formation of a match.
/// Original: `Formation::Formation` (0x5b2930, formation.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn formation_new_vs_club(this: u32, record: u32, side: u32) -> u32 {
    if record == 0 {
        formation_error_box(0xb5);
        return this;
    }
    let side = side as u8 as i8;
    let opponent = club_at(read_i32(record + if side == 0 { match_record::AWAY_CLUB_ID } else { match_record::HOME_CLUB_ID }) as i32);
    let gender = opponent.short_gender_name() as i8 as i32;
    let langlib: unsafe extern "C" fn(u32, u32, ...) -> u32 = core::mem::transmute(FN_LANGLIB_SPRINTF as usize);
    langlib(this, FORMATION_VS_CLUB_NAME, gender, gender, opponent.addr() + club::SHORT_NAME);
    write_u8(this + formation_fields::PASSWORD, 0);
    write_u8(this + formation_fields::CREATOR, 0);
    core::ptr::write_bytes((this + formation_fields::DISPLAY_ORDER) as *mut u8, 0, 11);
    let block = (record as i32 + side as i32 * match_record::SIDE_SIZE as i32) as u32;
    for slot in 0..11u32 {
        // the side block's general (+0x154) and extra (+0x16a) position words of each slot
        exe::formation_set_slot_position(this, slot as u32, read_u16(block + match_record::HOME_FORMATION_X + 2 * slot) as u32, 0); // sx10_7: the side's general positions
        exe::formation_set_slot_position(this, slot as u32, read_u16(block + match_record::HOME_FORMATION_Y + 2 * slot) as u32, 1);
    }
    write_u32(this + formation_fields::FLAGS, read_u32(block + match_record::HOME_TACTICS_FLAGS)); // the side block's team instructions
    for k in 0..11u32 {
        write_u64(this + formation_fields::PLAYER_INSTRUCTIONS + 8 * k, 0x0000_000a_1555_2221);
        write_u8(this + formation_fields::MARKING_TYPES + k, 0x12);
        write_i32(this + formation_fields::DESIGNATED_PEOPLE + 4 * k, -1);
    }
    exe::formation_build_position_lookup(this);
    write_u32(this + formation_fields::HAS_PASSWORD, 0);
    write_u32(this + formation_fields::SAVED, 0); // saved [inference]
    write_u32(this + formation_fields::CHANGED_FLAG, 1);
    covered!("sx10_7 formation vs club");
    this
}

/// Swaps two slots completely.
///
/// `Formation::swap_slots(a, b)`: a slot outside 0..10: the formation.cpp box (0x1df for `a`, 0x1e7 for `b`) and 0.
/// The general positions are exchanged one at a time, each only if it differs: `a` takes `b`'s (then the display order
/// of `a` is 1 and 0 on every other slot with that position, `b` included) and `b` takes `a`'s old one (display order 1,
/// 0 on the others with it), each redoing the mask (`Formation::update_shape_code`). Then the extra positions, the 24
/// pitch coordinates of each slot (both phases, every zone), the player instructions, the marking types and the
/// designated people are exchanged (`utils_swap_bytes`). Changed = 0. Returns 1.
/// Original: `Formation::swap_slots` (0x5b2f30, formation.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn formation_swap_slots(this: u32, a: u32, b: u32) -> u32 {
    if !formation_slot_ok(a) {
        formation_error_box(0x1df);
        return 0;
    }
    if !formation_slot_ok(b) {
        formation_error_box(0x1e7);
        return 0;
    }
    let (a, b) = (a as u8 as u32, b as u8 as u32);
    let old_a = formation_general(this, a);
    if old_a != formation_general(this, b) {
        formation_take_position(this, a, formation_general(this, b)); // sx10_7: a takes b's position
    }
    if formation_general(this, b) != old_a {
        formation_take_position(this, b, old_a);
    }
    let swap = |offset: u32, size: u32| exe::utils_swap_bytes((this + offset + size * a) as *mut i32, (this + offset + size * b) as *mut i32, size as u32);
    swap(formation_fields::EXTRA_SLOT_CELLS, 2);
    swap(formation_fields::SLOT_COORDINATES, 0x60); // ponytail: one swap of the 0x60 bytes; the original makes 24 of 4
    swap(formation_fields::PLAYER_INSTRUCTIONS, 8);
    swap(formation_fields::MARKING_TYPES, 1);
    swap(formation_fields::DESIGNATED_PEOPLE, 4);
    write_u32(this + formation_fields::CHANGED_FLAG, 0);
    covered!("sx10_7 swap slots");
    1
}

/// Lists the 11 slots from the goalkeeper forwards, left to right within each line.
///
/// `Formation::get_slots_in_position_order(out, size)`: no buffer: the formation.cpp 0x221 box and 0; a size below 11:
/// the 0x229 box and 0. Then 11 times the slot not listed yet with the smallest sort key of its general position (line
/// × 10 plus side: left, right, centre left, centre, centre right; the first one on a tie) goes into `out`. Returns 1.
/// Original: `Formation::get_slots_in_position_order` (0x5b31b0, formation.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn formation_slots_in_position_order(this: u32, out: u32, size: u32) -> u32 {
    if out == 0 {
        formation_error_box(0x221);
        return 0;
    }
    if (size as i32) < 11 {
        formation_error_box(0x229);
        return 0;
    }
    let mut listed = [false; 11];
    for k in 0..11u32 {
        let mut best: i16 = 1000;
        for slot in 0..11u32 {
            if listed[slot as usize] {
                continue;
            }
            let key = formation_position_order(formation_general(this, slot));
            if key < best { // sx10_7: the smallest key first
                best = key;
                write_u8(out + k, slot as u8);
            }
        }
        listed[read_u8(out + k) as u32 as usize] = true;
    }
    1
}

/// Sets the pitch coordinates of all 11 slots for one phase and ball zone.
///
/// `Formation::set_zone_coordinates(phase, zone, coordinates)`: phase outside 0..1: the formation.cpp 0x383 box and 0;
/// zone outside band 0..2, height 0..3: 0x38c; no array: 0x394. Each slot k gets coordinate k of the array through
/// `Formation::set_slot_coordinate` (which also picks its positions). Changed = 0. Returns 1.
/// Original: `Formation::set_zone_coordinates` (0x5b3de0, formation.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn formation_set_zone_coordinates(this: u32, stage: u32, zone: u32, coordinates: u32) -> u32 {
    let line = if !formation_stage_ok(stage) { 0x383 } else if !formation_zone_ok(zone) { 0x38c } else if coordinates == 0 { 0x394 } else { 0 };
    if line != 0 {
        formation_error_box(line);
        return 0;
    }
    for slot in 0..11u32 {
        exe::formation_set_slot_coordinate(this, slot as i32, stage as i32, zone, read_u32(coordinates + 4 * slot));
    }
    write_u32(this + formation_fields::CHANGED_FLAG, 0);
    covered!("sx10_7 set zone coordinates");
    1
}

/// Copies the pitch coordinates of all 11 slots for one phase and ball zone.
///
/// `Formation::get_zone_coordinates(phase, zone, out)`: phase outside 0..1: the formation.cpp 0x3b7 box and 0; zone
/// outside band 0..2, height 0..3: 0x3c0; no array: 0x3c8. Coordinate k of `out` is slot k's
/// (`Formation::get_slot_coordinate`). Returns 1.
/// Original: `Formation::get_zone_coordinates` (0x5b3f90, formation.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn formation_get_zone_coordinates(this: u32, stage: u32, zone: u32, out: u32) -> u32 {
    let line = if !formation_stage_ok(stage) { 0x3b7 } else if !formation_zone_ok(zone) { 0x3c0 } else if out == 0 { 0x3c8 } else { 0 };
    if line != 0 {
        formation_error_box(line);
        return 0;
    }
    for slot in 0..11u32 {
        exe::formation_get_slot_coordinate(this, slot as i8, stage as i8, zone, (out + 4 * slot) as *mut u32);
    }
    1
}

/// Sets the pitch coordinates of every slot in every ball zone of one phase.
///
/// `Formation::set_phase_coordinates(phase, coordinates)`: phase outside 0..1: the formation.cpp 0x3e9 box and 0; no
/// array: 0x3f1. The array runs band 0..2, then height 0..3, then slot 0..10 (132 coordinates), each set through
/// `Formation::set_slot_coordinate`. Changed = 0. Returns 1.
/// Original: `Formation::set_phase_coordinates` (0x5b4120, formation.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn formation_set_phase_coordinates(this: u32, stage: u32, coordinates: u32) -> u32 {
    let line = if !formation_stage_ok(stage) { 0x3e9 } else if coordinates == 0 { 0x3f1 } else { 0 };
    if line != 0 {
        formation_error_box(line);
        return 0;
    }
    let mut next = coordinates;
    for band in 0..3u32 {
        for height in 0..4u32 {
            for slot in 0..11i32 {
                exe::formation_set_slot_coordinate(this, slot, stage as i32, band | height << 16, read_u32(next));
                next += 4;
            }
        }
    }
    write_u32(this + formation_fields::CHANGED_FLAG, 0);
    covered!("sx10_7 set phase coordinates");
    1
}

/// Copies the pitch coordinates of every slot in every ball zone of one phase.
///
/// `Formation::get_phase_coordinates(phase, out)`: phase outside 0..1: the formation.cpp 0x41f box and 0; no array:
/// 0x427. Fills `out` band 0..2, then height 0..3, then slot 0..10 (`Formation::get_slot_coordinate`). Returns 1.
/// Original: `Formation::get_phase_coordinates` (0x5b42a0, formation.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn formation_get_phase_coordinates(this: u32, stage: u32, out: u32) -> u32 {
    let line = if !formation_stage_ok(stage) { 0x41f } else if out == 0 { 0x427 } else { 0 };
    if line != 0 {
        formation_error_box(line);
        return 0;
    }
    let mut next = out;
    for band in 0..3u32 {
        for height in 0..4u32 {
            for slot in 0..11i8 {
                exe::formation_get_slot_coordinate(this, slot, stage as i8, band | height << 16, next as *mut u32);
                next += 4;
            }
        }
    }
    1
}

/// Finds the slot standing on a pitch point in one phase and ball zone.
///
/// `Formation::find_slot_at_coordinate(phase, zone, point)`: phase outside 0..1: the formation.cpp 0x453 box and 0;
/// zone outside band 0..2, height 0..3: 0x45c; a point outside x 0..0x1a, y 0..0x23: 0x465. Otherwise the first slot
/// whose coordinate (`Formation::get_slot_coordinate`) equals the point, or 0xff. Only `al` is the result.
/// Original: `Formation::find_slot_at_coordinate` (0x5b4410, formation.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn formation_find_slot_at_coordinate(this: u32, stage: u32, zone: u32, point: u32) -> u8 {
    let line = if !formation_stage_ok(stage) { 0x453 } else if !formation_zone_ok(zone) { 0x45c } else if !formation_point_ok(point) { 0x465 } else { 0 };
    if line != 0 {
        formation_error_box(line);
        return 0;
    }
    let mut at = 0u32;
    for slot in 0..11i8 {
        exe::formation_get_slot_coordinate(this, slot, stage as i8, zone, &mut at);
        if at == point { // sx10_7: the slot on the point
            return slot as u8;
        }
    }
    0xff
}

/// Exchanges the pitch coordinates of two slots in one phase and ball zone.
///
/// `Formation::swap_slot_coordinates(a, b, phase, zone)`: `a` outside 0..10: the formation.cpp 0x48b box and 0; `b`:
/// 0x493; phase outside 0..1: 0x49b; zone outside band 0..2, height 0..3: 0x4a4. Reads both coordinates
/// (`Formation::get_slot_coordinate`), sets `a` to `b`'s and then `b` to `a`'s (`Formation::set_slot_coordinate`, which
/// picks their positions again). Changed = 0. Returns 1.
/// Original: `Formation::swap_slot_coordinates` (0x5b45b0, formation.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn formation_swap_slot_coordinates(this: u32, a: u32, b: u32, stage: u32, zone: u32) -> u32 {
    let line = if !formation_slot_ok(a) {
        0x48b
    } else if !formation_slot_ok(b) {
        0x493
    } else if !formation_stage_ok(stage) {
        0x49b
    } else if !formation_zone_ok(zone) {
        0x4a4
    } else {
        0
    };
    if line != 0 {
        formation_error_box(line);
        return 0;
    }
    let (mut at_a, mut at_b) = (0u32, 0u32);
    exe::formation_get_slot_coordinate(this, a as i8, stage as i8, zone, &mut at_a);
    exe::formation_get_slot_coordinate(this, b as i8, stage as i8, zone, &mut at_b);
    exe::formation_set_slot_coordinate(this, a as i32, stage as i32, zone, at_b); // sx10_7: a gets b's point
    exe::formation_set_slot_coordinate(this, b as i32, stage as i32, zone, at_a);
    write_u32(this + formation_fields::CHANGED_FLAG, 0);
    covered!("sx10_7 swap slot coordinates");
    1
}

/// Copies one ball zone's coordinates to the opposite flank, mirrored left to right.
///
/// `Formation::mirror_zone_coordinates(phase, zone)`: phase outside 0..1: the formation.cpp 0x4c9 box and 0; zone
/// outside band 0..2, height 0..3: 0x4d2. Reads the 11 coordinates of the zone and mirrors each across (x becomes 0x1a −
/// x). Then, line by line (goalkeeper to forward) among the slots of that line not yet paired, the leftmost and the
/// rightmost (smallest and largest mirrored x; the first one on a tie) exchange their coordinates and are paired, again
/// until a line has fewer than two left (or both ends are the same slot): so each left player keeps the left side.
/// Every slot then gets its coordinate in the zone of the opposite band (2 − band, same height) through
/// `Formation::set_slot_coordinate`. Changed = 0. Returns 1.
/// Original: `Formation::mirror_zone_coordinates` (0x5b47a0, formation.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn formation_mirror_zone_coordinates(this: u32, stage: u32, zone: u32) -> u32 {
    let line = if !formation_stage_ok(stage) { 0x4c9 } else if !formation_zone_ok(zone) { 0x4d2 } else { 0 };
    if line != 0 {
        formation_error_box(line);
        return 0;
    }
    let mut points = [0u32; 11];
    for slot in 0..11u32 {
        exe::formation_get_slot_coordinate(this, slot as i8, stage as i8, zone, &mut points[slot as usize]);
        let x = FORMATION_MAX_X.wrapping_sub(points[slot as usize] as u16 as i16) as u16; // sx10_7: mirrored across
        points[slot as usize] = (points[slot as usize] & 0xffff_0000) | x as u32;
    }
    let mut paired = [false; 11];
    for &bit in FORMATION_LINE_BITS.iter() {
        loop {
            let (mut min_x, mut max_x) = (FORMATION_MAX_X + 1, -1i16);
            let (mut left, mut right) = (0u32, 0u32);
            for slot in 0..11u32 {
                if paired[slot as usize] || formation_general(this, slot) & bit == 0 {
                    continue;
                }
                let x = points[slot as usize] as u16 as i16;
                if x < min_x {
                    min_x = x;
                    left = slot;
                }
                if x > max_x {
                    max_x = x;
                    right = slot;
                }
            }
            if min_x > FORMATION_MAX_X || max_x < 0 || left == right {
                break;
            }
            points.swap(left as usize, right as usize); // sx10_7: the two ends of the line swap
            paired[left as usize] = true;
            paired[right as usize] = true;
        }
    }
    let opposite = (zone & 0xffff_0000) | (2u16.wrapping_sub(zone as u16)) as u32;
    for slot in 0..11u32 {
        exe::formation_set_slot_coordinate(this, slot as i32, stage as i32, opposite, points[slot as usize]);
    }
    write_u32(this + formation_fields::CHANGED_FLAG, 0);
    covered!("sx10_7 mirror zone");
    1
}

/// Whether any coordinate of a slot differs from the default its positions give.
///
/// `Formation::is_slot_customised(slot)`: slot outside 0..10: the formation.cpp 0x538 box and 0. Otherwise 1 as soon as
/// `Formation::is_slot_coordinate_customised` answers 1 for a phase (0..1), band (0..2) and height (0..3), else 0.
/// Original: `Formation::is_slot_customised` (0x5b4a60, formation.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn formation_is_slot_customised(this: u32, slot: u32) -> u32 {
    if !formation_slot_ok(slot) {
        formation_error_box(0x538);
        return 0;
    }
    let customised: unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u32 = core::mem::transmute(FN_FORMATION_IS_SLOT_COORDINATE_CUSTOMISED as usize);
    for stage in 0..2u32 {
        for band in 0..3u32 {
            for height in 0..4u32 {
                if customised(this, slot, stage, band | height << 16) != 0 {
                    return 1;
                }
            }
        }
    }
    0
}

/// Whether a slot's coordinate in one phase and ball zone differs from the default its positions give.
///
/// `Formation::is_slot_coordinate_customised(slot, phase, zone)`: slot outside 0..10: the formation.cpp 0x567 box and
/// 0; phase outside 0..1: 0x56f; zone outside band 0..8, height 0..0xb: 0x578 (wider than the 3 × 4 zones: a defect of
/// the original, an out-of-range zone reads another slot's coordinates). The default coordinates come from the slot's
/// positions as `Formation::set_slot_position` lays them out (`formation_get_default_coordinate`): with the general and
/// extra positions equal, both phases from the general one; otherwise, by sectors (`formation_split_position_code`), an
/// extra in a sector below the general's gives the extra without the ball and the general with it, else the reverse.
/// The phase asked is compared with the stored coordinate (`formation_fields::SLOT_COORDINATES`, + 0x30 with the ball):
/// 1 if it differs, else 0.
/// Original: `Formation::is_slot_coordinate_customised` (0x5b4b70, formation.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn formation_is_slot_coordinate_customised(this: u32, slot: u32, stage: u32, zone: u32) -> u32 {
    let (band, height) = (zone as u16 as i16, (zone >> 16) as u16 as i16);
    let line = if !formation_slot_ok(slot) {
        0x567
    } else if !formation_stage_ok(stage) {
        0x56f
    } else if !(0..=8).contains(&band) || !(0..=0xb).contains(&height) {
        0x578
    } else {
        0
    };
    if line != 0 {
        formation_error_box(line);
        return 0;
    }
    let (slot, stage) = (slot as u8 as u32, stage as u8);
    let general = formation_general(this, slot);
    let extra = read_u16(this + formation_fields::EXTRA_SLOT_CELLS + 2 * slot);
    let (without_ball, with_ball) = if general == extra {
        (general, general)
    } else {
        let (mut general_sector, mut extra_sector, mut side) = (0u16, 0u16, 0u16);
        exe::formation_split_position_code(general as u32, &mut general_sector, &mut side);
        exe::formation_split_position_code(extra as u32, &mut extra_sector, &mut side);
        if (extra_sector as i16) < (general_sector as i16) {
            (extra, general)
        } else {
            (general, extra)
        }
    };
    let stored = |phase: u32| {
        let index = height as i32 + 4 * (band as i32 + 6 * slot as i32);
        read_u32((this as i32 + (formation_fields::SLOT_COORDINATES + 0x30 * phase) as i32 + 4 * index) as u32)
    };
    let mut default = 0u32;
    exe::formation_get_default_coordinate(without_ball as u32, 0, zone, (&mut default) as *mut u32 as *mut i16);
    if stage == 0 && stored(0) != default { // sx10_7: the phase without the ball moved
        return 1;
    }
    exe::formation_get_default_coordinate(with_ball as u32, 1, zone, (&mut default) as *mut u32 as *mut i16);
    if stage == 1 && stored(1) != default {
        return 1;
    }
    0
}

/// Comparer for `formation_new_vs_club`: side by side over the record (a bad record shows the box: original only).
pub(crate) unsafe extern "thiscall" fn compare_formation_new_vs_club(this: u32, record: u32, side: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_FORMATION_NEW_VS_CLUB as u32);
    if record == 0 {
        return o(this, record, side);
    }
    formation_side_by_side(&format!("Formation vs club ({:#x}, side {})", this, side as u8), &formation_whole(this), || o(this, record, side), || formation_new_vs_club(this, record, side))
}

/// Comparer for `formation_swap_slots`.
pub(crate) unsafe extern "thiscall" fn compare_formation_swap_slots(this: u32, a: u32, b: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_FORMATION_SWAP_SLOTS as u32);
    if !formation_slot_ok(a) || !formation_slot_ok(b) {
        return o(this, a, b);
    }
    formation_side_by_side(&format!("Formation::swap_slots({}, {})", a as u8, b as u8), &formation_whole(this), || o(this, a, b), || formation_swap_slots(this, a, b))
}

/// Comparer for `formation_slots_in_position_order`: the 11 bytes written.
pub(crate) unsafe extern "thiscall" fn compare_formation_slots_in_position_order(this: u32, out: u32, size: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_FORMATION_SLOTS_IN_POSITION_ORDER as u32);
    if out == 0 || (size as i32) < 11 {
        return o(this, out, size);
    }
    formation_side_by_side("Formation::get_slots_in_position_order", &[(out, 11)], || o(this, out, size), || formation_slots_in_position_order(this, out, size))
}

/// Comparer for `formation_set_zone_coordinates`.
pub(crate) unsafe extern "thiscall" fn compare_formation_set_zone_coordinates(this: u32, stage: u32, zone: u32, coordinates: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u32>(IDX_FORMATION_SET_ZONE_COORDINATES as u32);
    if !formation_stage_ok(stage) || !formation_zone_ok(zone) || coordinates == 0 {
        return o(this, stage, zone, coordinates);
    }
    formation_side_by_side(&format!("Formation::set_zone_coordinates({}, {:#x})", stage as u8, zone), &formation_whole(this), || o(this, stage, zone, coordinates), || formation_set_zone_coordinates(this, stage, zone, coordinates))
}

/// Comparer for `formation_get_zone_coordinates`: the 11 coordinates written.
pub(crate) unsafe extern "thiscall" fn compare_formation_get_zone_coordinates(this: u32, stage: u32, zone: u32, out: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u32>(IDX_FORMATION_GET_ZONE_COORDINATES as u32);
    if !formation_stage_ok(stage) || !formation_zone_ok(zone) || out == 0 {
        return o(this, stage, zone, out);
    }
    formation_side_by_side(&format!("Formation::get_zone_coordinates({}, {:#x})", stage as u8, zone), &[(out, 44)], || o(this, stage, zone, out), || formation_get_zone_coordinates(this, stage, zone, out))
}

/// Comparer for `formation_set_phase_coordinates`.
pub(crate) unsafe extern "thiscall" fn compare_formation_set_phase_coordinates(this: u32, stage: u32, coordinates: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_FORMATION_SET_PHASE_COORDINATES as u32);
    if !formation_stage_ok(stage) || coordinates == 0 {
        return o(this, stage, coordinates);
    }
    formation_side_by_side(&format!("Formation::set_phase_coordinates({})", stage as u8), &formation_whole(this), || o(this, stage, coordinates), || formation_set_phase_coordinates(this, stage, coordinates))
}

/// Comparer for `formation_get_phase_coordinates`: the 132 coordinates written.
pub(crate) unsafe extern "thiscall" fn compare_formation_get_phase_coordinates(this: u32, stage: u32, out: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_FORMATION_GET_PHASE_COORDINATES as u32);
    if !formation_stage_ok(stage) || out == 0 {
        return o(this, stage, out);
    }
    formation_side_by_side(&format!("Formation::get_phase_coordinates({})", stage as u8), &[(out, 132 * 4)], || o(this, stage, out), || formation_get_phase_coordinates(this, stage, out))
}

/// Comparer for `formation_find_slot_at_coordinate`: the slot found.
pub(crate) unsafe extern "thiscall" fn compare_formation_find_slot_at_coordinate(this: u32, stage: u32, zone: u32, point: u32) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u8>(IDX_FORMATION_FIND_SLOT_AT_COORDINATE as u32);
    let r = o(this, stage, zone, point);
    if !formation_stage_ok(stage) || !formation_zone_ok(zone) || !formation_point_ok(point) {
        return r;
    }
    let n = formation_find_slot_at_coordinate(this, stage, zone, point);
    SCOREBOARD.record(r == n, || format!("Formation::find_slot_at_coordinate({}, {:#x}, {:#x}) {}/{}", stage as u8, zone, point, r, n));
    r
}

/// Comparer for `formation_swap_slot_coordinates`.
pub(crate) unsafe extern "thiscall" fn compare_formation_swap_slot_coordinates(this: u32, a: u32, b: u32, stage: u32, zone: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, u32) -> u32>(IDX_FORMATION_SWAP_SLOT_COORDINATES as u32);
    if !formation_slot_ok(a) || !formation_slot_ok(b) || !formation_stage_ok(stage) || !formation_zone_ok(zone) {
        return o(this, a, b, stage, zone);
    }
    formation_side_by_side(&format!("Formation::swap_slot_coordinates({}, {}, {}, {:#x})", a as u8, b as u8, stage as u8, zone), &formation_whole(this), || o(this, a, b, stage, zone), || formation_swap_slot_coordinates(this, a, b, stage, zone))
}

/// Comparer for `formation_mirror_zone_coordinates`.
pub(crate) unsafe extern "thiscall" fn compare_formation_mirror_zone_coordinates(this: u32, stage: u32, zone: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_FORMATION_MIRROR_ZONE_COORDINATES as u32);
    if !formation_stage_ok(stage) || !formation_zone_ok(zone) {
        return o(this, stage, zone);
    }
    formation_side_by_side(&format!("Formation::mirror_zone_coordinates({}, {:#x})", stage as u8, zone), &formation_whole(this), || o(this, stage, zone), || formation_mirror_zone_coordinates(this, stage, zone))
}

/// Comparer for `formation_is_slot_customised`: the answer.
pub(crate) unsafe extern "thiscall" fn compare_formation_is_slot_customised(this: u32, slot: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_FORMATION_IS_SLOT_CUSTOMISED as u32)(this, slot);
    if formation_slot_ok(slot) {
        let n = formation_is_slot_customised(this, slot);
        SCOREBOARD.record(r == n, || format!("Formation::is_slot_customised({}) {}/{}", slot as u8, r, n));
    }
    r
}

/// Comparer for `formation_is_slot_coordinate_customised`: the answer (a bad argument shows the box: original only).
pub(crate) unsafe extern "thiscall" fn compare_formation_is_slot_coordinate_customised(this: u32, slot: u32, stage: u32, zone: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u32>(IDX_FORMATION_IS_SLOT_COORDINATE_CUSTOMISED as u32)(this, slot, stage, zone);
    let (band, height) = (zone as u16 as i16, (zone >> 16) as u16 as i16);
    if formation_slot_ok(slot) && formation_stage_ok(stage) && (0..=8).contains(&band) && (0..=0xb).contains(&height) {
        let n = formation_is_slot_coordinate_customised(this, slot, stage, zone);
        SCOREBOARD.record(r == n, || format!("Formation::is_slot_coordinate_customised({}, {}, {:#x}) {}/{}", slot as u8, stage as u8, zone, r, n));
    }
    r
}

/// Finds another slot standing on the same pitch point in one phase and ball zone.
///
/// `Formation::check_duplicate_coordinate(slot, phase, zone, out)`: slot outside 0..10: the formation.cpp 0x5ce box and
/// 0; phase outside 0..1: 0x5d6; zone outside band 0..8, height 0..0xb: 0x5df (wider than the 3 × 4 zones, as in
/// is_slot_coordinate_customised). Otherwise `out` = 0 and the first other slot whose stored coordinate
/// (`formation_fields::SLOT_COORDINATES`, + 0x30 with the ball) equals this slot's decides: a later slot sets `out` =
/// 1 and gives 1, an earlier one gives 0. No other slot there: 1.
/// Original: `Formation::check_duplicate_coordinate` (0x5b4ee0, formation.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn formation_check_duplicate_coordinate(this: u32, slot: u32, stage: u32, zone: u32, out: *mut u32) -> u32 {
    let (s, phase) = (slot as u8 as i8, stage as u8 as i8);
    let (band, height) = (zone as u16 as i16, (zone >> 16) as u16 as i16);
    let line = if !(0..=10).contains(&s) {
        0x5ce
    } else if !(0..=1).contains(&phase) {
        0x5d6
    } else if !(0..=8).contains(&band) || !(0..=0xb).contains(&height) {
        0x5df
    } else {
        0
    };
    if line != 0 {
        formation_error_box(line);
        return 0;
    }
    let point = |k: i32| {
        let index = height as i32 + 4 * (band as i32 + 3 * phase as i32 + 6 * k);
        read_u32((this as i32 + formation_fields::SLOT_COORDINATES as i32 + 4 * index as i32) as u32)
    };
    *out = 0;
    for k in 0..11i32 {
        if k == s as i32 || point(k) != point(s as i32) {
            continue;
        }
        if k > s as i32 { // sx10_8: a later slot on the same point
            *out = 1;
            return 1;
        }
        return 0;
    }
    1
}

/// Writes the formation to a .pct file.
///
/// `Formation::save_to_disk(path, quiet, obfuscated)`: no path (line 0x9ca) or a file that does not open for writing
/// (0x9f4): 0, with the formation.cpp box unless `quiet`. Then, each write checked: the identifier 0x98ec5e (plus
/// 123456789 when `obfuscated`; 0xa03), the password (`formation_fields::PASSWORD`, 50 bytes) inverted for the file and
/// inverted back afterwards (0xa16), the creator (200 bytes, 0xa26), the formation mask (0xa33), the 11 general
/// positions (0xa40), the display order (0xa4d), the 11 extra positions (0xa5a) and the coordinates (0x420 bytes,
/// 0xa67): a failed one closes the file and gives 0 (the box unless `quiet`). The team instructions (0xa74), the player
/// instructions (0x58 bytes, 0xa7f) and the marking types (0xa8a) only show the box when they fail. The file ends with
/// the native format marker (`utils` 0x90c1a0) and is closed; the formation takes the file's name (`_splitpath` into
/// +0), changed = 1, has password = the password is not empty, saved = 1. Returns 1. The designated people are not
/// saved. The original also formats a specific message for each failure into a local that is never shown.
/// Original: `Formation::save_to_disk` (0x5b6900, formation.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn formation_save_to_disk(this: u32, path: u32, quiet: u32, obfuscated: u32) -> u32 {
    if path == 0 {
        if quiet == 0 {
            formation_error_box(0x9ca);
        }
        return 0;
    }
    let file = exe::crt_fopen(path, FORMATION_WRITE_MODE);
    if file == 0 {
        if quiet == 0 {
            formation_error_box(0x9f4);
        }
        return 0;
    }
    let mut id = FORMATION_FILE_ID;
    if obfuscated != 0 {
        id = id.wrapping_add(FORMATION_FILE_OBFUSCATION);
    }
    let write = |at: u32, size: u32| exe::crt_fwrite(at, size, 1, file) == 1;
    if !write(&mut id as *mut u32 as u32, 4) {
        return formation_save_failed(quiet, 0xa03, file);
    }
    let password = this + formation_fields::PASSWORD;
    formation_flip_password(password); // sx10_8: the password inverted for the file
    let written = write(password, 0x32);
    formation_flip_password(password);
    if !written {
        return formation_save_failed(quiet, 0xa16, file);
    }
    for (offset, size, line) in [
        (formation_fields::CREATOR, 200, 0xa26),
        (formation_fields::FORMATION_MASK, 4, 0xa33),
        (formation_fields::SLOT_CELLS, 0x16, 0xa40),
        (formation_fields::DISPLAY_ORDER, 0xb, 0xa4d),
        (formation_fields::EXTRA_SLOT_CELLS, 0x16, 0xa5a),
        (formation_fields::SLOT_COORDINATES, 0x420, 0xa67),
    ] {
        if !write(this + offset, size) {
            return formation_save_failed(quiet, line, file);
        }
    }
    for (offset, size, line) in [(formation_fields::FLAGS, 4, 0xa74), (formation_fields::PLAYER_INSTRUCTIONS, 0x58, 0xa7f), (formation_fields::MARKING_TYPES, 0xb, 0xa8a)] {
        if !write(this + offset, size) && quiet == 0 {
            formation_error_box(line);
        }
    }
    let marker: unsafe extern "C" fn(u32, u32) = core::mem::transmute(FN_UTILS_WRITE_FILE_FORMAT_MARKER as usize);
    marker(file, FORMATION_FILE_NATIVE_MARKER);
    exe::crt_fclose(file);
    exe::crt_strtok(path, 0, 0, this as *mut u8, core::ptr::null_mut());
    write_u32(this + formation_fields::CHANGED_FLAG, 1);
    write_u32(this + formation_fields::HAS_PASSWORD, (read_u8(password) != 0) as u32);
    write_u32(this + formation_fields::SAVED, 1); // saved [inference]
    covered!("sx10_8 formation saved");
    1
}

/// Writes the long name of a position code with its side, e.g. "Defender Centre Left".
///
/// `formation_get_position_name(code, out, size, strict)`: no buffer or a size below 100: the formation.cpp 0xc80 box
/// and 0. The goalkeeper (bit 1) gives "Goalkeeper". Otherwise the first line bit (sweeper 2, defender 4, defensive
/// midfielder 8, midfielder 0x10, attacking midfielder 0x20, forward 0x40) and the first side bit (left 0x80, centre
/// left 0x100, centre 0x200, centre right 0x400, right 0x800) are joined as "<position> <side>" (`langlib_sprintf`);
/// a missing one is empty, or with `strict` the box (0xcbd for the line, 0xcea for the side) and 0. Returns 1.
/// Original: `formation_get_position_name` (0x5b7580, formation.cpp, cdecl).
pub(crate) unsafe extern "C" fn formation_position_name(code: u32, out: u32, size: u32, strict: u32) -> u32 {
    let mut position = [0u8; 100];
    let mut side = [0u8; 100];
    position[0] = read_u8(EMPTY_STRING);
    side[0] = read_u8(EMPTY_STRING);
    if out == 0 || (size as i32) < 100 {
        formation_error_box(0xc80);
        return 0;
    }
    write_u8(out, 0);
    let code = code as u16;
    if code & 1 != 0 {
        formation_name_text(out, FORMATION_GOALKEEPER_NAME);
        return 1;
    }
    match FORMATION_LINE_NAMES.iter().find(|(bit, _)| code & bit != 0) {
        Some(&(_, name)) => formation_name_text(position.as_mut_ptr() as u32, name),
        None if strict != 0 => {
            formation_error_box(0xcbd);
            return 0;
        }
        None => {}
    }
    match FORMATION_SIDE_NAMES.iter().find(|(bit, _)| code & bit != 0) {
        Some(&(_, name)) => formation_name_text(side.as_mut_ptr() as u32, name), // sx10_8: the side's name
        None if strict != 0 => {
            formation_error_box(0xcea);
            return 0;
        }
        None => {}
    }
    let langlib: unsafe extern "C" fn(u32, u32, ...) -> u32 = core::mem::transmute(FN_LANGLIB_SPRINTF as usize);
    langlib(out, FORMATION_POSITION_AND_SIDE, position.as_ptr(), side.as_ptr());
    1
}

/// Writes the abbreviation of a position code, such as GK, DL or AMC.
///
/// `formation_get_position_abbreviation(code, out, size, line_only)`: no buffer or a size below 10: the formation.cpp
/// 0xd0c box and 0. The goalkeeper gives "GK". Otherwise the first line bit gives SW, D, DM, M, AM or F (none: the
/// 0xd47 box and 0); with `line_only` an abbreviation longer than one letter is the whole result (written with
/// `sprintf` using it as the format). The first side bit adds L, C (centre left, centre and centre right alike) or R
/// (none: the 0xd79 box and 0), joined with "%s%s". Returns 1. The line goes into an 8-byte local just before the side's:
/// a translated line abbreviation of 8 letters or more runs into it (a defect of the original, the side overwrites it).
/// Original: `formation_get_position_abbreviation` (0x5b7810, formation.cpp, cdecl).
pub(crate) unsafe extern "C" fn formation_position_abbreviation(code: u32, out: u32, size: u32, line_only: u32) -> u32 {
    if out == 0 || (size as i32) < 10 {
        formation_error_box(0xd0c);
        return 0;
    }
    write_u8(out, 0);
    let code = code as u16;
    if code & 1 != 0 {
        formation_name_text(out, FORMATION_GOALKEEPER_ABBREVIATION);
        return 1;
    }
    // the line at +0 and the side at +8, as the original's two adjacent locals
    let mut parts = [0u8; 0x18];
    let (line, side) = (parts.as_mut_ptr() as u32, parts.as_mut_ptr() as u32 + 8);
    match FORMATION_LINE_ABBREVIATIONS.iter().find(|(bit, _)| code & bit != 0) {
        Some(&(_, name)) => formation_name_text(line, name),
        None => {
            formation_error_box(0xd47);
            return 0;
        }
    }
    let sprintf: unsafe extern "C" fn(u32, u32, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF as usize);
    if line_only != 0 && c_string_len(line) > 1 { // sx10_8: a two-letter line stands alone
        sprintf(out, line);
        return 1;
    }
    match FORMATION_SIDE_ABBREVIATIONS.iter().find(|(bit, _)| code & bit != 0) {
        Some(&(_, name)) => formation_name_text(side, name),
        None => {
            formation_error_box(0xd79);
            return 0;
        }
    }
    sprintf(out, FORMATION_TWO_STRINGS, line, side);
    1
}

/// Writes the name of a single line or side flag, or "Free Role" for 0x1000.
///
/// `formation_get_position_flag_name(flag, out, size)`: no buffer or a size below 100: the formation.cpp 0xd96 box and
/// 0. A flag equal to one line bit gives its long name (Goalkeeper ... Forward), one side bit its side (Left ... Right),
/// 0x1000 "Free Role"; anything else the empty string. Returns 1.
/// Original: `formation_get_position_flag_name` (0x5b7ab0, formation.cpp, cdecl).
pub(crate) unsafe extern "C" fn formation_position_flag_name(flag: u32, out: u32, size: u32) -> u32 {
    if out == 0 || (size as i32) < 100 {
        formation_error_box(0xd96);
        return 0;
    }
    write_u8(out, 0);
    let flag = flag as u16;
    let name = if flag == 1 {
        Some(FORMATION_GOALKEEPER_NAME)
    } else if flag == FORMATION_FREE_ROLE {
        Some(FORMATION_FREE_ROLE_NAME)
    } else {
        FORMATION_LINE_NAMES.iter().chain(FORMATION_SIDE_NAMES.iter()).find(|(bit, _)| *bit == flag).map(|&(_, name)| name)
    };
    match name {
        Some(name) => formation_name_text(out, name), // sx10_8: the flag's name
        None => copy_c_string(out, EMPTY_STRING),
    }
    1
}

/// Reads the password and creator of a .pct formation file.
///
/// `formation_read_file_password(path, password, creator, obfuscated)`: a missing argument: the formation.cpp 0x101b
/// box and 0. Both outputs are emptied; a file that does not open: 0. The identifier (byte-swapped when the file's
/// marker is the other order; minus 123456789 when `obfuscated`) must be at least 0x98ec59; then the 50-byte password,
/// inverted back (0xff stays), and the 200-byte creator. Any short read closes the file and gives 0; otherwise 1.
/// Original: `formation_read_file_password` (0x5b8600, formation.cpp, cdecl).
pub(crate) unsafe extern "C" fn formation_read_file_password(path: u32, password: *mut u8, creator: *mut u8, obfuscated: u32) -> u32 {
    if path == 0 || password.is_null() || creator.is_null() {
        formation_error_box(0x101b);
        return 0;
    }
    let (password, creator) = (password as u32, creator as u32);
    write_u8(password, 0);
    write_u8(creator, 0);
    let file = exe::crt_fopen(path, FORMATION_READ_MODE);
    if file == 0 {
        return 0;
    }
    let swapped = exe::utils_read_file_format_marker(file) == FORMATION_FILE_SWAPPED_MARKER;
    let read = |at: u32, size: u32| exe::crt_fread(at, size, 1, file) == 1;
    let mut id = 0u32;
    let ok = read(&mut id as *mut u32 as u32, 4) && {
        if swapped {
            id = id.swap_bytes();
        }
        if obfuscated != 0 {
            id = id.wrapping_sub(FORMATION_FILE_OBFUSCATION);
        }
        id as i32 >= FORMATION_FILE_OLDEST_ID // sx10_8: old files have no password
    } && read(password, 0x32) && {
        formation_flip_password(password);
        read(creator, 200)
    };
    exe::crt_fclose(file);
    ok as u32
}

/// Checks a plain formation file's password against the current human manager's.
///
/// `formation_check_file_password(path)`: reads the file's password (`formation_read_file_password`, not obfuscated):
/// 2 when it cannot be read, 1 when it is empty; otherwise 9 when it equals the current human manager's
/// (`HUMAN_MANAGER::get_password`), else 5. Called through the tactics screens' function pointers.
/// Original: `formation_check_file_password` (0x5b87e0, formation.cpp, cdecl).
pub(crate) unsafe extern "C" fn formation_check_file_password(path: u32) -> u32 {
    formation_file_password_verdict(path, 0)
}

/// Checks an obfuscated formation file's password against the current human manager's: the same answers as
/// `formation_check_file_password`, reading the file as obfuscated.
/// Original: `formation_check_file_password_obfuscated` (0x5b88a0, formation.cpp, cdecl).
pub(crate) unsafe extern "C" fn formation_check_file_password_obfuscated(path: u32) -> u32 {
    formation_file_password_verdict(path, 1)
}

/// Comparer for `formation_check_duplicate_coordinate`: the answer and the flag.
pub(crate) unsafe extern "thiscall" fn compare_formation_check_duplicate_coordinate(this: u32, slot: u32, stage: u32, zone: u32, out: *mut u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, *mut u32) -> u32>(IDX_FORMATION_CHECK_DUPLICATE_COORDINATE as u32);
    let (band, height) = (zone as u16 as i16, (zone >> 16) as u16 as i16);
    if !(0..=10).contains(&(slot as u8 as i8)) || !(0..=1).contains(&(stage as u8 as i8)) || !(0..=8).contains(&band) || !(0..=0xb).contains(&height) {
        return o(this, slot, stage, zone, out);
    }
    let (mut so, mut sr) = (0xdead_u32, 0xbeef_u32);
    let r = o(this, slot, stage, zone, &mut so);
    let n = formation_check_duplicate_coordinate(this, slot, stage, zone, &mut sr);
    SCOREBOARD.record(r == n && so == sr, || format!("Formation::check_duplicate_coordinate({}, {}, {:#x}) {}/{} out {}/{}", slot as u8, stage as u8, zone, r, n, so, sr));
    *out = so;
    r
}

/// Comparer for `formation_save_to_disk`: it writes a file, so only the original runs; the plan is checked afterwards
/// (after a save: changed = 1, has password = the password is not empty, saved = 1).
pub(crate) unsafe extern "thiscall" fn compare_formation_save_to_disk(this: u32, path: u32, quiet: u32, obfuscated: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32) -> u32>(IDX_FORMATION_SAVE_TO_DISK as u32)(this, path, quiet, obfuscated);
    if r == 1 {
        let plan = read_u32(this + formation_fields::CHANGED_FLAG) == 1
            && read_u32(this + formation_fields::HAS_PASSWORD) == (read_u8(this + formation_fields::PASSWORD) != 0) as u32
            && read_u32(this + formation_fields::SAVED) == 1;
        SCOREBOARD.record(plan, || format!("Formation::save_to_disk({:#x}): the formation's flags after the save", this));
    }
    r
}

/// Comparer for `formation_position_name` (a bad buffer or an unnamed position with `strict` shows the box: original
/// only).
pub(crate) unsafe extern "C" fn compare_formation_position_name(code: u32, out: u32, size: u32, strict: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, u32) -> u32>(IDX_FORMATION_POSITION_NAME as u32);
    let has = |list: &[(u16, u32)]| list.iter().any(|(bit, _)| code as u16 & bit != 0);
    if out == 0 || (size as i32) < 100 || (strict != 0 && code & 1 == 0 && (!has(&FORMATION_LINE_NAMES) || !has(&FORMATION_SIDE_NAMES))) {
        return o(code, out, size, strict);
    }
    formation_name_side_by_side(&format!("formation_get_position_name({:#x})", code as u16), out, size, || o(code, out, size, strict), || formation_position_name(code, out, size, strict))
}

/// Comparer for `formation_position_abbreviation` (a bad buffer or a code without line or side shows the box: original
/// only).
pub(crate) unsafe extern "C" fn compare_formation_position_abbreviation(code: u32, out: u32, size: u32, line_only: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32, u32) -> u32>(IDX_FORMATION_POSITION_ABBREVIATION as u32);
    let has = |list: &[(u16, u32)]| list.iter().any(|(bit, _)| code as u16 & bit != 0);
    if out == 0 || (size as i32) < 10 || (code & 1 == 0 && (!has(&FORMATION_LINE_ABBREVIATIONS) || !has(&FORMATION_SIDE_ABBREVIATIONS))) {
        return o(code, out, size, line_only);
    }
    formation_name_side_by_side(&format!("formation_get_position_abbreviation({:#x}, {})", code as u16, line_only), out, size, || o(code, out, size, line_only), || formation_position_abbreviation(code, out, size, line_only))
}

/// Comparer for `formation_position_flag_name` (a bad buffer shows the box: original only).
pub(crate) unsafe extern "C" fn compare_formation_position_flag_name(flag: u32, out: u32, size: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32, u32) -> u32>(IDX_FORMATION_POSITION_FLAG_NAME as u32);
    if out == 0 || (size as i32) < 100 {
        return o(flag, out, size);
    }
    formation_name_side_by_side(&format!("formation_get_position_flag_name({:#x})", flag as u16), out, size, || o(flag, out, size), || formation_position_flag_name(flag, out, size))
}

/// Comparer for `formation_read_file_password`: it only reads the file, so both run side by side over the two outputs
/// (a missing argument shows the box: original only).
pub(crate) unsafe extern "C" fn compare_formation_read_file_password(path: u32, password: *mut u8, creator: *mut u8, obfuscated: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, *mut u8, *mut u8, u32) -> u32>(IDX_FORMATION_READ_FILE_PASSWORD as u32);
    if path == 0 || password.is_null() || creator.is_null() {
        return o(path, password, creator, obfuscated);
    }
    let reg = [(password as u32, 0x32), (creator as u32, 200)];
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(&reg, || o(path, password, creator, obfuscated), || formation_read_file_password(path, password, creator, obfuscated));
    SCOREBOARD.record(same && r == n, || format!("formation_read_file_password({}) {}/{} {:?}", obfuscated, r, n, first_differences(&mo, &mr)));
    r
}

/// Comparer for `formation_check_file_password`: it only reads the file, so both run and the answers are compared.
pub(crate) unsafe extern "C" fn compare_formation_check_file_password(path: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_FORMATION_CHECK_FILE_PASSWORD as u32)(path);
    let n = formation_check_file_password(path);
    SCOREBOARD.record(r == n, || format!("formation_check_file_password {}/{}", r, n));
    r
}

/// Comparer for `formation_check_file_password_obfuscated`: both run and the answers are compared.
pub(crate) unsafe extern "C" fn compare_formation_check_file_password_obfuscated(path: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_FORMATION_CHECK_FILE_PASSWORD_OBFUSCATED as u32)(path);
    let n = formation_check_file_password_obfuscated(path);
    SCOREBOARD.record(r == n, || format!("formation_check_file_password_obfuscated {}/{}", r, n));
    r
}

/// A slot argument (its low byte, signed) is 0..10.
pub(crate) fn formation_slot_ok(slot: u32) -> bool {
    (0..=10).contains(&(slot as u8 as i8))
}

/// A phase argument (its low byte, signed) is 0 (without the ball) or 1 (with it).
pub(crate) fn formation_stage_ok(stage: u32) -> bool {
    (0..=1).contains(&(stage as u8 as i8))
}

/// A ball zone argument: band 0..2 in the low word, height 0..3 in the high word (both signed).
pub(crate) fn formation_zone_ok(zone: u32) -> bool {
    (0..=2).contains(&(zone as u16 as i16)) && (0..=3).contains(&((zone >> 16) as u16 as i16))
}

/// The general position code of a slot (`formation_fields::SLOT_CELLS`).
pub(crate) unsafe fn formation_general(this: u32, slot: u32) -> u16 {
    read_u16(this + formation_fields::SLOT_CELLS + 2 * slot)
}

/// Gives a slot the general position `position` the way the original does it inline: the mask redone
/// (`Formation::update_shape_code`), the slot's display order 1 and 0 on every other slot with the same position.
pub(crate) unsafe fn formation_take_position(this: u32, slot: u32, position: u16) {
    write_u16(this + formation_fields::SLOT_CELLS + 2 * slot, position);
    exe::formation_update_shape_code(this);
    write_u8(this + formation_fields::DISPLAY_ORDER + slot, 1);
    for k in 0..11u32 {
        if k != slot && formation_general(this, k) == position {
            write_u8(this + formation_fields::DISPLAY_ORDER + k, 0);
        }
    }
}

/// The sort key of a general position code: its line (goalkeeper 0, sweeper 10, defender 20, defensive midfielder 30,
/// midfielder 40, attacking midfielder 50, forward 60) plus its side (left 0, right 1, centre left 2, centre and the
/// goalkeeper 3, centre right 4). A code without a line (formation.cpp 0xe50) or without a side (0xe79) shows the box
/// and gives 0.
pub(crate) unsafe fn formation_position_order(code: u16) -> i16 {
    let line = match FORMATION_LINE_BITS.iter().position(|&bit| code & bit != 0) {
        Some(k) => 10 * k as i16,
        None => {
            formation_error_box(0xe50);
            return 0;
        }
    };
    if code & 0x80 != 0 {
        line
    } else if code & 0x100 != 0 {
        line + 2
    } else if code & 0x200 != 0 || code & 1 != 0 {
        line + 3
    } else if code & 0x400 != 0 {
        line + 4
    } else if code & 0x800 != 0 {
        line + 1
    } else {
        formation_error_box(0xe79);
        0
    }
}

/// A pitch point argument: x 0..0x1a in the low word, y 0..0x23 in the high word (both signed).
pub(crate) fn formation_point_ok(point: u32) -> bool {
    (0..=FORMATION_MAX_X).contains(&(point as u16 as i16)) && (0..=FORMATION_MAX_Y).contains(&((point >> 16) as u16 as i16))
}

/// The record regions a formation routine may change: the whole record.
pub(crate) fn formation_whole(this: u32) -> [(u32, u32); 1] {
    [(this, formation_fields::SIZE)]
}

/// Side by side over `regions` for a formation routine of the tactics screens, recorded under `name`.
pub(crate) unsafe fn formation_side_by_side<R: PartialEq + Copy + core::fmt::Debug>(name: &str, regions: &[(u32, u32)], original: impl FnOnce() -> R, rust: impl FnOnce() -> R) -> R {
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(regions, original, rust);
    SCOREBOARD.record(same && r == n, || format!("{} {:?}/{:?} {:?}", name, r, n, first_differences(&mo, &mr)));
    r
}

/// Inverts the bytes of a formation password in place (0xff stays), up to its terminator: the same call stores and
/// restores it.
pub(crate) unsafe fn formation_flip_password(password: u32) {
    let mut k = 0;
    while k < c_string_len(password) {
        let b = read_u8(password + k);
        write_u8(password + k, if b == 0xff { 0xff } else { !b });
        k += 1;
    }
}

/// `langlib_sprintf(out, format, EMPTY_STRING)`: the localised text of a name (the empty string fills the "<%s -
/// COMMENT>" some carry; the others ignore it).
pub(crate) unsafe fn formation_name_text(out: u32, format: u32) {
    let langlib: unsafe extern "C" fn(u32, u32, ...) -> u32 = core::mem::transmute(FN_LANGLIB_SPRINTF as usize);
    langlib(out, format, EMPTY_STRING); // ponytail: the extra argument is ignored by the names without a %s
}

/// A failed write of `Formation::save_to_disk`: the formation.cpp box at `line` (unless `quiet`), the file closed and
/// 0.
pub(crate) unsafe fn formation_save_failed(quiet: u32, line: u32, file: u32) -> u32 {
    fail_read(quiet, line, file)
}

/// Compares a formation file's password with the current human manager's: 2 when it cannot be read, 1 when it has
/// none, 9 when they match, 5 otherwise.
pub(crate) unsafe fn formation_file_password_verdict(path: u32, obfuscated: u32) -> u32 {
    let mut password = [0u8; 0x34];
    let mut creator = [0u8; 200];
    if exe::formation_read_file_password(path, password.as_mut_ptr(), creator.as_mut_ptr(), obfuscated) == 0 {
        return FORMATION_PASSWORD_UNREADABLE;
    }
    if password[0] == 0 {
        return FORMATION_PASSWORD_NONE;
    }
    let mine = exe::human_manager_get_password(read_usize(G_HUMAN_MANAGER), 0);
    if exe_strcmp(mine, password.as_ptr() as u32) == 0 { // sx10_8: the manager's own password
        FORMATION_PASSWORD_MATCHES
    } else {
        FORMATION_PASSWORD_DIFFERS
    }
}

/// Side by side over the text a name routine writes (`size` bytes, at most 0x100).
pub(crate) unsafe fn formation_name_side_by_side(name: &str, out: u32, size: u32, original: impl FnOnce() -> u32, rust: impl FnOnce() -> u32) -> u32 {
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(&[(out as usize as u32, (size as u32).min(0x100) as usize as u32)], original, rust);
    SCOREBOARD.record(same && r == n, || format!("{} {}/{} {:?}", name, r, n, first_differences(&mo, &mr)));
    r
}

/// "Formation vs {}<%s - club name>{}": the name of a formation built from a match.
pub(crate) const FORMATION_VS_CLUB_NAME: u32 = 0x9cc3b8;

/// Formation::is_slot_coordinate_customised (thiscall, ret 0xc).
pub(crate) const FN_FORMATION_IS_SLOT_COORDINATE_CUSTOMISED: u32 = 0x5b4b70;

/// The line bits of a general position code, goalkeeper to forward (the original's local word table, ended by 0xffff).
pub(crate) const FORMATION_LINE_BITS: [u16; 7] = [0x1, 0x2, 0x4, 0x8, 0x10, 0x20, 0x40];

/// The largest pitch coordinate across (x 0..0x1a) and along (y 0..0x23).
pub(crate) const FORMATION_MAX_X: i16 = 0x1a;

pub(crate) const FORMATION_MAX_Y: i16 = 0x23;

/// The identifier a formation file starts with (the current .pct version); obfuscated files add
/// `FORMATION_FILE_OBFUSCATION`.
pub(crate) const FORMATION_FILE_ID: u32 = 0x98ec5e;

/// The oldest identifier whose password and creator can be read.
pub(crate) const FORMATION_FILE_OLDEST_ID: i32 = 0x98ec59;

/// The format marker appended to a file written on this machine; a file whose marker is `FORMATION_FILE_SWAPPED_MARKER`
/// has the other byte order.
pub(crate) const FORMATION_FILE_NATIVE_MARKER: u32 = 0xf2ff_fff2;

/// The fopen modes "wb" and "rb".
pub(crate) const FORMATION_WRITE_MODE: u32 = 0x9a7f28;

pub(crate) const FORMATION_READ_MODE: u32 = 0x98f928;

/// Seeks to the end of an open file and writes a 4-byte format marker (utils.cpp, cdecl(file, marker)).
pub(crate) const FN_UTILS_WRITE_FILE_FORMAT_MARKER: u32 = 0x90c1a0;

/// "%s%s".
pub(crate) const FORMATION_TWO_STRINGS: u32 = 0x99ec04;

/// "<%s - position> <%s - side>".
pub(crate) const FORMATION_POSITION_AND_SIDE: u32 = 0x9ccab0;

/// The long names of the lines and sides (some carry a "<%s - COMMENT>" that takes the empty string).
pub(crate) const FORMATION_GOALKEEPER_NAME: u32 = 0x9b7600; // "Goalkeeper"

pub(crate) const FORMATION_LINE_NAMES: [(u16, u32); 6] = [(0x2, 0x9b75dc), (0x4, 0x9b75b0), (0x8, 0x9b756c), (0x10, 0x9b74f8), (0x20, 0x9b7528), (0x40, 0x9b7484)];

pub(crate) const FORMATION_SIDE_NAMES: [(u16, u32); 5] = [(0x80, 0x9b7444), (0x100, 0x9ccacc), (0x200, 0x9b7420), (0x400, 0x9ccaa0), (0x800, 0x9b7464)];

pub(crate) const FORMATION_FREE_ROLE_NAME: u32 = 0x9ccad8; // "Free Role"

pub(crate) const FORMATION_FREE_ROLE: u16 = 0x1000;

/// The abbreviations: "GK", the lines (SW, D, DM, M, AM, F) and the sides (L, C, C, C, R).
pub(crate) const FORMATION_GOALKEEPER_ABBREVIATION: u32 = 0x9b7610;

pub(crate) const FORMATION_LINE_ABBREVIATIONS: [(u16, u32); 6] = [(0x2, 0x9b75e4), (0x4, 0x9b75c0), (0x8, 0x9b7588), (0x10, 0x9b7508), (0x20, 0x9b7544), (0x40, 0x9b74b4)];

pub(crate) const FORMATION_SIDE_ABBREVIATIONS: [(u16, u32); 5] = [(0x80, 0x9b744c), (0x100, 0x9b7428), (0x200, 0x9b7428), (0x400, 0x9b7428), (0x800, 0x9b746c)];

/// The answers of `Formation::check_file_password`.
pub(crate) const FORMATION_PASSWORD_UNREADABLE: u32 = 2;

pub(crate) const FORMATION_PASSWORD_NONE: u32 = 1;

pub(crate) const FORMATION_PASSWORD_MATCHES: u32 = 9;

pub(crate) const FORMATION_PASSWORD_DIFFERS: u32 = 5;

pub(crate) const FORMATION_FILE_OBFUSCATION: u32 = 0x75bcd15;

pub(crate) const FORMATION_FILE_SWAPPED_MARKER: u32 = 0xf1ff_fff1;
