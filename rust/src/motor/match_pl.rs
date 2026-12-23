use super::*;

/// match_pl.cpp's path, for the error boxes.
pub(crate) const MATCH_PL_CPP: usize = 0xa16058;

//
// The game’s x87 runs in double precision (Windows default): each operation rounds to 53 bits,
// as f64 in SSE2. What matters to reproduce is where the original rounds to float (32 bits):
// `fstp`+`fld` compares the already rounded value; `fst` followed by a comparison compares the 53-bit one.
// The constants are read from the game’s own .rdata.

/// Drains the match player's stamina (+0x4d, float, never below 0): code -1 subtracts `x` times a factor by the current
/// band (12, 10, 8 or 6 / 11); other codes subtract (200 - 8.5 x float +0xd5) times a per-code factor.
pub(crate) unsafe extern "thiscall" fn tire_fatigue(this: usize, x: f32, code: i16) {
    let this = MatchPlayer(this);
    let field = (this.addr() + match_player::STAMINA) as *mut f32;
    let v = *field;
    let zero = read_f32(rdata::F32_0) as f64;
    if code == -1 {
        let k = if v > read_f32(rdata::F32_9500) {
            0x96d690
        } else if v > read_f32(rdata::F32_8750) {
            0x968a78
        } else if v > read_f32(rdata::F32_7750) {
            0x96d784
        } else {
            0x969084
        };
        let t = x as f64 * read_f32(k) as f64 * read_f32(rdata::F32_0_09090909362) as f64;
        *field = (v as f64 - t) as f32;
        if (*field as f64) < zero {
            *field = 0.0; // mov dword ptr [ecx + 0x4d], 0
        }
    } else {
        let factor = match code {
            19 | 33 => 0x96d770,
            21 | 36 | 46 => 0x96d778,
            _ => 0x96d768,
        };
        let t = (read_f64(rdata::F64_200) - this.stamina_attribute() as f64 * read_f64(rdata::F64_8_5)) * read_f64(factor);
        let r = v as f64 - t;
        *field = r as f32;
        if r < zero {
            *field = 0.0;
        }
    }
}

/// Game CRT _ftol (0x945640): truncates f64 to i32 (low half of i64); out of range or NaN gives 0 like x87 fistp.
pub(crate) fn ftol_x87(x: f64) -> i32 {
    if x.is_finite() && x.abs() < 9.223372036854775808e18 {
        x as i64 as i32
    } else {
        0
    }
}

/// Is the player facing cell (a, b)? Compares his direction (+0x19a) with the table angle to the target, with a
/// tolerance of +0x10c x 2.25 + 45 degrees. Returns 1 or 0 (0 for his own cell).
pub(crate) unsafe extern "thiscall" fn facing(this: usize, a: i8, b: i8) -> u8 {
    let this = MatchPlayer(this);
    let (dl, dc) = (a.wrapping_sub(this.cell_x()), b.wrapping_sub(this.cell_y()));
    if dl == 0 && dc == 0 {
        return 0;
    }
    let dir = this.facing();
    let target = *((GLOBAL_TABLE as isize + 2 * (dl as isize * 24 + dc as isize)) as *const i16);
    if dir == target {
        return 1;
    }
    let tolerancia = ftol_x87(this.moment_agility() as f64 * read_f64(rdata::F64_2_25) + read_f64(rdata::F64_45)) as i16;
    let mut d = (dir as i32 - target as i32).abs();
    if d as i16 > 0xb4 {
        d = 0x168 - d;
    }
    ((d as i16) < tolerancia) as u8
}

/// Cell of the match-engine distance table at 0xa15e44 (9 per row) for row/column deltas, abs then signed low byte like
/// the original.
pub(crate) unsafe fn distance_table_cell(dl: i32, dc: i32) -> f32 {
    let row = dl.abs() as i8 as isize;
    let col = dc.abs() as i8 as isize;
    *((0xa15e44 + 4 * (row * 9 + col)) as *const f32)
}

/// Match player: the distance (from the distance table) from the player's cell (+0x102, +0x103) to cell (a, b).
pub(crate) unsafe extern "thiscall" fn distance_to_point(this: usize, a: i8, b: i8) -> f32 {
    let this = MatchPlayer(this);
    distance_table_cell(this.cell_y() as i32 - b as i32, this.cell_x() as i32 - a as i32)
}

/// Distance from the player to the goal he attacks (column 4; row 11 for side 0, row 0 for the other).
/// Original: `distance_to_goal` (0x6fa1e0, thiscall, `float` in st0).
pub(crate) unsafe extern "thiscall" fn distance_to_goal(this: usize) -> f32 {
    let this = MatchPlayer(this);
    let target = if side_of_player(this) == 0 { 0xb } else { 0 };
    distance_table_cell(this.cell_y() as i32 - target, this.cell_x() as i32 - 4)
}

/// Match engine: for player `j`, returns 0 if he is in his own half or his cell is marked, or if an active opposing
/// outfield player is at least as close to goal as his limit (his distance to goal + 0.5, + 1.0 outside the box); 2 if
/// a team-mate is strictly closer; otherwise 1.
pub(crate) unsafe extern "thiscall" fn closest_to_goal(this: usize, j: usize) -> u8 {
    let j = MatchPlayer(j);
    if exe::match_player_is_in_own_half(j) != 0 {
        return 0;
    }
    let s = side_of_player(j);
    let other = (s == 0) as isize;
    let home = (Engine(this).cell(j.cell_x(), j.cell_y()).addr() + grid_cell::OCCUPANT_COUNT) as isize + other;
    if *(home as *const u8) != 0 {
        return 0;
    }
    let mut limit = (exe::match_player_distance_to_opponent_goal(j) as f64 + read_f64(rdata::F64_0_5)) as f32;
    if exe::match_player_can_see_opponent_goal(j) == 0 {
        limit = (limit as f64 + read_f64(rdata::F64_1)) as f32;
    }
    let row: i8 = if s == 0 { 0xb } else { 0 };
    for k in 0..20 {
        let p = Engine(this).player(other as i8, k).addr();
        if read_i8(p + match_player::POSITION) >= 0 && exe::match_player_get_position(p) != 1 && !(exe::match_player_distance_to_cell(p, 4, row) > limit) {
            return 0; // C0|C3: less, equal or unordered
        }
    }
    for k in 0..20 {
        let p = Engine(this).player(s as i8, k).addr();
        if read_i8(p + match_player::POSITION) >= 0 && exe::match_player_get_position(p) != 1 && !(exe::match_player_distance_to_cell(p, 4, row) >= limit) {
            return 2; // C0: less than or unordered
        }
    }
    1
}

/// Returns the 64-bit tactical instruction mask of position `posicao` ([this + 0x188b + 8 x position]).
pub(crate) unsafe extern "thiscall" fn position_marks(this: usize, position: i8) -> u64 {
    *((this as isize + (formation_fields::PLAYER_INSTRUCTIONS as isize) + 8 * position as isize) as *const u64)
}

/// Calls `exe::formation_get_player_instructions` on the player's side tactics block (engine `engine::TACTICS` + 6371 x side) for the player's position byte
/// +0x19; returns the 64-bit instruction flags.
pub(crate) unsafe fn player_position_instructions(j: MatchPlayer) -> u64 {
    let block = (j.engine().addr() as isize + (engine::TACTICS as isize) + (formation_fields::SIZE as isize) * side_of_player(j) as isize) as usize;
    exe::formation_get_player_instructions(block, j.position())
}

/// True when the player has an engine and its position word (FN_CM3_MATCH_ENGINE_GET_PLAYER_POSITION) is 1 [inference:
/// 1 = goalkeeper].
pub(crate) unsafe fn is_goalkeeper_role(j: MatchPlayer) -> bool {
    let engine = j.engine();
    !engine.is_null() && exe::cm3_match_engine_get_player_position(engine, j) == 1
}

/// 1 (0x20000); 0 if `table_a` = 1; 2 (0x40000000); 0
/// Original: `attacking_role` (0x716270, the player's marks (block 0x91e2 + 6371 × side), thiscall, `al`).
pub(crate) unsafe extern "thiscall" fn attacking_role(j: usize) -> u8 {
    if player_position_instructions(MatchPlayer(j)) & 0x20000 != 0 {
        return 1;
    }
    if is_goalkeeper_role(MatchPlayer(j)) {
        return 0;
    }
    if player_position_instructions(MatchPlayer(j)) & 0x4000_0000 != 0 { 2 } else { 0 }
}

/// 0 if `table_a` = 1; 3 (0x80000000); 4 (0x80000); 0
/// Original: `defending_role` (0x716310, thiscall, `al`).
pub(crate) unsafe extern "thiscall" fn defending_role(j: usize) -> u8 {
    if is_goalkeeper_role(MatchPlayer(j)) {
        return 0;
    }
    let m = player_position_instructions(MatchPlayer(j));
    if m & 0x8000_0000 != 0 {
        3
    } else if m & 0x80000 != 0 {
        4
    } else {
        0
    }
}

/// Works out where player `j` should stand (writes x and y): from the ball's cell, his side and whether his team is
/// attacking, it reads the target cell from the side's formation table; during set pieces (`engine::SET_PIECE_KIND` > 0) some roles keep
/// their current place; otherwise the side's tactical flags move him a step forward or back or make him follow the
/// ball's line.
pub(crate) unsafe extern "thiscall" fn position_place_players(this: usize, j: usize, out_x: *mut i8, out_y: *mut i8, _a4: u32) {
    let this = Engine(this);
    let j = MatchPlayer(j);
    let ball_x = this.ball_x();
    let ball_y = this.ball_y();
    let bx = if ball_x < 0 { 0 } else if ball_x >= 9 { 8 } else { ball_x };
    let by = if ball_y < 0 { 0 } else if ball_y >= 12 { 11 } else { ball_y };
    let lado1 = (side_of_player(j) == 1) as i8;
    let s = side_of_player(j);
    let posse = this.possession_side();
    // attacking: his team has possession (or the player stored in 0xf57a is on his side), or the
    // ball is at the edge of the opponent’s area with 0x8ea9 set
    let atacando: i8 = if posse as i32 == (s == 0) as i32 {
        0
    } else if s == posse {
        1
    } else {
        let stored = MatchPlayer(this.set_piece_taker());
        if !stored.is_null() && stored.side() == s {
            1
        } else {
            let band_y = if s == 0 { 10..=11 } else { 0..=1 };
            ((2..=6).contains(&ball_x) && band_y.contains(&ball_y) && this.ball_height() != ball_height::HELD_BY_GOALKEEPER) as i8
        }
    };
    let formation = |cel: usize| -> u8 {
        let table = *((this.addr() + engine::FORMATION_TABLE + 4 * lado1 as usize) as *const usize);
        let e = 9 * (atacando as isize + 2 * j.position() as isize) + bx as isize;
        *((table as isize + 12 * e + cel as isize) as *const u8)
    };
    let limit_y = |v: i8| if v < 0 { 0 } else if v >= 12 { 11 } else { v };
    let limit_x = |v: i8| if v < 0 { 0 } else if v >= 9 { 8 } else { v };
    if this.set_piece_kind() > 0 {
        let role = if atacando != 0 { call_player_byte_routine(0x716270, j) } else { call_player_byte_routine(0x716310, j) };
        if role != 0 {
            *out_x = j.cell_x();
            *out_y = j.cell_y();
        } else {
            let c = formation(by as usize);
            *out_x = (c & 0xf) as i8;
            *out_y = (c >> 4) as i8;
        }
        *out_y = limit_y(*out_y);
        *out_x = limit_x(*out_x);
        return;
    }
    let c = formation(by as usize);
    *out_x = (c & 0xf) as i8;
    *out_y = (c >> 4) as i8;
    if exe::match_player_get_position(j) == 1 {
        return;
    }
    let marks = (this.addr() as isize + (formation_fields::SIZE as isize) * lado1 as isize + (engine::TACTICS_FLAGS as isize)) as *const u32;
    let stopped = read_i8(this.addr() + (lado1 as usize + 6)) == 0;
    let step_towards = |for_front: bool| {
        let d: i8 = if for_front { 1 } else { -1 };
        *out_y = limit_y((*out_y).wrapping_add(d));
        *out_x = limit_x(*out_x);
    };
    let m = *marks;
    if m & 0x1000 != 0 && stopped {
        step_towards(lado1 != 0);
    } else if m & 0x10000 != 0 && atacando != 0 {
        step_towards(lado1 == 0);
    } else if m & 0x8000 != 0 && atacando == 0 {
        step_towards(lado1 != 0);
    }
    if *marks & tactics_flags::PRESSING == 0 {
        return;
    }
    if atacando != 0 && stopped {
        if lado1 != 0 {
            let v = (*out_y).wrapping_add(2);
            *out_y = if v > 0xb { 0xb } else { v };
        } else {
            let v = (*out_y).wrapping_add(-2);
            *out_y = if v < 0 { 0 } else { v };
        }
        return;
    }
    let row = ball_y as i32;
    let current = *out_y as i32;
    let v = if lado1 != 0 {
        let v = (row + 2).max(current) as i8;
        let v = if v >= 9 { v } else { 9 };
        let v = (v as i32).min(row + 4) as i8;
        if v > 0xb { 0xb } else { v }
    } else {
        let v = (row - 2).min(current) as i8;
        let v = if v <= 2 { v } else { 2 };
        let v = (v as i32).max(row - 4) as i8;
        if v < 0 { 0 } else { v }
    };
    *out_y = v;
}

/// side 1, largest y (`match_player::CELL_Y`) among the active ones starting from 6, plus 1, at `engine::OFFSIDE_LINE`;
/// side 0, smallest y starting from 5, minus 1, at `.set_offside_line_side1()` (the fields read by `side_difference`
/// and `player_difference`). Active: position (`match_player::POSITION`) >= 0 and `exe::match_player_get_position` !=
/// 1. The original has both 20-player loops unrolled (1.7 KB)
/// Original: `defensive_lines` (0x6c3aa0, offside, thiscall).
pub(crate) unsafe extern "thiscall" fn defensive_lines(this: usize) {
    let this = Engine(this);
    let ativos = |side: usize| {
        (0..20).map(move |k| (this.player(side as i8, k).addr()) as usize).filter(move |&p| read_i8(p + match_player::POSITION) >= 0 && exe::match_player_get_position(p) != 1)
    };
    let greater = ativos(1).fold(6i8, |m, p| m.max(read_i8(p + match_player::CELL_Y)));
    write_i8(this.addr() + engine::OFFSIDE_LINE, greater.wrapping_add(1));
    let smaller = ativos(0).fold(5i8, |m, p| m.min(read_i8(p + match_player::CELL_Y)));
    this.set_offside_line_side1(smaller.wrapping_sub(1));
}

/// ranges by the attributes and, by the tactical role (bits 1, 2, 4, 8, 0x10, 0x20, 0x40 of `table_a`; "strong" = bits
/// 0x880 of the whole word), draws from 1/75 to 1/1000, floating-point ratios between attributes and the side's state
/// (`.score()`/`.score_side1()`). Transcribed block by block, with the original's addresses in the comments; the shared
/// endings became local functions
/// Original: `update_player` (0x6f4aa0, 2.8 KB, 908 instructions. Counter 0x2b (decreases down to 0); float 0x1a2 (× 0.85, floor 2 × (25 − the person's attribute 0x5d), ceiling 100); word 0x35 (disposition, ~4,000 to ~8,750), thiscall).
pub(crate) unsafe extern "thiscall" fn update_player(this: usize) {
    let this = MatchPlayer(this);
    let w35 = (this.addr() + match_player::MATCH_RATING) as *mut i16;
    // 0x6f4aa8: contador 0x2b
    let c = this.busy();
    if c > 0 {
        this.set_busy(c - 1);
    } else if c < 0 {
        this.set_busy(0);
    }
    // 0x6f4abc: float 0x1a2
    let f1a2 = (this.addr() + match_player::CONFIDENCE) as *mut f32;
    let mut st = *f1a2 as f64 * read_f32(rdata::F32_0_8500000238) as f64;
    *f1a2 = st as f32;
    let person = this.staff();
    let floor = ((0x19 - person.temperament() as i32) * 2) as f32;
    if !(st > floor as f64) {
        st = floor as f64;
    }
    *f1a2 = st as f32;
    if st > read_f64(rdata::F64_100) {
        *f1a2 = f32::from_bits(0x42c80000);
    }
    // 0x6f4b18
    if (this.assists() as i32 + (this.goals() as u8) as i32) < 2 && this.key_tackles() < 7 && this.key_passes() < 4 && this.dribbles() < 6 {
        let edi = *w35 as i32;
        if edi > random(0x5dc) + 0x203a {
            *w35 = ftol_x87((edi - 0x203a) as f64 * read_f64(rdata::F64_0_96) + read_f64(rdata::F64_8250)) as i16;
        }
    }
    // 0x6f4b78
    let a1 = this.passes() as i32;
    if a1 > 0x32 {
        let mut cx = (*w35 as i32).max((a1 + 20 * this.key_passes() as i32 + 0x113) * 20) as i16;
        *w35 = cx;
        let a2 = this.passes_completed() as i32;
        if a2 != 0 {
            let ratio = a1 as f64 / a2 as f64;
            if ratio > read_f64(rdata::F64_0_75) && ratio * read_f32(rdata::F32_1000) as f64 + read_f32(rdata::F32_5850) as f64 > cx as f64 {
                cx = cx.wrapping_add(5);
                *w35 = cx;
            }
        }
    }
    // 0x6f4bfd / 0x6f4c2b
    let d10 = this.assists() as i32;
    if d10 != 0 {
        *w35 = (425 * d10 + 0x1770).max(*w35 as i32) as i16;
    }
    let dc = (this.goals() as u8) as i32;
    if dc != 0 && dc + d10 > 1 {
        *w35 = (375 * (dc + d10) + 0x1964).max(*w35 as i32) as i16;
    }
    // finais compartilhados
    let ate = move |lim: i16, step_towards: i16| {
        let ax = *w35;
        if ax < lim {
            *w35 = ax + step_towards;
        }
    };
    let above = move |lim: i16, step_towards: i16| {
        let ax = *w35;
        if ax > lim {
            *w35 = ax - step_towards;
        }
    };
    let mais5_ou_1 = move || {
        let ax = *w35;
        if ax >= 0x1676 {
            if ax < 0x1a5e {
                *w35 = ax + 1;
            }
        } else {
            *w35 = ax + 5;
        }
    };
    let sum_5c = move |c: i32| {
        if (*w35 as i32) < c * 500 + 0x1a5e {
            *w35 = (*w35).wrapping_add((5 * c) as i16);
        }
    };
    let quiet = || this.key_tackles() == 0 && this.key_challenges_won() == 0 && this.key_passes() == 0 && this.assists() == 0;
    let engine = this.engine();
    let role = if !engine.is_null() { exe::cm3_match_engine_get_player_position(engine, this) as u8 } else { 0 };
    let state_side = || {
        if side_of_player(this) != 0 { engine.score() } else { engine.score_side1() }
    };
    let byte_side = |engine: usize| read_u8(engine + 54 * (side_of_player(this) == 0) as usize + engine::SHOTS_ON_TARGET) as i32;
    if role & 1 != 0 {
        // 0x6f4c7e
        let f = this.goals_conceded() as i32;
        if random(f * f) == 0 && *w35 < 0x1cb6 {
            *w35 += 1;
        }
        let a1f = this.minute_on();
        if a1f != -1 && a1f > 0x1e {
            if this.goals_conceded() == 0 {
                ate(0x1b58, 1);
            }
            return;
        }
        // 0x6f4cc7
        let b = byte_side(engine.addr());
        *w35 = ((b + 0xe) * 500).min(*w35 as i32) as i16;
        let cf = this.goals_conceded();
        if cf == 0 {
            *w35 = ((b + 0x14) * 300).max(*w35 as i32) as i16;
            let lim = (if (b as u8) < 2 { b } else { 2 } + 0x1c) * 0xfa;
            if (*w35 as i32) < lim {
                *w35 += 1;
            }
            return;
        }
        // 0x6f4d5f
        if *w35 <= 0x109a {
            return;
        }
        if cf > 1 && random(cf as i32) != 0 {
            if this.goals_conceded() > 2 && *w35 > 0x1e46 {
                *w35 = 0x1e46;
                return;
            }
            let ax = *w35;
            *w35 = if ax > 0x222e {
                ax - 0x19
            } else if ax > 0x1c52 {
                ax - this.goals_conceded() as i16
            } else {
                ax - 1
            };
            return;
        }
        // 0x6f4dcc
        if (*w35 as i32) <= (byte_side(engine.addr()) + 0x19) * 0xfa {
            return;
        }
        let q = engine.clock() as i32 / 11;
        if random(0x5a - q) == 0 {
            *w35 -= 1;
        }
        return;
    }
    if role & 2 != 0 {
        // 0x6f4e53
        if random(0x4b) == 0 {
            *w35 -= 1;
        }
        if quiet() {
            above(0x1d4c, 10);
        }
        if state_side() != 0 {
            return;
        }
        ate(0x1676, 1);
        return;
    }
    if role & 4 != 0 {
        // 0x6f4ee4
        if random(0x4b) == 0 {
            *w35 -= 1;
        }
        let (a4, a7) = (this.tackles() as i32, this.challenges() as i32);
        if a4 + a7 > 9 {
            let mut aa = ((this.tackles_won() as i32 + this.challenges_won() as i32) as f64 / (a4 + a7) as f64) as f32;
            let s96 = this.key_challenges_won() as i32 + this.key_tackles() as i32;
            if s96 != 0 {
                aa = (s96 as f64 * read_f64(rdata::F64_0_025) + aa as f64) as f32;
            }
            let adjust = |aa: f32, num: i32, den: i32, factor_strong: usize| -> f32 {
                let st = num as f64 / den as f64;
                let stored = st as f32;
                if st < read_f64(rdata::F64_0_65) || st.is_nan() {
                    let k = if engine_player_role(engine.addr(), this) & 0x880 != 0 { factor_strong } else { 0x9689e0 };
                    (aa as f64 - (stored as f64 - read_f64(rdata::F64_0_65)) * read_f64(k)) as f32
                } else {
                    aa
                }
            };
            if a4 > 4 {
                aa = adjust(aa, this.tackles_won() as i32, a4, 0x968918);
            }
            if a7 > 4 {
                aa = adjust(aa, this.challenges_won() as i32, a7, 0x967880);
            }
            // 0x6f502a
            let v = state_side() as i16;
            let mut cx = 0x1di16.wrapping_sub(v).wrapping_mul(0xfa);
            if (this.goals() as u8) != 0 {
                cx = cx.wrapping_add(((this.goals() as u8) as i16).wrapping_mul(0x1f4));
            }
            if this.assists() != 0 {
                cx = cx.wrapping_add((this.assists() as i16).wrapping_mul(0xfa));
            }
            let a = aa as f64;
            if a < read_f64(rdata::F64_0_625) || a.is_nan() {
                if *w35 > cx {
                    *w35 = cx;
                }
            } else if a > read_f64(rdata::F64_0_825) && *w35 < cx {
                *w35 = cx;
            }
        }
        // 0x6f50b7
        let parado6 = this.key_tackles() == 0;
        if quiet() {
            above(0x1d4c, 10);
        }
        let v = state_side();
        let sem_nada = parado6 && this.key_challenges_won() == 0 && this.key_passes() == 0 && this.assists() == 0 && (this.goals() as u8) == 0;
        if v == 0 {
            if sem_nada {
                let a2 = this.passes_completed() as i32;
                if a2 <= 0x14 {
                    ate(0x1676, 1);
                    return;
                }
                let r = this.passes() as i32 as f64 / a2 as f64;
                if !(r > read_f64(rdata::F64_0_75)) {
                    ate(0x1676, 1);
                    return;
                }
            }
            mais5_ou_1();
            return;
        }
        // 0x6f5195
        if v == 1 {
            if sem_nada {
                above(0x1c52, 1);
            } else {
                ate(0x186a, 1);
            }
            return;
        }
        // 0x6f51f9
        let lim = (0x1fi16.wrapping_sub(v as i16).wrapping_mul(0xfa)).max(0x1a5e);
        if *w35 <= lim {
            return;
        }
        let strong = engine_player_role(engine.addr(), this) & 0x880 != 0;
        if strong && !sem_nada {
            *w35 -= 1;
        } else if strong || !sem_nada {
            *w35 = (*w35).wrapping_sub(v as i16);
        } else {
            *w35 = (*w35).wrapping_sub((v as i16).wrapping_mul(5));
        }
        return;
    }
    if role & 8 != 0 {
        // 0x6f5332
        if random(0x1f4) == 0 {
            *w35 -= 1;
        }
        let three = this.key_tackles() == 0 && this.key_challenges_won() == 0 && this.key_passes() == 0;
        if three {
            above(0x1d4c, 10);
        }
        if state_side() != 0 {
            return;
        }
        if three && this.assists() == 0 {
            ate(0x186a, 1);
        } else {
            mais5_ou_1();
        }
        return;
    }
    if role & 0x10 != 0 {
        // 0x6f540f
        if random(0x3e8) == 0 {
            *w35 -= 1;
        }
        if (this.goals() as u8) != 0 || this.assists() != 0 {
            return;
        }
        if this.key_passes() != 0 || this.shots_on_target() != 0 {
            above(0x1c52, 5);
        } else {
            above(0x1c52, 10);
        }
        return;
    }
    if role & 0x20 != 0 {
        // 0x6f5469
        if random(0x1f4) == 0 {
            *w35 -= 1;
        }
        let c = this.goals() as u8;
        if c != 0 {
            sum_5c(c as i32);
        } else if this.assists() != 0 {
            // 0x6f54ba: al = 0
        } else if this.key_passes() != 0 || this.shots_on_target() != 0 {
            above(0x1c52, 5);
        } else {
            above(0x1c52, 10);
        }
        return;
    }
    if role & 0x40 != 0 {
        // 0x6f5515
        if random(0x96) == 0 {
            *w35 -= 1;
        }
        let c = this.goals() as u8;
        if c != 0 {
            sum_5c(c as i32);
        } else if this.assists() != 0 || this.shots_on_target() != 0 {
            // 0x6f557d: al = 0
        } else if this.key_passes() != 0 || this.key_challenges_won() != 0 {
            above(0x1e46, 5);
        } else {
            above(0x1c52, 10);
        }
    }
}

reader!(ler_8ea7, 0x8ea7); // { 0x700320 } bola x
reader!(ler_8ea8, 0x8ea8); // { 0x700330 } bola y
reader!(ler_8ea9, 0x8ea9); // { 0x700340 }
reader!(ler_8eaa, 0x8eaa); // { 0x700380 }
reader!(ler_8eb2, 0x8eb2); // { 0x700400 }
recorder!(gravar_8ea9, 0x8ea9); // { 0x700350 }
recorder!(gravar_8ea7, 0x8ea7); // { 0x700360 }
recorder!(gravar_8ea8, 0x8ea8); // { 0x700370 }
recorder!(gravar_8eaa, 0x8eaa); // { 0x700390 }

/// Stores the engine word `engine::BALL_DIRECTION` [inference: the ball's direction angle].
pub(crate) unsafe extern "thiscall" fn write_8ed8(this: usize, v: u16) {
    let this = Engine(this);
    this.set_ball_direction(v);
}

/// Match engine: returns the 32-bit field `engine::COMMENTATOR`.
pub(crate) unsafe extern "thiscall" fn read_8f7a(this: usize) -> u32 {
    let this = Engine(this);
    this.commentator() as u32 
}

/// Records side `v` as having possession (engine `engine::LAST_POSSESSION_SIDE`); unless -1, adds 1 to that side's counter (`engine::POSSESSION_COUNTER` + side)
/// and takes 10 from the other side's counter if positive.
pub(crate) unsafe extern "thiscall" fn record_possession(this: usize, v: i8) {
    let this = Engine(this);
    this.set_last_possession_side(v);
    if v == -1 {
        return;
    }
    let my = (this.addr() as isize + (engine::POSSESSION_COUNTER as isize) + v as isize) as *mut i8;
    *my = (*my).wrapping_add(1);
    let other = (this.addr() + engine::POSSESSION_COUNTER + (v == 0) as usize) as *mut i8;
    if *other > 0 {
        *other = (*other).wrapping_sub(10);
    }
}

/// Is the pointer in the match player's list (+0x1ae, count at +0x101)? Returns 1 or 0.
pub(crate) unsafe extern "thiscall" fn in_list(this: usize, target: usize) -> u8 {
    let this = MatchPlayer(this);
    let n = this.marker_count();
    (0..n.max(0) as usize).any(|k| read_usize(this.addr() + match_player::MARKERS + 4 * k) == target) as u8
}

/// Stores the extreme players of each side among the active ones (position >= 0 and, in 0..=10, `table_a` different
/// from 1): side 0, smallest y at `0xf58e` and largest at `0xf596`; side 1, largest y at `0xf592` and smallest at
/// `0xf59a`. With no candidate the previous value stays.
///
/// Convention: `match_eng.cpp`.
/// Original: `store_extremes` (0x6cd660, thiscall).
pub(crate) unsafe extern "thiscall" fn store_extremes(this: usize) {
    let this = Engine(this);
    for (lado_b, campo_menor, campo_maior) in [(0usize, 0xf58eusize, 0xf596usize), (1, 0xf59a, 0xf592)] {
        let (mut menor, mut maior) = (12i8, -1i8);
        for k in 0..20 {
            let p = this.player(lado_b as i8, k);
            let pos = p.position();
            if pos < 0 || (pos <= 10 && position_table_entry(this.addr(), p.addr(), pos) == 1) {
                continue;
            }
            let y = p.cell_y();
            if y < menor {
                menor = y;
                write_usize(this.addr() + campo_menor, p.addr());
            }
            if y > maior {
                maior = y;
                write_usize(this.addr() + campo_maior, p.addr());
            }
        }
    }
}

/// the player's word `.facing()`
/// Original: `direction` (0x6f4a30, thiscall, `ax`).
pub(crate) unsafe extern "thiscall" fn direction(this: usize) -> u16 {
    let this = MatchPlayer(this);
    this.facing() as u16 
}

/// Clears the side's stored player pointer (engine `engine::GOALKEEPER` for side 0, `engine::GOALKEEPER_SIDE1` otherwise).
pub(crate) unsafe extern "thiscall" fn clear_stored(this: usize, side_b: u8) {
    write_u32(this + if side_b == 0 { 0xf59e } else { 0xf5a2 }, 0);
}

/// x (`.cell_x()`) outside 2..=6
/// Original: `x_off_centre` (0x70df20, thiscall, `al`).
pub(crate) unsafe extern "thiscall" fn x_off_centre(this: usize) -> u8 {
    let this = MatchPlayer(this);
    !(2..=6).contains(&this.cell_x()) as u8
}

/// player == `engine.ball_holder()`
/// Original: `is_the_stored` (0x7103c0, thiscall, `al`).
pub(crate) unsafe extern "thiscall" fn is_the_stored(this: usize) -> u8 {
    let this = MatchPlayer(this);
    let engine = this.engine();
    (this == engine.ball_holder()) as u8
}

/// 0xff with no move; otherwise the move's player is on side 0
/// Original: `side_of_move` (0x6bba50, thiscall, `al`).
pub(crate) unsafe extern "thiscall" fn side_of_move(this: usize) -> u8 {
    let this = Engine(this);
    let p = this.pending_play_offender();
    if this.pending_play_kind() == pending_play::NONE || p.is_null() {
        return 0xff;
    }
    (p.side() == 0) as u8
}

/// Returns the address of player `k` of side `lado_b` in the match engine's player block (`engine::PLAYERS`, 0x1be bytes per
/// player, 20 per side).
pub(crate) unsafe extern "thiscall" fn player_in_block(this: usize, side_b: i8, k: i8) -> usize {
    Engine(this).player(side_b, k as usize).addr()
}

/// Match engine: the role code of player `jogador`'s reserve position (+0x1a, 0..10) from his side's formation table
/// (`engine::POSITION_TABLE` + 4 x side); 0 if out of range.
pub(crate) unsafe extern "thiscall" fn table_a_1a(this: usize, player: usize) -> u16 {
    let player = MatchPlayer(player);
    let position = player.previous_position();
    if !(0..=10).contains(&position) {
        return 0;
    }
    let table = *((this as isize + (engine::POSITION_TABLE as isize) + player.side() as isize * 4) as *const usize) as *const u16;
    *table.add(position as usize)
}

/// `.period_end()` outside 0x1ef/0x3de and bit 0x80 of the match's byte `.tie_rules()`
/// Original: `marked_moment` (0x6d4250, thiscall, `eax`).
pub(crate) unsafe extern "thiscall" fn marked_moment(this: usize) -> u32 {
    let this = Engine(this);
    let m = this.period_end() as u16;
    let fixture = Fixture(this.r#match());
    (m != 0x1ef && m != 0x3de && (fixture.tie_rules() as i8) as u8 & 0x80 != 0) as u32
}

/// Returns the state byte of the match player's own side (engine `engine::SCORE` for side 0, `engine::SCORE_SIDE1` otherwise).
pub(crate) unsafe extern "thiscall" fn side_state(this: usize) -> u8 {
    let this = MatchPlayer(this);
    let engine = this.engine();
    read_i8(engine.addr() + (if side_of_player(this) != 0 { 0xf5f3 } else { 0xf5bd })) as u8
}

/// Match player: returns the state byte of the other side (engine `engine::SCORE` for side 0, `engine::SCORE_SIDE1` for side 1) [inference:
/// team mentality/state].
pub(crate) unsafe extern "thiscall" fn opponent_state(this: usize) -> u8 {
    let this = MatchPlayer(this);
    let engine = this.engine();
    read_i8(engine.addr() + (if side_of_player(this) != 0 { 0xf5bd } else { 0xf5f3 })) as u8
}

/// Writes the match player's word +0x19c, clamped to -200..200.
pub(crate) unsafe extern "thiscall" fn write_19c(this: usize, v: i16) {
    let this = MatchPlayer(this);
    this.set_ball_control(v.clamp(-200, 200));
}

/// Returns 1 if move code `c` is a set-piece code (12, 13, 21, 37, 46 or 59).
pub(crate) unsafe extern "stdcall" fn set_piece_code(c: i16) -> u8 {
    matches!(c, 12 | 13 | 21 | 37 | 46 | 59) as u8
}

/// y < 4; side 0: y > 7
/// Original: `near_goal` (0x70df70, side 1, thiscall, `al`).
pub(crate) unsafe extern "thiscall" fn near_goal(this: usize) -> u8 {
    let this = MatchPlayer(this);
    let (l, y) = (side_of_player(this), this.cell_y());
    ((l == 1 && y < 4) || (l == 0 && y > 7)) as u8
}

/// `.set_pending_play_kind()` (0x475a)..=`.set_pending_play_serious()` (0x4769)
/// Original: `clear_move` (0x6bba10, thiscall).
pub(crate) unsafe extern "thiscall" fn clear_move(this: usize) {
    let this = Engine(this);
    this.set_pending_play_code(0xffff);
    this.set_pending_play_offender(MatchPlayer((0) as usize));
    this.set_pending_play_victim((0) as usize);
    this.set_pending_play_serious(0);
    this.set_pending_play_kind(pending_play::NONE);
    for o in 0x475b..=0x475e {
        write_u8(this.addr() + o, 0xff);
    }
}

/// Adds `delta` to the disposition word (+0x35) of every active player of side `lado_b`.
pub(crate) unsafe extern "thiscall" fn add_disposition(this: usize, side_b: i8, delta: i16) {
    for k in 0..20 {
        let p = Engine(this).player(side_b, k);
        if p.position() >= 0 {
            let w = (p.addr() + match_player::MATCH_RATING) as *mut i16;
            *w = (*w).wrapping_add(delta);
        }
    }
}

/// word `match_player::STARTING_POSITION`
/// Original: `read_1bc` (0x717400, thiscall, `ax`).
pub(crate) unsafe extern "thiscall" fn read_1bc(this: usize) -> u16 {
    let this = MatchPlayer(this);
    this.starting_position()
}

/// Adds `v` to the match player's busy counter (+0x2b).
pub(crate) unsafe extern "thiscall" fn add_2b(this: usize, v: u8) {
    let this = MatchPlayer(this);
    let b = (this.addr() + match_player::BUSY) as *mut u8;
    *b = (*b).wrapping_add(v);
}

/// Match player: writes byte +0x2b.
pub(crate) unsafe extern "thiscall" fn write_2b(this: usize, v: u8) {
    let this = MatchPlayer(this);
    this.set_busy((v) as i8);
}

/// Calls a thiscall (engine, player) routine by game address using the player's engine (+0x19e); None without engine.
pub(crate) unsafe fn call_engine_routine<R>(j: usize, routine: usize) -> Option<R> {
    let j = MatchPlayer(j);
    let engine = j.engine();
    if engine.is_null() {
        return None;
    }
    let f: unsafe extern "thiscall" fn(usize, usize) -> R = core::mem::transmute(routine);
    Some(f(engine.addr(), j.addr()))
}

/// Match player: the role code of his reserve position (+0x1a) from his engine's formation table (`table_a_1a`), or 0
/// without an engine.
pub(crate) unsafe extern "thiscall" fn player_table_a_1a(this: usize) -> u16 {
    call_engine_routine(this, 0x6c3920).unwrap_or(0)
}

/// Returns table_b (`table_b`) of the player's match engine for this player, or 0 without an engine.
pub(crate) unsafe extern "thiscall" fn player_table_b(this: usize) -> u16 {
    call_engine_routine(this, 0x6c38f0).unwrap_or(0)
}

/// Returns the match engine's player_difference (`player_difference`) for this match player, or 0xff when there is no engine.
pub(crate) unsafe extern "thiscall" fn difference_of_player(this: usize) -> u8 {
    call_engine_routine(this, 0x6c4130).unwrap_or(0xff)
}

/// already in Rust, not hooked; now hooked (prologue with a relative `jne` rebuilt in the trampoline)
/// Original: `ball_in_attack` (0x714d00, match_pl.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn ball_in_attack(this: usize) -> u8 {
    let this = MatchPlayer(this);
    let y = this.engine().ball_y();
    (if side_of_player(this) == 1 { y >= 6 } else { y < 6 }) as u8
}

/// `exe::formation_get_player_instructions` of the position
/// Original: `player_marks_rot` (0x7163c0, thiscall, `edx:eax`).
pub(crate) unsafe extern "thiscall" fn player_marks_rot(this: usize) -> u64 {
    player_position_instructions(MatchPlayer(this))
}

/// byte 6 + side; otherwise bit 0x800000 of the marks
/// Original: `mark_800000` (0x7163f0, bit 0x1000 of the block, thiscall, `al`).
pub(crate) unsafe extern "thiscall" fn mark_800000(this: usize) -> u8 {
    let this = MatchPlayer(this);
    let l = side_of_player(this) as isize;
    let engine = this.engine().addr() as isize;
    let block = engine + 6371 * l;
    if *((block + engine::TACTICS_FLAGS as isize) as *const u32) & 0x1000 != 0 {
        return *((engine + 6 + l) as *const u8);
    }
    (player_position_instructions(this) as u32 & 0x800000 != 0) as u8
}

/// y < 3; side 1: y > 8
/// Original: `near_own_goal` (0x70def0, side 0, thiscall, `al`).
pub(crate) unsafe extern "thiscall" fn near_own_goal(this: usize) -> u8 {
    let this = MatchPlayer(this);
    let (l, y) = (side_of_player(this), this.cell_y());
    ((l == 0 && y < 3) || (l == 1 && y > 8)) as u8
}

/// 0x880 in `table_a` and `table_b`
/// Original: `role_880` (0x717c70, thiscall, `al`).
pub(crate) unsafe extern "thiscall" fn role_880(this: usize) -> u8 {
    let a: u16 = call_engine_routine(this, 0x6c38c0).unwrap_or(0);
    if a & 0x880 == 0 {
        return 0;
    }
    let b: u16 = call_engine_routine(this, 0x6c38f0).unwrap_or(0);
    (b & 0x880 != 0) as u8
}

/// zeroes the owner and the move state
/// Original: `release_ball` (0x6f0970, thiscall).
pub(crate) unsafe extern "thiscall" fn release_ball(this: usize) {
    let this = MatchPlayer(this);
    let engine = || this.engine();
    write_u32(engine().addr() + engine::MOMENTUM_B, 0);
    write_u8(engine().addr() + engine::POSSESSION_SIDE, 0xff);
    write_u32(engine().addr() + engine::BALL_HOLDER, 0);
    write_u8(engine().addr() + engine::SHOT_PENDING, 0);
    this.set_space_on_ball((0) as i16);
    this.set_ball_control((0) as i16);
}

/// Returns the match player (among the 20 starting at [this + 0x23]) whose player record (+0x69) is `ficha`, or 0.
pub(crate) unsafe extern "thiscall" fn player_by_record(this: usize, sheet: usize) -> usize {
    let this = MatchManager(this);
    (0..20).map(|k| this.player(k).addr()).find(|&p| read_usize(p + match_player::STAFF) == sheet).unwrap_or(0)
}

/// Returns the first byte of the 18-byte record for commentary code `c` (0x1f40..0x21e4, bit 15 ignored) in the table
/// at 0xb68788; 0 outside the range.
pub(crate) unsafe extern "stdcall" fn code_byte(c: u32) -> i32 {
    let i = ((c & 0x7fff) as i32 - 0x1f40) as i16;
    if !(0..0x2a5).contains(&i) {
        return 0;
    }
    read_i8(0xb68788 + 18 * i as usize) as i32
}

/// Match player: a value adjusted by role and by the person's attributes (+0x6d): for a goalkeeper, or when 2 x byte
/// +0x10a >= random(21), just `base`; otherwise the average of three parts, each `base` or a fixed value per side when
/// one of the person's attributes (+0x18, +0x19, +0x17) beats random(41) and the role allows it [inference: preferred
/// flank/column].
pub(crate) unsafe extern "thiscall" fn adjusted_rating(this: usize, base: i8) -> i32 {
    let this = MatchPlayer(this);
    let role = || call_engine_routine::<u16>(this.addr(), 0x6c38c0).unwrap_or(0);
    if role() & 1 != 0 {
        return base as u8 as i32;
    }
    if (this.moment_positioning() as i32) * 2 >= random(0x15) {
        return base as u8 as i32;
    }
    let person = this.player();
    let wins = |o: usize| {
        let r = random(read_i8(person.addr() + o) as i32);
        r > random(0x29)
    };
    let lado0 = side_of_player(this) == 0;
    let mut v: i8 = if role() & 0x80 == 0 && wins(player_sheet::LEFT_SIDE) { if lado0 { 1 } else { 7 } } else { base };
    v = v.wrapping_add(if role() & 0x700 == 0 && wins(player_sheet::CENTRAL) { 4 } else { base });
    v = v.wrapping_add(if role() & 0x800 == 0 && wins(player_sheet::RIGHT_SIDE) { if lado0 { 7 } else { 1 } } else { base });
    v as i32 / 3
}

/// Adjusts the match player's morale (byte +0x17) by `delta`, with random draws near the midpoint 10, a floor from
/// disposition (+0x35 >= 7500) and the range 1..20. Returns 1 if it changed.
pub(crate) unsafe extern "thiscall" fn adjust_17(this: usize, delta: i8) -> u8 {
    let this = MatchPlayer(this);
    let disp = this.match_rating();
    if delta == 0 {
        let engine = this.engine();
        if (engine.adjusted_player_id() as i32) == -1 && !(disp > 0x1d4c && this.match_form() < 10) {
            return 0;
        }
    }
    let v = this.match_form();
    let t = v as i32 + delta as i32;
    let mut a = if delta > 0 {
        if t <= 10 || random(0x15) >= t { v.wrapping_add(delta) } else { (random(delta as i32 + 1) as i8).wrapping_add(v) }
    } else if delta < 0 {
        if t >= 10 || random(0xb) <= t { v.wrapping_add(delta) } else { (random(delta as i32 - 1) as i8).wrapping_add(v) }
    } else {
        v
    };
    let disp = this.match_rating();
    if disp >= 0x1d4c {
        let x = a as f64;
        let y = disp as f64 * read_f64(rdata::F64_0_004) - read_f64(rdata::F64_20_5);
        a = ftol_x87(if x > y { x } else { y }) as i8;
    }
    let a = a.clamp(1, 20);
    this.set_match_form(a);
    (a != v) as u8
}

/// The player takes the ball: releases the previous owner's, credits the pass (counter and disposition by zone),
/// records possession and the ball on his square.
///
/// It releases the previous owner's ball (`engine::BALL_HOLDER`, the same writes as `release_ball`), clears the play
/// state, credits the pass (`engine::PASSER`, same side: counter `0x2` and disposition + `0x6c`/`0x60`/`0x96`/`0x78`
/// according to role and zone), records the new owner, the ball on his square, the side in possession
/// (`engine::SIDE_PLAYED_BALL` + side) and the possession count (`engine::POSSESSION_COUNTER` + side). The engine is
/// re-read on every access, as in the original.
/// Original: `take_ball` (0x6f0630, the player takes the ball, thiscall).
pub(crate) unsafe extern "thiscall" fn take_ball(this: usize) {
    let this = MatchPlayer(this);
    let m = || this.engine();
    let b = |o: usize| (m().addr() + o) as *mut u8;
    let w = |o: usize| (m().addr() + o) as *mut u32;
    if m().is_null() {
        return;
    }
    let old = *w(engine::BALL_HOLDER) as usize;
    if old != 0 {
        release_ball(old);
    }
    *b(0x1a4) = 0;
    *b(engine::SHOT_PENDING) = 0;
    *b(engine::SHOT_REBOUND) = 0;
    *w(engine::MOMENTUM_B) = 0;
    let table_a = || {
        exe::cm3_match_engine_get_player_position(m(), this)
    };
    let passe = *w(engine::PASSER) as usize;
    if passe != 0 && side_of_player(this) == side_of_player(MatchPlayer(passe)) {
        *((passe + 2) as *mut u8) = (*((passe + 2) as *const u8)).wrapping_add(1);
        let (l, y) = (side_of_player(this), this.cell_y());
        let sum: i16 = if table_a() == 1 {
            0x6c
        } else if (l == 1 && y >= 6) || (l == 0 && y < 6) {
            0x60
        } else if (l == 1 && y < 3) || (l == 0 && y > 8) {
            0x96
        } else {
            0x78
        };
        let disp = (*w(engine::PASSER) as usize + match_player::MATCH_RATING) as *mut i16;
        *disp = (*disp).wrapping_add(sum);
        *w(engine::MOMENTUM_A) = (*w(engine::MOMENTUM_A)).wrapping_add(0xf0);
        let previous = *w(engine::PASSER);
        *w(engine::PASS_RECEIVER) = this.addr() as u32;
        *w(engine::ASSIST_CANDIDATE) = previous;
    }
    *w(engine::PASSER) = 0;
    *w(engine::SET_PIECE_TAKER) = 0;
    *w(engine::BALL_RECEIVER) = 0;
    if table_a() == 1 {
        let (l, x, y) = (side_of_player(this), this.cell_x(), this.cell_y());
        let area = if l == 1 { 10..=11 } else { 0..=1 };
        if (2..=6).contains(&x) && area.contains(&y) {
            let mm = m().addr() as isize;
            if *((mm + engine::SIDE_PLAYED_BALL as isize + l as isize) as *const u8) == 0 {
                this.set_facing((if l != 0 { 0xb4 } else { 0 }) as i16);
                *((mm + engine::BALL_HEIGHT as isize) as *mut u8) = 0xff;
            }
        }
    }
    let (l, y) = (side_of_player(this), this.cell_y());
    if (l == 1 && y >= 6) || (l == 0 && y < 6) {
        *b(engine::SET_PIECE_KIND) = 0;
    }
    *((m().addr() as isize + (engine::SIDE_PLAYED_BALL as isize) + side_of_player(this) as isize) as *mut u8) = 1;
    *((m().addr() + engine::SIDE_PLAYED_BALL + (side_of_player(this) == 0) as usize) as *mut u8) = 0;
    *b(engine::BALL_X) = this.cell_x() as u8;
    *b(engine::BALL_Y) = this.cell_y() as u8;
    *b(engine::POSSESSION_SIDE) = side_of_player(this) as u8;
    *w(engine::BALL_HOLDER) = this.addr() as u32;
    *((m().addr() + engine::BALL_DIRECTION) as *mut u16) = this.facing() as u16;
    *b(engine::BALL_ROLL) = 0;
    let mm = m();
    if mm.last_possession_side() != side_of_player(this) {
        mm.set_momentum_a((0) as i32);
    }
    let l = side_of_player(this);
    let mm = m();
    mm.set_last_possession_side(l);
    if l != -1 {
        let c = (mm.addr() as isize + (engine::POSSESSION_COUNTER as isize) + l as isize) as *mut u8;
        *c = (*c).wrapping_add(1);
        let o = (mm.addr() + engine::POSSESSION_COUNTER + (l == 0) as usize) as *mut i8;
        if *o > 0 {
            *o -= 10;
        }
    }
    this.set_space_on_ball((0) as i16);
    this.set_ball_control((0) as i16);
}

/// Defence random roll: if random(goalkeeper word +0x3b) beats random(285), random(b x 0.7) + b x 0.3, else random(b).
pub(crate) unsafe fn defence_roll(j: MatchPlayer, b: i16) -> i32 {
    let r = random(j.effective_ability() as i32);
    if r > random(0x11d) {
        let x = b as f64;
        let t = random(ftol_x87(x * read_f64(rdata::F64_0_7)));
        ftol_x87(t as f64 + x * read_f64(rdata::F64_0_3))
    } else {
        random(b as i32)
    }
}

/// Save value of the goalkeeper (`this`, role 1, +0x2b <= 1) against a shot to (a, b) with code `codigo` (`a3` picks
/// the base word +0x16a or +0x168, + 220), adjusted by distance to the ball; writes `saida` (1 wrong side, 3 out of the
/// area, 2 out of reach, 4 for codes 26/27) and `rebote` when the final roll fails. Returns the save value, 0 when not
/// a goalkeeper.
pub(crate) unsafe extern "thiscall" fn goalkeeper_save(this: usize, a: i8, b: i8, a3: u8, code: i8, out: *mut u8, rebote: *mut u8) -> u16 {
    let this = MatchPlayer(this);
    *out = 0;
    *rebote = 0;
    let w = read_i16(this.addr() + if a3 != 0 { 0x16a } else { 0x168 });
    let base = (w as u16).wrapping_add(0xdc) as i16;
    let engine = this.engine();
    let dy = (this.cell_y() as i32 - engine.ball_y() as i32).abs() as i8 as isize;
    let dx = (this.cell_x() as i32 - engine.ball_x() as i32).abs() as i8 as isize;
    let dist = read_f32((0xa15e44 + 4 * (dy * 9 + dx)) as usize) as f64;
    if this.busy() > 1 || engine.is_null() {
        return 0;
    }
    if exe::cm3_match_engine_get_player_position(engine, this) != 1 {
        return 0;
    }
    let far = |e: i32| if dist > read_f64(rdata::F64_2_1) { e + 10 - ftol_x87(this.effective_ability() as f64 * read_f64(rdata::F64_NEG_0_35)) } else { e };
    let near = |e: i32| if !(dist >= read_f64(rdata::F64_1)) { e + 100 } else { e };
    let e: i32 = if code == 0x33 {
        let b0 = base as i32;
        let v = random(b0);
        random(b0 - v)
    } else {
        let (l, x, y) = (side_of_player(this), this.cell_x(), this.cell_y());
        let area = if l == 1 { 10..=11 } else { 0..=1 };
        if (l == 1 && y < b) || (l == 0 && y > b) {
            *out = 1;
            0
        } else if !(2..=6).contains(&x) || !area.contains(&y) {
            *out = 3;
            0
        } else {
            if exe::match_player_is_goal_side_of_cell(this, a, b) == 0 {
                *out = 2;
                defence_roll(this, base) - 200
            } else if y == 11 || y == 0 {
                match code {
                    26 => near(defence_roll(this, base) + 75),
                    27 => near(defence_roll(this, base) + 125),
                    _ => far(defence_roll(this, base)),
                }
            } else {
                match code {
                    3 | 5 => defence_roll(this, base.wrapping_sub(150)),
                    26 => {
                        *out = 4;
                        near(defence_roll(this, base.wrapping_sub(150)))
                    }
                    27 => {
                        *out = 4;
                        near(defence_roll(this, base.wrapping_sub(200)))
                    }
                    _ => far(defence_roll(this, base)),
                }
            }
        }
    };
    let engine = this.engine();
    let r1 = random(ftol_x87(this.reflexes() as f64 * 2.0 + this.goals_conceded() as f64 + read_f64(rdata::F64_10)));
    let r2 = random(ftol_x87((read_f64(rdata::F64_2) - dist) * engine.ball_roll() as f64 * read_f64(rdata::F64_10)));
    let v = if r1 > r2 {
        e as i16
    } else {
        *rebote = 1;
        defence_roll(this, e as i16) as i16
    };
    ftol_x87((w as i32 / 6) as f64 + v as f64 * read_f64(rdata::F64_0_5714285714) + read_f64(rdata::F64_20)) as u16
}

/// Bytes of one cell of the engine's occupancy grid.
pub(crate) const GRID_CELL_SIZE: usize = 90;
/// Cells per grid column (the grid is 9 x 12).
pub(crate) const GRID_ROWS: usize = 12;

impl Engine {
    /// Cell (x, y) of the occupancy grid: engine + `engine::GRID` + 90 x (12 x x + y). Per side, a list of 11 match
    /// player pointers (`grid_cell::OCCUPANTS`, side 1 at +0x2c) and the count at `grid_cell::OCCUPANT_COUNT` + side.
    /// Negative or out-of-grid coordinates wrap like the original's signed arithmetic.
    pub(crate) fn cell(self, x: i8, y: i8) -> GridCell {
        let i = (GRID_ROWS as isize * x as isize + y as isize) as usize;
        GridCell((self.0 + engine::GRID).wrapping_add(i.wrapping_mul(GRID_CELL_SIZE)))
    }
}

impl GridCell {
    /// Address of place `k` in side `side`'s list.
    pub(crate) fn place(self, side: i8, k: i8) -> *mut usize {
        (self.0 as isize + 4 * (CELL_PLACES as isize * side as isize + k as isize)) as *mut usize
    }

    /// Address of the count of side `side`'s players on the cell.
    pub(crate) fn count(self, side: i8) -> *mut i8 {
        (self.0 as isize + grid_cell::OCCUPANT_COUNT as isize + side as isize) as *mut i8
    }

    /// The player in place `k` of side `side`'s list, for the loops up to `count`; None when the place is empty.
    /// fix (DEFEITOS_DO_ORIGINAL 0x6cd35c, 0x6cd3fe, 0x6bcc55, 0x6bd2b7, 0x6bc778, 0x6c8949): the original does not look
    /// and reads the fields of nobody, or closes the game (0x6c8949).
    #[inline(always)]
    pub(crate) unsafe fn occupant(self, side: i8, k: i8) -> Option<MatchPlayer> {
        let p = MatchPlayer(*self.place(side, k));
        if p.is_null() {
            fixed!("0x6cd35c", "place {} of {} of a square's side {} is empty: skipped (the original would crash)", k, *self.count(side), side);
            return None;
        }
        Some(p)
    }
}

/// Places in each side's list of a grid cell.
pub(crate) const CELL_PLACES: i8 = 11;

/// Puts the player at the end of his side's list of the cell.
/// fix (DEFEITOS_DO_ORIGINAL 0x6f484d, 0x6f3a60, 0x6cdd00): with 11 of the side there the original closes the game
/// (0x6f484d, who comes from no cell) or writes the 12th over the other side's first player or over the two counts. Here
/// he stands on no cell (`match_player::CELL_SLOT` −1) until his next move.
pub(crate) unsafe fn enter_cell(p: MatchPlayer, cell: GridCell) {
    let side = side_of_player(p);
    let n = *cell.count(side);
    if n >= CELL_PLACES {
        fixed!("0x6f484d", "a 12th player of side {} on one square: he stays out of its list (the original would close the game or write over the others)", side);
        p.set_cell_slot(-1);
        return;
    }
    *cell.place(side, n) = p.addr();
    // read again, as the original: with a side outside 0 and 1 the place may be the count itself
    p.set_cell_slot(*cell.count(side));
    *cell.count(side) = (*cell.count(side)).wrapping_add(1);
}

/// Takes the player out of his side's list of the cell he stands on: the last of the list takes his place.
/// fix (DEFEITOS_DO_ORIGINAL 0x6f472d, 0x6cdd50): when he is not in the list (nobody of his side there, or another
/// player in his place) the original gives up the move with an error box (0x6f472d), or takes out somebody else and may
/// leave a negative count. Here nobody leaves.
pub(crate) unsafe fn leave_cell(p: MatchPlayer, cell: GridCell) {
    let (side, slot) = (side_of_player(p), p.cell_slot());
    if slot < 0 {
        return;
    }
    let n = *cell.count(side);
    if slot >= n || *cell.place(side, slot) != p.addr() {
        fixed!("0x6f472d", "a player of side {} is not on the square he says (place {} of {}): nobody leaves it", side, slot, n);
        return;
    }
    *cell.place(side, slot) = *cell.place(side, n - 1);
    *cell.count(side) = n - 1;
    let moved = MatchPlayer(*cell.place(side, slot));
    if !moved.is_null() {
        moved.set_cell_slot(slot);
    }
}

/// The square of the pitch nearest to (x, y).
/// fix (DEFEITOS_DO_ORIGINAL 0x6f46b0, 0x6f3a60): the original makes a cell of any (x, y); off the pitch it is other data of
/// the engine, and the player is written over it.
pub(crate) fn on_the_pitch(x: i8, y: i8) -> (i8, i8) {
    let inside = (x.clamp(0, 8), y.clamp(0, 11));
    if inside != (x, y) {
        fixed!("0x6f46b0", "square ({}, {}) off the pitch: ({}, {}) (the original would write over other data of the match)", x, y, inside.0, inside.1);
    }
    inside
}

/// Moves the match player to grid cell (x, y): removes him from his side's list in the old cell (the last one takes his
/// slot +0x28), appends him to the new cell's list, updates his position (+0x102/+0x103) and, if he has the ball, the
/// ball's position. Nothing happens when already there.
pub(crate) unsafe extern "thiscall" fn move_to(this: usize, x: i8, y: i8) {
    let this = MatchPlayer(this);
    let (x, y) = on_the_pitch(x, y);
    if x == this.cell_x() && y == this.cell_y() {
        return;
    }
    let engine = this.engine();
    leave_cell(this, engine.cell(this.cell_x(), this.cell_y()));
    enter_cell(this, engine.cell(x, y));
    this.set_cell_x(x);
    this.set_cell_y(y);
    let engine = this.engine();
    if this == engine.ball_holder() {
        engine.set_ball_x(x);
        this.engine().set_ball_y(this.cell_y());
    }
}

#[cfg(test)]
mod grid_tests {
    use super::*;

    /// A match engine and `n` players of side 0 who stand on no square yet.
    fn pitch(n: usize) -> (Vec<u8>, Vec<[u8; 0x1be]>) {
        let engine = vec![0u8; 0xf600];
        let players = vec![[0u8; 0x1be]; n];
        for p in &players {
            let p = MatchPlayer(p.as_ptr() as usize);
            unsafe {
                write_usize(p.addr() + match_player::ENGINE, engine.as_ptr() as usize);
                p.set_cell_slot(-1);
            }
        }
        (engine, players)
    }

    /// DEFEITOS_DO_ORIGINAL 0x6f484d, 0x6f3a60: twelve of a side on one square, and then two of them leave it.
    #[test]
    fn a_square_holds_eleven_of_a_side() {
        let (engine, players) = pitch(12);
        let m = Engine(engine.as_ptr() as usize);
        let p = |k: usize| MatchPlayer(players[k].as_ptr() as usize);
        unsafe {
            for k in 0..12 {
                move_to(p(k).addr(), 3, 4);
            }
            let (cell, other) = (m.cell(3, 4), m.cell(3, 5));
            assert_eq!((*cell.count(0), *cell.count(1), *cell.place(1, 0)), (11, 0, 0));
            assert_eq!((p(10).cell_slot(), p(11).cell_slot(), p(11).cell_x(), p(11).cell_y()), (10, -1, 3, 4));
            move_to(p(11).addr(), 3, 5);
            assert_eq!((*cell.count(0), *other.count(0), p(11).cell_slot()), (11, 1, 0));
            move_to(p(2).addr(), 3, 5);
            assert_eq!((*cell.count(0), *cell.place(0, 2), p(10).cell_slot()), (10, p(10).addr(), 2));
            assert_eq!((*other.count(0), p(2).cell_slot()), (2, 1));
        }
    }

    /// DEFEITOS_DO_ORIGINAL 0x6f472d: a player who says he is in another's place, or on an empty square, leaves.
    #[test]
    fn who_is_not_on_the_square_takes_nobody_out() {
        let (engine, players) = pitch(2);
        let m = Engine(engine.as_ptr() as usize);
        let (there, stray) = (MatchPlayer(players[0].as_ptr() as usize), MatchPlayer(players[1].as_ptr() as usize));
        unsafe {
            move_to(there.addr(), 3, 4);
            for (x, y, slot) in [(3, 4, 0), (7, 7, 3)] {
                stray.set_cell_x(x);
                stray.set_cell_y(y);
                stray.set_cell_slot(slot);
                move_to(stray.addr(), 5, 5);
                assert_eq!((*m.cell(3, 4).count(0), *m.cell(3, 4).place(0, 0), there.cell_slot()), (1, there.addr(), 0));
                assert_eq!((*m.cell(7, 7).count(0), *m.cell(5, 5).count(0), stray.cell_slot()), (0, 1, 0));
                move_to(stray.addr(), 5, 6);
                assert_eq!(*m.cell(5, 5).count(0), 0);
            }
        }
    }

    /// DEFEITOS_DO_ORIGINAL 0x6f46b0 and 0x6cd35c: a square off the pitch, and a count above the players of the list.
    #[test]
    fn the_pitch_ends_and_an_empty_place_is_nobody() {
        let (engine, players) = pitch(1);
        let m = Engine(engine.as_ptr() as usize);
        let p = MatchPlayer(players[0].as_ptr() as usize);
        unsafe {
            for (to, at) in [((9, 12), (8, 11)), ((-1, 5), (0, 5)), ((4, -3), (4, 0)), ((8, 11), (8, 11))] {
                move_to(p.addr(), to.0, to.1);
                assert_eq!((p.cell_x(), p.cell_y(), *m.cell(at.0, at.1).count(0)), (at.0, at.1, 1));
            }
            let cell = m.cell(8, 11);
            *cell.count(0) = 2;
            assert_eq!(cell.occupant(0, 0), Some(p));
            assert_eq!(cell.occupant(0, 1), None);
        }
    }
}

/// Is the player inside his own penalty area (x 2..=6, y 10..=11 for side 1 else 0..=1)?
pub(crate) unsafe fn is_in_own_box(j: MatchPlayer) -> bool {
    let (x, y) = (j.cell_x(), j.cell_y());
    let area = if side_of_player(j) == 1 { 10..=11 } else { 0..=1 };
    (2..=6).contains(&x) && area.contains(&y)
}

/// Computes how well the player controls move `codigo`: his per-move skill word minus a fitness-based draw (+0x4d), the
/// difficulty of a loose ball's direction, the holder's +0x19c and, for some moves, 20 x (engine `engine::BALL_ROLL` - 1)^3. Far
/// from goal the move may fail outright (-20); a goalkeeper in his own box switches the move code, and weak moves
/// 19/33/34 may become 45. Sets the outputs `a`, `b` by the final code and returns the value.
pub(crate) unsafe extern "thiscall" fn control_of_move(this: usize, code: *mut i8, a: *mut u8, b: *mut u8) -> u16 {
    let this = MatchPlayer(this);
    let engine = this.engine();
    let c8ea9 = engine.ball_height();
    *a = 0;
    *b = 0;
    let c0 = *code;
    if c0 != 0x25 && c0 != 0x15 && !is_in_own_box(this) {
        let (x, y) = (this.cell_x() as i32, this.cell_y() as i32);
        let dy = (if side_of_player(this) == 1 { y - 0xb } else { y }).abs() as i8 as isize;
        let dx = (x - 4).abs() as i8 as isize;
        let t = read_f32((0xa15e44 + 4 * (dy * 9 + dx)) as usize) as f64;
        let r1 = random(ftol_x87(this.aggression() as f64 + read_f32(rdata::F32_2) as f64));
        if r1 < random(ftol_x87(t + t)) {
            *b = 0;
            *a = 0;
            return 0xffec;
        }
    }
    let engine = this.engine();
    let owner = engine.ball_holder();
    if owner.is_null() {
        let c = *code;
        let special: unsafe extern "stdcall" fn(i8) -> u8 = core::mem::transmute(FN_IS_UNDISPUTED_ACTION_CODE);
        if c != 0x15 && c != 0x25 && special(c) == 0 {
            exe::crt_exit(-1);
        }
    }
    let bp: u16 = if owner == this { owner.ball_control() as u16  } else { 0 };
    let c = 10000 - ftol_x87(this.stamina() as f64) as i16 as i32;
    let r = random(c.wrapping_mul(c) / 50000) as u16;
    let mut dif: u16 = 0;
    if owner.is_null() {
        let engine = this.engine();
        let mut dd = (this.facing() as i32 - (engine.ball_direction() as i16) as i32).abs();
        if dd as i16 > 0xb4 {
            dd = 0x168 - dd;
        }
        let e = (0xb4 - dd) * 2;
        let f = (5 - engine.ball_height() as i32).max(1);
        dif = random(((e as i16 as i32) / (f as i16 as i32)) as i16 as i32) as u16;
    }
    let engine = this.engine();
    let g = (engine.ball_roll() as u8).wrapping_sub(1) as i8 as i16 as u16;
    let cubo = g.wrapping_mul(g).wrapping_mul(g).wrapping_mul(20);
    let si: u16 = if exe::cm3_match_engine_get_player_position(engine, this) == 1 && is_in_own_box(this) {
        let new: i8 = if c8ea9 != 4 { 0x29 } else { 1 };
        *code = new;
        read_u16(this.addr() + (0x11a + 2 * new as usize)).wrapping_sub(r).wrapping_sub(bp)
    } else {
        let minus = |v: u16| v.wrapping_sub(r).wrapping_sub(bp);
        let ou_45 = |v: u16| {
            if (v as i16) < 2 && random(2) != 0 {
                *code = 0x2d;
                minus(this.move_skill(moves::FOUL_TRIP) as u16)
            } else {
                v
            }
        };
        match *code {
            12 => (this.move_skill(moves::HIGH_KICK) as u16).wrapping_sub(cubo).wrapping_sub(r).wrapping_sub(dif).wrapping_sub(bp),
            21 => (this.move_skill(moves::JUMP_FOR_BALL) as u16).wrapping_sub(cubo).wrapping_sub(r).wrapping_sub(dif).wrapping_sub(bp),
            19 => ou_45(minus(this.move_skill(moves::SLIDE_TACKLE) as u16)),
            33 => ou_45(minus(this.move_skill(moves::TACKLE) as u16)),
            34 => ou_45(minus(this.move_skill(moves::BLOCK_TACKLE) as u16)),
            37 => (this.move_skill(moves::HANDBALL) as u16).wrapping_sub(bp),
            42 => minus(this.move_skill(moves::FOUL_SHIRT_TUG) as u16),
            43 => minus(this.move_skill(moves::FOUL_OBSTRUCT) as u16),
            44 => minus(this.move_skill(moves::FOUL_TWO_FOOTED_TACKLE) as u16),
            45 => minus(this.move_skill(moves::FOUL_TRIP) as u16),
            46 => minus(this.move_skill(moves::PUSH) as u16),
            47 => minus(this.move_skill(moves::ELBOW) as u16),
            49 => (this.move_skill(moves::HEADBUTT) as u16).wrapping_sub(bp),
            50 => (this.move_skill(moves::KICK_OPPONENT) as u16).wrapping_sub(bp),
            _ => 0,
        }
    };
    let (sa, signed_byte_at): (u8, u8) = match *code {
        1 | 41 => {
            let r = random(2) as u8;
            (1, r.wrapping_add(2))
        }
        12 => (0, 0),
        19 | 33 | 45 => (2, 2),
        21 => (1, 2),
        34 => (random(2) as u8 + 1, 2),
        36 | 37 | 43 => (0, 2),
        42 | 46 => (random(2) as u8, 2),
        44 => (5, 2),
        47 => (random(4) as u8 + 1, 2),
        49 => (random(4) as u8 + 1, 0),
        50 => (random(2) as u8 + 1, 2),
        _ => (0, 0),
    };
    *b = signed_byte_at;
    *a = sa;
    si
}

/// TapeCall a 0x6d6f70 (enfileirar um evento de comentario): (this, 7 argumentos).
pub(crate) type AddEventCall<'a> = &'a mut dyn FnMut(usize, [u32; 7]);

/// Calls MATCH_EVENTS::add_event (0x6d6f70) with seven arguments.
pub(crate) unsafe fn add_match_event(this: usize, a: [u32; 7]) {
    let f: unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32) = core::mem::transmute(FN_MATCH_EVENTS_ADD_EVENT);
    f(this, a[0], a[1], a[2], a[3], a[4], a[5], a[6])
}

/// 0x7002f0 with injected call: commentary event with two fields set to -1.
pub(crate) unsafe fn commentary_two_blank(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, call: AddEventCall) {
    call(this, [a1, a2, a3, a4, u32::MAX, u32::MAX, a5]);
}

/// Queues a match commentary event (MATCH_EVENTS::add_event) with arguments a1..a5 and two fields set to -1.
pub(crate) unsafe extern "thiscall" fn commentary_a(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) {
    commentary_two_blank(this, a1, a2, a3, a4, a5, &mut |t, a| add_match_event(t, a))
}

/// 0x70a860 with injected call: commentary event with three fields set to -1.
pub(crate) unsafe fn commentary_three_blank(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, call: AddEventCall) {
    call(this, [a1, a2, u32::MAX, a3, u32::MAX, u32::MAX, a4]);
}

/// Queues a match commentary event with the given fields and three fields set to -1.
pub(crate) unsafe extern "thiscall" fn commentary_b(this: usize, a1: u32, a2: u32, a3: u32, a4: u32) {
    commentary_three_blank(this, a1, a2, a3, a4, &mut |t, a| add_match_event(t, a))
}

/// Referee punishes the challenger's foul on the ball holder (`exe::cm3_match_engine_referee_decide_foul_punishment`): commentary, card, set piece 7, penalty or free
/// kick, sending off, taker, team anger, fatigue; challenger loses 25 stamina. Calls out of the engine go through the
/// injected closure.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn punish_challenger_foul_injected(m: Engine, e: MatchPlayer, j: MatchPlayer, mut kind: u8, card: u8, grav: i8, risky: i8, advantage: u8, play: i8, ajustar_no_penalti: bool, ramos: &[&'static str; 4], call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let special: unsafe extern "stdcall" fn(i8) -> u8 = core::mem::transmute(FN_IS_UNDISPUTED_ACTION_CODE);
    let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, a3: u32, a4: u32, a5: u32| {
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code, m.addr() as u32, a3, a4, a5]);
    };
    let par = |p: MatchPlayer| (p.commentary_id() as u32) | ((p.side() as u8) as u32) << 8;
    let zero = |p: MatchPlayer| (p.side() == 0) as u32;
    let in_the_box = |p: MatchPlayer, lado1: bool| {
        (2..=6).contains(&p.cell_x()) && if lado1 { (10..=11).contains(&p.cell_y()) } else { (0..=1).contains(&p.cell_y()) }
    };
    let mut weight = 0f32;
    exe::cm3_match_engine_referee_decide_foul_punishment(m, e, j, &mut kind, card as i8, grav, risky as u8, &mut weight, advantage);
    narrate(call, foul_commentary_code(play), e.commentary_id() as u32 , (e.side() as u8) as u32 , par(j));
    let colour: i32 = match kind {
        2 => 0x1ff9,
        3 => 0x1ff7,
        4 => 0x1ff8,
        5 => 0x1ff6,
        _ => {
            if grav as i32 > random(7) + 2 { 0x210a } else { -1 }
        }
    };
    let sound: u32;
    if kind == 7 {
        sound = 0x1f79;
        m.set_restart_type(restart::INDIRECT_FREE_KICK);
    } else if in_the_box(j, j.side() == 0) {
        if colour == -1 {
            match random(4) {
                0 => narrate(call, event::PENALTY_APPEAL_TURNED_BUT_GIVEN_BY_LINESMAN, u32::MAX, (j.side() as u8) as u32 , u32::MAX),
                1 => narrate(call, event::PENALTY_APPEAL_GIVEN_ALSO_BY_LINESMAN, u32::MAX, (j.side() as u8) as u32 , u32::MAX),
                _ => {}
            }
        }
        covered!(ramos[0]);
        sound = 0x1f7a;
        m.set_restart_type(restart::PENALTY);
        m.set_fouled_player(j.addr());
        e.set_match_rating((e.match_rating()).wrapping_sub(500));
        // in the shot (0x6f6c00) the penalty still changes the scorer’s +0x17
        if ajustar_no_penalti && random(e.staff().pressure() as i32) == 0 {
            let r = random(10);
            if exe::match_player_adjust_morale(e, (r as u8).wrapping_neg() as i8) != 0 {
                exe::match_player_calc_ratings(e, 0);
            }
        }
    } else {
        sound = 0x1f79;
        m.set_restart_type(restart::FREE_KICK);
    }
    m.set_ball_x(((j.cell_x() as u8)) as i8);
    m.set_ball_y(((j.cell_y() as u8)) as i8);
    m.set_possession_side(((j.side() as u8)) as i8);
    m.set_ball_holder(MatchPlayer((0) as usize));
    if sound == 0x1f7a {
        narrate(call, event::RESTART_PENALTY, u32::MAX, (j.side() as u8) as u32 , u32::MAX);
    }
    let sent_off = matches!(kind, 3..=6);
    if colour > -1 {
        if (play == 0x2c || play == 0x2f) && advantage != 0 {
            narrate(call, if play == 0x2f { event::PLAY_ACTING_ELBOW } else { event::PLAY_ACTING }, j.commentary_id() as u32 , (j.side() as u8) as u32 , par(e));
            if sent_off || sound == 0x1f7a {
                e.set_sent_off(1);
            }
        }
        if random(4) == 0 {
            let x = random(grav as i32);
            if x > random(0x14) {
                let t = m.r#match();
                let club = Club(read_usize(t + if j.side() != 0 { 0x20 } else { 0x1c }));
                let k = club.nation();
                if !k.is_null() && k.first_language() == language::ENGLISH {
                    narrate(call, event::SILENT_OFF_OFF_OFF, 0, 0, u32::MAX);
                }
            }
            narrate(call, event::REFEREE_CALLS_PLAYER_OVER, e.commentary_id() as u32 , (e.side() as u8) as u32 , u32::MAX);
        }
        narrate(call, colour as u32, e.commentary_id() as u32 , (e.side() as u8) as u32 , u32::MAX);
        if sent_off {
            covered!(ramos[1]);
            player_left_pitch_with(m, e, 0, call);
        }
    }
    if sound != 0x1f7a {
        covered!(ramos[2]);
        let c = MatchPlayer(exe::cm3_match_engine_pick_restart_taker(m, j.side(), m.restart_type(), 0));
        if c.is_null() {
            narrate(call, sound, u32::MAX, (j.side() as u8) as u32 , u32::MAX);
        } else {
            if kind == 7 {
                narrate(call, event::RESTART_INDIRECT_FREEKICK, c.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
            } else {
                narrate(call, sound, u32::MAX, (j.side() as u8) as u32 , u32::MAX);
            }
            // the set piece far from the opponent’s goal (side 1: row < 4; side 0: > 7)
            let far = (j.side() == 1 && j.cell_y() < 4) || (j.side() == 0 && j.cell_y() > 7);
            if sound == 0x1f79 && advantage == 0 && far {
                if kind == 7 {
                    if !in_the_box(j, j.side() == 0) {
                        narrate(call, event::FREE_KICK_CHANCE_INDIRECT, c.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
                    }
                } else if (2..=6).contains(&j.cell_x()) {
                    narrate(call, event::FREE_KICK_CHANCE_CENTRAL, c.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
                } else {
                    narrate(call, event::FREE_KICK_CHANCE_WIDE, c.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
                }
            }
        }
    }
    if special(play) == 0 {
        let extra = sent_off || sound == 0x1f7a;
        if advantage != 0 {
            covered!(ramos[3]);
            narrate(call, event::LOOKED_LIKE_A_DIVE, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
            if kind == 4 || kind == 5 {
                e.set_sent_off(1);
            }
            if extra && random(2) == 0 {
                narrate(call, event::TEAM_ARGUES_WITH_REFEREE, u32::MAX, zero(j), u32::MAX);
            }
        } else if random(9) == 0 {
            narrate(call, event::HARSH_DECISION, u32::MAX, zero(j), u32::MAX);
            if random(3) == 0 {
                narrate(call, event::REFEREES_A_WANKER, u32::MAX, zero(j), u32::MAX);
            }
            if extra && random(2) == 0 {
                narrate(call, event::TEAM_ARGUES_WITH_REFEREE, u32::MAX, zero(j), u32::MAX);
            }
        }
        exe::cm3_match_engine_scale_side_anger_from_player(m, e, weight);
        call(FN_MATCH_PLAYER_REACT_TO_FOUL_DECISION, e.addr(), [0; 5]);
    }
    e.set_match_rating((e.match_rating()).wrapping_sub(0x19));
}

/// Commentary code for the foul by contest action code (tables 0x71026c/0x710328 of 0x70ec80).
pub(crate) fn foul_commentary_code(play: i8) -> u32 {
    match play {
        1 => 0x1ff1,
        0xc => 0x1ff4,
        0x13 | 0x21 => 0x1fee,
        0x15 => 0x1ff0,
        0x22 => 0x1ff2,
        0x29 => 0x1fef,
        0x2a => 0x1feb,
        0x2b => 0x1fec,
        0x2c => 0x1fed,
        0x2d => 0x1fea,
        0x2e => 0x1ff3,
        _ => 0x1fe9,
    }
}

/// Port of 0x70ec80 (ret 4, match_pl.cpp), the tackle against `j`, the ball holder, with the calls that touch things
/// outside the engine injected (0x6d6f70 commentates, 0x716e10 tires, 0x716c90 the incident of whoever lost the ball,
/// `take_ball` control, `exe::cm3_match_engine_move_ball_to_cell` the ball spills; and those inside the injury, the defence and leaving the pitch).
///
/// First of all it draws at random by stamina (+0x4d); it only continues if `j` has the ball (`engine::BALL_HOLDER`). With `forte`,
/// the opposing side gains 2.25 (`exe::cm3_match_engine_scale_side_anger`) and `j`'s side +10 possession. The attack is random(+0x19c - stamina +
/// +0x13a - random(`engine::BALL_HEIGHT` x 50)); the challenger comes from `exe::cm3_match_engine_get_opposition_challenge` (incident 0x10) with the rating, the incident and
/// the risk, and the injury in the tackle (0x6cfe10) comes right after. Without a challenger, or with the attack above
/// the rating, `j` gets past (see the end).
///
/// Otherwise, with the rating below the attack and random(5), the contest is clean; otherwise the referee decides
/// (`exe::cm3_match_engine_referee_judge_tackle`: foul, card, severity, advantage; 0x2168 in the area with `engine::LIVE_MATCH`). A foul with 1 in 30 without risk only
/// records the incident (`exe::cm3_match_engine_set_pending_foul`); otherwise it punishes (`exe::cm3_match_engine_referee_decide_foul_punishment`), commentates the foul by incident, picks the card
/// (0x1ff6 to 0x1ff9 or 0x210a by severity), marks set piece 7, a penalty (5, with 0x20e9/0x20ec without a card, -500
/// in the challenger's +0x35) or a free kick (6); commentates the card (0x21d9/0x21da on incident 0x2c/0x2f with
/// advantage, 1 in 4 0x2109 and 0x20f5), a sending-off removes the challenger (0x6cda20); without a penalty it picks
/// the taker (`exe::cm3_match_engine_pick_restart_taker`) and commentates the kick (0x21df to 0x21e2 by position); then 0x20dd/0x20df/0x20e0/0x20d9, the
/// challenger's team is worn down (`exe::cm3_match_engine_scale_side_anger_from_player`), he tires and loses 25 stamina.
///
/// Clean contest: the challenger marks the incident (+0x198), counts (+4), loses 59 or 70 stamina (`table_a`); with the
/// attack above the rating, `j` gets past; otherwise, in his own area by random(2), it commentates the foul and 0x20e8
/// to 0x20eb; otherwise the incident (0x70d430 on incident 1, which may end it;
/// 0x1f61/0x1f62/0x1f64/0x2150/0x2164/0x1f5d). The challenger controls (`take_ball`) with +0x19c = rating - attack - 200
/// (+-200); below the incident's limit (400, 250 or 100) the ball spills (`exe::cm3_match_engine_move_ball_to_cell`) and, without a set piece, he stays
/// on the ground (+0x2b) or, with a penalty given, `j` suffers (0x716c90); otherwise he turns for the incident
/// (`exe::match_player_set_facing_direction`), counts (+5) and, after minute 55/65, may commentate 0x21cd/0x21ce by the success average. He gains
/// stamina (0xc8 or 0x78, doubled outside tables 2/4) and `j` adds the challenge's first byte to +0x2b; 1 in 7
/// commentates 0x1f41.
///
/// When `j` gets past: outside the area, random(+0x31) < -10 makes `j` grow (+0x1a2 x 1.05, minimum (25 - +0x5d) x 2,
/// maximum 100, 0x211d); it counts possession (`engine::LAST_POSSESSION_SIDE`, `engine::POSSESSION_COUNTER`), +0x19c gains attack - rating (+-200), the challenger
/// adds the second byte; outside set pieces and incident 0x10 it commentates 0x2133 (with `forte`), 0x216d (with a
/// challenger), 0x21de or 0x1f40, and zeroes `engine::BALL_HEIGHT`.
pub(crate) unsafe fn tackle_injected(j: MatchPlayer, strong: u8, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let special: unsafe extern "stdcall" fn(i8) -> u8 = core::mem::transmute(FN_IS_UNDISPUTED_ACTION_CODE);
    let m = j.engine();
    let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, a3: u32, a4: u32, a5: u32| {
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code, m.addr() as u32, a3, a4, a5]);
    };
    let par = |p: MatchPlayer| (p.commentary_id() as u32) | ((p.side() as u8) as u32) << 8;
    let zero = |p: MatchPlayer| (p.side() == 0) as u32;
    // in the area of whoever defends against `p`’s side (columns 2 to 6, rows 10-11 or 0-1)
    let in_the_box = |p: MatchPlayer, lado1: bool| {
        (2..=6).contains(&p.cell_x()) && if lado1 { (10..=11).contains(&p.cell_y()) } else { (0..=1).contains(&p.cell_y()) }
    };
    let d = 10000 - ftol_x87(j.stamina() as f64) as i16 as i32;
    let folego = random(d.wrapping_mul(d) / 50000);
    let (mut a, mut b2, mut nota, mut play, mut arriscado) = (0u8, 0u8, 0i16, 0i8, 0i8);
    let mut advantage = 0u8;
    let mut penalty = false;
    if j != m.ball_holder() {
        return;
    }
    if strong != 0 {
        exe::cm3_match_engine_scale_side_anger(m, (j.side() == 0) as i8, 2.25);
        let p = (m.addr() as isize + j.side() as isize + (engine::POSSESSION_COUNTER as isize)) as *mut u8;
        *p = (*p).wrapping_add(10);
    }
    let base = j.move_skill(moves::HOLD_BALL) as i32;
    let r = random(m.ball_height() as i32 * 50);
    let attack = random(j.ball_control() as i32 - folego as i16 as i32 + base - r);
    let at = attack as i16;
    let e = MatchPlayer(exe::cm3_match_engine_get_opposition_challenge(m, j, j.side(), 0x10, &mut a, &mut b2, &mut nota, &mut play, &mut arriscado, 0));
    tackle_injury_with(m, j, 0x10, e.addr(), play as i16, 0, call);
    let passes = 'contest: {
        if e.is_null() {
            covered!("tackle no challenger");
            break 'contest true;
        }
        let mut kind = 0u8;
        let (mut cartao, mut grav) = (0u8, 0i8);
        if !(nota < at && random(5) != 0) {
            kind = exe::cm3_match_engine_referee_judge_tackle(m, e, j, play, -1, &mut cartao, &mut grav, &mut advantage);
            if m.live_match() != 0 && in_the_box(e, j.side() == 0)
                && (special(play) != 0 || advantage != 0 || random(e.match_temper() as i32) < -10)
                && random(3) != 0
            {
                narrate(call, event::PENALTY_CLAIM_SOUND, e.commentary_id() as u32 , (e.side() as u8) as u32 , u32::MAX);
            }
            if kind != 0 {
                if random(0x1e) == 0 && arriscado == 0 {
                    covered!("tackle only records");
                    exe::cm3_match_engine_set_pending_foul(m, play as i16 as u16, e.addr() as u32, j.addr() as u32, 0, kind, j.cell_x() as u8 , j.cell_y() as u8 , cartao, grav as u8);
                } else {
                    // the foul with a punishment
                    covered!("tackle foul punished");
                    punish_challenger_foul_injected(m, e, j, kind, cartao, grav, arriscado, advantage, play, false, &["tackle penalty", "tackle expulsao", "tackle pick_restart_taker", "tackle vantagem"], call);
                    return;
                }
            }
        }
        if kind == 0 && advantage != 0 {
            penalty = in_the_box(j, j.side() == 0) || arriscado != 0;
        }
        covered!("tackle clean contest");
        // a disputa limpa
        e.set_action((play as i16) as u16);
        e.set_tackles((e.tackles()).wrapping_add(1));
        e.set_match_rating((e.match_rating()).wrapping_sub(if exe::cm3_match_engine_get_player_position(m, e) & 0x30 != 0 && exe::cm3_match_engine_get_player_position(m, e) & 0x880 != 0 { 0x3b } else { 0x46 }));
        if at > nota {
            covered!("tackle clean pass");
            break 'contest true;
        }
        let narrated = (special(play) != 0 || advantage != 0 || random(e.match_temper() as i32) < -10)
            && in_the_box(e, e.side() == 1)
            && random(2) == 0;
        if narrated {
            covered!("tackle narrates foul in the box");
            narrate(call, foul_commentary_code(play), e.commentary_id() as u32 , (e.side() as u8) as u32 , par(j));
            let code = match random(0x32) {
                1 => 0x20ea,
                0 | 2 | 4 | 6 | 8 | 10 => 0x20eb,
                _ => 0x20e8,
            };
            narrate(call, code, u32::MAX, zero(e), u32::MAX);
        } else {
            let code = match play {
                1 => {
                    covered!("tackle save");
                    let strength = nota.wrapping_sub(at);
                    let r = save_shot_injected(e, strength, &mut |rotina, this, x| {
                        if rotina == 0x6d6f70 {
                            // the defense narrates with the fifth field whole and the sixth -1
                            call(rotina, this, [x[0], x[1], x[2], x[3], (x[4] & 0xff) | 0xff00])
                        } else {
                            call(rotina, this, x)
                        }
                    });
                    if r == 0 {
                        return;
                    }
                    0
                }
                0x13 | 0x21 | 0x2d => 0x1f62,
                0x15 | 0x2e => {
                    let r = random(6);
                    if ((r as f64 + e.jumping() as f64) + 3.0) < j.jumping() as f64 { 0x2164 } else { 0x1f5d }
                }
                0x22 | 0x2c => 0x2150,
                0x29 => 0x1f61,
                0x2a | 0x2b => 0x1f64,
                _ => 0,
            };
            if code != 0 {
                narrate(call, code, e.commentary_id() as u32 , (e.side() as u8) as u32 , par(j));
            }
        }
        call(FN_MATCH_PLAYER_TAKE_POSSESSION, e.addr(), [0; 5]);
        e.set_ball_control(nota.wrapping_sub(at).wrapping_sub(200).clamp(-200, 200));
        let mut controlled = false;
        let limit = match play {
            0x13 => 400,
            0x21 | 0x2d => 250,
            _ => 100,
        };
        if e.ball_control() < limit && m.ball_height() != ball_height::IN_THE_AIR && m.ball_height() != ball_height::HELD_BY_GOALKEEPER {
            covered!("tackle ball breaks loose");
            call(FN_CM3_MATCH_ENGINE_MOVE_BALL_TO_CELL, m.addr(), [((j.cell_x() as u8) as u32), ((j.cell_y() as u8) as u32), 1 | zero(j) << 8, 0, 0]);
            if m.restart_type() == restart::OPEN_PLAY {
                let mut k = 3;
                k -= (e.moment_work_rate() as i32 > random(10)) as i32;
                k -= (e.moment_agility() as i32 > random(10)) as i32;
                e.set_busy((random(k) as u8) as i8);
                controlled = true;
            } else if penalty {
                covered!("tackle 716c90");
                call(FN_MATCH_PLAYER_HANDLE_SUSPECTED_DIVE, j.addr(), [0; 5]);
            }
        } else {
            if (0..4).contains(&m.ball_height()) {
                m.set_ball_height(ball_height::ON_GROUND);
            }
            let (x, y) = (j.cell_x(), j.cell_y());
            if e.side() == 0 && m.ball_height() != ball_height::HELD_BY_GOALKEEPER {
                exe::match_player_set_facing_direction(e, x, y, 4, if y < 9 { y + 3 } else { 11 });
            } else {
                exe::match_player_set_facing_direction(e, x, y, 4, if y > 3 { y - 3 } else { 0 });
            }
            let minute = (m.clock() as i32 / 11) as i8;
            let (contas, draw) = if play == 0x15 { ((7, 8), 0x37) } else { ((4, 5), 0x41) };
            let average = if read_i8(e.addr() + contas.0) != 0 { ((read_u8(e.addr() + contas.1) as u32) as f64 / (read_u8(e.addr() + contas.0) as u32) as f64) as f32 } else { 0.0 };
            if minute > (random(0x14) + draw) as u8 as i8 {
                let goals = read_i8(m.addr() + (if e.side() != 0 { 0xf5bd } else { 0xf5f3 }));
                let attempts = if play == 0x15 { (e.challenges_won() as u32) > 3 && (e.key_challenges_won() as i8) != 0 } else { (e.key_tackles() as u32) > 1 };
                if goals == 0 && average as f64 > 0.725 && attempts && e.match_rating() > 0x1a5e && e.tackle_rate_narrated() == 0 {
                    covered!("tackle success average");
                    narrate(call, if play == 0x15 { event::DEFENDER_SOLID_IN_AIR } else { event::DEFENDER_SOLID_AS_A_ROCK }, e.commentary_id() as u32 , (e.side() as u8) as u32 , par(j));
                    e.set_tackle_rate_narrated((1) as i8);
                }
            }
        }
        e.set_tackles_won((e.tackles_won()).wrapping_add(1));
        let mm = e.engine();
        let t1 = if !mm.is_null() { exe::cm3_match_engine_get_player_position(mm, e) } else { 0 };
        let far = t1 & 4 == 0 && (if !mm.is_null() { exe::cm3_match_engine_get_player_position(mm, e) } else { 0 }) & 2 == 0;
        let gain: i16 = if controlled { 0x78 } else { 0xc8 };
        e.set_match_rating((e.match_rating()).wrapping_add(if far { gain << 1 } else { gain }));
        j.set_busy((((j.busy() as u8)).wrapping_add(a)) as i8);
        if controlled && random(7) == 0 {
            narrate(call, event::BALL_GOES_LOOSE, e.commentary_id() as u32 , (e.side() as u8) as u32 , u32::MAX);
        }
        return;
    };
    let _ = passes;
    // `j` passa
    if !in_the_box(j, j.side() == 0) && random(j.match_temper() as i32) < -10 {
        covered!("tackle grows");
        let p = j.confidence() as f64 * 1.0499999523162842;
        j.set_confidence(p as f32);
        let minimum = ((25 - j.staff().temperament() as i32) * 2) as f32;
        let v = if p > minimum as f64 { p } else { minimum as f64 };
        j.set_confidence(if v > 100.0 { 100.0 } else { v as f32 });
        narrate(call, event::BOO_SPECIFIC_PLAYER, u32::MAX, zero(j), u32::MAX);
    }
    let side = j.side();
    m.set_last_possession_side((side as u8) as i8);
    if side != -1 {
        let p = (m.addr() as isize + side as isize + (engine::POSSESSION_COUNTER as isize)) as *mut u8;
        *p = (*p).wrapping_add(1);
        let q = (m.addr() + engine::POSSESSION_COUNTER + (side == 0) as usize) as *mut u8;
        if (*q as i8) > 0 {
            *q = (*q).wrapping_sub(10);
        }
    }
    j.set_ball_control((j.ball_control()).wrapping_add(at.wrapping_sub(nota)).clamp(-200, 200));
    if !e.is_null() {
        e.set_busy((((e.busy() as u8)).wrapping_add(b2)) as i8);
    }
    if m.ball_height() == ball_height::HELD_BY_GOALKEEPER || (j.action() as i16) == moves::HOLD_BALL as i16 {
        return;
    }
    if strong != 0 {
        narrate(call, event::HOLD_NEAR_CORNER_FLAG, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
    } else if !e.is_null() {
        narrate(call, event::HOLD_OFF_OPPONENT, j.commentary_id() as u32 , (j.side() as u8) as u32 , (e.commentary_id() as u32) | zero(j) << 8);
    } else {
        let t = if !m.is_null() { exe::cm3_match_engine_get_player_position(m, j) } else { 0 };
        let near = (side == 1 && j.cell_y() < 3) || (side == 0 && j.cell_y() > 8);
        if t & 1 == 0 && !near && exe::cm3_match_engine_count_players_near_cell(m, side, j.cell_x(), j.cell_y(), 1) == 0 {
            narrate(call, event::WAIT_IN_SPACE, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
        } else {
            narrate(call, event::WAIT, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
        }
    }
    m.set_ball_height(ball_height::ON_GROUND);
}

/// Rust-mode dispatcher: forwards the injected calls of the tackle (commentary, fatigue, ball moves, injury...) to the
/// real game routines.
pub(crate) unsafe fn dispatch_tackle_calls(routine: usize, this: usize, a: [u32; 5]) -> u32 {
    match routine {
        // code | a7 << 16 (a7 signed), a5 | a6 << 8
        0x6d6f70 => add_match_event(this, [a[0] & 0xffff, a[1], a[2], a[3], a[4] & 0xff, (a[4] >> 8) & 0xff, (a[0] >> 16) as u8 as i8 as u32]),
        0x716e10 | 0x6e1090 => {
            let f: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(routine);
            f(this, a[0]);
        }
        0x716c90 | 0x6f0630 | 0x6e1aa0 | 0x7103e0 => {
            let f: unsafe extern "thiscall" fn(usize) = core::mem::transmute(routine);
            f(this);
        }
        0x6cd490 => {
            let f: unsafe extern "thiscall" fn(usize, u8) -> u8 = core::mem::transmute(FN_CM3_MATCH_ENGINE_BALL_OUT_OF_PLAY);
            return f(this, a[0] as u8) as u32;
        }
        0x6cd770 => {
            let f: unsafe extern "thiscall" fn(usize, i8, i8, i8, i8, u8, u8, usize) = core::mem::transmute(FN_CM3_MATCH_ENGINE_MOVE_BALL_TO_CELL);
            f(this, a[0] as i8, a[1] as i8, a[2] as u8 as i8, (a[2] >> 8) as u8 as i8, a[3] as u8, 1, a[4] as usize);
        }
        0x62ed70 => {
            let f: unsafe extern "thiscall" fn(usize, usize) -> usize = core::mem::transmute(FN_INJURY_GET_PLAYER_INJURY);
            return f(this, a[0] as usize) as u32;
        }
        0x6d0980 => {
            let f: unsafe extern "thiscall" fn(usize, u32, u32, usize, usize) = core::mem::transmute(FN_CM3_MATCH_ENGINE_INJURE_PLAYER);
            f(this, a[0], a[1], a[2] as usize, a[3] as usize);
        }
        _ => {
            let f: unsafe extern "thiscall" fn(usize, usize, i8, u32) -> u32 = core::mem::transmute(FN_TACTICS_SET_CAPTAIN_FROM_SLOT);
            return f(this, a[0] as usize, a[1] as u8 as i8, a[2]);
        }
    }
    0
}

/// Hook entry for 0x70ec80 (tackle_injected): the tackle contest on ball holder `j` (`forte` = a hard tackle): decides
/// who wins, fouls and penalties, ball deflection, stamina changes, possession and commentary.
pub(crate) unsafe extern "thiscall" fn tackle(j: usize, strong: u32) {
    tackle_injected(MatchPlayer(j), strong as u8, &mut |rotina, this, a| dispatch_tackle_calls(rotina, this, a))
}

/// Stack probe: fills 64 KB of stack below with 0xa5, so an original routine called later that reads garbage
/// is exposed.
#[inline(never)]
pub(crate) fn poison_stack() {
    let mut a = [0xa5u8; 65536];
    std::hint::black_box(&mut a);
}

/// The foul by `j` (type `t` from `exe::cm3_match_engine_referee_check_foul`, incident `codigo`) punished by the referee (`exe::cm3_match_engine_referee_decide_booking`) on the shot
/// (`shot`), identical to the stretch in `exe::match_player_try_intercept_ball`; returns whether it was a penalty.
///
/// `exe::match_player_try_intercept_ball` keeps its own inline copy: calling this function from there changes the career on 2002-01-12 without
/// changing the logic (see PENDENCIAS).
///
/// It does: 0x1fe8, card, set piece 7, penalty (5, −500 at +0x35 and, by random(the player sheet's +0x5a), an
/// adjustment of +0x17 and the performance `exe::match_player_calc_ratings`) or free kick (6), sending-off, taker (`exe::cm3_match_engine_pick_restart_taker`) and the
/// commentaries 0x21df to 0x21e2, and outside the special incidents 0x20df/0x20e0/0x20d9, the team's wear (`exe::cm3_match_engine_scale_side_anger_from_player`)
/// and fatigue.
pub(crate) unsafe fn punish_contester_foul_injected(j: MatchPlayer, mut t: u8, card: u8, grav: u8, code: i16, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) -> bool {
    let special: unsafe extern "stdcall" fn(i8) -> u8 = core::mem::transmute(FN_IS_UNDISPUTED_ACTION_CODE);
    let zero = |p: MatchPlayer| (p.side() == 0) as u32;
    let m = j.engine();
    let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, a3: u32, a4: u32, a5: u32| {
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code, m.addr() as u32, a3, a4, a5]);
    };
    let area_of = |p: MatchPlayer, lado1: bool| {
        (2..=6).contains(&p.cell_x()) && if lado1 { (10..=11).contains(&p.cell_y()) } else { (0..=1).contains(&p.cell_y()) }
    };
    let mut weight = 0f32;
    exe::cm3_match_engine_referee_decide_booking(m, j, &mut t, card as i8, grav as i8, 0, &mut weight);
    narrate(call, event::HAND_BALL, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
    let colour: i32 = match t {
        2 => 0x1ff9,
        3 => 0x1ff7,
        4 => 0x1ff8,
        6 => 0x1ff5,
        _ => {
            if grav as i8 as i32 > random(7) + 2 { 0x210a } else { -1 }
        }
    };
    let sound: u32;
    if t == 7 {
        sound = 0x1f79;
        m.set_restart_type(restart::INDIRECT_FREE_KICK);
    } else if area_of(j, j.side() == 1) {
        if colour == -1 {
            match random(4) {
                0 => narrate(call, event::PENALTY_APPEAL_TURNED_BUT_GIVEN_BY_LINESMAN, u32::MAX, zero(j), u32::MAX),
                1 => narrate(call, event::PENALTY_APPEAL_GIVEN_ALSO_BY_LINESMAN, u32::MAX, zero(j), u32::MAX),
                _ => {}
            }
        }
        sound = 0x1f7a;
        m.set_restart_type(restart::PENALTY);
        m.set_fouled_player(0);
        j.set_match_rating((j.match_rating()).wrapping_sub(500));
        if random(j.staff().pressure() as i32) == 0 {
            let r = random(10);
            if exe::match_player_adjust_morale(j, (r as u8).wrapping_neg() as i8) != 0 {
                exe::match_player_calc_ratings(j, 0);
            }
        }
    } else {
        sound = 0x1f79;
        m.set_restart_type(restart::FREE_KICK);
    }
    m.set_ball_x(((j.cell_x() as u8)) as i8);
    m.set_ball_y(((j.cell_y() as u8)) as i8);
    m.set_possession_side((zero(j) as u8) as i8);
    m.set_ball_holder(MatchPlayer((0) as usize));
    if sound == 0x1f7a {
        narrate(call, event::RESTART_PENALTY, u32::MAX, zero(j), u32::MAX);
    }
    let sent_off = matches!(t, 3..=6);
    if colour > -1 {
        if random(4) == 0 {
            let a = random(grav as i8 as i32);
            if a > random(0x14) {
                let fixture = m.r#match();
                let club = Club(read_usize(fixture + if j.side() == 0 { 0x20 } else { 0x1c }));
                let k = club.nation();
                if !k.is_null() && k.first_language() == language::ENGLISH {
                    narrate(call, event::SILENT_OFF_OFF_OFF, 0, 0, u32::MAX);
                }
            }
            narrate(call, event::REFEREE_CALLS_PLAYER_OVER, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
        }
        narrate(call, colour as u32, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
        if sent_off {
            player_left_pitch_with(m, j, 0, call);
        }
    }
    if sound != 0x1f7a {
        let c = MatchPlayer(exe::cm3_match_engine_pick_restart_taker(m, (j.side() == 0) as i8, m.restart_type(), 0));
        if c.is_null() {
            narrate(call, sound, u32::MAX, zero(j), u32::MAX);
        } else {
            if t == 7 {
                narrate(call, event::RESTART_INDIRECT_FREEKICK, c.commentary_id() as u32 , zero(j), u32::MAX);
            } else {
                narrate(call, sound, u32::MAX, zero(j), u32::MAX);
            }
            if sound == 0x1f79 {
                // the taker far from the goal he attacks (side 1: row < 4; side 0: > 7)
                let far = (c.side() == 1 && c.cell_y() < 4) || (c.side() == 0 && c.cell_y() > 7);
                if t == 7 {
                    if far && !area_of(c, j.side() == 1) {
                        narrate(call, event::FREE_KICK_CHANCE_INDIRECT, c.commentary_id() as u32 , zero(j), u32::MAX);
                    }
                } else if far {
                    narrate(call, if (2..=6).contains(&j.cell_x()) { event::FREE_KICK_CHANCE_CENTRAL } else { event::FREE_KICK_CHANCE_WIDE }, c.commentary_id() as u32 , zero(j), u32::MAX);
                }
            }
        }
    }
    if special(code as i8) == 0 {
        if random(9) == 0 {
            narrate(call, event::HARSH_DECISION, u32::MAX, (j.side() as u8) as u32 , u32::MAX);
            if random(3) == 0 {
                narrate(call, event::REFEREES_A_WANKER, u32::MAX, (j.side() as u8) as u32 , u32::MAX);
            }
            if (sent_off || sound == 0x1f7a) && random(2) == 0 {
                narrate(call, event::TEAM_ARGUES_WITH_REFEREE, u32::MAX, (j.side() as u8) as u32 , u32::MAX);
            }
        }
        exe::cm3_match_engine_scale_side_anger_from_player(m, j, weight);
        call(FN_MATCH_PLAYER_REACT_TO_FOUL_DECISION, j.addr(), [0; 5]);
    }
    sound == 0x1f7a
}

/// Player `j` contests the incoming ball with `forca` (move `tipo` 0..5, height `p4`): `0x6f5c30` (ret 0x10,
/// `match_pl.cpp`) with the calls that touch things outside the engine injected. Returns 1 if the play resolved on him
/// (he controlled it, was fouled, the ball broke loose), 0 if not.
///
/// Injected: `0x6d6f70` narrates, `0x716e10` tires, `0x6cd770` the ball breaks loose, `0x6f0630` control; and those
/// inside the leaving-the-pitch path.
///
/// The taker (`+0xf576`) does not contest; on the side without the ball, with `+0x10d` × 2 < random draw(6) and the row
/// outside the limit (`0x6cb930`), neither. The attack is random draw(2000 − `+0xa5` × 40) for the goalkeeper in his
/// own area, otherwise by type (500, 600, 700, 1000, 1800; type 5 is random draw(500000) + 200 and becomes 4); with
/// `p4` < 1.5 types 4 and 5 do not contest; with height, attack × (`+0x8eaa` + 1) / (`p4` + 1).
///
/// With the ball on his own side (`+0x8eab`) and random draw(attack + 100) == 0: 0x1f5e, −300 in `+0x4782` and the ball
/// breaks loose. Otherwise the move and the attribute: in his own area the goalkeeper (or, outside the area and by
/// random draw, the header 0x25 with `+0x164`) chooses between control (1, `+0x11c`), 0x15 (`+0x144`), 0x24 (`+0x162`)
/// and 0x29 (`+0x16c`); the score is random draw(attribute) − `forca` / 2 − attack: below −100 he only gains random
/// draw(2) in `+0x2b`; below 150 nothing.
///
/// The referee looks at the foul (`0x6cfca0`): 1 in 10 records it (`0x6bb9a0`), otherwise punishes (`0x6cfd10`) with
/// 0x1fe8, card, set piece 7, penalty (5, −500 in `+0x35` and, by random draw(`+0x5a` of the player sheet), adjustment
/// of `+0x17` and performance `0x6eecb0`) or foul (6), sending-off, taker (`0x6ceb90`) and the narrations 0x21df to
/// 0x21e2, and outside the special moves 0x20df/0x20e0/0x20d9, the team's wear (`0x6bb8d0`) and the fatigue.
///
/// Without punishment: the limit is 1500 − `p4`^2 × 100 + `+0x8eaa` × 100 (minimum 160); with the score within it, `p4`
/// >= 1 and above `+0x8eaa` + 1, the player controls the ball (`+0x2b`, 0x1fe2 for the goalkeeper in the area or
/// 0x1f5f, `0x6f0630`, marks the move, 0x21cd/0x21ce by the success average); otherwise he loses it (0x20d4 for the
/// goalkeeper in the area, or 0x213e/0x1f71) and the ball breaks loose (`0x6cd770`). With `conta`, +1 in `+0x12` and
/// stamina (`+0x1c` or +10).
pub(crate) unsafe fn contest_ball_injected(j: MatchPlayer, strength: i16, kind_in: i8, p4: f32, count: u8, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) -> u8 {
    let special: unsafe extern "stdcall" fn(i8) -> u8 = core::mem::transmute(FN_IS_UNDISPUTED_ACTION_CODE);
    let zero = |p: MatchPlayer| (p.side() == 0) as u32;
    let m = j.engine();
    let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, a3: u32, a4: u32, a5: u32| {
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code, m.addr() as u32, a3, a4, a5]);
    };
    // in the area that `p`’s side defends (side 1: rows 10-11; the others: 0-1), columns 2 to 6
    let area_of = |p: MatchPlayer, lado1: bool| {
        (2..=6).contains(&p.cell_x()) && if lado1 { (10..=11).contains(&p.cell_y()) } else { (0..=1).contains(&p.cell_y()) }
    };
    let in_the_box = || area_of(j, j.side() == 1);
    if m.passer() == j.addr() {
        return 0;
    }
    if m.possession_side() != j.side() {
        let c = j.moment_work_rate() as i32;
        if c * 2 < random(6) && exe::is_in_attacking_third((j.side() == 0) as u8, j.cell_y()) == 0 {
            return 0;
        }
    }
    let mut kind = kind_in;
    let mut attack: i32 = if exe::cm3_match_engine_get_player_position(m, j) == 1 && in_the_box() {
        covered!("respond goalkeeper in the box");
        random(ftol_x87(2000.0 - j.handling() as f64 * 40.0))
    } else {
        match kind {
            0 => random(500),
            1 => random(600),
            2 => random(700),
            3 => random(1000),
            4 => random(0x708),
            5 => {
                covered!("respond type 5");
                kind = 4;
                random(500000) + 200
            }
            _ => {
                // simplification: the original routine shows the “Error” box (version, file, line 0x17e2); type
                // outside 0..5 does not happen in the game
                write_u32(G_MOUSE_LEFT_BUTTON_DOWN, 0);
                return 0;
            }
        }
    };
    if (p4 as f64) < 1.5 && kind >= 4 {
        return 0;
    }
    let st = p4 as f64 + 1.0;
    if st > 0.0 {
        attack = ftol_x87(((m.ball_roll() as i32 + 1) * attack as i16 as i32) as f64 / st);
    }
    let espirra = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, inside: u32, shooter: usize| {
        let r = random(m.ball_roll() as i32);
        call(FN_CM3_MATCH_ENGINE_MOVE_BALL_TO_CELL, m.addr(), [((j.cell_x() as u8) as u32), ((j.cell_y() as u8) as u32), (r.wrapping_add(1) as u8 as u32) | ((j.side() as u8) as u32) << 8, inside, shooter as u32]);
    };
    if m.last_possession_side() == j.side() {
        if random(attack as i16 as i32 + 100) != 0 {
            return 0;
        }
        covered!("respond ball on own side");
        narrate(call, event::SCATTER_INTERCEPT, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
        m.set_momentum_a((m.momentum_a()).wrapping_sub(300));
        espirra(call, 0, j.addr());
        return 1;
    }
    // the play and the attribute that contests it
    let em_area = in_the_box();
    let choose = |kind: i8| -> (i16, i16) {
        if kind == 4 {
            if exe::cm3_match_engine_get_player_position(m, j) == 1 { (j.move_skill(moves::GOALKEEPER_CATCH), 1) } else { (j.move_skill(moves::JUMP_FOR_BALL), 0x15) }
        } else if exe::cm3_match_engine_get_player_position(m, j) != 1 {
            (j.move_skill(moves::INTERCEPT), 0x24)
        } else if kind == 3 && random(4) != 0 {
            (j.move_skill(moves::GOALKEEPER_CATCH), 1)
        } else {
            (j.move_skill(moves::GOALKEEPER_SMOTHER), 0x29)
        }
    };
    let (value, code) = if em_area && exe::cm3_match_engine_get_player_position(m, j) == 1 {
        choose(kind)
    } else {
        let ficha5c = j.staff().sportsmanship() as i32;
        if random(em_area as i32 * 500 + 100 + ficha5c * 200) != 0 { choose(kind) } else { (j.move_skill(moves::HANDBALL), 0x25) }
    };
    let v = random(value as i32);
    let rating = (v - strength as i32 / 2 - attack) as i16;
    if rating < -100 {
        covered!("respond very low rating");
        j.set_busy((((j.busy() as u8)).wrapping_add(random(2) as u8)) as i8);
        return 0;
    }
    if rating < 0x96 {
        return 0;
    }
    let (mut cartao, mut grav) = (0u8, 0u8);
    let mut t = exe::cm3_match_engine_referee_check_foul(m, j, code as u16, &mut cartao, &mut grav);
    if t != 0 {
        if random(10) == 0 {
            covered!("respond foul recorded");
            exe::cm3_match_engine_set_pending_foul(m, code as u16, j.addr() as u32, 0, 0, t, j.cell_x() as u8 , j.cell_y() as u8 , cartao, grav);
        } else {
            // the foul with a punishment
            covered!("respond foul punished");
            let mut weight = 0f32;
            exe::cm3_match_engine_referee_decide_booking(m, j, &mut t, cartao as i8, grav as i8, 0, &mut weight);
            narrate(call, event::HAND_BALL, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
            let colour: i32 = match t {
                2 => 0x1ff9,
                3 => 0x1ff7,
                4 => 0x1ff8,
                6 => 0x1ff5,
                _ => {
                    if grav as i8 as i32 > random(7) + 2 { 0x210a } else { -1 }
                }
            };
            let sound: u32;
            if t == 7 {
                sound = 0x1f79;
                m.set_restart_type(restart::INDIRECT_FREE_KICK);
            } else if in_the_box() {
                if colour == -1 {
                    match random(4) {
                        0 => narrate(call, event::PENALTY_APPEAL_TURNED_BUT_GIVEN_BY_LINESMAN, u32::MAX, zero(j), u32::MAX),
                        1 => narrate(call, event::PENALTY_APPEAL_GIVEN_ALSO_BY_LINESMAN, u32::MAX, zero(j), u32::MAX),
                        _ => {}
                    }
                }
                covered!("respond penalty");
                sound = 0x1f7a;
                m.set_restart_type(restart::PENALTY);
                m.set_fouled_player(0);
                j.set_match_rating((j.match_rating()).wrapping_sub(500));
                if random(j.staff().pressure() as i32) == 0 {
                    let r = random(10);
                    if exe::match_player_adjust_morale(j, (r as u8).wrapping_neg() as i8) != 0 {
                        exe::match_player_calc_ratings(j, 0);
                    }
                }
            } else {
                sound = 0x1f79;
                m.set_restart_type(restart::FREE_KICK);
            }
            m.set_ball_x(((j.cell_x() as u8)) as i8);
            m.set_ball_y(((j.cell_y() as u8)) as i8);
            m.set_possession_side((zero(j) as u8) as i8);
            m.set_ball_holder(MatchPlayer((0) as usize));
            if sound == 0x1f7a {
                narrate(call, event::RESTART_PENALTY, u32::MAX, zero(j), u32::MAX);
            }
            let sent_off = matches!(t, 3..=6);
            if colour > -1 {
                if random(4) == 0 {
                    let a = random(grav as i8 as i32);
                    if a > random(0x14) {
                        let fixture = m.r#match();
                        let club = Club(read_usize(fixture + if j.side() == 0 { 0x20 } else { 0x1c }));
                        let k = club.nation();
                        if !k.is_null() && k.first_language() == language::ENGLISH {
                            narrate(call, event::SILENT_OFF_OFF_OFF, 0, 0, u32::MAX);
                        }
                    }
                    narrate(call, event::REFEREE_CALLS_PLAYER_OVER, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
                }
                narrate(call, colour as u32, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
                if sent_off {
                    player_left_pitch_with(m, j, 0, call);
                }
            }
            if sound != 0x1f7a {
                let c = exe::cm3_match_engine_pick_restart_taker(m, (j.side() == 0) as i8, m.restart_type(), 0);
                if c == 0 {
                    narrate(call, sound, u32::MAX, zero(j), u32::MAX);
                } else {
                    if t == 7 {
                        narrate(call, event::RESTART_INDIRECT_FREEKICK, read_u8(c + match_player::COMMENTARY_ID) as u32 , zero(j), u32::MAX);
                    } else {
                        narrate(call, sound, u32::MAX, zero(j), u32::MAX);
                    }
                    if sound == 0x1f79 {
                        // the taker far from the goal he attacks (side 1: row < 4; side 0: > 7)
                        let far = (read_i8(c + match_player::SIDE) == 1 && read_i8(c + match_player::CELL_Y) < 4) || (read_i8(c + match_player::SIDE) == 0 && read_i8(c + match_player::CELL_Y) > 7);
                        if t == 7 {
                            if far && !area_of(MatchPlayer(c), j.side() == 1) {
                                narrate(call, event::FREE_KICK_CHANCE_INDIRECT, read_u8(c + match_player::COMMENTARY_ID) as u32 , zero(j), u32::MAX);
                            }
                        } else if far {
                            narrate(call, if (2..=6).contains(&j.cell_x()) { event::FREE_KICK_CHANCE_CENTRAL } else { event::FREE_KICK_CHANCE_WIDE }, read_u8(c + match_player::COMMENTARY_ID) as u32 , zero(j), u32::MAX);
                        }
                    }
                }
            }
            if special(code as i8) == 0 {
                if random(9) == 0 {
                    narrate(call, event::HARSH_DECISION, u32::MAX, (j.side() as u8) as u32 , u32::MAX);
                    if random(3) == 0 {
                        narrate(call, event::REFEREES_A_WANKER, u32::MAX, (j.side() as u8) as u32 , u32::MAX);
                    }
                    if (sent_off || sound == 0x1f7a) && random(2) == 0 {
                        narrate(call, event::TEAM_ARGUES_WITH_REFEREE, u32::MAX, (j.side() as u8) as u32 , u32::MAX);
                    }
                }
                exe::cm3_match_engine_scale_side_anger_from_player(m, j, weight);
                call(FN_MATCH_PLAYER_REACT_TO_FOUL_DECISION, j.addr(), [0; 5]);
            }
            return 1;
        }
    }
    let p = p4 as f64;
    let mut lim = ftol_x87((1500.0 - p * p * 100.0) + (m.ball_roll() as i32 * 100) as f64) as i16;
    if lim < 0xa0 {
        lim = 0xa0;
    }
    if !(rating < lim) && !(p < 1.0) && ((m.ball_roll() as i32 + 1) as f64) < p {
        // dominou
        covered!("respond controlled");
        if count != 0 {
            j.set_balls_contested((j.balls_contested()).wrapping_add(1));
            j.set_match_rating((j.match_rating()).wrapping_add(0x1c));
        }
        j.set_busy((((j.busy() as u8)).wrapping_add(1)) as i8);
        if exe::cm3_match_engine_get_player_position(m, j) == 1 && in_the_box() {
            narrate(call, event::GOALIE_CATCH_BALL, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
        } else if m.ball_height() < 4 {
            narrate(call, event::GOOD_INTERCEPT, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
        }
        call(FN_MATCH_PLAYER_TAKE_POSSESSION, j.addr(), [0; 5]);
        j.set_action((code) as u16);
        let minute = (m.clock() as i32 / 11) as i8;
        let (contas, draw) = if code == 0x15 { ((7, 8), 0x37) } else { ((4, 5), 0x41) };
        let average = if read_i8(j.addr() + contas.0) != 0 { ((read_u8(j.addr() + contas.1) as u32) as f64 / (read_u8(j.addr() + contas.0) as u32) as f64) as f32 } else { 0.0 };
        if minute > (random(0x14) + draw) as u8 as i8 {
            let goals = read_i8(m.addr() + (if j.side() != 0 { 0xf5bd } else { 0xf5f3 }));
            let attempts = if code == 0x15 { (j.challenges_won() as u32) > 3 && (j.key_challenges_won() as i8) != 0 } else { (j.key_tackles() as u32) > 1 };
            if goals == 0 && average as f64 > 0.725 && attempts && j.match_rating() > 0x1a5e && j.tackle_rate_narrated() == 0 {
                covered!("respond success average");
                narrate(call, if code == 0x15 { event::DEFENDER_SOLID_IN_AIR } else { event::DEFENDER_SOLID_AS_A_ROCK }, j.commentary_id() as u32 , (j.side() as u8) as u32 , (j.commentary_id() as u32) | ((j.side() as u8) as u32) << 8);
                j.set_tackle_rate_narrated((1) as i8);
            }
        }
        return 1;
    }
    // perdeu: a bola espirra
    if count != 0 {
        j.set_balls_contested((j.balls_contested()).wrapping_add(1));
        j.set_match_rating((j.match_rating()).wrapping_add(10));
    }
    let (inside, shooter) = if exe::cm3_match_engine_get_player_position(m, j) == 1 && in_the_box() {
        covered!("respond goalkeeper lost");
        narrate(call, event::KEEPER_PUNCHES_BALL_AWAY, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
        m.set_momentum_a((m.momentum_a()).wrapping_sub(300));
        if random(10) != 0 {
            (1, 0)
        } else if random(200) != 0 {
            (0, 0)
        } else {
            (0, j.addr())
        }
    } else {
        covered!("respond lost");
        narrate(call, if kind <= 2 { event::SEMI_INTERCEPT } else { event::HEAD_IT }, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
        m.set_momentum_a((m.momentum_a()).wrapping_sub(300));
        (0, j.addr())
    };
    espirra(call, inside, shooter);
    j.set_busy((((j.busy() as u8)).wrapping_add(random(2) as u8)) as i8);
    j.set_action((code) as u16);
    1
}

/// The match player contests the ball (tackle, interception or challenge with strength `forca`): may lead to a foul and
/// its punishment, winning the ball or losing it; thin wrapper over contest_ball_injected with the real calls. Returns
/// its result.
pub(crate) unsafe extern "thiscall" fn respond(j: usize, strength: u32, kind: u32, p4: u32, count: u32) -> u8 {
    contest_ball_injected(MatchPlayer(j), strength as i16, kind as i8, f32::from_bits(p4), count as u8, &mut |rotina, this, a| dispatch_tackle_calls(rotina, this, a))
}

/// { `shot` } (ret 0xc, match_pl.cpp, called only by `engine_loop`) with the calls that touch things outside the match
/// engine injected (0x6d6f70 commentates, 0x716e10 tires, `take_ball` ball control, `exe::cm3_match_engine_move_ball_to_cell` the ball deflects, 0x716c90,
/// `decide_player` the next action; and those inside the injury, the save and leaving the pitch): player `j` shoots with
/// `forca` aiming at (x, y) (x = −1: the set piece `engine::BALL_X`/`engine::BALL_Y`).
///
/// The chance by distance to goal (side 0 from table 0xa15e44, side 1 via `exe::match_player_distance_to_cell`); stamina (random draw((10000 −
/// +0x4d)^2 / 50000)); the angle of the direction (+0x19a) against `engine::BALL_DIRECTION` weighted by the action (`engine::BALL_HEIGHT`); the
/// strength loses 20 × (`engine::BALL_ROLL` − 1)^3 (and more from the engine's byte 1). With an angle up to 90 the player turns
/// (`exe::match_player_set_facing_direction`) towards goal (by +0x10c × +0x105, chance below 2 or `exe::cm3_match_engine_is_path_ahead_clear`) or towards the target.
///
/// The action and the attribute: the header 0x25 (+0x164), or by `engine::BALL_HEIGHT`: 4+ outside the attacking area with strength
/// and a clear path (`exe::cm3_match_engine_is_clear_ahead_of_cell`) 0xc ((+0x10c − 20) × 10 + +0x132, `engine::BALL_HEIGHT` becomes 2), otherwise 0x2e (+0x176) or 0x15
/// (+0x144) by +0x1a2 and +0xff against +0x24; 2 and 3: 0x3b (+0x190) near goal (`exe::match_player_is_cell_in_view`, chance below 1.41 and random
/// draws), otherwise 0xc (+0x132); the others 0xd (+0x134). The rating is random draw(attribute) − random draw(stamina)
/// − random draw(angle) + random draw(strength); `exe::match_player_drain_stamina` tires.
///
/// The referee looks at the shooter's foul (`exe::cm3_match_engine_referee_check_foul`): by random draw(chance × 5 + 2) it is only recorded (`exe::cm3_match_engine_set_pending_foul`),
/// otherwise punished as in `exe::match_player_try_intercept_ball`. The challenger comes from `exe::cm3_match_engine_get_opposition_challenge` (injury 0x6cfe10 right away); he (rating >=
/// the shot's, or 1 in 5) and the shooter (shot rating higher, or 1 in 5) may commit a foul (`exe::cm3_match_engine_referee_judge_tackle`: recorded 1 in 30
/// / 1 in 10 or punished, the challenger's as in the 50-50 and with the +0x17 adjustment on a penalty).
///
/// With the challenger's rating, he keeps the ball: foul commentated in the area, goalkeeper save (0x70d430) or the
/// action's commentary, `take_ball`, +0x19c, the ball deflects below the action's limit, counts and stamina (+0x35,
/// 0x21cd/0x21ce, +0x17) and 1 in 7 0x1f41. Otherwise the shot goes on: `take_ball`, `engine::MOMENTUM_A`/`engine::MOMENTUM_B` lose rating × 2/11;
/// with a header (`engine::BALL_HEIGHT` 4) 0x2164/0x21cb/0x214f/0x1f5d, counts and `decide_player`; otherwise 0x216e (on 0xc) or the
/// long-range shot commentaries (0x21cc, 0x21db, 0x21dc, 0x1f47), +0x19c gains rating − the challenger's − 200 (±200)
/// and by random draw(+0x19c) against random draw(200) `decide_player` (with +0x1a7 and +100 possession).
///
/// Outside the attacking area, random draw(+0x31) < −10 makes the player grow in confidence (0x211d).
pub(crate) unsafe fn shoot_injected(j: MatchPlayer, strength_in: i16, x_in: i8, y_in: i8, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let special: unsafe extern "stdcall" fn(i8) -> u8 = core::mem::transmute(FN_IS_UNDISPUTED_ACTION_CODE);
    let zero = |p: MatchPlayer| (p.side() == 0) as u32;
    let par = |p: MatchPlayer| (p.commentary_id() as u32) | ((p.side() as u8) as u32) << 8;
    let more = |p: *mut i16, v: i16| *p = (*p).wrapping_add(v);
    let um = |p: *mut u8| *p = (*p).wrapping_add(1);
    let m = j.engine();
    let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, a3: u32, a4: u32, a5: u32| {
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code, m.addr() as u32, a3, a4, a5]);
    };
    // in columns 2 to 6, rows 10-11 (`lado1`) or 0-1
    let area_of = |p: MatchPlayer, lado1: bool| {
        (2..=6).contains(&p.cell_x()) && if lado1 { (10..=11).contains(&p.cell_y()) } else { (0..=1).contains(&p.cell_y()) }
    };
    // the challenger far from his goal by the table and behind the wide player, or the shooter unable to shoot
    let count_shot = |e: MatchPlayer| {
        let dy = e.cell_y() as i32 - if e.side() != 0 { 11 } else { 0 };
        !(distance_table_cell_yx(dy, e.cell_x() as i32 - 4) as f64 > 1.0 && exe::cm3_match_engine_is_behind_own_back_line(e.engine(), e) == 0) && can_shoot_from_here(j)
    };
    let (jx, jy) = (j.cell_x(), j.cell_y());
    let chance = if j.side() == 0 { distance_table_cell_yx(jy as i32 - 11, jx as i32 - 4) } else { exe::match_player_distance_to_cell(j, 4, 0) };
    let mut kind = m.ball_height();
    let (x, y) = if x_in == -1 { (m.ball_x(), m.ball_y()) } else { (x_in, y_in) };
    let d = 10000 - ftol_x87(j.stamina() as f64) as i16 as i32;
    let folego = random(d.wrapping_mul(d) / 50000);
    let mut ang = (j.facing() as i32 - (m.ball_direction() as i16) as i32).abs();
    if ang as i16 > 0xb4 {
        ang = 0x168 - ang;
    }
    let q = (((0xb4 - ang) * 2) as i16 as i32) / ((5 - kind as i32).max(1) as i16 as i32);
    let angle = if (ang as i16) < 0x5a { (11 - ang as i16 as i32 / 10) * q } else { q * 2 };
    let c = ((m.ball_roll() as u8)).wrapping_sub(1) as i8 as i16;
    let mut strength = strength_in.wrapping_sub(c.wrapping_mul(c).wrapping_mul(c).wrapping_mul(20));
    if c != 0 {
        match read_i8(m.addr() + 1) {
            2 => strength = strength.wrapping_sub(((random(3) + 1) as i16).wrapping_mul(c)),
            0x20 => strength = strength.wrapping_sub(((random(8) + 3) as i16).wrapping_mul(c)),
            _ => {}
        }
    }
    let owner = m.set_piece_taker();
    // turns towards goal or towards the target
    if (ang as i16) <= 0x5a {
        let r = random(200);
        let to_goal = j.moment_agility() as i32 * j.moment_anticipation() as i32 > r || (chance as f64) < 2.0 || exe::cm3_match_engine_is_path_ahead_clear(m, j, 0) != 0;
        if to_goal {
            if j.side() == 0 {
                exe::match_player_set_facing_direction(j, jx, jy, 4, if jy < 9 { jy + 3 } else { 11 });
            } else {
                exe::match_player_set_facing_direction(j, jx, jy, 4, if jy > 3 { jy - 3 } else { 0 });
            }
        } else if m.ball_height() < 4 {
            exe::match_player_set_facing_direction(j, jx, jy, x, y);
        }
    }
    // the move and the attribute
    let mut doze = false;
    let in_own = area_of(j, j.side() == 1);
    let handball = !(in_own && exe::cm3_match_engine_get_player_position(m, j) == 1)
        && random(in_own as i32 * 500 + 100 + j.staff().sportsmanship() as i32 * 200) == 0;
    let (attr, play): (i16, i8) = if handball {
        covered!("shot handball");
        (j.move_skill(moves::HANDBALL), 0x25)
    } else if kind >= 4 {
        if !area_of(j, j.side() == 0)
            && strength as i32 > (20 - j.moment_agility() as i32) * 7
            && exe::cm3_match_engine_is_clear_ahead_of_cell(m, j.side(), jx, jy) != 0
        {
            covered!("shot 0xc from distance");
            doze = true;
            m.set_ball_height(ball_height::MID_HEIGHT);
            kind = m.ball_height();
            ((j.moment_agility() as i16 - 20).wrapping_mul(10).wrapping_add(j.move_skill(moves::HIGH_KICK)), 0xc)
        } else {
            let v = ftol_x87(((j.confidence() as f64 * read_f64(rdata::F64_0_01) + 0.75) * j.anger() as f64 + 5.0) * 0.5) as i8;
            let r1 = random(j.yellow_cards() as i32 * 80 + in_own as i32 * 1500 + 0x46);
            if random(v as i32) > r1 { (j.move_skill(moves::PUSH), 0x2e) } else { (j.move_skill(moves::JUMP_FOR_BALL), 0x15) }
        }
    } else if kind != 3 && kind != 2 {
        (j.move_skill(moves::GROUND_KICK), 0xd)
    } else {
        let ok = can_shoot_from_here(j)
            && (chance as f64) < 1.41
            && {
                let r1 = random(j.move_skill(moves::HIGH_KICK) as i32);
                random(j.move_skill(moves::DIVING_HEADER) as i32) > r1
            }
            && random(ftol_x87(j.finishing() as f64)) >= random(5);
        if ok {
            covered!("shot 0x3b");
            (j.move_skill(moves::DIVING_HEADER), 0x3b)
        } else {
            (j.move_skill(moves::HIGH_KICK), 0xc)
        }
    };
    let s1 = random(attr as i32);
    let s2 = random(folego as i16 as i32);
    let s3 = random(angle as i16 as i32);
    let rating_shot = (s1 - s2 - s3 + random(strength as i32)) as i16;
    exe::match_player_drain_stamina(j, -1.0, play as i16);
    // the shooter’s foul
    let (mut cartao, mut grav) = (0u8, 0u8);
    let t = exe::cm3_match_engine_referee_check_foul(m, j, play as i16 as u16, &mut cartao, &mut grav);
    if t != 0 {
        if random(ftol_x87(chance as f64 * 5.0 + 2.0)) == 0 {
            covered!("shot foul recorded");
            exe::cm3_match_engine_set_pending_foul(m, play as i16 as u16, j.addr() as u32, 0, 0, t, j.cell_x() as u8 , j.cell_y() as u8 , cartao, grav);
        } else {
            covered!("shot foul punished");
            punish_contester_foul_injected(j, t, cartao, grav, play as i16, call);
            more((j.addr() + match_player::MATCH_RATING) as *mut i16 , -0x19);
            return;
        }
    }
    // o desafiante
    m.set_ball_holder(j);
    let (mut a, mut b2, mut nota, mut ld, mut arriscado) = (0u8, 0u8, 0i16, 0i8, 0i8);
    let e = exe::cm3_match_engine_get_opposition_challenge(m, j, j.side(), play, &mut a, &mut b2, &mut nota, &mut ld, &mut arriscado, 0);
    tackle_injury_with(m, j, play as i16, e, ld as i16, 0, call);
    m.set_ball_holder(MatchPlayer(0));
    let gr = &mut grav as *mut u8 as *mut i8;
    'contest: {
        if e == 0 {
            covered!("shot no challenger");
            break 'contest;
        }
        let mut advantage = 0u8;
        let mut checar_chutador = true;
        // the challenger’s foul
        if nota >= rating_shot || random(5) == 0 {
            let td = exe::cm3_match_engine_referee_judge_tackle(m, e, j, ld, -1, &mut cartao, gr, &mut advantage);
            if m.live_match() != 0 && area_of(MatchPlayer(e), j.side() == 0)
                && (special(ld) != 0 || advantage != 0 || random(read_i16(e + match_player::MATCH_TEMPER) as i32) < -10)
                && random(3) != 0
            {
                narrate(call, event::PENALTY_CLAIM_SOUND, read_u8(e + match_player::COMMENTARY_ID) as u32 , read_u8(e + match_player::SIDE) as u32 , u32::MAX);
            }
            if td != 0 {
                if random(0x1e) == 0 && arriscado == 0 {
                    covered!("shot challenger recorded");
                    exe::cm3_match_engine_set_pending_foul(m, ld as i16 as u16, e as u32, j.addr() as u32, 0, td, j.cell_x() as u8 , j.cell_y() as u8 , cartao, grav);
                    checar_chutador = false;
                } else {
                    covered!("shot challenger punished");
                    punish_challenger_foul_injected(m, MatchPlayer(e), j, td, cartao, grav as i8, arriscado, advantage, ld, true, &["shot penalty do desafiante", "shot expulsao do desafiante", "shot pick_restart_taker do desafiante", "shot vantagem do desafiante"], call);
                    return;
                }
            }
        }
        // the taker’s foul on the challenger
        if checar_chutador && (rating_shot > nota || random(5) == 0) {
            let mut tj = exe::cm3_match_engine_referee_judge_tackle(m, j, e, play, -1, &mut cartao, gr, &mut advantage);
            if m.live_match() != 0 && area_of(j, j.side() == 1)
                && (special(play) != 0 || advantage != 0 || random(read_i16(e + match_player::MATCH_TEMPER) as i32) < -10)
                && random(3) != 0
            {
                narrate(call, event::PENALTY_CLAIM_SOUND, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
            }
            if tj != 0 {
                if random(10) == 0 {
                    covered!("shot shooter recorded");
                    exe::cm3_match_engine_set_pending_foul(m, play as i16 as u16, j.addr() as u32, e as u32, 0, tj, j.cell_x() as u8 , j.cell_y() as u8 , cartao, grav);
                } else {
                    covered!("shot shooter punished");
                    let mut weight = 0f32;
                    exe::cm3_match_engine_referee_decide_foul_punishment(m, j, e, &mut tj, cartao as i8, grav as i8, 0, &mut weight, advantage);
                    narrate(call, if play == 0x38 { event::FOUL_PUSH_OPPONENT } else { foul_commentary_code(play) }, j.commentary_id() as u32 , (j.side() as u8) as u32 , par(MatchPlayer(e)));
                    let colour: i32 = match tj {
                        2 => 0x1ff9,
                        3 => 0x1ff7,
                        4 => 0x1ff8,
                        5 => 0x1ff6,
                        _ => {
                            if grav as i8 as i32 > random(7) + 2 { 0x210a } else { -1 }
                        }
                    };
                    let sound: u32;
                    if tj == 7 {
                        sound = 0x1f79;
                        m.set_restart_type(restart::INDIRECT_FREE_KICK);
                    } else if area_of(j, j.side() == 1) {
                        if colour == -1 {
                            match random(4) {
                                0 => narrate(call, event::PENALTY_APPEAL_TURNED_BUT_GIVEN_BY_LINESMAN, u32::MAX, zero(j), u32::MAX),
                                1 => narrate(call, event::PENALTY_APPEAL_GIVEN_ALSO_BY_LINESMAN, u32::MAX, zero(j), u32::MAX),
                                _ => {}
                            }
                        }
                        covered!("shot shooter penalty");
                        sound = 0x1f7a;
                        m.set_restart_type(restart::PENALTY);
                        m.set_fouled_player(e);
                        more((j.addr() + match_player::MATCH_RATING) as *mut i16 , -500);
                        if random(j.staff().pressure() as i32) == 0 {
                            let r = random(10);
                            if exe::match_player_adjust_morale(j, (r as u8).wrapping_neg() as i8) != 0 {
                                exe::match_player_calc_ratings(j, 0);
                            }
                        }
                    } else {
                        sound = 0x1f79;
                        m.set_restart_type(restart::FREE_KICK);
                    }
                    m.set_ball_x(((j.cell_x() as u8)) as i8);
                    m.set_ball_y(((j.cell_y() as u8)) as i8);
                    m.set_possession_side((zero(j) as u8) as i8);
                    m.set_ball_holder(MatchPlayer((0) as usize));
                    if sound == 0x1f7a {
                        narrate(call, event::RESTART_PENALTY, u32::MAX, zero(j), u32::MAX);
                    }
                    let sent_off = matches!(tj, 3..=6);
                    if colour > -1 {
                        if random(4) == 0 {
                            let g = random(grav as i8 as i32);
                            if g > random(0x14) {
                                let fixture = m.r#match();
                                let club = Club(read_usize(fixture + if j.side() == 0 { 0x20 } else { 0x1c }));
                                let k = club.nation().addr();
                                if k != 0 && read_i8(k + nation::FIRST_LANGUAGE) == 8 {
                                    narrate(call, event::SILENT_OFF_OFF_OFF, 0, 0, u32::MAX);
                                }
                            }
                            narrate(call, event::REFEREE_CALLS_PLAYER_OVER, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
                        }
                        narrate(call, colour as u32, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
                        if sent_off {
                            covered!("shot shooter sent off");
                            player_left_pitch_with(m, j, 0, call);
                        }
                    }
                    if sound != 0x1f7a {
                        let cb = MatchPlayer(exe::cm3_match_engine_pick_restart_taker(m, zero(j) as i8, m.restart_type(), 0));
                        if cb.is_null() {
                            narrate(call, sound, u32::MAX, zero(j), u32::MAX);
                        } else {
                            if tj == 7 {
                                narrate(call, event::RESTART_INDIRECT_FREEKICK, cb.commentary_id() as u32 , zero(j), u32::MAX);
                            } else {
                                narrate(call, sound, u32::MAX, zero(j), u32::MAX);
                            }
                            if sound == 0x1f79 && advantage == 0 {
                                // the taker far from the goal he attacks (side 1: row < 4; side 0: > 7)
                                let far = (cb.side() == 1 && cb.cell_y() < 4) || (cb.side() == 0 && cb.cell_y() > 7);
                                if tj == 7 {
                                    if far && !area_of(cb, j.side() == 1) {
                                        narrate(call, event::FREE_KICK_CHANCE_INDIRECT, cb.commentary_id() as u32 , zero(j), u32::MAX);
                                    }
                                } else if far {
                                    narrate(call, if (2..=6).contains(&j.cell_x()) { event::FREE_KICK_CHANCE_CENTRAL } else { event::FREE_KICK_CHANCE_WIDE }, cb.commentary_id() as u32 , zero(j), u32::MAX);
                                }
                            }
                        }
                    }
                    if special(play) == 0 {
                        let extra = sent_off || sound == 0x1f7a;
                        if advantage != 0 {
                            covered!("shot shooter advantage");
                            narrate(call, event::LOOKED_LIKE_A_DIVE, read_u8(e + match_player::COMMENTARY_ID) as u32 , zero(j), u32::MAX);
                            if matches!(tj, 4..=6) {
                                write_u8(e + match_player::SENT_OFF, 1);
                            }
                            if extra && random(3) != 0 {
                                narrate(call, event::TEAM_ARGUES_WITH_REFEREE, u32::MAX, (j.side() as u8) as u32 , u32::MAX);
                            }
                        } else if random(9) == 0 {
                            narrate(call, event::HARSH_DECISION, u32::MAX, (j.side() as u8) as u32 , u32::MAX);
                            if random(3) == 0 {
                                narrate(call, event::REFEREES_A_WANKER, u32::MAX, (j.side() as u8) as u32 , u32::MAX);
                            }
                            if extra && random(2) != 0 {
                                narrate(call, event::TEAM_ARGUES_WITH_REFEREE, u32::MAX, (j.side() as u8) as u32 , u32::MAX);
                            }
                        }
                        exe::cm3_match_engine_scale_side_anger_from_player(m, j, weight);
                        call(FN_MATCH_PLAYER_REACT_TO_FOUL_DECISION, j.addr(), [0; 5]);
                    }
                    more((j.addr() + match_player::MATCH_RATING) as *mut i16 , -0x19);
                    return;
                }
            }
        }
        let penalty = advantage != 0 && (area_of(j, j.side() == 0) || arriscado != 0);
        write_i16(e + match_player::ACTION, ld as i16);
        if kind != 4 {
            um((e + 4) as *mut u8);
            more((e + match_player::MATCH_RATING) as *mut i16 , if exe::cm3_match_engine_get_player_position(m, e) & 0x30 != 0 && exe::cm3_match_engine_get_player_position(m, e) & 0x880 != 0 { -0x3b } else { -0x46 });
        }
        if rating_shot > nota {
            break 'contest;
        }
        // the challenger keeps the ball
        covered!("shot challenger wins");
        let narrated = (special(ld) != 0 || advantage != 0 || random(read_i16(e + match_player::MATCH_TEMPER) as i32) < -10)
            && area_of(MatchPlayer(e), read_i8(e + match_player::SIDE) == 1)
            && random(2) == 0;
        if narrated {
            covered!("shot challenger narrates foul in the box");
            narrate(call, foul_commentary_code(ld), read_u8(e + match_player::COMMENTARY_ID) as u32 , read_u8(e + match_player::SIDE) as u32 , par(j));
            if kind < 4 {
                let code = match random(0x32) {
                    1 => 0x20ea,
                    0 | 2 | 5 | 6 | 9 => 0x20eb,
                    _ => 0x20e8,
                };
                narrate(call, code, u32::MAX, zero(MatchPlayer(e)), u32::MAX);
            }
        } else {
            let code = match ld {
                1 => {
                    covered!("shot goalkeeper save");
                    if save_shot_injected(MatchPlayer(e), nota.wrapping_sub(rating_shot), call) == 0 {
                        return;
                    }
                    0
                }
                0x13 | 0x21 | 0x2d => 0x1f62,
                0x15 | 0x2e => {
                    let r = random(6);
                    if ((r as f64 + read_f32(e + match_player::JUMPING) as f64) + 3.0) < j.jumping() as f64 { 0x2164 } else { 0x1f5d }
                }
                0x22 | 0x2c => 0x2150,
                0x29 => 0x1f61,
                0x2a | 0x2b => 0x1f64,
                _ => 0,
            };
            if code != 0 {
                narrate(call, code, read_u8(e + match_player::COMMENTARY_ID) as u32 , read_u8(e + match_player::SIDE) as u32 , par(j));
            }
        }
        call(FN_MATCH_PLAYER_TAKE_POSSESSION, e, [0; 5]);
        write_i16(e + match_player::BALL_CONTROL, nota.wrapping_sub(rating_shot).wrapping_sub(200).clamp(-200, 200));
        let mut controlled = false;
        let limit = match ld {
            0x13 => 400,
            0x21 | 0x2d => 250,
            _ => 100,
        };
        if read_i16(e + match_player::BALL_CONTROL) < limit && m.ball_height() != ball_height::IN_THE_AIR && m.ball_height() != ball_height::HELD_BY_GOALKEEPER {
            covered!("shot ball breaks loose");
            call(FN_CM3_MATCH_ENGINE_MOVE_BALL_TO_CELL, m.addr(), [((j.cell_x() as u8) as u32), ((j.cell_y() as u8) as u32), 1 | zero(j) << 8, 0, 0]);
            if m.restart_type() == restart::OPEN_PLAY {
                let mut k = 3;
                k -= (read_i8(e + match_player::MOMENT_WORK_RATE) as i32 > random(10)) as i32;
                k -= (read_i8(e + match_player::MOMENT_AGILITY) as i32 > random(10)) as i32;
                write_u8(e + match_player::BUSY, random(k) as u8);
                controlled = true;
            } else if penalty {
                covered!("shot 716c90");
                call(FN_MATCH_PLAYER_HANDLE_SUSPECTED_DIVE, j.addr(), [0; 5]);
            }
        } else {
            if (0..4).contains(&m.ball_height()) {
                m.set_ball_height(ball_height::ON_GROUND);
            }
            let (x, y) = (j.cell_x(), j.cell_y());
            if read_i8(e + match_player::SIDE) == 0 && m.ball_height() != ball_height::HELD_BY_GOALKEEPER {
                exe::match_player_set_facing_direction(e, x, y, 4, if y < 9 { y + 3 } else { 11 });
            } else {
                exe::match_player_set_facing_direction(e, x, y, 4, if y > 3 { y - 3 } else { 0 });
            }
            let minute = (m.clock() as i32 / 11) as i8;
            let (contas, draw) = if ld == 0x15 { ((7, 8), 0x37) } else { ((4, 5), 0x41) };
            let average = if read_i8(e + contas.0) != 0 { ((read_u8(e + contas.1) as u32) as f64 / (read_u8(e + contas.0) as u32) as f64) as f32 } else { 0.0 };
            if minute > (random(0x14) + draw) as u8 as i8 {
                let me = read_usize(e + match_player::ENGINE);
                let goals = read_i8(me + (if read_i8(e + match_player::SIDE) != 0 { 0xf5bd } else { 0xf5f3 }));
                let attempts = if ld == 0x15 { (read_u8(e + match_player::CHALLENGES_WON) as u32) > 3 && read_i8(e + 9) != 0 } else { (read_u8(e + match_player::KEY_TACKLES) as u32) > 1 };
                if goals == 0 && average as f64 > 0.725 && attempts && *((e + match_player::MATCH_RATING) as *mut i16) > 0x1a5e && read_i8(e + match_player::TACKLE_RATE_NARRATED) == 0 {
                    covered!("shot success average");
                    narrate(call, if ld == 0x15 { event::DEFENDER_SOLID_IN_AIR } else { event::DEFENDER_SOLID_AS_A_ROCK }, read_u8(e + match_player::COMMENTARY_ID) as u32 , read_u8(e + match_player::SIDE) as u32 , par(j));
                    write_u8(e + match_player::TACKLE_RATE_NARRATED, 1);
                }
            }
        }
        j.set_busy((((j.busy() as u8)).wrapping_add(a)) as i8);
        let gain: i16 = if controlled { 0x78 } else { 0xc8 };
        more((e + match_player::MATCH_RATING) as *mut i16 , gain);
        if kind != 4 {
            um((e + 5) as *mut u8);
            let me = read_usize(e + match_player::ENGINE);
            let t1 = if me != 0 { exe::cm3_match_engine_get_player_position(me, e) } else { 0 };
            let far = t1 & 4 == 0 && (if me != 0 { exe::cm3_match_engine_get_player_position(me, e) } else { 0 }) & 2 == 0;
            more((e + match_player::MATCH_RATING) as *mut i16 , if far { gain.wrapping_mul(2) } else { gain });
            if count_shot(MatchPlayer(e)) {
                more((e + match_player::MATCH_RATING) as *mut i16 , 300);
                um((e + 6) as *mut u8);
                if random(read_i8(e + match_player::MATCH_FORM) as i32 * 30 + 0x46) == 0 {
                    let r = random(3);
                    if exe::match_player_adjust_morale(e, r as i8) != 0 {
                        exe::match_player_calc_ratings(e, 0);
                    }
                }
            }
        } else {
            covered!("shot challenger wins in the air");
            um((e + 7) as *mut u8);
            um((e + 8) as *mut u8);
            write_i16(e + match_player::ACTION, 0x7b);
            more((e + match_player::MATCH_RATING) as *mut i16 , 0x28);
            more((j.addr() + match_player::MATCH_RATING) as *mut i16 , -10);
            um((j.addr() + match_player::CHALLENGES) as *mut u8);
            if count_shot(MatchPlayer(e)) {
                more((e + match_player::MATCH_RATING) as *mut i16 , 300);
                um((e + 9) as *mut u8);
                if random(read_i8(e + match_player::MATCH_FORM) as i32 * 30 + 0x46) == 0 {
                    let r = random(2);
                    if exe::match_player_adjust_morale(e, r as i8) != 0 {
                        exe::match_player_calc_ratings(e, 0);
                    }
                }
            }
        }
        if controlled && random(7) == 0 {
            narrate(call, event::BALL_GOES_LOOSE, read_u8(e + match_player::COMMENTARY_ID) as u32 , read_u8(e + match_player::SIDE) as u32 , u32::MAX);
        }
        return;
    }
    // o chute segue
    covered!("shot continues");
    call(FN_MATCH_PLAYER_TAKE_POSSESSION, j.addr(), [0; 5]);
    more((j.addr() + match_player::MATCH_RATING) as *mut i16 , 4);
    j.set_action((play as i16) as u16);
    let v = ftol_x87(rating_shot as f64 * read_f64(rdata::F64_NEG_0_1818181818));
    let posse = |o: usize| write_i32(m.addr() + o, read_i32(m.addr() + o).wrapping_sub(v));
    posse(engine::MOMENTUM_A);
    posse(engine::MOMENTUM_B);
    if e != 0 {
        write_u8(e + match_player::BUSY, read_u8(e + match_player::BUSY).wrapping_add(b2));
    }
    let add_19c = || j.set_ball_control((j.ball_control()).wrapping_add(rating_shot.wrapping_sub(nota).wrapping_sub(200)).clamp(-200, 200));
    if kind == 4 {
        if e != 0 {
            covered!("shot header with challenger");
            let (pj, pe) = (j.player(), read_usize(e + match_player::PLAYER));
            let me = read_usize(e + match_player::ENGINE);
            let code = 'n: {
                if !pj.is_null() {
                    if pe != 0 {
                        let r = random(3);
                        if r + pj.jumping() as i32 + 3 < read_i8(pe + player_sheet::JUMPING) as i32 {
                            break 'n 0x2164;
                        }
                    }
                    if pe != 0 && !(me != 0 && exe::cm3_match_engine_get_player_position(me, e) == 1) {
                        let r = random(3);
                        if pj.jumping() as i32 > r + read_i8(pe + player_sheet::JUMPING) as i32 + 5 {
                            break 'n 0x21cb;
                        }
                    }
                }
                if me != 0 && exe::cm3_match_engine_get_player_position(me, e) == 1 && random(5) != 0 { 0x214f } else { 0x1f5d }
            };
            narrate(call, code, j.commentary_id() as u32 , (j.side() as u8) as u32 , par(MatchPlayer(e)));
            j.set_action(moves::WON_HEADER as u16);
            um((e + 7) as *mut u8);
            let t1 = if me != 0 { exe::cm3_match_engine_get_player_position(me, e) } else { 0 };
            more((e + match_player::MATCH_RATING) as *mut i16 , if t1 != 1 { -10 } else { -600 });
            more((j.addr() + match_player::MATCH_RATING) as *mut i16 , 0x28);
            um((j.addr() + match_player::CHALLENGES) as *mut u8);
            um((j.addr() + match_player::CHALLENGES_WON) as *mut u8);
            if count_shot(MatchPlayer(e)) {
                more((j.addr() + match_player::MATCH_RATING) as *mut i16 , 300);
                um((j.addr() + match_player::KEY_CHALLENGES_WON) as *mut u8);
                if random(read_i8(e + match_player::MATCH_FORM) as i32 * 30 + 0x46) == 0 {
                    let r = random(2);
                    if exe::match_player_adjust_morale(e, r as i8) != 0 {
                        exe::match_player_calc_ratings(e, 0);
                    }
                }
            }
        }
        add_19c();
        call(FN_MATCH_PLAYER_TAKE_TURN, j.addr(), [0; 5]);
    } else {
        if doze {
            narrate(call, event::CONTROL_BALL_WITH_CHEST, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
        } else {
            let (jy, jx) = (j.cell_y(), j.cell_x());
            if owner == j.addr() && kind < 2 && ((jy != 0 && jy != 11) || (4 - jx as i32).abs() <= 1) {
                covered!("shot narrates from distance");
                let side = j.side();
                let code = if strength < -500 {
                    0x21cc
                } else if ((side == 0 && jy < 3) || (side == 1 && jy > 8)) && random(2) != 0 {
                    0x21db
                } else if ((side == 1 && j.cell_y() >= 6) || (side == 0 && j.cell_y() < 6)) && random(2) != 0 {
                    0x21dc
                } else {
                    0x1f47
                };
                narrate(call, code, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
            }
            add_19c();
        }
        let r = random(j.ball_control() as i32);
        if r >= random(200) {
            if kind < 4 {
                m.set_shot_pending((1) as i8);
                m.set_momentum_a((m.momentum_a()).wrapping_add(100));
                m.set_momentum_b((m.momentum_b()).wrapping_add(100));
            }
            call(FN_MATCH_PLAYER_TAKE_TURN, j.addr(), [0; 5]);
        }
    }
    // outside the attacking area the player may push forward
    if !area_of(j, j.side() == 0) && random(j.match_temper() as i32) < -10 {
        covered!("shot grows");
        let p = j.confidence() as f64 * 1.0499999523162842;
        j.set_confidence(p as f32);
        let minimum = ((25 - j.staff().temperament() as i32) * 2) as f32;
        let v = if p > minimum as f64 { p } else { minimum as f64 };
        j.set_confidence(if v > 100.0 { 100.0 } else { v as f32 });
        narrate(call, event::BOO_SPECIFIC_PLAYER, u32::MAX, zero(j), u32::MAX);
    }
}

/// the chance by distance to goal (table 0xa15e44 on side 0, `exe::match_player_distance_to_cell` on side 1), stamina,
/// the direction angle (`.facing()` against `engine::BALL_DIRECTION`) weighted by the play `engine::BALL_HEIGHT`, power
/// minus 20 × (`engine::BALL_ROLL` − 1)³ (and more by the engine's byte 1); with an angle up to 90 the player turns to
/// the goal or to the target (`exe::match_player_set_facing_direction`). The play and the attribute: header 0x25
/// (+0x164); with `engine::BALL_HEIGHT` 4+ the long-range 0xc (power and clear path
/// `exe::cm3_match_engine_is_clear_ahead_of_cell`, `engine::BALL_HEIGHT` becomes 2), 0x2e (+0x176) or 0x15 (+0x144);
/// with 2/3 the 0x3b (+0x190) near goal, else 0xc (+0x132); the others 0xd (+0x134). Score = draw(attribute) −
/// draw(stamina) − draw(angle) + draw(power). Three possible fouls: the shooter's before
/// (`exe::cm3_match_engine_referee_check_foul`; recorded by draw(chance × 5 + 2), else punished as in
/// `exe::match_player_try_intercept_ball`), the challenger's (`exe::cm3_match_engine_get_opposition_challenge`, injury
/// 0x6cfe10; punished as in the tackle, plus the +0x17 adjustment on a penalty) and the shooter's on him (narration by
/// the play table, penalty given to the challenger). A challenger with the higher score takes the ball (foul narrated
/// in the box, keeper save 0x70d430 or the play's narration; the ball spills below the limit; counts, stamina, +0x17; 1
/// in 7 0x1f41). Otherwise the shot goes on: `engine::MOMENTUM_A`/`engine::MOMENTUM_B` lose score × 2/11; headed
/// 0x2164/0x21cb/0x214f/0x1f5d and `decide_player`; else 0x216e or the long-range narrations (0x21cc, 0x21db, 0x21dc,
/// 0x1f47), `match_player::BALL_CONTROL` gains the difference (±200) and by draw `decide_player` (with
/// `engine::SHOT_PENDING` and +100 possession); outside the attacking box the player may grow (0x211d). The tackle's
/// punished foul became a shared function (`punish_challenger_foul_injected`); the shooter's
/// (`punish_contester_foul_injected`) repeats `exe::match_player_try_intercept_ball`'s, which keeps its inline copy
/// (see COMO_CONTINUAR). Compared through the tape
/// Original: `shot` (0x6f6c00, match_pl.cpp (12.7 KB, called only by 0x6b98c0 with power +0x8ed6 and target +0x1c8/+0x1c9), thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn shot(j: usize, strength: u32, x: u32, y: u32) {
    shoot_injected(MatchPlayer(j), strength as i16, x as i8, y as i8, &mut |rotina, this, a| dispatch_tackle_calls(rotina, this, a))
}

/// `0x70c040` (ret 4, match_pl.cpp) with the calls that change things outside the engine injected (0x6d6f70 commentary,
/// `exe::cm3_match_engine_move_ball_to_cell` set piece, 0x716e10 and `take_ball`; and those of the foul `apply_foul`): the outcome of player `p`'s shot with
/// strength `f` (0 counts as 1). Without a goalkeeper (after the two draws): the fatal error box (`match_pl.cpp 16939`).
///
/// The quality (random(1000) − random(2000)) × (`engine::BALL_ROLL` + 1) / f against the goalkeeper's defence (`exe::cm3_match_engine_get_goalkeeper`, 0x700420,
/// with rebound and coming out) gives the type: 1 on target, 2..11 wide (only the score `exe::cm3_match_engine_get_goal_margin`), 12/13 wide with a
/// commented goal kick (0x1fca/0x1fcb, set piece 2).
///
/// On target, the shot's share of the sum with the defence: above 71 it is a goal (penalty shoot-out `side_of_move`, golden
/// goal `marked_moment`, the goalkeeper concedes; commentaries by score and time, `exe::cm3_match_engine_scale_side_anger` on the side; the score `engine::SCORE` of
/// the other side, the crowd commentaries), above 61 a save for a corner, above 51 a save that goes over the line
/// (`engine::BALL_Y`, set piece 3 and 0x1f75), otherwise a save (`take_ball`); on saves, the goalkeeper's highlight (`player_highlight`)
/// chooses the commentary.
pub(crate) unsafe fn shot_outcome_injected(p: MatchPlayer, f_in: f32, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let m = p.engine();
    let side = p.side();
    let other = (side == 0) as u8;
    let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, x: u32, y: u8, a7: i16| shot_commentary(call, m.addr(), code, x, y, a7);
    let tabela1 = |q: MatchPlayer| !q.engine().is_null() && player_table(q.addr()) == 1;
    let add = |q: MatchPlayer, d: i16| {
        let w = (q.addr() + match_player::MATCH_RATING) as *mut i16;
        *w = (*w).wrapping_add(d);
    };
    let more_2b = |q: MatchPlayer, d: u8| {
        let b = (q.addr() + match_player::BUSY) as *mut u8;
        *b = (*b).wrapping_add(d);
    };
    let f = if f_in as f64 == read_f64(rdata::F64_0) { 1.0f32 } else { f_in };
    let factor = m.ball_roll();
    let r1 = random(0x7d0);
    let r2 = random(0x3e8);
    let quality = ftol_x87(r2.wrapping_sub(r1).wrapping_mul(factor as i32 + 1) as f64 / f as f64);
    let g = MatchPlayer(hold_position_one(m.addr(), side));
    if g.is_null() {
        fatal_error_at(MATCH_PL_CPP, 0x422b); // no goalkeeper: the game ends
    }
    let mut b18 = 0u8;
    if m.ball_height() > 3 {
        b18 = 1;
    }
    let (mut b13, mut b16) = (0u8, 0u8);
    let defesa = if g != p {
        covered!("outcome goalkeeper saves");
        goalkeeper_save(g.addr(), p.cell_x(), p.cell_y(), b18, -1, &mut b16, &mut b13)
    } else {
        // simplification: with the goalkeeper himself shooting, the original reads b13/b16 without a value (zeroed in the
        // original determinizado)
        0
    };
    let (mut b12, mut b14) = (0u8, 0u8);
    if b13 == 0 {
        if defesa as i16 > 0x177 {
            b12 = 1;
        } else if defesa as i16 > 0x104 {
            b14 = 1;
        }
    }
    let q = quality as i16;
    let kind: u8 = if q > 0xf0 {
        1
    } else if q < 10 {
        if b18 != 0 { if random(4) != 0 { 3 } else { 4 } } else { 2 }
    } else {
        let d = 0xf0 - q as i32;
        if d > 0x32 {
            if b18 != 0 { if random(4) != 0 { 6 } else { 7 } } else { 5 }
        } else if d > 0xa {
            8 + (b18 != 0) as u8
        } else if d > 6 {
            0xa + (b18 != 0) as u8
        } else {
            0xc + (b18 != 0) as u8
        }
    };
    let (mut b10, mut b11, mut b15, mut b23, mut b17) = (0i8, 0i8, 0u8, 0u8, 0u8);
    aggregate_score(m.addr(), other as i8, &mut b10, &mut b11, &mut b15, &mut b23, &mut b17, 1);
    if kind != 1 {
        match kind {
            0xc => narrate(call, event::SHOT_HITS_POST, (p.commentary_id() as i8) as u8 as u32, other, 0),
            0xd => narrate(call, event::SHOT_HITS_BAR, (p.commentary_id() as i8) as u8 as u32, other, 0),
            _ => {}
        }
        if !(0xc..=0xd).contains(&kind) {
            covered!("outcome wide");
            return;
        }
        covered!("outcome goal kick");
        if b13 != 0 && b16 == 0 && tabela1(g) {
            narrate(call, event::KEEPER_ROOTED_TO_HIS_SPOT, (g.commentary_id() as i8) as u8 as u32, g.side() as u8, 0);
        }
        narrate(call, event::ALMOST_AN_OWN_GOAL, (p.commentary_id() as i8) as u8 as u32, side as u8, 0);
        call(FN_CM3_MATCH_ENGINE_MOVE_BALL_TO_CELL, m.addr(), [m.ball_x() as u8 as u32, m.ball_y() as u8 as u32, 2 | (side as u8 as u32) << 8, 1, 0]);
        if tabela1(g) {
            more_2b(g, random(3) as u8);
        }
        m.set_shot_rebound(1u8 as i8);
        return;
    }
    // on target
    let k = defesa as i16 as i32;
    let part = if k + q as i32 == 0 { 0 } else { (q as i32 * 100) / (k + q as i32) };
    let part = part as i16;
    if part <= 0x47 {
        if b14 != 0 && tabela1(g) {
            covered!("outcome medium save");
            add(g, 0x15e);
            if random(g.match_form() as i32 * 20 + 0x32) == 0 {
                let r = random(4);
                if adjust_17(g.addr(), r as i8) != 0 {
                    match_performance(g.addr(), 0);
                }
            }
        } else if b12 != 0 && tabela1(g) {
            covered!("outcome hard save");
            add(g, 0x258);
            if random((g.match_form() as i32 + 1) * 20) == 0 {
                let r = random(7);
                if adjust_17(g.addr(), r as i8) != 0 {
                    match_performance(g.addr(), 0);
                }
            }
        }
    }
    if part > 0x47 {
        shot_outcome_goal(m, p, g, side, other, b10, b11, b12, b13, b14, b15, b16, b17, call);
        return;
    }
    let codes = [0x219f, 0x21a0, 0x21b0, 0x21b3, 0x21b4, 0x21b5];
    let highlight = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, abertura: u32, common: u32, quieta: u32| {
        let (g2e, g27) = ((g.commentary_id() as i8) as u8 as u32, g.side() as u8);
        if b12 != 0 {
            narrate(call, abertura, g2e, g27, 0);
            if let Some(&c) = codes.iter().find(|&&c| player_highlight(g.addr(), c) != 0) {
                covered!("outcome goalkeeper highlight");
                narrate(call, c, g2e, g27, 0);
            }
        } else {
            narrate(call, if b14 != 0 { common } else { quieta }, g2e, g27, 0);
        }
    };
    if part > 0x3d {
        covered!("outcome corner");
        highlight(call, event::GREAT_SAVE_NOT_HELD, event::GOOD_SAVE_NOT_HELD, event::GOALKEEPER_PARRY);
        add(g, 0x8c);
        more_2b(g, (random(3) + 1) as u8);
        call(FN_CM3_MATCH_ENGINE_MOVE_BALL_TO_CELL, m.addr(), [m.ball_x() as u8 as u32, m.ball_y() as u8 as u32, (side as u8 as u32) << 8, 0, 0]);
        narrate(call, event::ALMOST_AN_OWN_GOAL, (p.commentary_id() as i8) as u8 as u32, side as u8, 0);
        m.set_shot_rebound(1u8 as i8);
    } else if part > 0x33 {
        covered!("outcome byline");
        highlight(call, event::GREAT_SAVE_NOT_HELD, event::GOOD_SAVE_NOT_HELD, event::GOALKEEPER_TIPPED);
        if side == 1 {
            m.set_ball_y(0xffu8 as i8);
        } else if side == 0 {
            m.set_ball_y(0xcu8 as i8);
        }
        m.set_possession_side((other) as i8);
        write_u32(m.addr() + engine::BALL_HOLDER, 0);
        narrate(call, event::ALMOST_AN_OWN_GOAL, (p.commentary_id() as i8) as u8 as u32, side as u8, 0);
        m.set_restart_type(3u8 as i8);
        narrate(call, event::RESTART_CORNER, u32::MAX, other, 0);
    } else {
        covered!("outcome save");
        let r = random(3);
        add(g, 0xc8);
        more_2b(g, r as u8);
        highlight(call, event::GREAT_SAVE_HELD, event::GOOD_SAVE_HELD, event::GOALKEEPER_HELD);
        narrate(call, event::ALMOST_AN_OWN_GOAL, (p.commentary_id() as i8) as u8 as u32, side as u8, 0);
        call(FN_MATCH_PLAYER_TAKE_POSSESSION, g.addr(), [0; 5]);
    }
}

/// Goal branch of the shot outcome (shot share above 71): golden goal, keeper stats, scoring, commentary and crowd.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn shot_outcome_goal(m: Engine, p: MatchPlayer, g: MatchPlayer, side: i8, other: u8, mut b10: i8, b11: i8, b12: u8, b13: u8, b14: u8, b15: u8, b16: u8, b17: u8, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let _ = (b12, b14);
    let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, x: u32, y: u8, a7: i16| shot_commentary(call, m.addr(), code, x, y, a7);
    let tabela1 = |q: MatchPlayer| !q.engine().is_null() && player_table(q.addr()) == 1;
    let add = |q: MatchPlayer, d: i16| {
        let w = (q.addr() + match_player::MATCH_RATING) as *mut i16;
        *w = (*w).wrapping_add(d);
    };
    let minute = || m.clock() as i32 / 11;
    let tarde = |d: i32| (0x55..0x5a).contains(&d) || d >= 0x73;
    let (p2e, p27) = ((p.commentary_id() as i8) as u8 as u32, side as u8);
    covered!("outcome goal");
    if side_of_move(m.addr()) as i8 == -1 {
        if marked_moment(m.addr()) as u8 != 0 {
            covered!("outcome golden goal");
            m.set_golden_goal_scored((1) as i8);
        }
        if tabela1(g) {
            g.set_goals_conceded((g.goals_conceded() as i8).wrapping_add(1) as u8);
            let sheet = g.staff();
            if random(sheet.determination() as i32 + 1) != 0 && random(sheet.pressure() as i32 + 1) != 0 {
                let s = (g.goals_conceded() as i8) as u8 as i32;
                let r = random(s * s) as u8;
                let pf = (p.goals_conceded() as i8) as u8;
                let v = if ((r as i8) as i32) < pf as i32 { pf } else { r };
                g.set_frustration(((g.frustration() as u8).wrapping_add(v)) as i8);
                match_performance(g.addr(), 0);
            }
            add(g, -500);
            if b13 != 0 {
                add(g, -600);
            }
        }
    }
    if tabela1(g) && g != p && b13 == 0 && random(0x32) == 0 && b16 == 0 {
        narrate(call, event::KEEPER_DIVES_TO_NO_AVAIL, (g.commentary_id() as i8) as u8 as u32, g.side() as u8, 0);
    }
    narrate(call, event::GOAL_SCORED, p2e, other, 0);
    let penalties = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, y: u8| {
        covered!("outcome penalty shootout goal");
        narrate(call, event::GOAL_DISALLOWED, u32::MAX, y, 0);
        let bl = side_of_move(m.addr());
        apply_pending_foul_with(m, call);
        let k = if bl as i8 == side {
            narrate(call, event::HARSH_DECISION, u32::MAX, p27, 0);
            if random((b11 as i32) - (b10 as i32) + 3) > 0 {
                narrate(call, event::TEAM_ARGUES_WITH_REFEREE, u32::MAX, p27, 0);
            }
            3.0f32
        } else {
            if (b10 == b11 || (b10 as i32) - 1 == b11 as i32) && random(0x28) == 0 {
                narrate(call, event::TEAM_ARGUES_WITH_REFEREE, u32::MAX, p27, 0);
            }
            f32::from_bits(0x3fb9999a)
        };
        apply_to_team(m.addr(), p.addr(), k);
        call(FN_MATCH_PLAYER_REACT_TO_FOUL_DECISION, p.addr(), [0; 5]);
    };
    if random(3) != 0 && side_of_move(m.addr()) as i8 > -1 {
        penalties(call, other);
        return;
    }
    let nos_penaltis = side_of_move(m.addr()) as i8 > -1;
    narrate(call, if nos_penaltis { event::ILLEGAL_GOAL_TWO } else { event::GOAL_TWO }, p2e, p27, 0);
    if side_of_move(m.addr()) as i8 > -1 {
        penalties(call, p27);
        return;
    }
    if tabela1(g) && g != p && b16 != 0 {
        narrate(call, event::GOALIE_OUT_OF_POSITION, (g.commentary_id() as i8) as u8 as u32, g.side() as u8, b16 as i8 as i16);
    }
    b10 = b10.wrapping_add(1);
    let k_side = |k: u32| apply_to_side(m.addr(), side, f32::from_bits(k));
    if (m.golden_goal_scored() as u8) != 0 {
        narrate(call, event::GOLDEN_GOAL, u32::MAX, other, 0);
    } else if b17 != 0 {
        goal_crowd_reaction(call, m.addr(), side, other, b15, &narrate);
    } else {
        let dif = b10 as i32 - b11 as i32;
        let t = minute();
        let fase2 = m.period_end() == period::SECOND_HALF_END;
        if dif == 2 && ((t >= 0x46 && fase2) || t >= 0x6a) {
            narrate(call, event::CLINCHING_GOAL, u32::MAX, other, 0);
            k_side(0x3fc66666);
        } else if (dif == 1 || b15 != 0) && ((t >= 0x50 && fase2) || t >= 0x6e) {
            narrate(call, event::WINNING_GOAL, u32::MAX, other, 0);
            k_side(0x3fb9999a);
        } else if b10 == b11 && b15 == 0 && t >= 0x46 {
            covered!("outcome late equaliser");
            let a = count_active(m.addr(), other as i8) as i8;
            let b = count_active(m.addr(), side) as i8;
            let bl = if a < b { read_i8(m.addr() + (4 + other as usize)) } else { -1 };
            let d = minute() as i16 as i32;
            let (code, k) = if bl == -1 {
                if tarde(d) { (0x1fd8, 0x3fb9999a) } else { (0x1fd6, 0x3faccccd) }
            } else if tarde(d) {
                (0x1fd9, 0x3fd33333)
            } else {
                (0x1fd7, 0x3fb33333)
            };
            k_side(k);
            narrate(call, code, u32::MAX, other, bl as i16);
        } else if dif < 0 && dif > -3 && (t >= 0x50 || (t >= 0x46 && b10 == 1) || (t >= 0x3c && b10 == 1 && 1 - b11 as i32 == -2)) {
            narrate(call, if tarde(t as i16 as i32) { event::PULLED_ONE_BACK_LATE } else { event::PULLED_ONE_BACK }, u32::MAX, other, 0);
        } else {
            goal_crowd_reaction(call, m.addr(), side, other, b15, &narrate);
        }
    }
    if tabela1(g) && g != p && b13 != 0 && b16 == 0 {
        narrate(call, event::KEEPER_ROOTED_TO_HIS_SPOT, (g.commentary_id() as i8) as u8 as u32, g.side() as u8, 0);
    }
    apply_to_team(m.addr(), p.addr(), f32::from_bits(0x3fd9999a));
    let goals = (m.addr() + engine::SCORE + other as usize * 0x36) as *mut u8;
    *goals = (*goals).wrapping_add(1);
    let r = random(5);
    let club = || {
        let pt = Fixture(m.r#match());
        read_usize((if side != 0 { pt.addr() + fixture::HOME_CLUB } else { pt.addr() + fixture::AWAY_CLUB }) + 0)
    };
    let manager_8 = || {
        let t = read_usize((club()) + club::NATION);
        t != 0 && read_i8(t + nation::FIRST_LANGUAGE) == 8
    };
    let mut done = false;
    if (b10 as i32 - b11 as i32) > r + 2 && random(7) == 0 && manager_8() {
        narrate(call, event::SILENT_OUTCLASSED, u32::MAX, other, 0);
        done = true;
    }
    if !done && (b10 == b11 || b10 as i32 - 1 == b11 as i32 || b15 != 0) {
        let r1 = random(minute());
        if r1 > random(0x78) && manager_8() {
            narrate(call, event::SILENT_YOUR_NOT_SINGING, u32::MAX, other, 0);
        }
    }
    m.set_possession_side((side as u8) as i8);
    m.set_ball_holder(MatchPlayer((0) as usize));
    m.set_restart_type(restart::KICK_OFF);
    m.set_kickoff_announced((0) as i8);
}

/// Shared end of goal commentary: crowd event 0x1fdc and side anger x1.45 before minute 80, else just x1.25.
pub(crate) unsafe fn goal_crowd_reaction(call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, m: usize, side: i8, other: u8, b15: u8, narrate: &dyn Fn(&mut dyn FnMut(usize, usize, [u32; 5]) -> u32, u32, u32, u8, i16)) {
    let m = Engine(m);
    let t = m.clock() as i32 / 11;
    if b15 != 0 && t < 0x50 {
        narrate(call, 0x1fdc, u32::MAX, other, 0);
        apply_to_side(m.addr(), side, f32::from_bits(0x3fb9999a));
    } else {
        apply_to_side(m.addr(), side, f32::from_bits(0x3fa00000));
    }
}

/// Sends a shot commentary event, packing the 16-bit a7 argument into the high half of the code.
pub(crate) unsafe fn shot_commentary(call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, m: usize, code: u32, x: u32, y: u8, a7: i16) {
    let m = Engine(m);
    call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code | (a7 as u16 as u32) << 16, m.addr() as u32, x, y as u32, u32::MAX]);
}

/// Rust-mode dispatcher for the shot's injected calls (commentary unpacks a7 as 16 bits), else as the tackle.
pub(crate) unsafe fn dispatch_shot_calls(routine: usize, this: usize, a: [u32; 5]) -> u32 {
    if routine == 0x6d6f70 {
        add_match_event(this, [a[0] & 0xffff, a[1], a[2], a[3], a[4] & 0xff, (a[4] >> 8) & 0xff, (a[0] >> 16) as u16 as i16 as i32 as u32]);
        return 0;
    }
    dispatch_tackle_calls(routine, this, a)
}

/// the same structure against the keeper of the shooter's own side (the goal goes to the other side, commentary and
/// side factor mirrored). Determinized original. Compared through the tape
/// Original: `shot_outcome` (0x70c040, match_pl.cpp (5.1 KB), thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn shot_outcome(p: usize, f: f32) {
    shot_outcome_injected(MatchPlayer(p), f, &mut |r, t, a| dispatch_shot_calls(r, t, a))
}

/// Comparer for `shot_outcome`: runs original vs Rust shot outcome over a call tape with masks, registers the result.
pub(crate) unsafe fn compare_shot_outcome_inner(p: MatchPlayer, f: f32) {
    use std::sync::atomic::Ordering::Relaxed;
    let o = original_fn::<unsafe extern "thiscall" fn(usize, f32)>(IDX_SHOT_OUTCOME);
    let m = p.engine();
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.extend([(m.addr(), ENGINE_SIZE), (G_MOUSE_LEFT_BUTTON_DOWN, 4), (G_CONTRACT_LOOKUP_RESULT, 4)]);
    let t = Fixture(m.r#match());
    for club in [t.home_club(), t.away_club()] {
        reg.extend(club_rows(club.addr()));
    }
    let write = RECORD_716.swap(true, Relaxed);
    let a7 = RECORD_A7.swap(true, Relaxed);
    let (_, _, igual, sequencia, k) = compare_com_fita(reg, || {
        zero_stack_below();
        o(p.addr(), f)
    }, |chamar| {
        shot_outcome_injected(p, f, &mut |rotina, this, args| {
            let mask = match rotina {
                0x6d6f70 => [0xff_ffff, u32::MAX, 0xff, 0xff, 0xff],
                0x6cd770 => [0xff, 0xff, 0xffff, 0xff, u32::MAX],
                0x62ed70 => [u32::MAX, 0, 0, 0, 0],
                0x6d0980 => [0xff, 0xff, u32::MAX, u32::MAX, 0],
                0x897760 => [u32::MAX, 0xff, u32::MAX, 0, 0],
                0x6e1aa0 | 0x716c90 | 0x6f0630 => [0, 0, 0, 0, 0],
                _ => [0xff, 0, 0, 0, 0],
            };
            chamar(rotina, this, args, mask)
        })
    });
    RECORD_A7.store(a7, Relaxed);
    RECORD_716.store(write, Relaxed);
    SCOREBOARD.record(igual && sequencia, || format!("shot_outcome {} chamadas: {}", k, tape_detail()));
}

/// `0x70a910` (ret 4, match_pl.cpp) with the calls that change things outside the engine injected (as in `shot_outcome`):
/// player `p`'s shot on goal with strength `f` (0 counts as 1), against the other side's goalkeeper (`exe::cm3_match_engine_get_goalkeeper`,
/// 0x700420), with shot stats, goal counters, hat-trick and career marks. Without a goalkeeper (after the two draws):
/// the fatal error box (`match_pl.cpp 16113`).
///
/// Same type as in `shot_outcome`; outside the penalty shoot-out it counts the shot (+0xa) and the shot on target (+0xb);
/// wide, it comments 0x1fc6..0x1fcb by type (8..13) and, with 12/13, the goal kick (0x211c).
///
/// Goal: +0xc, performance +0x89 and the five goal counts (+0x3d..+0x45, words); the score commentaries, the hat-trick
/// (0x2011/0x1fd5) and the career marks (0x200a..0x2012 and the highlight 0x21b6, with the count as the last argument);
/// the side's score `engine::SCORE`.
///
/// Saves as in `shot_outcome` (0x211c instead of 0x211b).
pub(crate) unsafe fn shot_on_goal_injected(p: MatchPlayer, f_in: f32, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let m = p.engine();
    let u = |q: usize, o: usize| read_usize(q + o);
    let side = p.side();
    let other = (side == 0) as u8;
    let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, x: u32, y: u8, a7: i16| shot_commentary(call, m.addr(), code, x, y, a7);
    let tabela1 = |q: usize| u(q, match_player::ENGINE) != 0 && player_table(q) == 1;
    let add = |q: MatchPlayer, d: i16| {
        let w = (q.addr() + match_player::MATCH_RATING) as *mut i16;
        *w = (*w).wrapping_add(d);
    };
    let more = |q: usize, o: usize| {
        let b = (q + o) as *mut u8;
        *b = (*b).wrapping_add(1);
    };
    let more_2b = |q: MatchPlayer, d: u8| {
        let b = (q.addr() + match_player::BUSY) as *mut u8;
        *b = (*b).wrapping_add(d);
    };
    let (p2e, p27) = ((p.commentary_id() as i8) as u8 as u32, side as u8);
    let f = if f_in as f64 == read_f64(rdata::F64_0) { 1.0f32 } else { f_in };
    let factor = m.ball_roll();
    let r1 = random(0x7d0);
    let r2 = random(0x3e8);
    let quality = ftol_x87(r2.wrapping_sub(r1).wrapping_mul(factor as i32 + 1) as f64 / f as f64);
    let g = MatchPlayer(hold_position_one(m.addr(), other as i8));
    if g.is_null() {
        fatal_error_at(MATCH_PL_CPP, 0x3ef1); // no goalkeeper: the game ends
    }
    let b18 = (m.ball_height() > 3) as u8;
    let (mut b13, mut b15) = (0u8, 0u8);
    let defesa = goalkeeper_save(g.addr(), p.cell_x(), p.cell_y(), b18, -1, &mut b15, &mut b13);
    let (mut b12, mut b14) = (0u8, 0u8);
    if b13 == 0 {
        if defesa as i16 > 0x177 {
            b12 = 1;
        } else if defesa as i16 > 0x104 {
            b14 = 1;
        }
    }
    let q = quality as i16;
    let kind: u8 = if q > 0xf0 {
        1
    } else if q < 10 {
        if b18 != 0 { if random(4) != 0 { 3 } else { 4 } } else { 2 }
    } else {
        let d = 0xf0 - q as i32;
        if d > 0x32 {
            if b18 != 0 { if random(4) != 0 { 6 } else { 7 } } else { 5 }
        } else if d > 0xa {
            8 + (b18 != 0) as u8
        } else if d > 6 {
            0xa + (b18 != 0) as u8
        } else {
            0xc + (b18 != 0) as u8
        }
    };
    if side_of_move(m.addr()) as i8 == -1 {
        more(p.addr(), 0xa);
        if kind == 1 {
            more(p.addr(), 0xb);
        }
    }
    let (mut b10, mut b11, mut b16, mut b23, mut b17) = (0i8, 0i8, 0u8, 0u8, 0u8);
    aggregate_score(m.addr(), side, &mut b10, &mut b11, &mut b16, &mut b23, &mut b17, 1);
    if kind != 1 {
        if (8..=0xd).contains(&kind) {
            narrate(call, event::SHOT_JUST_WIDE + (kind as u32 - 8), p2e, p27, 0);
        }
        if !(0xc..=0xd).contains(&kind) {
            covered!("shot on target wide");
            return;
        }
        covered!("shot on target goal kick");
        if b13 != 0 && b15 == 0 && tabela1(g.addr()) {
            narrate(call, event::KEEPER_ROOTED_TO_HIS_SPOT, (g.commentary_id() as i8) as u8 as u32, g.side() as u8, 0);
        }
        narrate(call, event::ALMOST_A_FLUKE_GOAL, p2e, p27, 0);
        call(FN_CM3_MATCH_ENGINE_MOVE_BALL_TO_CELL, m.addr(), [m.ball_x() as u8 as u32, m.ball_y() as u8 as u32, 2 | (p27 as u32) << 8, 1, 0]);
        if tabela1(g.addr()) {
            more_2b(g, random(3) as u8);
        }
        m.set_shot_rebound(1u8 as i8);
        return;
    }
    let k = defesa as i16 as i32;
    let part = if k + q as i32 == 0 { 0 } else { (q as i32 * 100) / (k + q as i32) } as i16;
    if part <= 0x47 {
        if b14 != 0 && tabela1(g.addr()) {
            covered!("shot on target medium save");
            add(g, 0x15e);
            if random(g.match_form() as i32 * 20 + 0x32) == 0 {
                let r = random(4);
                if adjust_17(g.addr(), r as i8) != 0 {
                    match_performance(g.addr(), 0);
                }
            }
        } else if b12 != 0 && tabela1(g.addr()) {
            covered!("shot on target hard save");
            add(g, 0x258);
            if random((g.match_form() as i32 + 1) * 20) == 0 {
                let r = random(7);
                if adjust_17(g.addr(), r as i8) != 0 {
                    match_performance(g.addr(), 0);
                }
            }
        }
        let codes = [0x219f, 0x21a0, 0x21b0, 0x21b3, 0x21b4, 0x21b5];
        let highlight = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, abertura: u32, common: u32, quieta: u32| {
            let (g2e, g27) = ((g.commentary_id() as i8) as u8 as u32, g.side() as u8);
            if b12 != 0 {
                narrate(call, abertura, g2e, g27, 0);
                if let Some(&c) = codes.iter().find(|&&c| player_highlight(g.addr(), c) != 0) {
                    covered!("shot on target goalkeeper highlight");
                    narrate(call, c, g2e, g27, 0);
                }
            } else {
                narrate(call, if b14 != 0 { common } else { quieta }, g2e, g27, 0);
            }
        };
        if part > 0x3d {
            covered!("shot on target corner");
            highlight(call, event::GREAT_SAVE_NOT_HELD, event::GOOD_SAVE_NOT_HELD, event::GOALKEEPER_PARRY);
            narrate(call, event::ALMOST_A_FLUKE_GOAL, p2e, p27, 0);
            add(g, 0x8c);
            more_2b(g, (random(3) + 1) as u8);
            call(FN_CM3_MATCH_ENGINE_MOVE_BALL_TO_CELL, m.addr(), [m.ball_x() as u8 as u32, m.ball_y() as u8 as u32, (other as u32) << 8, 0, 0]);
            m.set_shot_rebound(1u8 as i8);
        } else if part > 0x33 {
            covered!("shot on target byline");
            highlight(call, event::GREAT_SAVE_NOT_HELD, event::GOOD_SAVE_NOT_HELD, event::GOALKEEPER_TIPPED);
            if side == 1 {
                m.set_ball_y(0xffu8 as i8);
            } else if side == 0 {
                m.set_ball_y(0xcu8 as i8);
            }
            m.set_possession_side((p27) as i8);
            write_u32(m.addr() + engine::BALL_HOLDER, 0);
            narrate(call, event::ALMOST_A_FLUKE_GOAL, p2e, p27, 0);
            m.set_restart_type(3u8 as i8);
            narrate(call, event::RESTART_CORNER, u32::MAX, p27, 0);
        } else {
            covered!("shot on target save");
            let r = random(3);
            add(g, 0xc8);
            more_2b(g, r as u8);
            highlight(call, event::GREAT_SAVE_HELD, event::GOOD_SAVE_HELD, event::GOALKEEPER_HELD);
            narrate(call, event::ALMOST_A_FLUKE_GOAL, p2e, p27, 0);
            call(FN_MATCH_PLAYER_TAKE_POSSESSION, g.addr(), [0; 5]);
        }
        return;
    }
    // o gol
    covered!("shot on target goal");
    let w = |o: usize| (p.addr() + o) as *mut i16;
    if side_of_move(m.addr()) as i8 == -1 {
        if marked_moment(m.addr()) as u8 != 0 {
            covered!("shot on target golden goal");
            m.set_golden_goal_scored(1u8 as i8);
        }
        more(p.addr(), 0xc);
        add(p, 0x89);
        for o in [0x3d, 0x3f, 0x41, 0x43, 0x45] {
            *w(o) = (*w(o)).wrapping_add(1);
        }
        if tabela1(g.addr()) {
            more(g.addr(), 0xf);
            let sheet = Staff(u(g.addr(), match_player::STAFF));
            if random(sheet.determination() as i32 + 1) != 0 && random(sheet.pressure() as i32 + 1) != 0 {
                let s = (g.goals_conceded() as i8) as u8 as i32;
                let r = random(s * s) as u8;
                let pf = (p.goals_conceded() as i8) as u8;
                let v = if ((r as i8) as i32) < pf as i32 { pf } else { r };
                g.set_frustration(((g.frustration() as u8).wrapping_add(v)) as i8);
                match_performance(g.addr(), 0);
            }
            add(g, -500);
            if b13 != 0 {
                add(g, -600);
            }
        }
    }
    if b13 == 0 && random(0x32) == 0 && b15 == 0 && tabela1(g.addr()) {
        narrate(call, event::KEEPER_DIVES_TO_NO_AVAIL, (g.commentary_id() as i8) as u8 as u32, g.side() as u8, 0);
    }
    narrate(call, event::GOAL_SCORED, p2e, p27, 0);
    // the penalty shootout: the foul (0x6bac40) and the taker’s commentary
    let penalties = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32| {
        covered!("shot on target penalty shootout");
        narrate(call, event::GOAL_DISALLOWED, u32::MAX, p27, 0);
        let bl = side_of_move(m.addr());
        apply_pending_foul_with(m, call);
        let k = if bl as i8 == side {
            narrate(call, event::HARSH_DECISION, u32::MAX, p27, 0);
            if random((b11 as i32) - (b10 as i32) + 3) > 0 {
                narrate(call, event::TEAM_ARGUES_WITH_REFEREE, u32::MAX, p27, 0);
            }
            3.0f32
        } else {
            if (b10 == b11 || (b10 as i32) - 1 == b11 as i32) && random(0x28) == 0 {
                narrate(call, event::TEAM_ARGUES_WITH_REFEREE, u32::MAX, p27, 0);
            }
            f32::from_bits(0x3fb9999a)
        };
        apply_to_team(m.addr(), p.addr(), k);
        call(FN_MATCH_PLAYER_REACT_TO_FOUL_DECISION, p.addr(), [0; 5]);
    };
    if random(3) != 0 && side_of_move(m.addr()) as i8 > -1 {
        penalties(call);
        return;
    }
    narrate(call, if side_of_move(m.addr()) as i8 > -1 { event::ILLEGAL_GOAL_THREE } else { event::GOAL_THREE }, p2e, p27, 0);
    if random(3) != 0 && side_of_move(m.addr()) as i8 > -1 {
        penalties(call);
        return;
    }
    if p.goals() == 3 {
        covered!("shot on target hat-trick");
        narrate(call, if p.debut() != 0 { event::HAT_TRICK_ON_DEBUT_FOR_CLUB } else { event::HAT_TRICK }, p2e, p27, 0);
    }
    if side_of_move(m.addr()) as i8 > -1 {
        penalties(call);
        return;
    }
    // the marks: the last argument and the count
    let c = |o: usize| *w(o);
    let redondo = |v: i16, d: i16| v >= d && v % d == 0;
    let mark: Option<(u32, i16)> = if p.debut() != 0 && p.goals() == 1 {
        Some((if player_highlight(p.addr(), event::SCORES_TO_CAP_IMPRESSIVE_DEBUT) != 0 { event::SCORES_TO_CAP_IMPRESSIVE_DEBUT } else { event::SCORED_ON_HIS_DEBUT }, c(0x3d)))
    } else if c(0x3d) == 1 {
        Some((0x200f, 1))
    } else if c(0x3f) == 1 {
        Some((0x200b, 1))
    } else if c(0x43) == 1 {
        Some((0x2012, 1))
    } else if redondo(c(0x3f), 10) {
        Some((0x200b, c(0x3f)))
    } else if c(0x3d) == 0x32 || redondo(c(0x3d), 100) {
        Some((0x200a, c(0x3d)))
    } else if c(0x41) != c(0x3d) && (c(0x41) == 0x32 || redondo(c(0x41), 100)) {
        Some((0x200c, c(0x41)))
    } else if c(0x43) != c(0x41) && redondo(c(0x43), 100) {
        Some((0x200d, c(0x43)))
    } else if c(0x45) == 1 || redondo(c(0x45), 5) {
        Some((0x200e, c(0x45)))
    } else {
        None
    };
    if let Some((code, n)) = mark {
        covered!("shot on target mark");
        narrate(call, code, p2e, p27, n);
    }
    if b15 != 0 && tabela1(g.addr()) {
        narrate(call, event::GOALIE_OUT_OF_POSITION, (g.commentary_id() as i8) as u8 as u32, g.side() as u8, b15 as i8 as i16);
    }
    b10 = b10.wrapping_add(1);
    let minute = || m.clock() as i32 / 11;
    let tarde = |d: i32| (0x55..0x5a).contains(&d) || d >= 0x73;
    let k_other = |k: u32| apply_to_side(m.addr(), other as i8, f32::from_bits(k));
    let goal_crowd_reaction = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32| {
        if b16 != 0 && minute() < 0x50 {
            narrate(call, event::LEAD_ON_AWAY_GOALS, u32::MAX, p27, 0);
            k_other(0x3fb9999a);
        } else {
            k_other(0x3fa00000);
        }
    };
    if (m.golden_goal_scored() as u8) != 0 {
        narrate(call, event::GOLDEN_GOAL, u32::MAX, p27, 0);
    } else if b17 != 0 {
        goal_crowd_reaction(call);
    } else {
        let dif = b10 as i32 - b11 as i32;
        let t = minute();
        let fase2 = m.period_end() == 0x3de;
        if dif == 2 && ((t >= 0x46 && fase2) || t >= 0x6a) {
            narrate(call, event::CLINCHING_GOAL, u32::MAX, p27, 0);
            k_other(0x3fc66666);
        } else if (dif == 1 || b16 != 0) && ((t >= 0x50 && fase2) || t >= 0x6e) {
            narrate(call, event::WINNING_GOAL, u32::MAX, p27, 0);
            k_other(0x3fb9999a);
        } else if b10 == b11 && b16 == 0 && t >= 0x46 {
            covered!("shot on target late equaliser");
            let a = count_active(m.addr(), other as i8) as i8;
            let b = count_active(m.addr(), side) as i8;
            let bl = if b < a { read_i8(m.addr() + ((4 + side as isize) as usize)) } else { -1 };
            let d = minute() as i16 as i32;
            let (code, k) = if bl == -1 {
                if tarde(d) { (0x1fd8, 0x3fb9999a) } else { (0x1fd6, 0x3faccccd) }
            } else if tarde(d) {
                (0x1fd9, 0x3fd33333)
            } else {
                (0x1fd7, 0x3fb33333)
            };
            k_other(k);
            narrate(call, code, u32::MAX, p27, bl as i16);
        } else if dif < 0 && dif > -3 && (t >= 0x50 || (t >= 0x46 && b10 == 1) || (t >= 0x3c && b10 == 1 && 1 - b11 as i32 == -2)) {
            narrate(call, if tarde(t as i16 as i32) { event::PULLED_ONE_BACK_LATE } else { event::PULLED_ONE_BACK }, u32::MAX, p27, 0);
        } else {
            goal_crowd_reaction(call);
        }
    }
    if b13 != 0 && b15 == 0 && tabela1(g.addr()) {
        narrate(call, event::KEEPER_ROOTED_TO_HIS_SPOT, (g.commentary_id() as i8) as u8 as u32, g.side() as u8, 0);
    }
    apply_to_team(m.addr(), p.addr(), f32::from_bits(0x3dcccccd));
    let goals = (m.addr() + (0xf5bd + side as isize * 0x36) as usize) as *mut u8;
    *goals = (*goals).wrapping_add(1);
    let r = random(5);
    let manager_8 = || {
        let pt = u(m.addr(), engine::MATCH);
        let t = u(u(pt, if side == 0 { 0x1c } else { 0x20 }), 0x53);
        t != 0 && read_i8(t + nation::FIRST_LANGUAGE) == 8
    };
    let mut done = false;
    if (b10 as i32 - b11 as i32) > r + 2 && random(7) == 0 && manager_8() {
        narrate(call, event::SILENT_OUTCLASSED, u32::MAX, p27, 0);
        done = true;
    }
    if !done && (b10 == b11 || b10 as i32 - 1 == b11 as i32 || b16 != 0) {
        let r1 = random(minute());
        if r1 > random(0x78) && manager_8() {
            narrate(call, event::SILENT_YOUR_NOT_SINGING, u32::MAX, p27, 0);
        }
    }
    let _ = b23;
    m.set_possession_side((other) as i8);
    write_u32(m.addr() + engine::BALL_HOLDER, 0);
    m.set_restart_type(8u8 as i8);
    m.set_kickoff_announced(0u8 as i8);
}

/// `p`'s shot against the other side's keeper (`exe::cm3_match_engine_get_goalkeeper`, save 0x700420). Quality from strength and draws gives the
/// type: wide (0x1fc6..0x1fcb, goal kick), on target; on target, the shot's share against the save decides goal (player
/// counts, hat-trick, career milestones 0x200a..0x2012, score and time commentary, penalty shoot-out
/// `side_of_move`/`apply_foul`), corner, byline or save (keeper highlight `player_highlight`). Compared through the tape (commentary, set
/// piece, 0x716e10, `take_ball` and the foul's calls as units)
/// Original: `shot_on_goal` (0x70a910, match_pl.cpp (5.9 KB), thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn shot_on_goal(p: usize, f: f32) {
    shot_on_goal_injected(MatchPlayer(p), f, &mut |r, t, a| dispatch_shot_calls(r, t, a))
}

/// Unidades da fita do movimento: a 0x68d0d0 recebe o evento 0x82 montado na pilha (confere o conteudo).
pub(crate) static RECORD_MOVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// True while the player-move tape flag is set and a tape is recording.
pub(crate) fn is_recording_move() -> bool {
    RECORD_MOVE.load(std::sync::atomic::Ordering::Relaxed) && is_recording()
}

/// Is (x, y) in the penalty area the side attacks (cols 2..6; rows 10-11 for side 0, 0-1 for side 1)?
pub(crate) fn is_in_attacked_box(side: i8, x: i8, y: i8) -> bool {
    (2..=6).contains(&x) && if side == 0 { (10..=11).contains(&y) } else { (0..=1).contains(&y) }
}

/// Players marked by p that can still be chosen (`can_choose`) on his cell move away (`move_off_ball`) unless +0x107 x +0x104
/// beats random(900)+50.
pub(crate) unsafe fn release_marked_players(m: usize, p: MatchPlayer, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let mut i = 0i8;
    while i < p.marker_count() {
        let q = read_usize(p.addr() + match_player::MARKERS + i as usize * 4);
        if can_choose(m, q, p.cell_x(), p.cell_y()) as u8 != 0 {
            let a = p.moment_movement() as i32;
            let b = p.moment_pace() as i32;
            if a * b <= random(900) + 0x32 {
                call(FN_MATCH_PLAYER_CHOOSE_DEFENSIVE_OFF_BALL_MOVE, q, [0; 5]);
            }
        }
        i = i.wrapping_add(1);
    }
}

/// One-cell step from `de` towards `para` (or stay).
pub(crate) fn step_towards(of: i8, para: i8) -> i8 {
    if of < para {
        of + 1
    } else if of > para {
        of - 1
    } else {
        of
    }
}

/// Player `p` moves one cell (two, if fast) towards (x, y) with action `codigo` (0xf, 0x11, 0x12...): `0x6f09f0` (ret
/// 0x14, `match_pl.cpp`) with the calls that touch things outside the engine injected.
///
/// Injected: `0x6d6f70` narrates, `0x714d40` releases the marked players, `0x6f0630` control, `0x716e10`/`0x716c90`,
/// `0x6cd770` set piece, `0x6cd490` ball out, `0x68d0d0` the event; and those of the injury, the foul and leaving the
/// pitch.
///
/// Already at the target (other than 0xf and 0x100) it only releases the marked players. Without the ball: injury in
/// the challenge (`0x6cfe10`) and, if not facing the target (`0x6fa140`), it only turns (`0x6f4920`, `+0x198` = 0x6f).
///
/// With the ball: the attack from stamina, `+0x19c` and the action, the narration of the approach (0x2156..0x2162), the
/// challenger (`0x6c87e0`) with the foul (`0x6cfc60`/`0x6cfcd0`, as in the challenge, with event 0x82) or the clean
/// contest; if the challenger wins, his move (`0x70d430` in 1) and the end as in the challenge; getting past him,
/// possession, `+0x19c`, the move counts and the action's narrations (0x1f48/0x1f49; 0x2009, 0x20d1..0x20d3, 0x1f4a..
/// in 0x11 and 0x12); losing control (`+0x1d` or random draw), 0x1f42.
///
/// Then it moves on the grid (`+0x215e`, counts and slots per side), the furthest forward (`+0xf596`/`+0xf59a`),
/// releases the marked players, wears (`0x6f56c0`) by distance, by role and by the position marks (`0x5b5270`), and the
/// ball: with it, the ball follows (`+0x8ea7`/`+0x8ea8`, outside `0x6cd490`); without it, if the ball is loose he
/// controls it (0x1f46/0x2113/0x1f60). Finally he turns towards a third of the way to the ball.
#[allow(clippy::cognitive_complexity)]
pub(crate) unsafe fn player_move_injected(p: MatchPlayer, x: i8, y: i8, code: i16, carries_in: u8, mode: u8, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let m = p.engine();
    let side = p.side();
    let other = (side == 0) as u8;
    let par = |q: MatchPlayer| (q.commentary_id() as u32) | ((q.side() as u8) as u32) << 8;
    let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, a3: u32, a4: u32, a5: u32, a7: i8| {
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code | (a7 as u8 as u32) << 16, m.addr() as u32, a3, a4, a5]);
    };
    let tabela1 = |q: MatchPlayer| !q.engine().is_null() && player_table(q.addr()) == 1;
    let add = |q: MatchPlayer, d: i16| q.set_match_rating((q.match_rating()).wrapping_add(d));
    let fixar_19c = |q: MatchPlayer, v: i16| q.set_ball_control(v.clamp(-200, 200));
    let mut carries = carries_in;
    let (ox, oy) = (p.cell_x(), p.cell_y());
    p.set_busy((((p.busy() as u8)).wrapping_add(1)) as i8);
    let mut lost = false;
    if x == ox && y == oy && code != 0xf && code != 0x100 {
        release_marked_players(m.addr(), p, call);
        return;
    }
    let with_ball = || p == m.ball_holder();
    if !with_ball() {
        tackle_injury_with(m, p, code, 0, -1, 1, call);
    }
    if !with_ball() && facing(p.addr(), x, y) == 0 && p.moment_agility() == 0 && p.moment_positioning() == 0 && p.moment_anticipation() == 0 {
        covered!("movement only turns");
        aim_set_facing_direction(p.addr(), p.cell_x(), p.cell_y(), x, y);
        release_marked_players(m.addr(), p, call);
        p.set_action(moves::TURN_ONLY as u16);
        return;
    }
    let mut nx = step_towards(ox, x);
    let mut ny = step_towards(oy, y);
    if !with_ball() {
        let c = p.moment_pace() as i32;
        if c * c > random(1000) {
            nx = step_towards(nx, x);
            ny = step_towards(ny, y);
        }
    }
    'movimento: {
        if !with_ball() {
            break 'movimento;
        }
        covered!("movement with the ball");
        // o ataque
        let d = 10000 - ftol_x87(p.stamina() as f64) as i16 as i32;
        let folego = random(d.wrapping_mul(d) / 50000) as i16;
        if carries != 0 {
            let v = ftol_x87(p.finishing() as f64 + read_f64(rdata::F64_20)) as i16;
            fixar_19c(p, (p.ball_control()).wrapping_add(v));
        }
        let base = read_i16(p.addr() + match code {
            0xf => 0x138,
            0x12 => 0x13e,
            _ => 0x13c,
        }) as i32;
        let mut at = random(base - folego as i32 + p.ball_control() as i32);
        match read_i8(m.addr() + 1) {
            1 | 2 => at += -1 - random(3),
            8 => at += -2 - random(5),
            0x20 => at += -3 - random(8),
            _ => {}
        }
        let c = m.ball_height() as i32;
        at -= random(c * c * c * 50);
        at += random(p.space_on_ball() as i32 / 10 - 0x1e);
        let (mut a, mut b2, mut nota, mut play, mut arriscado) = (0u8, 0u8, 0i16, 0i8, 0i8);
        let e = MatchPlayer(opposition_challenge(m.addr(), p.addr(), side, code as i8, &mut a, &mut b2, &mut nota, &mut play, &mut arriscado, 0));
        if !e.is_null() {
            tackle_injury_with(m, p, code, e.addr(), play as i16, 0, call);
        }
        // the commentary of the approach
        let action = p.action() as i16;
        if !(0xf..=0x12).contains(&action) && !tabela1(p) && random(0x14) == 0 {
            let value = || {
                let t = if side == 0 {
                    let i = ((p.cell_y() as i32 - 0xb).abs() as i8 as i32) * 9 + (p.cell_x() as i32 - 4).abs() as i8 as i32;
                    read_f32(G_CELL_DISTANCE_TABLE + i as usize * 4)
                } else {
                    distance_to_point(p.addr(), 4, 0)
                };
                ftol_x87(t as f64 * read_f32(rdata::F32_9) as f64 + read_f64(rdata::F64_2_5)) as i8
            };
            let v = value();
            let n = if (v as i32 / 5) * 5 < 1 { 1i8 } else { (((value() as i32 / 5) as u8).wrapping_mul(5)) as i8 };
            let (px, py) = (p.cell_x(), p.cell_y());
            let corner_own = (side == 0 && px < 2) || (side == 1 && px > 6);
            let corner_other = (side == 0 && px > 6) || (side == 1 && px < 2);
            let bottom = (side == 0 && py > 7) || (side == 1 && py < 4);
            let middle = (side == 0 && (4..=7).contains(&py)) || (side == 1 && (4..=7).contains(&py));
            let code_n: Option<u32> = if bottom {
                if corner_own {
                    Some(event::IN_LEFT_ATTACK)
                } else if corner_other {
                    Some(event::IN_RIGHT_ATTACK)
                } else if is_in_attacked_box(side, px, py) {
                    None
                } else {
                    Some(event::IN_CENTRAL_ATTACK)
                }
            } else if !middle && (side == 0 || side == 1) {
                // behind (side 0: < 4; side 1: > 7)
                if corner_own {
                    Some(event::IN_LEFT_DEFENCE)
                } else if corner_other {
                    Some(event::IN_RIGHT_DEFENCE)
                } else {
                    Some(event::IN_CENTRAL_DEFENCE)
                }
            } else if (side == 0 && px < 2) || (side == 1 && px > 6) {
                Some(event::IN_LEFT_MIDFIELD)
            } else if corner_other {
                Some(event::IN_RIGHT_MIDFIELD)
            } else if (px as i32 - 4).abs() < 2 && (py == 5 || py == 6) && random(2) != 0 {
                Some(event::IN_CENTRAL_MIDFIELD)
            } else {
                None
            };
            if let Some(cn) = code_n {
                covered!("movement narrated approach");
                narrate(call, cn, p.commentary_id() as u32 , (p.side() as u8) as u32 , u32::MAX, n);
            }
        }
        let at16 = at as i16;
        let mut penalty = false;
        let mut advantage = 0u8;
        if !e.is_null() {
            if !tabela1(e) {
                narrate(call, event::TAKE_ON_OPPONENT, p.commentary_id() as u32 , (p.side() as u8) as u32 , par(e), 0);
            }
            let mut kind = 0u8;
            if !(nota < at16 && random(5) != 0) {
                let (mut cartao, mut grav) = (0u8, 0i8);
                kind = foul_in_engine(m.addr(), e.addr(), p.addr(), play, -1, &mut cartao, &mut grav, &mut advantage);
                if m.live_match() != 0
                    && is_in_attacked_box(side, e.cell_x(), e.cell_y())
                    && (special_code(play) != 0 || advantage != 0 || random(e.match_temper() as i32) < -10)
                    && random(3) != 0
                {
                    narrate(call, event::PENALTY_CLAIM_SOUND, e.commentary_id() as u32 , (e.side() as u8) as u32 , u32::MAX, 0);
                }
                if kind != 0 {
                    if random(0x1e) != 0 || arriscado != 0 {
                        covered!("movement foul punished");
                        punish_move_foul_injected(m, e, p, kind, cartao, grav, arriscado, advantage, play, call);
                        return;
                    }
                    covered!("movement foul only recorded");
                    record_move(m.addr(), play as i16 as u16, e.addr() as u32, p.addr() as u32, 0, kind, p.cell_x() as u8 , p.cell_y() as u8 , cartao, grav as u8);
                }
            }
            if kind == 0 && advantage != 0 {
                penalty = is_in_attacked_box(side, p.cell_x(), p.cell_y()) || arriscado != 0;
            }
            // a disputa limpa
            e.set_action((play as i16) as u16);
            e.set_tackles((e.tackles()).wrapping_add(1));
            let t = player_table(e.addr());
            add(e, if t & 0x30 != 0 && player_table(e.addr()) & 0x880 != 0 { -0x3b } else { -0x46 });
        }
        if p.injury_pending() != 0 {
            lost = true;
        } else if mode != 4 && at16 < 1 {
            let r = random(ftol_x87(p.technique() as f64 * read_f32(rdata::F32_5) as f64 + read_f32(rdata::F32_75) as f64));
            if r == 0 && (e.is_null() || nota < at16) {
                lost = true;
            }
        }
        if lost {
            covered!("movement loses the ball");
            m.set_momentum_b(0u32 as i32);
            m.set_possession_side(0xffu8 as i8);
            write_u32(m.addr() + engine::BALL_HOLDER, 0);
            m.set_shot_pending(0u8 as i8);
            p.set_space_on_ball(0);
            p.set_ball_control(0);
            let r = random(2);
            add(p, -0x96);
            p.set_busy(((r as u8).wrapping_add(1)) as i8);
            narrate(call, event::LOSE_CONTROL_OF_BALL, p.commentary_id() as u32 , (p.side() as u8) as u32 , u32::MAX, 0);
            if random((p.staff().pressure() as i32 + 1) * 0x14) == 0 {
                let r = random(3);
                if adjust_17(p.addr(), (r as u8).wrapping_neg() as i8) != 0 {
                    match_performance(p.addr(), 0);
                }
            }
            break 'movimento;
        }
        if !e.is_null() && at16 <= nota {
            covered!("movement challenger wins");
            challenger_wins_injected(m, p, e, play, nota, at16, advantage, penalty, a, carries, call);
            return;
        }
        // `p` passa
        covered!("movement passes");
        if !is_in_attacked_box(side, p.cell_x(), p.cell_y()) && random(p.match_temper() as i32) < -10 {
            covered!("movement grows");
            let v = p.confidence() as f64 * read_f32(rdata::F32_1_049999952) as f64;
            p.set_confidence(v as f32);
            let minimum = ((25 - p.staff().temperament() as i32) * 2) as f32;
            let v = if v > minimum as f64 { v } else { minimum as f64 };
            p.set_confidence(v as f32);
            if v > read_f64(rdata::F64_100) {
                p.set_confidence(100.0);
            }
            narrate(call, event::BOO_SPECIFIC_PLAYER, u32::MAX, other as u32, u32::MAX, 0);
        }
        m.set_last_possession_side((side as u8) as i8);
        if side != -1 {
            let q = (m.addr() as isize + side as isize + (engine::POSSESSION_COUNTER as isize)) as *mut u8;
            *q = (*q).wrapping_add(1);
            let o2 = (m.addr() + engine::POSSESSION_COUNTER + other as usize) as *mut u8;
            if (*o2 as i8) > 0 {
                *o2 = (*o2).wrapping_sub(10);
            }
        }
        let q = (m.addr() as isize + side as isize + (engine::POSSESSION_COUNTER as isize)) as *mut u8;
        *q = (*q).wrapping_add(5);
        let limit_rating = (nota as i32 + 0x32).max(0xfa);
        let v = (at16 as i32 - limit_rating) as f64 + (p.technique() as f64 * p.dribbling() as f64);
        let delta = if (read_f32(rdata::F32_0) as f64) < v { 0 } else { ftol_x87(v) as i16 };
        fixar_19c(p, (p.ball_control()).wrapping_add(delta));
        let home = (m.cell(p.cell_x(), p.cell_y()).addr() + grid_cell::OCCUPANT_COUNT + other as usize) as *const u8;
        if *home == 0 {
            fixar_19c(p, (p.ball_control()).wrapping_add(0x32));
        }
        let sum = |k: u32| {
            m.set_momentum_a(((m.momentum_a() as u32).wrapping_add(k)) as i32);
            m.set_momentum_b(((m.momentum_b() as u32).wrapping_add(k)) as i32);
        };
        if e.is_null() {
            add(p, 9);
            sum(0x24);
        } else if code == 0xf {
            e.set_busy((((e.busy() as u8)).wrapping_add(b2)) as i8);
            add(p, 0x4b);
            p.set_dribbles((p.dribbles()).wrapping_add(1));
            sum(300);
        } else {
            let k = if (b2 as i8) > 2 { b2 } else { 2 };
            e.set_busy((((e.busy() as u8)).wrapping_add(k)) as i8);
            if tabela1(e) {
                write_u8(m.addr() + engine::GOALKEEPER_DRIBBLED, 1);
                sum(200);
            } else {
                sum(400);
            }
            add(p, 100);
            p.set_dribbles((p.dribbles()).wrapping_add(1));
            if random((p.match_form() as i32 + 1) * 0x14) == 0 {
                let r = random(5);
                if adjust_17(p.addr(), r as i8) != 0 {
                    match_performance(p.addr(), 0);
                }
            }
        }
        m.set_ball_height(0u8 as i8);
        move_action_commentary_injected(m, p, e, code, nx, ny, carries, mode, call);
        let _ = &mut carries;
    }
    grid_step_injected(m, p, ox, oy, nx, ny, lost, call);
}

/// Commentary for the action of a player passing with the ball (codes 0xf, 0x11, 0x12) by area, flank, marker and
/// keeper.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn move_action_commentary_injected(m: Engine, p: MatchPlayer, e: MatchPlayer, code: i16, x: i8, y: i8, carries_in: u8, mode: u8, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let side = p.side();
    let other = (side == 0) as u8;
    let par = |q: MatchPlayer| (q.commentary_id() as u32) | ((q.side() as u8) as u32) << 8;
    let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, a5: u32| {
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code, m.addr() as u32, (p.commentary_id() as u32), side as u8 as u32, a5]);
    };
    let tabela1 = |q: MatchPlayer| !q.engine().is_null() && player_table(q.addr()) == 1;
    let (px, py) = (p.cell_x(), p.cell_y());
    let mut carries = carries_in;
    let defesa_400 = || read_u32(m.addr() + engine::TACTICS_FLAGS + other as usize * formation_fields::SIZE) & 0x400 != 0;
    // the commentary with the challenger (0x2173 by +0x71, 0x1f4a; with the goalkeeper 0x1f55/0x2158)
    let com_desafiante = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32| {
        let cod = if !tabela1(e) {
            let v = p.acceleration();
            let strong = v > read_f32(rdata::F32_15) || (v as f64 - e.acceleration() as f64) > read_f32(rdata::F32_10) as f64;
            if strong && random(ftol_x87(p.dribbling() as f64)) < random(0x1e) { 0x2173 } else { 0x1f4a }
        } else if is_in_attacked_box(side, px, py) {
            0x1f55
        } else {
            0x2158
        };
        narrate(call, cod, par(e));
    };
    // the tree without a challenger, starting from the target
    let sem_desafiante = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32| {
        if is_in_attacked_box(side, x, y) && !is_in_attacked_box(side, px, py) {
            narrate(call, event::BRINGS_BALL_INTO_AREA, u32::MAX);
            return;
        }
        if off_centre(x) != 0 && ((side == 0 && y == 0xb && py < 0xb) || (side == 1 && y == 0 && py > 0)) {
            narrate(call, event::GETS_TO_THE_BYLINE_NEW, u32::MAX);
            return;
        }
        if (side == 0 && y == 6 && py < 6) || (side == 1 && y == 5 && py > 5) {
            narrate(call, event::CROSSES_HALFWAY_LINE, u32::MAX);
            return;
        }
        if (side == 0 && py < 6 && py > y) || (side == 1 && py >= 6 && y > py) {
            narrate(call, event::FORCED_BACK, u32::MAX);
            return;
        }
        if ((side == 1 && py < 3) || (side == 0 && py > 8)) && (px < 2 || px > 6) && off_centre(x) == 0 {
            narrate(call, event::CUTS_INSIDE, u32::MAX);
            return;
        }
        if off_centre(x) != 0 && ((side == 0 && x < px && x < 2) || (side == 1 && px < x && x > 6)) {
            narrate(call, event::TAKES_BALL_TO_LEFT, u32::MAX);
            return;
        }
        if off_centre(x) != 0 && ((side == 0 && px < x && x > 6) || (side == 1 && x < px && x < 2)) {
            narrate(call, event::TAKES_BALL_TO_RIGHT, u32::MAX);
            return;
        }
        let q = p.markers();
        if q != 0 && read_i8(q + match_player::CELL_X) == px && read_i8(q + match_player::CELL_Y) == py {
            let c = read_i8(q + match_player::MOMENT_POSITIONING) as i32;
            if random(3) < c && read_i8(q + match_player::BUSY) < 2 {
                covered!("movement narrates the marker");
                narrate(call, event::RUN_WITH_BALL_OPP_IN_CLOSE_ATTENTION, (read_u8(q + match_player::COMMENTARY_ID) as u32) | (other as u32) << 8);
                return;
            }
        }
        let action = p.action() as i16;
        if action == 0x12 || action == 0x11 {
            narrate(call, event::RUN_WITH_BALL_AGAIN, u32::MAX);
        } else if is_in_attacked_box(side, px, py) {
            narrate(call, event::RUN_WITH_BALL_IN_DANGER_AREA, u32::MAX);
        } else if limit(other, py) != 0 {
            narrate(call, event::BRING_BALL_OUT_OF_DEFENCE, u32::MAX);
        } else {
            narrate(call, event::RUN_WITH_BALL_NORMAL, u32::MAX);
        }
    };
    match code {
        0xf => {
            if e.is_null() {
                narrate(call, event::TURN, u32::MAX);
            } else {
                narrate(call, event::TURN_OPPONENT, par(e));
            }
        }
        0x11 => {
            if is_in_attacked_box(side, px, py) || (side == 1 && py > 5) || (side == 0 && py < 6) {
                carries = 0;
            }
            if mode == 4 {
                covered!("movement 0x11 mode 4");
                narrate(call, if (p.action() as i16) != moves::TURN as i16 { event::START_SHOOTOUT_RUN_UP } else { event::RUN_WITH_BALL_NORMAL }, u32::MAX);
            } else if e.is_null() {
                if carries == 0 || !(smallest_distance(m.addr(), other as i8, px, py, 1) as f64 > read_f64(rdata::F64_1_5)) {
                    sem_desafiante(call);
                } else {
                    narrate(call, if defesa_400() { event::BREAKS_THE_OFFSIDE_TRAP } else { event::CLEAN_THROUGH }, u32::MAX);
                }
            } else {
                com_desafiante(call);
                if carries != 0 && smallest_distance(m.addr(), other as i8, px, py, 1) as f64 > read_f64(rdata::F64_1_5) {
                    narrate(call, if defesa_400() { event::BREAKS_THE_OFFSIDE_TRAP } else { event::CLEAN_THROUGH }, u32::MAX);
                }
            }
        }
        0x12 => {
            if is_in_attacked_box(side, px, py) || mode == 4 {
                carries = 0;
            }
            if !e.is_null() {
                com_desafiante(call);
                if carries != 0
                    && ((side == 1 && py < 3) || (side == 0 && py > 8))
                    && smallest_distance(m.addr(), other as i8, px, py, 1) as f64 > read_f64(rdata::F64_1_5)
                {
                    if defesa_400() && random(2) == 0 {
                        narrate(call, event::BREAKS_THE_OFFSIDE_TRAP, u32::MAX);
                    } else {
                        narrate(call, event::CLEAN_THROUGH, u32::MAX);
                    }
                }
            } else {
                sem_desafiante(call);
            }
        }
        _ => {
            // the original shows the error box (”unknown action”) and clears 0xb67a34
            write_u32(G_MOUSE_LEFT_BUTTON_DOWN, 0);
        }
    }
}

/// The challenger e wins the contest in a move (like the tackle, with other commentary and p's fatigue).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn challenger_wins_injected(m: Engine, p: MatchPlayer, e: MatchPlayer, play: i8, rating: i16, at: i16, advantage: u8, penalty: bool, a: u8, carries: u8, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, a3: u32, a4: u32, a5: u32| {
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code, m.addr() as u32, a3, a4, a5]);
    };
    let par = |q: MatchPlayer| (q.commentary_id() as u32) | ((q.side() as u8) as u32) << 8;
    let zero = |q: MatchPlayer| (q.side() == 0) as u32;
    let side = p.side();
    let narrated = (special_code(play) != 0 || advantage != 0 || random(e.match_temper() as i32) < -10)
        && is_in_attacked_box((e.side() == 0) as i8, e.cell_x(), e.cell_y())
        && random(2) == 0;
    if narrated {
        covered!("movement narrates foul in the box");
        narrate(call, foul_commentary_code(play), e.commentary_id() as u32 , (e.side() as u8) as u32 , par(p));
        let code = match random(0x32) {
            1 => 0x20ea,
            0 | 2 | 4 | 6 | 8 | 10 => 0x20eb,
            _ => 0x20e8,
        };
        narrate(call, code, u32::MAX, zero(e), u32::MAX);
    } else {
        let code = match play {
            1 => {
                covered!("movement save");
                if save_shot_injected(e, rating.wrapping_sub(at), &mut |rotina, this, x| {
                    if rotina == 0x6d6f70 {
                        call(rotina, this, [x[0], x[1], x[2], x[3], (x[4] & 0xff) | 0xff00])
                    } else {
                        call(rotina, this, x)
                    }
                }) == 0
                {
                    return;
                }
                0
            }
            0x13 | 0x21 | 0x2d => 0x1f62,
            0x22 | 0x2c => 0x2150,
            0x29 => 0x1f61,
            0x2a | 0x2b => 0x1f64,
            _ => 0,
        };
        if code != 0 {
            narrate(call, code, e.commentary_id() as u32 , (e.side() as u8) as u32 , par(p));
        }
    }
    call(FN_MATCH_PLAYER_TAKE_POSSESSION, e.addr(), [0; 5]);
    // `p` loses: more in his own area
    if is_in_attacked_box((side == 0) as i8, p.cell_x(), p.cell_y()) {
        covered!("movement loses in the box");
        p.set_match_rating((p.match_rating()).wrapping_sub(0xfa));
        if random(p.staff().pressure() as i32 * 0x1e + 0x14) == 0 {
            let r = random(3);
            if adjust_17(p.addr(), (r as u8).wrapping_neg() as i8) != 0 {
                match_performance(p.addr(), 0);
            }
        }
    } else if (side == 0 && p.cell_y() < 3) || (side == 1 && p.cell_y() > 8) {
        p.set_match_rating((p.match_rating()).wrapping_sub(100));
    } else {
        p.set_match_rating((p.match_rating()).wrapping_sub(0x14));
    }
    e.set_ball_control(rating.wrapping_sub(at).wrapping_sub(200).clamp(-200, 200));
    let mut controlled = false;
    let limit = match play {
        0x13 => 400,
        0x21 | 0x2d => 0xfa,
        _ => 100,
    };
    if e.ball_control() < limit && m.ball_height() != ball_height::IN_THE_AIR && m.ball_height() != ball_height::HELD_BY_GOALKEEPER {
        covered!("movement ball breaks loose");
        call(FN_CM3_MATCH_ENGINE_MOVE_BALL_TO_CELL, m.addr(), [((p.cell_x() as u8) as u32), ((p.cell_y() as u8) as u32), 1 | zero(p) << 8, 0, 0]);
        if m.restart_type() == restart::OPEN_PLAY {
            let mut k = 3;
            k -= (e.moment_work_rate() as i32 > random(10)) as i32;
            k -= (e.moment_agility() as i32 > random(10)) as i32;
            e.set_busy((random(k) as u8) as i8);
            controlled = true;
        } else if penalty {
            call(FN_MATCH_PLAYER_HANDLE_SUSPECTED_DIVE, p.addr(), [0; 5]);
        }
    } else {
        if (0..4).contains(&m.ball_height()) {
            m.set_ball_height(ball_height::ON_GROUND);
        }
        let (x, y) = (p.cell_x(), p.cell_y());
        if e.side() == 0 && m.ball_height() != ball_height::HELD_BY_GOALKEEPER {
            aim_set_facing_direction(e.addr(), x, y, 4, if y < 9 { y + 3 } else { 11 });
        } else {
            aim_set_facing_direction(e.addr(), x, y, 4, if y < 4 { 0 } else { y - 3 });
        }
        let minute = (m.clock() as i32 / 11) as i8;
        let (contas, draw) = if play == 0x15 { ((7, 8), 0x37) } else { ((4, 5), 0x41) };
        let average = if read_i8(e.addr() + contas.0) != 0 { ((read_u8(e.addr() + contas.1) as u32) as f64 / (read_u8(e.addr() + contas.0) as u32) as f64) as f32 } else { 0.0 };
        if minute > (random(0x14) + draw) as u8 as i8 {
            let goals = read_i8(m.addr() + (if e.side() != 0 { 0xf5bd } else { 0xf5f3 }));
            let attempts = if play == 0x15 { (e.challenges_won() as u32) > 3 && (e.key_challenges_won() as i8) != 0 } else { (e.key_tackles() as u32) > 1 };
            if goals == 0 && average as f64 > read_f64(rdata::F64_0_725) && attempts && e.match_rating() > 0x1a5e && e.tackle_rate_narrated() == 0 {
                covered!("movement success average");
                narrate(call, if play == 0x15 { event::DEFENDER_SOLID_IN_AIR } else { event::DEFENDER_SOLID_AS_A_ROCK }, e.commentary_id() as u32 , (e.side() as u8) as u32 , par(p));
                e.set_tackle_rate_narrated((1) as i8);
            }
        }
    }
    e.set_tackles_won((e.tackles_won()).wrapping_add(1));
    let mm = e.engine();
    let t = |_: ()| if !mm.is_null() { player_table(e.addr()) } else { 0 };
    let far = t(()) & 4 == 0 && t(()) & 2 == 0;
    let mut gain: i16 = if controlled { 0x78 } else { 0xc8 };
    if far {
        gain <<= 1;
    }
    let py = p.cell_y();
    let in_row = match side {
        0 | 1 => py < 3 || py > 8,
        _ => false,
    };
    if !in_row {
        gain = ftol_x87(gain as f64 * read_f64(rdata::F64_0_85)) as i16;
    }
    e.set_match_rating((e.match_rating()).wrapping_add(gain));
    let target = if e.side() != 0 { 0xb } else { 0 };
    let i = ((e.cell_y() as i32 - target).abs() as i8 as i32) * 9 + (e.cell_x() as i32 - 4).abs() as i8 as i32;
    let near = !(read_f32(G_CELL_DISTANCE_TABLE + i as usize * 4) as f64 > read_f64(rdata::F64_1));
    if carries != 0 || near || behind_the_extreme(mm.addr(), e.addr()) != 0 {
        covered!("movement challenger bonus");
        e.set_match_rating((e.match_rating()).wrapping_add(300));
        e.set_key_tackles((e.key_tackles()).wrapping_add(1));
        if random(e.match_form() as i32 * 0x1e + 0x32) == 0 {
            let r = random(5);
            if adjust_17(e.addr(), r as i8) != 0 {
                match_performance(e.addr(), 0);
            }
        }
    }
    p.set_busy((((p.busy() as u8)).wrapping_add(a)) as i8);
    if controlled && random(7) == 0 {
        narrate(call, event::BALL_GOES_LOOSE, e.commentary_id() as u32 , (e.side() as u8) as u32 , u32::MAX);
    }
}

/// Punishes e's foul on p during a move (like punish_challenger_foul_injected, with event 0x82 and the set-piece mark
/// at the end).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn punish_move_foul_injected(m: Engine, e: MatchPlayer, p: MatchPlayer, mut kind: u8, card: u8, grav: i8, risky: i8, advantage: u8, play: i8, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, a3: u32, a4: u32, a5: u32| {
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code, m.addr() as u32, a3, a4, a5]);
    };
    let par = |q: MatchPlayer| (q.commentary_id() as u32) | ((q.side() as u8) as u32) << 8;
    let zero = |q: MatchPlayer| (q.side() == 0) as u32;
    let side = p.side();
    let mut weight = 0f32;
    engine_punish_move(m.addr(), e.addr(), p.addr(), &mut kind, card as i8, grav, risky as u8, &mut weight, advantage);
    narrate(call, foul_commentary_code(play), e.commentary_id() as u32 , (e.side() as u8) as u32 , par(p));
    let colour: i32 = match kind {
        2 => 0x1ff9,
        3 => 0x1ff7,
        4 => 0x1ff8,
        5 => 0x1ff6,
        _ => {
            if grav as i32 > random(7) + 2 { 0x210a } else { -1 }
        }
    };
    let sound: u32;
    if kind == 7 {
        sound = 0x1f79;
        m.set_restart_type(restart::INDIRECT_FREE_KICK);
    } else if is_in_attacked_box(side, p.cell_x(), p.cell_y()) {
        covered!("movement penalty");
        if colour as i16 == -1 {
            match random(4) {
                0 => narrate(call, event::PENALTY_APPEAL_TURNED_BUT_GIVEN_BY_LINESMAN, u32::MAX, (p.side() as u8) as u32 , u32::MAX),
                1 => narrate(call, event::PENALTY_APPEAL_GIVEN_ALSO_BY_LINESMAN, u32::MAX, (p.side() as u8) as u32 , u32::MAX),
                _ => {}
            }
        }
        sound = 0x1f7a;
        m.set_restart_type(restart::PENALTY);
        m.set_fouled_player(p.addr());
        e.set_match_rating((e.match_rating()).wrapping_sub(500));
        if random(e.staff().pressure() as i32 + 6) == 0 {
            let r = random(8);
            if adjust_17(e.addr(), (r as u8).wrapping_neg() as i8) != 0 {
                match_performance(e.addr(), 0);
            }
        }
        narrate(call, event::RESTART_PENALTY, u32::MAX, (p.side() as u8) as u32 , u32::MAX);
    } else {
        sound = 0x1f79;
        m.set_restart_type(restart::FREE_KICK);
    }
    let sent_off = matches!(kind, 3..=6);
    if colour as i16 > -1 {
        // event 0x82 (card 4/5 for reasons 5, 10, 11 and the player’s history)
        let v = ftol_x87(exe::playerstats_get_stat(read_usize(G_PLAYER_STATS + 0), e.player(), 0xb, 2, 6.5)) as i8;
        let base = read_i32(G_STAFF_COUNT);
        let list = if !m.is_null() { m.event_list() } else { 0 };
        if list != 0
            && (kind == 5 || kind == 4)
            && (card == 0xa || card == 5 || card == 0xb)
            && !e.staff().is_null()
            && *(e.staff().addr() as *const i32) < base
            && (p.staff().is_null() || read_i32(p.staff().addr()) < base)
            && e.club() != 0
            && exe::human_manager_is_human_club(e.club(), 0, 1, 0, 0) == 0
            && (e.staff().professionalism() as i32) < v as i32 + 10
        {
            let person = e.player();
            let k = 0xfu8.wrapping_sub(v as u8);
            if person.aggression() > (random(5) as u8).wrapping_add(k) as i8
                && person.dirtiness() > (random(5) as u8).wrapping_add(k) as i8
                && person.current_reputation() > (random(0xdac) + 3000) as i16
                && v as i32 > random(3) + 1
            {
                covered!("movement event 0x82");
                let mut ev = [0u8; 0x19];
                ev[0..4].copy_from_slice(&*(e.staff().addr() as *const [u8; 4]));
                ev[4..8].copy_from_slice(&*(e.club() as *const [u8; 4]));
                ev[0xd] = side as u8;
                ev[0xf..0x13].copy_from_slice(&u32::MAX.to_le_bytes());
                ev[0x13..0x15].copy_from_slice(&0x82u16.to_le_bytes());
                ev[0x15..0x19].copy_from_slice(&*(p.staff().addr() as *const [u8; 4]));
                request_buffers(&[(ev.as_ptr() as usize, 0x19)], &[]);
                call(FN_LLIST_ADD_TAIL, list, [0, 0x19, 0, 0, 0]);
            }
        }
        if (play == 0x2c || play == 0x2f) && advantage != 0 {
            narrate(call, if play == 0x2f { event::PLAY_ACTING_ELBOW } else { event::PLAY_ACTING }, p.commentary_id() as u32 , (p.side() as u8) as u32 , par(e));
            if sent_off || sound == 0x1f7a {
                e.set_sent_off(1);
            }
        }
        if random(4) == 0 {
            let x = random(grav as i32);
            if x > random(0x14) {
                let t = m.r#match();
                let club = Club(read_usize(t + (if e.side() == 0 { 0x20 } else { 0x1c })));
                let k = club.nation().addr();
                if k != 0 && read_i8(k + nation::FIRST_LANGUAGE) == 8 {
                    narrate(call, event::SILENT_OFF_OFF_OFF, 0, 0, u32::MAX);
                }
            }
            narrate(call, event::REFEREE_CALLS_PLAYER_OVER, e.commentary_id() as u32 , (e.side() as u8) as u32 , u32::MAX);
        }
        narrate(call, colour as u32, e.commentary_id() as u32 , (e.side() as u8) as u32 , u32::MAX);
        if sent_off {
            covered!("movement sending off");
            player_left_pitch_with(m, e, 0, call);
        }
    }
    if sound != 0x1f7a {
        let c = MatchPlayer(choose_taker(m.addr(), side, m.restart_type(), 0));
        if c.is_null() {
            narrate(call, sound, 0xff, (p.side() as u8) as u32 , u32::MAX);
        } else {
            if kind == 7 {
                narrate(call, event::RESTART_INDIRECT_FREEKICK, c.commentary_id() as u32 , (p.side() as u8) as u32 , u32::MAX);
            } else {
                narrate(call, sound, 0xff, (p.side() as u8) as u32 , u32::MAX);
            }
            let far = (side == 1 && p.cell_y() < 4) || (side == 0 && p.cell_y() > 7);
            if sound == 0x1f79 && advantage == 0 && far {
                if kind == 7 {
                    if !is_in_attacked_box(side, p.cell_x(), p.cell_y()) {
                        narrate(call, event::FREE_KICK_CHANCE_INDIRECT, c.commentary_id() as u32 , (p.side() as u8) as u32 , u32::MAX);
                    }
                } else if (2..=6).contains(&p.cell_x()) {
                    narrate(call, event::FREE_KICK_CHANCE_CENTRAL, c.commentary_id() as u32 , (p.side() as u8) as u32 , u32::MAX);
                } else {
                    narrate(call, event::FREE_KICK_CHANCE_WIDE, c.commentary_id() as u32 , (p.side() as u8) as u32 , u32::MAX);
                }
            }
        }
    }
    if special_code(play) == 0 {
        let extra = sent_off || sound == 0x1f7a;
        if advantage != 0 {
            narrate(call, event::LOOKED_LIKE_A_DIVE, p.commentary_id() as u32 , (p.side() as u8) as u32 , u32::MAX);
            if kind == 4 || kind == 5 {
                e.set_sent_off(1);
            }
            if extra && random(2) == 0 {
                narrate(call, event::TEAM_ARGUES_WITH_REFEREE, u32::MAX, zero(p), u32::MAX);
            }
        } else if random(9) == 0 {
            narrate(call, event::HARSH_DECISION, u32::MAX, zero(p), u32::MAX);
            if random(3) == 0 {
                narrate(call, event::REFEREES_A_WANKER, u32::MAX, zero(p), u32::MAX);
            }
            if extra && random(2) == 0 {
                narrate(call, event::TEAM_ARGUES_WITH_REFEREE, u32::MAX, zero(p), u32::MAX);
            }
        }
        apply_to_team(m.addr(), e.addr(), weight);
        call(FN_MATCH_PLAYER_REACT_TO_FOUL_DECISION, e.addr(), [0; 5]);
    }
    m.set_ball_x(((p.cell_x() as u8)) as i8);
    m.set_ball_y(((p.cell_y() as u8)) as i8);
    m.set_possession_side(((p.side() as u8)) as i8);
    m.set_ball_holder(MatchPlayer((0) as usize));
    e.set_match_rating((e.match_rating()).wrapping_sub(0x19));
}

/// Grid step and aftermath of a move: cell slots (`engine::GRID`), furthest-forward player, marked players, fatigue, ball and
/// facing.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn grid_step_injected(m: Engine, p: MatchPlayer, ox: i8, oy: i8, nx: i8, ny: i8, lost: bool, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, a3: u32, a4: u32| {
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code, m.addr() as u32, a3, a4, u32::MAX]);
    };
    let side = p.side();
    // off the pitch with the ball: the ball is out below, and he stays on the edge's square
    let step = (nx, ny);
    let (nx, ny) = on_the_pitch(nx, ny);
    if p.cell_x() != nx || p.cell_y() != ny {
        leave_cell(p, m.cell(p.cell_x(), p.cell_y()));
        enter_cell(p, m.cell(nx, ny));
    }
    p.set_cell_x((nx as u8) as i8);
    p.set_cell_y((ny as u8) as i8);
    if side == 0 {
        let q = m.furthest_forward();
        let qy = if q == 0 { -1 } else { read_i8(q + match_player::CELL_Y) };
        if ny > qy {
            m.set_furthest_forward(p.addr());
        }
    } else if side == 1 {
        let q = m.furthest_forward_side1();
        let qy = if q == 0 { 9 } else { read_i8(q + match_player::CELL_Y) };
        if ny < qy {
            m.set_furthest_forward_side1(p.addr());
        }
    }
    release_marked_players(m.addr(), p, call);
    if p.position() >= 0 {
        let mut k: f32 = match read_i8(m.addr() + 1) {
            1 => 1.4,
            2 => 1.2,
            4 | 0x10 => 1.05,
            8 => 1.45,
            0x20 => 1.15,
            0x40 => 1.1,
            _ => 1.0,
        };
        match m.weather() {
            3 => k = (k as f64 * read_f32(rdata::F32_1_049999952) as f64) as f32,
            4 => k = (k as f64 * read_f32(rdata::F32_1_100000024) as f64) as f32,
            _ => {}
        }
        let dy = (p.cell_y() as i32 - oy as i32).abs() as i8 as i32;
        let dx = (p.cell_x() as i32 - ox as i32).abs() as i8 as i32;
        let t = read_f32(G_CELL_DISTANCE_TABLE + (dy * 9 + dx) as usize * 4) as f64;
        let d5 = p.stamina_attribute() as f64;
        let f = (read_f64(rdata::F64_5) - (d5 * read_f64(rdata::F64_0_5) + read_f64(rdata::F64_15)) * read_f64(rdata::F64_0_1666666667)) + read_f64(rdata::F64_2);
        k = (t * f * k as f64) as f32;
        let role_b = if !m.is_null() { table_b(m.addr(), p.addr()) } else { 0 };
        let role = if !m.is_null() { player_table(p.addr()) } else { 0 };
        if role_b != role {
            let class = |t: u16| -> i8 {
                if t & 1 != 0 {
                    0
                } else if t & 4 != 0 {
                    1
                } else if t & 8 != 0 {
                    2
                } else if t & 0x10 != 0 {
                    3
                } else if t & 0x20 != 0 {
                    4
                } else if t & 0x40 != 0 {
                    5
                } else {
                    3
                }
            };
            let a = class(if !m.is_null() { player_table(p.addr()) } else { 0 });
            let c = class(if !m.is_null() { table_b(m.addr(), p.addr()) } else { 0 });
            let kk = if (a as i32 - c as i32).abs() as u8 as i8 > 1 {
                0x968928
            } else if (if !m.is_null() { player_table(p.addr()) } else { 0 }) & 4 == 0 && (if !m.is_null() { table_b(m.addr(), p.addr()) } else { 0 }) & 4 == 0 {
                0x968978
            } else {
                0x968980
            };
            k = ((read_f64(kk) - d5 * read_f64(rdata::F64_0_005)) * k as f64) as f32;
        }
        let tactic = m.addr() + engine::TACTICS + side as usize * formation_fields::SIZE;
        let marks = position_marks(tactic, p.position());
        if marks & 0x8000 != 0 || (position_marks(tactic, p.position()) & 0x2000 != 0 && *((m.addr() + side as usize * formation_fields::SIZE + engine::TACTICS_FLAGS) as *const u32) & 0x100 != 0) {
            k = ((read_f64(rdata::F64_1_55) - d5 * read_f64(rdata::F64_0_025)) * k as f64) as f32;
        }
        tire_fatigue(p.addr(), k, -1);
    }
    if p == m.ball_holder() || lost {
        m.set_ball_x(step.0);
        m.set_ball_y(step.1);
        let (bx, by) = (m.ball_x(), m.ball_y());
        if !(bx >= 0 && by >= 0 && by < 0xc && bx < 9) {
            covered!("movement ball out");
            call(FN_CM3_MATCH_ENGINE_BALL_OUT_OF_PLAY, m.addr(), [side as u8 as u32, 0, 0, 0, 0]);
        }
    } else if m.ball_height() < 5
        && m.ball_transit_ticks() == 0
        && m.possession_side() == -1
        && m.ball_x() == p.cell_x()
        && m.ball_y() == p.cell_y()
        && p.addr() != m.set_piece_taker()
        && p.addr() != m.passer()
    {
        let q = m.set_piece_taker();
        if q != 0 {
            if read_i8(q + match_player::SIDE) != side {
                covered!("movement steals the loose ball");
                narrate(call, event::INTERCEPT_THROUGH_BALL, p.commentary_id() as u32 , side as u8 as u32);
                call(FN_MATCH_PLAYER_TAKE_POSSESSION, p.addr(), [0; 5]);
                p.set_match_rating((p.match_rating()).wrapping_add(0x1c));
            }
        } else {
            covered!("movement controls the loose ball");
            aim_set_facing_direction(p.addr(), p.cell_x(), p.cell_y(), 4, if side != 0 { 0 } else { 0xb });
            let (px, py) = (p.cell_x(), p.cell_y());
            let goal = m.shot_rebound() != 0 && (3..=5).contains(&px) && ((side == 0 && py >= 10) || (side == 1 && py <= 1));
            narrate(call, if goal { event::LOOSE_BALL_IN_AREA } else { event::PICK_UP_FREE_BALL }, p.commentary_id() as u32 , side as u8 as u32);
            m.set_ball_height(ball_height::ON_GROUND);
            call(FN_MATCH_PLAYER_TAKE_POSSESSION, p.addr(), [0; 5]);
            p.set_match_rating((p.match_rating()).wrapping_add(4));
        }
    }
    // turns a third of the way toward the ball
    if p == m.ball_holder() {
        return;
    }
    let ball_y = m.ball_y() as i32;
    let q = m.set_piece_taker();
    let owner = m.possession_side();
    let near: bool = if side == 0 {
        if owner == 1 {
            true
        } else if p.addr() == q {
            false
        } else if owner != 0 && (q == 0 || read_i8(q + match_player::SIDE) != 0) {
            p.cell_y() < 6
        } else {
            false
        }
    } else if owner == 0 {
        false
    } else {
        !(p.addr() != q && owner != side && (q == 0 || read_i8(q + match_player::SIDE) != side) && side == 1 && p.cell_y() >= 6)
    };
    let dy = if near { ball_y + ny as i32 } else { ball_y + ny as i32 + 0xb };
    let dx = m.ball_x() as i32 + 4 + nx as i32;
    aim_set_facing_direction(p.addr(), p.cell_x(), p.cell_y(), (dx / 3) as i8, (dy / 3) as i8);
}

/// Rust-mode dispatcher for move calls: marked player off-ball move (`move_off_ball`), event 0x82 (0x68d0d0), else as the
/// tackle.
pub(crate) unsafe fn dispatch_move_calls(routine: usize, this: usize, a: [u32; 5]) -> u32 {
    match routine {
        0x714d40 => {
            exe::match_player_choose_defensive_off_ball_move(this);
            0
        }
        0x68d0d0 => dispatch_injury_list_call(routine, this, a),
        _ => dispatch_tackle_calls(routine, this, a),
    }
}

/// the player moves one cell (two, if fast) towards (x, y) with the given action. Without the ball, the tackle injury
/// and, if not facing the target, only turns. With the ball: the attack from stamina and action, the approach
/// commentary, the challenger (foul with event 0x82, clean contest), possession and the action commentary; then the
/// grid, the furthest forward, the marked players released, wear from the position's marks and the ball (follows it or
/// takes the loose one). Compared through the tape (commentary, `move_off_ball`, control, set piece, ball out, the event and
/// the injury and foul calls as units)
/// Original: `player_move` (0x6f09f0, match_pl.cpp (9 KB), thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn player_move(p: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> u32 {
    player_move_injected(MatchPlayer(p), a1 as u8 as i8, a2 as u8 as i8, a3 as u16 as i16, a4 as u8, a5 as u8, &mut |r, t, a| dispatch_move_calls(r, t, a));
    0
}

/// Comparer for `player_move`: original vs Rust player move over a call tape with masks; registers and returns the result.
pub(crate) unsafe fn compare_player_move(p: MatchPlayer, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> u32 {
    use std::sync::atomic::Ordering::Relaxed;
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> u32>(IDX_PLAYER_MOVE);
    let m = p.engine();
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.extend([(m.addr(), ENGINE_SIZE), (G_MOUSE_LEFT_BUTTON_DOWN, 4), (G_CONTRACT_LOOKUP_RESULT, 4)]);
    let t = Fixture(m.r#match());
    for club in [t.home_club(), t.away_club()] {
        reg.extend(club_rows(club.addr()));
    }
    let write = RECORD_716.swap(true, Relaxed);
    let a7 = RECORD_A7.swap(true, Relaxed);
    let mov = RECORD_MOVE.swap(true, Relaxed);
    let mut fix = false;
    let (r, _, igual, sequencia, k) = compare_com_fita(reg, || o(p.addr(), a1, a2, a3, a4, a5), |chamar| {
        fix = crate::comparison::with_fix_check(|| player_move_injected(p, a1 as u8 as i8, a2 as u8 as i8, a3 as u16 as i16, a4 as u8, a5 as u8, &mut |rotina, this, args| {
            let mask = match rotina {
                0x6d6f70 => [0xff_ffff, u32::MAX, 0xff, 0xff, 0xff],
                0x6cd770 => [0xff, 0xff, 0xffff, 0xff, u32::MAX],
                0x6cd490 => [0xff, 0, 0, 0, 0],
                0x62ed70 => [u32::MAX, 0, 0, 0, 0],
                0x6d0980 => [0xff, 0xff, u32::MAX, u32::MAX, 0],
                0x897760 => [u32::MAX, 0xff, u32::MAX, 0, 0],
                0x68d0d0 => [0, u32::MAX, 0, 0, 0],
                0x6e1aa0 | 0x716c90 | 0x6f0630 | 0x714d40 => [0, 0, 0, 0, 0],
                _ => [0xff, 0, 0, 0, 0],
            };
            chamar(rotina, this, args, mask)
        })).1;
        0
    });
    RECORD_MOVE.store(mov, Relaxed);
    RECORD_A7.store(a7, Relaxed);
    RECORD_716.store(write, Relaxed);
    // the fixes of the squares (0x6f3a60, 0x6f46b0, 0x6f472d) are not a divergence
    SCOREBOARD.record((igual && sequencia) || fix, || format!("move_to_cell(action {:#x}) {} chamadas: {}", a3 as u16, k, tape_detail()));
    r
}

/// Comparer for `shot_on_goal`: original vs Rust shot on goal over a call tape with masks.
pub(crate) unsafe fn compare_shot_on_goal_inner(p: MatchPlayer, f: f32) {
    use std::sync::atomic::Ordering::Relaxed;
    let o = original_fn::<unsafe extern "thiscall" fn(usize, f32)>(IDX_SHOT_ON_GOAL);
    let m = p.engine();
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.extend([(m.addr(), ENGINE_SIZE), (G_MOUSE_LEFT_BUTTON_DOWN, 4), (G_CONTRACT_LOOKUP_RESULT, 4)]);
    let t = Fixture(m.r#match());
    for club in [t.home_club(), t.away_club()] {
        reg.extend(club_rows(club.addr()));
    }
    let write = RECORD_716.swap(true, Relaxed);
    let a7 = RECORD_A7.swap(true, Relaxed);
    let (_, _, igual, sequencia, k) = compare_com_fita(reg, || o(p.addr(), f), |chamar| {
        shot_on_goal_injected(p, f, &mut |rotina, this, args| {
            let mask = match rotina {
                0x6d6f70 => [0xff_ffff, u32::MAX, 0xff, 0xff, 0xff],
                0x6cd770 => [0xff, 0xff, 0xffff, 0xff, u32::MAX],
                0x62ed70 => [u32::MAX, 0, 0, 0, 0],
                0x6d0980 => [0xff, 0xff, u32::MAX, u32::MAX, 0],
                0x897760 => [u32::MAX, 0xff, u32::MAX, 0, 0],
                0x6e1aa0 | 0x716c90 | 0x6f0630 => [0, 0, 0, 0, 0],
                _ => [0xff, 0, 0, 0, 0],
            };
            chamar(rotina, this, args, mask)
        })
    });
    RECORD_A7.store(a7, Relaxed);
    RECORD_716.store(write, Relaxed);
    SCOREBOARD.record(igual && sequencia, || format!("shot_on_goal {} chamadas: {}", k, tape_detail()));
}

/// Units of the dribbling tape: the copy of 0x68d0d0 goes to the list on the stack (a different address in the Rust
/// copy: it writes without the `this`) and `shoot` (the shot) is a unit.
pub(crate) static RECORD_BALL_CARRY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Is row y in the side's attacking half (side 1: below 6; side 0: 6 and up; other sides: yes)?
pub(crate) fn is_in_attacking_half(side: i8, y: i8) -> bool {
    !((side == 1 && y >= 6) || (side == 0 && y < 6))
}

/// Is row y in the side's defending half (sides 0 and 1 only)?
pub(crate) fn is_in_defending_half(side: i8, y: i8) -> bool {
    (side == 1 && y >= 6) || (side == 0 && y < 6)
}

/// Is (x, y) in the penalty area the side defends?
pub(crate) fn is_in_defended_box(side: i8, x: i8, y: i8) -> bool {
    is_in_attacked_box((side != 1) as i8, x, y)
}

/// `0x7109f0` (match_pl.cpp, ~13 KB) with the calls that change things outside the engine injected (0x6fa250 the pass,
/// 0x6fa490 the long ball, 0x70ec80 the tackle, `player_move` the movement, `shoot` the shot, 0x6d6f70 commentary, 0x68d0d0
/// the copy in the pressure list): the decision of player `p` with the ball; returns 1 only when dribbling.
///
/// Set pieces (`engine::RESTART_TYPE`): 2 and 3 (corners, 0x36/0x34), 4 (throw-in, 0x5a), 6 and 7 (free kicks, 0x37) pass to the
/// chosen team-mate (0x6c6a30) or to a randomly drawn square; 5 (penalty, 0x33) and 6 near the goal (0x35) shoot
/// (`exe::match_player_get_shot_score` + `shoot`).
///
/// In open play, it adds up the ratings for shooting (+0x10), passing (+0x14) and dribbling (+0x44) by the distance to
/// goal, the pressure (0x6bcbd0), the score, the goalkeeper, the position marks and the clock; it may play a long ball
/// (0x6fa490), tackle (0x70ec80), shoot (`shoot`), pass (0x6fa250) or dribble (`player_move`) to the chosen square
/// (`exe::cm3_match_engine_choose_move_cell`).
///
/// Mode 4: the goalkeeper in the penalty shoot-out. Returns 1 only when dribbling.
#[allow(clippy::cognitive_complexity)]
pub(crate) unsafe fn dribble_injected(p: MatchPlayer, mode: u8, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) -> u8 {
    let fl = |o: usize| read_f32(p.addr() + o) as f64;
    let mut volta = 0u8;
    let m = p.engine();
    let side = p.side();
    let x0 = || p.cell_x();
    let y0 = || p.cell_y();
    let f: f32 = if side == 0 { distance_table_cell_yx(y0() as i32 - 0xb, x0() as i32 - 4) } else { distance_to_point(p.addr(), 4, 0) };
    let ff = f as f64;
    let (mut l14, mut l44) = (0i32, 0i32);
    let mut l10: i32;
    let mut l90 = 0f32;
    let mut l70 = 0i16;
    let mut l88: i8 = -1;
    let mut l64 = 0u16;
    let (mut l5f, mut l37) = (false, false);
    let mut la4 = 0i32;
    // the pressure list (0x68d020: counter and head/tail); only the Rust-mode copy fills it
    let mut list = [0u8; 14];
    let la = list.as_mut_ptr() as usize;
    let pass_ball = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, kind: u32, r: usize, moveu: u8, x: i8, y: i8| {
        p.set_action((kind as i16) as u16);
        call(FN_MATCH_PLAYER_PLAY_PASS_TO, p.addr(), [kind, r as u32, moveu as u32, x as u8 as u32, y as u8 as u32]);
    };
    let shoot = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, kind: u32, v: i32, sound: u16, a4: u32, with_list: bool| {
        call(FN_MATCH_PLAYER_TAKE_SHOT, p.addr(), [kind, v as u32, sound as u32, a4, if with_list { la as u32 } else { 0 }]);
    };
    'fim: {
        let c = m.restart_type();
        let (mut kind, mut moveu, mut x, mut y, mut best) = (0i8, 0u8, 0i8, 0i8, 0i32);
        let choose = |request: i8, kind: &mut i8, moveu: &mut u8, x: &mut i8, y: &mut i8, best: &mut i32| {
            choose_teammate(m.addr(), m.ball_x(), m.ball_y(), kind, moveu, x, y, best, request)
        };
        match c {
            2 => {
                write_u8(m.addr() + engine::RESTART_TYPE, 0);
                let r = choose(0x36, &mut kind, &mut moveu, &mut x, &mut y, &mut best);
                if r == 0 {
                    covered!("dribble throw_in without teammate");
                    let d: i8 = if side != 1 { 1 } else { -1 };
                    y = m.ball_y().wrapping_add(d);
                    if y < 0 {
                        y = 0;
                    } else if y > 0xb {
                        y = 0xb;
                    }
                    x = if m.ball_x() == 0 { random(4) as i8 } else { 8 - random(4) as i8 };
                }
                pass_ball(call, 0x36, r, moveu, x, y);
                break 'fim;
            }
            3 => {
                write_u8(m.addr() + engine::RESTART_TYPE, 0);
                let r = choose(0x34, &mut kind, &mut moveu, &mut x, &mut y, &mut best);
                if r == 0 {
                    x = 5 - random(3) as i8;
                    if side == 1 {
                        y = 0;
                    } else if side == 0 {
                        y = 0xb;
                    }
                }
                pass_ball(call, 0x34, r, moveu, x, y);
                break 'fim;
            }
            4 => {
                write_u8(m.addr() + engine::RESTART_TYPE, 0);
                let mut r = choose(0x5a, &mut kind, &mut moveu, &mut x, &mut y, &mut best);
                if r == 0 || best < 2000 {
                    covered!("dribble goal_kick drawn");
                    x = 7 - random(7) as i8;
                    y = if side == 0 { random(3) as i8 + 6 } else { 5 - random(3) as i8 };
                    r = 0;
                }
                pass_ball(call, 0x5a, r, moveu, x, y);
                break 'fim;
            }
            5 => {
                write_u8(m.addr() + engine::RESTART_TYPE, 0);
                covered!("dribble penalty");
                let mut t: i8 = 0x33;
                let v = shot_value(p.addr(), &mut t, &mut l64) as i16 as i32;
                let a4 = if random(100) == 0 { 5 } else { 1 };
                shoot(call, 0x33, v, l64, a4, false);
                break 'fim;
            }
            6 | 7 => {
                write_u8(m.addr() + engine::RESTART_TYPE, 0);
                if c == 6 && (2..=6).contains(&x0()) && ff < read_f64(rdata::F64_3_1) {
                    let bl = p.moment_flair() as i32;
                    let n = (random(ftol_x87(fl(match_player::FREE_KICKS) + read_f32(rdata::F32_20) as f64)) + bl) / 3;
                    if (n as f64) > ff {
                        covered!("dribble direct free kick");
                        write_u8(m.addr() + engine::SET_PIECE_KIND, 6);
                        let mut t: i8 = 0x35;
                        let v = shot_value(p.addr(), &mut t, &mut l64) as i16 as i32;
                        let a4 = if random(100) == 0 { 6 } else { 1 };
                        shoot(call, 0x35, v, l64, a4, false);
                        break 'fim;
                    }
                }
                let mut r = choose(0x37, &mut kind, &mut moveu, &mut x, &mut y, &mut best);
                if r == 0 || best < 2000 {
                    covered!("dribble foul in the box");
                    x = 4;
                    y = if side == 0 { (m.offside_line() as i8).wrapping_sub(2) } else { m.offside_line_side1().wrapping_add(2) };
                    r = 0;
                }
                pass_ball(call, 0x37, r, moveu, x, y);
                break 'fim;
            }
            8 => *((m.addr() + engine::RESTART_TYPE) as *mut u8) = 0,
            _ => {}
        }
        // in play: the target (cell of 0x6c2be0) and the ratings
        let (l74, l36): (i8, i8);
        if mode == 4 {
            l74 = 4;
            l36 = if side != 0 { 0 } else { 0xb };
        } else {
            let (mut sx, mut sy) = (0i8, 0i8);
            position_place_players(m.addr(), p.addr(), &mut sx, &mut sy, 1);
            l74 = adjusted_rating(p.addr(), sx) as i8;
            l36 = sy;
            if (side == 0 && y0() > l36) || (side == 1 && y0() < l36) {
                l90 = distance_table_cell_yx(y0() as i32 - l36 as i32, x0() as i32 - l74 as i32);
            }
        }
        let l53 = beyond_the_line(m.addr(), y0(), side, 0);
        let mut l27: i8 = 0;
        let l68 = closest_to_goal(m.addr(), p.addr());
        let mut l60 = smallest_distance(m.addr(), (side == 0) as i8, x0(), y0(), 1);
        let l2f = pressure_at_point(m.addr(), (side == 0) as i8, x0(), y0(), 1);
        let mut l49: i8 = 0;
        let mut l4c = false;
        let g = MatchPlayer(hold_position_one(m.addr(), (side == 0) as i8));
        let (mut home, mut fora, mut cl, mut ida, mut f3) = (0i8, 0i8, 0u8, 0u8, 0u8);
        aggregate_score(m.addr(), side, &mut home, &mut fora, &mut cl, &mut ida, &mut f3, 0);
        let mut l30 = 0i32;
        let mut l58 = 0i32;
        let (mut l8c, mut l54, mut l94, mut l98) = (0i8, 0u8, 0i8, 0i8);
        if mode == 4 {
            p.set_space_on_ball(0x15e);
        } else {
            if m.ball_height() == -1 {
                p.set_space_on_ball(200);
            } else {
                l49 = pressure_on_player_with(m, p, &mut l70, la, &mut |l, q| {
                    call(FN_LLIST_ADD_TAIL, l, [q as u32, 0x1be, 0, 0, 0]);
                }) as i8;
                if l49 == 0 {
                    if l60 as f64 > read_f64(rdata::F64_3_5) {
                        l60 = 3.5;
                    }
                    p.set_space_on_ball(ftol_x87(l60 as f64 * read_f32(rdata::F32_60) as f64 + read_f32(rdata::F32_57) as f64) as i16);
                } else {
                    if l70 < 0 {
                        l70 = 0;
                    }
                    let s = l70 as i32;
                    let k = (l49 as i32).wrapping_mul(s).wrapping_mul(s);
                    l58 = ftol_x87(-(k as f64 * read_f64(rdata::F64_0_75)));
                    if l58 < -500 {
                        l58 = random((l58 + 500) / 3) - 500;
                        if l58 < -2000 {
                            l58 = -2000;
                        }
                    } else if l58 > 32000 {
                        l58 = 32000;
                    }
                    p.set_space_on_ball(ftol_x87(l58 as f64 * read_f64(rdata::F64_0_75)) as i16);
                }
            }
            if is_in_attacking_half(side, y0()) {
                l27 = players_on_path(m.addr(), x0(), y0(), 4, if side != 0 { 0 } else { 0xb }) as i8;
            }
            let sum = if is_in_attacked_box(side, x0(), y0()) { 2 } else { 4 };
            let mut l28 = 0i32;
            l58 = choose_teammate(m.addr(), x0(), y0(), &mut l8c, &mut l54, &mut l94, &mut l98, &mut l28, -1) as i32;
            l30 = (l49 as i32 + l27 as i32 + sum).wrapping_mul(l28) / 5;
        }
        p.set_space_on_ball((p.space_on_ball()).wrapping_add(0x46));
        let flags = read_u32(m.addr() + engine::TACTICS_FLAGS + (side == 0) as usize * formation_fields::SIZE);
        if flags & 0x400 != 0 && p.moment_decisions() as i32 > random(5) && !is_in_attacked_box(side, x0(), y0()) && !is_in_defended_box(side, x0(), y0()) && is_in_attacking_half(side, y0()) {
            covered!("dribble instruction to push forward");
            l14 = 4000 - l30;
            l44 = 2000 - l30 / 2;
        }
        // the shot rating
        if m.ball_height() == 4 {
            if ff < read_f64(rdata::F64_1) || ((y0() == 0 || y0() == 0xb) && (x0() as i32 - 4).abs() == 1) {
                l10 = ftol_x87(fl(match_player::HEADING) * read_f32(rdata::F32_75) as f64 + read_f32(rdata::F32_2500) as f64 - (400 * l27 as i32) as f64);
            } else {
                l10 = -5000;
            }
        } else if ff <= read_f64(rdata::F64_1_5) {
            l10 = ftol_x87(fl(match_player::FINISHING) * read_f32(rdata::F32_100) as f64 + read_f32(rdata::F32_3000) as f64 - (400 * l27 as i32) as f64 + p.space_on_ball() as f64 * read_f64(rdata::F64_1_2));
        } else {
            let bl = p.moment_flair() as i32;
            let n = bl / 7 + random(3) + 3;
            if (n as f64) <= ff || (mode == 4 && bl <= random(0x32)) {
                l10 = -500;
            } else {
                covered!("dribble long-range shot");
                let v = shot_value(p.addr(), &mut l88, &mut l64) as i16 as i32;
                let k = p.moment_decisions() as i32 * 4;
                let r1 = random(ftol_x87(ff * read_f32(rdata::F32_75) as f64 - k as f64));
                let t2 = ftol_x87(k as f64 - ff * read_f32(rdata::F32_75) as f64);
                la4 = random(-(r1.wrapping_add(t2))).wrapping_add(v);
                l37 = true;
                if v > 0 {
                    let div = if p.moment_flair() < 1 { 1 } else { p.moment_flair() as i32 };
                    l10 = ftol_x87((v * v) as f64 * read_f64(rdata::F64_0_3333333333) - ff * ff * read_f32(rdata::F32_4000) as f64 / div as f64 - (700 * l27 as i32) as f64);
                } else {
                    l10 = ((p.moment_vision() as i32 + p.moment_decisions() as i32) * 4 + 2) * v;
                }
            }
        }
        // o placar
        let dif = fora as i32 - home as i32;
        if read_i8(m.addr() + (0x1ab + side as usize)) == 5 {
            l10 = l10.wrapping_add(dif * 3000);
            l30 = l30.wrapping_mul(2);
            if !(!m.is_null() && table_a(m.addr(), p.addr()) == 1) && random((dif * 3 + p.staff().professionalism() as i32) * 2) < 1 {
                covered!("dribble knockout loses stamina");
                p.set_frustration((((p.frustration() as u8)).wrapping_sub(1)) as i8);
            }
        } else if (fora as i32) < home as i32 - 2 {
            l10 = l10.wrapping_add((dif + 2) * 3000);
            l30 = l30.wrapping_mul(2);
        }
        if m.ball_height() < 4 && ff > read_f32(rdata::F32_0) as f64 {
            if l68 == 2 {
                let pw = game_pow(ftol_x87(ff) as f64, read_f64(rdata::F64_3));
                let q = fl(match_player::DRIBBLING);
                let r = random(4) + 1;
                let k = ftol_x87((q * q + read_f64(rdata::F64_1)) * read_f64(rdata::F64_0_5)) as i16 as i32;
                l14 = l14.wrapping_add(ftol_x87((r * k) as f64 * pw));
            }
            if distance_table_cell_yx(y0() as i32 - g.cell_y() as i32, x0() as i32 - g.cell_x() as i32) as f64 == read_f64(rdata::F64_0)
                && read_i8(m.cell(x0() as i8, y0() as i8).addr() + grid_cell::OCCUPANT_COUNT + (side == 0) as usize) == 1
            {
                covered!("dribble one on one");
                let r1 = random(ftol_x87(fl(match_player::FINISHING) * read_f32(rdata::F32_10) as f64));
                let r2 = random(ftol_x87(fl(match_player::DRIBBLING) * read_f32(rdata::F32_10) as f64));
                l14 = l14.wrapping_add(ftol_x87((r2 - r1) as f64 * (ff * read_f32(rdata::F32_50) as f64 + read_f32(rdata::F32_150) as f64)));
                l4c = true;
            }
        }
        // the end of the match: the challenge to waste time
        if l68 == 0 && l30 < 3000 && mode != 4 && (m.clock() as i32 / 11) > random(0x14) + 0x46 && !is_in_attacked_box(side, x0(), y0()) && p.moment_decisions() != 0 && m.ball_height() < 3 {
            let e = random(p.staff().sportsmanship() as i32);
            if e < random(10) && side_under_control(m.addr(), side) != 0 {
                let r = aggregate_score(m.addr(), side, &mut home, &mut fora, &mut cl, &mut ida, &mut f3, 1) as i8;
                if r > 0 && r < 3 {
                    if !(2..=6).contains(&x0()) && ((side == 1 && y0() < 3) || (side == 0 && y0() > 8)) {
                        covered!("dribble holds the ball");
                        call(FN_MATCH_PLAYER_HOLD_BALL, p.addr(), [1, 0, 0, 0, 0]);
                        p.set_action(moves::HOLD_BALL as u16);
                        // see the end of 0x7139cb
                        break 'fim;
                    }
                    if is_in_attacking_half(side, y0()) && p.space_on_ball() > -0x14 && l10 < 0 {
                        covered!("dribble holds the result");
                        l5f = true;
                        l14 += 4000;
                    }
                }
            }
        }
        if ff < read_f64(rdata::F64_3) && l10 > 0 {
            l44 = l44.wrapping_add(l10 / -5);
        }
        if !m.is_null() && table_a(m.addr(), p.addr()) == 1 {
            if p.moment_positioning() != 0 {
                l14 = l14.wrapping_add(ftol_x87(fl(match_player::FLAIR) * read_f32(rdata::F32_250) as f64 - read_f32(rdata::F32_5000) as f64));
            }
            if is_in_defending_half(side, y0()) {
                l10 = l10.wrapping_sub(25000);
            }
        }
        // the goalkeeper (or whoever holds position 1)
        if !g.is_null() && is_in_attacking_half(side, y0()) {
            let t = if !g.engine().is_null() { table_a(g.engine().addr(), g.addr()) } else { 0 };
            if t & 1 == 0 {
                l10 = l10.wrapping_add(5000);
            } else if g.busy() != 0 && p.moment_vision() as i32 + 5 > random(ftol_x87(ff * read_f32(rdata::F32_20) as f64)) {
                l10 = l10.wrapping_add(1500);
            }
            let (gx, gy) = (g.cell_x(), g.cell_y());
            if !is_in_attacked_box(side, gx, gy) {
                if p.moment_vision() as i32 + 5 > random(ftol_x87(ff)) {
                    l10 = l10.wrapping_sub(ftol_x87(fl(match_player::DRIBBLING) * read_f32(rdata::F32_100) as f64 - read_f32(rdata::F32_2500) as f64));
                }
            } else if gx == 4 && gy == if g.side() == 1 { 0xb } else { 0 } {
                if reaches_the_point(g.addr(), x0(), y0()) == 0 && p.moment_vision() as i32 > random(ftol_x87(ff * read_f32(rdata::F32_10) as f64)) {
                    covered!("dribble keeper in goal");
                    l10 = l10.wrapping_sub(ftol_x87(fl(match_player::DRIBBLING) * read_f32(rdata::F32_40) as f64 - read_f32(rdata::F32_1000) as f64));
                }
            } else {
                let e17 = p.match_form() as i32;
                let r = random(ftol_x87(ff * ff * read_f32(rdata::F32_3) as f64));
                if p.moment_vision() as i32 + e17 - 10 > r {
                    covered!("dribble keeper off his line");
                    l10 = l10.wrapping_sub(ftol_x87(fl(match_player::DRIBBLING) * read_f32(rdata::F32_40) as f64 - read_f32(rdata::F32_1500) as f64));
                }
                if x0() == gx && y0() == gy {
                    l14 = l14.wrapping_add(ftol_x87((e17 as f64 + fl(match_player::DRIBBLING)) * read_f32(rdata::F32_100) as f64 - read_f32(rdata::F32_3000) as f64));
                }
            }
        }
        if m.ball_height() == 4 && ff > read_f64(rdata::F64_1) {
            l10 = l10.wrapping_add(ftol_x87(ff * ff * read_f64(rdata::F64_NEG_750)));
        } else if (4..=6).contains(&x0()) && ((side == 1 && y0() == 0) || (side == 0 && y0() == 0xb)) {
            l10 = l10.wrapping_add(5000 - (x0() as i32 - 4).abs() * 2000);
        }
        if l58 == 0 && l53 == 0 {
            l30 -= 2000;
        }
        // lancar
        if limit((side == 0) as u8, y0()) != 0 && m.ball_height() != -1 && p.moment_decisions() != 0 && l30 < 4000 - m.clock() as i32 && side_under_control(m.addr(), side) != 0 {
            covered!("dribble long ball");
            call(FN_MATCH_PLAYER_PLAY_BALL_INTO_AREA, p.addr(), [m.ball_height() as u8 as u32, 1, 0, 0, 0]);
            break 'fim;
        }
        let near = (is_in_defended_box(side, x0(), y0()) && l60 as f64 <= read_f64(rdata::F64_1_5)) || (limit((side == 0) as u8, y0()) != 0 && (l60 as f64) < read_f64(rdata::F64_1));
        if near {
            let r1 = random(ftol_x87(read_f32(rdata::F32_3000) as f64 - l60 as f64 * read_f32(rdata::F32_1000) as f64));
            if r1 > random(l30 + 2000) && m.ball_height() != -1 && mode != 4 {
                covered!("dribble clearance");
                call(FN_MATCH_PLAYER_PLAY_BALL_INTO_AREA, p.addr(), [m.ball_height() as u8 as u32, 0, 0, 0, 0]);
                break 'fim;
            }
        }
        // the target (the middle of the attacked goal) and the goal mouth
        let ty: i8 = if side == 0 { 0xb } else { 0 };
        let na_boca = || y0() == ty && (3..=5).contains(&x0());
        let consegue = || can_play(p.addr(), 4, ty, 0, 0.0, 0.0, core::ptr::null_mut()) != 0;
        if (side_difference(m.addr(), side as u8, y0() as u8) as i8) < 0 && (clear_path(m.addr(), p.addr(), 0) == 0 || l53 != 0 || table_a(m.addr(), p.addr()) == 1) {
            if is_in_attacked_box(side, x0(), y0()) {
                l44 -= 1000;
            }
            if is_in_defended_box(side, x0(), y0()) {
                l44 -= 1000;
                l14 -= 1200;
            } else if is_in_defending_half(side, y0()) && !na_boca() && !consegue() {
                l14 = l14.wrapping_add((-5 - l70 as i32) * 100);
            }
        } else {
            l44 -= 5000;
            l14 = l14.wrapping_add(ftol_x87(ff * read_f32(rdata::F32_1500) as f64 - read_f32(rdata::F32_1500) as f64));
            if mode == 4 {
                l14 = l14.wrapping_add(ftol_x87(ff * read_f32(rdata::F32_2000) as f64 - read_f32(rdata::F32_1500) as f64));
            }
            if is_in_defending_half(side, y0()) {
                l10 -= 3000;
            }
            if is_in_attacked_box(side, x0(), y0()) {
                l44 -= 1000;
                l10 += 1000;
            }
        }
        if table_a(m.addr(), p.addr()) == 1 || is_in_defended_box(side, x0(), y0()) {
            l44 = l44.wrapping_add(ftol_x87(l60 as f64 * read_f32(rdata::F32_500) as f64 - read_f32(rdata::F32_1200) as f64));
        } else {
            l14 = l14.wrapping_add(ftol_x87((fl(match_player::DRIBBLING) - read_f32(rdata::F32_20) as f64 + l60 as f64 * read_f64(rdata::F64_7_5)) * read_f64(rdata::F64_120)));
        }
        if !na_boca() && !consegue() && is_in_attacking_half(side, y0()) {
            l14 = l14.wrapping_add(2000 - l30);
        }
        // the square to carry the ball to (0x6bce80)
        let (mut sx, mut sy) = (l74, l36);
        let mut l43 = choose_square(m.addr(), p.addr(), &mut sx, &mut sy, (l68 != 0) as u32 + 2) as i8;
        let bottom = (side == 1 && y0() < 3) || (side == 0 && y0() > 8);
        let ta = |q: MatchPlayer| if !q.engine().is_null() { table_a(q.engine().addr(), q.addr()) } else { 0 };
        let tb = |q: MatchPlayer| if !q.engine().is_null() { table_b(q.engine().addr(), q.addr()) } else { 0 };
        if l43 != 0 {
            if mode == 4 {
                sx = sx.clamp(3, 5);
            }
            l44 -= 3000;
            if !(2..=6).contains(&x0()) && !bottom && !is_in_defending_half(side, y0()) {
                l14 += 1250;
                l10 -= 500;
            } else if bottom && !is_in_attacked_box(side, x0(), y0()) {
                l14 += 1000;
                l10 = l10.wrapping_add((p.moment_flair() as i32 - 20) * 100);
            }
        } else if (2..=6).contains(&x0()) || bottom {
            l14 -= 3000;
        } else {
            let k = (p.moment_flair() as f64 + fl(match_player::DRIBBLING)) * read_f32(rdata::F32_10) as f64;
            if table_a(m.addr(), p.addr()) & 0x38 != 0 && ta(p) & 0x880 != 0 && tb(p) & 0x880 != 0 && !((side == 0 && y0() < 3) || (side == 1 && y0() > 8)) {
                covered!("dribble target man");
                l14 = l14.wrapping_add(ftol_x87(k));
            } else if table_a(m.addr(), p.addr()) & 0x38 != 0 && table_a(m.addr(), p.addr()) & 0x880 != 0 {
                l14 = l14.wrapping_add(ftol_x87(k - read_f32(rdata::F32_250) as f64));
            } else {
                l14 -= 3000;
            }
            l10 -= 650;
        }
        // the shot from outside the box
        let in_the_box = is_in_attacked_box(side, x0(), y0());
        if (2..=6).contains(&x0()) && !in_the_box && m.ball_height() != 4 {
            let t = table_a(m.addr(), p.addr());
            let bl = p.moment_flair() as i32;
            let r = random(ftol_x87((l27 as i32 + 1) as f64 * (ff + read_f32(rdata::F32_1) as f64) * ff * ff * ff * read_f32(rdata::F32_200) as f64));
            l10 = l10.wrapping_add(if t & 0x40 != 0 { bl * 500 } else { bl * 325 } - r);
        } else if in_the_box {
            l10 = l10.wrapping_add(ftol_x87((p.moment_flair() as f64 + fl(match_player::FINISHING) - fl(match_player::TEAMWORK)) * (read_f32(rdata::F32_20) as f64 - ff * read_f32(rdata::F32_4) as f64)));
        } else if is_in_attacking_half(side, y0()) {
            l10 = l10.wrapping_sub(ftol_x87(ff * read_f32(rdata::F32_300) as f64 - (p.moment_flair() as i32 * 75) as f64));
        }
        let marks = |q: MatchPlayer| position_marks(m.addr() + engine::TACTICS + q.side() as isize as usize * formation_fields::SIZE, q.position());
        'rating: {
            if random(ftol_x87(fl(match_player::TEAMWORK))) == 0 && !(table_a(m.addr(), p.addr()) & 0x40 == 0 && random(4) != 0) {
                covered!("dribble stamina");
                if !(is_in_defending_half(side, y0()) && (p.moment_decisions() != 0 || p.moment_vision() != 0)) {
                    let bl = is_in_defended_box(side, x0(), y0()) as i32;
                    let pw = game_pow(fl(match_player::DRIBBLING), read_f64(rdata::F64_3));
                    l14 = l14.wrapping_add(ftol_x87(pw + (1000 - bl * 1000) as f64));
                }
                if ff >= read_f64(rdata::F64_2) && ff < read_f64(rdata::F64_4_5) && (2..=6).contains(&x0()) {
                    if p.moment_flair() != 0 {
                        let r = random(ftol_x87(fl(match_player::LONG_SHOTS)));
                        l10 = l10.wrapping_add(p.space_on_ball() as i32 * 2 + r * 400 + 2500);
                    }
                } else if in_the_box {
                    l10 = l10.wrapping_add(ftol_x87((read_f32(rdata::F32_20) as f64 - ff * read_f32(rdata::F32_4) as f64) * (p.moment_flair() as f64 + fl(match_player::FINISHING))));
                }
                break 'rating;
            }
            if mode == 4 {
                break 'rating;
            }
            if marks(p) & 0x2000000 != 0 && !is_in_defended_box(side, x0(), y0()) && l49 < 2 && ff >= read_f64(rdata::F64_2) {
                let follows = if l70 != 0 && is_in_defending_half(side, y0()) { (random(p.moment_decisions() as i32 * 2 + 20) as f64) < ff } else { true };
                if follows {
                    covered!("dribble playmaker");
                    let k = ((p.dribbles() as i8) as u8 as i32 * 30 + p.space_on_ball() as i32 + 400) * 10 - l30;
                    l14 = l14.wrapping_add(ftol_x87(k as f64 + p.moment_flair() as f64 * fl(match_player::DRIBBLING) * fl(match_player::TEAMWORK)));
                    if !(2..=6).contains(&x0()) && ta(p) & 0x880 != 0 && tb(p) & 0x880 != 0 && !bottom && marks(p) & 0x4_0000_0000 != 0 {
                        l14 += 500;
                        l30 -= 250;
                    }
                }
            }
            if marks(p) & 0x8000000 != 0 && is_in_attacking_half(side, y0()) && !na_boca() && !consegue() {
                l44 += 3500;
            }
            if marks(p) & 0x20000000 != 0 && ff >= read_f64(rdata::F64_2) && ff < read_f64(rdata::F64_4_5) {
                let r = random(ftol_x87(fl(match_player::LONG_SHOTS)));
                l10 = l10.wrapping_add((p.space_on_ball() as i32 + r * 200) * 2);
            }
        }
        // the swerving move and the pressure
        let c = m.ball_height();
        if c < 2 || (ff > read_f64(rdata::F64_1_41) && c < 4) {
            let mut out = 0u16;
            let r = classify_move(p.addr(), 0x16, x0(), y0(), 4, if side == 1 { 0 } else { 0xb }, (ff + read_f64(rdata::F64_1)) as f32, &mut out);
            if r != 2 && r != p.preferred_foot() as u8 && l68 == 0 {
                l10 = l10.wrapping_sub(random(p.weak_foot_deficit() as i32 * 300));
            }
        }
        if ff < read_f64(rdata::F64_5) {
            let s = l70 as i32;
            l10 = l10.wrapping_sub(ftol_x87(s.wrapping_mul(s).wrapping_mul(s) as f64 / (read_f64(rdata::F64_10) - ff)));
        }
        if m.ball_height() == 3 {
            l10 -= 2000;
        }
        let e = (l43 as i32 - l2f as i8 as i32) * 100;
        let t = ftol_x87((read_f32(rdata::F32_400) as f64 - fl(match_player::FLAIR) * read_f32(rdata::F32_15) as f64) * l90 as f64 * l90 as f64);
        l44 = l44.wrapping_add(e);
        l14 = l14.wrapping_add(e - t);
        let bl = p.moment_flair() as i32;
        if !(ff < read_f64(rdata::F64_1)) && bl * bl * bl * bl > random(ftol_x87(ff * read_f32(rdata::F32_10000) as f64)) {
            if !is_in_defended_box(side, x0(), y0()) && ff >= read_f64(rdata::F64_2) && l49 < 2 && !(is_in_defending_half(side, y0()) && (p.moment_decisions() != 0 || p.moment_vision() != 0)) {
                let pw = game_pow(fl(match_player::DRIBBLING), read_f64(rdata::F64_3));
                l14 = l14.wrapping_add(random(ftol_x87(pw + (p.space_on_ball() as i32 * 3) as f64 + (10000 - l30) as f64)));
            }
            if m.ball_height() < 4 && l27 < 2 && (ff < read_f64(rdata::F64_5) || (ff < read_f64(rdata::F64_7) && random(500) == 0)) {
                covered!("dribble placed shot");
                let mut r = random(ftol_x87(ff * read_f32(rdata::F32_10) as f64)) as i8;
                if r < 10 {
                    r = 10;
                }
                l10 = l10.wrapping_add(random(400000 / r as i32));
            }
            l44 -= 10000;
        } else if !is_in_defended_box(side, x0(), y0()) {
            let e = random(ftol_x87(p.moment_decisions() as f64 * read_f64(rdata::F64_30)));
            if e > random(200) {
                // the opponents on the same square
                let cell = m.cell(x0() as i8, y0() as i8);
                let other = (side == 0) as i8;
                let mut i = 0i8;
                while i < *cell.count(other) {
                    if cell.occupant(other, i).is_some_and(|q| read_i8(q.addr() + match_player::YELLOW_CARDS) != 0) {
                        l14 = l14.wrapping_add(random(ftol_x87((p.match_form() as i32 * 100) as f64 + fl(match_player::DRIBBLING) * read_f32(rdata::F32_125) as f64)));
                    }
                    i += 1;
                }
            }
        }
        // the dribbling discount (the original’s ebx)
        let k = ftol_x87(game_pow(m.ball_height() as f64, read_f64(rdata::F64_3)) * read_f64(rdata::F64_NEG_200));
        let mut nc = (-(p.space_on_ball() as i32) - p.ball_control() as i32 * 10) * 10;
        nc = nc.wrapping_sub(ftol_x87((read_f32(rdata::F32_10000) as f64 - fl(match_player::STAMINA)) * read_f32(rdata::F32_NEG_0_200000003) as f64)).wrapping_sub(k);
        if l58 != 0 && l30 > 0 && matches!(l8c as u8, 0x5e | 8 | 7 | 6) {
            nc = nc.wrapping_add(l30);
        } else if marks(p) & 0x4_0000_0000 != 0 && ta(p) & 0x880 != 0 && tb(p) & 0x880 != 0 {
            if y0() == 0 || y0() == 0xb {
                nc += 500;
            } else if (2..=6).contains(&x0()) {
                // nada
            } else if bottom {
                l14 += 2000;
            } else if ff < read_f64(rdata::F64_5) {
                l14 += 6000;
            }
        }
        if !l4c && l10 > 2000 && p.space_on_ball() > -0x32 {
            nc = nc.wrapping_add(random(l10));
        }
        if p.moment_decisions() == 0 {
            nc = random(nc);
        }
        if is_in_defending_half(side, y0()) && nc < 0 {
            nc = 0;
        }
        l14 = l14.wrapping_sub(nc);
        // on the byline, away from the middle: crosses (or keeps the set play)
        if off_centre(x0()) != 0 && !(!m.is_null() && m.ball_height() >= 3) && ((side == 0 && y0() == 0xb) || (side == 1 && y0() == 0)) {
            if l58 != 0 && matches!(l8c, 8 | 7 | 6) {
                l30 += 1500;
                if marks(p) & 0x4_0000_0000 != 0 {
                    l30 += 1500;
                }
            } else if random(10) != 0 {
                covered!("dribble crosses from the byline");
                call(FN_MATCH_PLAYER_PLAY_BALL_INTO_AREA, p.addr(), [m.ball_height() as u8 as u32, 0, 0, 0, 0]);
                break 'fim;
            }
        }
        let k = (20 - p.moment_decisions() as i32) * 50;
        l30 = l30.wrapping_add(random(k));
        l14 = l14.wrapping_add(random(k));
        let l44s = l44.wrapping_add(random(k));
        let mut rating = l10.wrapping_add(random(k));
        // a acao: 1 passa, 2 divide, 3 chuta, 4 conduz
        let mut action = 3u8;
        if rating < l14 && m.ball_height() != 4 && m.ball_height() != -1 && !(x0() == 4 && ((side == 0 && y0() == 0xb) || (side == 1 && y0() == 0))) {
            rating = l14;
            action = 4;
        }
        if rating < l44s && m.ball_height() != 4 && m.ball_height() != -1 && clear_path(m.addr(), p.addr(), 1) == 0 && !((p.action() as i16) == moves::HOLD_BALL as i16 && read_i8(m.addr() + (0x8d46 + side as usize)) >= 0xc) {
            rating = l44s;
            action = 2;
        }
        'action: {
            if (p.action() as i16) != moves::HOLD_BALL as i16 && m.ball_height() == -1 {
                action = 2;
                break 'action;
            }
            if rating < l30 && mode != 4 {
                if l58 != 0 {
                    action = 1;
                    break 'action;
                }
                if (l53 != 0 && !bottom) || m.ball_height() == 4 {
                    covered!("dribble clears without teammate");
                    call(FN_MATCH_PLAYER_PLAY_BALL_INTO_AREA, p.addr(), [m.ball_height() as u8 as u32, 0, 0, 0, 0]);
                    break 'fim;
                }
                action = if random(if (p.action() as i16) != moves::HOLD_BALL as i16 { 2 } else { 10 }) != 0 { 4 } else { 2 };
            }
            if action == 3 {
                if !na_boca() && !consegue() {
                    match m.ball_height() {
                        3 => {
                            if !(p.moment_flair() as i32 > random(0xf) && ff < read_f64(rdata::F64_2_1)) {
                                action = 2;
                                break 'action;
                            }
                        }
                        4 => {
                            action = 1;
                            break 'action;
                        }
                        c => {
                            action = if c == -1 { 1 } else { 4 };
                            break 'action;
                        }
                    }
                }
                let c = m.ball_height();
                if (c == 4 && !(ff < read_f64(rdata::F64_2))) || c == -1 {
                    action = 1;
                    break 'action;
                }
                if !is_in_defending_half(side, y0()) && ((2..=6).contains(&x0()) || p.moment_flair() as i32 >= random(0x78)) {
                    break 'action;
                }
                if mode == 4 {
                    break 'action;
                }
                if l58 != 0 {
                    action = 1;
                    break 'action;
                }
                if (!m.is_null() && m.ball_height() >= 3) || l60 as f64 <= read_f64(rdata::F64_1_5) {
                    covered!("dribble clears from distance");
                    call(FN_MATCH_PLAYER_PLAY_BALL_INTO_AREA, p.addr(), [m.ball_height() as u8 as u32, 0, 0, 0, 0]);
                    break 'fim;
                }
                if (p.action() as i16) == moves::HEADER_2 as i16 {
                    action = 4;
                } else {
                    let bl = p.moment_flair() as i32;
                    let e = random(ftol_x87(fl(match_player::DRIBBLING)) as i16 as i32) + bl;
                    action = if e < random(0x32) { 2 } else { 4 };
                }
            } else if action == 4 && (m.ball_height() == 4 || m.ball_height() == -1) {
                action = 1;
            }
        }
        if (p.action() as i16) == moves::DIVING_HEADER as i16 {
            action = 3;
        }
        if mode == 4 && (action == 1 || action == 2 || l43 == 0) {
            action = 3;
        }
        let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32| {
            call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [event::GREAT_FIRST_TOUCH, m.addr() as u32, (p.commentary_id() as u32), side as u8 as u32, u32::MAX]);
            p.set_match_rating((p.match_rating()).wrapping_add(0x19));
        };
        match action {
            1 => {
                if l58 == 0 {
                    covered!("dribble long ball without teammate");
                    p.set_action(moves::LONG_BALL as u16);
                    call(FN_MATCH_PLAYER_PLAY_BALL_INTO_AREA, p.addr(), [m.ball_height() as u8 as u32, 0, 0, 0, 0]);
                } else {
                    covered!("dribble passes");
                    p.set_action(moves::PASS as u16);
                    call(FN_MATCH_PLAYER_PLAY_PASS_TO, p.addr(), [l8c as u8 as u32, l58 as u32, l54 as u32, l94 as u8 as u32, l98 as u8 as u32]);
                }
            }
            2 => {
                covered!("dribble 50-50 challenge");
                call(FN_MATCH_PLAYER_HOLD_BALL, p.addr(), [0; 5]);
                p.set_action(moves::HOLD_BALL as u16);
            }
            3 => {
                if mode == 4 {
                    covered!("dribble keeper stays");
                    volta = 1;
                    break 'fim;
                }
                covered!("dribble shoots");
                if m.shot_pending() != 0 && (p.action() as i16) != moves::DIVING_HEADER as i16 && m.ball_height() == 0 {
                    narrate(call);
                }
                let v = if l37 {
                    let v = shot_value(p.addr(), &mut l88, &mut l64) as i16 as i32;
                    v / 2 + la4 / 2
                } else {
                    shot_value(p.addr(), &mut l88, &mut l64) as i16 as i32
                };
                let r = check_move(m.addr());
                shoot(call, l88 as u8 as u32, v, l64, r as u32, true);
            }
            _ => {
                // dribble
                let (mut cx, mut cy) = (sx, sy);
                if l5f {
                    covered!("dribble holds in the corner");
                    cx = if l74 > 4 || (l74 == 4 && random(2) == 0) { 8 } else { 0 };
                    cy = ty;
                    l43 = 1;
                }
                if !na_boca() && !consegue() && (l43 == 0 || mode == 4) {
                    covered!("dribble turns towards goal");
                    let d = if side == 0 {
                        if y0() < 9 { y0() + 3 } else { 0xb }
                    } else if y0() > 3 {
                        y0() - 3
                    } else {
                        0
                    };
                    aim_set_facing_direction(p.addr(), x0(), y0(), 4, d);
                    call(FN_MATCH_PLAYER_MOVE_TO, p.addr(), [x0() as u8 as u32, y0() as u8 as u32, 0xf, 0, 0]);
                    p.set_action(moves::TURN as u16);
                    break 'fim;
                }
                if l43 == 0 && mode != 4 && p.moment_flair() == 0 {
                    if random(10) == 0 || reaches(p.addr(), 4, ty) != 0 {
                        covered!("dribble no way out long ball");
                        p.set_action(moves::LONG_BALL as u16);
                        call(FN_MATCH_PLAYER_PLAY_BALL_INTO_AREA, p.addr(), [m.ball_height() as u8 as u32, 0, 0, 0, 0]);
                    } else {
                        covered!("dribble no way out challenges");
                        call(FN_MATCH_PLAYER_HOLD_BALL, p.addr(), [0; 5]);
                        p.set_action(moves::HOLD_BALL as u16);
                    }
                    break 'fim;
                }
                let nx = cx.clamp(0, 8);
                let ny = cy.clamp(0, 0xb);
                if (side == 0 && nx >= x0()) || (side == 1 && nx <= x0()) {
                    aim_set_facing_direction(p.addr(), x0(), y0(), ((nx as i32 + 4) / 2) as i8, ((ny as i32 / 2) as i8).wrapping_add(if side != 0 { 0 } else { 6 }));
                } else {
                    aim_set_facing_direction(p.addr(), x0(), y0(), nx, ny);
                }
                if m.shot_pending() != 0 {
                    narrate(call);
                }
                let a = p.action() as i16;
                if a == 0x12 || a == 0x11 {
                    call(FN_MATCH_PLAYER_MOVE_TO, p.addr(), [nx as u8 as u32, ny as u8 as u32, 0x12, l68 as u32, mode as u32]);
                    p.set_action(moves::RUN_WITH_BALL_AGAIN as u16);
                } else {
                    let q = m.assist_candidate();
                    if l68 != 0 && p.addr() == m.pass_receiver() && q != 0 && p.space_on_ball() > -0x64 && *((q + match_player::ACTION) as *mut i16) != 0x34 && *((q + match_player::ACTION) as *mut i16) != 0x37 {
                        covered!("dribble one-two returned");
                        write_u8(q + 3, read_u8(q + 3).wrapping_add(1));
                        write_i16(q + match_player::MATCH_RATING, read_i16(q + match_player::MATCH_RATING).wrapping_add((p.space_on_ball() as i32 / 3 + 0x113) as i16));
                        let t = (m.addr() + engine::MOMENTUM_A) as *mut i32;
                        *t = (*t).wrapping_add(0x113);
                    }
                    call(FN_MATCH_PLAYER_MOVE_TO, p.addr(), [nx as u8 as u32, ny as u8 as u32, 0x11, l68 as u32, mode as u32]);
                    p.set_action(moves::RUN_WITH_BALL as u16);
                }
            }
        }
    }
    // the list’s destructor (0x68d040): in the comparison’s Rust copy it stays empty
    exe::drop_llist(la);
    volta
}

/// Address recorded on the tape for the pressure list in the dribble stack frame: 0 while recording the dribble with n
/// = 0x1be, else the address.
pub(crate) fn taped_pressure_list_addr(l: usize, n: u32) -> usize {
    if RECORD_BALL_CARRY.load(std::sync::atomic::Ordering::Relaxed) && n == 0x1be {
        0
    } else {
        l
    }
}

/// Rust-mode dispatcher for dribble calls (pass, long ball, tackle, move, shot with list, list copy), else as the
/// tackle.
pub(crate) unsafe fn dispatch_dribble_calls(routine: usize, this: usize, a: [u32; 5]) -> u32 {
    match routine {
        0x6fa250 | 0x6f09f0 => {
            let f: unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> u32 = core::mem::transmute(routine);
            f(this, a[0], a[1], a[2], a[3], a[4])
        }
        0x6fa490 => {
            let f: unsafe extern "thiscall" fn(usize, u32, u32) = core::mem::transmute(routine);
            f(this, a[0], a[1]);
            0
        }
        0x70ec80 => {
            let f: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(routine);
            f(this, a[0]);
            0
        }
        0x702050 => {
            let f: unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32) = core::mem::transmute(routine);
            let l = a[4] as usize;
            f(this, a[0], a[1], a[2], a[3], if l != 0 { read_u32(l) } else { 0 }, l as u32);
            0
        }
        0x68d0d0 => {
            let f: unsafe extern "thiscall" fn(usize, usize, u32) = core::mem::transmute(routine);
            f(this, a[0] as usize, a[1]);
            0
        }
        _ => dispatch_tackle_calls(routine, this, a),
    }
}

/// the decision of the player on the ball. Set pieces: corners, throw-in and free kicks pass (0x6c6a30 picks the
/// team-mate, otherwise a drawn cell); penalty and free kick near goal shoot (`exe::match_player_get_shot_score` + `shoot`). In play, shot, pass
/// and dribble scores from the distance to goal, the pressure (0x6bcbd0, with list), the score, the keeper, the
/// position's marks and the clock; long ball (0x6fa490), dividida (0x70ec80), shot, pass (0x6fa250) or dribble
/// (`player_move`) to `exe::cm3_match_engine_choose_move_cell`'s cell. Mode 4: the keeper in the shoot-out (returns 1 when he stays). Determinized original.
/// Compared through the tape
/// Original: `dribble` (0x7109f0, match_pl.cpp (13 KB), thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn dribble(p: usize, mode: u32) -> u32 {
    dribble_injected(MatchPlayer(p), mode as u8, &mut |r, t, a| dispatch_dribble_calls(r, t, a)) as u32
}

/// Comparer for `dribble`: original vs Rust dribble over a call tape, nesting the pass/long ball/tackle ports; registers
/// and returns the result.
pub(crate) unsafe fn compare_dribble_inner(p: MatchPlayer, mode: u32) -> u32 {
    use std::sync::atomic::Ordering::Relaxed;
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_DRIBBLE);
    let m = p.engine();
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.extend([(m.addr(), ENGINE_SIZE), (G_MOUSE_LEFT_BUTTON_DOWN, 4), (G_CONTRACT_LOOKUP_RESULT, 4)]);
    let t = m.r#match();
    for club in [read_usize(t + fixture::HOME_CLUB), read_usize(t + fixture::AWAY_CLUB)] {
        reg.extend(club_rows(club));
    }
    let write = RECORD_716.swap(true, Relaxed);
    let a7 = RECORD_A7.swap(true, Relaxed);
    let cond = RECORD_BALL_CARRY.swap(true, Relaxed);
    let (r, rr, igual, sequencia, k) = compare_com_fita(
        reg,
        || {
            zero_stack_below();
            o(p.addr(), mode) & 0xff
        },
        |chamar| {
            dribble_injected(p, mode as u8, &mut |rotina, this, args| match rotina {
                // pass, long ball and challenge: their units go on the dribbling tape
                0x6fa250 => {
                    pass_ball_injected(MatchPlayer(this), args[0] as u8, MatchPlayer(args[1] as usize), args[3], args[4], &mut |r, t, a| {
                        let mask = match r {
                            0x6fad40 => [0xff, 0xff, 0xff, u32::MAX, u32::MAX],
                            0x6d6f70 => [0xffff, u32::MAX, 0xff, 0xff, 0xff],
                            0x7103e0 => [0; 5],
                            _ => [u32::MAX; 5],
                        };
                        chamar(r, t, a, mask)
                    });
                    0
                }
                0x6fa490 => {
                    long_ball_injected(MatchPlayer(this), args[0] as i8, args[1] as u8, &mut |r, t, a| {
                        let mask = match r {
                            0x6fad40 => [0xff, 0xff, u32::MAX, u32::MAX, 0xff],
                            0x6d6f70 => [0xffff, u32::MAX, 0xff, 0xff, 0xff],
                            0x6cd490 => [0xff, 0, 0, 0, 0],
                            _ => [u32::MAX; 5],
                        };
                        // the port of 0x6fad40 writes (x, y, type, receiver, column); the target row is not included
                        let a = if r == 0x6fad40 { [a[0], a[1], a[2], 0, a[3]] } else { a };
                        chamar(r, t, a, mask)
                    });
                    0
                }
                0x70ec80 => {
                    tackle_injected(MatchPlayer(this), args[0] as u8, &mut |r, t, a| {
                        let mask = match r {
                            0x6d6f70 => [0xffff, u32::MAX, 0xff, 0xff, 0xff],
                            0x6cd770 => [0xff, 0xff, 0xffff, 0xff, u32::MAX],
                            0x62ed70 => [u32::MAX, 0, 0, 0, 0],
                            0x6d0980 => [0xff, 0xff, u32::MAX, u32::MAX, 0],
                            0x897760 => [u32::MAX, 0xff, u32::MAX, 0, 0],
                            0x6e1aa0 | 0x716c90 | 0x6f0630 => [0, 0, 0, 0, 0],
                            _ => [0xff, 0, 0, 0, 0],
                        };
                        chamar(r, t, a, mask)
                    });
                    0
                }
                0x68d0d0 => chamar(rotina, taped_pressure_list_addr(this, args[1]), args, [u32::MAX, u32::MAX, 0, 0, 0]),
                _ => {
                    let mask = match rotina {
                        0x6d6f70 => [0xff_ffff, u32::MAX, 0xff, 0xff, 0xff],
                        0x6f09f0 => [0xff, 0xff, 0xffff, 0xff, 0xff],
                        // the head of the pressure list: only the Rust-mode copy fills it
                        0x702050 => [0xff, u32::MAX, 0xffff, 0xff, 0],
                        _ => [u32::MAX; 5],
                    };
                    chamar(rotina, this, args, mask)
                }
            }) as u32
        },
    );
    RECORD_BALL_CARRY.store(cond, Relaxed);
    RECORD_A7.store(a7, Relaxed);
    RECORD_716.store(write, Relaxed);
    SCOREBOARD.record(igual && sequencia && r == rr, || format!("dribble(mode {}) original={} rust={} {} chamadas: {}", mode as u8, r, rr, k, tape_detail()));
    r
}

/// Base pass rating adjusted by position markers (cases 6..=8 and 0x5e of `execute_pass`): byline bonuses depending on human
/// club, else a third of the roll off.
pub(crate) unsafe fn pass_rating_by_position(p: MatchPlayer, base: i16, l20: i32, l14: i32) -> i16 {
    let m = p.engine();
    let ta = || if !m.is_null() { table_a(m.addr(), p.addr()) } else { 0 };
    let tb = || if !m.is_null() { table_b(m.addr(), p.addr()) } else { 0 };
    let club = p.club();
    let managed = || club != 0 && exe::human_manager_is_human_club(club, 0, 1, 0, 0) != 0;
    let y = p.cell_y();
    let marks = || position_marks(m.addr() + engine::TACTICS + p.side() as isize as usize * formation_fields::SIZE, p.position());
    let bottom = y == 0 || y == 0xb;
    let w = base.wrapping_sub(l20 as i16);
    if bottom && ta() & 0x880 != 0 && tb() & 0x880 != 0 && ta() & 0x38 != 0 && marks() & 0x4_0000_0000 != 0 {
        return w.wrapping_add(if managed() { 0x4b } else { 0x3e });
    }
    if bottom && ta() & 0x880 != 0 && tb() & 0x880 != 0 {
        return w.wrapping_add(if managed() { 0x3e } else { 0x2d });
    }
    let side = p.side();
    if bottom || (((side == 1 && y < 3) || (side == 0 && y > 8)) && ta() & 0x880 != 0) {
        return w.wrapping_add(0x19);
    }
    base.wrapping_sub((l14 as i16 as i32 / 3) as i16).wrapping_sub(l20 as i16)
}

/// The challenger took the ball during the pass execution (`execute_pass`, from 0x6fc0e5 to 0x6fc988).
///
/// The clean contest counts for him (+0x198 = incident, +4, -0x3b/-0x46 in +0x35), the commentary (in his area, 1 in 2:
/// the foul's and 0x20e8/0x20ea/0x20eb; otherwise by incident, with the goalkeeper's save 0x70d430 on incident 1), he
/// controls (`take_ball`, +0x19c = rating - 400 in -200..=200), the ball spills (`exe::cm3_match_engine_move_ball_to_cell`) below the incident's limit, or
/// the success average is commentated; his gains and the passer's +0x2b.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn pass_intercepted_injected(m: Engine, p: MatchPlayer, e: MatchPlayer, play: i8, rating: i16, a: u8, advantage: u8, penalty: bool, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, a3: u32, a4: u32, a5: u32| {
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code, m.addr() as u32, a3, a4, a5]);
    };
    let par = |q: MatchPlayer| (q.commentary_id() as u32) | ((q.side() as u8) as u32) << 8;
    let zero = |q: MatchPlayer| (q.side() == 0) as u32;
    // a disputa limpa
    e.set_action((play as i16) as u16);
    e.set_tackles((e.tackles()).wrapping_add(1));
    let t = table_a(m.addr(), e.addr());
    e.set_match_rating((e.match_rating()).wrapping_add(if t & 0x30 != 0 && table_a(m.addr(), e.addr()) & 0x880 != 0 { -0x3b } else { -0x46 }));
    let narrated = (special_code(play) != 0 || advantage != 0 || random(e.match_temper() as i32) < -10)
        && is_in_attacked_box((e.side() != 1) as i8, e.cell_x(), e.cell_y())
        && random(2) == 0;
    if narrated {
        covered!("pass tackle narrated in the box");
        narrate(call, foul_commentary_code(play), e.commentary_id() as u32 , (e.side() as u8) as u32 , par(p));
        let code = match random(0x32) {
            1 => 0x20ea,
            0 | 2..=5 => 0x20eb,
            _ => 0x20e8,
        };
        narrate(call, code, u32::MAX, zero(e), u32::MAX);
    } else {
        let code = match play {
            1 => {
                covered!("pass goalkeeper tackle");
                if save_shot_injected(e, (rating as i32 - 200) as i16, &mut |rotina, this, x| {
                    if rotina == 0x6d6f70 {
                        call(rotina, this, [x[0], x[1], x[2], x[3], (x[4] & 0xff) | 0xff00])
                    } else {
                        call(rotina, this, x)
                    }
                }) == 0
                {
                    return;
                }
                0
            }
            0x13 | 0x21 | 0x2d => 0x1f62,
            0x22 | 0x2c => 0x2150,
            0x29 => 0x1f61,
            0x2a | 0x2b => 0x1f64,
            0x15 | 0x2e => {
                let r = random(6);
                if (r as f64 + e.jumping() as f64 + read_f32(rdata::F32_3) as f64) < p.jumping() as f64 { 0x2164 } else { 0x1f5d }
            }
            _ => 0,
        };
        if code != 0 {
            narrate(call, code, e.commentary_id() as u32 , (e.side() as u8) as u32 , par(p));
        }
    }
    call(FN_MATCH_PLAYER_TAKE_POSSESSION, e.addr(), [0; 5]);
    e.set_ball_control(((rating as i32 - 400) as i16).clamp(-200, 200));
    let mut controlled = false;
    let limit = match play {
        0x13 => 400,
        0x21 | 0x2d => 0xfa,
        _ => 100,
    };
    if e.ball_control() < limit && m.ball_height() != ball_height::IN_THE_AIR && m.ball_height() != ball_height::HELD_BY_GOALKEEPER {
        covered!("pass ball breaks loose");
        call(FN_CM3_MATCH_ENGINE_MOVE_BALL_TO_CELL, m.addr(), [((p.cell_x() as u8) as u32), ((p.cell_y() as u8) as u32), 1 | zero(p) << 8, 0, 0]);
        if m.restart_type() == restart::OPEN_PLAY {
            let mut k = 3;
            k -= (e.moment_work_rate() as i32 > random(10)) as i32;
            k -= (e.moment_agility() as i32 > random(10)) as i32;
            e.set_busy((random(k) as u8) as i8);
            controlled = true;
        } else if penalty {
            call(FN_MATCH_PLAYER_HANDLE_SUSPECTED_DIVE, p.addr(), [0; 5]);
        }
    } else if m.ball_height() < 4 {
        if m.ball_height() > -1 {
            m.set_ball_height(ball_height::ON_GROUND);
        }
        let (x, y) = (p.cell_x(), p.cell_y());
        if e.side() == 0 && m.ball_height() != ball_height::HELD_BY_GOALKEEPER {
            aim_set_facing_direction(e.addr(), x, y, 4, if y < 9 { y + 3 } else { 11 });
        } else {
            aim_set_facing_direction(e.addr(), x, y, 4, if y > 3 { y - 3 } else { 0 });
        }
        let minute = (m.clock() as i32 / 11) as i8;
        let (contas, draw) = if play == 0x15 { ((7, 8), 0x37) } else { ((4, 5), 0x41) };
        let average = if read_i8(e.addr() + contas.0) != 0 { ((read_u8(e.addr() + contas.1) as u32) as f64 / (read_u8(e.addr() + contas.0) as u32) as f64) as f32 } else { 0.0 };
        if minute > (random(0x14) as u8).wrapping_add(draw) as i8 {
            let me = e.engine();
            let goals = read_i8(me.addr() + (if e.side() != 0 { 0xf5bd } else { 0xf5f3 }));
            let attempts = if play == 0x15 { (e.challenges_won() as u32) > 3 && (e.key_challenges_won() as i8) != 0 } else { (e.key_tackles() as u32) > 1 };
            if goals == 0 && average as f64 > read_f64(rdata::F64_0_725) && attempts && e.match_rating() > 0x1a5e && e.tackle_rate_narrated() == 0 {
                covered!("pass success average");
                narrate(call, if play == 0x15 { event::DEFENDER_SOLID_IN_AIR } else { event::DEFENDER_SOLID_AS_A_ROCK }, e.commentary_id() as u32 , (e.side() as u8) as u32 , par(p));
                e.set_tackle_rate_narrated((1) as i8);
            }
        }
    }
    e.set_tackles_won((e.tackles_won()).wrapping_add(1));
    let me = e.engine();
    let t = || if !me.is_null() { table_a(me.addr(), e.addr()) } else { 0 };
    let gain: i16 = if controlled { 0x78 } else { 0xc8 };
    let far = t() & 4 == 0 && t() & 2 == 0;
    e.set_match_rating((e.match_rating()).wrapping_add(if far { gain << 1 } else { gain }));
    p.set_busy((((p.busy() as u8)).wrapping_add(a)) as i8);
    let target = if e.side() != 0 { 0xb } else { 0 };
    let near = !(distance_table_cell_yx(e.cell_y() as i32 - target, e.cell_x() as i32 - 4) as f64 > read_f64(rdata::F64_1));
    if (near || behind_the_extreme(me.addr(), e.addr()) != 0) && p.space_on_ball() > 0 {
        e.set_key_tackles((e.key_tackles()).wrapping_add(1));
    }
    if controlled && random(7) == 0 {
        narrate(call, event::BALL_GOES_LOOSE, e.commentary_id() as u32 , (e.side() as u8) as u32 , u32::MAX);
    }
}

/// Challenger's foul during pass execution (`execute_pass`): like punish_move_foul_injected but set piece to the passer first
/// and event 0x82 independent of the card.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn pass_foul_injected(m: Engine, e: MatchPlayer, p: MatchPlayer, mut kind: u8, card: u8, grav: i8, risky: i8, advantage: u8, play: i8, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let narrate = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, a3: u32, a4: u32, a5: u32| {
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code, m.addr() as u32, a3, a4, a5]);
    };
    let par = |q: MatchPlayer| (q.commentary_id() as u32) | ((q.side() as u8) as u32) << 8;
    let zero = |q: MatchPlayer| (q.side() == 0) as u32;
    let side = p.side();
    let mut weight = 0f32;
    engine_punish_move(m.addr(), e.addr(), p.addr(), &mut kind, card as i8, grav, risky as u8, &mut weight, advantage);
    narrate(call, foul_commentary_code(play), e.commentary_id() as u32 , (e.side() as u8) as u32 , par(p));
    let colour: i32 = match kind {
        2 => 0x1ff9,
        3 => 0x1ff7,
        4 => 0x1ff8,
        5 => 0x1ff6,
        _ => {
            if grav as i32 > random(7) + 2 { 0x210a } else { -1 }
        }
    };
    // event 0x82 (card 4/5 for reasons 5, 10, 11 and the player’s history)
    let v = ftol_x87(exe::playerstats_get_stat(read_usize(G_PLAYER_STATS + 0), e.player(), 0xb, 2, 6.5)) as i8;
    let base = read_i32(G_STAFF_COUNT);
    let list = if !m.is_null() { m.event_list() } else { 0 };
    if list != 0
        && (kind == 5 || kind == 4)
        && (card == 0xa || card == 5 || card == 0xb)
        && !e.staff().is_null()
        && *(e.staff().addr() as *const i32) < base
        && (p.staff().is_null() || read_i32(p.staff().addr()) < base)
        && e.club() != 0
        && exe::human_manager_is_human_club(e.club(), 0, 1, 0, 0) == 0
        && (e.staff().professionalism() as i32) < v as i32 + 10
    {
        let person = e.player();
        let k = 0xfu8.wrapping_sub(v as u8);
        if person.aggression() > (random(5) as u8).wrapping_add(k) as i8
            && person.dirtiness() > (random(5) as u8).wrapping_add(k) as i8
            && person.current_reputation() > (random(0xdac) + 3000) as i16
            && v as i32 > random(3) + 1
        {
            covered!("pass event 0x82");
            let mut ev = [0u8; 0x19];
            ev[0..4].copy_from_slice(&*(e.staff().addr() as *const [u8; 4]));
            ev[4..8].copy_from_slice(&*(e.club() as *const [u8; 4]));
            ev[0xd] = side as u8;
            ev[0xf..0x13].copy_from_slice(&u32::MAX.to_le_bytes());
            ev[0x13..0x15].copy_from_slice(&0x82u16.to_le_bytes());
            ev[0x15..0x19].copy_from_slice(&*(p.staff().addr() as *const [u8; 4]));
            request_buffers(&[(ev.as_ptr() as usize, 0x19)], &[]);
            call(FN_LLIST_ADD_TAIL, list, [0, 0x19, 0, 0, 0]);
        }
    }
    let sound: u32;
    if kind == 7 {
        sound = 0x1f79;
        m.set_restart_type(restart::INDIRECT_FREE_KICK);
    } else if is_in_attacked_box(side, p.cell_x(), p.cell_y()) {
        covered!("pass penalty");
        if colour as i16 == -1 {
            match random(4) {
                0 => narrate(call, event::PENALTY_APPEAL_TURNED_BUT_GIVEN_BY_LINESMAN, u32::MAX, (p.side() as u8) as u32 , u32::MAX),
                1 => narrate(call, event::PENALTY_APPEAL_GIVEN_ALSO_BY_LINESMAN, u32::MAX, (p.side() as u8) as u32 , u32::MAX),
                _ => {}
            }
        }
        sound = 0x1f7a;
        m.set_restart_type(restart::PENALTY);
        m.set_fouled_player(p.addr());
        e.set_match_rating((e.match_rating()).wrapping_sub(500));
        if random(e.staff().pressure() as i32) == 0 {
            let r = random(10);
            if adjust_17(e.addr(), (r as u8).wrapping_neg() as i8) != 0 {
                match_performance(e.addr(), 0);
            }
        }
    } else {
        sound = 0x1f79;
        m.set_restart_type(restart::FREE_KICK);
    }
    m.set_ball_x(((p.cell_x() as u8)) as i8);
    m.set_ball_y(((p.cell_y() as u8)) as i8);
    m.set_possession_side(((p.side() as u8)) as i8);
    m.set_ball_holder(MatchPlayer((0) as usize));
    if sound == 0x1f7a {
        narrate(call, event::RESTART_PENALTY, u32::MAX, (p.side() as u8) as u32 , u32::MAX);
    }
    let sent_off = matches!(kind, 3..=6);
    if colour as i16 > -1 {
        if (play == 0x2c || play == 0x2f) && advantage != 0 {
            narrate(call, if play == 0x2f { event::PLAY_ACTING_ELBOW } else { event::PLAY_ACTING }, p.commentary_id() as u32 , (p.side() as u8) as u32 , par(e));
            if sent_off || sound == 0x1f7a {
                e.set_sent_off(1);
            }
        }
        if random(4) == 0 {
            let x = random(grav as i32);
            if x > random(0x14) {
                let t = m.r#match();
                let club = Club(read_usize(t + (if e.side() == 0 { 0x20 } else { 0x1c })));
                let k = club.nation().addr();
                if k != 0 && read_i8(k + nation::FIRST_LANGUAGE) == 8 {
                    narrate(call, event::SILENT_OFF_OFF_OFF, 0, 0, u32::MAX);
                }
            }
            narrate(call, event::REFEREE_CALLS_PLAYER_OVER, e.commentary_id() as u32 , (e.side() as u8) as u32 , u32::MAX);
        }
        narrate(call, colour as u32, e.commentary_id() as u32 , (e.side() as u8) as u32 , u32::MAX);
        if sent_off {
            covered!("pass sending off");
            player_left_pitch_with(m, e, 0, call);
        }
    }
    if sound != 0x1f7a {
        let c = MatchPlayer(choose_taker(m.addr(), side, m.restart_type(), 0));
        if c.is_null() {
            narrate(call, sound, 0xff, (p.side() as u8) as u32 , u32::MAX);
        } else {
            if kind == 7 {
                narrate(call, event::RESTART_INDIRECT_FREEKICK, c.commentary_id() as u32 , (p.side() as u8) as u32 , u32::MAX);
            } else {
                narrate(call, sound, 0xff, (p.side() as u8) as u32 , u32::MAX);
            }
            let far = (side == 1 && p.cell_y() < 4) || (side == 0 && p.cell_y() > 7);
            if sound == 0x1f79 && advantage == 0 && far {
                if kind == 7 {
                    if !is_in_attacked_box(side, p.cell_x(), p.cell_y()) {
                        narrate(call, event::FREE_KICK_CHANCE_INDIRECT, c.commentary_id() as u32 , (p.side() as u8) as u32 , u32::MAX);
                    }
                } else if !(2..=6).contains(&p.cell_x()) {
                    narrate(call, event::FREE_KICK_CHANCE_WIDE, c.commentary_id() as u32 , (p.side() as u8) as u32 , u32::MAX);
                } else {
                    narrate(call, event::FREE_KICK_CHANCE_CENTRAL, c.commentary_id() as u32 , (p.side() as u8) as u32 , u32::MAX);
                }
            }
        }
    }
    if special_code(play) == 0 {
        let extra = sent_off || sound == 0x1f7a;
        if advantage != 0 {
            narrate(call, event::LOOKED_LIKE_A_DIVE, p.commentary_id() as u32 , (p.side() as u8) as u32 , u32::MAX);
            if kind == 4 || kind == 5 {
                e.set_sent_off(1);
            }
            if extra && random(2) == 0 {
                narrate(call, event::TEAM_ARGUES_WITH_REFEREE, u32::MAX, zero(p), u32::MAX);
            }
        } else if random(9) == 0 {
            narrate(call, event::HARSH_DECISION, u32::MAX, zero(p), u32::MAX);
            if random(3) == 0 {
                narrate(call, event::REFEREES_A_WANKER, u32::MAX, zero(p), u32::MAX);
            }
            if extra && random(2) == 0 {
                narrate(call, event::TEAM_ARGUES_WITH_REFEREE, u32::MAX, zero(p), u32::MAX);
            }
        }
        apply_to_team(m.addr(), e.addr(), weight);
        call(FN_MATCH_PLAYER_REACT_TO_FOUL_DECISION, e.addr(), [0; 5]);
    }
    e.set_match_rating((e.match_rating()).wrapping_sub(0x19));
}

/// Picks one of seven commentary codes by the pass direction bits (0x10, 0x20, 0x40, 2, 4, 1, 8), else the default.
pub(crate) fn commentary_by_direction(bl: u8, c: [u32; 7], default: u32) -> u32 {
    for (k, f) in [0x10u8, 0x20, 0x40, 2, 4, 1, 8].iter().enumerate() {
        if bl & f != 0 {
            return c[k];
        }
    }
    default
}

/// { `execute_pass` } (ret 0x1c, match_pl.cpp, ~22 KB) with the calls that touch things outside the match engine injected:
/// executes the pass of `p` (type 6..=0x5e) from (x, y) to (tx, ty), with `receptor` (or 0) and the output flag (1 when
/// the pass does not reach the receiver); returns 1 if the ball stays in play.
///
/// The pass rating from the type and the distance; the challenger (`exe::cm3_match_engine_get_opposition_challenge`) with the foul (as in the 50-50) or the
/// tackle; without him, stamina, the inaccurate pass (the target drawn by the factor of `engine::WEATHER`), the cost at +0x35,
/// the approach commentary, the pass-type commentary (by direction, by the output and by the engine's +0x1a7), the next
/// set piece (`engine::BALL_HEIGHT`, `engine::BALL_ROLL`) and the trace (0x6ccb60): from the table, a shot (`shot_outcome`/`shot_on_goal`) or the ball in
/// transit (`engine::BALL_TRANSIT_TICKS`..`engine::TRANSIT_ORIGIN_Y`, `engine::BALL_RECEIVER`), and ball out (`exe::cm3_match_engine_ball_out_of_play`).
#[allow(clippy::too_many_arguments, clippy::cognitive_complexity)]
pub(crate) unsafe fn execute_pass_injected(p: MatchPlayer, x: i8, y: i8, kind_in: i8, out: *mut u8, receiver: MatchPlayer, tx_in: i8, ty_in: i8, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) -> u8 {
    let m = p.engine();
    let side = p.side();
    let (mut tipo, mut tx, mut ty) = (kind_in, tx_in, ty_in);
    // commentary with seven arguments (a5 | a6 << 8 and a7 << 16 in the code)
    let narrar7 = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: i8| {
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code | (a7 as u8 as u32) << 16, m.addr() as u32, a3, a4, (a5 & 0xff) | (a6 & 0xff) << 8]);
    };
    // the stamina and the distance
    let r0 = random({
        let v = 10000 - ftol_x87(p.stamina() as f64) as i16 as i32;
        v * v / 50000
    }) as i16 as i32;
    let mut d = distance_between(x, y, tx, ty);
    let k = if (p.passing() as f64) < read_f32(rdata::F32_1) as f64 { read_f32(rdata::F32_1) as f64 } else { p.passing() as f64 };
    let mut l14 = random(ftol_x87(d as f64 * d as f64 * d as f64 * d as f64 * read_f32(rdata::F32_4) as f64 / k));
    if receiver.is_null() {
        l14 = random(l14 as i16 as i32);
    }
    if (d as f64) < read_f64(rdata::F64_2) && tipo != 0x3d && tipo != 0x5c {
        l14 = l14.wrapping_add(ftol_x87(read_f32(rdata::F32_250) as f64 - d as f64 * read_f32(rdata::F32_125) as f64));
    }
    let five = |v: f64| ((ftol_x87(v * read_f32(rdata::F32_9) as f64 + read_f64(rdata::F64_2_5)) as i8 as i32 / 5) * 5) as i8;
    let mut l12: i8 = 1;
    let c5 = five(d as f64);
    if c5 as i32 >= 1 {
        l12 = c5;
    }
    if tipo != 0x36 && tipo != 0x5c && tipo != 0x3d {
        write_u8(m.addr() + engine::SIDE_PLAYED_BALL + side as isize as usize, 1);
    }
    let mut out_play = 0u16;
    classify_move(p.addr(), tipo as i16, x, y, tx, ty, (d as f64 + read_f64(rdata::F64_1)) as f32, &mut out_play);
    let l20 = random(out_play as i16 as i32);
    // the pass rating by type
    let mut l13 = false;
    let wp = |o: usize| read_i16(p.addr() + o);
    let mut bp: i16 = match tipo {
        6..=8 => pass_rating_by_position(p, wp(0x11a + tipo as usize * 2), l20, l14),
        0x5e => pass_rating_by_position(p, wp(match_player::MOVE_SKILL + 0x10), l20, l14),
        0x34 | 0x37 => {
            l13 = true;
            wp(match_player::MOVE_SKILL + 0x68).wrapping_sub((l14 as i16 as i32 / 5) as i16).wrapping_add(300)
        }
        0x36 => {
            l13 = true;
            wp(match_player::MOVE_SKILL + 0x6c).wrapping_sub((l14 as i16).wrapping_add(l14 as i16))
        }
        0x5a => {
            l13 = true;
            wp(match_player::MOVE_SKILL + 0x3c).wrapping_sub(l14 as i16).wrapping_add(300)
        }
        0x5b | 0x5c => wp(match_player::MOVE_SKILL + 0x7a).wrapping_sub(l14 as i16),
        0x5d => wp(match_player::MOVE_SKILL + 0x16).wrapping_sub(l20 as i16).wrapping_sub(l14 as i16),
        _ => wp(0x11a + (tipo as isize * 2) as usize).wrapping_sub(l20 as i16).wrapping_sub(l14 as i16),
    };
    if m.ball_height() == 5 && d as f64 > read_f64(rdata::F64_2_1) {
        let (n, c) = match m.weather() {
            1 => (7, 0x9689d0),
            2 => (5, 0x96af30),
            3 => (3, 0x9689d8),
            4 => (3, 0x96a678),
            _ => (0, 0),
        };
        if n != 0 && random(n) == 0 {
            covered!("pass penalty shootout contest");
            bp = bp.wrapping_mul(ftol_x87(bp as f64 * read_f64(c)) as i16);
        }
    }
    let r1 = random(r0 as i16 as i32);
    // the attack rating: only the low 16 bits are read later
    let l44 = wp(match_player::BALL_CONTROL).wrapping_sub(r1 as i16).wrapping_add(random(bp as i32) as i16).wrapping_add(wp(match_player::SPACE_ON_BALL));
    // o desafiante
    let (mut a, mut bb, mut nota, mut play, mut arriscado) = (0u8, 0u8, 0i16, 0i8, 0i8);
    let e = MatchPlayer(if m.ball_height() == 4 || l13 { 0 } else { opposition_challenge(m.addr(), p.addr(), side, 0x6c, &mut a, &mut bb, &mut nota, &mut play, &mut arriscado, 0) });
    tackle_injury_with(m, p, 0x6c, e.addr(), play as i16, 0, call);
    if !e.is_null() && nota as i32 >= wp(match_player::BALL_CONTROL) as i32 + 200 {
        let (mut cartao, mut grav, mut vantagem) = (0u8, 0i8, 0u8);
        let kind_foul = foul_in_engine(m.addr(), e.addr(), p.addr(), play, 0x6c, &mut cartao, &mut grav, &mut vantagem);
        if m.live_match() != 0
            && is_in_attacked_box(side, e.cell_x(), e.cell_y())
            && (special_code(play) != 0 || vantagem != 0 || random(e.match_temper() as i32) < -10)
            && random(3) != 0
        {
            narrar7(call, event::PENALTY_CLAIM_SOUND, e.commentary_id() as u32 , (e.side() as u8) as u32 , 0xff, 0xff, 0);
        }
        if kind_foul != 0 {
            if random(10) == 0 && arriscado == 0 {
                covered!("pass foul only recorded");
                record_move(m.addr(), play as i16 as u16, e.addr() as u32, p.addr() as u32, 0, kind_foul, p.cell_x() as u8 , p.cell_y() as u8 , cartao, grav as u8);
            } else {
                covered!("pass foul punished");
                pass_foul_injected(m, e, p, kind_foul, cartao, grav, arriscado, vantagem, play, call);
                return 0;
            }
        }
        // the incident record skips the penalty calculation (0x6fb667 goes straight to 0x6fc0e5)
        let penalty = kind_foul == 0 && vantagem != 0 && (is_in_attacked_box(side, p.cell_x(), p.cell_y()) || arriscado != 0);
        covered!("pass tackled");
        pass_intercepted_injected(m, p, e, play, nota, a, vantagem, penalty, call);
        return 0;
    }
    // no challenger: the stamina of the passer
    if !is_in_attacked_box(side, p.cell_x(), p.cell_y()) && random(p.match_temper() as i32) < -10 {
        covered!("pass out of breath");
        let person = p.staff();
        let mut v = p.confidence() as f64 * read_f32(rdata::F32_1_049999952) as f64;
        p.set_confidence(v as f32);
        let lim = ((25 - person.temperament() as i32) * 2) as f32;
        if !(v > lim as f64) {
            v = lim as f64;
        }
        p.set_confidence(v as f32);
        if v > read_f64(rdata::F64_100) {
            p.set_confidence(100.0);
        }
        narrar7(call, event::BOO_SPECIFIC_PLAYER, u32::MAX, (side == 0) as u32, 0xff, 0xff, 0);
        if random(person.pressure() as i32 * 20 + 10) == 0 {
            let r = random(3);
            if adjust_17(p.addr(), (r as u8).wrapping_neg() as i8) != 0 {
                match_performance(p.addr(), 0);
            }
        }
    }
    m.set_passer(p.addr());
    m.set_pass_type(tipo as i16);
    p.set_passes((p.passes()).wrapping_add(1));
    if random(p.staff().pressure() as i32 * 20 + 10) == 0 {
        let r = random(3);
        if adjust_17(p.addr(), (r as u8).wrapping_neg() as i8) != 0 {
            match_performance(p.addr(), 0);
        }
    }
    let mut l24 = 0i32;
    if m.ball_holder().addr() != 0 {
        l24 = m.shot_pending() as i32;
        m.set_momentum_b(0u32 as i32);
        m.set_possession_side(0xffu8 as i8);
        write_usize(m.addr() + engine::BALL_HOLDER, 0);
        m.set_shot_pending(0u8 as i8);
        p.set_space_on_ball(0);
        p.set_ball_control(0);
    }
    m.set_pass_power((l44.wrapping_sub(nota)) as u16);
    m.set_pass_target_x(x as u8);
    m.set_pass_target_y(y as u8);
    // the pass accuracy
    let mut factor = (m.ball_height() as f64 * read_f64(rdata::F64_0_3) + read_f64(rdata::F64_1)) as f32;
    let c = match m.weather() {
        1 => 0x96d7bc,
        2 => 0x96d3d4,
        3 => 0x96d7b8,
        4 => 0x96d7b4,
        _ => 0,
    };
    if c != 0 {
        factor = (factor as f64 * read_f32(c) as f64) as f32;
    }
    let r = random(ftol_x87(factor as f64 * factor as f64 * read_f32(rdata::F32_10) as f64));
    if (l44 as i32 - nota as i32) < r {
        covered!("pass inaccurate");
        let e8 = ftol_x87((factor as f64 * d as f64 + read_f64(rdata::F64_1)) * read_f64(rdata::F64_0_5)) as i8 as i32;
        let s1 = random(e8);
        let s2 = random(e8);
        let nx = (tx as u8).wrapping_sub(s1 as u8).wrapping_add(s2 as u8) as i8;
        let ny = if !m.is_null() && table_a(m.addr(), p.addr()) == 1 && random((wp(match_player::SPACE_ON_BALL) as i32 + 400) * 50) != 0 {
            ty
        } else {
            let s1 = random(e8);
            let s2 = random(e8);
            (ty as u8).wrapping_sub(s1 as u8).wrapping_add(s2 as u8) as i8
        };
        if nx != tx || ny != ty {
            if !receiver.is_null() {
                if !m.is_null() && table_a(m.addr(), p.addr()) == 1 {
                    p.set_match_rating(wp(match_player::MATCH_RATING).wrapping_sub(0x32));
                } else if is_in_defending_half(side, y) && is_in_defending_half(side, ny) {
                    p.set_match_rating(wp(match_player::MATCH_RATING).wrapping_sub(0x6e));
                }
                p.set_match_rating(wp(match_player::MATCH_RATING).wrapping_sub(if matches!(tipo, 8 | 7 | 0x5e | 6) { 0xf } else { 0x64 }));
            }
            ty = ny;
            tx = nx;
            d = distance_between(x, y, nx, ny);
        }
    }
    // the cost of the pass
    if !receiver.is_null() {
        if *out != 0 && limit(side as u8, ty) != 0 {
            p.set_match_rating(wp(match_player::MATCH_RATING).wrapping_sub(if !m.is_null() && table_a(m.addr(), p.addr()) == 1 { 0xd } else { 0x14 }));
        } else {
            if !m.is_null() && table_a(m.addr(), p.addr()) == 1 {
                p.set_match_rating(wp(match_player::MATCH_RATING).wrapping_sub(0x42));
            } else if is_in_defending_half(side, y) && is_in_defending_half(side, ty) {
                p.set_match_rating(wp(match_player::MATCH_RATING).wrapping_sub(0x64));
            }
            p.set_match_rating(wp(match_player::MATCH_RATING).wrapping_sub(if matches!(tipo, 8 | 7 | 6) { 0x14 } else { 0x48 }));
        }
    } else {
        p.set_match_rating(wp(match_player::MATCH_RATING).wrapping_sub(0x24));
    }
    // the approach commentary (where he takes the move)
    let action = wp(match_player::ACTION);
    let setpiece = matches!(tipo, 6 | 7 | 8 | 0x5e);
    if !matches!(action, 0x12 | 0x11 | 0x10 | 0xf) && tipo != 8 && !setpiece && !l13 {
        let r = random(0x14);
        if l12 as i32 >= 30 - r && m.ball_height() < 3 && !(!m.is_null() && table_a(m.addr(), p.addr()) == 1) && random(3) == 0 {
            let t = if side == 0 { distance_table_cell_yx(p.cell_y() as i32 - 0xb, p.cell_x() as i32 - 4) } else { distance_to_point(p.addr(), 4, 0) };
            let c5 = five(t as f64);
            let n5: i8 = if (c5 as i32) < 1 { 1 } else { c5 };
            let (px, py) = (p.cell_x(), p.cell_y());
            let bottom = (side == 0 && py > 7) || (side == 1 && py < 4);
            let withdrawn = (side == 0 && py < 4) || (side == 1 && py > 7);
            let corner_own = (side == 0 && px < 2) || (side == 1 && px > 6);
            let corner_other = (side == 0 && px > 6) || (side == 1 && px < 2);
            let code = if bottom {
                if corner_own {
                    Some(event::IN_LEFT_ATTACK)
                } else if corner_other {
                    Some(event::IN_RIGHT_ATTACK)
                } else if is_in_attacked_box(side, px, py) {
                    None
                } else {
                    Some(event::IN_CENTRAL_ATTACK)
                }
            } else if withdrawn {
                Some(if corner_own { 0x215a } else if corner_other { 0x215c } else { 0x215b })
            } else if (side == 0 && px < 2) || (side == 1 && px > 6) {
                Some(event::IN_LEFT_MIDFIELD)
            } else if corner_other {
                Some(event::IN_RIGHT_MIDFIELD)
            } else if (px as i32 - 4).abs() < 2 && (py == 5 || py == 6) && random(2) != 0 {
                Some(event::IN_CENTRAL_MIDFIELD)
            } else {
                None
            };
            if let Some(cn) = code {
                covered!("pass narrated approach");
                narrar7(call, cn, p.commentary_id() as u32 , side as u8 as u32, 0xff, 0xff, n5);
            }
        }
    }
    // the pass direction and the commentary by type
    let mut l54: i32 = -1;
    let rp = |o: usize| if !receiver.is_null() { read_u8(receiver.addr() + o) as u32  } else { 0 };
    let (bl, al): (u8, u8);
    if setpiece {
        let mut l13b = 0u8;
        if (side == 0 && x < 3) || (side == 1 && x > 5) {
            l13b = 1;
        } else if (side == 1 && x < 3) || (side == 0 && x > 5) {
            l13b = 2;
        }
        let dif = ((x as i32 - 4).abs() as u8).wrapping_sub((x as i32 - tx as i32).abs() as u8) as i8;
        bl = l13b;
        al = if dif > 0 { l13b | 8 } else if dif < 0 { l13b | 4 } else { l13b };
    } else {
        let mut f = 0u8;
        if !receiver.is_null() && !receiver.engine().is_null() && table_a(receiver.engine().addr(), receiver.addr()) == 1 {
            f = 0x80;
        }
        if (side == 0 && ty > y) || (side == 1 && ty < y) {
            f |= 1;
        } else if (side == 0 && ty < y) || (side == 1 && ty > y) {
            f |= 8;
        }
        let dy = (ty as i32 - y as i32).abs();
        if dy < 2 {
            let dx = (tx as i32 - x as i32).abs();
            if ((side == 0 && tx < x) || (side == 1 && tx > x)) && dy <= dx {
                f |= 2;
            } else if ((side == 0 && tx > x) || (side == 1 && tx < x)) && dy <= dx {
                f |= 4;
            }
        }
        if !is_in_attacked_box(side, p.cell_x(), p.cell_y()) && band((side == 0) as u8, tx, ty) != 0 {
            f |= 0x10;
        }
        let long = (side == 1 && p.cell_y() < 3) || (side == 0 && p.cell_y() > 8) || (side == 0 && ty as i32 > y as i32 + 3) || (side == 1 && (ty as i32) < y as i32 - 3);
        if long {
            if off_centre(tx) != 0 && ((side == 0 && tx < p.cell_x() && tx < 2) || (side == 1 && tx > p.cell_x() && tx > 6)) {
                f |= 0x20;
            } else if off_centre(tx) != 0 && ((side == 0 && tx > p.cell_x() && tx > 6) || (side == 1 && tx < p.cell_x() && tx < 2)) {
                f |= 0x40;
            }
        }
        if side == 0 && tx == 4 && ty == 0xc && (d as f64) < read_f64(rdata::F64_2) {
            tipo = if tipo != 0x3d { 0x5d } else { 0x5c };
        } else if side == 1 && tx == 4 && ty == -1 && (d as f64) < read_f64(rdata::F64_2) {
            tipo = if tipo != 0x3d { 0x5d } else { 0x5c };
        } else if m.ball_height() < 4 && tipo != 0x5d && tipo != 0x5c && tx == 4 && (ty == -1 || ty == 0xc) {
            l54 = 0x211f;
        }
        bl = f;
        al = l13 as u8;
    }
    let n = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32| narrar7(call, code, p.commentary_id() as u32 , side as u8 as u32, 0xff, 0xff, l12);
    let nr = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32, a7: i8| narrar7(call, code, p.commentary_id() as u32 , side as u8 as u32, rp(match_player::COMMENTARY_ID), rp(match_player::SIDE), a7);
    let group = |out_v: u8, l24: i32, c: [[u32; 7]; 4]| -> [u32; 7] {
        match (out_v != 0, l24 != 0) {
            (false, false) => c[0],
            (false, true) => c[1],
            (true, false) => c[2],
            (true, true) => c[3],
        }
    };
    let of_side = |al: u8, c: [u32; 3]| if al & 8 != 0 { c[0] } else if al & 4 != 0 { c[1] } else { c[2] };
    match tipo {
        9 => {
            if (ty >= 0xc && side == 1) || (ty < 0 && side == 0) {
                n(call, if tx != 4 && random(4) != 0 { event::CLEARS_BALL_BEHIND } else { event::GOES_TO_CLEAR_BALL_BEHIND });
            } else {
                n(call, if (exe::match_player_is_in_penalty_area(p, side as u8) as u8) == 0 { event::LONG_BALL } else { event::CLEAR_BALL });
            }
        }
        0x3e => n(call, event::GOALKEEPER_CLEARANCE_FROM_HELD),
        0x5b => {
            if (0..0xc).contains(&ty) {
                n(call, event::HEAD_CLEAR);
            } else {
                n(call, if tx != 4 && random(4) != 0 { event::HEADS_BALL_BEHIND } else { event::GOES_TO_HEAD_BALL_BEHIND });
            }
        }
        0x5d => n(call, commentary_by_direction(bl, [event::PASS_NO_DESTINATION_PLAYER_INTO_AREA, event::PASS_NO_DESTINATION_PLAYER_LEFT_WING, event::PASS_NO_DESTINATION_PLAYER_RIGHT_WING, event::PASS_NO_DESTINATION_PLAYER_LEFT, event::PASS_NO_DESTINATION_PLAYER_RIGHT, event::PASS_NO_DESTINATION_PLAYER_FORWARD, event::PASS_NO_DESTINATION_PLAYER_BACK], event::PASS_IT)),
        6 | 8 | 0x5e => {
            let code = if al & 1 != 0 {
                if l24 != 0 { of_side(al, [0x20c3, 0x20c1, 0x20bf]) } else { of_side(al, [0x20bd, 0x20bb, 0x20b9]) }
            } else if al & 2 != 0 {
                if l24 != 0 { of_side(al, [0x20c4, 0x20c2, 0x20c0]) } else { of_side(al, [0x20be, 0x20bc, 0x20ba]) }
            } else {
                0x1f73
            };
            narrar7(call, code, p.commentary_id() as u32 , side as u8 as u32, 0xff, 0xff, 0);
        }
        7 => {
            let code = if al & 1 != 0 {
                if l24 != 0 { of_side(al, [0x20cf, 0x20cd, 0x20cb]) } else { of_side(al, [0x20c9, 0x20c7, 0x20c5]) }
            } else if al & 2 != 0 {
                if l24 != 0 { of_side(al, [0x20d0, 0x20ce, 0x20cc]) } else { of_side(al, [0x20ca, 0x20c8, 0x20c6]) }
            } else {
                0x21e4
            };
            narrar7(call, code, p.commentary_id() as u32 , side as u8 as u32, 0xff, 0xff, 0);
        }
        0x5c => n(call, event::HEAD_IT),
        0x3d => {
            let rr = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32| narrar7(call, code, p.commentary_id() as u32 , side as u8 as u32, rp(match_player::COMMENTARY_ID), rp(match_player::SIDE), 0);
            if bl & 0x80 != 0 && bl & 1 == 0 {
                rr(call, event::HEADER_BACK_TO_KEEPER);
            } else if band((side == 0) as u8, tx, ty) != 0 {
                rr(call, event::KNOCKDOWN_HEADER);
            } else if bl & 2 != 0 {
                rr(call, event::HEADED_PASS_LEFT);
            } else if bl & 4 != 0 {
                rr(call, event::HEADED_PASS_RIGHT);
            } else if bl & 1 != 0 {
                rr(call, event::HEADED_PASS_FORWARD);
            } else {
                rr(call, if bl & 8 != 0 { event::HEADED_PASS_BACK } else { event::HEADER_PASS });
            }
        }
        0x34 => {
            if (d as f64) < read_f64(rdata::F64_3) {
                n(call, event::TAKE_SHORT_CORNER);
            } else {
                n(call, if band((side == 0) as u8, tx, ty) == 0 { event::TAKE_CORNER_TO_EDGE_OF_BOX } else { event::TAKE_CORNER });
            }
        }
        0x5a => n(call, event::TAKE_GOAL_KICK),
        0x37 => n(call, if off_centre(tx) != 0 { event::PLAYS_IT_SHORT_DOWN_THE_WING } else { event::TAKE_FREE_KICK }),
        0x36 => {
            if !receiver.is_null() {
                nr(call, event::TAKE_THROW_IN, l12);
            } else {
                n(call, event::TAKE_THROW_IN_NO_DEST);
            }
        }
        0x1f => {
            if bl & 0x80 != 0 && bl & 1 == 0 {
                nr(call, event::PASS_BACK_TO_KEEPER, 0);
            } else {
                let c = if m.ball_height() == 0 {
                    group(*out, l24, [
                        [0x2026, 0x2027, 0x2028, 0x2023, 0x2024, 0x2022, 0x2025],
                        [0x202d, 0x202e, 0x202f, 0x202a, 0x202b, 0x2029, 0x202c],
                        [0x2034, 0x2035, 0x2036, 0x2031, 0x2032, 0x2030, 0x2033],
                        [0x203b, 0x203c, 0x203d, 0x2038, 0x2039, 0x2037, 0x203a],
                    ])
                } else {
                    group(*out, l24, [
                        [0x2042, 0x2043, 0x2044, 0x203f, 0x2040, 0x203e, 0x2041],
                        [0x2049, 0x204a, 0x204b, 0x2046, 0x2047, 0x2045, 0x2048],
                        [0x2050, 0x2051, 0x2052, 0x204d, 0x204e, 0x204c, 0x204f],
                        [0x2057, 0x2058, 0x2059, 0x2054, 0x2055, 0x2053, 0x2056],
                    ])
                };
                nr(call, commentary_by_direction(bl, c, event::ATTEMPT_PASS_CHIP), l12);
            }
        }
        0xb => {
            if bl & 0x80 != 0 && bl & 1 == 0 {
                nr(call, event::PASS_BACK_TO_KEEPER, 0);
            } else if (exe::match_player_is_in_penalty_area(receiver, (side == 0) as u8) as u8) != 0 && (exe::match_player_is_in_penalty_area(p, (side == 0) as u8) as u8) != 0 && (d as f64) < read_f64(rdata::F64_2) {
                nr(call, event::SQUARE_PASS_IN_AREA, l12);
            } else {
                let c = group(*out, l24, [
                    [0x205e, 0x205f, 0x2060, 0x205b, 0x205c, 0x205a, 0x205d],
                    [0x2065, 0x2066, 0x2067, 0x2062, 0x2063, 0x2061, 0x2064],
                    [0x206c, 0x206d, 0x206e, 0x2069, 0x206a, 0x2068, 0x206b],
                    [0x2073, 0x2074, 0x2075, 0x2070, 0x2071, 0x206f, 0x2072],
                ]);
                nr(call, commentary_by_direction(bl, c, event::ATTEMPT_PASS_FLOOR), l12);
            }
        }
        0x1e => {
            if bl & 0x80 != 0 && bl & 1 == 0 {
                nr(call, event::PASS_LONG_BACK_TO_KEEPER, 0);
            } else {
                let c = group(*out, l24, [
                    [0x2096, 0x2097, 0x2098, 0x2093, 0x2094, 0x2092, 0x2095],
                    [0x209d, 0x209e, 0x209f, 0x209a, 0x209b, 0x2099, 0x209c],
                    [0x20a4, 0x20a5, 0x20a6, 0x20a1, 0x20a2, 0x20a0, 0x20a3],
                    [0x20ab, 0x20ac, 0x20ad, 0x20a8, 0x20a9, 0x20a7, 0x20aa],
                ]);
                nr(call, commentary_by_direction(bl, c, event::ATTEMPT_PASS_LONG_HIGH), l12);
            }
        }
        0x3c => {
            if bl & 0x80 != 0 && bl & 1 == 0 {
                nr(call, event::PASS_LONG_BACK_TO_KEEPER, 0);
            } else {
                let c = group(*out, l24, [
                    [0x207a, 0x207b, 0x207c, 0x2077, 0x2078, 0x2076, 0x2079],
                    [0x2081, 0x2082, 0x2083, 0x207e, 0x207f, 0x207d, 0x2080],
                    [0x2088, 0x2089, 0x208a, 0x2085, 0x2086, 0x2084, 0x2087],
                    [0x208f, 0x2090, 0x2091, 0x208c, 0x208d, 0x208b, 0x208e],
                ]);
                nr(call, commentary_by_direction(bl, c, event::ATTEMPT_PASS_LONG_MID), l12);
            }
        }
        _ => {
            // simplification: the original stops the game (”MATCH_PLAYER::pass() - unknown pass”); the callers only use the 16 types above
            linha(&format!("engine: execute_pass: unknown kind {:#x}", tipo));
            std::process::abort();
        }
    }
    if l54 as i16 > -1 {
        n(call, l54 as u32);
    }
    // the next set piece (+0x8ea9) and its time (+0x8eaa)
    let (v, t): (i8, i8) = match tipo {
        0x34 | 0x37 => {
            let v = if (d as f64) < read_f64(rdata::F64_3) && band((side == 0) as u8, tx, ty) == 0 {
                0
            } else if random(0x28) != 0 {
                4
            } else {
                random(3) as i8
            };
            (v, random(3) as i8 + 1)
        }
        0x1e | 8 => (4, random(3) as i8 + 1),
        0x3c | 0x1f | 0x20 => {
            let r = if random(3) != 0 { random(4) } else { 0 };
            (4 - r as i8, random(2) as i8 + 1)
        }
        0xb | 7 => ((random(7) == 0) as i8, random(2) as i8),
        9 | 0x3e | 0x5a => {
            let r = if random(0x23) != 0 { 0 } else { random(2) };
            (4 - r as i8, random(2) as i8 + 2)
        }
        _ => {
            let v = if random(3) != 0 { 2 - random(2) as i8 } else { 4 - random(4) as i8 };
            (v, random(2) as i8)
        }
    };
    m.set_ball_height((v as u8) as i8);
    m.set_ball_roll((t as u8) as i8);
    let mut bl2 = m.ball_height();
    let cai = (*out != 0 && bl2 > 0 && random(3) == 0) || (bl2 < 4 && wp(match_player::BALL_CONTROL) as i32 > random(200));
    if cai {
        bl2 = bl2.wrapping_sub(random(2) as i8);
        m.set_ball_height((bl2 as u8) as i8);
    }
    let cy = ty.clamp(0, 0xb);
    let cx = tx.clamp(0, 8);
    m.set_ball_direction((by_difference(m.addr(), x, y, cx, cy) as i16) as u16);
    // 0x7003b0: the side of the pass and the possession count
    m.set_last_possession_side((side as u8) as i8);
    if side != -1 {
        write_u8(m.addr() + engine::POSSESSION_COUNTER + side as isize as usize, read_u8(m.addr() + engine::POSSESSION_COUNTER + side as isize as usize).wrapping_add(1));
        let o = (m.addr() + engine::POSSESSION_COUNTER + (side == 0) as usize) as *mut i8;
        if *o > 0 {
            *o = (*o).wrapping_sub(10);
        }
    }
    if !receiver.is_null() && (tx != receiver.cell_x() || ty != receiver.cell_y()) {
        *out = 1;
    }
    let strength = if l44 > -100 { l44 as i32 } else { -100 };
    let r = call(FN_CM3_MATCH_ENGINE_CHECK_PASS_INTERCEPTED_ON_PATH, m.addr(), [x as u8 as u32 | (y as u8 as u32) << 8 | (tx as u8 as u32) << 16 | (ty as u8 as u32) << 24, tipo as u8 as u32, strength as u32, 1, 0]) as u8;
    let away = |m: Engine| !((0..9).contains(&m.ball_x()) && (0..0xc).contains(&m.ball_y()));
    if r != 0 {
        if m.restart_type() != 0 {
            return 0;
        }
        if away(m) {
            covered!("pass traced goes out");
            call(FN_CM3_MATCH_ENGINE_BALL_OUT_OF_PLAY, m.addr(), [(side == 0) as u32, 0, 0, 0, 0]);
        }
        return 0;
    }
    if tx == 4 && (ty == 0xc || ty == -1) {
        covered!("pass becomes shot");
        let contra = (ty == -1) == (side == 0);
        call(if contra { 0x70c040 } else { 0x70a910 }, p.addr(), [d.to_bits(), 0, 0, 0, 0]);
        if m.restart_type() != 0 {
            return 0;
        }
    }
    let v = m.ball_roll() as i32;
    let k = if (v as f64 + read_f64(rdata::F64_0_2)) < read_f64(rdata::F64_1) { read_f64(rdata::F64_1) } else { m.ball_roll() as f64 + read_f64(rdata::F64_0_2) };
    m.set_ball_transit_ticks((ftol_x87((d as f64 + d as f64) / k + read_f64(rdata::F64_0_5)) as u8) as i8);
    m.set_transit_target_x((tx as u8) as i8);
    m.set_transit_target_y((ty as u8) as i8);
    m.set_transit_origin_x((p.cell_x() as u8) as i8);
    m.set_transit_origin_y((p.cell_y() as u8) as i8);
    m.set_ball_receiver(receiver.addr());
    m.set_ball_x((tx as u8) as i8);
    m.set_ball_y((ty as u8) as i8);
    if away(m) {
        covered!("pass in transit goes out");
        call(FN_CM3_MATCH_ENGINE_BALL_OUT_OF_PLAY, m.addr(), [side as u8 as u32, 0, 0, 0, 0]);
    }
    (m.restart_type() == 0) as u8
}

/// Unidades da fita do passe: o evento 0x82 vai para a lista montado na pilha (confere o conteudo).
pub(crate) static RECORD_PASS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// True while the pass tape flag is set and a tape is recording.
pub(crate) fn is_recording_pass() -> bool {
    RECORD_PASS.load(std::sync::atomic::Ordering::Relaxed) && is_recording()
}

/// Rust-mode dispatcher for pass calls (trace 0x6ccb60 with packed coords, shots with distance bits), else as the move.
pub(crate) unsafe fn dispatch_pass_calls(routine: usize, this: usize, a: [u32; 5]) -> u32 {
    match routine {
        0x6ccb60 => {
            let f: unsafe extern "thiscall" fn(usize, i8, i8, i8, i8, i8, u32, u32) -> u8 = core::mem::transmute(routine);
            f(this, a[0] as u8 as i8, (a[0] >> 8) as u8 as i8, (a[0] >> 16) as u8 as i8, (a[0] >> 24) as u8 as i8, a[1] as u8 as i8, a[2], a[3]) as u32
        }
        0x70c040 | 0x70a910 => {
            let f: unsafe extern "thiscall" fn(usize, f32) = core::mem::transmute(routine);
            f(this, f32::from_bits(a[0]));
            0
        }
        _ => dispatch_move_calls(routine, this, a),
    }
}

/// `p`'s pass (type 6..=0x5e) from (x, y) to (tx, ty), with receiver and the output (1 when it does not reach him).
/// Score by type and distance; challenger with foul or dispossession; without him, stamina, inaccurate pass by
/// `engine::WEATHER`'s factor, cost in `match_player::MATCH_RATING`, approach and pass-type commentary, the next set
/// piece (`engine::BALL_HEIGHT`/`engine::BALL_ROLL`) and the trace
/// (`FN_CM3_MATCH_ENGINE_CHECK_PASS_INTERCEPTED_ON_PATH`): shot (`shot_outcome`/`shot_on_goal`) or ball in transit
/// (`engine::BALL_TRANSIT_TICKS`..`engine::TRANSIT_ORIGIN_Y`, `engine::BALL_RECEIVER`). Compared through the tape, with
/// comparison inside the unit
/// Original: `execute_pass` (0x6fad40, match_pl.cpp (22 KB), thiscall, ret 0x1c).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn execute_pass(p: usize, x: u32, y: u32, kind: u32, out: *mut u8, receiver: usize, tx: u32, ty: u32) -> u8 {
    execute_pass_injected(MatchPlayer(p), x as u8 as i8, y as u8 as i8, kind as u8 as i8, out, MatchPlayer(receiver), tx as u8 as i8, ty as u8 as i8, &mut |r, t, a| dispatch_pass_calls(r, t, a))
}

/// Comparer for `execute_pass`: original vs Rust pass execution over a call tape with masks; registers and returns the
/// result.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn compare_execute_pass_inner(p: MatchPlayer, x: u32, y: u32, kind: u32, out: *mut u8, receiver: usize, tx: u32, ty: u32) -> u8 {
    use std::sync::atomic::Ordering::Relaxed;
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, *mut u8, usize, u32, u32) -> u8>(IDX_EXECUTE_PASS);
    let m = p.engine();
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.extend([(m.addr(), ENGINE_SIZE), (G_MOUSE_LEFT_BUTTON_DOWN, 4), (G_CONTRACT_LOOKUP_RESULT, 4), (out as usize, 1)]);
    let t = Fixture(m.r#match());
    for club in [t.home_club(), t.away_club()] {
        reg.extend(club_rows(club.addr()));
    }
    let write = RECORD_716.swap(true, Relaxed);
    let a7 = RECORD_A7.swap(true, Relaxed);
    let passe = RECORD_PASS.swap(true, Relaxed);
    let (r, rr, igual, sequencia, k) = compare_com_fita(
        reg,
        || o(p.addr(), x, y, kind, out, receiver, tx, ty) as u32,
        |chamar| {
            execute_pass_injected(p, x as u8 as i8, y as u8 as i8, kind as u8 as i8, out, MatchPlayer(receiver), tx as u8 as i8, ty as u8 as i8, &mut |rotina, this, args| {
                let mask = match rotina {
                    0x6d6f70 => [0xff_ffff, u32::MAX, 0xff, 0xff, 0xff],
                    0x6cd770 => [0xff, 0xff, 0xffff, 0xff, u32::MAX],
                    0x6cd490 => [0xff, 0, 0, 0, 0],
                    0x62ed70 => [u32::MAX, 0, 0, 0, 0],
                    0x6d0980 => [0xff, 0xff, u32::MAX, u32::MAX, 0],
                    0x897760 => [u32::MAX, 0xff, u32::MAX, 0, 0],
                    0x68d0d0 => [0, u32::MAX, 0, 0, 0],
                    0x6ccb60 => [u32::MAX, 0xff, u32::MAX, u32::MAX, 0],
                    0x70c040 | 0x70a910 => [u32::MAX, 0, 0, 0, 0],
                    0x6e1aa0 | 0x716c90 | 0x6f0630 | 0x714d40 => [0, 0, 0, 0, 0],
                    _ => [0xff, 0, 0, 0, 0],
                };
                chamar(rotina, this, args, mask)
            }) as u32
        },
    );
    RECORD_PASS.store(passe, Relaxed);
    RECORD_A7.store(a7, Relaxed);
    RECORD_716.store(write, Relaxed);
    SCOREBOARD.record(igual && sequencia && (r as u8) == (rr as u8), || format!("execute_pass(kind {:#x}) original={} rust={} {} chamadas: {}", kind as u8, r as u8, rr as u8, k, tape_detail()));
    r as u8
}

/// Port of `exe::match_day_process_player_incidents` (cdecl, match_day.cpp): after the match, walks the event list in [0xb67dc8] (cursor reset to the
/// start; `next_list_item` gives the next) and handles those of the two clubs of `partida` (+0x1c, +0x20) that are not out
/// (`exe::database_is_national_team`), through injected calls.
///
/// Event: +0 person, +4 club, +8 mark, +0x13 type, +0x15 other person. Type 0x82: 0x759610 with the two persons.
///
/// 0x13: with the contract (`exe::contract_manager_get_contract_for_club`), without a mark it clears 0x40 (`exe::staff_contract_clear_flags`) and 0x2000000 (`exe::staff_contract_clear_grievances`); with a mark,
/// if 0x40 is already set and +0x5b < 6, or by random(+0x5b) == 0, the news item `exe::media_create_player_media_story` and 0x2000000 (`exe::staff_contract_apply_event_flags`);
/// otherwise it sets 0x40 (`set_flags`).
///
/// 0x0a: sets 0x4000000 and, with a player sheet (+0x61), if random(+0x5d) < random(5), `has_story` or the contract with
/// more than 0x4000000, and the player sheet's +0xb > random(2000) + 4500, the news item. 0x0b: 0x7daf50.
///
/// 0x1e: by random(+0x5a) < random(10) 0x40000; 0x733a60; with `exe::human_manager_is_human_club` zero and the manager (+0xcf) with player sheet
/// +0x14 > 15, `exe::staff_add_disliked_staff` and -50 in word +0xa of the club's row in [[0xb67a44]] (rows of 0x49 bytes); otherwise -75 in
/// +0xa and +0xc (between 1 and 10000).
///
/// The others: by random(+0x5a) < random(15, 8 or 6 by age +0x18 and +0x5b) 0x40000, and the news item with the type.
pub(crate) unsafe fn post_match_events_injected(fixture: Fixture, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    // those that touch the database go through `chamar` (in Rust mode the game routine; in comparison, the tape)
    let ch = core::cell::RefCell::new(call);
    let duas = |n: usize, a: usize, b: usize, p: usize| (ch.borrow_mut())(0x759610, n, [a as u32, b as u32, p as u32, 0, 0]);
    let remove_40 = |c: usize, f: u32| (ch.borrow_mut())(0x8676d0, c, [f, 0, 0, 0, 0]);
    let remove = |c: usize, f: u32| (ch.borrow_mut())(0x8674e0, c, [f, 0, 0, 0, 0]);
    let por_40 = |c: usize, f: u32| (ch.borrow_mut())(0x867560, c, [f, 0, 0, 0, 0]);
    let por = |c: usize, f: u32, z: u32| (ch.borrow_mut())(0x867700, c, [f, z, 0, 0, 0]);
    let news = |n: usize, p: usize, c: usize, t: u32, pa: usize, z: u32| (ch.borrow_mut())(0x72c1f0, n, [p as u32, c as u32, t, pa as u32, z]);
    let kind_0b = |p: usize, c: usize, pa: usize| (ch.borrow_mut())(0x7daf50, 0, [p as u32, c as u32, pa as u32, 0, 0]);
    let kind_1e = |n: usize, ev: usize, pa: usize| (ch.borrow_mut())(0x733a60, n, [ev as u32, pa as u32, 0, 0, 0]);
    let reserve = |t: usize, p: usize, um: u32| (ch.borrow_mut())(0x547af0, 0, [t as u32, p as u32, um, 0, 0]);
    // the queries that reach 0x68d0d0 (allocates) also go through `chamar`
    let away = |c: usize| (ch.borrow_mut())(0x53b900, 0, [c as u32, 0, 0, 0, 0]) as i32;
    let contract = |n: usize, p: usize, c: usize| (ch.borrow_mut())(0x4cf5f0, n, [p as u32, c as u32, 0, 0, 0]) as usize;
    let test_600a50 = |c: usize, a: u32, b: u32, d: u32, e: u32| (ch.borrow_mut())(0x600a50, 0, [c as u32, a, b, d, e]) as i32;
    let list = || read_usize(G_MATCH_DAY_PLAYER_INCIDENT_LIST);
    let noticias = || read_usize(G_MEDIA);
    let read = |p: usize| read_i32(p);
    let person = |id: i32| staff_at(id as isize).addr();
    let c45 = |c: usize| read_u32(c + contract::GRIEVANCES);
    // the word +o of the club’s row in [[0xb67a44]] minus `menos`, between 1 and 10000
    let adjust = |club: usize, o: usize, minus: i16| {
        let row = (**(G_MANAGER_MANAGER as *const *const usize) as isize + read(club) as isize * 0x49) as usize;
        let w = (row + o) as *mut i16;
        let v = core::ptr::read_unaligned(w).wrapping_sub(minus);
        core::ptr::write_unaligned(w, v.clamp(1, 10000));
    };
    if list() == 0 {
        return;
    }
    write_u32(list() + llist::CURSOR, read_u32(list() + 2));
    let mut k = 0i32;
    while k < read_i16(list()) as i32 {
        let ev = exe::llist_get_next(list());
        if ev == 0 {
            return;
        }
        k += 1;
        let club = club_at(read(ev + 4) as isize).addr();
        if (club != fixture.home_club().addr() && club != fixture.away_club().addr()) || away(club) != 0 {
            continue;
        }
        let kind = read_u16(ev + match_incident::KIND);
        match kind {
            0x82 => {
                covered!("events 0x82");
                duas(noticias(), person(read(ev)), person(read(ev + match_incident::OTHER_PERSON_ID)), fixture.addr());
            }
            0x0b => {
                covered!("events 0x0b");
                kind_0b(person(read(ev)), club, fixture.addr());
            }
            _ => {
                let p = person(read(ev));
                let c = contract(read_usize(G_CONTRACT_MANAGER), p, club);
                if c == 0 {
                    continue;
                }
                match kind {
                    0x13 if read(ev + 8) == 0 => {
                        covered!("events 0x13 no mark");
                        if exe::staff_contract_get_flags(c) & 0x40 != 0 {
                            remove_40(c, 0x40);
                        }
                        if c45(c) & 0x2000000 != 0 {
                            remove(c, 0x2000000);
                        }
                    }
                    0x13 => {
                        let ja = exe::staff_contract_get_flags(c) & 0x40 != 0 && read_i8(p + staff::PROFESSIONALISM) < 6;
                        if !ja && random(read_i8(p + staff::PROFESSIONALISM) as i32) != 0 {
                            covered!("events 0x13 mark");
                            if exe::staff_contract_get_flags(c) & 0x40 == 0 {
                                por_40(c, 0x40);
                            }
                        } else {
                            covered!("events 0x13 news");
                            news(noticias(), p, club, 0x13, fixture.addr(), 0);
                            if c45(c) & 0x2000000 == 0 {
                                por(c, 0x2000000, 0);
                            }
                        }
                    }
                    0x0a => {
                        covered!("events 0x0a");
                        por(c, 0x4000000, 0);
                        if read_usize(p + staff::PLAYER) == 0 {
                            continue;
                        }
                        let a = random(read_i8(p + staff::TEMPERAMENT) as i32);
                        let b = random(5);
                        if a < b || exe::media_has_story_for_player(noticias(), p) != 0 || c45(c) != 0x4000000 {
                            let r = random(2000) + 0x1194;
                            let sheet = PlayerSheet(read_usize(p + staff::PLAYER));
                            if sheet.current_reputation() as i32 > r {
                                covered!("events 0x0a news");
                                news(noticias(), p, club, 0xa, fixture.addr(), 0);
                            }
                        }
                    }
                    0x1e => {
                        covered!("events 0x1e");
                        let a = random(read_i8(p + staff::PRESSURE) as i32);
                        if a < random(10) {
                            por(c, 0x40000, 0);
                        }
                        kind_1e(noticias(), ev, fixture.addr());
                        let r = test_600a50(club, 1, 1, 0, 0);
                        let t = read_usize(club + club::MANAGER);
                        if r == 0 && t != 0 && *((t + staff::NON_PLAYER) as *const usize) != 0 && read_i8(read_usize(t + staff::NON_PLAYER) + non_player::DISCIPLINE) > 0xf {
                            covered!("events 0x1e manager");
                            reserve(t, person(read(ev)), 1);
                            if club != 0 {
                                adjust(club, 0xa, 0x32);
                            }
                        } else if club != 0 {
                            covered!("events 0x1e no manager");
                            adjust(club, 0xa, 0x4b);
                            adjust(club, 0xc, 0x4b);
                        }
                    }
                    _ => {
                        covered!("events others");
                        let age = read_i8(p + staff::YEAR_OF_BIRTH);
                        let a = random(read_i8(p + staff::PRESSURE) as i32);
                        let b = if age < 0x18 && read_i8(p + staff::PROFESSIONALISM) < 0xf {
                            random(0xf)
                        } else if age < 0x20 {
                            random(8)
                        } else {
                            random(6)
                        };
                        if a < b {
                            por(c, 0x40000, 0);
                        }
                        news(noticias(), p, club, kind as u32, fixture.addr(), 0);
                    }
                }
            }
        }
    }
}

/// A player challenges for the ball (tackle) with strength `forca`, height `altura`, style `estilo` and `forte`: rolls
/// the contest, possible foul and referee decision, and the outcome (win, ball deflects); calls play_with with the
/// game's real calls. Returns its result.
pub(crate) unsafe extern "thiscall" fn play(j: usize, strength: u32, height: u32, style: u32, strong: u32) -> u8 {
    play_with(MatchPlayer(j), strength as i16, f32::from_bits(height), style as i8, strong as u8, &mut |rotina, this, a| dispatch_tackle_calls(rotina, this, a))
}

/// `0x6f5810` (ret 4, match_pl.cpp): recovers the match player's stamina (+0x4d) or, with `teto`, sets its ceiling
/// (+0x51), without random draws.
///
/// Without player data (+0x6d) nothing changes. The factor is 1, or 1.4 − 0.0004 × injury (`exe::injury_get_fatigue`) above 1000.
///
/// Without `teto`: on the pitch (0x6c38c0 = 1) it adds 10 × (the player sheet's natural fitness +0x34 + 15) × factor;
/// otherwise, off the bench (+0x19 >= 0), it adds 12 × fitness + 325 (with +0x1f = −1) or the same 10 × (fitness + 15);
/// stamina stops at 10000.
///
/// With `teto`: +0x51 = stamina + (12 × fitness + 85) × factor, with the base multiplied by 5.56 × +0x20 − 255.76 when
/// +0x20 (or +0x21 if the former is −1) is between 46 and 64; without both, on the bench the ceiling is the stamina.
/// Out of play (+0x1c zero) and with a person, if the injury (`get_condition`, up to 6500) exceeds the ceiling, the ceiling
/// becomes 6500.
///
/// Finally the ceiling adds +0x59 and stops at 10000.
pub(crate) unsafe extern "thiscall" fn recover_stamina(j: usize, ceiling: u8) {
    let j = MatchPlayer(j);
    let f = |o: usize| (j.addr() + o) as *mut f32;
    let sheet = j.player();
    if sheet.is_null() {
        return;
    }
    let injuries = read_usize(G_INJURY);
    let person = j.staff();
    let mut factor = 1.0f64;
    let v = exe::injury_get_fatigue(injuries, read_u32(person.addr()));
    if v > 1000 {
        factor = read_f64(rdata::F64_1_4) - v as f64 * read_f64(rdata::F64_0_0004);
    }
    let ritmo = sheet.natural_fitness() as i32;
    if ceiling == 0 {
        let m = j.engine();
        let base = if !m.is_null() && exe::cm3_match_engine_get_player_position(m, j) == 1 {
            Some((ritmo + 15) * 10)
        } else if j.position() < 0 {
            None
        } else if j.minute_on() == -1 {
            Some(ritmo * 12 + 0x145)
        } else {
            Some((ritmo + 15) * 10)
        };
        if let Some(base) = base {
            let x = base as f64 * factor + *f(match_player::STAMINA) as f64;
            *f(match_player::STAMINA) = x as f32;
            if x > read_f64(rdata::F64_10000) {
                *f(match_player::STAMINA) = 10000.0;
            }
        }
    } else {
        let mark = if j.minute_off() >= 0 { j.minute_off() } else { j.minute_left_pitch() };
        let k = ritmo * 12 + 0x55;
        if mark < 0 && j.position() < 0 {
            *f(match_player::STAMINA_CEILING) = *f(match_player::STAMINA);
        } else {
            let v = if mark > 0x2d && mark < 0x41 { (mark as f64 * read_f64(rdata::F64_5_56) - read_f64(rdata::F64_255_76)) * k as f64 } else { k as f64 };
            *f(match_player::STAMINA_CEILING) = (v * factor + *f(match_player::STAMINA) as f64) as f32;
            if j.injury_forces_off() == 0 && !person.is_null() {
                let l = exe::injury_get_condition(injuries, person, 0).min(0x1964);
                if l as f32 > *f(match_player::STAMINA_CEILING) {
                    *f(match_player::STAMINA_CEILING) = 6500.0;
                }
            }
        }
    }
    let x = *f(match_player::STAMINA_BOOST) as f64 + *f(match_player::STAMINA_CEILING) as f64;
    *f(match_player::STAMINA_CEILING) = x as f32;
    if x > read_f64(rdata::F64_10000) {
        *f(match_player::STAMINA_CEILING) = 10000.0;
    }
}

/// { 0x70d430 } (ret 4, match_pl.cpp) with the calls that touch the game injected (commentary 0x6d6f70, deflected ball
/// `exe::cm3_match_engine_move_ball_to_cell`): the goalkeeper tries to save the shot of strength `forca`; returns 1 if not saved, 0 if saved.
///
/// Above 1000, or if random draw(player sheet +0x21 + +0xa5) is not below random draw(20), he does not save (0x1fe2)
/// and returns 1. Otherwise he saves and returns 0: with +0x106 above random draw(8) he parries (0x1fe3, +0x2b adds
/// random draw(2), the ball deflects 3 squares), otherwise he blocks (0x216f, +0x2b adds random draw(3), 1 square). The
/// ball stays in play (inside) with random draw(10), otherwise it may go out; the goalkeeper is the goal-line shooter
/// only if random draw(200) gives zero.
///
/// When blocking, he tires (+0x35 − 250) and, with random draw(30 × +0x5a of player sheet +0x69 + 20) zero, he loses
/// random draw(3) at +0x17 (`exe::match_player_adjust_morale`) and his performance is recomputed (`exe::match_player_calc_ratings`).
pub(crate) unsafe fn save_shot_injected(j: MatchPlayer, strength: i16, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) -> u32 {
    let m = j.engine();
    let dir = j.side();
    let narra = |c: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32| {
        c(0x6d6f70, m.commentator(), [code, m.addr() as u32, (j.commentary_id() as i8) as u8 as u32, dir as u8 as u32, u32::MAX]);
    };
    let sheet = j.player();
    let pega = strength <= 1000 && {
        let n = ftol_x87(sheet.consistency() as f64 + j.handling() as f64);
        random(n) < random(0x14)
    };
    if !pega {
        narra(call, event::GOALIE_CATCH_BALL);
        return 1;
    }
    let espalma = j.moment_decisions() as i32 > random(8);
    narra(call, if espalma { event::GOALKEEPER_PUNCH } else { event::GOALIE_SPILLS_BALL });
    let b2 = (j.addr() + match_player::BUSY) as *mut i8;
    *b2 = (*b2).wrapping_add(random(if espalma { 2 } else { 3 }) as i8);
    let (dentro, chutador) = if random(10) != 0 { (1u32, 0usize) } else { (0, if random(0xc8) != 0 { 0 } else { j.addr() }) };
    let spread = if espalma { 3 } else { 1 };
    call(FN_CM3_MATCH_ENGINE_MOVE_BALL_TO_CELL, m.addr(), [j.cell_x() as u8 as u32, j.cell_y() as u8 as u32, spread | (dir as u8 as u32) << 8, dentro, chutador as u32]);
    if espalma {
        return 0;
    }
    let w35 = (j.addr() + match_player::MATCH_RATING) as *mut u16;
    *w35 = (*w35).wrapping_add(0xff06);
    let v = j.staff().pressure() as i32;
    if random(v * 30 + 0x14) == 0 {
        let r = random(3) as i8;
        if exe::match_player_adjust_morale(j, r.wrapping_neg()) != 0 {
            exe::match_player_calc_ratings(j, 0);
        }
    }
    0
}

/// Match player `j` (the goalkeeper) tries to save a shot of strength `forca`: returns 1 if not saved, 0 if saved
/// (parried or pushed away, possibly losing condition or attributes); the deflected ball moves with tiredness flag 1.
/// Wrapper of `save_shot_injected` with the real outside calls.
pub(crate) unsafe extern "thiscall" fn save_shot(j: usize, strength: i16) -> u32 {
    save_shot_injected(MatchPlayer(j), strength, &mut |rotina, this, a| match rotina {
        0x6cd770 => {
            exe::cm3_match_engine_move_ball_to_cell(this, a[0] as i8, a[1] as i8, a[2] as u8 as i8, (a[2] >> 8) as u8 as i8, a[3] as u8, 1, a[4] as usize);
            0
        }
        _ => {
            add_match_event(this, [a[0], a[1], a[2], a[3], a[4], u32::MAX, 0]);
            0
        }
    })
}

/// The long ball (hoof, cross, long pass): `0x6fa490` (ret 8, `match_pl.cpp`) with the calls that touch the game
/// injected (`0x6fad40` executes, `0x6cd490` ball out, commentary `0x6d6f70`); the target is chosen by facing and area,
/// then the pass is executed, with offside and ball out.
///
/// The player's facing (`+0x19a`, degrees) marks the sides the ball goes to (f12, f13, f14, f15). Near the opponent's
/// goal (distance < c) and outside the centre, without `modo` 4: cross (0x5e) to row 0..1 or 10..11 and column 3..5. In
/// his own half: mode 4 = 0x5c (mark ± random draw(2) and 1 towards the facing side), otherwise 0x5d (± random draw(4)
/// and 2); in the opponent's half: mode 4 = 0x5b (± random draw(2) and 2), otherwise 0x3e (ball in play, `+0x8ea9` =
/// −1) or 9 (± random draw(5) and 4/3). Outside mode 4, the row drops back 2 towards his own side when it does not go
/// there.
///
/// Without `refinar` (`+0x10b` or random draw(3)) and far from his own goal, the target goes halfway between the wing
/// (column 1 or 7, by facing) and the area (the nearer row up to 5, or 3 in mode 4). Executes (`0x6fad40`, type,
/// target); offside as in `0x6fa250`; ball off the grid without `+0x8eb2`: `0x6cd490`.
pub(crate) unsafe fn long_ball_injected(j: MatchPlayer, mode: i8, refinar: u8, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let m = || j.engine();
    let s = |n: i32| random(n) as i8;
    let dir = j.side();
    let ang = j.facing();
    // the sides where the ball goes, by the player’s direction
    let (mut f12, mut f13, mut f14, mut f15) = (false, false, false, false);
    if !(0x32..=0x136).contains(&ang) {
        if dir == 1 {
            if ang <= 0x136 {
                f13 = true;
            } else {
                f12 = true;
            }
        } else {
            f14 = true;
        }
    }
    if ang > 0x28 && ang < 0x8c {
        f13 = true;
    }
    if ang > 0x82 && ang < 0xe6 {
        if dir == 0 {
            if ang > 0xb4 {
                f12 = true;
            } else {
                f13 = true;
            }
        } else {
            f15 = true;
        }
    }
    if !f12 && ang > 0xdc && ang < 0x140 {
        f12 = true;
    }
    let d = if dir == 0 {
        let lin = (j.cell_y() as i32 - 11).abs() as i8 as isize;
        let col = (j.cell_x() as i32 - 4).abs() as i8 as isize;
        read_f32((0xa15e44 + 4 * (lin * 9 + col)) as usize)
    } else {
        exe::match_player_distance_to_cell(j, 4, 0)
    };
    let (bx, by) = (|| m().ball_x(), || m().ball_y());
    let kind: u32;
    let (mut tx, mut ty): (i8, i8);
    // the column and the row according to the sides: (roll offset, step)
    let mira = |base: i8, for_minus: bool, for_more: bool, n: i32, step_towards: i8, n_middle: i32| -> i8 {
        if for_minus {
            base.wrapping_sub(s(n)).wrapping_sub(step_towards)
        } else if for_more {
            s(n).wrapping_add(base).wrapping_add(step_towards)
        } else {
            let r = s(n_middle);
            base.wrapping_sub(r).wrapping_add(s(n_middle))
        }
    };
    let x = j.cell_x();
    // fcomp + test ah,1: near the goal when the distance is smaller (NaN counts as smaller)
    let refina;
    if !(d as f64 >= read_f64(rdata::F64_5)) && !(2..=6).contains(&x) && mode != 4 {
        kind = 0x5e;
        ty = if dir == 0 { 11i8.wrapping_sub(s(2)) } else { s(2) };
        tx = s(3).wrapping_add(3);
        refina = mode != -1;
    } else {
        let y = j.cell_y();
        // dir 1 attacks toward row 0: y >= 6 is its half (and likewise with dir 0 and y < 6)
        let field_own = (dir == 1 && y >= 6) || (dir == 0 && y < 6);
        if !field_own {
            // from the middle forward
            if mode == 4 {
                kind = 0x5c;
                ty = mira(by(), f15, f14, 2, 1, 2);
                tx = mira(bx(), f12, f13, 2, 1, 2);
                refina = true;
            } else {
                kind = 0x5d;
                ty = mira(by(), f15, f14, 4, 2, 3);
                tx = mira(bx(), f12, f13, 4, 2, 3);
                if dir == 0 {
                    if !f14 {
                        ty = ty.wrapping_add(2);
                    }
                } else if !f15 {
                    ty = ty.wrapping_sub(2);
                }
                refina = mode != -1;
            }
        } else if mode == 4 {
            kind = 0x5b;
            ty = mira(by(), f15, f14, 2, 2, 2);
            tx = mira(bx(), f12, f13, 2, 2, 2);
            refina = true;
        } else {
            kind = if m().ball_height() != -1 { 9 } else { 0x3e };
            ty = mira(by(), f15, f14, 5, 4, 3);
            tx = mira(bx(), f12, f13, 5, 3, 3);
            if dir == 0 {
                if !f14 {
                    ty = ty.wrapping_add(2);
                }
            } else if !f15 {
                ty = ty.wrapping_sub(2);
            }
            refina = mode != -1;
        }
    }
    if refina {
        let y = j.cell_y();
        let follows = refinar != 0 || ((((j.addr() + match_player::MOMENT_VISION) as *mut i8).read() != 0 || s(3) != 0) && !(dir == 0 && y < 2) && !(dir == 1 && y > 9));
        if follows {
            let ponta: i8 = if f12 {
                1
            } else if !f13 && s(2) != 0 {
                1
            } else {
                7
            };
            let mut row: i8;
            if dir == 0 {
                row = 10;
                loop {
                    let e = row as i32 - y as i32;
                    if e > 5 || (mode == 4 && e > 3) {
                        row -= 1;
                    } else {
                        break;
                    }
                }
            } else {
                row = 1;
                loop {
                    let e = y as i32 - row as i32;
                    if e > 5 || (mode == 4 && e > 3) {
                        row += 1;
                    } else {
                        break;
                    }
                }
            }
            tx = ((ponta as i32 + tx as i32) / 2) as i8;
            ty = ((row as i32 + ty as i32) / 2) as i8;
        }
    }
    j.set_busy((j.busy()).wrapping_add(1));
    // (x, y, type, column and row of the target): the receiver is zero
    let r = call(FN_MATCH_PLAYER_PASS, j.addr(), [x as u8 as u32, j.cell_y() as u8 as u32, kind, tx as u8 as u32, ty as u8 as u32]);
    if r as u8 == 0 {
        return;
    }
    if kind as u16 != 0x36 {
        let q = MatchPlayer(exe::cm3_match_engine_referee_check_offside(m(), dir, j.cell_y(), ty, 0));
        if !q.is_null() {
            let lin = if q.side() == 0 { q.cell_y() as i32 - 11 } else { q.cell_y() as i32 };
            let col = (q.cell_x() as i32 - 4).abs() as i8 as isize;
            let lin = lin.abs() as i8 as isize;
            let d = read_f32((0xa15e44 + 4 * (lin * 9 + col)) as usize) as f64;
            if random(ftol_x87(d * d + d * d)) != 0 {
                let mm = m();
                call(FN_MATCH_EVENTS_ADD_EVENT, mm.commentator(), [event::RESTART_OFFSIDE, mm.addr() as u32, (q.commentary_id() as i8) as u8 as u32, dir as u8 as u32, u32::MAX]);
                let count = (m().addr() as isize + (engine::OFFSIDES as isize) + 54 * dir as isize) as *mut u8;
                *count = (*count).wrapping_add(1);
                q.set_offsides((((q.offsides() as i8)).wrapping_add(1)) as u8);
                j.set_passes((((j.passes() as i8)).wrapping_sub(1)) as u8);
                m().set_ball_x(q.cell_x());
                m().set_ball_y(q.cell_y());
                m().set_restart_type(7);
                m().set_possession_side((dir == 0) as i8);
                write_usize(m().addr() + engine::BALL_HOLDER, 0);
                return;
            }
            exe::cm3_match_engine_set_pending_foul(m(), 0xffff, q.addr() as u32, 0, 0, 8, q.cell_x() as u8, q.cell_y() as u8, 0xff, 0xff);
        }
    }
    let mm = m();
    if mm.restart_type() != 0 {
        return;
    }
    if !(0..9).contains(&mm.ball_x()) || !(0..12).contains(&mm.ball_y()) {
        call(FN_CM3_MATCH_ENGINE_BALL_OUT_OF_PLAY, mm.addr(), [j.side() as u8 as u32, 0, 0, 0, 0]);
    }
}

/// Match player `j` plays a long ball or cross depending on `modo` and his position, aiming at a target cell (refined
/// unless `refinar`), executes the pass and checks offside and ball out of play. Wrapper of `long_ball_injected` with
/// the real outside calls.
pub(crate) unsafe extern "thiscall" fn long_ball(j: usize, mode: i8, refinar: u8) {
    long_ball_injected(MatchPlayer(j), mode, refinar, &mut |rotina, this, a| match rotina {
        0x6fad40 => {
            let f: unsafe extern "thiscall" fn(usize, i8, i8, u32, *mut u8, usize, u32, u32) -> u8 = core::mem::transmute(FN_MATCH_PLAYER_PASS);
            let mut out = 1u8;
            let r = f(this, a[0] as i8, a[1] as i8, a[2], &mut out, 0, a[3], a[4]);
            r as u32 | ((out as u32) << 8)
        }
        0x6cd490 => {
            let f: unsafe extern "thiscall" fn(usize, u8) -> u8 = core::mem::transmute(FN_CM3_MATCH_ENGINE_BALL_OUT_OF_PLAY);
            f(this, a[0] as u8) as u32
        }
        _ => {
            add_match_event(this, [a[0], a[1], a[2], a[3], a[4], u32::MAX, 0]);
            0
        }
    })
}

/// `0x6fa250` (ret 0x14, match_pl.cpp) with the calls that change the game injected (`chamar(rotina, this,
/// argumentos)`; `execute_pass` returns the answer in the low byte and the output it writes into argument 3 in the next
/// byte): the player's pass (+0x2b goes up), with offside check and commentary, possession and the receiver's immediate
/// decision.
///
/// It executes (`execute_pass` with his square, `tipo`, the receiver and arguments 4 and 5); without success, nothing.
///
/// Outside type 0x36, it looks for the offside player (`exe::cm3_match_engine_referee_check_offside` on the line of the 5th argument): random(2 × d1 × d2,
/// his distance to the opposing goal) zero and offside: comments (0x1f78), counts (`engine::OFFSIDES` + 54 × side), the offside
/// player marks +0x13, the passer loses 1 at +1, the ball goes to his square for the other side (`engine::RESTART_TYPE` = 7) and
/// nobody has it. Otherwise it records the incident (`exe::cm3_match_engine_set_pending_foul`, 8).
///
/// Without `engine::RESTART_TYPE` and with the pass's output: the receiver and the striker (`engine::SET_PIECE_TAKER`), the side counts possession
/// (`engine::POSSESSION_COUNTER`: his goes up, the other's drops by 10) and the receiver decides immediately (`decide_player`) if random(80) does
/// not exceed +0x105 × +0x107.
pub(crate) unsafe fn pass_ball_injected(j: MatchPlayer, kind: u8, receiver: MatchPlayer, a4: u32, a5: u32, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let m = || j.engine();
    j.set_busy((j.busy()).wrapping_add(1));
    let dir = j.side();
    let r = call(FN_MATCH_PLAYER_PASS, j.addr(), [j.cell_x() as u8 as u32, j.cell_y() as u8 as u32, kind as u32, receiver.addr() as u32, a4]);
    if r as u8 == 0 {
        return;
    }
    let full = (r >> 8) as u8;
    if kind != 0x36 {
        let q = MatchPlayer(exe::cm3_match_engine_referee_check_offside(m(), dir, j.cell_y(), a5 as i8, 0));
        if !q.is_null() {
            let goal = if q.side() == 0 { 11 } else { 0 };
            let d1 = exe::match_player_distance_to_cell(q, 4, goal);
            let d2 = exe::match_player_distance_to_cell(q, 4, goal);
            let n = ftol_x87(d2 as f64 * d1 as f64 + d2 as f64 * d1 as f64);
            if random(n) != 0 {
                let mm = m();
                call(FN_MATCH_EVENTS_ADD_EVENT, mm.commentator(), [event::RESTART_OFFSIDE, mm.addr() as u32, (q.commentary_id() as i8) as u8 as u32, dir as u8 as u32, u32::MAX]);
                let count = (m().addr() as isize + (engine::OFFSIDES as isize) + 54 * dir as isize) as *mut u8;
                *count = (*count).wrapping_add(1);
                q.set_offsides((((q.offsides() as i8)).wrapping_add(1)) as u8);
                j.set_passes((((j.passes() as i8)).wrapping_sub(1)) as u8);
                m().set_ball_x(q.cell_x());
                m().set_ball_y(q.cell_y());
                m().set_restart_type(7);
                m().set_possession_side((dir == 0) as i8);
                write_usize(m().addr() + engine::BALL_HOLDER, 0);
                return;
            }
            exe::cm3_match_engine_set_pending_foul(m(), 0xffff, q.addr() as u32, 0, 0, 8, q.cell_x() as u8, q.cell_y() as u8, 0xff, 0xff);
        }
    }
    let mm = m();
    if mm.restart_type() != 0 || full == 0 {
        return;
    }
    mm.set_set_piece_taker(receiver.addr());
    let dir = j.side();
    mm.set_last_possession_side(dir);
    if dir != -1 {
        let my = (mm.addr() as isize + (engine::POSSESSION_COUNTER as isize) + dir as isize) as *mut i8;
        *my = (*my).wrapping_add(1);
        let other = (mm.addr() as isize + (engine::POSSESSION_COUNTER as isize) + (dir == 0) as isize) as *mut i8;
        if *other > 0 {
            *other = (*other).wrapping_sub(10);
        }
    }
    if !receiver.is_null() && receiver.busy() == 0 {
        let r = random(0x50);
        if receiver.moment_anticipation() as i32 * receiver.moment_movement() as i32 > r {
            call(FN_MATCH_PLAYER_TAKE_TURN, receiver.addr(), [0; 5]);
        }
    }
}

/// Hook entry for 0x6fa250 (pass_ball_injected): player `j` passes to `receptor` (`execute_pass`), with the offside check and
/// commentary, possession count and the receiver's immediate decision (`decide_player`); `a3` is the in/out argument of
/// `execute_pass`.
pub(crate) unsafe extern "thiscall" fn pass_ball(j: usize, kind: u8, receiver: usize, mut a3: u32, a4: u32, a5: u32) {
    pass_ball_injected(MatchPlayer(j), kind, MatchPlayer(receiver), a4, a5, &mut |rotina, this, a| match rotina {
        0x6fad40 => {
            let f: unsafe extern "thiscall" fn(usize, i8, i8, u32, *mut u32, usize, u32, u32) -> u8 = core::mem::transmute(FN_MATCH_PLAYER_PASS);
            let r = f(this, a[0] as i8, a[1] as i8, a[2], &mut a3, a[3] as usize, a[4], a5);
            r as u32 | ((a3 as u8 as u32) << 8)
        }
        0x7103e0 => {
            let f: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_MATCH_PLAYER_TAKE_TURN);
            f(this);
            0
        }
        _ => {
            add_match_event(this, [a[0], a[1], a[2], a[3], a[4], u32::MAX, 0]);
            0
        }
    })
}

/// { `decide_player` } (match_pl.cpp) with the calls that touch the game injected (`chamar(rotina, this, argumentos)`:
/// `dribble` dribble, `exe::match_player_choose_attacking_off_ball_move` and `move_off_ball` the off-ball decisions): the player's decision.
///
/// Without the ball and without mark 1 of `table_a`: he "switches off" (0x67) if random draw(10) + +0x4d × c does not
/// exceed random draw(65). With the ball on the other side (`engine::POSSESSION_SIDE` = opposite side), or on his side but outside the
/// band or with the ball out of play, or on the other side with no taker on his side: random draw(20) zero and without
/// +0x10d he also switches off, tiring (+0x35 − 15, +0x2b = 1, +0x4d + 5..9). With the side in situation 5 (+0x1ab),
/// far from goal according to the table (or `exe::match_player_distance_to_cell` on side 1), random draw(12) and +0x10d against random draw(10)
/// switch him off (without the −15). With +0x2b, only the marked players.
///
/// Before each outcome, the players marked by him (+0x1ae, +0x101) that can be chosen (`can_choose`) move (`move_off_ball`) if
/// +0x107 × +0x104 does not exceed random draw(900) + 50. The ball holder dribbles (`dribble`) and may decide again
/// (random draw(+0x7d) against random draw(5)); the others go to `exe::match_player_choose_attacking_off_ball_move` (ball with his side, within the band, in
/// play) or to `move_off_ball`.
pub(crate) unsafe fn player_decide_injected(j: MatchPlayer, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let w = |o: usize| (j.addr() + o) as *mut u16;
    let b = |o: usize| read_i8(j.addr() + o);
    let u = |a: usize| read_usize(a);
    // the players marked by him move (0x714d40) when the random roll allows
    let marked = |c: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32| {
        let mut k = 0i8;
        while k < b(match_player::MARKER_COUNT) {
            let p = u(j.addr() + match_player::MARKERS + 4 * k as usize);
            if (exe::cm3_match_engine_can_marker_challenge(j.engine(), p, b(match_player::CELL_X), b(match_player::CELL_Y)) as u32) as u8 != 0 {
                let prod = b(match_player::MOMENT_MOVEMENT) as i32 * b(match_player::MOMENT_PACE) as i32;
                if prod <= random(0x384) + 0x32 {
                    c(0x714d40, p, [0; 5]);
                }
            }
            k += 1;
        }
    };
    let desliga = |c: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, cansa_35: bool| {
        marked(c);
        if cansa_35 {
            *w(match_player::MATCH_RATING) = (*w(match_player::MATCH_RATING)).wrapping_add(0xfff1);
        }
        *w(match_player::ACTION) = 0x67;
        if b(match_player::BUSY) == 0 {
            j.set_busy((1) as i8);
        }
        let r = random(5) + 5;
        let f = (j.addr() + match_player::STAMINA) as *mut f32;
        *f = (r as f64 + *f as f64) as f32;
    };
    loop {
        let m = j.engine();
        let ta = || if m.is_null() { 0 } else { table_a(m.addr(), j.addr()) };
        let dir = b(match_player::SIDE);
        let and_owner = j == m.ball_holder();
        if !and_owner && ta() & 1 == 0 {
            let v4d = j.stamina();
            let r1 = random(0x41);
            let r2 = random(10);
            // fcomp + test ah,0x41: continues only if above the random roll (NaN switches it off)
            if !(r2 as f64 + v4d as f64 * read_f64(rdata::F64_0_0078125) > r1 as f64) {
                marked(call);
                *w(match_player::ACTION) = 0x67;
                return;
            }
        }
        if !and_owner && ta() & 1 == 0 {
            let ae = m.possession_side();
            let pressa = if ae as i32 == (dir == 0) as i32 {
                true
            } else if dir == ae {
                false
            } else {
                let bat = m.set_piece_taker();
                !(bat != 0 && read_i8(bat + match_player::SIDE) == dir) && (exe::is_in_own_penalty_area((dir == 0) as u8, m.ball_x(), m.ball_y()) == 0 || m.ball_height() == -1)
            };
            if pressa && random(0x14) == 0 && b(match_player::MOMENT_WORK_RATE) == 0 {
                desliga(call, true);
                return;
            }
        }
        if !and_owner && *((m.addr() as isize + (engine::SIDE_STANCE as isize) + dir as isize) as *const i8) == 5 && ta() & 1 == 0 {
            let d = if dir == 0 {
                let row = (b(match_player::CELL_Y) as i32 - 11).abs() as i8 as isize;
                let col = (b(match_player::CELL_X) as i32 - 4).abs() as i8 as isize;
                read_f32((0xa15e44 + 4 * (row * 9 + col)) as usize)
            } else {
                exe::match_player_distance_to_cell(j, 4, 0)
            };
            let r = random(0xc);
            // fcomp + test ah,0x41: only far (draw greater than the distance, NaN not)
            if r as f64 > d as f64 && (b(match_player::MOMENT_WORK_RATE) as i32) < random(10) {
                desliga(call, false);
                return;
            }
        }
        if b(match_player::BUSY) != 0 && !and_owner {
            marked(call);
            *w(match_player::ACTION) = 0x67;
            return;
        }
        if !and_owner {
            let ae = m.possession_side();
            let with_ball = if ae as i32 == (dir == 0) as i32 {
                false
            } else if dir == ae {
                true
            } else {
                let bat = m.set_piece_taker();
                (bat != 0 && read_i8(bat + match_player::SIDE) == dir) || (exe::is_in_own_penalty_area((dir == 0) as u8, m.ball_x(), m.ball_y()) != 0 && m.ball_height() != -1)
            };
            if with_ball {
                call(FN_MATCH_PLAYER_CHOOSE_ATTACKING_OFF_BALL_MOVE, j.addr(), [1, 0, 0, 0, 0]);
            } else {
                call(FN_MATCH_PLAYER_CHOOSE_DEFENSIVE_OFF_BALL_MOVE, j.addr(), [0; 5]);
            }
            return;
        }
        marked(call);
        call(FN_MATCH_PLAYER_DECIDE_BALL_ACTION, j.addr(), [0; 5]);
        write_u8(j.engine().addr() + engine::SHOT_PENDING, 0);
        let m = j.engine();
        if j == m.ball_holder() || *w(match_player::ACTION) == 0x6d || b(match_player::BUSY) != 0 || m.restart_type() != 0 || b(match_player::MOMENT_MOVEMENT) == 0 {
            return;
        }
        let r = random(ftol_x87(j.anticipation() as f64));
        if r <= random(5) {
            return;
        }
    }
}

/// off the ball, "switches off" (0x67) when draw(10) + `match_player::STAMINA`·c does not beat draw(65); with the ball
/// out of the side's reach, draw(20) zero and no `match_player::MOMENT_WORK_RATE` switches off tiring
/// (`match_player::MATCH_RATING` − 15, `match_player::BUSY` = 1, `match_player::STAMINA` + 5..9); with the side in
/// situation 5 (`engine::SIDE_STANCE`) and far from goal, switches off without the −15; with `match_player::BUSY`,
/// idle. Before each outcome the marked players (`match_player::MARKERS`) move (`move_off_ball`) by draw(900) against
/// `match_player::MOMENT_MOVEMENT`·`match_player::MOMENT_PACE`. The ball holder dribbles (`dribble`, new tape port) and
/// may decide again (draw(`.anticipation()`) against draw(5)); the others go to
/// `FN_MATCH_PLAYER_CHOOSE_ATTACKING_OFF_BALL_MOVE` (ball with the side, in the band, in play) or `move_off_ball`
/// Original: `decide_player` (0x7103e0, match_pl.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn decide_player(j: usize) {
    player_decide_injected(MatchPlayer(j), &mut |rotina, this, _a| match rotina {
        0x713fc0 => {
            let f: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(FN_MATCH_PLAYER_CHOOSE_ATTACKING_OFF_BALL_MOVE);
            f(this, 1);
            0
        }
        0x714d40 => {
            let f: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_MATCH_PLAYER_CHOOSE_DEFENSIVE_OFF_BALL_MOVE);
            f(this);
            0
        }
        _ => {
            exe::match_player_decide_ball_action(this, 0) as u32 
        }
    })
}

/// Port of `move_off_ball` (match_pl.cpp, ~4.7 KB) with the calls that touch the game injected (`chamar(rotina, this,
/// argumentos)`: `player_move`, 0x6f46b0, `exe::match_player_drop_back_one_row`, `take_ball` and the commentary 0x6d6f70): the movement of a player without
/// the ball outside the attacking band (0x7109df; in the band, with the ball in play, it is `exe::match_player_choose_attacking_off_ball_move`). Action in
/// +0x198.
///
/// Set piece: the taker (`engine::SET_PIECE_TAKER`) or whoever the side designates (`side_byte`, without `engine::BALL_TRANSIT_TICKS`) goes to the spot (0x100).
/// Ball out of play: formation (`exe::cm3_match_engine_get_reference_tactic_cell`, 0x68).
///
/// Run in behind (0x7a): whoever has a good player sheet (+0x105 x +0x106 x +0x10a against random(25)), with someone on
/// the ball and behind the ball, runs beyond the line (`engine::OFFSIDE_LINE_SIDE1` + 2 or `engine::OFFSIDE_LINE` - 2) if the stored goalkeeper
/// (`engine::FURTHEST_FORWARD_SIDE1`/`engine::FURTHEST_FORWARD`) is not ahead: right on the line (mark 0x400 of the block) or one line short of it by random(100)
/// against +0x106 x +0x10b.
///
/// Without `table_a` = 1: support for the ball owner on the other side (`side_difference`) and set piece; pressing roles (0x700
/// with 0x38) run to the ball by random draw (+0xdd and distance). Marking someone (+0x1aa, 0x105): follows his cell
/// (like `exe::match_player_choose_attacking_off_ball_move`) or lets go (position -5, -3..-1). Otherwise the pressing: threshold 1.5 (or ~2 by +0x10d) reduced
/// without +0x106/+0x10a and by the random draw against +0x1a2; near the ball it presses (target = ball) by marks
/// 0x8000/0x2000/0x4000 or a random draw on the other side's possession, otherwise the cell from `exe::cm3_match_engine_get_player_target_cell`.
///
/// Goalkeeper (`table_a` = 1): on the ball he catches it and it is commentated (0x1f46, 0x103), near it he comes out to
/// the ball (0x103), otherwise his cell (0x71).
///
/// The others: deep with the ball and the opposing goalkeeper out (0x78), move up a line (`exe::match_player_drop_back_one_row`, 0x6b), under the
/// ball's side go to it (0x100; on it, take it and commentate 0x1f46 or 0x2113, or 0x104), in the opposing area with a
/// lone marker they stay (0x104); otherwise their cell (0x68, or 0x100 when pressing; already in it 0x76).
pub(crate) unsafe fn off_ball_move_injected(j: MatchPlayer, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let m = j.engine();
    let dir = j.side();
    let block = (m.addr() as isize + (engine::TACTICS as isize) + (formation_fields::SIZE as isize) * dir as isize) as usize;
    let w = |o: usize| (j.addr() + o) as *mut u16;
    let _u = |a: usize| *(a as *const usize);
    let b = |o: usize| read_i8(j.addr() + o);
    let ta = || if m.is_null() { 0 } else { table_a(m.addr(), j.addr()) };
    let rep = |c: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, x: i8, y: i8, a: i32| {
        c(0x6f09f0, j.addr(), [x as u8 as u32, y as u8 as u32, a as u32, 0, 0]);
    };
    // table distance between the player and (x, y)
    let dist_table = |x: i8, y: i8| {
        let lin = (j.cell_y() as i32 - y as i32).abs() as i8 as isize;
        let col = (j.cell_x() as i32 - x as i32).abs() as i8 as isize;
        read_f32((0xa15e44 + 4 * (lin * 9 + col)) as usize)
    };
    // picks up the dead ball on its square: points, narrates and picks up (0x6f0630)
    let pegar_e_narrar = |c: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, code: u32| {
        c(0x6d6f70, m.commentator(), [code, m.addr() as u32, b(match_player::COMMENTARY_ID) as u8 as u32, dir as u8 as u32, u32::MAX]);
        c(0x6f0630, j.addr(), [0; 5]);
    };
    let (ae, a9) = (m.possession_side(), m.ball_height());
    let mark = |c: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32| {
        rep(c, m.ball_x(), m.ball_y(), 0x100);
        *w(match_player::ACTION) = 0x100;
    };
    if ae == -1 {
        let batedor = m.set_piece_taker();
        let vai = if batedor == j.addr() { random(0x14).wrapping_add(b(match_player::MOMENT_MOVEMENT) as i32) != 0 } else { batedor == 0 && exe::cm3_match_engine_is_player_nearest_to_ball(m, j) != 0 && m.ball_transit_ticks() == 0 };
        if vai {
            mark(call);
            return;
        }
    }
    let bold = exe::formation_get_marking_type(block, b(match_player::POSITION)) & 4 != 0;
    *w(match_player::ACTION) = 0xffff;
    let (bx, by) = (m.ball_x(), m.ball_y());
    let t = ta();
    if a9 == -1 && ae != -1 {
        let (mut x, mut y) = (0u8, 0u8);
        exe::cm3_match_engine_get_reference_tactic_cell(m, j, &mut x, &mut y);
        *w(match_player::ACTION) = 0x68;
        call(FN_MATCH_PLAYER_MOVE_TO_GRID_CELL, j.addr(), [x as u32, y as u32, 0, 0, 0]);
        return;
    }
    // run beyond the offside line (0x7a)
    {
        let (x, y) = (b(match_player::CELL_X), b(match_player::CELL_Y));
        let r = random(0x19);
        let sheet = b(match_player::MOMENT_ANTICIPATION) as i32 * b(match_player::MOMENT_DECISIONS) as i32 * b(match_player::MOMENT_POSITIONING) as i32;
        let base = sheet > r && !m.ball_holder().is_null() && t != 1;
        let corre = |c: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, row: i8, alem: i8| {
            *w(match_player::ACTION) = 0x7a;
            rep(c, x, row.wrapping_add(alem), -1);
        };
        if dir == 0 {
            if base && by > y && y < 6 {
                let gk = m.furthest_forward_side1();
                let gy = |gk: MatchPlayer| if !gk.is_null() { gk.cell_y() } else { 9 };
                let l = m.offside_line_side1();
                if gy(MatchPlayer(gk)) <= l {
                    let d = y as i32 - l as i32;
                    if *((block + tactics_fields::FLAGS) as *const u32) & 0x400 != 0 && d < 2 && d > -2 {
                        corre(call, l, 2);
                        return;
                    }
                    let r2 = random(100);
                    if b(match_player::MOMENT_DECISIONS) as i32 * b(match_player::MOMENT_VISION) as i32 > r2 && y as i32 - m.offside_line_side1() as i32 == 1 && gy(MatchPlayer(m.furthest_forward_side1())) as i32 + 1 <= m.offside_line_side1() as i32 {
                        corre(call, m.offside_line_side1(), 2);
                        return;
                    }
                }
            }
        } else if base && by < y && y > 5 {
            let gk = m.furthest_forward();
            let gy = |gk: MatchPlayer| if !gk.is_null() { gk.cell_y() } else { -1 };
            let l = m.offside_line() as i8;
            if gy(MatchPlayer(gk)) >= l {
                let d = l as i32 - y as i32;
                if *((block + tactics_fields::FLAGS) as *const u32) & 0x400 != 0 && d < 2 && d > -2 {
                    corre(call, l, -2);
                    return;
                }
                let r2 = random(100);
                if b(match_player::MOMENT_DECISIONS) as i32 * b(match_player::MOMENT_VISION) as i32 > r2 && (m.offside_line() as i8) as i32 - y as i32 == 1 && gy(MatchPlayer(m.furthest_forward())) as i32 - 1 >= (m.offside_line() as i8) as i32 {
                    corre(call, m.offside_line() as i8 , -2);
                    return;
                }
            }
        }
    }
    let (x, y) = (b(match_player::CELL_X), b(match_player::CELL_Y));
    if t != 1 {
        let owner = m.ball_holder();
        let apoio = ae == -1 || (!owner.is_null() && owner.side() != dir && exe::cm3_match_engine_get_offside_margin_for_row(m, (dir == 0) as u8, owner.cell_y() as u8) as i8 >= 0);
        let batedor = m.set_piece_taker();
        if apoio && !(batedor != 0 && read_i8(batedor + match_player::SIDE) == dir) {
            if exe::cm3_match_engine_is_player_nearest_to_ball(m, j) != 0 {
                mark(call);
                return;
            }
            if ta() & 0x700 != 0 && ta() & 0x38 != 0 {
                let d = dist_table(bx, by);
                let r1 = random(ftol_x87(j.tackling() as f64));
                let v = r1 + b(match_player::MOMENT_WORK_RATE) as i32;
                if v > random(ftol_x87(d as f64 * read_f32(rdata::F32_8) as f64)) {
                    rep(call, bx, by, 0x100);
                    *w(match_player::ACTION) = 0x100;
                    return;
                }
            }
        }
    }
    // marcacao individual (+0x1aa)
    let marked = j.marking_target();
    if !marked.is_null() {
        let larga_a_vez = *((block + formation_fields::FLAGS + 1) as *const u8) & 4 != 0 && !m.ball_holder().is_null() && {
            if dir == 0 && y < 6 {
                !((by as i32 - 1) < y as i32 || (m.offside_line() as i8) <= marked.cell_y())
            } else if dir == 1 {
                y <= 5 || (by as i32 + 1 <= y as i32 && m.offside_line_side1() < marked.cell_y())
            } else {
                true
            }
        };
        if !larga_a_vez {
            let pm = marked.position();
            if pm == -5 || (pm > -4 && pm < 0) {
                j.set_marking_target(MatchPlayer(0));
            } else {
                *w(match_player::ACTION) = 0x105;
                if b(match_player::MOMENT_ANTICIPATION) != 0 && m.set_piece_taker() == marked.addr() {
                    rep(call, bx, by, -1);
                    return;
                }
                let (mut tx, mut ty) = (marked.cell_x(), marked.cell_y());
                if exe::is_in_attacking_third((dir == 0) as u8, ty) == 0 && !bold {
                    let r = random(0x15);
                    // fcomp + test ah,0x41: only steps forward if the roll is greater (not NaN)
                    if r as f64 > marked.jumping() as f64 {
                        if dir == 0 && ty > 0 {
                            ty -= 1;
                        } else if dir == 1 && ty < 11 {
                            ty += 1;
                        }
                        if tx <= 2 {
                            tx += 1;
                        } else if tx >= 6 {
                            tx -= 1;
                        }
                    }
                }
                rep(call, tx, ty, -1);
                return;
            }
        }
    }
    // pressure: target on the ball, or the square from 0x6c2be0
    let (mut px, mut py) = (0i8, 0i8);
    let mut pressiona = false;
    if ae != -1 && t & 1 == 0 {
        let threshold: f64 = if random(ftol_x87(j.teamwork() as f64 + read_f64(rdata::F64_0_5))) == 0 {
            read_f64(rdata::F64_0)
        } else {
            let mut f = f64::from_bits(0x3ff8_0000_0000_0000);
            if b(match_player::MOMENT_WORK_RATE) as i32 > random(10) {
                f = f64::from_bits(0x3fff_eb85_1eb8_51ec);
            }
            if b(match_player::MOMENT_DECISIONS) == 0 {
                f *= read_f64(rdata::F64_1_33);
            }
            if b(match_player::MOMENT_POSITIONING) == 0 {
                f *= read_f64(rdata::F64_1_33);
            }
            let a2 = j.confidence();
            let r3 = random(0x96) + 0x1e;
            if !(r3 as f64 >= a2 as f64) {
                f * read_f64(rdata::F64_1_33)
            } else {
                f
            }
        };
        // fcomp st(1) + test ah,1: close when the distance is smaller (NaN counts as smaller)
        if !(dist_table(bx, by) as f64 >= threshold) {
            let mk = exe::formation_get_player_instructions(block, b(match_player::POSITION));
            let est = *((block + tactics_fields::FLAGS) as *const u32);
            pressiona = mk & 0x8000 != 0
                || (exe::formation_get_player_instructions(block, b(match_player::POSITION)) & 0x2000 != 0 && est & 0x100 != 0)
                || est & tactics_fields_flags::PRESSING != 0
                || (ta() & 2 == 0 && ta() & 4 == 0 && {
                    let r4 = random(*((m.addr() as isize + (engine::POSSESSION_COUNTER as isize) + (dir == 0) as isize) as *const i8) as i32);
                    r4 > random(25) && exe::cm3_match_engine_is_behind_own_back_line(m, j) == 0
                });
        }
    }
    if pressiona {
        (px, py) = (bx, by);
    } else {
        exe::cm3_match_engine_get_player_target_cell(m, j, &mut px, &mut py, 1);
        px = (exe::match_player_bias_target_column(j, px) as i32) as i8;
    }
    let v_goalkeeper = if dir != 0 { 0 } else { 11 };
    if t == 1 {
        if bx == x && by == y {
            if ae == -1 && a9 < 5 && m.ball_transit_ticks() == 0 {
                exe::match_player_set_facing_direction(j, x, y, 4, v_goalkeeper);
                pegar_e_narrar(call, event::PICK_UP_FREE_BALL);
                *w(match_player::MATCH_RATING) = (*w(match_player::MATCH_RATING)).wrapping_add(4);
                *w(match_player::ACTION) = 0x103;
            }
            return;
        }
        // test ah,0x41 / je: continues when the distance does not exceed the limit (NaN also continues)
        if exe::cm3_match_engine_is_player_nearest_to_ball(m, j) != 0 && !(dist_table(bx, by) as f64 > read_f64(rdata::F64_1_5)) {
            if exe::is_in_own_penalty_area(dir as u8, bx, by) != 0 && !(ae != -1 && (b(match_player::MOMENT_DECISIONS) != 0 || b(match_player::MOMENT_POSITIONING) != 0)) {
                *w(match_player::ACTION) = 0x103;
                rep(call, bx, by, 0x100);
                return;
            }
            if ae == -1 && (exe::cm3_match_engine_min_outfield_distance_to_cell(m, (dir == 0) as i8, bx, by, 1) as f64 > read_f64(rdata::F64_2_5) || (b(match_player::MOMENT_DECISIONS) == 0 && b(match_player::MOMENT_POSITIONING) == 0)) {
                if (0..=8).contains(&bx) && (0..=11).contains(&by) {
                    *w(match_player::ACTION) = 0x103;
                    rep(call, bx, by, 0x100);
                }
                return;
            }
        }
        *w(match_player::ACTION) = 0x71;
        rep(call, px, py, -1);
        return;
    }
    let in_bottom = (2..=6).contains(&x) && if dir == 1 { (10..=11).contains(&y) } else { (0..=1).contains(&y) };
    if ae != -1 && in_bottom && exe::is_in_own_penalty_area(dir as u8, bx, by) != 0 {
        let q = MatchPlayer(exe::cm3_match_engine_get_goalkeeper(m, dir));
        if q.is_null() {
            // the original shows the error box and quits the game (0x5cc7d0, 0x5a8f60, exit(-1))
            exe::game_fatal_cleanup();
            exe::shared_noop_ret0_5a8f60();
            exe::crt_exit(-1);
        }
        if q.busy() > 1 {
            rep(call, 4, if dir != 0 { 11 } else { 0 }, -1);
            *w(match_player::ACTION) = 0x78;
            return;
        }
    }
    if exe::cm3_match_engine_get_offside_margin(m, j) as i8 >= 0 && b(match_player::MOMENT_MOVEMENT) != 0 {
        call(FN_MATCH_PLAYER_DROP_BACK_ONE_ROW, j.addr(), [0, 0, 0, 0, 0]);
        *w(match_player::ACTION) = 0x6b;
        return;
    }
    let vai_ball = exe::cm3_match_engine_is_player_nearest_to_ball(m, j) != 0
        && if ae == -1 {
            (dir == 1 && y >= 6) || (dir == 0 && y < 6) || (b(match_player::MOMENT_WORK_RATE) != 0 && !(exe::get_cell_distance(bx, by, px, py) as f64 >= read_f32(rdata::F32_2) as f64))
        } else {
            b(match_player::MOMENT_WORK_RATE) != 0
        };
    if vai_ball {
        if !(0..=8).contains(&bx) || !(0..=11).contains(&by) {
            *w(match_player::ACTION) = if pressiona { 0x100 } else { 0x68 };
            rep(call, px, py, 0x100);
            return;
        }
        if bx != x || by != y {
            *w(match_player::ACTION) = 0x100;
            rep(call, bx, by, 0x100);
            return;
        }
        if ae == -1 && a9 < 5 && m.ball_transit_ticks() == 0 {
            *w(match_player::MATCH_RATING) = (*w(match_player::MATCH_RATING)).wrapping_add(4);
            *w(match_player::ACTION) = 0x100;
            exe::match_player_set_facing_direction(j, x, y, 4, v_goalkeeper);
            let near_goal = m.shot_rebound() != 0 && (3..=5).contains(&x) && ((dir == 0 && y >= 10) || (dir == 1 && y <= 1));
            pegar_e_narrar(call, if near_goal { event::LOOSE_BALL_IN_AREA } else { event::PICK_UP_FREE_BALL });
        } else {
            *w(match_player::ACTION) = 0x104;
        }
        return;
    }
    if in_bottom {
        let home = m.cell(x as i8, y as i8).addr() + grid_cell::OCCUPANT_COUNT;
        let other = *((home as isize + (dir == 0) as isize) as *const u8);
        let my = *((home as isize + dir as isize) as *const u8);
        if other != 0 && my == 1 && b(match_player::MOMENT_POSITIONING) != 0 {
            *w(match_player::ACTION) = 0x104;
            return;
        }
    }
    if px == x && py == y {
        *w(match_player::ACTION) = if pressiona { 0x100 } else { 0x76 };
        return;
    }
    *w(match_player::ACTION) = if pressiona { 0x100 } else { 0x68 };
    rep(call, px, py, 0x100);
}

/// set piece (spot, 0x100), formation (0x68), run beyond the offside line (0x7a, by record
/// `match_player::MOMENT_ANTICIPATION`/`match_player::MOMENT_DECISIONS`/`match_player::MOMENT_POSITIONING`/`match_player::MOMENT_VISION`
/// and the kept goalkeeper), support and pressing (0x100), man-marking (`.marking_target()`, 0x105, or drop), pressing
/// threshold (1.5 or ~2, reduced without `match_player::MOMENT_DECISIONS`/`match_player::MOMENT_POSITIONING` and by the
/// draw against `.confidence()`). Goalkeeper: picks up and comments (0x1f46, 0x103), comes out (0x103) or returns
/// (0x71). The others: deep (0x78), advance (0x6b), go to the ball (0x100; on it picks up and comments 0x1f46/0x2113,
/// or 0x104), stay in the opponent's area (0x104), cell (0x68/0x76)
/// Original: `move_off_ball` (0x714d40, match_pl.cpp, ~4.7 KB (outside the attacking band; inside it, with the ball in play, it is 0x713fc0), thiscall).
pub(crate) unsafe extern "thiscall" fn move_off_ball(j: usize) {
    off_ball_move_injected(MatchPlayer(j), &mut |rotina, this, a| match rotina {
        0x6f46b0 => {
            let f: unsafe extern "thiscall" fn(usize, i8, i8) = core::mem::transmute(FN_MATCH_PLAYER_MOVE_TO_GRID_CELL);
            f(this, a[0] as i8, a[1] as i8);
            0
        }
        0x6f5b80 => {
            let f: unsafe extern "thiscall" fn(usize, u8) -> u32 = core::mem::transmute(FN_MATCH_PLAYER_DROP_BACK_ONE_ROW);
            f(this, 0)
        }
        0x6f0630 => {
            let f: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_MATCH_PLAYER_TAKE_POSSESSION);
            f(this);
            0
        }
        0x6d6f70 => {
            add_match_event(this, [a[0], a[1], a[2], a[3], a[4], u32::MAX, 0]);
            0
        }
        _ => {
            let f: unsafe extern "thiscall" fn(usize, i8, i8, i32, u32, u32) -> u32 = core::mem::transmute(FN_MATCH_PLAYER_MOVE_TO);
            f(this, a[0] as i8, a[1] as i8, a[2] as i32, 0, 0)
        }
    })
}

/// A player without the ball chooses the action (`+0x198`) and the target cell: `0x713fc0` (ret 4, `match_pl.cpp`) with
/// the calls that touch the game injected (`0x6f09f0` reposition, `0x6f46b0` move, `0x6f5b80` advance).
///
/// Ball out of play (`+0x8ea9` and `+0x8eae` = −1, but not both together): goes to the formation cell (`0x6c2a40`,
/// 0x68). Set piece: the taker (`+0xf57a`) goes to the spot (0x100, unless random draw(20) + 0x107 = 0); without a
/// taker, the one the side points to (`0x6cfda0`, without `+0x1c5`) too.
///
/// In open play: near the opponent's area and outside the centre (or far from the ball by the table, > 2), or with the
/// position mark 0x200000 (random draw by player sheet `+0x1a` against random draw(5)), tries to move up into a free
/// cell (`0x6bce80`, 0x6a, `+0x35` goes up 7) if random draw(20 with mark 0x40 of `table_a`, otherwise 50) < (1 − 0x35
/// × c) × 0x101 × 0x107.
///
/// Otherwise it starts from the cell of `0x6c2be0` (x by `0x715f50`): wingers (position mark 34) go to the corner by
/// the ball (0x80 or 0x800 of `table_a`); the row goes to the byline (half the x and row 0 or 11) if the ball on the
/// side (`+6`) or mark 0x800000 wins the random draw against 0x107, or if the row allows it (`0x6cb700`, 0x109); the
/// row moves by the side's difference (`0x6c4180`). Marking someone (`+0x1aa`, 0x105): follows his cell, one step ahead
/// if random draw(21) exceeds his 0xad (outside the band, `0x6cb930`, or with position mark 4, not).
///
/// Otherwise advances one row (`0x6f5b80`, 0x6b) by the player's difference (`0x6c4130`); already in the cell: stays
/// (0x76) or looks for a free cell (0x6a/0x69); outside it, by the random draw of 0xe1 + c against 0x109, looks for a
/// free cell or goes (0x68). The original routine shows an error box if the marked player is out (−5/−1).
pub(crate) unsafe fn off_ball_decide_injected(j: MatchPlayer, call: &mut dyn FnMut(usize, [u32; 5]) -> u32) {
    let m = j.engine();
    let dir = j.side();
    let block = (m.addr() as isize + (engine::TACTICS as isize) + (formation_fields::SIZE as isize) * dir as isize) as usize;
    let w = |o: usize| (j.addr() + o) as *mut u16;
    let ta = || if m.is_null() { 0 } else { table_a(m.addr(), j.addr()) };
    let reposicionar = |c: &mut dyn FnMut(usize, [u32; 5]) -> u32, x: i8, y: i8, a: i32| {
        c(0x6f09f0, [x as u8 as u32, y as u8 as u32, a as u32, 0, 0]);
    };
    // looks for a free cell (0x6bce80 with `flags`) and moves to it with action `acao`
    let subir = |c: &mut dyn FnMut(usize, [u32; 5]) -> u32, flags: u32, action: u16, sum_35: bool| -> bool {
        let (mut x, mut y) = (0i8, 0i8);
        if exe::cm3_match_engine_choose_move_cell(m, j, &mut x, &mut y, flags) == 0 {
            return false;
        }
        if sum_35 {
            *w(match_player::MATCH_RATING) = (*w(match_player::MATCH_RATING)).wrapping_add(7);
        }
        *w(match_player::ACTION) = action;
        reposicionar(c, x, y, -1);
        true
    };
    let bold = exe::formation_get_marking_type(block, j.position()) & 4 != 0;
    *w(match_player::ACTION) = 0xffff;
    let (a9, ae) = (m.ball_height(), m.possession_side());
    if a9 == -1 && ae != -1 {
        let (mut x, mut y) = (0u8, 0u8);
        exe::cm3_match_engine_get_reference_tactic_cell(m, j, &mut x, &mut y);
        *w(match_player::ACTION) = 0x68;
        call(FN_MATCH_PLAYER_MOVE_TO_GRID_CELL, [x as u32, y as u32, 0, 0, 0]);
        return;
    }
    if ae == -1 {
        let batedor = m.set_piece_taker();
        let vai_mark = if batedor == j.addr() {
            random(0x14).wrapping_add(j.moment_movement() as i32) != 0
        } else {
            batedor == 0 && exe::cm3_match_engine_is_player_nearest_to_ball(m, j) != 0 && m.ball_transit_ticks() == 0
        };
        if vai_mark {
            reposicionar(call, m.ball_x(), m.ball_y(), 0x100);
            *w(match_player::ACTION) = 0x100;
            return;
        }
    }
    // tries to move up to a free cell: random roll(20 or 50) < (1 - 0x35 x c) x 0x101 x 0x107
    let arrancar = |c: &mut dyn FnMut(usize, [u32; 5]) -> u32| -> bool {
        let t = j.moment_movement();
        let n = if ta() & 0x40 != 0 { 20 } else { 50 };
        let chance = ((read_f64(rdata::F64_2_5) - j.match_rating() as f64 * read_f64(rdata::F64_0_0002)) * (j.marker_count() as i32 * t as i32) as f64) as f32;
        let r = random(n);
        !(r as f64 >= chance as f64) && subir(c, 4, 0x6a, true)
    };
    let (x, y) = (j.cell_x(), j.cell_y());
    let in_attack = (dir == 1 && y < 3) || (dir == 0 && y > 8);
    let mut decided = false;
    let mut testar_c = true;
    if in_attack {
        let far = (2..=6).contains(&x) || {
            let row = (y as i32 - m.ball_y() as i32).abs() as i8 as isize;
            let col = (x as i32 - m.ball_x() as i32).abs() as i8 as isize;
            // fcomp + test ah,0x41: only passes if the distance is greater than 2 (NaN does not)
            read_f32((0xa15e44 + 4 * (row * 9 + col)) as usize) as f64 > read_f64(rdata::F64_2)
        };
        if far {
            decided = arrancar(call);
            testar_c = false;
        }
    }
    if decided {
        return;
    }
    if testar_c {
        if exe::formation_get_player_instructions(block, j.position()) & 0x200000 != 0 {
            let r1 = random(*((j.player().addr() + player_sheet::FREE_ROLE) as *const i8) as i32);
            if r1 >= random(5) && subir(call, 0xc, 0x6a, false) {
                return;
            }
        }
        if arrancar(call) {
            return;
        }
    }
    let (mut ax, mut ay) = (0i8, 0i8);
    exe::cm3_match_engine_get_player_target_cell(m, j, &mut ax, &mut ay, 1);
    ax = (exe::match_player_bias_target_column(j, ax) as i32) as i8;
    if (exe::formation_get_player_instructions(block, j.position()) >> 32) & 4 != 0 {
        let (bx, by) = (m.ball_x(), m.ball_y());
        let t = ta();
        let canto = t & 0x78 != 0;
        if dir == 0 {
            if t & 0x80 != 0 && canto {
                if bx < 2 || (bx < 6 && !(10..=11).contains(&by)) {
                    (ax, ay) = (0, 11);
                }
            } else if t & 0x800 != 0 && canto && bx < 2 {
                (ax, ay) = (8, 11);
            }
        } else if t & 0x80 != 0 && canto {
            if bx < 2 {
                (ax, ay) = (8, 0);
            }
        } else if t & 0x800 != 0 && canto && (bx < 2 || (bx < 6 && !(0..=1).contains(&by))) {
            (ax, ay) = (0, 0);
        }
    }
    let n: i32 = {
        let t = ta();
        if t & 0x200 == 0 {
            0x10
        } else if t & 8 != 0 {
            0x12
        } else if t & 4 != 0 {
            0x14
        } else {
            0
        }
    };
    let ball_of_side = *((m.addr() as isize + 6 + dir as isize) as *const i8) != 0;
    let draws = if *((block + tactics_fields::FLAGS) as *const u32) & 0x1000 != 0 { ball_of_side } else { exe::formation_get_player_instructions(block, j.position()) & 0x800000 != 0 };
    let to_bottom = (draws && j.moment_movement() as i32 > random(n)) || {
        let yj = j.cell_y();
        let near = (dir == 0 && m.ball_y() > yj && yj > 7) || (dir == 1 && m.ball_y() < yj && yj < 4);
        near && j.moment_flair() != 0 && {
            let v = exe::cm3_match_engine_count_players_ahead_of_row(m, yj, dir, 1) as i8 as i32;
            v < random(3) + 1
        }
    };
    if to_bottom {
        ay = if dir != 0 { 0 } else { 11 };
        ax = ((ax as i32 + 4) / 2) as i8;
    }
    if j.moment_movement() != 0 {
        let d = exe::cm3_match_engine_get_offside_margin_for_row(m, dir as u8, ay as u8) as i8;
        if d >= 0 {
            ay = if dir == 0 { ay.wrapping_sub(d) } else { ay.wrapping_add(d) };
        }
    }
    let t = ta();
    let marked = j.marking_target();
    if !marked.is_null() {
        let pm = marked.position();
        // position -5 or -1: the original shows the error box and goes on to the player’s difference
        if pm != -5 && pm != -1 {
            *w(match_player::ACTION) = 0x105;
            let (mut tx, mut ty) = (marked.cell_x(), marked.cell_y());
            if j.moment_positioning() == 0 {
                // without 0x10a it does not follow the marked player: falls to the player’s difference (with 0x198 = 0x105)
            } else {
                if exe::is_in_attacking_third((dir == 0) as u8, ty) == 0 && !bold {
                    let r = random(0x15);
                    // fcomp + test ah,0x41: only steps forward if the roll is greater (not NaN)
                    if r as f64 > marked.jumping() as f64 {
                        if dir == 0 && ty > 0 {
                            ty -= 1;
                        } else if dir == 1 && ty < 11 {
                            ty += 1;
                        }
                        if tx <= 2 {
                            tx += 1;
                        } else if tx >= 6 {
                            tx -= 1;
                        }
                    }
                }
                reposicionar(call, tx, ty, -1);
                return;
            }
        }
    }
    let d = exe::cm3_match_engine_get_offside_margin(m, j) as i8;
    if d >= 0 {
        let r = random(d as i32 * 5).wrapping_add(j.moment_movement() as i32);
        if r > random(3) {
            *w(match_player::ACTION) = 0x6b;
            call(FN_MATCH_PLAYER_DROP_BACK_ONE_ROW, [0, 0, 0, 0, 0]);
            return;
        }
    }
    let free = |c: &mut dyn FnMut(usize, [u32; 5]) -> u32, subir: &dyn Fn(&mut dyn FnMut(usize, [u32; 5]) -> u32, u32, u16, bool) -> bool| -> bool {
        (j.moment_movement() != 0 && subir(c, 4, 0x6a, true)) || (j.marker_count() != 0 && t & 6 == 0 && j.moment_movement() != 0 && subir(c, 4, 0x69, true))
    };
    if j.cell_x() == ax && j.cell_y() == ay {
        let (x, y) = (j.cell_x(), j.cell_y());
        let stays = (t == 1 && j.moment_positioning() != 0) || j.moment_positioning() != 0 || exe::cm3_match_engine_is_behind_own_back_line(m, j) != 0;
        if stays || !free(call, &subir) {
            *w(match_player::ACTION) = 0x76;
            reposicionar(call, x, y, -1);
        }
        return;
    }
    let n = ftol_x87(j.teamwork() as f64 + read_f32(rdata::F32_10) as f64);
    if j.moment_flair() as i32 > random(n) && free(call, &subir) {
        return;
    }
    *w(match_player::ACTION) = 0x68;
    reposicionar(call, ax, ay, -1);
}

/// Decides an off-ball player's movement (formation cell, set-piece mark, runs forward, wing or full-back runs,
/// following his marked man, dropping back); calls off_ball_decide_injected with the game's move routines. The argument
/// is not read.
pub(crate) unsafe extern "thiscall" fn decide_off_ball(j: usize, _a: u32) {
    off_ball_decide_injected(MatchPlayer(j), &mut |rotina, a| match rotina {
        0x6f46b0 => {
            let f: unsafe extern "thiscall" fn(usize, i8, i8) = core::mem::transmute(FN_MATCH_PLAYER_MOVE_TO_GRID_CELL);
            f(j, a[0] as i8, a[1] as i8);
            0
        }
        0x6f5b80 => {
            let f: unsafe extern "thiscall" fn(usize, u8) -> u32 = core::mem::transmute(FN_MATCH_PLAYER_DROP_BACK_ONE_ROW);
            f(j, 0)
        }
        _ => {
            let f: unsafe extern "thiscall" fn(usize, i8, i8, i32, u32, u32) -> u32 = core::mem::transmute(FN_MATCH_PLAYER_MOVE_TO);
            f(j, a[0] as i8, a[1] as i8, a[2] as i32, 0, 0)
        }
    })
}

/// `0x6f5b80` (ret 4, match_pl.cpp) with the calls injected: the player moves one row towards his side (+0x27 = 1 goes
/// up to 11, otherwise down to 0).
///
/// With `direto`, he goes (0x6f46b0) to the current column on the ball's row (the engine's `engine::OFFSIDE_LINE_SIDE1` + 1 or `engine::OFFSIDE_LINE` − 1);
/// otherwise he repositions (`player_move`) on the new row with −1, 0, 0.
///
/// Returns the call's `eax` (the callers ignore it).
pub(crate) unsafe fn advance_row_injected(this: MatchPlayer, direct: u8, call: &mut dyn FnMut(usize, [u32; 5]) -> u32) -> u32 {
    let x = this.cell_x();
    let mut y = this.cell_y();
    let engine = this.engine();
    let sobe = this.side() == 1;
    if sobe {
        if y < 11 {
            y += 1;
        }
    } else if y > 0 {
        y -= 1;
    }
    if direct != 0 {
        let row = if sobe { engine.offside_line_side1().wrapping_add(1) } else { (engine.offside_line() as i8).wrapping_sub(1) };
        return call(FN_MATCH_PLAYER_MOVE_TO_GRID_CELL, [x as u8 as u32, row as u8 as u32, 0, 0, 0]);
    }
    call(FN_MATCH_PLAYER_MOVE_TO, [x as u8 as u32, y as u8 as u32, u32::MAX, 0, 0])
}

/// Hook entry for `exe::match_player_drop_back_one_row` (advance_row_injected): the player moves one row towards his side's attack, straight to the
/// ball row when `direto` (0x6f46b0), otherwise by repositioning (`player_move`); returns the callee's eax (ignored by
/// callers).
pub(crate) unsafe extern "thiscall" fn advance_row(this: usize, direct: u8) -> u32 {
    advance_row_injected(MatchPlayer(this), direct, &mut |rotina, a| {
        if rotina == 0x6f46b0 {
            let f: unsafe extern "thiscall" fn(usize, i8, i8) -> u32 = core::mem::transmute(FN_MATCH_PLAYER_MOVE_TO_GRID_CELL);
            f(this, a[0] as i8, a[1] as i8)
        } else {
            let f: unsafe extern "thiscall" fn(usize, i8, i8, i32, u32, u32) -> u32 = core::mem::transmute(FN_MATCH_PLAYER_MOVE_TO);
            f(this, a[0] as i8, a[1] as i8, -1, 0, 0)
        }
    })
}

/// `draw_moment`; 1 in 11: `match_player::ANGER` drops 1 above (`.frustration()`/2 + record `.dirtiness()` + 10)/4,
/// `match_player::STAMINA` adds `match_player::STAMINA_BOOST` (which clears if 1 or halves), above 50 in `.passes()`
/// subtracts (`.passes()` − 50)^1.25/4 (up to 25); `match_player::STAMINA` within 1..10000 (prologue with a relative
/// `call`)
/// Original: `evolve_moment` (0x6f55c0, match_pl.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn evolve_moment(this: usize) {
    let this = MatchPlayer(this);
    exe::match_player_roll_current_ratings(this);
    if random(11) != 0 {
        return;
    }
    let ff = (this.addr() + match_player::ANGER) as *mut i8;
    let h = (this.frustration() as i32 / 2 + this.player().dirtiness() as i32 + 10) / 4;
    if *ff as i32 > h {
        *ff = (*ff).wrapping_sub(1);
    }
    let f = |o: usize| (this.addr() + o) as *mut f32;
    *f(match_player::STAMINA) = (*f(match_player::STAMINA) as f64 + *f(match_player::STAMINA_BOOST) as f64) as f32;
    if *(f(match_player::STAMINA_BOOST) as *const u32) == 0x3f80_0000 {
        *(f(match_player::STAMINA_BOOST) as *mut u32) = 0;
    } else {
        *f(match_player::STAMINA_BOOST) = (*f(match_player::STAMINA_BOOST) as f64 * read_f64(rdata::F64_0_5)) as f32;
    }
    let b1 = this.passes();
    if b1 > 50 {
        let v = game_pow((b1 as i32 - 50) as f64, read_f64(rdata::F64_1_25)) * read_f32(rdata::F32_0_25) as f64;
        // fcom + test ah,0x41: only passes 25 when greater (NaN stays)
        let v = if v > read_f64(rdata::F64_25) { read_f32(rdata::F32_25) as f64 } else { v };
        *f(match_player::STAMINA) = (*f(match_player::STAMINA) as f64 - v) as f32;
    }
    if !(*f(match_player::STAMINA) as f64 >= read_f64(rdata::F64_1)) {
        *f(match_player::STAMINA) = 1.0;
    } else if *f(match_player::STAMINA) as f64 > read_f64(rdata::F64_10000) {
        *f(match_player::STAMINA) = 10000.0;
    }
}

/// Does the match interest any of the 16 human managers? Decided by competition: friendlies and reserve games only via
/// flagged national teams, B/U21 internationals never, friendly competitions when a human's club takes part, Intertoto
/// only in round 150, national competitions when a human's club is from that nation, and international ones via the
/// managers' national teams or continent. Returns 1 or 0.
pub(crate) unsafe extern "C" fn match_of_interest(p: usize) -> u32 {
    let p = Fixture(p);
    let g = |a: usize| read_i32(a);
    let comp = || p.competition();
    let id = read_i32(comp().addr());
    let of_group: unsafe extern "stdcall" fn(usize) -> u32 = core::mem::transmute(FN_COMP_IS_RESERVE_OR_MINOR_COMP);
    let object = || read_usize(read_usize(G_COMP_OBJECT_TABLE).wrapping_add((read_i32(comp().addr()) as usize).wrapping_mul(4)));
    let manager = |s: i32| read_usize(G_STAFF_TABLE).wrapping_add(((g(G_STAFF_COUNT) - s - 1) as usize).wrapping_mul(staff::SIZE));
    let u = |a: usize| read_usize(a);
    if id == g(KEY_CLUB_COMP_FRIENDLY) || id == g(KEY_CLUB_COMP_RESERVE) {
        let sel = |o: usize| exe::database_is_national_team(u(p.addr() + o)) != 0 && *((u(u(p.addr() + o) + club::NATION) + nation::LEAGUE_SELECTED) as *const u8) != 0;
        return (sel(fixture::HOME_CLUB) || sel(fixture::AWAY_CLUB)) as u32;
    }
    if id == g(KEY_CLUB_COMP_B_INTERNATIONAL) || id == g(KEY_CLUB_COMP_UNDER_21_INTERNATIONAL) {
        return 0;
    }
    if exe::friendly_is_friendly_competition(u(G_FRIENDLY), comp()) != 0 {
        for s in 0..16 {
            let t = manager(s);
            if read_i8(t + staff::CLASSIFICATION) == 1 && read_usize(t + staff::CLUB_JOB) != 0 && exe::comp_includes_club(object(), read_usize(t + staff::CLUB_JOB)) != 0 {
                return 1;
            }
        }
        return 0;
    }
    if id == g(KEY_CLUB_COMP_INTER_TOTO_CUP) && (exe::comp_util_get_base_round_id(((p.round_name() as u16) as i32) as u32) as i32) as i16 != 150 {
        return 0;
    }
    if u(comp().addr() + competition::NATION) != 0 {
        if u(G_RESERVE_COMP) != 0 && of_group(comp().addr()) != 0 {
            return 0;
        }
        for s in 0..16 {
            let t = manager(s);
            if read_i8(t + staff::CLASSIFICATION) == 1 && read_usize(t + staff::CLUB_JOB) != 0 && u(read_usize(t + staff::CLUB_JOB) + club::NATION) == u(comp().addr() + competition::NATION) {
                let c1c = p.home_club();
                let cm = comp();
                if c1c.division() != cm && c1c.reserve_division() != cm {
                    return 1;
                }
                let x = read_usize(t + staff::CLUB_JOB);
                return (read_usize(x + club::DIVISION) == cm.addr() || read_usize(x + club::RESERVE_DIVISION) == cm.addr()) as u32;
            }
        }
        return 0;
    }
    let mut edi = u(comp().addr() + competition::CONTINENT);
    if edi == 0 {
        let k = if id == g(KEY_CLUB_COMP_WORLD_CUP_AFRICAN_QUALIFYING_SECTION) || id == g(KEY_CLUB_COMP_AFRICAN_CUP_OF_NATIONS) {
            Some(g(KEY_CONTINENT_AFRICA))
        } else if id == g(KEY_CLUB_COMP_WORLD_CUP_ASIAN_QUALIFYING_SECTION) {
            Some(g(KEY_CONTINENT_ASIA))
        } else if id == g(KEY_CLUB_COMP_WORLD_CUP_CONCACAF_QUALIFYING_SECTION) {
            Some(g(KEY_CONTINENT_NORTH_AMERICA))
        } else if id == g(KEY_CLUB_COMP_WORLD_CUP_EUROPEAN_QUALIFYING_SECTION) || id == g(KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP) || id == g(KEY_CLUB_COMP_EUROPEAN_CHAMPIONSHIP_QUALIFYING) {
            Some(g(KEY_CONTINENT_EUROPE))
        } else if id == g(KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION) {
            Some(g(KEY_CONTINENT_OCEANIA))
        } else if id == g(KEY_CLUB_COMP_WORLD_CUP_SOUTH_AMERICAN_QUALIFYING_SECT) || id == g(KEY_CLUB_COMP_COPA_AMERICA) {
            Some(g(KEY_CONTINENT_SOUTH_AMERICA))
        } else {
            None
        };
        if let Some(k) = k {
            edi = read_usize(G_CONTINENT_TABLE).wrapping_add((k as usize).wrapping_mul(0xc6));
        }
        if edi == 0 && id != g(KEY_CLUB_COMP_FOOTBALL_TOURNAMENT_OF_THE_OLYMPIC_GAMES) {
            return 1;
        }
    }
    for s in 0..16 {
        let t = manager(s);
        if read_i8(t + staff::CLASSIFICATION) != 1 {
            continue;
        }
        if exe::comp_includes_club(object(), exe::database_get_national_team(read_usize(t + staff::NATION))) != 0 {
            return 1;
        }
        let x = read_usize(t + staff::CLUB_JOB);
        if x != 0 {
            let xn = Nation(read_usize(x + club::NATION));
            if xn.continent() == edi || u(read_usize(t + staff::NATION) + nation::CONTINENT) == edi {
                return 1;
            }
            if exe::comp_includes_club(object(), exe::database_get_national_team(xn)) != 0 {
                return 1;
            }
        }
    }
    0
}

/// Computes the player's in-match performance: recalculates match attributes, the positional penalty word +0x37
/// (tactical tables A and B against the position ratings +0x10..+0x1a of his player data; with `marcar`, counts on the
/// engine side byte +0xaf), the bytes +0x10e..+0x117 and the derived words +0x11a..+0x196, then rolls the moment
/// attributes.
pub(crate) unsafe extern "thiscall" fn match_performance(this: usize, marcar: u8) {
    let this = MatchPlayer(this);
    let engine = || this.engine();
    let sheet = || this.player();
    let fb = |o: usize| read_i8(sheet().addr() + o) as i32;
    let ta = || if !engine().is_null() { table_a(engine().addr(), this.addr()) } else { 0 };
    let tb = || if !engine().is_null() { table_b(engine().addr(), this.addr()) } else { 0 };
    let p37 = (this.addr() + match_player::POSITION_ADJUSTMENT) as *mut i16;
    let soma37 = move |v: i32| *p37 = (*p37).wrapping_add(v as i16);
    let word = |o: usize, v: i32| write_i16(this.addr() + o, v as i16);
    exe::match_player_calc_match_attributes(this);
    let bl: i8 = if (sheet().goalkeeper() as i32) > 15 { 20 } else { ftol_x87((sheet().goalkeeper() as i32) as f64 * read_f64(rdata::F64_0_75) + read_f64(rdata::F64_5)) as i8 };
    *p37 = 0;
    // the position in table A against the attributes at +0x10..+0x1a
    let greater_13_14 = || core::cmp::max(fb(player_sheet::ATTACKING_MIDFIELDER) - 5, fb(player_sheet::MIDFIELDER));
    let x: Option<f64> = if ta() & 1 != 0 {
        soma37((bl as i16 as i32) * 2 - 40);
        None
    } else if ta() & 2 != 0 {
        Some((20 - fb(player_sheet::SWEEPER)) as f64)
    } else if ta() & 4 != 0 {
        Some((20 - fb(player_sheet::DEFENDER)) as f64)
    } else if ta() & 8 != 0 {
        if ta() & 0x800 == 0 && ta() & 0x80 == 0 {
            Some((20 - fb(player_sheet::DEFENSIVE_MIDFIELDER)) as f64)
        } else {
            let b_880 = || tb() & 0x800 != 0 || tb() & 0x80 != 0;
            if b_880() && (tb() & 8 != 0 || tb() & 0x10 != 0 || tb() & 0x20 != 0 || tb() & 0x40 != 0) {
                Some((20 - fb(player_sheet::WING_BACK)) as f64)
            } else if b_880() && (tb() & 4 != 0 || tb() & 2 != 0) {
                Some((20 - fb(player_sheet::DEFENDER)) as f64)
            } else {
                Some((20 - fb(player_sheet::DEFENSIVE_MIDFIELDER)) as f64)
            }
        }
    } else if ta() & 0x10 != 0 {
        Some((20 - greater_13_14()) as f64)
    } else if ta() & 0x20 != 0 {
        if ta() & 0x800 != 0 || ta() & 0x80 != 0 {
            Some((20 - fb(player_sheet::ATTACKING_MIDFIELDER)) as f64)
        } else {
            let side = this.side() as isize;
            let m = exe::formation_get_player_instructions((engine().addr() as isize + (engine::TACTICS as isize) + (formation_fields::SIZE as isize) * side) as usize, this.position());
            let v = if m as u32 & 0x200000 != 0 { fb(player_sheet::FREE_ROLE) * fb(player_sheet::ATTACKING_MIDFIELDER) } else { fb(player_sheet::ATTACKER) * fb(player_sheet::ATTACKING_MIDFIELDER) };
            Some(read_f64(rdata::F64_20) - v as f64 * read_f64(rdata::F64_0_05) + read_f64(rdata::F64_0_5))
        }
    } else if ta() & 0x40 != 0 {
        Some((20 - fb(player_sheet::ATTACKER)) as f64)
    } else {
        None
    };
    if let Some(x) = x {
        soma37(ftol_x87(x * read_f64(rdata::F64_NEG_1_5)) as i16 as i32);
    }
    if ta() & 0x80 != 0 {
        soma37(fb(player_sheet::LEFT_SIDE) - 20);
    } else if ta() & 0x100 != 0 {
        soma37(core::cmp::max(fb(player_sheet::CENTRAL), fb(player_sheet::LEFT_SIDE) / 2) - 20);
    } else if ta() & 0x200 != 0 {
        soma37(fb(player_sheet::CENTRAL) - 20);
    } else if ta() & 0x400 != 0 {
        soma37(core::cmp::max(fb(player_sheet::CENTRAL), fb(player_sheet::RIGHT_SIDE) / 2) - 20);
    } else if ta() & 0x800 != 0 {
        soma37(fb(player_sheet::RIGHT_SIDE) - 20);
    }
    if ta() & 0x1000 != 0 {
        soma37(fb(player_sheet::FREE_ROLE) - 20);
    }
    // table B, when it differs from A
    if tb() != ta() {
        let tres_quartos = |v: i32| soma37(ftol_x87(v as f64 * read_f64(rdata::F64_NEG_0_75)) as i16 as i32);
        let b_altas = || tb() & 0x100 != 0 || tb() & 0x200 != 0 || tb() & 0x400 != 0;
        let mark = || (engine().addr() as isize + (engine::SIDE_OUT_OF_POSITION as isize) + this.side() as isize) as *mut u8;
        if tb() & 2 != 0 {
            tres_quartos(20 - fb(player_sheet::SWEEPER));
        } else if tb() & 4 != 0 {
            tres_quartos(20 - fb(player_sheet::DEFENDER));
        } else if tb() & 8 != 0 {
            tres_quartos(20 - fb(player_sheet::DEFENSIVE_MIDFIELDER));
        } else if tb() & 0x10 != 0 {
            tres_quartos(20 - greater_13_14());
        } else if tb() & 0x20 != 0 {
            tres_quartos(20 - fb(player_sheet::ATTACKING_MIDFIELDER));
            if marcar != 0 && ta() & 0x40 == 0 && ta() & 0x20 == 0 && b_altas() {
                *mark() = (*mark()).wrapping_add(1);
            }
        } else if tb() & 0x40 != 0 {
            tres_quartos(20 - fb(player_sheet::ATTACKER));
            if marcar != 0 && ta() & 0x40 == 0 && b_altas() {
                *mark() = (*mark()).wrapping_add(2);
            }
        }
    }
    let middle = |v: i32| soma37(v / 2 - 10);
    if tb() & 0x80 != 0 {
        middle(fb(player_sheet::LEFT_SIDE));
    } else if tb() & 0x100 != 0 {
        middle(core::cmp::max(fb(player_sheet::CENTRAL), fb(player_sheet::LEFT_SIDE) / 2));
    } else if tb() & 0x200 != 0 {
        middle(fb(player_sheet::CENTRAL));
    } else if tb() & 0x400 != 0 {
        middle(core::cmp::max(fb(player_sheet::CENTRAL), fb(player_sheet::RIGHT_SIDE) / 2));
    } else if tb() & 0x800 != 0 {
        middle(fb(player_sheet::RIGHT_SIDE));
    }
    *p37 = ftol_x87((read_f64(rdata::F64_1_079) - (this.versatility() as f64) * read_f64(rdata::F64_0_0395)) * *p37 as f64) as i16;
    let w37 = move || *p37 as i32;

    // bytes +0x10e..+0x117 (no minimo 2)
    let min2 = |v: f64, two: f64| if v > two { v } else { two };
    let byte_em = |o: usize, v: f64| write_u8(this.addr() + o, ftol_x87(v) as u8);
    let d3 = || (w37() / 3) as f64;
    // fix (DEFEITOS_DO_ORIGINAL 0x6ef644, 0x6ef6d8; CORRECOES §5 for the other eight): the ten bytes +0x10e..+0x117 are
    // read as signed bytes (0x6f44a0), so a sum of 128 or more turned negative and a very good player became a very bad
    // one; as cm0102-bosman-edition does for marking and positioning, above 127 the byte is 127
    let byte_127 = |o: usize, v: f64| {
        if ftol_x87(v) > 127 {
            fixed!("0x6ef644", "match player byte +{:#x} {} kept at 127", o, ftol_x87(v));
            write_u8(this.addr() + o, 127);
        } else {
            byte_em(o, v);
        }
    };
    byte_127(match_player::BASE_PACE, min2((this.pace() as f64) + (read_f32(rdata::F32_4) as f64), read_f32(rdata::F32_2) as f64));
    byte_127(match_player::BASE_POSITIONING, min2(d3() + (this.positioning() as f64) + (read_f32(rdata::F32_4) as f64), read_f32(rdata::F32_2) as f64));
    byte_127(match_player::BASE_MOVEMENT, min2(d3() + (this.movement() as f64) * read_f64(rdata::F64_0_9) + read_f64(rdata::F64_5), read_f64(rdata::F64_2)));
    byte_127(match_player::BASE_MARKING, min2(d3() + (this.marking() as f64) + (read_f32(rdata::F32_4) as f64), read_f32(rdata::F32_2) as f64));
    byte_127(match_player::BASE_FLAIR, min2(game_pow(this.match_form() as f64 + (this.flair() as f64) - (read_f32(rdata::F32_10) as f64), read_f64(rdata::F64_2)) * read_f64(rdata::F64_0_05), read_f64(rdata::F64_2)));
    byte_127(match_player::BASE_VISION, min2(d3() + (this.vision() as f64) * read_f64(rdata::F64_0_8) + read_f64(rdata::F64_5), read_f64(rdata::F64_2)));
    byte_127(match_player::BASE_ANTICIPATION, min2(d3() + (this.anticipation() as f64) + (read_f32(rdata::F32_5) as f64), read_f32(rdata::F32_2) as f64));
    byte_127(match_player::BASE_WORK_RATE, min2((this.work_rate() as f64) + (read_f32(rdata::F32_2) as f64), read_f32(rdata::F32_2) as f64));
    byte_127(match_player::BASE_AGILITY, min2((this.agility() as f64) + (read_f32(rdata::F32_5) as f64), read_f32(rdata::F32_2) as f64));
    byte_127(match_player::BASE_DECISIONS, min2((this.decisions() as f64) + (read_f32(rdata::F32_2) as f64), read_f32(rdata::F32_2) as f64));

    // palavras derivadas: T = x*10 + 0,5; Q = (x^2 + 1)/2; D = 2x*10 + 0,5 (truncados)
    let t = |o: usize| ftol_x87((read_f32(this.addr() + o) as f64) * read_f64(rdata::F64_10) + read_f64(rdata::F64_0_5)) as i16 as i32;
    let qd = |o: usize| ftol_x87(((read_f32(this.addr() + o) as f64) * (read_f32(this.addr() + o) as f64) + read_f64(rdata::F64_1)) * read_f64(rdata::F64_0_5)) as i16 as i32;
    let d = |o: usize| ftol_x87(((read_f32(this.addr() + o) as f64) + (read_f32(this.addr() + o) as f64)) * read_f64(rdata::F64_10) + read_f64(rdata::F64_0_5)) as i16 as i32;
    let blq = ftol_x87(((bl as i32 as f64) * (bl as i32 as f64) + read_f64(rdata::F64_1)) * read_f64(rdata::F64_0_5)) as i16 as i32;
    let v = (blq + t(match_player::HANDLING) + t(match_player::POSITIONING) + t(match_player::JUMPING) + t(match_player::DECISIONS) + t(match_player::ANTICIPATION)) / 6;
    word(match_player::MOVE_SKILL, v);
    word(match_player::MOVE_SKILL + 0x2, v);
    word(match_player::MOVE_SKILL + 0x4, t(match_player::HEADING));
    word(match_player::MOVE_SKILL + 0x6, t(match_player::HEADING));
    word(match_player::MOVE_SKILL + 0x8, (t(match_player::BALANCE) + t(match_player::HEADING)) / 2);
    word(match_player::MOVE_SKILL + 0xa, (qd(match_player::AGILITY) + qd(match_player::FLAIR) + qd(match_player::TECHNIQUE) + qd(match_player::BALANCE) + 100) / 5);
    word(match_player::MOVE_SKILL + 0x72, t(match_player::HEADING));
    word(match_player::MOVE_SKILL + 0x76, (qd(match_player::BRAVERY) + qd(match_player::AGILITY)) / 2);
    word(match_player::MOVE_SKILL + 0x74, (d(match_player::FINISHING) + 300) / 5);
    word(match_player::MOVE_SKILL + 0xc, t(match_player::CROSSING));
    word(match_player::MOVE_SKILL + 0xe, t(match_player::CROSSING));
    word(match_player::MOVE_SKILL + 0x10, t(match_player::CROSSING));
    word(match_player::MOVE_SKILL + 0x12, (t(match_player::PASSING) + 200) / 2);
    word(match_player::MOVE_SKILL + 0x7c, (t(match_player::PASSING) + 200) / 2);
    word(match_player::MOVE_SKILL + 0x14, qd(match_player::PASSING));
    word(match_player::MOVE_SKILL + 0x16, (d(match_player::PASSING) + 200) / 3);
    word(match_player::MOVE_SKILL + 0x18, qd(match_player::TECHNIQUE));
    word(match_player::MOVE_SKILL + 0x1a, t(match_player::TECHNIQUE));
    word(match_player::MOVE_SKILL + 0x1c, (qd(match_player::TECHNIQUE) + t(match_player::TECHNIQUE)) / 2);
    word(match_player::MOVE_SKILL + 0x1e, (t(match_player::TECHNIQUE) + t(match_player::AGILITY) + t(match_player::BALANCE) + t(match_player::STRENGTH)) / 4);
    word(match_player::MOVE_SKILL + 0x20, (t(match_player::TECHNIQUE) + t(match_player::BALANCE) + t(match_player::STRENGTH)) / 3);
    word(match_player::MOVE_SKILL + 0x22, ftol_x87((qd(match_player::TECHNIQUE) + d(match_player::TECHNIQUE) + t(match_player::ACCELERATION)) as f64 * read_f64(rdata::F64_0_2298850575)) as i32);
    word(match_player::MOVE_SKILL + 0x24, ftol_x87((d(match_player::PACE) + d(match_player::DRIBBLING) + qd(match_player::DRIBBLING) + t(match_player::TECHNIQUE)) as f64 * read_f64(rdata::F64_0_1538461538)) as i32);
    word(match_player::MOVE_SKILL + 0x28, (t(match_player::AGILITY) + t(match_player::BALANCE)) / 2);
    word(match_player::MOVE_SKILL + 0x2c, t(match_player::FINISHING));
    word(match_player::MOVE_SKILL + 0x2e, t(match_player::FINISHING));
    // the square of +0xe5 stays on the x87 stack between the following calculations
    let e5q = (this.technique() as f64) * (this.technique() as f64);
    let a = ftol_x87((e5q + read_f64(rdata::F64_1)) * read_f64(rdata::F64_0_5)) as i16 as i32;
    let t99 = t(match_player::FINISHING);
    word(match_player::MOVE_SKILL + 0x30, (a + t99) / 2);
    word(match_player::MOVE_SKILL + 0x32, (t(match_player::TECHNIQUE) + t99) / 2);
    let bq = ftol_x87(((e5q + e5q) + read_f64(rdata::F64_1)) * read_f64(rdata::F64_0_5)) as i16 as i32;
    let d99 = d(match_player::FINISHING);
    let tc5 = t(match_player::PASSING);
    word(match_player::MOVE_SKILL + 0x36, (bq + d99 + tc5) / 5);
    word(match_player::MOVE_SKILL + 0x34, (bq + d99 + tc5) / 5);
    word(match_player::MOVE_SKILL + 0x38, (qd(match_player::FLAIR) + d99 + bq + tc5) / 6);
    word(match_player::MOVE_SKILL + 0x3a, (t(match_player::STRENGTH) + t99) / 2);
    word(match_player::MOVE_SKILL + 0x3c, qd(match_player::PASSING));
    word(match_player::MOVE_SKILL + 0x78, qd(match_player::PASSING));
    word(match_player::MOVE_SKILL + 0x3e, (a + tc5) / 2);
    word(match_player::MOVE_SKILL + 0x40, (a + tc5) / 2);
    word(match_player::MOVE_SKILL + 0x7a, t(match_player::HEADING));
    let ddq = (this.tackling() as f64) * (this.tackling() as f64);
    let c = ftol_x87(((ddq + ddq) + read_f64(rdata::F64_1)) * read_f64(rdata::F64_0_5)) as i16 as i32;
    let t81 = t(match_player::BALANCE);
    let t7d = t(match_player::ANTICIPATION);
    word(match_player::MOVE_SKILL + 0x42, (t81 + t7d + c) / 4);
    word(match_player::MOVE_SKILL + 0x26, (qd(match_player::PACE) + t81 + t7d + c) / 5);
    word(match_player::MOVE_SKILL + 0x44, ftol_x87((ddq + read_f64(rdata::F64_1)) * read_f64(rdata::F64_0_5)) as i32);
    word(match_player::MOVE_SKILL + 0x46, ftol_x87(qd(match_player::BRAVERY) as f64 * read_f64(rdata::F64_0_9090909091)) as i32);
    let t79 = t(match_player::AGILITY);
    word(match_player::MOVE_SKILL + 0x48, ftol_x87((t7d + t79) as f64 * read_f64(rdata::F64_0_4)) as i32);
    word(match_player::MOVE_SKILL + 0x4c, (qd(match_player::STRENGTH) + t81) / 2);
    let bq2 = ftol_x87(((bl as i32 * bl as i32) as f64 + read_f64(rdata::F64_1)) * read_f64(rdata::F64_0_5)) as i16 as i32;
    let ba5 = bq2 + t(match_player::HANDLING);
    word(match_player::MOVE_SKILL + 0x4e, (ba5 + t79) / 3);
    word(match_player::MOVE_SKILL + 0x50, (ba5 + t79) / 3);
    word(match_player::MOVE_SKILL + 0x52, (t(match_player::BRAVERY) + ba5) / 3);
    word(match_player::MOVE_SKILL + 0x54, 200);
    let dd9 = d(match_player::STRENGTH);
    word(match_player::MOVE_SKILL + 0x5e, 200);
    word(match_player::MOVE_SKILL + 0x58, 400);
    word(match_player::MOVE_SKILL + 0x5a, 400);
    word(match_player::MOVE_SKILL + 0x56, (dd9 + 400) / 2);
    word(match_player::MOVE_SKILL + 0x5c, (dd9 + 400) / 2);
    word(match_player::MOVE_SKILL + 0x60, 200);
    word(match_player::MOVE_SKILL + 0x62, 200);
    word(match_player::MOVE_SKILL + 0x64, 200);
    word(match_player::MOVE_SKILL + 0x66, (t(match_player::PENALTIES) + 200) / 2);
    word(match_player::MOVE_SKILL + 0x68, qd(match_player::CORNERS));
    word(match_player::MOVE_SKILL + 0x6a, qd(match_player::FREE_KICKS));
    word(match_player::MOVE_SKILL + 0x2a, qd(match_player::JUMPING));
    word(match_player::MOVE_SKILL + 0x6c, t(match_player::THROW_INS));
    word(match_player::MOVE_SKILL + 0x6e, qd(match_player::FREE_KICKS));
    word(match_player::MOVE_SKILL + 0x4a, 200);
    word(match_player::MOVE_SKILL + 0x70, (qd(match_player::BALANCE) + qd(match_player::STRENGTH)) / 2);

    // the 63 words of +0x11a adjusted by +0x37 (the original’s case table)
    const CASOS: [u8; 63] = [
        0, 0, 1, 2, 2, 2, 3, 3, 3, 1, 3, 3, 1, 1, 1, 4, 4, 4, 4, 1, 5, 6, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3,
        3, 1, 1, 1, 1, 1, 1, 7, 7, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 5, 5, 2, 5, 5, 5, 2, 1, 6, 3, 3, 1,
    ];
    for (k, &caso) in CASOS.iter().enumerate() {
        let p = (this.addr() + match_player::MOVE_SKILL + 2 * k) as *mut i16;
        let w = *p as f64;
        let w37f = w37();
        let v = match caso {
            0 => ((w37f + 25) * 10) as f64 + w * read_f64(rdata::F64_2_5),
            1 => ((w37f + 45) * 5) as f64 + w * read_f64(rdata::F64_0_5),
            2 => ((w37f * 3) as f64 + (read_f32(rdata::F32_418) as f64)) + w * read_f64(rdata::F64_0_13),
            3 => w * read_f64(rdata::F64_2_1) + w37f as f64 * read_f64(rdata::F64_2_5) + read_f64(rdata::F64_75),
            4 => w * read_f64(rdata::F64_2_25) + w37f as f64 * read_f64(rdata::F64_2_5) + read_f64(rdata::F64_75),
            5 => w * read_f64(rdata::F64_1_8) + read_f64(rdata::F64_50),
            6 => w * read_f64(rdata::F64_3_5),
            _ => ((w37f + 30) * 7) as f64 + w * read_f64(rdata::F64_0_775),
        };
        *p = ftol_x87(v) as i16;
    }
    exe::match_player_roll_current_ratings(this);
}

/// recomputes word `match_player::EFFECTIVE_ABILITY` and the 34 f32 fields from `match_player::ACCELERATION` to
/// `match_player::WORK_RATE` of the player: the designated player's rating (`player_rating`, slot
/// `exe::tactics_find_captain_slot`), age, days alive, the contract (`exe::contract_manager_get_contract_for_club`,
/// `contract::GRIEVANCES` bits, +0x10/+0x14 history), morale, tactical tables A/B (`table_a`/`table_b`), formation
/// (`side_centre_backs_without_conflict`/`side_slots_without_conflict`), managers and preferences
/// (`exe::staff_is_favoured_by`/`exe::staff_is_disliked_by`/`exe::staff_dislikes_club`/`exe::staff_favours_club`),
/// powers (0x945ff0) and random draws. Only the player record changes
/// Original: `update_attributes` (0x6ec010, match_pl.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn update_attributes(this: usize) {
    let this = MatchPlayer(this);
    let q = |a: usize| read_f64(a);
    let f = |a: usize| read_f32(a) as f64;
    let wr = |o: usize, v: f64| *((this.addr() + o) as *mut f32) = v as f32;
    let person = || this.staff();
    let sheet = || this.player();
    let engine = || this.engine();
    let ta = || if !engine().is_null() { table_a(engine().addr(), this.addr()) } else { 0 };
    let tb = || if !engine().is_null() { table_b(engine().addr(), this.addr()) } else { 0 };
    let n_persons = || *(G_STAFF_COUNT as *const i32);
    let club_side = || {
        let t = *((engine().addr() + engine::MATCH) as *const usize);
        *((t + if this.side() != 0 { 0x20 } else { 0x1c }) as *const usize)
    };
    let rating: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(FN_MATCH_PLAYER_CALC_INFLUENCE_SCORE);
    let rating = |j: usize| rating(j) as i8 as i32;
    let designated = |m: Engine| {
        let t = m.r#match();
        let l = this.side();
        let (c, fl) = if l != 0 { (*((t + fixture::AWAY_CLUB) as *const usize), (read_i8(t + fixture::AWAY_SIDE_MARK) == 0) as u32) } else { (*((t + fixture::HOME_CLUB) as *const usize), (read_i8(t + fixture::HOME_SIDE_MARK) == 0) as u32) };
        let k = exe::tactics_find_captain_slot(*(G_TACTICS as *const usize), c, fl, 0) as i32;
        m.player(l, k as usize).addr()
    };

    let (mut l28, mut l18, mut l24, mut l1c, mut l14) = (0f32, 0f32, 0f32, 0f32, 0f32);
    let l12 = (person().age() as i8) as i32;

    // the designated player (marked slot of the side’s tactic)
    let j = designated(engine());
    if j != 0 && *((j + match_player::PLAYER) as *const usize) != 0 {
        l18 = ((rating(j) as f64 - read_f64(rdata::F64_15)) * read_f64(rdata::F64_0_6060606061)) as f32;
        let j2 = MatchPlayer(designated(engine()));
        let fj = PlayerSheet(*((j + match_player::PLAYER) as *const usize));
        let x = ((fj.positioning() as i32) as f64 + (fj.positioning() as i32) as f64 + (read_i16(j2.player().addr() + 5) as i32) as f64) * read_f64(rdata::F64_0_1);
        let l34 = if x < read_f64(rdata::F64_0) { 0.0 } else if !(x <= read_f64(rdata::F64_20)) { 20.0 } else { x };
        l28 = (rating(j) as f64 * l34 * read_f64(rdata::F64_0_005)) as f32;
        let mj = *((j + match_player::ENGINE) as *const usize);
        l24 = if mj != 0 && table_a(mj, j) == 1 {
            (rating(j) - 20) as f64 * read_f64(rdata::F64_0_5)
        } else {
            ((rating(j) * (read_i8((*((j + match_player::PLAYER) as *const usize)) + player_sheet::WORK_RATE) as i32)) as f64 * read_f64(rdata::F64_0_05) - read_f64(rdata::F64_15)) * read_f64(rdata::F64_0_5)
        } as f32;
        let age = read_i8((*((j + match_player::STAFF) as *const usize)) + staff::AGE) as i32;
        let m = |v: f32, c: usize| (v as f64 * f(c)) as f32;
        if age < 18 {
            l18 = m(l18, 0x968f18);
            l24 = m(l24, 0x96d248);
            l28 = m(l28, 0x96d248);
        } else if age < 21 {
            l18 = m(l18, 0x96d248);
            l24 = m(l24, 0x96d364);
            l28 = m(l28, 0x96d364);
        } else if age < 24 {
            l18 = m(l18, 0x96a32c);
            l24 = m(l24, 0x96a32c);
            l28 = m(l28, 0x96a32c);
        } else if age > 30 && age < 36 {
            l18 = m(l18, 0x96d3b8);
        }
        let pj = *((j + match_player::STAFF) as *const usize);
        let read = |o: usize| core::ptr::read_unaligned((pj + o) as *const u32);
        if exe::date_days_since(G_CURRENT_DATE, read(staff::DATE_JOINED_CLUB), read(staff::DATE_JOINED_CLUB_LEAP_YEAR)) < (50 - (read_i8(pj + staff::LOYALTY) as i32)) * 10 {
            l18 = m(l18, 0x96a32c);
        }
        if (read_i8(pj + staff::PROFESSIONALISM) as i32) < 10 {
            l18 = (((read_i8(pj + staff::PROFESSIONALISM) as i32) as f64 * (read_f32(rdata::F32_0_009999999776) as f64) + (read_f32(rdata::F32_0_8999999762) as f64)) * l18 as f64) as f32;
        }
    }
    let l2c = if exe::database_is_national_team(club_side()) == 0 {
        exe::contract_manager_get_contract_for_club(*(G_CONTRACT_MANAGER as *const usize), person(), club_side())
    } else {
        0
    };
    let side = this.side() as i32;
    l18 = ((((read_i16(engine().addr() + ((0x1ce + 2 * side) as usize)) as i32) - 100) as f64 * read_f64(rdata::F64_0_008) + read_f64(rdata::F64_1)) * l18 as f64) as f32;
    let p = person();
    let greater = || core::cmp::max(p.pressure(), p.determination()) as i32;
    let w33 = this.own_club_feeling() as i32;
    let mut bl: i8 = if w33 > 10 { (w33 / 4) as i8 } else { (((10 - w33) * (greater() - 10)) / 10) as i8 };
    let w31 = this.match_temper() as i32;
    let dl = if w31 < 0 { ((greater() - 10) * w31) / -10 } else { core::cmp::min((((p.professionalism() as i32) - 10) * w31) / 10, 10) };
    bl = bl.wrapping_add(dl as i8);
    bl = if ta() == 1 { bl.clamp(-5, 15) } else { bl.clamp(-10, 10) };
    let b1ad = read_i8(engine().addr() + ((0x1ad + side) as usize));
    if b1ad != 0 {
        let t = *((engine().addr() + engine::MATCH) as *const usize);
        let al = b1ad as i32;
        let base = |c: usize| {
            (al as f64 + read_f64(rdata::F64_10)) * (read_f32(rdata::F32_1_299999952) as f64) + q(c) - ((p.professionalism() as i32) - 10) as f64 * read_f64(rdata::F64_0_1666666667)
                - ((sheet().important_matches() as i32) - 10) as f64 * read_f64(rdata::F64_0_25) - l18 as f64 * read_f64(rdata::F64_0_5)
        };
        let x = if t != 0 && (read_i8(t + fixture::CATEGORY) == 8 || read_i8(t + fixture::CATEGORY) == 10) {
            base(0x968e38)
        } else {
            let mut s = read_f32(rdata::F32_1_350000024) as f64;
            if read_i8(engine().addr() + 0) == 0 {
                let wt = read_i16((*((t + fixture::COMPETITION) as *const usize)) + competition::REPUTATION) as i32;
                if wt > 12 {
                    s = (wt - 10) as f64 * (read_f32(rdata::F32_0_04166666791) as f64) + (read_f32(rdata::F32_1_350000024) as f64);
                }
            }
            base(0x968e18) / s
        };
        l1c = (((al / 2) as f64 + read_f64(rdata::F64_2_5) + x) * 2.0) as f32;
        if ta() == 1 {
            l1c = (l1c as f64 * (read_f32(rdata::F32_0_5263158083) as f64)) as f32;
        }
        if !(l1c as f64 >= read_f64(rdata::F64_1)) {
            l1c = 1.0;
        }
    }
    let l30 = (sheet().consistency() as i32) as f32;
    let tabela79 = |id: i32| *((*(G_STAFF_STATE_TABLE as *const usize)).wrapping_add((id as usize).wrapping_mul(staff_state::SIZE)).wrapping_add(0xa) as *const u8) as i32;
    let teto30 = |v: i32| if v as f64 > read_f64(rdata::F64_30) { v as f64 } else { read_f64(rdata::F64_30) };
    if !p.is_null() && *(p.addr() as *const i32) >= n_persons() {
        let v = (read_i16(sheet().addr() + 5) as i32) as f64 + l18 as f64 * read_f64(rdata::F64_1_75) - l1c as f64;
        this.set_effective_ability(ftol_x87(v) as i16);
        let h = (exe::database_get_contract_rating_modifier(p, club_side()) as i8 as i32) / 2;
        let a = h as f64 + (l30 as f64 - l1c as f64);
        if (this.consistency_roll() as f64) < a {
            l14 = (this.inconsistency_swing() as f64 * teto30(this.effective_ability() as i32) * (read_f32(rdata::F32_0_003333333414) as f64)) as f32;
        }
    } else {
        let id = *(p.addr() as *const i32);
        let v = (read_i16(sheet().addr() + 5) as i32) as f64 + l18 as f64 * read_f64(rdata::F64_1_75) - l1c as f64 - tabela79(id) as f64 + (this.frustration() as i32 / 2) as f64;
        this.set_effective_ability(ftol_x87(v) as i16);
        let h = (exe::database_get_contract_rating_modifier(p, club_side()) as i8 as i32) / 2;
        let h17 = this.match_form() as i32 / 2 - 5;
        let a = (h as f64 + h17 as f64) + (l30 as f64 - l1c as f64) + bl as f64 + this.frustration() as f64;
        if (this.consistency_roll() as f64) > a {
            l14 = (this.inconsistency_swing() as f64 * teto30(this.effective_ability() as i32) * (read_f32(rdata::F32_0_003333333414) as f64)) as f32;
        }
    }
    if exe::database_is_national_team(this.club()) != 0 && ta() != 1 {
        l14 = (l14 as f64 + (read_f32(rdata::F32_5) as f64)) as f32;
    }
    this.set_effective_ability(ftol_x87(((this.match_form() as i32 - 10) * this.consistency_roll() as i32) as f64 * read_f64(rdata::F64_0_03333333333) + (this.effective_ability() as i32) as f64) as i16);
    // youth bonus (+0x14 of the tactics frame, cell +0x69) in L14
    {
        let t = *((engine().addr() + engine::MATCH) as *const usize);
        if t != 0 {
            let t14 = *((t + fixture::COMPETITION) as *const usize);
            if t14 != 0 && read_i8(t + fixture::CATEGORY) != 6 {
                let ax = read_i16(t14 + competition::REPUTATION) as i32;
                let pv = person();
                if ax != 0 && !(!pv.is_null() && *(pv.addr() as *const i32) >= n_persons()) && ((pv.age() as i8) as i32) < 24 {
                    let age = (pv.age() as i8) as i32;
                    let dx = ax.wrapping_mul(500) as i16 as i32;
                    let mut e = (pv.pressure() as i32).wrapping_mul(150);
                    if sheet().goalkeeper() != 20 {
                        if age > 21 {
                            e += 750;
                        } else if age > 18 {
                            e += 250;
                        }
                    }
                    let ecx = e as i16 as i32;
                    let d = dx - ecx;
                    if d > 4500 && (sheet().world_reputation() as i32) < d {
                        let edi = (sheet().world_reputation() as i32) - dx + ecx;
                        let add = if ta() == 1 {
                            if edi <= 2500 { read_f32(rdata::F32_2_5) as f64  } else { read_f32(rdata::F32_5) as f64  }
                        } else if edi > 2500 {
                            read_f32(rdata::F32_7_5) as f64 
                        } else if edi > 1250 {
                            read_f32(rdata::F32_5) as f64 
                        } else {
                            read_f32(rdata::F32_2_5) as f64 
                        };
                        l14 = (l14 as f64 + add) as f32;
                    }
                }
            }
        }
    }
    let p3b = (this.addr() + match_player::EFFECTIVE_ABILITY) as *mut i16;
    if ta() == 1 {
        let v = ftol_x87((read_i16(sheet().addr() + 5) as i32) as f64 * read_f64(rdata::F64_0_75)) as i16;
        if *p3b < v {
            *p3b = v;
        }
        let pv = person();
        if (pv.is_null() || *(pv.addr() as *const i32) < n_persons()) && *p3b < 8 {
            *p3b = 8;
        }
    }
    let lim = if ta() == 1 { ((read_i16(sheet().addr() + 7) as i32) as i16).wrapping_add(10) } else { (read_i16(sheet().addr() + 7) as i32) as i16 };
    if *p3b > lim {
        *p3b = lim;
    }
    *p3b = ftol_x87(*p3b as f64 * read_f64(rdata::F64_0_5) + read_f64(rdata::F64_80)) as i16;
    let maior150 = *p3b > 150;
    let w3 = || *p3b as f64;
    let zera = |o: usize| *((this.addr() + o) as *mut u32) = 0;
    // fst + comparison with the value not yet rounded
    let guarda = |o: usize, v: f64| {
        wr(o, v);
        // fcomp + test ah,1: NaN counts as less (C0 set), as in the original
        if !(v >= read_f64(rdata::F64_0)) {
            zera(o);
        }
    };
    let pow = |o: usize, threshold: f64, e: f64| wr(o, game_pow((read_f32(this.addr() + o) as f64) - threshold, e) + threshold);
    let jx = |l: i32| *((engine().addr() as isize + (engine::SIDE0_MANAGER as isize) + 208 * l as isize) as *const usize);
    let of_bench = || {
        // the side’s manager (+0x904d) and his person, when the club is not human
        if exe::human_manager_is_human_club(club_side(), 0, (1) as u32, (0) as u32, 0) != 0 {
            return 0;
        }
        let x = jx(this.side() as i32);
        if x == 0 { 0 } else { *((x + staff::NON_PLAYER) as *const usize) }
    };
    let par_880 = || ta() & 0x880 != 0 && tb() & 0x880 != 0;
    let form_b20 = || exe::cm3_match_engine_side_has_no_wide_defenders(engine(), (this.side() == 0) as u8) != 0 && par_880() && (ta() & 0x60 != 0 || tb() & 0x60 != 0);
    let form_af0 = || exe::cm3_match_engine_side_has_no_wide_midfield_or_attack(engine(), this.side() as u8) != 0 && (ta() & 0x78 != 0 || tb() & 0x78 != 0);
    let a_20_0c = || ta() & 0x20 != 0 && ta() & 0xc != 0;
    let fb = |o: usize| (read_i8(sheet().addr() + o) as i32) as f64;
    let l12f = l12;

    // +0x7d
    let e1e = if l12f > 36 { fb(player_sheet::ANTICIPATION) * read_f64(rdata::F64_0_75) } else { fb(player_sheet::ANTICIPATION) };
    let l4c = l14 as f64 * read_f64(rdata::F64_0_8);
    wr(match_player::ANTICIPATION, ((e1e + e1e) + w3() - l4c) * read_f64(rdata::F64_0_1));
    let pj = of_bench();
    if pj != 0 {
        let k = exe::non_player_attribute_rating(pj, read_i8(pj + non_player::TACTICS)) as i8 as i32 - 13;
        wr(match_player::ANTICIPATION, k as f64 * read_f64(rdata::F64_0_1) + (this.anticipation() as f64));
    } else {
        wr(match_player::ANTICIPATION, (this.anticipation() as f64) + read_f64(rdata::F64_0_225));
    }
    if !((this.anticipation() as f64) >= read_f64(rdata::F64_0)) {
        zera(match_player::ANTICIPATION);
    }
    if a_20_0c() {
        wr(match_player::ANTICIPATION, (this.anticipation() as f64) * read_f64(rdata::F64_0_95));
    }
    wr(match_player::ANTICIPATION, (this.anticipation() as f64) * read_f64(rdata::F64_0_5) + read_f64(rdata::F64_5));
    // +0x8d
    let l3c = l14 as f64 * read_f64(rdata::F64_0_6);
    wr(match_player::CROSSING, (fb(player_sheet::CROSSING) + fb(player_sheet::CROSSING) + w3() - l3c) * read_f64(rdata::F64_0_1));
    if form_b20() {
        wr(match_player::CROSSING, (this.crossing() as f64) * read_f64(rdata::F64_1_025));
    }
    if !((this.crossing() as f64) >= read_f64(rdata::F64_0)) {
        zera(match_player::CROSSING);
    }
    if (this.crossing() as f64) > read_f64(rdata::F64_16) && maior150 {
        pow(match_player::CROSSING, read_f64(rdata::F64_16), read_f64(rdata::F64_1_25));
    }
    // +0x91, +0x95, +0x99
    guarda(0x91, (fb(player_sheet::DECISIONS) + fb(player_sheet::DECISIONS) + w3() - l14 as f64) * read_f64(rdata::F64_0_1));
    let l54 = l14 as f64 * read_f64(rdata::F64_0_35);
    wr(match_player::DRIBBLING, (fb(player_sheet::DRIBBLING) + fb(player_sheet::DRIBBLING) + w3() - l54) * read_f64(rdata::F64_0_1));
    if a_20_0c() {
        wr(match_player::DRIBBLING, (this.dribbling() as f64) * read_f64(rdata::F64_0_95));
    }
    if !((this.dribbling() as f64) >= read_f64(rdata::F64_0)) {
        zera(match_player::DRIBBLING);
    }
    let l44 = l14 as f64 * read_f64(rdata::F64_0_67);
    guarda(0x99, (fb(player_sheet::FINISHING) + fb(player_sheet::FINISHING) + w3() - l44) * read_f64(rdata::F64_0_1));
    if par_880() {
        wr(match_player::FINISHING, (this.finishing() as f64) * read_f64(rdata::F64_0_92));
    }
    if a_20_0c() {
        wr(match_player::FINISHING, (this.finishing() as f64) * read_f64(rdata::F64_0_95));
    }
    if (this.finishing() as f64) > read_f64(rdata::F64_16) && maior150 && exe::database_is_national_team(this.club()) == 0 {
        pow(match_player::FINISHING, read_f64(rdata::F64_16), read_f64(rdata::F64_1_25));
    }
    // +0xa5, +0xa9, +0xb1, +0xb5
    guarda(0xa5, (fb(player_sheet::HANDLING) + fb(player_sheet::HANDLING) + w3() - l14 as f64) * read_f64(rdata::F64_0_1));
    guarda(0xa9, (fb(player_sheet::HEADING) + fb(player_sheet::HEADING) + w3() - l3c) * read_f64(rdata::F64_0_1));
    if (this.heading() as f64) > read_f64(rdata::F64_18) && maior150 {
        pow(match_player::HEADING, read_f64(rdata::F64_18), read_f64(rdata::F64_1_2));
    }
    guarda(0xb1, (fb(player_sheet::LONG_SHOTS) + fb(player_sheet::LONG_SHOTS) + w3() - l14 as f64) * read_f64(rdata::F64_0_1));
    let l5c = l14 as f64 * read_f64(rdata::F64_0_5);
    guarda(0xb5, (fb(player_sheet::MARKING) + fb(player_sheet::MARKING) + w3() - l5c) * read_f64(rdata::F64_0_1));
    let t1c = (game_pow(this.marking() as f64 , read_f64(rdata::F64_2_200000048)) * read_f64(rdata::F64_0_05) + read_f64(rdata::F64_1)) as f32;
    wr(match_player::MARKING, t1c as f64);
    if t1c as f64 > read_f64(rdata::F64_16) && maior150 {
        wr(match_player::MARKING, game_pow(t1c as f64 - read_f64(rdata::F64_16), read_f64(rdata::F64_1_2)) + read_f64(rdata::F64_16));
    }
    // L18 by byte +0x33
    let b33 = fb(player_sheet::MOVEMENT);
    l18 = (if l12f > 36 {
        b33 * read_f64(rdata::F64_0_75)
    } else if ta() & 0x40 != 0 {
        b33
    } else if ta() & 0x20 != 0 {
        b33 * read_f64(rdata::F64_0_95)
    } else if ta() & 0x18 != 0 {
        if sheet().defensive_midfielder() == 20 { b33 * read_f64(rdata::F64_0_85) } else { b33 * read_f64(rdata::F64_0_9) }
    } else {
        b33 * read_f64(rdata::F64_0_8)
    }) as f32;
    if par_880() {
        if ta() & 0x30 != 0 {
            l18 = (l18 as f64 * read_f64(rdata::F64_1_04)) as f32;
        } else if ta() & 8 != 0 || tb() & 8 != 0 {
            l18 = (l18 as f64 * read_f64(rdata::F64_1_025)) as f32;
        }
    }
    if form_b20() {
        l18 = (l18 as f64 * read_f64(rdata::F64_1_025)) as f32;
    }
    if form_af0() {
        l18 = (l18 as f64 * read_f64(rdata::F64_0_925)) as f32;
    }
    // +0xb9
    wr(match_player::MOVEMENT, (l18 as f64 + l18 as f64 + w3() - l4c) * read_f64(rdata::F64_0_1));
    let pj = of_bench();
    if pj != 0 {
        let m = ((read_i8(pj + non_player::ATTACKING) as i32) as f64 * (read_f32(rdata::F32_0_01999999955) as f64) + (read_f32(rdata::F32_0_1000000015) as f64)) as f32;
        let k = exe::non_player_attribute_rating(pj, read_i8(pj + non_player::TACTICS)) as i8 as i32 - 13;
        wr(match_player::MOVEMENT, k as f64 * m as f64 + (this.movement() as f64));
    } else {
        wr(match_player::MOVEMENT, (this.movement() as f64) + read_f64(rdata::F64_0_125));
    }
    guarda(0xb9, (this.movement() as f64) * (read_f32(rdata::F32_0_6499999762) as f64) + (read_f32(rdata::F32_7) as f64));
    // +0xbd, +0xc5, +0xc9
    guarda(0xbd, (fb(player_sheet::ONE_ON_ONES) + fb(player_sheet::ONE_ON_ONES) + w3() - l14 as f64) * read_f64(rdata::F64_0_1));
    guarda(0xc5, (w3() + (fb(player_sheet::PASSING) + fb(player_sheet::PASSING)) - l54) * read_f64(rdata::F64_0_1));
    if form_b20() {
        wr(match_player::PASSING, (this.passing() as f64) * read_f64(rdata::F64_1_0125));
    }
    if (this.passing() as f64) > read_f64(rdata::F64_18) && maior150 {
        pow(match_player::PASSING, read_f64(rdata::F64_18), read_f64(rdata::F64_1_25));
    }
    guarda(0xc9, (fb(player_sheet::PENALTIES) + fb(player_sheet::PENALTIES) + w3() - l5c) * read_f64(rdata::F64_0_1));
    // L1c by byte +0x39
    let b39 = fb(player_sheet::POSITIONING);
    l1c = (if l12f > 36 { b39 * read_f64(rdata::F64_0_75) } else { b39 }) as f32;
    if par_880() {
        if ta() & 4 != 0 {
            l1c = (l1c as f64 * read_f64(rdata::F64_1_04)) as f32;
        } else if ta() & 8 != 0 {
            l1c = (l1c as f64 * read_f64(rdata::F64_1_0325)) as f32;
        } else if ta() & 0x10 != 0 || tb() & 0xc != 0 {
            // the original routine uses L18 here
            l1c = (l18 as f64 * read_f64(rdata::F64_1_025)) as f32;
        }
    }
    if ta() == 1 {
        if l12f < 21 || (sheet().world_reputation() as i32) < 3750 {
            l1c = (l1c as f64 * read_f64(rdata::F64_0_925)) as f32;
        } else if l12f < 23 {
            l1c = (l1c as f64 * read_f64(rdata::F64_0_975)) as f32;
        }
    }
    if (ta() & 4 != 0 || tb() & 4 != 0) && tb() != ta() {
        let pos = |x: u16| -> i32 {
            if x & 1 != 0 {
                0
            } else if x & 4 != 0 {
                1
            } else if x & 8 != 0 {
                2
            } else if x & 0x10 != 0 {
                3
            } else if x & 0x20 != 0 {
                4
            } else if x & 0x40 != 0 {
                5
            } else {
                3
            }
        };
        let d = (pos(ta()) - pos(tb())).abs();
        l1c = (l1c as f64 * if d as i8 > 1 { read_f64(rdata::F64_0_875) } else { read_f64(rdata::F64_0_95) }) as f32;
    }
    // +0xcd
    wr(match_player::POSITIONING, (l1c as f64 + l1c as f64 + w3() - l3c + l28 as f64) * read_f64(rdata::F64_0_1));
    let pj = of_bench();
    if pj != 0 {
        l28 = ((read_f32(rdata::F32_0_5) as f64) - (read_i8(pj + non_player::ATTACKING) as i32) as f64 * (read_f32(rdata::F32_0_01999999955) as f64)) as f32;
        let k = exe::non_player_attribute_rating(pj, read_i8(pj + non_player::TACTICS)) as i8 as i32 - 13;
        wr(match_player::POSITIONING, k as f64 * l28 as f64 + (this.positioning() as f64));
    } else {
        wr(match_player::POSITIONING, (this.positioning() as f64) + read_f64(rdata::F64_0_125));
    }
    guarda(0xcd, game_pow(this.positioning() as f64 , read_f64(rdata::F64_2_200000048)) * read_f64(rdata::F64_0_05) + read_f64(rdata::F64_1));
    if (this.positioning() as f64) > read_f64(rdata::F64_16) && maior150 && ta() != 1 {
        pow(match_player::POSITIONING, read_f64(rdata::F64_16), read_f64(rdata::F64_1_2));
    }
    // L28 by byte +0x3a; +0xd1, +0xdd, +0xe9
    let b3a = fb(player_sheet::REFLEXES);
    l28 = (if l12f > 39 { b3a * read_f64(rdata::F64_0_8) } else if l12f > 37 { b3a * read_f64(rdata::F64_0_9) } else { b3a }) as f32;
    guarda(0xd1, (l28 as f64 + l28 as f64 + w3() - l14 as f64) * read_f64(rdata::F64_0_1));
    guarda(0xdd, (fb(player_sheet::TACKLING) + fb(player_sheet::TACKLING) + w3() - l44) * read_f64(rdata::F64_0_1));
    guarda(0xe9, (fb(player_sheet::THROW_INS) + fb(player_sheet::THROW_INS) + w3()) * read_f64(rdata::F64_0_1));
    // L28 by byte +0x43 (and word +5); +0xf1
    let b43 = sheet().vision() as i32;
    if b43 > 10 {
        let w5 = read_i16(sheet().addr() + 5) as i32;
        if w5 < 80 {
            l28 = ((b43 - 10) as f64 * read_f64(rdata::F64_0_75) + read_f64(rdata::F64_10)) as f32;
        } else {
            // fix (DEFEITOS_DO_ORIGINAL 0x6ec010): from CA 125 the original skips this (jge 0x6eda39) and keeps the
            // previous attribute's value; the 125+ player gets the 80..124 formula, as the community's "Unlock your
            // creativity" patch does
            if w5 >= 125 {
                fixed!("0x6ec010", "CA {} creativity from vision {} (the original would keep {})", w5, b43, l28);
            }
            l28 = ((b43 - 10) as f64 * read_f64(rdata::F64_0_85) + read_f64(rdata::F64_10)) as f32;
        }
    } else {
        l28 = b43 as f32;
    }
    let x = if form_af0() { l28 as f64 * read_f64(rdata::F64_0_925) } else { l28 as f64 };
    guarda(0xf1, (x + x + w3() - l44) * read_f64(rdata::F64_0_1));
    if (this.vision() as f64) > read_f64(rdata::F64_17) && maior150 {
        pow(match_player::VISION, read_f64(rdata::F64_17), read_f64(rdata::F64_1_2));
    }
    // +0x71 and the like (record bytes), limited by the engine type (+1: 1, 8, 32)
    let m1 = read_i8(engine().addr() + 1) as i32;
    let s = sheet().work_rate().wrapping_add(sheet().strength());
    let mut cl = sheet().acceleration();
    if m1 == 1 || m1 == 8 || m1 == 32 {
        if s == 40 {
            if cl == 20 {
                cl = 19;
            }
        } else if s > 30 {
            cl = cl.min(18);
        } else if s > 25 {
            cl = cl.min(17);
        } else if s < 15 {
            cl = cl.min(16);
        } else {
            cl = cl.min(15);
        }
    }
    let v71 = cl as f64 * read_f64(rdata::F64_0_6666666667) + read_f64(rdata::F64_0_200000003);
    wr(match_player::ACCELERATION, v71);
    if v71 > read_f64(rdata::F64_12) {
        wr(match_player::ACCELERATION, game_pow(v71 as f32 as f64 - read_f64(rdata::F64_12), read_f64(rdata::F64_1_25)) + read_f64(rdata::F64_12));
    }
    let b1d = fb(player_sheet::AGILITY);
    let v1d = if l12f > 39 { b1d * read_f64(rdata::F64_0_8) } else if l12f > 37 { b1d * read_f64(rdata::F64_0_9) } else { b1d };
    wr(match_player::AGILITY, v1d * read_f64(rdata::F64_0_5) + read_f64(rdata::F64_0_200000003));
    wr(match_player::AGGRESSION, fb(player_sheet::AGGRESSION) * read_f64(rdata::F64_0_5));
    wr(match_player::BALANCE, fb(player_sheet::BALANCE) * read_f64(rdata::F64_0_5) + read_f64(rdata::F64_0_200000003));
    wr(match_player::BRAVERY, fb(player_sheet::BRAVERY) * read_f64(rdata::F64_0_5) + read_f64(rdata::F64_0_200000003));
    wr(match_player::CORNERS, fb(player_sheet::CORNERS) * read_f64(rdata::F64_0_5) + read_f64(rdata::F64_0_200000003));
    let b28 = fb(player_sheet::FLAIR);
    let v28 = if l12f > 36 { b28 * read_f64(rdata::F64_0_5) } else if l12f > 34 { b28 * read_f64(rdata::F64_0_75) } else { b28 };
    wr(match_player::FLAIR, v28 - l14 as f64 * (read_f32(rdata::F32_0_1000000015_AT_96AFC4) as f64));
    wr(match_player::FREE_KICKS, fb(player_sheet::FREE_KICKS) * read_f64(rdata::F64_0_5714285714) + read_f64(rdata::F64_0_200000003));
    wr(match_player::JUMPING, fb(player_sheet::JUMPING) - l14 as f64 * (read_f32(rdata::F32_0_03333333507) as f64));
    let mut al = sheet().player_pace();
    if m1 == 32 {
        if s == 40 {
            if al == 20 {
                al = 19;
            }
        } else if s > 35 {
            al = al.min(18);
        } else if s > 30 {
            al = al.min(17);
        } else if s < 20 {
            al = al.min(16);
        } else {
            al = al.min(14);
        }
    } else if m1 == 1 || m1 == 8 {
        if s == 40 {
            if al == 20 {
                al = 19;
            }
        } else if s > 30 {
            al = al.min(18);
        } else if s > 25 {
            al = al.min(17);
        } else if s < 15 {
            al = al.min(16);
        } else {
            al = al.min(15);
        }
    }
    let vc1 = al as f64 * read_f64(rdata::F64_0_6666666667) + read_f64(rdata::F64_0_200000003);
    wr(match_player::PACE, vc1);
    if vc1 > read_f64(rdata::F64_12) {
        wr(match_player::PACE, game_pow(vc1 as f32 as f64 - (read_f32(rdata::F32_12) as f64), read_f64(rdata::F64_1_25)) + read_f64(rdata::F64_12));
    }
    wr(match_player::STRENGTH, fb(player_sheet::STRENGTH) * read_f64(rdata::F64_0_5) + read_f64(rdata::F64_0_200000003));
    let sum_3c = if l12f > 38 {
        read_f64(rdata::F64_2_25)
    } else if l12f > 35 {
        read_f64(rdata::F64_4_75)
    } else if l12f > 33 {
        read_f64(rdata::F64_5_75)
    } else if l12f < 20 {
        read_f64(rdata::F64_6_75)
    } else if l12f < 24 {
        read_f64(rdata::F64_7_25)
    } else if l12f < 30 {
        read_f64(rdata::F64_7_5)
    } else {
        read_f64(rdata::F64_7)
    };
    wr(match_player::STAMINA_ATTRIBUTE, fb(player_sheet::STAMINA) * read_f64(rdata::F64_0_65) + sum_3c);
    match m1 {
        1 => wr(match_player::STAMINA_ATTRIBUTE, (this.stamina_attribute() as f64) - read_f64(rdata::F64_0_5)),
        8 => wr(match_player::STAMINA_ATTRIBUTE, (this.stamina_attribute() as f64) - read_f64(rdata::F64_0_75)),
        32 => wr(match_player::STAMINA_ATTRIBUTE, (this.stamina_attribute() as f64) - read_f64(rdata::F64_0_25)),
        _ => {}
    }
    let t = *((engine().addr() + engine::MATCH) as *const usize);
    if l12f < 32 && t != 0 {
        let c1c = Club(*((t + fixture::HOME_CLUB) as *const usize));
        if !c1c.is_null() {
            let c57 = c1c.division();
            if !c57.is_null() && *((t + fixture::COMPETITION) as *const usize) == c57.addr() {
                let ax = c57.reputation() as i32;
                if ax < 5 {
                    wr(match_player::STAMINA_ATTRIBUTE, (this.stamina_attribute() as f64) + read_f64(rdata::F64_1_25));
                } else if ax < 9 {
                    wr(match_player::STAMINA_ATTRIBUTE, (this.stamina_attribute() as f64) + read_f64(rdata::F64_1));
                }
            }
        }
    }
    wr(match_player::TEAMWORK, fb(player_sheet::TEAMWORK));
    let mut a40 = sheet().technique();
    match m1 {
        1 => a40 = if a40 == 20 { 19 } else { a40.min(18) },
        8 => a40 = a40.min(17),
        32 => a40 = a40.min(15),
        _ => {}
    }
    wr(match_player::TECHNIQUE, a40 as f64);
    wr(match_player::VERSATILITY, fb(player_sheet::VERSATILITY));
    if ta() != 1 && t != 0 {
        let t14 = *((t + fixture::COMPETITION) as *const usize);
        if t14 != 0 && *(t14 as *const u32) == *(KEY_CLUB_COMP_AMERICAN_MAJOR_LEAGUE as *const u32) {
            let pn = *((person().addr() + staff::NATION) as *const usize);
            if pn != 0 {
                let id = *(pn as *const u32);
                let g = |a: usize| *(a as *const u32);
                // the original only spares the nation equal to the three globals at the same time
                if !(id == g(KEY_NATION_UNITED_STATES) && id == g(KEY_NATION_CANADA) && id == g(KEY_NATION_MEXICO)) {
                    wr(match_player::WORK_RATE, (this.work_rate() as f64) * (read_f32(rdata::F32_0_8999999762) as f64));
                }
            }
            wr(match_player::FLAIR, (this.flair() as f64) * (read_f32(rdata::F32_0_9250000119) as f64));
            wr(match_player::VISION, (this.vision() as f64) * (read_f32(rdata::F32_0_9250000119) as f64));
            wr(match_player::MOVEMENT, (this.movement() as f64) * (read_f32(rdata::F32_0_8999999762) as f64));
        }
    }
    if ta() != 1 {
        let fi = sheet();
        if fi.goalkeeper() == 20 && fi.defender() < 10 && fi.defensive_midfielder() < 10 && fi.midfielder() < 15 && fi.attacking_midfielder() < 10 && fi.attacker() < 10 {
            for (o, c) in [(0x9d, 0x96d424), (0xf1, 0x96d22c), (0x95, 0x96d22c), (0x91, 0x96d22c), (0x7d, 0x96d22c), (0xad, 0x96d364), (0xa9, 0x96d248), (0xcd, 0x968f18), (0xc5, 0x968f18), (0xdd, 0x96d248), (0xb9, 0x96d248)] {
                wr(o, (read_f32(this.addr() + o) as f64) * f(c));
            }
        }
    }
    // +0xf5
    let b44 = fb(player_sheet::WORK_RATE);
    let v44 = if l12f < 36 { b44 } else { b44 * read_f64(rdata::F64_0_75) };
    let h = ((person().professionalism() as i32) / 2 + 10) as f64;
    wr(match_player::WORK_RATE, (this.frustration() as f64 + v44) - l14 as f64 / h + l24 as f64 * read_f64(rdata::F64_0_5));
    let p = person();
    if !p.is_null() && *(p.addr() as *const i32) >= n_persons() {
        return;
    }
    let mul = |o: usize, c: usize| wr(o, (read_f32(this.addr() + o) as f64) * f(c));
    if tabela79(*(p.addr() as *const i32)) > 8 && (p.professionalism() as i32) < 15 {
        for (o, c) in [(0x7d, 0x96b014), (0xf5, 0x96b014), (0xf1, 0x96a32c), (0x9d, 0x96a32c), (0x95, 0x96a32c), (0xc1, 0x96b014)] {
            mul(o, c);
        }
    }
    if l2c != 0 {
        let c = l2c;
        let c45 = || core::ptr::read_unaligned((c + contract::GRIEVANCES) as *const u32);
        if c45() & 0x40000 != 0 && (p.pressure() as i32) + l12f < random(50) {
            for (o, k) in [(0xf5, 0x96b014), (0x9d, 0x96a32c), (0xf1, 0x96a32c), (0x95, 0x96b014), (0x91, 0x96b014), (0xc1, 0x96b014)] {
                mul(o, k);
            }
        }
        let pa61 = p.player();
        if !pa61.is_null() && read_i8(c + contract::MORALE) < -25 && pa61.work_rate() < 15 && (p.professionalism() as i32) < 10 && (pa61.current_reputation() as i32) > 3750 && (pa61.current_reputation() as i32) > (read_i16((club_side()) + club::REPUTATION) as i32) + 250 {
            mul(match_player::WORK_RATE, 0x96b014);
            mul(match_player::ANTICIPATION, 0x96a32c);
            if read_i8(c + contract::MORALE) < -75 {
                for (o, k) in [(0xf1, 0x96a32c), (0x9d, 0x96a32c), (0x95, 0x96b014), (0x99, 0x96a32c), (0xc1, 0x96b014)] {
                    mul(o, k);
                }
            }
        }
        if read_i8(c + contract::GRIEVANCES) as u8 & 0x17 != 0 {
            if (p.professionalism() as i32) > 15 && (p.ambition() as i32) > 15 {
                mul(match_player::WORK_RATE, 0x96a33c);
            } else if (p.professionalism() as i32) < 5 {
                mul(match_player::WORK_RATE, 0x96a32c);
            }
        }
        if c45() & 0x2088 != 0 {
            let w0b = p.player().current_reputation() as i32;
            if (w0b > 4250 && (p.professionalism() as i32) < 10) || (p.professionalism() as i32) < 5 {
                mul(match_player::WORK_RATE, 0x96a32c);
            }
        }
        if c45() & 0x38da00 != 0 {
            if (p.professionalism() as i32) == 1 {
                mul(match_player::WORK_RATE, 0x96d38c);
            } else if (p.professionalism() as i32) < 6 {
                mul(match_player::WORK_RATE, 0x96b014);
            }
        }
        let fraco = || (p.pressure() as i32) < 5 && (p.professionalism() as i32) < 6 && (p.temperament() as i32) < 10 && (p.player().world_reputation() as i32) > 5250;
        let strong = [(0xf5, 0x96d38c), (0x9d, 0x96a32c), (0xf1, 0x96a32c), (0x95, 0x96a32c), (0x91, 0x96d38c), (0xc1, 0x96a32c)];
        let sorte = [(0xf5, 0x96b014), (0x91, 0x96b014), (0x9d, 0x96a32c), (0xf1, 0x96a32c), (0x95, 0x96a32c), (0xc1, 0x96b014)];
        if c45() & 0x20000 != 0 {
            if fraco() {
                for (o, k) in strong {
                    mul(o, k);
                }
            } else if (p.pressure() as i32) < random(20) {
                for (o, k) in sorte {
                    mul(o, k);
                }
            }
        }
        if read_i8(c + contract::GRIEVANCES) as u8 & 0x40 != 0 {
            if fraco() {
                for (o, k) in strong {
                    mul(o, k);
                }
            } else if (p.pressure() as i32) < random(25) {
                for (o, k) in sorte {
                    mul(o, k);
                }
            }
        }
    }
    // the person’s preferences (clubs of the opponent and of his own side, managers, designated)
    let t = *((engine().addr() + engine::MATCH) as *const usize);
    if read_i8(t + fixture::HOME_SIDE_MARK) == 0 {
        return;
    }
    let minus = |o: usize, k: i32, c: usize| wr(o, (read_f32(this.addr() + o) as f64) - k as f64 * f(c));
    let club_other = || {
        let t = *((engine().addr() + engine::MATCH) as *const usize);
        *((t + if this.side() == 0 { 0x20 } else { 0x1c }) as *const usize)
    };
    let k25 = || 25 - (person().professionalism() as i32);
    let k50 = || 50 - (person().professionalism() as i32) - (person().loyalty() as i32);
    if exe::staff_dislikes_club(person(), club_other()) != 0 {
        wr(match_player::WORK_RATE, (this.work_rate() as f64) + (read_f32(rdata::F32_5) as f64));
        wr(match_player::AGGRESSION, k25() as f64 * (read_f32(rdata::F32_0_200000003) as f64) + (this.aggression() as f64));
    } else if exe::staff_favours_club(person(), club_other()) != 0 {
        minus(match_player::WORK_RATE, k50(), 0x96afc4);
        minus(match_player::AGGRESSION, k50(), 0x96afc4);
    }
    let other = (this.side() == 0) as i32;
    if exe::staff_is_disliked_by(jx(other), person()) != 0 {
        wr(match_player::WORK_RATE, (this.work_rate() as f64) + (read_f32(rdata::F32_5) as f64));
        wr(match_player::AGGRESSION, k25() as f64 * (read_f32(rdata::F32_0_200000003) as f64) + (this.aggression() as f64));
    } else if exe::staff_is_favoured_by(jx(other), person()) != 0 {
        minus(match_player::WORK_RATE, k50(), 0x96afc4);
        minus(match_player::AGGRESSION, k50(), 0x96afc4);
    }
    if exe::staff_favours_club(person(), club_side()) != 0 {
        wr(match_player::WORK_RATE, (this.work_rate() as f64) + (read_f32(rdata::F32_5) as f64));
    } else if exe::staff_dislikes_club(person(), club_side()) != 0 {
        minus(match_player::WORK_RATE, k25(), 0x96d668);
    }
    let own = this.side() as i32;
    if exe::staff_is_disliked_by(jx(own), person()) != 0 {
        minus(match_player::WORK_RATE, k25(), 0x96d668);
        minus(match_player::TEAMWORK, k25(), 0x96d668);
    } else if exe::staff_is_favoured_by(jx(own), person()) != 0 {
        wr(match_player::WORK_RATE, (this.work_rate() as f64) + (read_f32(rdata::F32_5) as f64));
        wr(match_player::TEAMWORK, (this.teamwork() as f64) + (read_f32(rdata::F32_5) as f64));
    }
    let pd = |m: usize| *((designated(Engine(m)) + match_player::STAFF) as *const usize);
    if exe::staff_is_disliked_by(pd(engine().addr()), person()) != 0 {
        minus(match_player::WORK_RATE, k25(), 0x96d668);
        minus(match_player::TEAMWORK, k25(), 0x96d668);
    } else if exe::staff_is_favoured_by(pd(engine().addr()), person()) != 0 {
        wr(match_player::WORK_RATE, (this.work_rate() as f64) + (read_f32(rdata::F32_5) as f64));
        wr(match_player::TEAMWORK, (this.teamwork() as f64) + (read_f32(rdata::F32_5) as f64));
    }
    // contract history (+0x10 and +0x14 over +0xc matches)
    if l2c != 0 {
        let c = l2c;
        let c0c = *((c + contract::WAGE) as *const i32);
        for (o, tira) in [(0x10usize, true), (0x14, false)] {
            let e = *((c + o) as *const i32);
            if e > -1 && c0c > 0 {
                let r = e as f64 * (read_f32(rdata::F32_40) as f64) / c0c as f64;
                if r > read_f64(rdata::F64_1_01) {
                    let d = k25() as f64 * r * (read_f32(rdata::F32_0_1333333403) as f64);
                    wr(match_player::TEAMWORK, if tira { (this.teamwork() as f64) - d } else { d + (this.teamwork() as f64) });
                }
            }
        }
    }
}

/// n = contract level (`exe::database_get_contract_rating_modifier`); form = (word `.world_reputation()` of the record
/// − club word `club::REPUTATION`) × 0.002 + 1.5, clamped to −4..4; c = contract byte `.morale()`
/// (`exe::contract_manager_get_contract_for_club`) / 75 + 0.5, adjusted by type (`.squad_status()` >> 4: −10, +2.5, +2,
/// −3, −15, −20, −50); x = byte `.int_apps()` × 75 for a national side, otherwise days alive (`exe::date_days_since`);
/// y = 1 + (x − 1000) × 0.000125 above 1000. Rating = byte `.leadership()` × y − (n² + 5) × 0.1 + form + c + 0.5,
/// truncated
/// Original: `player_rating` (0x6ebd70, match_pl.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn player_rating(this: usize) -> i32 {
    let this = MatchPlayer(this);
    let club = || {
        let t = this.engine().r#match();
        read_usize(t + if this.side() == 0 { 0x1c } else { 0x20 })
    };
    let person = this.staff();
    let sheet = this.player();
    let n = exe::database_get_contract_rating_modifier(person, club()) as f64;
    let mut form = (sheet.world_reputation() as i32 - read_i16(club() + club::REPUTATION) as i32) as f64 * 0.002 + 1.5;
    if form < -4.0 {
        form = -4.0;
    } else if form > 4.0 {
        form = 4.0;
    }
    let r = Contract(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), person, club()));
    let mut c = 0.0;
    if !r.is_null() {
        c = r.morale() as f64 * 0.013333333333333334 + 0.5;
        c = match (r.squad_status() as i8) as u8 >> 4 {
            0 | 5 => c - 10.0,
            1 => c + 2.5,
            2 => c + 2.0,
            4 => c - 3.0,
            6 => c - 15.0,
            7 => c - 20.0,
            8 => c - 50.0,
            _ => c,
        };
    }
    let x = if exe::database_is_national_team(club()) != 0 {
        (person.int_apps() as i8) as u8 as f64 * 75.0
    } else {
        let read = |o: usize| read_u32(person.addr() + o);
        exe::date_days_since(G_CURRENT_DATE, read(staff::DATE_JOINED_CLUB), read(staff::DATE_JOINED_CLUB_LEAP_YEAR)) as f64
    };
    let y = if x > 1000.0 { (x - 1000.0) * 0.000125 + 1.0 } else { 1.0 };
    let e = sheet.leadership() as f64;
    ftol_x87(e * y - (n * n + 5.0) * 0.1 + form + c + 0.5)
}

/// Match player: a test by physical condition (+0x1a2): code 1 passes if random(110 - condition) < limit; codes 2..5 if
/// random(K / condition^2) < limit with K = 400,000, 2, 4 and 8 million; the limit is 8 when `alvo` is the player
/// stored at +0x1a6, else 1. Other codes: 0. Returns 1/0.
pub(crate) unsafe extern "thiscall" fn condition_test(this: usize, code: i8, target: usize) -> u8 {
    let this = MatchPlayer(this);
    let limit: i32 = if target != 0 && target == this.last_fouled_by() { 8 } else { 1 };
    let c = this.confidence() as f64;
    let v = ftol_x87(game_pow(c, read_f64(rdata::F64_2))) as f64;
    let n = match code {
        1 => 0x6e - ftol_x87(c) as i8 as i32,
        2 => ftol_x87(read_f64(rdata::F64_400000) / v),
        3 => ftol_x87(read_f64(rdata::F64_2000000) / v),
        4 => ftol_x87(read_f64(rdata::F64_4000000) / v),
        5 => ftol_x87(read_f64(rdata::F64_8000000) / v),
        _ => return 0,
    };
    (random(n) < limit) as u8
}

/// Calls the game's CRT pow (0x945ff0, _CIpow) via x87 so the result is bit-identical to the original.
pub(crate) unsafe fn game_pow(base: f64, expoente: f64) -> f64 {
    let mut v = [base, expoente, 0.0];
    core::arch::asm!(
        "fld qword ptr [edi]",
        "fld qword ptr [edi + 8]",
        "call {f}",
        "fstp qword ptr [edi + 16]",
        // edi: a chamada preserva (eax/ecx/edx nao)
        in("edi") v.as_mut_ptr(),
        f = in(reg) 0x945ff0usize,
        clobber_abi("C"),
    );
    v[2]
}

/// Value of the 12 x 9 distance table (0xa15e44) for |dy| and |dx| (each truncated to a byte).
pub(crate) unsafe fn distance_table_cell_yx(dy: i32, dx: i32) -> f32 {
    read_f32((0xa15e44 + 4 * ((dy.abs() as i8 as isize) * 9 + dx.abs() as i8 as isize)) as usize)
}

/// Can the player shoot from his cell (goal centre in view via `exe::match_player_is_cell_in_view`, or in the central six-yard area)?
pub(crate) unsafe fn can_shoot_from_here(j: MatchPlayer) -> bool {
    let (x, y) = (j.cell_x(), j.cell_y());
    let bottom: i8 = if side_of_player(j) == 0 { 0xb } else { 0 };
    if y == bottom && (3..=5).contains(&x) {
        return true;
    }
    exe::match_player_is_cell_in_view(j, 4, bottom, 0, 0.0, 0.0, core::ptr::null_mut()) != 0
}

/// Role word (table_a) of the player via `table_a` on his own engine; None without engine.
pub(crate) unsafe fn player_role_word(j: MatchPlayer) -> Option<u16> {
    call_engine_routine::<u16>(j.addr(), 0x6c38c0)
}

/// MATCH_PLAYER::get_shot_score: chooses the shot type (when `*tipo` < 0) from the situation and attributes, computes
/// the shot value from per-type words (+0x11a + 2 x type), condition, the opposing goalkeeper, angle and distance to
/// goal, stores the quality part at +0x39 and the commentary code in `som`. Returns the value.
pub(crate) unsafe extern "thiscall" fn shot_value(this: usize, kind: *mut i8, sound: *mut u16) -> u16 {
    let j = MatchPlayer(this);
    let w = |o: usize| read_i16(j.addr() + o);
    let q39 = (j.addr() + match_player::SHOT_QUALITY) as *mut u16;
    let minus_mil = |kind: *mut i8, sound: *mut u16| {
        *kind = 0x16;
        *sound = 0x1f81;
        0xfc18u16
    };
    let gk = MatchPlayer(exe::cm3_match_engine_get_goalkeeper(j.engine(), (side_of_player(j) == 0) as i8));
    let mut b13 = 0xfbu8.wrapping_sub(j.moment_vision() as u8).wrapping_mul(2) as i8;
    let mut angle_closed = false;
    let gy = gk.cell_y();
    if gy != 0xb && gy != 0 && player_role_word(gk) == Some(1) {
        b13 = (j.moment_vision() as u8).wrapping_add(5).wrapping_mul(2) as i8;
    }
    let dgk = distance_table_cell_yx(j.cell_y() as i32 - gy as i32, j.cell_x() as i32 - gk.cell_x() as i32);
    if !(dgk >= read_f32(rdata::F32_1)) && player_role_word(gk) == Some(1) {
        b13 = (b13 as u8).wrapping_sub(j.moment_vision() as u8) as i8;
    }
    let (x, y) = (j.cell_x() as i32, j.cell_y() as i32);
    let dist = if side_of_player(j) == 0 { distance_table_cell_yx(y - 0xb, x - 4) } else { distance_table_cell_yx(y, x - 4) } as f64;
    if *kind == 0x33 {
        *sound = 0x1f7f;
        return (random(w(match_player::MOVE_SKILL + 0x66) as i32 * 5) + 0x96) as u16;
    }
    // choice of type
    'escolha: {
        if *kind == 0x35 {
            break 'escolha;
        }
        if w(match_player::ACTION) == 0x3b {
            *kind = 0x39;
            break 'escolha;
        }
        let engine = j.engine();
        if can_shoot_from_here(j) && engine.ball_height() < 3 {
            let r = random(3);
            let l = side_of_player(j);
            let reach = j.moment_vision() as i32 > r
                || (l == 0 && j.cell_y() > gk.cell_y())
                || (l == 1 && j.cell_y() < gk.cell_y());
            if reach {
                let in_the_box = {
                    let (x, y) = (j.cell_x(), j.cell_y());
                    let area = if l == 0 { 10..=11 } else { 0..=1 };
                    (2..=6).contains(&x) && area.contains(&y)
                };
                let cobertura = if gk.busy() > 1 && in_the_box {
                    true
                } else if player_role_word(gk) != Some(1) {
                    true
                } else {
                    let (gy, gx) = (gk.cell_y() as i32, gk.cell_x() as i32);
                    let t1 = if side_of_player(gk) == 1 { distance_table_cell_yx(gy - 0xb, gx - 4) } else { distance_table_cell_yx(gy, gx - 4) };
                    // goalkeeper far from his own goal (>= 2) and from the attacker (>= 1): direct cover;
                    // otherwise, random(0x29) against random(2000) and distance to goal < 1.5
                    let longe_da_meta = t1 as f64 >= read_f64(rdata::F64_2);
                    let direta = longe_da_meta && {
                        let t2 = distance_table_cell_yx(gy - j.cell_y() as i32, gx - j.cell_x() as i32);
                        t2 as f64 >= read_f64(rdata::F64_1)
                    };
                    direta || {
                        let r1 = random(w(match_player::SPACE_ON_BALL) as i32);
                        r1 > random(0x7d0) && !(dist >= read_f64(rdata::F64_1_5))
                    }
                };
                if cobertura {
                    *kind = 0x3a;
                    break 'escolha;
                }
            }
        }
        if *kind > -1 {
            break 'escolha;
        }
        let greater = |v: &mut i16, r: i32, t: i8, kind: *mut i8| {
            if r as i16 > *v {
                *v = r as i16;
                *kind = t;
            }
        };
        match engine.ball_height() {
            0 => {
                if !can_shoot_from_here(j) {
                    return minus_mil(kind, sound);
                }
                let mut v = random(w(match_player::MOVE_SKILL + 0x2c) as i32) as i16;
                *kind = 0x16;
                greater(&mut v, random(w(match_player::MOVE_SKILL + 0x34) as i32 + 20 * b13 as i32), 0x1a, kind);
                if dist >= read_f64(rdata::F64_1_5) {
                    greater(&mut v, random(w(match_player::MOVE_SKILL + 0x38) as i32), 0x1c, kind);
                }
                let a = random(0x1f4);
                let b = random(0x96);
                greater(&mut v, random(w(match_player::MOVE_SKILL + 0x3a) as i32 - a + b), 0x1d, kind);
                if random(w(match_player::MOVE_SKILL + 0x2e) as i32) as i16 > v {
                    *kind = 0x17;
                }
            }
            1 => {
                if !can_shoot_from_here(j) {
                    return minus_mil(kind, sound);
                }
                let mut v = random(w(match_player::MOVE_SKILL + 0x36) as i32 + 22 * b13 as i32) as i16;
                *kind = 0x1b;
                let a = random(0x1f4);
                let b = random(0x96);
                greater(&mut v, random(w(match_player::MOVE_SKILL + 0x3a) as i32 - a + b), 0x1d, kind);
                greater(&mut v, random(w(match_player::MOVE_SKILL + 0x2c) as i32), 0x16, kind);
                if random(w(match_player::MOVE_SKILL + 0x32) as i32) as i16 > v {
                    *kind = 0x19;
                }
            }
            2 | 3 => {
                if !can_shoot_from_here(j) {
                    if j.engine().ball_height() != 3 {
                        return minus_mil(kind, sound);
                    }
                    *kind = 5;
                    break 'escolha;
                }
                let v = random(w(match_player::MOVE_SKILL + 0x36) as i32 + 22 * b13 as i32) as i16;
                *kind = 0x1b;
                if random(w(match_player::MOVE_SKILL + 0x30) as i32) as i16 > v {
                    *kind = 0x18;
                }
            }
            4 => {
                *kind = if can_shoot_from_here(j) { 3 } else { 5 };
            }
            _ => return minus_mil(kind, sound),
        }
    }
    // valor
    let t = *kind;
    let mut e: i32;
    let match_condition = || {
        let q = ftol_x87(j.stamina() as f64) as i16 as i32;
        let c = 10000 - q;
        random(c.wrapping_mul(c) / 50000)
    };
    if t == -1 {
        // unknown kind: the original shows an error first
        e = random(0x32);
        *q39 = 0;
    } else if t == 0x3a {
        let r0 = match_condition() as i16 as i32;
        let rr = r0 / 5;
        let r1 = random(rr);
        let base = w(match_player::SPACE_ON_BALL) as i32 / 2 - r1;
        let r2 = random(w(match_player::BALL_CONTROL) as i32 / 5);
        *q39 = (base + r2 + 0xd2) as u16;
        let mut v = j.move_skill(t as usize) as u16;
        v = v.wrapping_add((w(match_player::BALL_CONTROL) as i32 / 5) as u16).wrapping_sub(rr as u16).wrapping_add(w(match_player::SPACE_ON_BALL) as u16);
        let a = random(10);
        let b = random(10);
        e = v as i32 + (a - b);
    } else {
        let r0 = match_condition();
        if *kind == 0x35 {
            *q39 = 0;
        } else {
            *q39 = ((w(match_player::SPACE_ON_BALL) as i32 / 2) as u16).wrapping_add(w(match_player::BALL_CONTROL) as u16).wrapping_sub(r0 as u16);
        }
        let t = *kind;
        let mut bp = j.move_skill(t as isize as usize) as u16;
        bp = bp.wrapping_sub(random(r0 as i16 as i32) as u16);
        bp = bp.wrapping_add(random(w(match_player::BALL_CONTROL) as i32) as u16);
        let engine = j.engine();
        let c = engine.ball_height();
        let atributos = |bp: &mut u16| {
            for o in [0x79, 0x81, 0xe5] {
                let a = read_f32(j.addr() + o);
                if !(a >= read_f32(rdata::F32_15)) {
                    let v = ftol_x87(a as f64 * read_f32(rdata::F32_667) as f64 - read_f32(rdata::F32_10000) as f64);
                    *bp = bp.wrapping_add(random(v) as u16);
                }
            }
        };
        if t == 5 && c == 4 {
            *q39 = (*q39).wrapping_add(0xfed4);
            atributos(&mut bp);
            bp = bp.wrapping_add((j.moment_flair() as i16 as u16).wrapping_mul(30)).wrapping_sub(400);
        } else if t == 5 && c == 3 {
            *q39 = (*q39).wrapping_add(0xff06);
            atributos(&mut bp);
            bp = bp.wrapping_add((j.moment_flair() as i16 as u16).wrapping_sub(15).wrapping_mul(20));
        } else if t == 0x39 {
            let v = (read_f64(rdata::F64_200) - j.agility() as f64 * read_f64(rdata::F64_7_5)) * (3 - c as i32) as f64;
            let r = random(ftol_x87(v));
            bp = bp.wrapping_sub(r as u16);
            *q39 = (*q39).wrapping_sub(r as u16);
        } else if c == 3 {
            let r = random(0x190);
            bp = bp.wrapping_sub(r as u16);
            *q39 = (*q39).wrapping_sub(r as u16);
        }
        let r1 = random(w(match_player::SPACE_ON_BALL) as i32);
        e = r1 + random(bp as i16 as i32);
    }
    // angle (outside the central columns)
    let x = j.cell_x();
    if !(3..=5).contains(&x) {
        let l = side_of_player(j);
        let mut a = if l == 0 {
            (12 - j.cell_y() as i32) as f64 / ((4 - x as i32) as f64).abs()
        } else if l == 1 {
            (j.cell_y() as i32 + 1) as f64 / ((4 - x as i32) as f64).abs()
        } else {
            read_f32(rdata::F32_0) as f64
        };
        a *= a;
        if a < read_f64(rdata::F64_0_3) {
            angle_closed = true;
        }
        a = read_f32(rdata::F32_740) as f64 - a * read_f32(rdata::F32_2160) as f64;
        let minimum = read_f32(rdata::F32_25) as f64;
        if minimum > a {
            a = minimum;
        }
        let mut k = ftol_x87(a) as u16;
        if *kind == 0x3a {
            k = (k as i16 as i32 / 3) as u16;
        }
        let e5 = j.technique() as f64;
        let f = if !(e5 >= 1.0) { 1.0 } else { e5 };
        let m = k as i16 as i32;
        e -= random(ftol_x87(m as f64 * read_f64(rdata::F64_5) / f));
        *q39 = (*q39).wrapping_add((-(m / 2)) as u16);
    }
    // long shot (outside the area, distance > 2.2): variation by the engine’s wind/pitch
    let mut far = false;
    if dist > read_f64(rdata::F64_2_2) {
        let (x, y) = (j.cell_x(), j.cell_y());
        let area = if side_of_player(j) == 0 { 10..=11 } else { 0..=1 };
        if !((2..=6).contains(&x) && area.contains(&y)) {
            far = true;
            let engine = j.engine();
            if !engine.is_null() {
                match *kind {
                    0x17 | 0x1a | 0x1b | 0x1d => match engine.weather() {
                        2 => {
                            let a = random(5);
                            e += random(2) - a;
                        }
                        3 => {
                            let a = random(10);
                            e += random(5) - a;
                        }
                        4 => {
                            let a = random(15);
                            e += random(10) - a;
                        }
                        _ => {}
                    },
                    0x16 => match read_i8(engine.addr() + 1) {
                        2 => e += random(4),
                        0x20 => {
                            let a = random(5);
                            e += a - random(5);
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }
        }
    }
    if player_role_word(gk) != Some(1) {
        e += random(0x1f4);
        *q39 = (*q39).wrapping_add(0xfa);
    }
    // distancia ao gol
    let t = *kind;
    let x = j.cell_x();
    let canto = (j.cell_y() == 0 || j.cell_y() == 0xb) && (x as i32 - 4).abs() == 1;
    if (t == 3 || t == 0x39) && dist >= read_f64(rdata::F64_1) && !canto {
        let mut v = ftol_x87(game_pow(dist + read_f64(rdata::F64_2), read_f64(rdata::F64_8)) * read_f64(rdata::F64_0_3333333333));
        if v > 0x3a98 {
            v = 0x3a98;
        }
        if (v as i16) < 0 {
            v = 0x3a98;
        }
        if *kind == 0x3a {
            v = (v as i16 as i32) / 8;
        }
        let m = v as i16 as i32;
        e -= random(m);
        *q39 = (*q39).wrapping_add((-(m / 2)) as u16);
    } else if dist == 0.0 {
        e += 0xc8;
        *q39 = (*q39).wrapping_add(0xc8);
    } else if dist == 1.0 {
        e += 0x64;
        *q39 = (*q39).wrapping_add(0x64);
    } else if dist > read_f64(rdata::F64_1_5) {
        let mut c = ftol_x87(game_pow(dist * read_f64(rdata::F64_0_6) + read_f64(rdata::F64_1_5), read_f64(rdata::F64_7)));
        if c > 0x7530 {
            c = 0x7530;
        }
        let (k, mut f) = match *kind {
            0x3a => (c / 20, (j.moment_flair() as f64 + j.long_shots() as f64) * read_f64(rdata::F64_0_025)),
            0x35 => (c / 15, j.free_kicks() as f64 * read_f64(rdata::F64_0_05)),
            _ => (c / 2, (j.moment_flair() as f64 + j.long_shots() as f64) * read_f64(rdata::F64_0_025)),
        };
        f = read_f64(rdata::F64_1) - f;
        if f < read_f64(rdata::F64_0_2) {
            f = read_f64(rdata::F64_0_2);
        }
        *q39 = (*q39).wrapping_add((-(k / 2)) as u16);
        let mut r = ftol_x87(k as f64 * f);
        if r > 0x7530 {
            r = 0x7530;
        }
        e -= random(r);
    }
    // comentario
    let fl = far as u16;
    *sound = match *kind {
        3 => if angle_closed { 0x1fb8 } else { 0x1f92 + 0x18 * fl },
        5 => if angle_closed { 0x1fb7 } else { 0x1f91 + 0x18 * fl },
        0x16 => if angle_closed { 0x1fb0 } else { 0x1f86 + 0x1c * fl },
        0x17 => if angle_closed { 0x1fbb } else { 0x1f99 + 0x14 * fl },
        0x18 => if angle_closed { 0x1fb9 } else { 0x1f93 + 0x18 * fl },
        0x19 => if angle_closed { 0x1fba } else { 0x1f96 + 0x16 * fl },
        0x1a => if angle_closed { 0x1fb1 } else { 0x1f89 + 0x1a * fl },
        0x1b => if angle_closed { 0x1fb3 } else { 0x1f8b + 0x1a * fl },
        0x1c => if angle_closed { 0x1fb5 } else { 0x1f8d + 0x1a * fl },
        0x1d => if angle_closed { 0x1fb6 } else { 0x1f8e + 0x1a * fl },
        0x35 => {
            if angle_closed {
                0x1fbd
            } else if far {
                0x1faf
            } else if random(3) != 0 {
                0x1fbe
            } else {
                0x21bd
            }
        }
        0x39 => if angle_closed { 0x1fbc } else { 0x1f9c + 0x12 * fl },
        0x3a => 0x1f9d,
        _ => 0x1f81,
    };
    e as u16
}

/// Role bits word of the player from the engine via FN_CM3_MATCH_ENGINE_GET_PLAYER_POSITION (0 without engine).
pub(crate) unsafe fn engine_player_role(engine: usize, j: MatchPlayer) -> u16 {
    if engine == 0 {
        return 0;
    }
    exe::cm3_match_engine_get_player_position(engine, j)
}

/// Calls a thiscall(player) -> u8 routine at the given game address.
pub(crate) unsafe fn call_player_byte_routine(endereco: usize, j: MatchPlayer) -> u8 {
    let f: unsafe extern "thiscall" fn(usize) -> u8 = core::mem::transmute(endereco);
    f(j.addr())
}

/// the opponent the player man-marks, or 0. Needs mark 4 on the position's square; looks among the active opponents for
/// the record designated for the position. With mark 0x10: if the opposing formation has a centre forward (bit
/// 0x10000000 of +0x187b) or the other side's byte `engine::SIDE_OUT_OF_POSITION` is above 1, a player with
/// `.moment_decisions()` does not mark; and, if the marked player has tables A and B different (arrow to another
/// square) and B without the attack mark 0x40, a player with `.moment_decisions()` does not mark either
/// Original: `designated_marked` (0x7160f0, match_pl.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn designated_marked(this: usize) -> usize {
    let this = MatchPlayer(this);
    let engine = this.engine();
    let side = this.side();
    let formation = (engine.addr() as isize + (engine::TACTICS as isize) + (formation_fields::SIZE as isize) * side as isize) as usize;
    if exe::formation_get_marking_type(formation, this.position()) & 4 == 0 {
        return 0;
    }
    let sheet = exe::formation_get_marking_target(formation, this.position());
    let other = (side == 0) as i8;
    let target = MatchPlayer(match (0..20).map(|k| engine.player(other, k).addr()).find(|&q| read_i8(q + match_player::POSITION) >= 0 && *((q + match_player::STAFF) as *const usize) == sheet) {
        Some(q) => q,
        None => return 0,
    });
    if exe::formation_get_marking_type(formation, this.position()) & 0x10 == 0 {
        return target.addr();
    }
    let o = other as usize;
    let closed = read_u32(engine.addr() + 0xaa5d + 0x18e3 * o) & 0x1000_0000 != 0 || read_i8(engine.addr() + o + engine::SIDE_OUT_OF_POSITION) > 1;
    if closed && this.moment_decisions() != 0 {
        return 0;
    }
    let m_target = target.engine();
    let b = if !m_target.is_null() { table_b(m_target.addr(), target.addr()) } else { 0 };
    let a = if !m_target.is_null() { table_a(m_target.addr(), target.addr()) } else { 0 };
    if b == a || b & 0x40 != 0 || this.moment_decisions() == 0 {
        target.addr()
    } else {
        0
    }
}

/// the player's side (`.side()`)
/// Original: `player_side` (0x714d30, match_pl.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn player_side(j: usize) -> u8 {
    let j = MatchPlayer(j);
    j.side() as u8 
}

/// `p`'s shot (type, value, commentary, mode 1 match / 2 no challenger / 3 shoot-out / 4 set-piece kick / 5-6 repeat,
/// the pressure teammates list). Challenger (`exe::cm3_match_engine_get_opposition_challenge`) with foul or dispossession; commentary; offside; interception
/// (0x6cc540); the outcome class; goal (can be disallowed), save, post or wide, with the commentary. Compared through
/// the tape, with comparison inside the unit
/// Original: `shoot` (0x702050, match_pl.cpp (35 KB), thiscall, ret 0x18).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn shoot(p: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
    shoot_with(p, a1, a2, a3, a4, a5, a6 as usize, &mut |r, t, a| dispatch_shot_call(r, t, a))
}

/// the match player destructor (zeroes `.engine()`, `.set_engine()`)
/// Original: `destroy_match_player` (0x6ebd60, match_pl.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn destroy_match_player(j: usize) {
    let j = MatchPlayer(j);
    j.set_engine(Engine((0) as usize));
}

/// the match player constructor (clears the fields, with initial values for some)
/// Original: `construct_match_player` (0x6eada0, match_pl.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn construct_match_player(j: usize) -> usize {
    let b = |o: usize, v: u8| write_u8(j + o, v);
    let w = |o: usize, v: u16| write_u16(j + o, v);
    let d = |o: usize, v: u32| write_u32(j + o, v);
    for o in [0x19e, 0x69, 0x6d, 0x55, 0x1a6, 0x1a2, 0x1aa, 0x1ae, 0x1b2, 0x1b6, 0x4d, 0xf9] {
        d(o, 0);
    }
    for o in [0x5d, 0x61, 0x65] {
        d(o, u32::MAX);
    }
    for o in [0x37, 0x29, 0x19c, 0x1ba] {
        w(o, 0);
    }
    for o in [0x27, 0x102, 0x103, 0x25, 0x26, 0x1c, 0xff, 0x1a, 0x101, 0xfe, 1, 0x24, 0x23, 0xfd] {
        b(o, 0);
    }
    for o in 2..=0x16 {
        b(o, 0);
    }
    b(match_player::POSITION, 0xfb);
    b(0, 0xff);
    b(match_player::BUSY, 0xff);
    b(match_player::CELL_SLOT, 0xff);
    b(match_player::MATCH_GRADE, 6);
    w(match_player::MATCH_RATING, 0x17d4);
    j
}

/// Returns 1 if the player is in his own half (side 1 with row `.cell_y()` >= 6, side 0 with row < 6), else 0
/// [inference: meaning taken from the attack directions].
/// Original: `player_condition` (0x70dfa0, match_pl.cpp).
pub(crate) unsafe extern "thiscall" fn player_condition(this: usize) -> u8 {
    let this = MatchPlayer(this);
    let (lado, v) = (this.side(), this.cell_y());
    (if lado == 1 && v >= 6 { true } else { lado == 0 && v < 6 }) as u8
}

/// `table_a` (`exe::cm3_match_engine_get_player_position`) of the player's engine (`.engine()`), called through the
/// game's address
/// Original: `player_table` (0x717410, thiscall).
pub(crate) unsafe extern "thiscall" fn player_table(player: usize) -> u16 {
    let player = MatchPlayer(player);
    let engine = player.engine();
    if engine.is_null() {
        return 0;
    }
    exe::cm3_match_engine_get_player_position(engine, player)
}

/// Is the match player in his attacking end (side 1 with y < 3, side 0 with y > 8)? Returns 1 or 0.
/// Original: `player_limit` (0x70df40, match_pl.cpp).
pub(crate) unsafe extern "thiscall" fn player_limit(this: usize) -> u8 {
    let this = MatchPlayer(this);
    let (s, v) = (this.side(), this.cell_y());
    (if s == 1 && v < 3 { true } else { s == 0 && v > 8 }) as u8
}

/// Is the match player inside the goal-area band (x 2..6) at the end of the pitch belonging to side `lado` (y 10..11
/// for side 1, 0..1 otherwise)? Returns 1 or 0.
/// Original: `player_band` (0x6f5b20, match_pl.cpp).
pub(crate) unsafe extern "thiscall" fn player_band(this: usize, side: u8) -> u32 {
    let this = MatchPlayer(this);
    let (b, c) = (this.cell_x(), this.cell_y());
    let target = if side == 1 { 10..=11 } else { 0..=1 };
    ((2..=6).contains(&b) && target.contains(&c)) as u32
}

/// Returns the match player's moment rating for his marking duty: `.moment_positioning()` when the marking type of his
/// slot (`exe::formation_get_marking_type` of `.position()`) in his side's tactics block (`engine::TACTICS` +
/// `formation_fields::SIZE` × side) has bit 2, otherwise `.moment_marking()`. Returns only `al`.
/// Original: `field_by_position` (0x6f4600, the side's block in the engine, thiscall, `al`).
pub(crate) unsafe extern "thiscall" fn field_by_position(this: usize) -> u8 {
    let this = MatchPlayer(this);
    let engine = this.engine();
    let block = (engine.addr() as isize + (engine::TACTICS as isize) + (formation_fields::SIZE as isize) * side_of_player(this) as isize) as usize;
    if exe::formation_get_marking_type(block, this.position()) & 2 != 0 { this.moment_positioning() as u8 } else { this.moment_marking() as u8 }
}

/// Sets the match player's facing direction in degrees (`match_player::FACING`, 0..=359) from cell (a, b) towards (c,
/// d) (same cell: random, except two fixed goal cases 0 and 180), plus a random deviation of up to +-30 when
/// `.moment_agility()` x `.moment_anticipation()` < random(120), plus twice the difference of two player-data
/// attributes (`.right_foot()` - `.left_foot()`).
/// Original: `aim (set facing direction)` (0x6f4920, match_pl.cpp).
pub(crate) unsafe extern "thiscall" fn aim_set_facing_direction(this: usize, a: i8, b: i8, c: i8, d: i8) {
    let this = MatchPlayer(this);
    let dir = (this.addr() + match_player::FACING) as *mut u16;
    let (dl, dc) = (c.wrapping_sub(a), d.wrapping_sub(b));
    *dir = if dl == 0 && dc == 0 {
        match (d, c) {
            (11, 4) => 0,
            (0, 4) => 180,
            _ => random(0x168) as u16,
        }
    } else {
        *((GLOBAL_TABLE as isize + 2 * (dl as isize * 24 + dc as isize)) as *const u16)
    };
    let (x, y) = (this.moment_agility() as i32, this.moment_anticipation() as i32);
    if x * y < random(0x78) {
        let p = random(0x1e);
        let q = random(0x1e);
        *dir = dir.read().wrapping_add(p.wrapping_sub(q) as u16);
    }
    let person = this.player();
    let adjust = (person.right_foot() as i16).wrapping_sub(person.left_foot() as i16).wrapping_mul(2);
    *dir = dir.read().wrapping_add(adjust as u16);
    let v = *dir as i16;
    if v < 0 {
        *dir = v.wrapping_add(0x168) as u16;
    } else if v > 0x167 {
        *dir = v.wrapping_sub(0x168) as u16;
    }
}

pub(crate) unsafe extern "stdcall" fn compare_set_piece_code(c: i16) -> u8 {
    let r = original_fn::<unsafe extern "stdcall" fn(i16) -> u8>(IDX_SET_PIECE_CODE)(c);
    let n = set_piece_code(c);
    SCOREBOARD.record(r == n, || format!("set_piece_code({}) original={} rust={}", c, r, n));
    r
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_goalkeeper_save(this: usize, a: i8, b: i8, a3: u8, code: i8, out: *mut u8, rebote: *mut u8) -> u16 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, i8, i8, u8, i8, *mut u8, *mut u8) -> u16>(IDX_GOALKEEPER_SAVE);
    let mut reg = vec![(out as usize, 1), (rebote as usize, 1)];
    reg.extend(crate::rng::STATE_REGIONS);
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, a, b, a3, code, out, rebote), || crate::rng::without_counting(|| goalkeeper_save(this, a, b, a3, code, out, rebote)));
    SCOREBOARD.record(igual && r == n, || format!("goalkeeper_save({}, {}, {}, {}) original={} {:x?} rust={} {:x?}", a, b, a3, code, r as i16, mo, n as i16, mr));
    r
}

pub(crate) unsafe extern "thiscall" fn compare_control_of_move(this: usize, code: *mut i8, a: *mut u8, b: *mut u8) -> u16 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, *mut i8, *mut u8, *mut u8) -> u16>(IDX_CONTROL_OF_MOVE);
    let mut reg = vec![(code as usize, 1), (a as usize, 1), (b as usize, 1)];
    reg.extend(crate::rng::STATE_REGIONS);
    let c0 = *code;
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, code, a, b), || crate::rng::without_counting(|| control_of_move(this, code, a, b)));
    SCOREBOARD.record(igual && r == n, || format!("control_of_move({}) original={} {:x?} rust={} {:x?}", c0, r as i16, mo, n as i16, mr));
    r
}

pub(crate) unsafe extern "thiscall" fn compare_shot_value(this: usize, tipo: *mut i8, sound: *mut u16) -> u16 {
    let this = MatchPlayer(this);
    let o = original_fn::<unsafe extern "thiscall" fn(usize, *mut i8, *mut u16) -> u16>(IDX_SHOT_VALUE);
    let mut reg = vec![(tipo as usize, 1), (sound as usize, 2), (this.addr() + match_player::SHOT_QUALITY, 2)];
    reg.extend(crate::rng::STATE_REGIONS);
    let t0 = *tipo;
    let (r, n, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(this.addr(), tipo, sound), || crate::rng::without_counting(|| shot_value(this.addr(), tipo, sound)));
    SCOREBOARD.record(igual && r == n, || format!("shot_value(kind {}) original={} {:x?} rust={} {:x?}", t0, r as i16, mo, n as i16, mr));
    r
}

/// { `player_side` } (match_pl.cpp, 4 bytes, not hookable): the player's side. Read directly.
pub(crate) unsafe fn side_of_player(player: MatchPlayer) -> i8 {
    player.side()
}

pub(crate) unsafe fn random(n: i32) -> i32 {
    exe::utils_random(n)
}

/// `_ftol`: the x87 value truncated towards zero (64-bit, the caller keeps the low dword).
pub(crate) fn ftol(v: f64) -> i32 {
    v as i64 as i32
}

/// Runs the original recording the comments and the Rust copy replaying them; returns (equal, how many).
pub(crate) unsafe fn compare_with_commentary(original: impl FnOnce(), rust: impl FnOnce(AddEventCall)) -> (bool, usize) {
    compare_with_commentary_at(&[], original, rust)
}

/// Fills match player `j` from staff member `person` for one match on `engine`: identity and contract
/// (`setup_identity`), condition and feelings (`setup_condition_and_feelings`), the clears of the injury, substitution,
/// shot quality and byte +0x2f, the commentary record (`setup_record_for_commentary`), the strong foot
/// (`match_player::PREFERRED_FOOT`, 0 left when the left is better, and 20 minus the other foot), the name ids (+0x5d,
/// +0x61, +0x65: the +0x33 of the first, second and common name records, −1 none), the side, the consistency rolls
/// (random(20); random(35 − consistency) for a goalkeeper of 20, else random(2 × (30 − consistency))), the frustration
/// and anger (`setup_frustration`), the kit colour (+0x1ba: the bottom colour of the side's kit,
/// `exe::database_get_club_kit_colours`), the facing (180 for side 1, else 0), not busy, cell (0, 0) and action 0x65.
///
/// Defects of the original: the contract looked up at the start uses `match_player::SIDE` before it is written (the
/// side of the previous use of the record, the home club on a fresh one); the frustration keeps the previous match's
/// value when no roll fires; the 5750-reputation test of an earlier block (a flag that would give random(8) instead of
/// random(6) to a club without a manager) tests the address of the side's match manager object, never null, so it
/// never fires and is not ported.
/// Original: `MATCH_PLAYER::setup` (0x6eaea0, match_pl.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn match_player_setup(j: usize, engine: usize, person: usize, side: u32, index: u32, slot: u32) {
    let (j, engine, person) = (MatchPlayer(j), Engine(engine), Staff(person));
    let contract = setup_identity(j, engine, person, side, index, slot as u8);
    setup_condition_and_feelings(j, engine, person, side, slot as u8);
    j.set_injury_pending(0);
    j.set_substituted_off(0);
    j.set_shot_quality(0);
    write_u8(j.addr() + match_player::UNUSED_2F, 0); // byte between COMMENTARY_ID and DEBUT
    setup_record_for_commentary(j, engine, person, side as u8);
    let sheet = j.player();
    let (left, right) = (sheet.left_foot(), sheet.right_foot());
    if left > right {
        j.set_preferred_foot(0);
        j.set_weak_foot_deficit(20 - right);
    } else {
        j.set_preferred_foot(1);
        j.set_weak_foot_deficit(20 - left);
    }
    let name_id = |name: usize| if name != 0 { read_u32(name + names::ID) } else { u32::MAX };
    write_u32(j.addr() + match_player::FIRST_NAME_ID, name_id(person.first_name())); // name ids of the commentary
    write_u32(j.addr() + match_player::SECOND_NAME_ID, name_id(person.second_name()));
    write_u32(j.addr() + match_player::COMMON_NAME_ID, name_id(person.common_name()));
    j.set_side(side as i8);
    j.set_consistency_roll(random(20) as i8);
    let consistency = sheet.consistency() as i32;
    j.set_inconsistency_swing(random(if sheet.goalkeeper() == 20 { 35 - consistency } else { (30 - consistency) * 2 }) as i8);
    setup_frustration(j, engine, person, contract);
    let kit = read_u8(j.engine().addr() + engine::SIDE_KIT + (j.side() != 0) as usize);
    let (mut front, mut bottom) = (slot, index);
    exe::database_get_club_kit_colours(j.club(), kit as u32, &mut front, &mut bottom);
    write_u16(j.addr() + match_player::KIT_COLOUR, bottom as u16); // the side's kit colour
    j.set_facing(if side as u8 != 0 { 0xb4 } else { 0 });
    j.set_busy(0);
    j.set_cell_x(0);
    j.set_cell_y(0);
    j.set_action(0x65);
}

/// Comparer for `match_player_setup`: inside a tape (the team being placed) the call is one unit, compared on its own
/// inside; elsewhere side by side over the match player, the fixture head (the friendly rewrite), the global message
/// buffer, the random state and what the weekly training touches (its own comparer's regions). A player the training
/// comparer leaves to the original (outside the staff table, no player record, no schedule, position training items)
/// is only run by the original: the training then changes more than those regions.
pub(crate) unsafe extern "thiscall" fn compare_match_player_setup(j: usize, engine: usize, person: usize, side: u32, index: u32, slot: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32, u32)>(IDX_MATCH_PLAYER_SETUP);
    let compare = || {
        let p = Staff(person);
        let training = read_usize(G_TRAINING_MANAGER);
        let mut q = 0usize;
        if p.is_null() || read_i32(p.addr()) >= read_i32(G_STAFF_COUNT) || p.player().is_null()
            || exe::training_manager_get_player_schedule(training, p) == 0
            || exe::training_manager_find_position_training(training, p, &mut q) > 0
        {
            return o(j, engine, person, side, index, slot);
        }
        let mut reg = crate::rng::STATE_REGIONS.to_vec();
        reg.extend([(j, MATCH_PLAYER_SIZE), (Engine(engine).r#match(), 0x18), (0xde1f64, 0x100), (G_CONTRACT_LOOKUP_RESULT, 4),
            (training_entry_of_staff(training, p), 6), (p.player().addr() + player_sheet::GOALKEEPER, 0x33)]);
        let injury = read_usize(G_INJURY);
        if injury != 0 {
            reg.push((read_usize(injury).wrapping_add((read_i32(p.addr()) as isize * 31 + (physical_record::PRONENESS as isize)) as usize), 1));
        }
        let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(j, engine, person, side, index, slot),
            || crate::rng::without_counting(|| match_player_setup(j, engine, person, side, index, slot)));
        SCOREBOARD.record(igual, || format!("match_player_setup(person {:#x}, side {}, slot {}) {:?}", person, side as u8, slot as i8, first_differences(&mo, &mr)));
    };
    if is_recording() {
        call_recording(FN_MATCH_PLAYER_SETUP, j, [engine as u32, person as u32, side, index, slot], || {
            compare();
            0
        });
        return;
    }
    compare();
}

/// Hook entry for `handle_suspected_dive`.
pub(crate) unsafe extern "thiscall" fn handle_suspected_dive(j: usize) {
    handle_suspected_dive_with(MatchPlayer(j), &mut |rotina, this, a| dispatch_fight_calls(rotina, this, a))
}

/// Hook entry for `react_to_foul_decision`.
pub(crate) unsafe extern "thiscall" fn react_to_foul_decision(j: usize, flag: u32) {
    react_to_foul_decision_with(MatchPlayer(j), flag, &mut |rotina, this, a| dispatch_fight_calls(rotina, this, a))
}

/// Hook entry for `start_fight`.
pub(crate) unsafe extern "thiscall" fn start_fight(j: usize, depth: u32) -> u8 {
    start_fight_with(MatchPlayer(j), depth as i8, &mut |rotina, this, a| dispatch_fight_calls(rotina, this, a))
}

/// Comparer for `start_fight`.
pub(crate) unsafe extern "thiscall" fn compare_start_fight(j: usize, depth: u32) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u8>(IDX_START_FIGHT);
    fight_gate(FN_MATCH_PLAYER_START_FIGHT, j, depth, || o(j, depth) as u32, || {
        let jp = MatchPlayer(j);
        let write = RECORD_716.swap(true, Relaxed);
        let (r, v, igual, sequencia, k) = compare_com_fita(fight_regions(jp.engine()), || {
            zero_stack_below();
            o(j, depth)
        }, |chamar| start_fight_with(jp, depth as i8, &mut |rotina, this, args| chamar(rotina, this, args, fight_call_mask(rotina))));
        RECORD_716.store(write, Relaxed);
        SCOREBOARD.record(igual && sequencia && r == v, || format!("start_fight(depth {}) original={} rust={} {} calls: {}", depth as i8, r, v, k, tape_detail()));
        r as u32
    }) as u8
}

/// Comparer for `handle_suspected_dive`.
pub(crate) unsafe extern "thiscall" fn compare_handle_suspected_dive(j: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_HANDLE_SUSPECTED_DIVE);
    fight_gate(FN_MATCH_PLAYER_HANDLE_SUSPECTED_DIVE, j, 0, || {
        o(j);
        0
    }, || {
        let jp = MatchPlayer(j);
        let write = RECORD_716.swap(true, Relaxed);
        let (_, _, igual, sequencia, k) = compare_com_fita(fight_regions(jp.engine()), || o(j), |chamar| {
            handle_suspected_dive_with(jp, &mut |rotina, this, args| chamar(rotina, this, args, fight_call_mask(rotina)))
        });
        RECORD_716.store(write, Relaxed);
        SCOREBOARD.record(igual && sequencia, || format!("handle_suspected_dive() {} calls: {}", k, tape_detail()));
        0
    });
}

/// Comparer for `react_to_foul_decision`.
pub(crate) unsafe extern "thiscall" fn compare_react_to_foul_decision(j: usize, flag: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_REACT_TO_FOUL_DECISION);
    fight_gate(FN_MATCH_PLAYER_REACT_TO_FOUL_DECISION, j, flag, || {
        o(j, flag);
        0
    }, || {
        let jp = MatchPlayer(j);
        let write = RECORD_716.swap(true, Relaxed);
        let (_, _, igual, sequencia, k) = compare_com_fita(fight_regions(jp.engine()), || {
            zero_stack_below();
            o(j, flag)
        }, |chamar| react_to_foul_decision_with(jp, flag, &mut |rotina, this, args| chamar(rotina, this, args, fight_call_mask(rotina))));
        RECORD_716.store(write, Relaxed);
        SCOREBOARD.record(igual && sequencia, || format!("react_to_foul_decision(flag {}) {} calls: {}", flag as u8, k, tape_detail()));
        0
    });
}

/// First part of the setup: the engine, the person, the index in the side's block (`match_player::SIDE_INDEX`), the
/// commentary id (`slot`) and the player record. A person without one (a non-player placed into the team) gets the
/// message "Non Playing member of staff placed into team" formatted into the global buffer 0xde1f64 (`FN_CRT_SPRINTF`,
/// never shown) and a random player record (random(`G_PLAYER_DATA_COUNT`), 70 bytes each). The match form is 10 for a
/// person outside the staff table, else the record's morale. Returns his contract with his club
/// (`exe::contract_manager_get_contract_for_club`), looked up only for a person in the staff table (or none); the club
/// comes from `match_player::SIDE` before this setup writes it (the original reads the side left by the previous
/// match: a defect, see the routine's header).
pub(crate) unsafe fn setup_identity(j: MatchPlayer, engine: Engine, person: Staff, side: u32, index: u32, slot: u8) -> usize {
    j.set_engine(engine);
    j.set_staff(person);
    j.set_side_index(index as u8);
    j.set_commentary_id(slot);
    if !person.player().is_null() {
        j.set_player(person.player());
    } else {
        covered!("sx15_1 non-player in the team");
        let club = fixture_club_of_side(Fixture(engine.r#match()), side as u8 as i8);
        let sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
        sprintf(0xde1f64, 0xa15ff4, read_u32(person.addr()), person.first_name(), person.second_name(), club.addr() + 4);
        let k = random(read_i32(G_PLAYER_DATA_COUNT));
        j.set_player(PlayerSheet(read_usize(G_PLAYER_DATA_TABLE).wrapping_add((k as usize).wrapping_mul(70))));
    }
    let outside = |p: Staff| read_i32(p.addr()) >= read_i32(G_STAFF_COUNT);
    if !j.staff().is_null() && outside(j.staff()) {
        j.set_match_form(10);
    } else {
        j.set_match_form(read_i8(j.player().addr() + player_sheet::PLAYER_MORALE));
    }
    if !person.is_null() && outside(person) {
        return 0;
    }
    let club = fixture_club_of_side(Fixture(engine.r#match()), j.side());
    exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), person, club)
}

/// Second part: the reputations, the club (`match_player::CLUB`, from the fixture by `side`), the condition (stamina and
/// its ceiling from `exe::injury_get_condition`), the weekly training (`exe::training_manager_update_player_training`),
/// the position (−2 out injured; `slot` 0..10 with the starting position from `exe::cm3_match_engine_get_player_position`;
/// otherwise −1 on the bench, with the match rating 6400 and no starting position), the minutes (−1), the confidence
/// (2 × (25 − temperament)), the temper (+10 when the opponent favours him, −20 when it dislikes him, −10 when the
/// opponent has his club as a rival) and the feeling for his own club (10, +30 favoured, −10 disliked, +5 when the
/// opponent has his club as a rival). Returns the opponent club.
pub(crate) unsafe fn setup_condition_and_feelings(j: MatchPlayer, engine: Engine, person: Staff, side: u32, slot: u8) -> Club {
    let sheet = j.player();
    j.set_new_current_reputation(sheet.current_reputation());
    j.set_new_home_reputation(sheet.home_reputation());
    j.set_new_world_reputation(sheet.world_reputation());
    let fixture = Fixture(engine.r#match());
    let (own, opponent) = if side as u8 != 0 { (fixture.away_club(), fixture.home_club()) } else { (fixture.home_club(), fixture.away_club()) };
    j.set_club(own.addr());
    let condition = exe::injury_get_condition(read_usize(G_INJURY), person, 0) as i32 as f32;
    j.set_stamina(condition);
    write_f32(j.addr() + match_player::STAMINA_CEILING, condition);
    exe::training_manager_update_player_training(read_usize(G_TRAINING_MANAGER), person, 0);
    j.set_stamina_boost(0.0);
    if exe::injury_get_player_injury_status(read_usize(G_INJURY), person) == 2 {
        j.set_position(-2);
    } else if (0..=10).contains(&(slot as i8)) {
        j.set_position(slot as i8);
        let start = if j.engine().is_null() { 0 } else { exe::cm3_match_engine_get_player_position(j.engine(), j) };
        j.set_starting_position(start);
    } else {
        j.set_position(-1);
        j.set_match_rating(0x1900);
        j.set_starting_position(0);
    }
    j.set_minute_on(-1);
    j.set_injury_minute(-1);
    j.set_minute_off(-1);
    j.set_minute_left_pitch(-1);
    let person = j.staff();
    j.set_confidence(((25 - person.temperament() as i32) * 2) as f32);
    j.set_match_temper(0);
    if exe::club_favours_staff(person, opponent) != 0 {
        j.set_match_temper(j.match_temper() + 10);
    } else if exe::club_dislikes_staff(person, opponent) != 0 {
        j.set_match_temper(j.match_temper() - 20);
    }
    if has_rival(opponent, j.club()) {
        j.set_match_temper(j.match_temper() - 10);
    }
    j.set_own_club_feeling(10);
    if exe::club_favours_staff(person, j.club()) != 0 {
        j.set_own_club_feeling(j.own_club_feeling() + 30);
    } else if exe::club_dislikes_staff(person, j.club()) != 0 {
        j.set_own_club_feeling(j.own_club_feeling() - 10);
    }
    if has_rival(opponent, j.club()) {
        j.set_own_club_feeling(j.own_club_feeling() + 5); // sx15_1: the derby feeling
    }
    opponent
}

/// The international or club record shown by the commentary (`match_player::DEBUT` and the five i16 of
/// `match_player::GOAL_COUNTS`, −1000 = none): a national side gets the debut (no caps) and the international goals in
/// the second word; a club in a selected league with a competition object (Japan only from 2002) gets the league
/// appearances (`exe::playerstats_get_stat`-free `get_club_league_stat` field 2) and career goals when the fixture is a
/// league division, the debut (no appearances for the club), the goals for the club and, for a player whose club job is
/// in season, his recent rating (`exe::playerstats_get_stat` 6/2 with 6.5 when stat 6/1 reaches 3.0). Only with the
/// match watched live, his side's mark on the fixture, a person in the staff table and not a friendly; otherwise only a
/// national side (not a second national team) in a fixture with the home mark gets its record. Everything else: none.
pub(crate) unsafe fn setup_record_for_commentary(j: MatchPlayer, engine: Engine, person: Staff, side: u8) {
    let counts = |k: usize| j.addr() + match_player::GOAL_COUNTS + 2 * k;
    let none = || {
        j.set_debut(0);
        for k in 0..5 {
            write_i16(counts(k), -1000);
        }
    };
    let national = || {
        j.set_debut((person.int_apps() == 0) as i8);
        write_i16(counts(0), -1000);
        write_u16(counts(1), person.int_goals() as u16);
        write_i16(counts(3), -1000);
        write_i16(counts(4), -1000);
        write_i16(counts(2), -1000);
    };
    let club = Club(j.club());
    let fixture = Fixture(engine.r#match());
    let mark = if side == 0 { fixture.home_side_mark() as u8 } else { fixture.away_side_mark() as u8 };
    let in_table = person.is_null() || read_i32(person.addr()) < read_i32(G_STAFF_COUNT);
    if engine.live_match() == 0 || mark == 0 || !in_table || fixture.category() == 1 {
        if exe::database_is_national_team(club) != 0 && exe::club_is_national_team(club) == 0 && fixture.home_side_mark() != 0 {
            return national();
        }
        return none();
    }
    if exe::club_is_national_team(club) != 0 {
        return none();
    }
    if exe::database_is_national_team(club) != 0 {
        return national();
    }
    let nation = club.nation();
    let division = club.division().addr();
    if (nation.league_selected() as i8) == 0 || division == 0 || read_usize(read_usize(G_COMP_OBJECT_TABLE) + 4 * read_u32(division) as usize) == 0 {
        return none();
    }
    if read_u32(nation.addr()) == read_u32(KEY_NATION_JAPAN) && read_u16(G_CURRENT_DATE_YEAR) < 2002 {
        return none();
    }
    covered!("sx15_1 club record");
    write_i16(counts(1), -1000);
    let comp_id = fixture.comp_id();
    if comp_id > -1 && exe::comp_util_is_league_division(comp_id) != 0 {
        write_i16(counts(2), ftol_x87(get_club_league_stat(read_usize(G_PLAYER_STATS), j.player().addr(), 2) as f64) as i16);
        write_u16(counts(3), player_stats_get_career_goals(person.addr()));
    } else {
        write_i16(counts(2), -1000);
        write_i16(counts(3), -1000);
    }
    j.set_debut((exe::player_stats_get_apps_for_club(read_usize(G_PLAYER_STATS), person, club) == 0) as i8);
    write_u16(counts(0), player_stats_get_goals_for_club(person.addr(), club.addr()));
    write_i16(counts(4), -1000);
    let job = person.club_job().addr();
    if job != 0 && exe::club_is_in_season(job, G_CURRENT_DATE) != 0
        && exe::playerstats_get_stat(read_usize(G_PLAYER_STATS), j.player(), 6, 1, 6.5) >= read_f64(rdata::F64_3)
    {
        write_i16(counts(4), ftol_x87(exe::playerstats_get_stat(read_usize(G_PLAYER_STATS), j.player(), 6, 2, 6.5)) as i16);
    }
}

/// The frustration (`match_player::FRUSTRATION`) and, from it, the anger (`match_player::ANGER`): the base
/// (`frustration_base`; 0 and a factor of 1.0 for a match without fixture or a person outside the staff table), plus
/// random((big matches − 10) × the factor, bent to factor × 1/7 + 0.858 above 1), scaled by (1 − ability × 0.0025);
/// +10 when the opponent's manager dislikes him (home mark only); + random(his side's manager's motivating rating − 10)
/// when the club is not human and the side has a manager with staff, else + random(6); the league pressure (only when
/// the fixture is his division's, with happiness above 25: −1 by the winning run (> 5) or unbeaten run (> 9) against
/// professionalism < run + 10, or by the run (> 3) or unbeaten run (> 7) against professionalism < run + 6; −1 more
/// when random(professionalism) or random(pressure) is 0 with a run above 3 or unbeaten above 5; −1 when the club's
/// manager is retiring and random(professionalism) or random(loyalty) is 0); +1 for the goalkeeper of a human club;
/// +1 for a happy settled player (contract without grievances, morale above 25, not listed, club state byte 5 clear,
/// professionalism above 14 and random(loyalty) ≠ 0; for a computer club only below 5). Anger = (dirtiness +
/// frustration / 2 + 10) / 4.
pub(crate) unsafe fn setup_frustration(j: MatchPlayer, engine: Engine, person: Staff, contract: usize) {
    let factor = if no_match(engine.addr()) != 0 || (!person.is_null() && read_i32(person.addr()) >= read_i32(G_STAFF_COUNT)) {
        j.set_frustration(0);
        read_f64(rdata::F64_1)
    } else {
        let factor = frustration_base(j, engine, person, contract);
        if factor > read_f64(rdata::F64_1) { factor * read_f64(rdata::F64_0_1428571429) + read_f64(rdata::F64_0_858) } else { factor } // f64 = 1/7, 0.858
    };
    let sheet = j.player();
    let big = sheet.important_matches() as i32 - 10;
    j.set_frustration(j.frustration().wrapping_add(random(ftol_x87(big as f64 * factor)) as i8));
    j.set_frustration(ftol_x87((read_f64(rdata::F64_1) - sheet.current_ability() as f64 * read_f64(rdata::F64_0_0025)) * j.frustration() as f64) as i8);
    let fixture = Fixture(j.engine().r#match());
    let side = j.side();
    if fixture.home_side_mark() != 0 {
        let opponent = fixture_club_of_side(fixture, (side == 0) as i8);
        if exe::staff_is_disliked_by(opponent.manager(), j.staff()) != 0 {
            j.set_frustration(j.frustration().wrapping_add(10));
        }
    }
    let own = fixture_club_of_side(Fixture(j.engine().r#match()), side);
    let manager = Engine((j.engine().addr() as isize + side as isize * 0xd0) as usize).side0_manager();
    let motivation = if exe::human_manager_is_human_club(own, 0, 1, 0, 0) == 0 && !manager.is_null() && !manager.non_player().is_null() {
        let np = manager.non_player();
        random(exe::non_player_attribute_rating(np, read_i8(np.addr() + non_player::MOTIVATING)) as i32 - 10)
    } else {
        random(6)
    };
    j.set_frustration(j.frustration().wrapping_add(motivation as i8));
    league_pressure(j, person, contract);
    let club = Club(j.club());
    if exe::human_manager_is_human_club(club, 0, 1, 0, 0) != 0 && !j.engine().is_null() && exe::cm3_match_engine_get_player_position(j.engine(), j) == 1 {
        j.set_frustration(j.frustration().wrapping_add(1));
    }
    settled_player_bonus(j, person, contract);
    let anger = (sheet.dirtiness() as i32 + j.frustration() as i32 / 2 + 10) / 4;
    j.set_anger(anger as i8);
}

/// A suspected dive by `j`: narrates "looked like a dive", asks the referee for the card of severity 6
/// (`engine_card_by_severity`, flag 0) and announces it (`announce_card`: the call-over may come; a second yellow or
/// a red sends him off).
/// Original: `MATCH_PLAYER::handle_suspected_dive` (0x716c90, match_pl.cpp, thiscall).
pub(crate) unsafe fn handle_suspected_dive_with(j: MatchPlayer, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    covered!("sx15_2 suspected dive");
    narrate_match_player(call, j, event::LOOKED_LIKE_A_DIVE);
    let mut card = 0u8;
    engine_card_by_severity(j.engine().addr(), j.addr(), &mut card, 6, 0); // sx15_2: the dive's severity
    announce_card(j, card, true, false, call);
}

/// The reaction of `j` to a referee's decision against him, by his anger checks (`exe::match_player_passes_anger_check`
/// with 5, 4, 2, 2 and 1, target 0): level 5 strikes the referee (severity 5) and level 4 pushes him (severity 4) when
/// he loses his head (`loses_head`), otherwise he kicks the ball away (severity 3, and the referee may call him over);
/// the first level 2 also kicks the ball away; the second level 2 (severity 2) and level 1 (severity 1) argue. The card
/// comes from the referee (`engine_card_by_severity` with `flag`) and is announced (`announce_card`, scaling his
/// team-mates' anger by the card). Then, in an English competition (the competition's nation is
/// `KEY_NATION_ENGLAND`), with the ball with the other side, a card other than 0 and 9, the ball on rows 1..10 and a
/// free kick pending (`restart::FREE_KICK` or `restart::INDIRECT_FREE_KICK`): the free kick moves one row towards his
/// goal (clamped 0..11, "moved back 10 yards") and, inside his own penalty area (`exe::is_in_own_penalty_area`),
/// becomes indirect (narrated only when it was direct).
/// Original: `MATCH_PLAYER::react_to_foul_decision` (0x716e10, match_pl.cpp, thiscall, ret 4).
pub(crate) unsafe fn react_to_foul_decision_with(j: MatchPlayer, flag: u32, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let passes = |level: i8| exe::match_player_passes_anger_check(j, level, 0usize) != 0;
    let mut argued = false;
    let mut kick_ball_away = |call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32| {
        narrate_match_player(call, j, event::PLAYER_KICKS_BALL_AWAY);
        argued = true;
        3u8
    };
    let severity = if passes(5) {
        if loses_head(j) {
            narrate_match_player(call, j, event::PLAYER_STRIKES_REFEREE);
            Some(5u8)
        } else {
            Some(kick_ball_away(call))
        }
    } else if passes(4) {
        if loses_head(j) {
            narrate_match_player(call, j, event::PLAYER_PUSHES_REFEREE);
            Some(4)
        } else {
            Some(kick_ball_away(call))
        }
    } else if passes(2) {
        Some(kick_ball_away(call))
    } else if passes(2) {
        narrate_match_player(call, j, event::PLAYER_ARGUES_WITH_REFEREE);
        Some(2)
    } else if passes(1) {
        narrate_match_player(call, j, event::PLAYER_ARGUES_WITH_REFEREE);
        Some(1) // sx15_2: arguing, severity 1
    } else {
        None
    };
    let mut card = 0u8;
    if let Some(s) = severity {
        engine_card_by_severity(j.engine().addr(), j.addr(), &mut card, s, flag as u8);
    }
    announce_card(j, card, argued, true, call);
    move_free_kick_back(j, card, call);
}

/// An angry `j` picks a fight in his grid cell (`pick_fight_opponent`); none: returns 0. Otherwise his action becomes
/// the move. At `depth` > 1, random(5) ≠ 0 and at least random(3) + 2 pending incidents: "a big punch-up" and the
/// depth becomes −50 (the chain goes on to −40); otherwise, at `depth` ≥ 0, the act is narrated with both players. The
/// players on the pitch who are not busy (`match_player::BUSY` < 2) pass the level-1 anger check and run to his cell
/// (`exe::match_player_move_to_grid_cell`, a tape unit). The referee judges the act (`exe::cm3_match_engine_referee_judge_tackle`,
/// the move and −1): with a verdict, the severity is added to his pending incidents, or a new incident (player,
/// opponent, severity, move, card) is queued. The opponent reacts in turn (this routine with `depth` + 1) while `depth`
/// is 0..9 or below −40 and fewer than 5 incidents are pending. Returns 1.
/// Original: `MATCH_PLAYER::start_fight` (0x716630, match_pl.cpp, thiscall, ret 4).
pub(crate) unsafe fn start_fight_with(j: MatchPlayer, depth: i8, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) -> u8 {
    let m = j.engine();
    let (code, mv, target) = pick_fight_opponent(j);
    if target.is_null() {
        return 0;
    }
    covered!("sx15_2 fight");
    j.set_action(mv as i8 as i16 as u16);
    let mut next = depth;
    let mut brawl = false;
    if depth > 1 && random(5) != 0 && m.pending_incident_count() as i32 >= random(3) + 2 {
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [event::BIG_PUNCH_UP, m.addr() as u32, u32::MAX, j.side() as u8 as u32, u32::MAX]);
        next = -50;
        brawl = true;
    }
    if !brawl && depth >= 0 {
        let pair = target.commentary_id() as u32 | (target.side() as u8 as u32) << 8;
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code, m.addr() as u32, j.commentary_id() as u32, j.side() as u8 as u32, pair]);
    }
    for side in 0..2i8 {
        for k in 0..20 {
            let p = m.player(side, k);
            if (0..=10).contains(&p.position()) && p.busy() < 2 && p != j && exe::match_player_passes_anger_check(p, 1, 0usize) != 0 {
                call(FN_MATCH_PLAYER_MOVE_TO_GRID_CELL, p.addr(), [j.cell_x() as u8 as u32, j.cell_y() as u8 as u32, 0, 0, 0]);
            }
        }
    }
    let (mut card, mut severity, mut advantage) = (0u8, 0i8, 0u8);
    if exe::cm3_match_engine_referee_judge_tackle(m, j, target, mv as i8, -1, &mut card, &mut severity, &mut advantage) != 0 {
        queue_fight_incident(m, j, target, card, mv, severity);
    }
    if ((0..10).contains(&next) || next < -40) && m.pending_incident_count() < 5 {
        call(FN_MATCH_PLAYER_START_FIGHT, target.addr(), [next.wrapping_add(1) as u8 as u32, 0, 0, 0, 0]);
    }
    1
}

/// Rust-mode dispatcher of the fights' injected calls: the moves to a grid cell and the next fight go to the game
/// routines; the rest (commentary, sending-off) as in the tackle (`dispatch_tackle_calls`).
pub(crate) unsafe fn dispatch_fight_calls(routine: usize, this: usize, a: [u32; 5]) -> u32 {
    match routine {
        FN_MATCH_PLAYER_MOVE_TO_GRID_CELL => exe::match_player_move_to_grid_cell(this, a[0] as i8, a[1] as i8),
        FN_MATCH_PLAYER_START_FIGHT => {
            exe::match_player_start_fight(this, a[0]) as u32
        }
        _ => dispatch_tackle_calls(routine, this, a),
    }
}

/// Mask of the arguments the tape compares for each injected call of the fights.
pub(crate) fn fight_call_mask(routine: usize) -> [u32; 5] {
    match routine {
        0x6d6f70 => [0xffff, u32::MAX, 0xff, 0xff, 0xff],
        0x897760 => [u32::MAX, 0xff, u32::MAX, 0, 0],
        0x6f46b0 => [0xff, 0xff, 0, 0, 0],
        0x6e1aa0 => [0; 5],
        _ => [0xff, 0, 0, 0, 0],
    }
}

/// Regions compared for the fights: the random state, the whole engine, the two globals the sending-off touches and
/// the tactics rows (the captain) of both clubs.
pub(crate) unsafe fn fight_regions(m: Engine) -> Vec<(usize, usize)> {
    let mut reg = crate::rng::STATE_REGIONS.to_vec();
    reg.extend([(m.addr(), ENGINE_SIZE), (G_MOUSE_LEFT_BUTTON_DOWN, 4), (G_CONTRACT_LOOKUP_RESULT, 4)]);
    let t = Fixture(m.r#match());
    for club in [t.home_club(), t.away_club()] {
        reg.extend(club_rows(club.addr()));
    }
    reg
}

/// The comparison gate of the three: inside another routine's tape that records them (`RECORD_716`) the call is one
/// unit, compared on its own inside; inside a tape that does not, the original runs (as the old gate did); outside any
/// tape, `compare` runs.
pub(crate) unsafe fn fight_gate(routine: usize, j: usize, a1: u32, original: impl FnOnce() -> u32, compare: impl FnOnce() -> u32) -> u32 {
    if !is_recording() {
        return compare();
    }
    if !RECORD_716.load(Relaxed) {
        return original();
    }
    call_recording(routine, j, [a1, 0, 0, 0, 0], compare)
}

/// The fixture club of `side` (0 home, otherwise away).
pub(crate) unsafe fn fixture_club_of_side(fixture: Fixture, side: i8) -> Club {
    if side != 0 { fixture.away_club() } else { fixture.home_club() }
}

/// Whether `club` names `other` among its three rivals.
pub(crate) unsafe fn has_rival(club: Club, other: usize) -> bool {
    other == club.rival1() || other == club.rival2() || other == club.rival3()
}

/// The frustration roll's base (`match_player::FRUSTRATION`): the pressure value (pitch condition × 2000, or × (big
/// matches + 10) × 100 away or with a pitch handicap, × professionalism², × the importance, × the stake factor, ÷ the
/// stadium capacity or 1500) against random(2,000,000): above it random(10); else above random(1,000,000) random(5);
/// else 0 for a goalkeeper; else below random(100,000) random(−5); else above random(10,000) random(−10); else the
/// value left from the previous match (a defect). Returns the stake factor ((stake − 10) × 0.05 + 1.0)^6
/// (`game_pow`), to be bent towards 1 when above it.
pub(crate) unsafe fn frustration_base(j: MatchPlayer, engine: Engine, person: Staff, contract: usize) -> f64 {
    let fixture = Fixture(engine.r#match());
    let importance = match_importance(fixture_club_of_side(fixture, j.side()), contract);
    let stake = match_stake(j, engine);
    let factor = game_pow((stake as i32 - 10) as f64 * read_f64(rdata::F64_0_05) + read_f64(rdata::F64_1), read_f64(rdata::F64_6));
    let stadium = Fixture(engine.r#match()).stadium();
    let capacity = if stadium != 0 && read_i32(stadium + stadium::CAPACITY) > 0 { read_i32(stadium + stadium::CAPACITY) } else { 1500 };
    let pitch = read_i32(engine.addr() + engine::PITCH_CONDITION);
    let professionalism = person.professionalism() as f64;
    let base = if j.side() == 0 && engine.side_pitch_handicap() == 0 {
        pitch.wrapping_mul(2000)
    } else {
        (read_i8(j.player().addr() + player_sheet::IMPORTANT_MATCHES) as i32 + 10).wrapping_mul(pitch).wrapping_mul(100)
    };
    let pressure = random(ftol_x87(base as f64 * professionalism * professionalism * importance * factor / capacity as f64));
    if pressure > random(2_000_000) {
        j.set_frustration(random(10) as i8);
    } else if pressure > random(1_000_000) {
        j.set_frustration(random(5) as i8);
    } else if !j.engine().is_null() && exe::cm3_match_engine_get_player_position(j.engine(), j) == 1 {
        j.set_frustration(0);
    } else if pressure < random(100_000) {
        j.set_frustration(random(-5) as i8);
    } else if pressure > random(10_000) {
        j.set_frustration(random(-10) as i8); // sx15_1: the calm draw
    }
    factor
}

/// The league pressure part of `setup_frustration`.
pub(crate) unsafe fn league_pressure(j: MatchPlayer, person: Staff, contract: usize) {
    let club = Club(j.club());
    if club.is_null() {
        return;
    }
    let division = club.division().addr();
    if division == 0 || contract == 0 {
        return;
    }
    if read_usize(j.engine().r#match() + fixture::COMPETITION) != division || Contract(contract).happiness() <= 25 {
        return;
    }
    let object = read_usize(read_usize(G_COMP_OBJECT_TABLE) + 4 * read_u32(division) as usize);
    if object == 0 || read_usize(object + 8) == 0 {
        return;
    }
    let frustrate = || j.set_frustration(j.frustration().wrapping_sub(1));
    let professionalism = person.professionalism();
    let entry = exe::comp_stats_find_club_entry(read_usize(object + 8), club);
    if entry != 0 {
        let run = read_i32(entry + comp_stats_club::WINNING_RUN);
        let unbeaten = read_i32(entry + comp_stats_club::UNBEATEN_RUN);
        let first = (run > 5 || unbeaten > 9) && professionalism < (run as i8).wrapping_add(10);
        if first || ((run > 3 || unbeaten > 7) && professionalism < (run as i8).wrapping_add(6)) {
            frustrate();
        }
        if (run > 3 || unbeaten > 5) && (random(professionalism as i32) == 0 || random(person.pressure() as i32) == 0) {
            frustrate();
        }
    }
    let manager = club.manager();
    if !manager.is_null() && exe::player_regen_get_retirement_status(read_usize(G_PLAYER_REGEN), manager) != 0
        && (random(professionalism as i32) == 0 || random(person.loyalty() as i32) == 0)
    {
        covered!("sx15_1 manager retiring");
        frustrate();
    }
}

/// The settled-player bonus of `setup_frustration`.
pub(crate) unsafe fn settled_player_bonus(j: MatchPlayer, person: Staff, contract: usize) {
    let club = Club(j.club());
    let objects = read_usize(G_COMP_OBJECT_TABLE);
    if club.is_null() || contract == 0 || objects == 0 {
        return;
    }
    let division = club.division().addr();
    if division == 0 || read_usize(objects + 4 * read_u32(division) as usize) == 0 {
        return;
    }
    if exe::human_manager_is_human_club(club, 0, 1, 0, 0) == 0 && j.frustration() >= 5 {
        return;
    }
    let contract = Contract(contract);
    if contract.grievances() != 0 || contract.morale() <= 25 || exe::staff_is_transfer_listed_or_requested(person, 0usize) != 0 {
        return;
    }
    let state = read_usize(G_CLUB_STATE_TABLE).wrapping_add((read_i32(club.addr()) as usize).wrapping_mul(6));
    if read_u8(state + 5) != 0 || person.professionalism() <= 14 {
        return;
    }
    if random(person.loyalty() as i32) != 0 {
        j.set_frustration(j.frustration().wrapping_add(1));
    }
}

/// Commentary with the player as subject: `code` with his commentary id and side (the original pushes -1, -1, 0 for
/// the last three arguments).
pub(crate) unsafe fn narrate_match_player(call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32, j: MatchPlayer, code: u32) {
    let m = j.engine();
    call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code, m.addr() as u32, j.commentary_id() as u32, j.side() as u8 as u32, u32::MAX]);
}

/// The card shown to `j` after a dive or a reaction: yellow, second yellow, red or a ticking-off (cards 2, 3, 4 and
/// 9; anything else is not narrated). `factor` (the reaction only) scales the anger of his team-mates first
/// (`exe::cm3_match_engine_scale_side_anger_from_player`). random(8) ≠ 0 and `may_call_over` give, before the card,
/// "the referee calls him over", preceded by "off, off, off" (random(3) ≠ 0 and an English-speaking opposing club).
/// A second yellow or a red sends him off (`player_left_pitch_with`).
pub(crate) unsafe fn announce_card(j: MatchPlayer, card: u8, may_call_over: bool, react: bool, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let (code, factor) = match card {
        2 => (event::YELLOW_CARD, 0.85f32),
        3 => (event::SECOND_YELLOW_CARD, 0.75),
        4 => (event::SENT_OFF, 0.5),
        9 => (event::TICKING_OFF, 0.95),
        _ => return,
    };
    let m = j.engine();
    if react {
        exe::cm3_match_engine_scale_side_anger_from_player(m, j, factor);
    }
    if random(8) != 0 && may_call_over {
        if random(3) != 0 && opposing_club_speaks_english(j) {
            call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [event::SILENT_OFF_OFF_OFF, m.addr() as u32, 0, 0, u32::MAX]);
        }
        narrate_match_player(call, j, event::REFEREE_CALLS_PLAYER_OVER);
    }
    narrate_match_player(call, j, code);
    if card == 3 || card == 4 {
        covered!("sx15_2 sent off after the card");
        player_left_pitch_with(m, j, 0, call);
    }
}

/// Whether `j` loses his head: random(20 − aggression) = 0 with aggression at least 5 (x87: the f32 20.0 minus the f32
/// aggression, truncated).
pub(crate) unsafe fn loses_head(j: MatchPlayer) -> bool {
    random(ftol_x87(read_f32(rdata::F32_20) as f64 - j.aggression() as f64)) == 0 && j.aggression() as f64 >= read_f64(rdata::F64_5)
}

/// The English ten-yard rule after dissent (see `react_to_foul_decision_with`).
pub(crate) unsafe fn move_free_kick_back(j: MatchPlayer, card: u8, call: &mut dyn FnMut(usize, usize, [u32; 5]) -> u32) {
    let m = j.engine();
    let other = (j.side() == 0) as u32;
    if m.possession_side() as i32 != other as i32 || card == 0 || card == 9 {
        return;
    }
    if m.ball_y() <= 0 || m.ball_y() >= 11 {
        return;
    }
    if m.restart_type() != restart::FREE_KICK && m.restart_type() != restart::INDIRECT_FREE_KICK {
        return;
    }
    let competition = Fixture(m.r#match()).competition();
    if competition.is_null() || competition.nation().is_null() || read_u32(competition.nation().addr()) != read_u32(KEY_NATION_ENGLAND) {
        return;
    }
    covered!("sx15_2 free kick moved back");
    let y = if j.side() != 0 { m.ball_y() - 1 } else { m.ball_y() + 1 };
    m.set_ball_y(y.clamp(0, 11)); // sx15_2: one row towards his goal
    call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [event::FREEKICK_MOVED_BACK_10_YARDS, m.addr() as u32, u32::MAX, other, u32::MAX]);
    if exe::is_in_own_penalty_area(j.side() as u8, m.ball_x(), m.ball_y()) != 0 {
        if m.restart_type() == restart::FREE_KICK {
            call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [event::FREEKICK_BECOMES_INDIRECT, m.addr() as u32, u32::MAX, other, u32::MAX]);
        }
        m.set_restart_type(restart::INDIRECT_FREE_KICK);
    }
}

/// The opponent `j` picks a fight with, in his own grid cell, and the act: the first occupant of the other side (with
/// staff and player records) for whom an anger check passes (`exe::match_player_passes_anger_check` with the occupant
/// as target). Level 4: headbutt (his side's anger × 2.25, `provoke_confidence` 4.0/0.16). Level 3: spit when
/// random(1000, or 300 when `j`'s nation does not speak English) < 10 (× 2.5), otherwise by random(10): 0..3 kick, 4..8
/// punch, 9 elbow (× 2.0), all with 4.0/0.16. Level 2: shove (random(2) ≠ 0 or already squaring up) or square up
/// (× 1.15, 3.1/0.1). Returns (commentary, move, opponent), the opponent null when none.
pub(crate) unsafe fn pick_fight_opponent(j: MatchPlayer) -> (u32, u8, MatchPlayer) {
    let m = j.engine();
    let cell = m.cell(j.cell_x(), j.cell_y()).addr();
    let other = (j.side() == 0) as usize;
    let count = || read_i8(cell + grid_cell::OCCUPANT_COUNT + other);
    let (mut code, mut mv, mut target) = (u32::MAX, 0u8, MatchPlayer(0));
    let mut k = 0usize;
    while code == u32::MAX && (k as i32) < count() as i32 {
        let e = MatchPlayer(read_usize(cell + grid_cell::OCCUPANTS + (other * 11 + k) * 4));
        k += 1;
        if e.is_null() || e.staff().is_null() || e.player().is_null() {
            continue;
        }
        let provoke = |code_mv: (u32, usize), factor: f32, base: f64, step: f64| {
            exe::cm3_match_engine_scale_side_anger(m, e.side(), factor);
            provoke_confidence(e, base, step);
            (code_mv.0, code_mv.1 as u8, e)
        };
        if exe::match_player_passes_anger_check(j, 4, e) != 0 {
            (code, mv, target) = provoke((event::PLAYER_HEADBUTTS_OPPONENT, moves::HEADBUTT), 2.25, 4.0, read_f64(rdata::F64_0_16)); // f64 = 0.16
        } else if exe::match_player_passes_anger_check(j, 3, e) != 0 {
            let english = j.staff().nation().first_language() == language::ENGLISH;
            if random(if english { 1000 } else { 300 }) < 10 {
                (code, mv, target) = provoke((event::PLAYER_SPITS_AT_OPPONENT, moves::SPIT), 2.5, 4.0, read_f64(rdata::F64_0_16));
            } else {
                let act = match random(10) {
                    0..=3 => (event::PLAYER_KICKS_OPPONENT, moves::KICK_OPPONENT),
                    4..=8 => (event::PLAYER_PUNCHES_OPPONENT, moves::PUNCH),
                    _ => (event::PLAYER_ELBOWS_OPPONENT, moves::ELBOW),
                };
                (code, mv, target) = provoke(act, 2.0, read_f64(rdata::F64_4), read_f64(rdata::F64_0_16)); // sx15_2: the blows
            }
        } else if exe::match_player_passes_anger_check(j, 2, e) != 0 {
            let act = if random(2) != 0 || j.action() as usize == moves::SQUARE_UP {
                (event::PLAYER_PUSHES_OPPONENT, moves::SHOVE)
            } else {
                (event::PLAYER_SQUARES_UP_TO_OPPONENT, moves::SQUARE_UP)
            };
            (code, mv, target) = provoke(act, 1.15, read_f64(rdata::F64_3_1), read_f64(rdata::F64_0_1));
        }
    }
    (code, mv, target)
}

/// The referee's verdict on a fight: `severity` is added to every pending incident of `j`; when he has none, a new
/// incident (`j`, `target`, `severity`, the move, the card) is appended (11-byte entries from
/// `engine::PENDING_INCIDENTS`).
pub(crate) unsafe fn queue_fight_incident(m: Engine, j: MatchPlayer, target: MatchPlayer, card: u8, mv: u8, severity: i8) {
    let entry = |k: i8| Engine((m.addr() as isize + 11 * k as isize) as usize);
    let mut found = false;
    for k in 0..m.pending_incident_count() {
        if entry(k).pending_incidents() == j.addr() {
            entry(k).set_pending_incident_severity(entry(k).pending_incident_severity().wrapping_add(severity));
            found = true;
        }
    }
    if found {
        return;
    }
    let e = entry(m.pending_incident_count());
    e.set_pending_incidents(j.addr());
    e.set_pending_incident_victim(target.addr());
    e.set_pending_incident_reason(card as i8);
    e.set_pending_incident_play(mv as i8);
    e.set_pending_incident_severity(severity); // sx15_2: the new incident's severity
    m.set_pending_incident_count(m.pending_incident_count() + 1);
}

/// The importance factor (x87 doubles) of the match for the frustration: a national side 5.0; with a contract,
/// (morale × 0.005 + 1.0) × the squad status factor (status 1: 0.3, 2: 0.5, 3: 0.75, otherwise 3.0); otherwise 1.0.
pub(crate) unsafe fn match_importance(own: Club, contract: usize) -> f64 {
    if exe::database_is_national_team(own) != 0 {
        return 5.0;
    }
    if contract == 0 {
        return read_f64(rdata::F64_1);
    }
    let contract = Contract(contract);
    let status = match contract.squad_status() >> 4 {
        1 => read_f64(rdata::F64_0_3),
        2 => read_f64(rdata::F64_0_5),
        3 => read_f64(rdata::F64_0_75),
        _ => read_f64(rdata::F64_3),
    };
    (contract.morale() as f64 * read_f64(rdata::F64_0_005) + read_f64(rdata::F64_1)) * status
}

/// The stake of the match (`bl` of the original): with the home mark on the fixture, (the competition's reputation +
/// the opponent's reputation / 500) / 2, otherwise the competition's reputation byte; +10 when his club has the
/// opponent as a rival. A fixture whose competition id has no object becomes a friendly (the fixture's competition id
/// and object are rewritten to `KEY_CLUB_COMP_FRIENDLY`); −10 when his club is no longer in contention
/// (`exe::comp_is_club_still_in_contention`).
pub(crate) unsafe fn match_stake(j: MatchPlayer, engine: Engine) -> i8 {
    let fixture = Fixture(engine.r#match());
    let side = j.side();
    let own = fixture_club_of_side(fixture, side);
    let opponent = fixture_club_of_side(fixture, (side == 0) as i8);
    let competition = fixture.competition().addr();
    let mut stake = if fixture.home_side_mark() != 0 {
        ((read_i16(competition + competition::REPUTATION) as i32 + opponent.reputation() as i32 / 500) / 2) as i8
    } else {
        read_i8(competition + competition::REPUTATION)
    };
    if has_rival(own, opponent.addr()) {
        stake = stake.wrapping_add(10);
    }
    let comp_id = fixture.comp_id();
    let objects = read_usize(G_COMP_OBJECT_TABLE);
    if comp_id > -1 && read_usize(objects + 4 * comp_id as usize) == 0 {
        covered!("sx15_1 fixture becomes a friendly");
        let friendly = read_u32(KEY_CLUB_COMP_FRIENDLY);
        write_u32(fixture.addr(), friendly);
        write_usize(fixture.addr() + fixture::COMPETITION, read_usize(G_CLUB_COMP_TABLE).wrapping_add((friendly as usize).wrapping_mul(0x6b)));
    }
    let comp_id = Fixture(engine.r#match()).comp_id();
    if comp_id > -1 && exe::comp_is_club_still_in_contention(read_usize(objects + 4 * comp_id as usize), own) == 0 {
        stake = stake.wrapping_sub(10);
    }
    stake
}

/// Whether the club of the side opposite to `j` (side 0: the away club, otherwise the home club) has a nation whose
/// first language is English: the referee's "off, off, off" line is only said for those.
pub(crate) unsafe fn opposing_club_speaks_english(j: MatchPlayer) -> bool {
    let fixture = Fixture(j.engine().r#match());
    let club = if j.side() == 0 { fixture.away_club() } else { fixture.home_club() };
    let nation = club.nation();
    !nation.is_null() && nation.first_language() == language::ENGLISH
}

/// The provoked opponent's confidence (`match_player::CONFIDENCE`, f32): (`base` − temperament × `step`) × confidence,
/// floored at 2 × (25 − temperament) and capped at 100 (x87: the product kept unrounded for the comparisons).
pub(crate) unsafe fn provoke_confidence(e: MatchPlayer, base: f64, step: f64) {
    let temperament = e.staff().temperament() as i32;
    let mut v = (base - temperament as f64 * step) * e.confidence() as f64;
    let floor = ((25 - temperament) * 2) as f32;
    if v <= floor as f64 {
        v = floor as f64;
    }
    e.set_confidence(v as f32);
    if v > read_f64(rdata::F64_100) {
        e.set_confidence(100.0);
    }
}

/// `v` moved toward `target` by at most `step` (never past it).
pub(crate) fn approach(v: i32, target: i32, step: i32) -> i32 {
    if v > target {
        target.max(v.wrapping_sub(step))
    } else {
        target.min(v.wrapping_add(step))
    }
}

/// Comparers: the facing test value against value; the rest only the original (they change the hinter; proved on the
/// emulator).
pub(crate) unsafe extern "C" fn compare_glyph_hint_collect_stem_widths_checked(h: GlyphHinter, g: HintGlyph, figure: i16, a4: i32, xw: usize, xc: usize, yw: usize, yc: usize) -> i32 {
    original_fn::<unsafe extern "C" fn(GlyphHinter, HintGlyph, i16, i32, usize, usize, usize, usize) -> i32>(IDX_GLYPH_HINT_COLLECT_STEM_WIDTHS_CHECKED)(h, g, figure, a4, xw, xc, yw, yc)
}
