use super::*;

/// Port of `exe::cm3_match_engine_ball_out_of_play` with commentary injected: releases the ball and, if out of play, sets the restart (throw-in/goal
/// kick/corner) and side, narrates and returns 1; 0 in play.
pub(crate) unsafe fn ball_out_with(this: Engine, side_b: u8, call: AddEventCall) -> u8 {
    if this.restart_type() != restart::OPEN_PLAY {
        return 1;
    }
    if this.possession_side() != -1 {
        this.set_possession_side(-1);
    }
    let owner = this.ball_holder();
    if !owner.is_null() {
        exe::match_player_release_possession(owner);
    }
    let (x, y) = (this.ball_x(), this.ball_y());
    let commentator = this.commentator();
    let (stopped, quem, code): (u8, u8, u32) = if !(0..9).contains(&x) {
        let r = (side_b == 0) as u8;
        (2, r, 0x1f76)
    } else if y < 0 {
        if side_b == 1 { (4, 0, 0x1f77) } else { (3, 1, 0x1f75) }
    } else if y >= 0xc {
        if side_b == 1 { (3, 0, 0x1f75) } else { (4, 1, 0x1f77) }
    } else {
        return 0;
    };
    this.set_restart_type((stopped) as i8);
    this.set_possession_side((quem) as i8);
    call(commentator, [code, this.addr() as u32, u32::MAX, quem as u32, u32::MAX, u32::MAX, 0]);
    1
}

/// Player `j` attempts the play against the opponent's `forca` (height `altura`, `estilo` which goes to the narration,
/// `forte` in the air): `0x70dfd0` (ret 0x10, `match_pl.cpp`) with the calls that touch things outside the engine
/// injected. Returns 1 if the play resolved on him, 0 if not.
///
/// Injected: `0x6d6f70` narrates, `0x716e10` tires, `0x6cd770` the ball breaks loose, `0x6f0630` control; and those
/// inside the leaving-the-pitch path.
///
/// The side's goalkeeper, the taker (`+0xf582`) and, on the side without the ball, anyone with `+0x10d` zeroed do not
/// play. The attack is a random draw by the engine's `+0x8ea9` (300, 400, 500, 1000, 1800), divided by height + 1. With
/// the ball on his own side (`+0x8eab`) and random draw(attack + 100) == 0: 0x1f5e, −300 in `+0x4782` and the ball
/// breaks loose.
///
/// Otherwise the move and the attribute as in `0x6f5c30`, but by `+0x8ea9` (4: control 1 with the goalkeeper's `+0x11c`
/// or 0x15 with `+0x144`; for non-goalkeepers 0x24 with `+0x162`; 3 by random draw(4) control; otherwise 0x29 with
/// `+0x16c`; the header 0x25 counts double `+0x164`). With `forte` the attribute counts 85%. The score is random
/// draw(attribute) − `forca` / 3 − attack: below −100 he only gains random draw(2) in `+0x2b`; negative, nothing. Hard
/// foul: `forca` > random draw(150) + 200.
///
/// The referee looks at the foul (`0x6cfca0`): 1 in 5, with no hard foul, records it (`0x6bb9a0`) and carries on
/// without punishment; otherwise punishes (`0x6cfd10`, as in `0x6f5c30`, but the penalty only takes 500 from `+0x35`).
///
/// Without punishment: a score of 400 wins (`+0x1e` in `+0x35`, `+0x12`, `+0x2b`; 0x1ffe from the D, 0x21d6 in the air,
/// 0x1f66/0x1f65 with the style; `0x6f0630`; marks the move); otherwise the side's goalkeeper narrates 0x1fe7; from the
/// D with a score above 200, 0x1ffd and the ball breaks loose with no shooter; otherwise 0x21d8/0x1f85/0x1f84 and the
/// ball breaks loose (random draw(3)). In those three: `+0x14` in `+0x35`, `+0x12`, marks the move and random draw(2) +
/// 1 in `+0x2b`.
pub(crate) unsafe fn play_with(j: MatchPlayer, strength: i16, height: f32, style: i8, strong: u8, call: &mut dyn FnMut(u32, u32, [u32; 5]) -> u32) -> u8 {
    let special: unsafe extern "stdcall" fn(i8) -> u8 = core::mem::transmute(FN_IS_UNDISPUTED_ACTION_CODE as usize);
    let zero = |p: u32| (read_i8(p + match_player::SIDE) == 0) as u32;
    let m = j.engine();
    // the commentary’s seventh argument goes in the high part of the code (see `dispatch_tackle_calls`)
    let narrar7 = |call: &mut dyn FnMut(u32, u32, [u32; 5]) -> u32, code: u32, a3: u32, a4: u32, a5: u32, a7: i8| {
        call(FN_MATCH_EVENTS_ADD_EVENT, m.commentator(), [code | (a7 as u8 as u32) << 16, m.addr() as u32, a3, a4, a5]);
    };
    let narrate = |call: &mut dyn FnMut(u32, u32, [u32; 5]) -> u32, code: u32, a3: u32, a4: u32, a5: u32| narrar7(call, code, a3, a4, a5, 0);
    let area_of = |p: u32, lado1: bool| {
        (2..=6).contains(&read_i8(p + match_player::CELL_X)) && if lado1 { (10..=11).contains(&read_i8(p + match_player::CELL_Y)) } else { (0..=1).contains(&read_i8(p + match_player::CELL_Y)) }
    };
    let in_the_box = || area_of(j.addr(), j.side() == 1);
    let espirra = |call: &mut dyn FnMut(u32, u32, [u32; 5]) -> u32, spread: i32, shooter: u32| {
        call(FN_CM3_MATCH_ENGINE_MOVE_BALL_TO_CELL, m.addr(), [((j.cell_x() as u8) as u32), ((j.cell_y() as u8) as u32), (spread as u8 as u32) | ((j.side() as u8) as u32) << 8, 0, shooter as u32]);
    };
    if exe::cm3_match_engine_get_goalkeeper(m, j.side()) == j.addr() || m.ball_holder() == j {
        return 0;
    }
    if m.possession_side() != j.side() && j.moment_work_rate() == 0 {
        return 0;
    }
    let mut attack: i32 = match m.ball_height() {
        0 => random(300),
        1 => random(400),
        2 => random(500),
        3 => random(1000),
        4 => random(0x708),
        _ => {
            // simplification: the original routine shows the “Error” box (version, file, line 0x4755); +0x8ea9
            // outside 0..4 does not happen in the game
            write_u32(G_MOUSE_LEFT_BUTTON_DOWN, 0);
            return 0;
        }
    };
    let st = height as f64 + 1.0;
    if st > 0.0 {
        attack = ftol(attack as i16 as f64 / st);
    }
    if m.last_possession_side() == j.side() {
        if random(attack as i16 as i32 + 100) != 0 {
            return 0;
        }
        covered!("play ball on own side");
        narrate(call, event::SCATTER_INTERCEPT, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
        m.set_momentum_a((m.momentum_a()).wrapping_sub(300));
        let r = random(m.ball_roll() as i32);
        espirra(call, r.wrapping_add(1), j.addr());
        return 1;
    }
    // the move and the attribute
    let em_area = in_the_box();
    let choose = || -> (i16, i16) {
        if m.ball_height() == ball_height::IN_THE_AIR {
            if exe::cm3_match_engine_get_player_position(m, j) == 1 { (j.move_skill(moves::GOALKEEPER_CATCH), 1) } else { (j.move_skill(moves::JUMP_FOR_BALL), 0x15) }
        } else if exe::cm3_match_engine_get_player_position(m, j) != 1 {
            (j.move_skill(moves::INTERCEPT), 0x24)
        } else if m.ball_height() == ball_height::CHEST_HEIGHT && random(4) != 0 {
            (j.move_skill(moves::GOALKEEPER_CATCH), 1)
        } else {
            (j.move_skill(moves::GOALKEEPER_SMOTHER), 0x29)
        }
    };
    let (mut value, lance) = if em_area && exe::cm3_match_engine_get_player_position(m, j) == 1 {
        choose()
    } else {
        let ficha5c = j.staff().sportsmanship() as i32;
        if random(em_area as i32 * 500 + 100 + ficha5c * 200) != 0 {
            choose()
        } else {
            covered!("play handball");
            ((j.move_skill(moves::HANDBALL)).wrapping_shl(1), 0x25)
        }
    };
    if strong != 0 {
        covered!("play strong");
        value = ftol(value as f64 * 0.85) as i16;
    }
    let v = random(value as i32);
    let rating = (v - strength as i32 / 3 - attack) as i16;
    if rating < -100 {
        covered!("play very low rating");
        j.set_busy((((j.busy() as u8)).wrapping_add(random(2) as u8)) as i8);
        return 0;
    }
    if rating < 0 {
        return 0;
    }
    let foul_strong = strength as i32 > random(0x96) + 0xc8;
    let (mut cartao, mut grav) = (0u8, 0u8);
    let mut t = exe::cm3_match_engine_referee_check_foul(m, j, lance as u16, &mut cartao, &mut grav);
    if t != 0 {
        if random(5) == 0 && !foul_strong {
            covered!("play foul recorded");
            exe::cm3_match_engine_set_pending_foul(m, lance as u16, j.addr() as u32, 0, 0, t, j.cell_x() as u8 , j.cell_y() as u8 , cartao, grav);
        } else {
            // the foul with a punishment
            covered!("play foul punished");
            let mut weight = 0f32;
            exe::cm3_match_engine_referee_decide_booking(m, j, &mut t, cartao as i8, grav as i8, foul_strong as u8, &mut weight);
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
                        0 => narrate(call, event::PENALTY_APPEAL_TURNED_BUT_GIVEN_BY_LINESMAN, u32::MAX, zero(j.addr()), u32::MAX),
                        1 => narrate(call, event::PENALTY_APPEAL_GIVEN_ALSO_BY_LINESMAN, u32::MAX, zero(j.addr()), u32::MAX),
                        _ => {}
                    }
                }
                covered!("play penalty");
                sound = 0x1f7a;
                m.set_restart_type(restart::PENALTY);
                m.set_fouled_player(0);
                j.set_match_rating((j.match_rating()).wrapping_sub(500));
            } else {
                sound = 0x1f79;
                m.set_restart_type(restart::FREE_KICK);
            }
            m.set_ball_x(((j.cell_x() as u8)) as i8);
            m.set_ball_y(((j.cell_y() as u8)) as i8);
            m.set_possession_side((zero(j.addr()) as u8) as i8);
            m.set_ball_holder(MatchPlayer((0) as u32));
            if sound == 0x1f7a {
                narrate(call, event::RESTART_PENALTY, u32::MAX, zero(j.addr()), u32::MAX);
            }
            let sent_off = matches!(t, 3..=6);
            if colour > -1 {
                if random(4) == 0 {
                    let a = random(grav as i8 as i32);
                    if a > random(0x14) {
                        let fixture = m.r#match();
                        let club = Club(read_usize(fixture + if j.side() == 0 { 0x20 } else { 0x1c }));
                        let k = club.nation();
                        if !k.is_null() && k.first_language() == 8 {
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
                    narrate(call, sound, u32::MAX, zero(j.addr()), u32::MAX);
                } else {
                    if t == 7 {
                        narrate(call, event::RESTART_INDIRECT_FREEKICK, c.commentary_id() as u32 , zero(j.addr()), u32::MAX);
                    } else {
                        narrate(call, sound, u32::MAX, zero(j.addr()), u32::MAX);
                    }
                    if sound == 0x1f79 {
                        let far = (c.side() == 1 && c.cell_y() < 4) || (c.side() == 0 && c.cell_y() > 7);
                        if t == 7 {
                            if far && !area_of(c.addr(), j.side() == 1) {
                                narrate(call, event::FREE_KICK_CHANCE_INDIRECT, c.commentary_id() as u32 , zero(j.addr()), u32::MAX);
                            }
                        } else if far {
                            narrate(call, if (2..=6).contains(&j.cell_x()) { event::FREE_KICK_CHANCE_CENTRAL } else { event::FREE_KICK_CHANCE_WIDE }, c.commentary_id() as u32 , zero(j.addr()), u32::MAX);
                        }
                    }
                }
            }
            if special(lance as i8) == 0 {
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
    let half_lua = j.cell_x() == 4 && (j.cell_y() == 0 || j.cell_y() == 11);
    if rating >= 400 {
        // venceu
        covered!("play won");
        j.set_match_rating((j.match_rating()).wrapping_add(0x1e));
        j.set_balls_contested((j.balls_contested()).wrapping_add(1));
        j.set_busy((((j.busy() as u8)).wrapping_add(1)) as i8);
        if half_lua {
            narrate(call, event::BLOCKED_ON_LINE, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
        } else if strong != 0 {
            narrar7(call, event::WALL_BLOCKS_SHOT, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX, style);
        } else if style == 5 {
            narrar7(call, event::BLOCK_SHOT_HEADER, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX, 5);
        } else {
            narrar7(call, event::BLOCK_SHOT, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX, style);
        }
        call(FN_MATCH_PLAYER_TAKE_POSSESSION, j.addr(), [0; 5]);
        j.set_action((lance) as u16);
        return 1;
    }
    if exe::cm3_match_engine_get_goalkeeper(m, j.side()) == j.addr() {
        covered!("play goalkeeper");
        narrate(call, event::GOALKEEPER_BLOCK, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
    } else if half_lua && rating > 200 {
        covered!("play arc");
        narrate(call, event::CLEARED_OFF_LINE, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX);
        m.set_momentum_a((m.momentum_a()).wrapping_sub(300));
        espirra(call, random(3), 0);
    } else {
        covered!("play lost");
        if strong != 0 {
            narrar7(call, event::WALL_DEFLECTS_SHOT, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX, style);
        } else if style == 5 {
            narrar7(call, event::RICHOCHET_SHOT_HEADER, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX, 5);
        } else {
            narrar7(call, event::RICHOCHET_SHOT, j.commentary_id() as u32 , (j.side() as u8) as u32 , u32::MAX, style);
        }
        m.set_momentum_a((m.momentum_a()).wrapping_sub(300));
        espirra(call, random(3), j.addr());
    }
    j.set_match_rating((j.match_rating()).wrapping_add(0x14));
    j.set_balls_contested((j.balls_contested()).wrapping_add(1));
    j.set_busy((((j.busy() as u8)).wrapping_add(random(2).wrapping_add(1) as u8)) as i8);
    j.set_action((lance) as u16);
    1
}

pub(crate) use crate::conteiner::{abrir_no_conteiner, buscar_no_conteiner, posicao_no_conteiner as position_in_container};

// simplification: the container opens files, allocates 650 KB per item and reads from disk; without its own comparison,
// validated by the career (Rust x original; the database and the histories pass through here all the time) and
// by the filler save above 2 GB.

/// Port of `exe::match_day_apply_post_match_player_changes` (cdecl, match_day.cpp) with calls injected: post-match updates for both sides' players (news,
/// contract flags, manager ratings). For the two sides of the match record `t` (club at t+0 / t+4; side at t + side x
/// 0x625): the 20 players (rows of 0x49 from +0x1c5; person at -0x35) with a player sheet (+0x61) and from the database
/// (id < [0xae2364]).
///
/// With the match's competition ([[0xadadfc][+0]]+8), the competition's club (+0x57 = match+0x14) and without +0x4c in
/// the record: by contract (`exe::contract_manager_get_contract_for_club`) of type 0x10/0x20/0x30, the test `exe::shortlist_manager_find_club_shortlist_entry`/`exe::human_manager_is_human_club`, rating +3 above 5000 and
/// above 1.1 x +0x18e (or +7 above 0.9 x, or the player sheet's +5 above 0.024 x), +0 up to 6, the side's score not
/// above the other's, random(10) + 5 < rating 1 (`exe::comp_stats_get_player_stat`) and random(10) above the player sheet's +0x45, and rating
/// 0x11 within 0.2 of the competition's average ([0xb74350]+0x10 / +0x18, or 6.8): news item `exe::media_create_player_media_story` type 0x11.
///
/// Also with 0x76d940, +0 from 9 upward, the side's score not below the other's, random(5) + 2 < rating 1 and still no
/// news item 0x34 in the match: with rating 0x11 above random(9) x 0.1 + average + 0.5, 0x744240 (0x34). Then it copies
/// into the player sheet +0x45, +0xb, +9, +0xd (from -4, +3, +5, +7).
///
/// Two clubs of the same nation (+0x53) and -8 in the row: with `get_stat` non-zero, the previous club (+0x1a) of another
/// nation (+0x76), the player sheet's +0xb above 5750, +0x57 above 10, +0x59 below 15, +0x5c or +0x5d below 10 and
/// random(3) == 0 (of the club itself [0x9cf300]) or random(10) == 0: 0x20 in the contract (`set_flags`).
///
/// Finally the manager (person at +0x184): his player sheet (+0x69) gets +0x188/+0x18a/+0x18c in +0xa/+8/+0xc, and the
/// assistant (+0xd3) and the 5 of +0x19f gain a quarter of the difference (between 1 and 10000); the club's +0x80 =
/// +0x18e.
pub(crate) unsafe fn post_match_players_with(fixture: u32, t: u32, call: &mut dyn FnMut(u32, u32, [u32; 5]) -> u32) {
    let fixture = Fixture(fixture);
    let ch = core::cell::RefCell::new(call);
    let register = |r: u32, pa: u32, t: u32| (ch.borrow_mut())(0x5afe00, r, [pa as u32, t as u32, 0, 0, 0]);
    let news = |n: u32, p: u32, c: u32, tp: u32, pa: u32, z: u32| (ch.borrow_mut())(0x72c1f0, n, [p as u32, c as u32, tp, pa as u32, z]);
    let news_34 = |n: u32, p: u32, c: u32, tp: u32, pa: u32| (ch.borrow_mut())(0x744240, n, [p as u32, c as u32, tp, pa as u32, 0]);
    let por_20 = |c: u32, f: u32| (ch.borrow_mut())(0x867560, c, [f, 0, 0, 0, 0]);
    // simplification: 0x7c1e30 (returns floating point) also reaches 0x68d0d0 in 3 levels, stays direct
    let contract = |n: u32, p: u32, c: u32| (ch.borrow_mut())(0x4cf5f0, n, [p as u32, c as u32, 0, 0, 0]) as u32;
    let test_600a50 = |c: u32, a: u32, b: u32, d: u32, e: u32| (ch.borrow_mut())(0x600a50, 0, [c as u32, a, b, d, e]) as i32;
    let g = |a: u32| read_usize(a);
    let read = |a: u32| read_i32(a);
    let w = |a: u32| read_i16(a);
    let ub = |a: u32| read_u8(a) as i32;
    let club_of = |id: i32| (g(G_CLUB_TABLE) as i32 + id as i32 * (club::SIZE as i32)) as u32;
    let average = || {
        let b = g(G_PLAYER_STATS);
        let d = read_f64(b + player_stats_fields::RATED_COUNT);
        if d != 0.0 { read_f64(b + player_stats_fields::RATING_SUM) / d } else { 6.8 }
    };
    let esp = exe::national_teams_is_finals_comp(g(G_NATIONAL_TEAMS), (read(fixture.addr() + fixture::COMPETITION) as u32) as u32 as u32);
    if read_u8(G_ATTRIBUTE_MASKING_ENABLED) != 0 && g(G_FOG_OF_WAR) != 0 {
        register(g(G_FOG_OF_WAR), fixture.addr(), t);
    }
    let comp = if read(fixture.addr()) > -1 { g(g(g(G_COMP_OBJECT_TABLE) + read(fixture.addr()) as u32 * 4) + 8) } else { 0 };
    let mut ja_34 = false;
    for side in 0..2u32 {
        let club = Club(club_of(read(t + 4 * side)));
        let ts = MatchRecord(t + side * match_record::SIDE_SIZE);
        let other = t + (side == 0) as u32 * 0x625;
        let scoreboard = |r: u32| ub(r + match_record::HOME_SHOOTOUT_GOALS) + ub(r + match_record::HOME_TEAM);
        for k in 0..20u32 {
            let row = ts.addr() + match_record::ROW_MATCH_GRADE + k * 0x49;
            let id = read(row - 0x35);
            if id == -1 {
                continue;
            }
            let p = (g(G_STAFF_TABLE) as i32 + id as i32 * (staff::SIZE as i32)) as u32;
            if read_usize(p + staff::PLAYER) == 0 || (p != 0 && read(p) >= read(G_STAFF_COUNT)) {
                continue;
            }
            if comp != 0 && read(fixture.addr() + fixture::COMPETITION) == (club.division().addr() as i32) && *((t + match_record::NO_STATISTICS) as *const u8) == 0 {
                let c = contract(g(G_CONTRACT_MANAGER), p, club.addr());
                let nota1 = exe::comp_stats_get_player_stat(comp, read_usize(p + staff::PLAYER), 1);
                let nota11 = exe::comp_stats_get_player_stat(comp, read_usize(p + staff::PLAYER), 0x11);
                if c != 0 && matches!(read_u8(c + contract::SQUAD_STATUS) & 0xf0, 0x10 | 0x20 | 0x30) {
                    let x = ShortlistSlot(exe::shortlist_manager_find_club_shortlist_entry(g(g(G_TRANSFER_MANAGER) + transfer_manager_fields::SHORTLIST_MANAGER), club, p, 0, 0));
                    let passes = test_600a50(club.addr(), 0, 1, 0, 0) != 0 || (!x.is_null() && read(x.addr() + shortlist_slot::TARGET_STAFF_ID) == read(p));
                    let d = w(ts.addr() + match_record::HOME_SIDE_REPUTATION) as f64;
                    if passes
                        && w(row + 3) > 0x1388
                        && (d * 1.1 < w(row + 3) as f64 || d * 0.9 < w(row + 7) as f64 || d * 0.024 < w(read_usize(p + staff::PLAYER) + 5) as f64)
                        && *(row as *const u8) <= 6
                        && scoreboard(ts.addr()) <= scoreboard(other)
                        && ((random(10) + 5) as f64) < nota1
                        && (read_i8(read_usize(p + staff::PLAYER) + player_sheet::PLAYER_MORALE) as i32) < random(10)
                        && average() + 0.2 > nota11
                        && average() - 0.2 < nota11
                    {
                        covered!("players news 0x11");
                        news(g(G_MEDIA), p, club.addr(), 0x11, fixture.addr(), 0);
                    }
                }
            }
            if esp != 0 && comp != 0 && *((t + match_record::NO_STATISTICS) as *const u8) == 0 {
                let nota1 = exe::comp_stats_get_player_stat(comp, read_usize(p + staff::PLAYER), 1);
                if read_u8(row) >= 9 && scoreboard(ts.addr()) >= scoreboard(other) && ((random(5) + 2) as f64) < nota1 && !ja_34 {
                    let m = average();
                    let nota11 = exe::comp_stats_get_player_stat(comp, read_usize(p + staff::PLAYER), 0x11);
                    let r = random(9);
                    if r as f64 * 0.1 + m + 0.5 < nota11 {
                        covered!("players news 0x34");
                        news_34(g(G_MEDIA), p, club.addr(), 0x34, fixture.addr());
                        ja_34 = true;
                    }
                }
            }
            let f = read_usize(p + staff::PLAYER);
            write_u8(f + player_sheet::PLAYER_MORALE, read_u8(row - 4));
            write_i16(f + player_sheet::CURRENT_REPUTATION, w(row + 3));
            write_i16(read_usize(p + staff::PLAYER) + 9, w(row + 5));
            write_i16(read_usize(p + staff::PLAYER) + player_sheet::WORLD_REPUTATION, w(row + 7));
            if read(club_of(read(t)) + club::NATION) == read(club_of(read(t + 4)) + club::NATION) && *((row - 8) as *const u8) != 0 {
                let v = exe::playerstats_get_stat(g(G_PLAYER_STATS), read_usize(p + staff::PLAYER), 6, 0xb, 6.5);
                let previous = Nation(read_usize(p + staff::NATION));
                let nation = club.nation();
                let f = read_usize(p + staff::PLAYER);
                if !(v == 0.0 || v.is_nan())
                    && !previous.is_null()
                    && !nation.is_null()
                    && previous.actual_region() != nation.actual_region()
                    && f != 0
                    && w(f + player_sheet::CURRENT_REPUTATION) > 0x1676
                    && read_i8(p + staff::AMBITION) > 0xa
                    && read_i8(p + staff::LOYALTY) < 0xf
                    && (read_i8(p + staff::SPORTSMANSHIP) < 0xa || read_i8(p + staff::TEMPERAMENT) < 0xa)
                    && ((read(previous.addr()) == read(KEY_NATION_FRANCE) && random(3) == 0) || random(10) == 0)
                {
                    let c = contract(g(G_CONTRACT_MANAGER), p, club.addr());
                    if c != 0 && exe::staff_contract_get_flags(c) & 0x20 == 0 {
                        covered!("players mark 0x20");
                        por_20(c, 0x20);
                    }
                }
            }
        }
        // the manager and the assistants
        let id = read(ts.addr() + match_record::HOME_MANAGER_ID);
        if id > -1 {
            covered!("players manager");
            let manager = Staff((g(G_STAFF_TABLE) as i32 + id as i32 * (staff::SIZE as i32)) as u32);
            let (mut da, mut db, mut dc) = (0i16, 0i16, 0i16);
            if !manager.is_null() && !manager.non_player().is_null() {
                let f = manager.non_player();
                da = w(ts.addr() + match_record::HOME_MANAGER_CURRENT_REPUTATION).wrapping_sub(w(f.addr() + non_player::CURRENT_REPUTATION));
                f.set_current_reputation(w(f.addr() + non_player::CURRENT_REPUTATION).wrapping_add(da));
                let f = manager.non_player();
                db = w(ts.addr() + match_record::HOME_MANAGER_HOME_REPUTATION).wrapping_sub(w(f.addr() + 8));
                write_i16(f.addr() + 8, w(f.addr() + 8).wrapping_add(db));
                let f = manager.non_player();
                dc = w(ts.addr() + match_record::HOME_MANAGER_WORLD_REPUTATION).wrapping_sub(w(f.addr() + non_player::WORLD_REPUTATION));
                f.set_world_reputation(w(f.addr() + non_player::WORLD_REPUTATION).wrapping_add(dc));
            }
            for k in -1i32..5 {
                let aux = Staff(if k == -1 { club.assistant_manager() } else { g(club.addr() + club::COACHES + k as u32 * 4) });
                if aux.is_null() || aux == manager || aux.non_player().is_null() {
                    continue;
                }
                for (o, dv) in [(0xa, da), (8, db), (0xc, dc)] {
                    let f = aux.non_player();
                    let v = w(f.addr() + o).wrapping_add(ftol(dv as f64 * 0.25) as i16);
                    write_i16(f.addr() + o, v);
                    let f = aux.non_player();
                    write_i16(f.addr() + o, w(f.addr() + o).clamp(1, 10000));
                }
            }
        }
        club.set_reputation(w(ts.addr() + match_record::HOME_SIDE_REPUTATION));
    }
}

pub(crate) static mut ORIGINAIS: [u32; N as usize] = [0; N as usize];
pub(crate) static SCOREBOARD: Scoreboard = Scoreboard::new("engine");

/// Returns original routine i (the bytes saved before the detour) as a function pointer of type F.
pub(crate) unsafe fn original_fn<F: Copy>(i: u32) -> F {
    core::mem::transmute_copy(&(ORIGINAIS[i as usize] as usize))
}

// --- record and replay: 0x6f5c30 (3.9 KB, draws and changes players) called by 0x6cd330 ---
//
// In comparison mode the original runs and each of its calls to 0x6f5c30 goes onto the tape (port below, only
// during this comparison); the Rust copy receives the recorded return value and effect (0x6f5c30 changes the
// next players in the list, which the original skips). In the self-test (synthetic players) the port
// responds synthetically, without running the real routine.

pub(crate) static MATCH_PLAYER_RESPOND_TRAMPOLINE: AtomicU32 = AtomicU32::new(0);
pub(crate) static RECORD_6F5C30: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub(crate) static SYNTHETIC: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

// 0x6f5c30: sub esp, 0x218
pub(crate) const PROLOGUE_6F5C30: Prologue = Prologue { address: 0x6f5c30, bytes: &[0x81, 0xec, 0x18, 0x02, 0x00, 0x00] };

/// Hook entry for `exe::match_player_try_intercept_ball`: synthetic result in self-test, tape recording, or the comparer around the original.
pub(crate) unsafe extern "thiscall" fn respond_hook(p: u32, a: u32, b: u32, c: u32, d: u32) -> u8 {
    use std::sync::atomic::Ordering::Relaxed;
    let rodar = || {
        if SYNTHETIC.load(Relaxed) {
            (p as u32 ^ a ^ b.wrapping_mul(3) ^ c.wrapping_mul(5) ^ d.wrapping_mul(7)) >> 4 & 1
        } else {
            let f: unsafe extern "thiscall" fn(u32, u32, u32, u32, u32) -> u8 = core::mem::transmute(MATCH_PLAYER_RESPOND_TRAMPOLINE.load(Relaxed) as usize);
            f(p, a, b, c, d) as u32
        }
    };
    if SYNTHETIC.load(Relaxed) {
        if RECORD_6F5C30.load(Relaxed) && is_recording() {
            return call_recording(FN_MATCH_PLAYER_TRY_INTERCEPT_BALL, p, [a, b, c, d, 0], rodar) as u8;
        }
        return rodar() as u8;
    }
    // the comparison of 0x6f5c30 (128th batch): its hook is this port. It is only called by
    // 0x6cd330 (`search_on_side`), whose comparison records it as a unit: the comparison runs inside
    // of the unit (nested, with the outer tape saved)
    let comparar = || compare_respond(MatchPlayer(p), a, b, c, d, &rodar) as u32;
    if RECORD_6F5C30.load(Relaxed) && is_recording() {
        return call_recording(FN_MATCH_PLAYER_TRY_INTERCEPT_BALL, p, [a, b, c, d, 0], comparar) as u8;
    }
    if is_recording_top_level() {
        return rodar() as u8;
    }
    comparar() as u8
}

compare_reader!(compare_ler_8ea7, ler_8ea7, IDX_LER_8EA7 as u32);
compare_reader!(compare_ler_8ea8, ler_8ea8, IDX_LER_8EA8 as u32);
compare_reader!(compare_ler_8ea9, ler_8ea9, IDX_LER_8EA9 as u32);
compare_reader!(compare_ler_8eaa, ler_8eaa, IDX_LER_8EAA as u32);
compare_reader!(compare_ler_8eb2, ler_8eb2, IDX_LER_8EB2 as u32);
compare_recorder!(compare_gravar_8ea9, gravar_8ea9, IDX_GRAVAR_8EA9 as u32, 0x8ea9, u8);
compare_recorder!(compare_gravar_8ea7, gravar_8ea7, IDX_GRAVAR_8EA7 as u32, 0x8ea7, u8);
compare_recorder!(compare_gravar_8ea8, gravar_8ea8, IDX_GRAVAR_8EA8 as u32, 0x8ea8, u8);
compare_recorder!(compare_gravar_8eaa, gravar_8eaa, IDX_GRAVAR_8EAA as u32, 0x8eaa, u8);
compare_recorder!(compare_write_8ed8, write_8ed8, IDX_WRITE_8ED8 as u32, 0x8ed8, u16);

compare_split!(compare_split_a, split_a, IDX_SPLIT_A as u32);
compare_split!(compare_split_b, split_b, IDX_SPLIT_B as u32);
compare_split!(compare_split_c, split_c, IDX_SPLIT_C as u32);

compare_value!(compare_direction, direction, IDX_DIRECTION as u32, () -> u16);
compare_value!(compare_x_fora, x_off_centre, IDX_X_OFF_CENTRE as u32, () -> u8);
compare_value!(compare_is_the_stored, is_the_stored, IDX_IS_THE_STORED as u32, () -> u8);
compare_value!(compare_side_of_move, side_of_move, IDX_SIDE_OF_MOVE as u32, () -> u8);
compare_value!(compare_player_in_block, player_in_block, IDX_PLAYER_IN_BLOCK as u32, (l: i8, k: i8) -> u32);
compare_value!(compare_table_a_1a, table_a_1a, IDX_TABLE_A_1A as u32, (j: u32) -> u16);
compare_value!(compare_marked_moment, marked_moment, IDX_MARKED_MOMENT as u32, () -> u32);
compare_value!(compare_side_state, side_state, IDX_SIDE_STATE as u32, () -> u8);
compare_value!(compare_opponent_state, opponent_state, IDX_OPPONENT_STATE as u32, () -> u8);
compare_value!(compare_near_goal, near_goal, IDX_NEAR_GOAL as u32, () -> u8);
compare_value!(compare_behind_on_aggregate, behind_on_aggregate, IDX_BEHIND_ON_AGGREGATE as u32, (lado: i8) -> u8);
compare_value!(compare_free_teammate, free_teammate, IDX_FREE_TEAMMATE as u32, (p: u32) -> u32);


/// Comparer of `game_settings_box_build`: side by side over the display list, with the option colour made once.
pub(crate) unsafe extern "C" fn compare_game_settings_box_build() {
    let o = original_fn::<unsafe extern "C" fn()>(IDX_GAME_SETTINGS_BOX_BUILD as u32);
    let extra = [(G_SETTINGS_OPTION_COLOUR, 2), (G_SETTINGS_STATICS_GUARD, 1)];
    compare_by_display_list_with("Game Settings box", &extra, || o(), || game_settings_box_build());
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_search_on_side_recording(this: u32, side: i8, group: u32, a3: u32, a4: u32, a5: u32, a6: u32, mode: i8) -> u8 {
    let r = compare_procurar(this, side, group, a3, a4, a5, a6, mode);
    if RECORDING_6CD330.load(std::sync::atomic::Ordering::Relaxed) {
        let after = crate::comparison::MemorySnapshot::read(&crate::rng::STATE_REGIONS);
        TAPE_6CD330.lock().unwrap_or_else(|e| e.into_inner()).push(((side, group, a3, a4, a5, a6, mode), r, after));
    }
    r
}


/// The token after "-load" on the command line, as the original reads it: the "-load" is marked used (its '-' becomes
/// '+'), the rest of the word and the spaces are skipped, then the path is copied, between quotes or up to the next
/// space, into `out`.
pub(crate) unsafe fn setup_take_load_argument(p: u32, out: &mut [u8; 0x100]) {
    write_u8(p, b'+');
    let mut p = p;
    let mut c = b'+';
    while c != b' ' {
        c = read_u8(p + 1);
        p += 1;
        if c == 0 {
            break;
        }
    }
    let mut c = read_u8(p);
    while c != 0 && c == b' ' {
        c = read_u8(p + 1);
        p += 1;
    }
    let (end, mut q) = if read_u8(p) == b'"' {
        c = read_u8(p + 1);
        p += 2;
        (b'"', 0u32)
    } else {
        c = read_u8(p);
        p += 1;
        (b' ', 0u32)
    };
    out[q as usize] = c;
    q += 1;
    if c == 0 {
        return;
    }
    loop {
        if c == end {
            out[(q - 1) as usize] = 0;
            return;
        }
        c = read_u8(p);
        if q >= (out.len() as u32) {
            return; // simplification: the original copies past its 256-byte buffer
        }
        out[q as usize] = c;
        q += 1;
        p += 1;
        if c == 0 {
            return;
        }
    }
}

/// The quick start production of `quick_start.cfg` (`f` open for reading): for each `AUTO_SETUP=` line, each file the
/// pattern finds whose quick start (CM3_QSTART\<name>.qst) does not exist yet is created from it
/// (`create_game_from_setup_file`(file, name)); a failure writes the message into the shared text, shows the error box
/// (0x1bdd) and stops the search. Returns whether everything went well (the original's `ebp`).
pub(crate) unsafe fn setup_process_quick_start_file(f: u32) -> bool {
    let format: unsafe extern "C" fn(u32, u32, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF as usize);
    let create: unsafe extern "C" fn(u32, u32) -> u32 = core::mem::transmute(FN_CREATE_GAME_FROM_SETUP_FILE as usize);
    let mut ok = true;
    let mut line = [0u8; 0x400];
    let mut find = [0u8; 0x140];
    let (mut drive, mut dir, mut cfg, mut name, mut qst) = ([0u8; 4], [0u8; 0x104], [0u8; 0x104], [0u8; 0x100], [0u8; 0x104]);
    while exe::utils_read_config_line(f, line.as_mut_ptr()) != 0 {
        exe::utils_trim_control_chars(line.as_mut_ptr());
        if exe::at_947120((line.as_ptr() as u32) as u32 as *const u8, 0xa80398, (0xb) as u32 as u32) != 0 {
            continue; // not "AUTO_SETUP="
        }
        let pattern = line.as_ptr() as u32 + 0xb;
        let fd = find.as_mut_ptr() as u32;
        if exe::file_find_first(pattern, fd, 0) != 0 {
            exe::file_find_close(fd);
            continue;
        }
        loop {
            exe::crt_strtok(pattern, drive.as_mut_ptr() as u32, dir.as_mut_ptr() as u32, core::ptr::null_mut(), core::ptr::null_mut());
            exe::crt_makepath(cfg.as_mut_ptr(), drive.as_ptr() as u32, dir.as_ptr() as u32, fd + file_find_state::FILE_NAME, 0);
            exe::crt_strtok(fd + file_find_state::FILE_NAME, 0u32, 0u32, name.as_mut_ptr(), core::ptr::null_mut());
            exe::crt_makepath(qst.as_mut_ptr(), 0, 0, name.as_ptr() as u32, 0xa803b4); // ".qst"
            let full = exe::utils_build_file_path(0xa80204, qst.as_ptr() as u32); // "CM3_QSTART"
            copy_text(qst.as_mut_ptr(), full as *const u8);
            if exe::utils_file_exists(qst.as_ptr() as u32) == 0 && create(cfg.as_ptr() as u32, name.as_ptr() as u32) == 0 {
                format(SETUP_TEXT, 0xa80350, cfg.as_ptr());
                ok = false;
                setup_warning(0x1bdd);
                break;
            }
            if exe::file_find_next(find.as_mut_ptr()) != 0 {
                break;
            }
        }
        exe::file_find_close(fd);
    }
    ok
}


pub(crate) const FN_CREDITS_SCREEN_OPEN: u32 = 0x4e5920; // credits_screen_open()

pub(crate) const FN_WEB_SITES_SCREEN_OPEN: u32 = 0x5134c0; // web_sites_screen_open()

pub(crate) const FN_CREATE_GAME_FROM_SETUP_FILE: u32 = 0x827110; // create_game_from_setup_file(cfg, qst) -> 1 or 0
