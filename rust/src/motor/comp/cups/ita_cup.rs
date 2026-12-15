use super::*;

/// The table of group 1 of an Italian cup (`create_first_group_table`; the cup is itself the league of group 1).
///
/// Sets `+0x3e` = `n` teams; allocates the table (`0x944e46` of n × 0x3b, cdecl) into `+0xb1`; out of memory, the box
/// of line `linha` and 0.
///
/// Each of the first n entrants (`+0xee`, pointer vector) goes to row i of the table (League::init_table_row
/// `0x687430`: push 0; push 0; push club; push i (the original routine pushes the dword of the local byte, with stack
/// garbage above it; `0x687430` only reads the byte); mov ecx, cup -> thiscall, ret 0x10) and its slot in `+0xee` is
/// zeroed (it leaves the list of those waiting for the next stage); the index is a signed byte compared with the word
/// `+0x3e`.
///
/// Then the group draw news (League::send_group_draw_news `0x684230`, mov ecx -> thiscall, ret 0). Returns 1.
pub(crate) unsafe fn create_first_group_table(this: League, n: i16, file: usize, row: u32, ramo: &'static str) -> u32 {
    this.set_club_count(n);
    let t = exe::crt_malloc(n as i32 as u32 * 0x3b);
    this.set_table((t as u32) as usize);
    if t == 0 {
        show_error_at(file, row);
        return 0;
    }
    covered!(ramo);
    let mut i: i8 = 0;
    while (i as i16) < this.club_count() {
        let slot = read_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS) + i as isize as usize * 4;
        exe::league_init_table_row(this, i as u8 as u32, read_usize(slot), 0, 0);
        write_u32(read_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS) + i as isize as usize * 4, 0); // cqr7: the group 1 slot leaves the list
        i = i.wrapping_add(1);
    }
    exe::league_send_group_draw_news(this);
    1
}

/// Runs only the original routine and checks the plan made beforehand.
///
/// Simplification: `init_table_row` allocates the form and the head-to-head of each row and the news item goes to the human
/// players, so it cannot run twice.
///
/// The check: returns 1, +0x3e = n, the table at +0xb1 holds the first n entrants in its rows (of 0x3b bytes), in
/// order, and the first n slots of +0xee are zeroed.
pub(crate) unsafe fn compare_first_group_table(name: &str, this: League, n: i16, original: impl FnOnce() -> u32) -> u32 {
    let plan: Vec<usize> = (0..n as usize).map(|k| read_usize(read_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS) + k * 4)).collect();
    let r = original();
    let t = this.table();
    let ok = r == 1 && this.club_count() == n && t != 0
        && plan.iter().enumerate().all(|(k, &c)| read_usize(t + k * 0x3b) == c && read_usize(read_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS) + k * 4) == 0);
    SCOREBOARD.record(ok, || format!("{}({:#x}) returned {}; plan {:x?}", name, this.addr(), r, plan));
    r
}

/// ItaCup::create_first_group_table: creates group 1 of the Coppa Italia with 4 teams (via the shared
/// create_first_group_table, error box at line 0x19e of ita_cup.cpp); returns 1, or 0 when out of memory.
pub(crate) unsafe extern "thiscall" fn ita_cup_create_first_group_table(this: usize) -> u32 {
    create_first_group_table(League(this), 4, 0x9ea23c, 0x19e, "cqr_7 grupo 1 da copa da italia")
}

/// ItaCCup::init_first_group(), called from the constructor: builds the table of group 1 of the Italian Serie C cup
/// with 5 teams (via create_first_group_table). Returns 1, or 0 when memory runs out.
pub(crate) unsafe extern "thiscall" fn init_first_group(this: usize) -> u32 {
    create_first_group_table(League(this), 5, 0x9ea204, 0x1a0, "cqr_7 grupo 1 da copa da serie c") // cqr7: 5 teams in group 1 of Serie C
}

/// Advances an Italian cup to the next stage (`advance_stage`, virtual +0x28).
///
/// On the last stage (+0x30 ≥ +0x2c − 1, signed), the error box and nothing else. Otherwise +0x30 goes up by one and,
/// on reaching `ultimo_grupo` + 1 (the end of the groups), it builds the knockout (`mata_mata`, direct call with the
/// cup's ecx -> thiscall, ret 0).
pub(crate) unsafe fn advance_cup_stage(this: League, file: usize, row: u32, end_of_groups: i32, knockout_knockout: usize) {
    let stage = this.current_stage() as i32;
    if stage >= (this.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(file, row);
    }
    let stage = stage + 1;
    this.set_current_stage((stage) as usize);
    if stage == end_of_groups {
        covered!("cqr_7 italian cups knockout");
        let f: unsafe extern "thiscall" fn(usize) = core::mem::transmute(knockout_knockout);
        f(this.addr()); // cqr7: monta o mata-mata
    }
}

/// Comparer of advance_stage: original only, checking the stage (+0x30) goes up by one except on the last stage.
pub(crate) unsafe fn ita_cup_compare_advance_stage(name: &str, this: League, original: impl FnOnce()) {
    let before = this.current_stage() as i32;
    let last = before >= (this.stage_count() as i32).wrapping_sub(1);
    original();
    let after = this.current_stage() as i32;
    SCOREBOARD.record(after == if last { before } else { before + 1 }, || format!("{}({:#x}) stage {} -> {}", name, this.addr(), before, after));
}

/// ItaCup::advance_stage: moves the Italian Cup to its next stage (shared `advance_cup_stage`, error box at ita_cup.cpp
/// line 0x23e); after the group stages (stage 7) it builds the knockout rounds (ItaCup::create_knockout_stage
/// 0x63f870).
pub(crate) unsafe extern "thiscall" fn ita_cup_advance_stage(this: usize) {
    advance_cup_stage(League(this), 0x9ea23c, 0x23e, 7, 0x63f870) // cqr7: the Coppa Italia knockout in stage 7
}

/// ItaCCup::advance_stage() (virtual +0x28) for the Italian Serie C cup: moves the cup to its next stage (error box at
/// the last stage) and, once the 14 group stages are over, builds the knockout stage (ItaCCup::create_knockout_stage,
/// 0x63dc10).
pub(crate) unsafe extern "thiscall" fn ita_cup_advance_stage_63d950(this: usize) {
    advance_cup_stage(League(this), 0x9ea204, 0x240, 0xf, 0x63dc10)
}

/// The stage of group `g` of an Italian cup (`create_group_stage(g)`): builds the League_Stage of group g with the next
/// entrants from +0xee, stores it in [+0xc][g], sends the draw news and sets +0x30 = g.
///
/// SEH frame only for the new: no destructor on the normal path. Shared template of the Coppa Italia and Serie C,
/// checked instruction by instruction: only the source file and the box lines change.
///
/// The round table via the cup's method +0x3c (push 0; push &id; push &rounds; push g; mov ecx -> thiscall, ret 0x10);
/// a vector of +0x3e pointers (`exe::crt_malloc`, cdecl; out of memory, the box of `linhas[0]` and 0) with the first +0x3e
/// entrants still in the list (+0xee, vector of pointers: the non-null ones, in order, each zeroed as it leaves).
///
/// The stage (`exe::crt_operator_new`(0xee), cdecl; the League_Stage constructor 0x68b100, thiscall, ret 0x58, 22 arguments: the cup,
/// the teams (word +0x3e), the vector, 1, +4, the round table, the rounds (word), +0xc2, +0xc3, +0xc4, &+0xc5, &+0xbe,
/// the year +0x40 (word), g, the id (word), +0x51, 1, 0, +0xd9 (word), −1, 0, 2; the original pushes the words and
/// bytes with garbage in the high bytes, which the constructor does not read: the copy passes clean values) is stored
/// in [+0xc][g]; the vector and the round table are freed (`exe::crt_free`).
///
/// No stage: the box of `linhas[1]` and 0. With it: the group draw news (`send_group_draw_news` on the stage), +0x30 = g and 1.
pub(crate) unsafe fn ita_cup_create_group_stage_cqr8_group_stage(this: League, g: u32, file: usize, rows: [u32; 2], ramo: &'static str) -> u32 {
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
        core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let rounds_of_cup: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rodadas, mut id) = (0i16, 0i16);
    let table = rounds_of_cup(this.addr(), g, &mut rodadas, &mut id, 0);
    let teams = exe::crt_malloc(((this.club_count() as i32) << 2) as u32);
    if teams == 0 {
        show_error_at(file, rows[0]);
        return 0;
    }
    if this.club_count() > 0 {
        let mut k = 0i32;
        let mut o = 0usize;
        loop {
            let c = read_usize(read_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS) + o);
            if c != 0 {
                covered!(ramo);
                write_usize(teams + k as usize * 4, c); // cqr8: the team in slot k of the group
                write_usize(read_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS) + o, 0);
                k += 1;
            }
            o += 4;
            if k >= this.club_count() as i32 {
                break;
            }
        }
    }
    let p = exe::crt_operator_new(0xee);
    let stage = if p != 0 {
        construct(
            p,
            this.addr(),
            this.club_count() as u16 as u32,
            teams,
            1,
            this.competition().addr(),
            table,
            rodadas as u16 as u32,
            this.win_points() as u32,
            this.draw_points() as u32,
            this.match_category() as u32,
            this.addr() + league::TIEBREAKS,
            this.addr() + league::PROMOTED_COUNT,
            this.year() as u16 as u32,
            g,
            id as u16 as u32,
            this.importance() as u32,
            1,
            0,
            this.league_flags() as u16 as u32,
            -1,
            0,
            2,
        )
    } else {
        0
    };
    write_usize(this.stages() + g as usize * 4, stage);
    exe::crt_free(teams);
    exe::crt_free(table);
    let f = read_usize(this.stages() + g as usize * 4);
    if f == 0 {
        show_error_at(file, rows[1]);
        return 0;
    }
    exe::league_send_group_draw_news(f);
    this.set_current_stage(g as usize);
    1
}

/// Runs only the original routine (it allocates the stage, which allocates its own table, and sends the news item; it
/// cannot run twice) and checks it against the plan made beforehand.
///
/// Expected: returns 1 with the stage stored in [+0xc][g] and +0x30 = g; the stage has the cup's team count (+0x3e) and
/// year (+0x40); the first +0x3e non-null entrants of +0xee are zeroed and, in the stage table (+0xb1, rows of 0x3b
/// bytes), those clubs are present (in any order: the stage sorts its own table [inference, as in the World Cup group
/// stage]).
pub(crate) unsafe fn compare_group_stage(name: &str, this: League, g: u32, original: impl FnOnce() -> u32) -> u32 {
    let n = this.club_count().max(0) as usize;
    let mut plan = Vec::new();
    let mut slots = Vec::new();
    let mut o = 0usize;
    while plan.len() < n && o < 0x400 {
        let c = read_usize(read_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS) + o);
        if c != 0 {
            plan.push(c);
            slots.push(o);
        }
        o += 4;
    }
    let r = original();
    let mut ok = r == 1;
    if ok {
        let f = League(read_usize(this.stages() + g as usize * 4));
        let t = f.table();
        ok = !f.is_null() && this.current_stage() == g as usize && f.club_count() == this.club_count() && f.year() == this.year()
            && slots.iter().all(|&o| read_usize(read_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS) + o) == 0)
            && (t == 0 || {
                let mut a: Vec<usize> = (0..plan.len()).map(|k| read_usize(t + k * 0x3b)).collect();
                let mut b = plan.clone();
                a.sort_unstable();
                b.sort_unstable();
                a == b
            });
    }
    SCOREBOARD.record(ok, || format!("{}({:#x}, {}) returned {}; plan {:x?}", name, this.addr(), g, r, plan));
    r
}

/// ItaCup::create_group_stage(g): creates the league stage of group g of the Italian Cup from the entrants still
/// waiting, stores it in the cup's stage list and sends the group draw news. Returns 1, or 0 (after the original error
/// box) when allocation fails.
pub(crate) unsafe extern "thiscall" fn ita_cup_create_group_stage(this: usize, g: u32) -> u32 {
    ita_cup_create_group_stage_cqr8_group_stage(League(this), g, 0x9ea23c, [0x263, 0x27c], "cqr_8 time do grupo da copa da italia")
}

/// ItaCCup::create_group_stage(g): builds the stage of group `g` of the Serie C Italian Cup through the shared
/// group-stage builder (error boxes at ita_c_cup.cpp lines 0x265 and 0x27e). Returns the builder's result.
pub(crate) unsafe extern "thiscall" fn ita_cup_create_group_stage_63d9e0(this: usize, g: u32) -> u32 {
    ita_cup_create_group_stage_cqr8_group_stage(League(this), g, 0x9ea204, [0x265, 0x27e], "cqr_8 time do grupo da copa da serie c")
}

/// League table (+0xb1, 0x3b-byte rows) of group i: group 0 is the cup itself, group i ≥ 1 is stage [+0xc][i - 1].
pub(crate) unsafe fn group_table(this: League, i: usize) -> usize {
    if i == 0 {
        this.table()
    } else {
        read_usize(read_usize(this.stages() + (i - 1) * 4) + league::TABLE)
    }
}

/// Copies the entrants still waiting in +0xee into the knockout team array from slot k up to fim, clearing each.
pub(crate) unsafe fn take_direct_entrants(this: usize, teams: usize, mut k: usize, end: usize) {
    let mut j = 0i32;
    if (read_usize(this + ita_cup_fields::ENTRANT_CLUB_COUNT) as i32) <= 0 {
        return;
    }
    loop {
        if k >= end {
            break;
        }
        let c = read_usize(read_usize(this + ita_cup_fields::ENTRANT_CLUBS) + j as usize * 4);
        if c != 0 {
            write_usize(teams + k * 4, c);
            write_usize(read_usize(this + ita_cup_fields::ENTRANT_CLUBS) + j as usize * 4, 0);
            k += 1;
        }
        j += 1;
        if j >= read_usize(this + ita_cup_fields::ENTRANT_CLUB_COUNT) as i32 {
            break;
        }
    }
}

/// Builds the knockout stage (Cup_Stage) with the `n` teams of `times`, frees the temporaries and draws the first
/// round.
///
/// The rounds come from the cup's method +0x3c (push 0; push &extra; push &rodadas; push fase; mov ecx -> thiscall, ret
/// 0x10). The stage (`exe::crt_operator_new`(0xb2), cdecl; Cup_Stage::Cup_Stage `construct_cup_stage`, thiscall, ret 0x3c: the cup, n, the vector,
/// the rounds (word), +4, the round table, the year +0x40 (word), the stage, 1, the extra (word), 0x14, 0, 0, 0 and
/// `sementes`; the original routine pushes the words with garbage in the high 16 bits, which the constructor does not
/// read) goes into [+0xc][fase]; the vector and the round table are freed (`exe::crt_free`, cdecl; in this order).
///
/// Without a stage, the error box for `linha`; with one, the draw of the first round (Cup::draw_round `draw_round`: push 0;
/// mov ecx, stage -> thiscall, ret 4).
pub(crate) unsafe fn create_knockout_stage(this: League, n: u32, teams: usize, stage: u32, seeds: *const u8, file: usize, row: u32) {
    let rounds_of_cup: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rodadas, mut extra) = (0i16, 0i16);
    let table = rounds_of_cup(this.addr(), stage, &mut rodadas, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let f = if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, *const u8) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this.addr(), n, teams, rodadas as u16 as u32, this.competition().addr(), table, this.year() as u16 as u32, stage, 1, extra as u16 as u32, 0x14, 0, 0, 0, seeds)
    } else {
        0
    };
    write_usize(this.stages() + stage as usize * 4, f);
    exe::crt_free(teams);
    exe::crt_free(table);
    let f = read_usize(this.stages() + stage as usize * 4);
    if f == 0 {
        return show_error_at(file, row);
    }
    exe::cup_draw_round(f, 0);
}

/// ItaCup::create_knockout_stage(): builds the 24-team knockout stage (stage 7) of the Italian Cup from the 8 group
/// winners (top row of each group table) followed by the 16 seeded clubs that enter directly, with seed 3 for the group
/// winners and 2/1 for the direct entrants [inference: the draw pot of each slot]. Out of memory shows the error box
/// and returns.
pub(crate) unsafe extern "thiscall" fn ita_cup_create_knockout_stage(this: usize) {
    let mut seeds = [0u8; 24];
    for (k, s) in seeds.iter_mut().enumerate() {
        *s = 3 - (k / 8) as u8;
    }
    let teams = exe::crt_malloc(0x60);
    if teams == 0 {
        return show_error_at(0x9ea23c, 0x29c);
    }
    covered!("cqr_9 italy cup knockout");
    for i in 0..8usize {
        write_usize(teams + i * 4, read_usize(group_table(League(this), i))); // cqr9: the winner of group i
    }
    take_direct_entrants(this, teams, 8, 0x18);
    create_knockout_stage(League(this), 0x18, teams, 7, seeds.as_ptr(), 0x9ea23c, 0x2c0);
}

/// Comparer of the knockout creation: after the original, checks the stage in [+0xc][fase] and the planned entrants
/// cleared from +0xee.
pub(crate) unsafe fn ita_cup_compare_knockout_stage(name: &str, this: League, stage: usize, cabem: usize, original: impl FnOnce()) {
    let mut slots = Vec::new();
    let mut j = 0usize;
    while slots.len() < cabem && (j as i32) < read_usize(this.addr() + ita_cup_fields::ENTRANT_CLUB_COUNT) as i32 {
        if read_usize(read_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS) + j * 4) != 0 {
            slots.push(j);
        }
        j += 1;
    }
    original();
    let f = read_usize(this.stages() + stage * 4);
    let ok = f != 0 && slots.iter().all(|&j| read_usize(read_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS) + j * 4) == 0);
    SCOREBOARD.record(ok, || format!("{}({:#x}) stage {:#x}, slots tiradas {:?}", name, this.addr(), f, slots));
}

/// `ItaCCup::create_knockout_stage()` (`0x63dc10`, thiscall, ret 0, `ita_c_cup.cpp`): builds the 32-team knockout of
/// the Italian Serie C cup.
///
/// Called from the next-stage routine, after stage 14; SEH frame only for the two `new` calls, with no destructor on
/// the normal path.
///
/// 1) Ranking of the runners-up: a temporary league (`0x944cf1(0xee)`; League_Stage `0x68b100`, thiscall, ret 0x58: the
/// cup, 16, 0, 0, `+4`, 0, 0, `+0xc2`, `+0xc3`, 0, &{1, 2, 3, 0} (the tie-breakers), &`+0xbe`, the year `+0x40` (word),
/// −2, 0, 0, 1, 0, 2, −1, 0, 2) whose table receives, in row i, the second row (`+0x3b`) of group i's table (the 0x3b
/// bytes copied) with `+5` and `+9` zeroed, then sorted (League::sort_table `0x6827d0`: push 0; mov ecx -> thiscall,
/// ret 4).
///
/// 2) A vector of 32 pointers (`0x944e46` of 0x80; out of memory, the box of line `0x2ba`) with the 16 group winners
/// (the first row of each table) and, in slots 16 to 21, the 6 best runners-up (the first 6 rows of the ranking): each
/// one, found in its group's table (the first group in which it appears), marks the group (`+0xbe` = 2) and its row
/// (`+0x37` = 6).
///
/// 3) The temporary league is destroyed (virtual 0 with 1).
///
/// 4) In slots 22 to 31, the 10 seeded clubs that enter directly (`take_direct_entrants`).
///
/// 5) Stage 15 (`create_knockout_stage`), with no seeds, and the box of line `0x304`.
pub(crate) unsafe extern "thiscall" fn ita_cup_create_knockout_stage_63dc10(this: usize) {
    let this = League(this);
    let tiebreak: [u8; 4] = [1, 2, 3, 0];
    let p = exe::crt_operator_new(0xee);
    let league = League(if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, usize, usize, u32, i32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
            core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
        construct(p, this.addr(), 0x10, 0, 0, this.competition().addr(), 0, 0, this.win_points() as u32, this.draw_points() as u32, 0,
            tiebreak.as_ptr() as usize, this.addr() + league::PROMOTED_COUNT, this.year() as u16 as u32, -2, 0, 0, 1, 0, 2, -1, 0, 2)
    } else {
        0
    });
    for i in 0..16usize {
        let of = group_table(this, i) + 0x3b;
        let para = league.table() + i * league_table_row::SIZE;
        core::ptr::copy_nonoverlapping(of as *const u8, para as *mut u8, 0x3b); // cqr9: the runner-up of group i
        write_usize(league.table() + i * league_table_row::SIZE + 9, 0);
        write_usize(league.table() + i * league_table_row::SIZE + 5, 0);
    }
    exe::league_sort_table(league, 0); // cqr9: the ranking of the runners-up
    let teams = exe::crt_malloc(0x80);
    if teams == 0 {
        return show_error_at(0x9ea204, 0x2ba);
    }
    covered!("cqr_9 serie c cup knockout");
    for i in 0..16usize {
        write_usize(teams + i * 4, read_usize(group_table(this, i)));
    }
    let mut l = 0usize;
    while l < 0x162 {
        let c = read_usize(league.table() + l);
        write_usize(teams + 0x40 + (l / 0x3b) * 4, c); // cqr9: os 6 melhores segundos
        let mut g = 0usize;
        while g < 0x10 {
            let group = League(if g == 0 { this.addr() } else { read_usize(this.stages() + (g - 1) * 4) });
            let n = group.club_count() as i32;
            let mut r = 0i32;
            while r < n {
                if read_usize(group.table() + r as usize * league_table_row::SIZE) == read_usize(league.table() + l) {
                    group.set_promoted_count(2);
                    write_u8(group.table() + r as usize * league_table_row::SIZE + league_table_row::STATUS, 6);
                    g = 0x10;
                    break;
                }
                r += 1;
            }
            g += 1;
        }
        l += 0x3b;
    }
    if !league.is_null() {
        let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(league.addr())));
        destroy(league.addr(), 1);
    }
    take_direct_entrants(this.addr(), teams, 0x16, 0x20);
    create_knockout_stage(this, 0x20, teams, 0xf, core::ptr::null(), 0x9ea204, 0x304);
}

/// Writes one group round (a 0x41-byte record, like the league rounds).
///
/// The date goes through `league_round_set_date` (day, month with 0 = January, weekday, code), with no years to add and value 0; and
/// match 0 is left empty (`store_round_match` with −1, −1, −1 and value 0).
pub(crate) type ItaCupGroupRound = (u32, u32, u32, u32);

/// The two stages of the Italian cups (virtual +0x3c, `create_schedule(fase, &rodadas, &extra, &é_liga)`, thiscall, ret
/// 0x10; the stage is read as a signed byte): returns the round table or 0.
///
/// Below `limite` (−1 included), the groups: é_liga (if requested) = 1, rodadas = the number of group rounds, extra =
/// stage + `id` (16 bits); a table of 0x41 bytes per round (`exe::crt_malloc`; out of memory, the error box `linha_g` and
/// returns 0) with the dates from `grupos`.
///
/// At stage `limite`, the knockout: é_liga = 0, rodadas = the size of `mata`, extra = 0; a table of 0x68 bytes per
/// round (out of memory, the error box `linha_m`), the rounds written by `eng_cc_cup_write_cup_round` with the cup's
/// year +0x40 (signed).
///
/// Above `limite`: returns 0 without writing anything.
pub(crate) unsafe fn create_schedule(this: League, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32, limit: i8, id: i16, groups: &[ItaCupGroupRound],
    knockout: &[EngCcCupCupRound], file: usize, row_g: u32, row_m: u32, name_g: &'static str, name: &'static str) -> usize {
    let f = stage as u8 as i8;
    if f < limit {
        if !league.is_null() {
            *league = 1;
        }
        *rounds = groups.len() as i16;
        *extra = (f as i16).wrapping_add(id);
        let t = exe::crt_malloc(groups.len() as u32 * 0x41);
        if t == 0 {
            show_error_at(file, row_g);
            return 0;
        }
        covered!(name_g);
        // the year goes with garbage in the high bytes in the original (the previous register with the word +0x40 over it); the
        // 0x68a160 only uses the low 16 bits: the copy passes the clean year
        let year = (this.year() as u16) as u32;
        for (r, &(day, mes, semana, code)) in groups.iter().enumerate() {
            exe::league_round_set_date(t, r as i32, day as i32, mes as i32, 0, semana as i32, code as i32, year, 0);
            exe::league_round_set_match_slot(t, r as i32, 0, -1, -1, -1, 0);
        }
        return t;
    }
    if f != limit {
        return 0;
    }
    if !league.is_null() {
        *league = 0;
    }
    *rounds = knockout.len() as i16;
    *extra = 0;
    let t = exe::crt_malloc(knockout.len() as u32 * 0x68);
    if t == 0 {
        show_error_at(file, row_m);
        return 0;
    }
    covered!(name);
    let year = this.year() as i32 as u32;
    for (i, r) in knockout.iter().enumerate() {
        eng_cc_cup_write_cup_round(t, i as u32, r, year);
    }
    t
}

/// The bytes the original writes in a group schedule table of n 0x41-byte rounds (date/code, first match, value), for
/// comparison.
pub(crate) unsafe fn written_group_schedule_bytes(t: usize, n: i16) -> Vec<u8> {
    let mut v = Vec::new();
    for r in 0..n.max(0) as usize {
        let e = t + r * 0x41;
        v.extend_from_slice(core::slice::from_raw_parts(e as *const u8, 0xc));
        v.extend_from_slice(core::slice::from_raw_parts((e + league_round_date::VENUE_VALUE) as *const u8, 4));
    }
    v
}

/// Side-by-side comparer of create_schedule.
///
/// The original routine runs with the caller's outputs, the copy with its own outputs that start with the same values,
/// both from the same [0xb67a34]; the outputs and the bytes written to the two tables (group or knockout tables,
/// according to the copy's é_liga) must be equal; the copy's table is freed (`exe::crt_free`).
pub(crate) unsafe fn ita_cup_compare_schedule(name: &str, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32,
    o: impl FnOnce() -> usize, c: impl FnOnce(*mut i16, *mut i16, *mut i32) -> usize, limit: i8) -> usize {
    if stage as u8 as i8 > limit {
        // simplification: above the knockout neither of the two writes anything; the outputs may not even exist
        let a = o();
        SCOREBOARD.record(a == 0, || format!("{}(stage {}) returned {:#x}", name, stage as u8 as i8, a));
        return a;
    }
    let (mut r2, mut e2) = (*rounds, *extra);
    let mut l2 = if league.is_null() { 0 } else { *league };
    let reg = [(0xb67a34usize, 4usize)];
    let (a, b, igual, _, _) = crate::comparison::side_by_side(&reg, o, || c(&mut r2, &mut e2, if league.is_null() { core::ptr::null_mut() } else { &mut l2 }));
    let outs = *rounds == r2 && *extra == e2 && (league.is_null() || *league == l2);
    let groups = (stage as u8 as i8) < limit;
    let table = if a != 0 && b != 0 {
        if groups { written_group_schedule_bytes(a, *rounds) == written_group_schedule_bytes(b, r2) } else { eng_cc_cup_written_round_bytes(a, *rounds) == eng_cc_cup_written_round_bytes(b, r2) }
    } else {
        a == 0 && b == 0
    };
    if b != 0 {
        exe::crt_free(b);
    }
    SCOREBOARD.record(igual && outs && table, || format!("{}(stage {}): outs {} ({} x {}) table {}", name, stage as u8 as i8, outs, *rounds, r2, table));
    a
}

/// A Copa da Itália, grupos: três rodadas em agosto (12 e 19, sábado [inferência: dia da semana 6], e 29, terça [2]).
pub(crate) const ITALIAN_CUP_GROUP_ROUNDS: [ItaCupGroupRound; 3] = [(0xc, 7, 6, 1), (0x13, 7, 6, 1), (0x1d, 7, 2, 2)];

/// A Copa da Itália, mata-mata: cinco rodadas em ida e volta, de setembro a março do ano seguinte.
pub(crate) const ITALIAN_CUP_KNOCKOUT_ROUNDS: [EngCcCupCupRound; 5] = [
    cql10r((0x1e, 7, 0, 3), (0x13, 8, 0, 2, 2, 0), 0xa, (0, 0x400, 3), 4, (0x10, 8, 0x10, 0), (0, 2, 0x23), (0, 0xffff_ffff, 0)), // cqo10: the 1st knockout round of the Coppa Italia
    cql10r((0x19, 9, 0, 3), (0xb, 0xa, 0, 6, 1, 0), 0x14, (0, 0x400, 3), 4, (0x10, 8, 8, 0x10), (0, 2, 0x11), (0, 0xffff_ffff, 0)),
    cql10r((0x1d, 0xa, 0, 3), (0xc, 0xb, 0, 2, 2, 0), 0x78, (0, 0, 3), 6, (8, 4, 0, 0), (0, 2, 0x1c), (0, 0xffff_ffff, 0)),
    cql10r((0xa, 0, 1, 3), (0x17, 0, 1, 2, 2, 0), 0x82, (0, 0, 3), 6, (4, 2, 0, 0), (0, 2, 0xe), (0, 0xffff_ffff, 0)),
    cql10r((7, 1, 1, 3), (6, 2, 1, 2, 2, 0), 0x96, (0, 0, 3), 6, (2, 1, 0, 0), (0, 2, 0x39), (0, 0xffff_ffff, 0)),
];

/// rule: the Coppa Italia starts with three-round groups in August (12 and 19, Saturday [inference: weekday 6], and 29,
/// Tuesday), each group a league stage (is_league = 1, id 0x3e9 + stage); then the knockout (stage 7) over two legs:
/// 1st round drawn on 30/8 and played on 19/9 (16 teams from the groups and 16 new), 2nd draw 25/10, match 11/11 (8
/// new), quarter-finals 29/11 and 12/12, semi-final 10/1 and 23/1, final draw 7/2 and legs on 6/3 and 57 days later;
/// category 4 up to the 2nd round and 6 after; no per-round prize (−1)
/// Original: `ItaCup::create_schedule` (0x63ec50, ita_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ita_cup_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    create_schedule(League(this), stage, rounds, extra, league, 7, 0x3e9, &ITALIAN_CUP_GROUP_ROUNDS, &ITALIAN_CUP_KNOCKOUT_ROUNDS, 0x9ea23c, 0xc1, 0xe1,
        "cqo_10 grupos da copa da italia", "cqo_10 mata-mata da copa da italia")
}

/// A Copa da Itália da Série C, grupos: cinco rodadas em agosto (12, 19, 22, 26 e 29).
pub(crate) const SERIE_C_CUP_GROUP_ROUNDS: [ItaCupGroupRound; 5] = [(0xc, 7, 6, 1), (0x13, 7, 6, 1), (0x16, 7, 2, 2), (0x1a, 7, 6, 1), (0x1d, 7, 2, 2)]; // cqo10: the Serie C Cup groups

/// A Copa da Itália da Série C, mata-mata: cinco rodadas em ida e volta, de setembro a maio do ano seguinte (as
/// semifinais em abril).
pub(crate) const SERIE_C_CUP_KNOCKOUT_ROUNDS: [EngCcCupCupRound; 5] = [
    cql10r((0x1e, 7, 0, 3), (0xb, 9, 0, 2, 2, 0), 0x14, (0, 0, 3), 4, (0x20, 0x10, 0x20, 0), (0, 2, 0xe), (0, 0xffff_ffff, 0)),
    cql10r((0x1a, 9, 0, 3), (1, 0xa, 0, 2, 2, 0), 0x1e, (0, 0, 3), 4, (0x10, 8, 0, 0), (0, 2, 7), (0, 0xffff_ffff, 0)),
    cql10r((9, 0xa, 0, 3), (0xf, 0xa, 0, 2, 2, 0), 0x78, (0, 0, 3), 6, (8, 4, 0, 0), (0, 2, 0xe), (0, 0xffff_ffff, 0)),
    cql10r((0x1e, 0xa, 0, 3), (0xb, 3, 1, 2, 2, 0), 0x82, (0, 0, 3), 6, (4, 2, 0, 0), (0, 2, 0xe), (0, 0xffff_ffff, 0)),
    cql10r((0x1a, 3, 1, 3), (9, 4, 1, 2, 2, 0), 0x96, (0, 0, 3), 6, (2, 1, 0, 0), (0, 2, 7), (0, 0xffff_ffff, 0)),
];

/// A Supercopa da Itália: um jogo único em 19 de agosto (sorteio em 5 de julho), mando neutro [inferência: o +0x13 da
/// data fica 0], sem prêmios.
pub(crate) const ITALIAN_SUPER_CUP: [EngCcCupCupRound; 1] = [
    cql10r((5, 6, 0, 5), (0x13, 7, 0, 6, 1, 0), 0, (0, 0x203, 0), 6, (2, 1, 2, 0), (0, 1, 0), (0, 0, 0)), // cqo10: the Italian Super Cup
];

/// A Supercopa da Série C1: um jogo único em 21 de maio do ano seguinte (sorteio em 15 de maio), sem prêmios.
pub(crate) const SERIE_C1_SUPER_CUP_ROUNDS: [EngCcCupCupRound; 1] = [
    cql10r((0xf, 4, 1, 0), (0x15, 4, 1, 6, 1, 0), 0, (0, 0x203, 0), 6, (2, 1, 2, 0), (0, 1, 0), (0, 0, 0)),
];

/// Clubs of G_CLUB_TABLE the pass looks at: G_CLUB_COUNT - 2 × G_NATION_COUNT (without national teams [inference]).
pub(crate) unsafe fn ita_cup_club_count_without_nations() -> i32 {
    (read_usize(G_CLUB_COUNT) as i32).wrapping_sub((read_usize(G_NATION_COUNT) as i32).wrapping_mul(2))
}

/// True when the club's nation (+0x53) is Italy (KEY_NATION_ITALY).
pub(crate) unsafe fn is_italian_club(c: usize) -> bool {
    comp_id_at(c, 0x53) == Some(read_usize(KEY_NATION_ITALY))
}

/// Club's previous-season league position (+0x5f, signed byte; 0 = champion [inference]).
pub(crate) unsafe fn last_season_position(c: usize) -> i8 {
    let c = Club(c);
    c.last_position() as i8 
}

/// Shuffles n pointers from v (CompUtil shuffle_pointer_array, cdecl).
pub(crate) unsafe fn shuffle_pointers(v: usize, n: u32) {
    exe::comp_util_shuffle_pointer_array(v, n);
}

/// qsort of n pointers from v with comparison cmp (CRT qsort).
pub(crate) unsafe fn sort_pointers(v: usize, n: u32, cmp: usize) {
    exe::crt_qsort(v, n, 4, cmp);
}

/// Allocates the entrant pointer list (+0xee) with max entries in +0xf2; on failure shows the error box for linha and
/// returns None.
pub(crate) unsafe fn alloc_entrant_list(this: usize, max: u32, file: usize, row: u32) -> Option<usize> {
    write_u32(this + ita_cup_fields::ENTRANT_CLUB_COUNT, max);
    let l = exe::crt_malloc(max * 4);
    write_u32(this + ita_cup_fields::ENTRANT_CLUBS, l as u32);
    if l == 0 {
        show_error_at(file, row);
        return None;
    }
    Some(l)
}

/// Appends club c to the entrant list (+0xee); true when the count reaches the max (+0xf2).
pub(crate) unsafe fn push_entrant(this: usize, n: &mut i32, c: usize) -> bool {
    *n += 1;
    write_u32(read_usize(this + ita_cup_fields::ENTRANT_CLUBS) + (*n as usize - 1) * 4, c as u32);
    *n == read_usize(this + ita_cup_fields::ENTRANT_CLUB_COUNT) as i32
}

/// `ItaCup::select_entrants()` (`ita_cup_select_entrants`, thiscall, ret 0, ita_cup.cpp): the 48 Coppa Italia entrants (+0xf2 = 0x30;
/// the list of 0xc0 bytes at +0xee; out of memory, the box for line 0x2e1 and 0). Returns 1.
///
/// The 32 for the groups go into a local vector: the Italian clubs of the season (single pass) that did not come from
/// Serie B ([0x9cf574]) among the top 3 nor from Serie A ([0x9cf570]) among the top 15: those in the current Serie B,
/// those that came from Serie B in 4th, 5th or below 17th, and those that came from C1 ([0x9cf578]/[0x9cf57c]) in 4th,
/// 5th or 6th; if short, those of C1 outside Serie B by position (6th, 7th...).
///
/// The vector goes to qsort (0x640590) and is split into 4 pots of 8: 8 passes, each takes one randomly drawn club from
/// each pot (`exe::utils_random`(8), moving to the next in the pot if it was already taken).
///
/// Then the top 3 of the previous Serie B and those of the previous Serie A from 10th to 15th (until reaching 48) and,
/// without checking first, the top 9 of the previous Serie A.
pub(crate) unsafe fn select_coppa_italia_entrants(this: usize) -> (i32, i32) {
    let l = match alloc_entrant_list(this, 0x30, 0x9ea23c, 0x2e1) {
        Some(l) => l,
        None => return (0, 0),
    };
    let (serie_a, serie_b, c1a, c1b) = (read_usize(KEY_CLUB_COMP_ITALIAN_SERIE_A), read_usize(KEY_CLUB_COMP_ITALIAN_SERIE_B), read_usize(KEY_CLUB_COMP_ITALIAN_SERIE_C1_A), read_usize(KEY_CLUB_COMP_ITALIAN_SERIE_C1_B));
    let mut v = [0usize; 32];
    let mut k = 0usize;
    let n = ita_cup_club_count_without_nations();
    'grupos: {
        let mut i = 0;
        while i < n {
            let c = jap_j_cup_club_by_index(i);
            i += 1;
            if !is_italian_club(c) {
                continue;
            }
            let before = comp_id_at(c, 0x5b);
            if before == Some(serie_b) && last_season_position(c) < 3 || before == Some(serie_a) && last_season_position(c) < 0xf {
                continue;
            }
            if comp_id_at(c, 0x57) == Some(serie_b) {
                v[k] = c;
                k += 1;
                if k == 32 {
                    break 'grupos;
                }
                continue;
            }
            let p = last_season_position(c);
            let enters = match before {
                None => false,
                Some(x) if x == serie_b => p == 3 || p == 4 || p > 0x10,
                Some(x) => (x == c1a || x == c1b) && (p == 3 || p == 4 || p == 5),
            };
            if enters {
                v[k] = c;
                k += 1;
                if k == 32 {
                    break 'grupos;
                }
            }
        }
        let mut place = 5i8;
        while k < 32 {
            let mut i = 0;
            while i < n {
                let c = jap_j_cup_club_by_index(i);
                i += 1;
                if !is_italian_club(c) {
                    continue;
                }
                let now = comp_id_at(c, 0x57);
                if now.is_none() || now == Some(serie_b) {
                    continue;
                }
                let before = comp_id_at(c, 0x5b);
                if (before == Some(c1a) || before == Some(c1b)) && last_season_position(c) == place {
                    covered!("cqo_11 fill with c1");
                    v[k] = c;
                    k += 1;
                    if k == 32 {
                        break;
                    }
                }
            }
            place = place.wrapping_add(1);
        }
    }
    sort_pointers(v.as_mut_ptr() as usize, k as u32, 0x640590);
    let mut m = 0i32;
    for _ in 0..8 {
        let mut pot = 0usize;
        while pot < 32 {
            covered!("cqo_11 italy cup pots");
            let mut r = jap_j_cup_random(8) as i8 as i32; // cqo11: the club drawn from each pot
            while v[pot + r as usize] == 0 {
                r += 1;
                if r == 8 {
                    r = 0;
                }
            }
            m += 1;
            write_u32(l + (m as usize - 1) * 4, v[pot + r as usize] as u32);
            v[pot + r as usize] = 0;
            pot += 8;
        }
    }
    'b: {
        let mut i = 0;
        while i < ita_cup_club_count_without_nations() {
            let c = jap_j_cup_club_by_index(i);
            i += 1;
            if !is_italian_club(c) {
                continue;
            }
            let before = comp_id_at(c, 0x5b);
            let p = last_season_position(c);
            if before == Some(serie_b) && p < 3 || before == Some(serie_a) && p > 8 && p < 0xf { // cqo11: those entering in the 2nd round
                if push_entrant(this, &mut m, c) {
                    break 'b;
                }
            }
        }
    }
    let mut i = 0;
    while i < ita_cup_club_count_without_nations() {
        let c = jap_j_cup_club_by_index(i);
        i += 1;
        if is_italian_club(c) && comp_id_at(c, 0x5b) == Some(serie_a) && last_season_position(c) < 9 {
            if push_entrant(this, &mut m, c) {
                break;
            }
        }
    }
    (1, m)
}

/// rule: 48 Italian clubs enter the Coppa Italia. The 32 of the group stage: the season's Serie B clubs, those that
/// came from Serie B in 4th, 5th or from 18th down and those that came from C1 in 4th, 5th or 6th (positions counted
/// from 0 [inference]); if short, C1 clubs by position (6th, 7th...). The 32 are sorted (`sort_pointers` with 0x640590)
/// and split into 4 pots of 8, and each of the 8 rounds draws one club from each pot. In the 2nd round enter the top 3
/// of last season's Serie B (the promoted) and the Serie A clubs from 10th to 15th; last, the top 9 of Serie A, up to
/// 48 (the rest are left out by table order)
/// Original: `ItaCup::select_entrants` (0x63faf0, ita_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_cup_select_entrants(this: usize) -> i32 {
    select_coppa_italia_entrants(this).0
}

/// Side-by-side comparer for entrant selection routines that allocate +0xee and draw: compares +0xf2, 0xb67a34, RNG
/// state and written entrants; frees the copy's list.
pub(crate) unsafe fn compare_select_entrants(name: &str, this: usize, o: impl FnOnce() -> i32, c: impl FnOnce() -> (i32, i32)) -> i32 {
    let lo = core::cell::Cell::new(0usize);
    let lr = core::cell::Cell::new(0usize);
    let nr = core::cell::Cell::new(0i32);
    let a_ = crate::rng::STATE_REGIONS;
    let reg = [(this + ita_cup_fields::ENTRANT_CLUB_COUNT, 4usize), (G_MOUSE_LEFT_BUTTON_DOWN, 4), a_[0], a_[1]];
    let (a, b, igual, mo, mr) = crate::comparison::side_by_side(&reg, || {
        let r = o();
        lo.set(read_usize(this + ita_cup_fields::ENTRANT_CLUBS));
        r
    }, || {
        let (r, n) = crate::rng::without_counting(c);
        lr.set(read_usize(this + ita_cup_fields::ENTRANT_CLUBS));
        nr.set(n);
        write_u32(this + ita_cup_fields::ENTRANT_CLUBS, lo.get() as u32);
        r
    });
    let (lo, lr) = (lo.get(), lr.get());
    let k = nr.get().max(0) as usize * 4;
    let list = if lo != 0 && lr != 0 {
        core::slice::from_raw_parts(lo as *const u8, k) == core::slice::from_raw_parts(lr as *const u8, k)
    } else {
        lo == 0 && lr == 0
    };
    let ver = |l: usize| if l == 0 { Vec::new() } else { core::slice::from_raw_parts(l as *const u32, k / 4).to_vec() };
    let (vo, vr) = (ver(lo), ver(lr));
    if lr != 0 && lr != lo {
        exe::crt_free(lr);
    }
    SCOREBOARD.record(igual && a == b && list, || format!("{}({:#x}) returned {} x {} memory {} {:x?} x {:x?} list {} ({} bytes) {:x?} x {:x?}", name, this, a, b, igual, mo, mr, list, k, vo, vr));
    a
}

/// `ItaCCup::select_entrants()` (`ita_c_cup_select_entrants`, thiscall, ret 0, ita_c_cup.cpp): the 90 entrants of the Serie C Cup from C1
/// and C2, reordered, shuffled and sorted by longitude into groups.
///
/// Sets +0xf2 = 0x5a and allocates the list of 0x168 bytes at +0xee (when out of memory, the error box for line 0x322
/// and 0). It takes the Italian clubs of C1 and C2 ([0x9cf578]..[0x9cf588]) in table order, up to 90.
///
/// Of the first 80, those relegated from Serie B ([0x9cf574]) and those from C1 that finished 4th, 5th or 6th go, one
/// by one, to slots 80, 81... (swapped with whatever was there).
///
/// The first 80 are shuffled (`comp_util_shuffle_pointer_array`), sorted by longitude (qsort with `database_compare_clubs_by_longitude`) and each of their 8 groups of ten is
/// shuffled (the regional groups [inference]); the last 10 slots stay as they are. Returns 1.
pub(crate) unsafe fn select_serie_c_cup_entrants(this: usize) -> (i32, i32) {
    let l = match alloc_entrant_list(this, 0x5a, 0x9ea204, 0x322) {
        Some(l) => l,
        None => return (0, 0),
    };
    let divisions = [read_usize(KEY_CLUB_COMP_ITALIAN_SERIE_C1_A), read_usize(KEY_CLUB_COMP_ITALIAN_SERIE_C1_B), read_usize(KEY_CLUB_COMP_ITALIAN_SERIE_C2_A), read_usize(KEY_CLUB_COMP_ITALIAN_SERIE_C2_B), read_usize(KEY_CLUB_COMP_ITALIAN_SERIE_C2_C)];
    let mut m = 0i32;
    let mut i = 0;
    while i < ita_cup_club_count_without_nations() {
        let c = jap_j_cup_club_by_index(i);
        i += 1;
        if !is_italian_club(c) {
            continue;
        }
        match comp_id_at(c, 0x57) {
            Some(d) if divisions.contains(&d) => {
                if push_entrant(this, &mut m, c) {
                    break;
                }
            }
            _ => {}
        }
    }
    let (serie_b, c1a, c1b) = (read_usize(KEY_CLUB_COMP_ITALIAN_SERIE_B), read_usize(KEY_CLUB_COMP_ITALIAN_SERIE_C1_A), read_usize(KEY_CLUB_COMP_ITALIAN_SERIE_C1_B));
    let mut j = 0x50i32;
    for idx in 0..0x50usize {
        let c = read_usize(l + idx * 4);
        let before = match comp_id_at(c, 0x5b) {
            Some(x) => x,
            None => continue,
        };
        let p = last_season_position(c);
        if before == serie_b || (before == c1a || before == c1b) && (p == 3 || p == 4 || p == 5) {
            covered!("cqo_11 serie c cup final places");
            let e = l + (j as i16 as isize * 4) as usize;
            let t = read_usize(e);
            write_u32(e, c as u32);
            j += 1;
            write_u32(l + idx * 4, t as u32);
            if j as i16 as i32 >= read_usize(this + ita_cup_fields::ENTRANT_CLUB_COUNT) as i32 {
                break;
            }
        }
    }
    shuffle_pointers(l, 0x50);
    sort_pointers(l, 0x50, 0x53fe50);
    covered!("cqo_11 serie c cup tens");
    for k in 0..8usize {
        shuffle_pointers(l + k * 0x28, 0xa); // cqo11: the tens of the Serie C Cup
    }
    (1, m)
}

/// `ItaSuper::init_team_list()` (`ita_super_init_team_list`, thiscall, ret 0, ita_super.cpp): the two Supercoppa teams.
///
/// A two-entry list (+0x3e = 2, 0xc bytes at +0xa7; out of memory, the error box for line 0xc2 and −1). The Serie A
/// champion ([0x9cf570]; if missing, error box 0xcb and 0) and the Coppa Italia winner ([0x9cf71c]; if missing, 0xd4
/// and 0); if they are the same club, the second becomes the cup runner-up (if missing, 0xe0 and 0). Class and status 0
/// for both; returns 1.
pub(crate) unsafe fn init_supercoppa_teams(this: usize) -> (i32, i32) {
    const F: usize = 0x9ea934;
    let l = match alloc_two_team_list(Cup(this), F, 0xc2) {
        Some(l) => l,
        None => return (-1, 0),
    };
    let a = latest_placed_club(KEY_CLUB_COMP_ITALIAN_SERIE_A, 0); // cqo11: the Serie A champion
    if !set_team_slot(l, 0, a, F, 0xcb) {
        return (0, 0);
    }
    let b = latest_placed_club(KEY_CLUB_COMP_ITALIAN_CUP, 0);
    if !set_team_slot(l, 1, b, F, 0xd4) {
        return (0, 0);
    }
    if a == b {
        covered!("cqo_11 italian double");
        if !set_team_slot(l, 1, latest_placed_club(KEY_CLUB_COMP_ITALIAN_CUP, 1), F, 0xe0) {
            return (0, 0);
        }
    }
    covered!("cqo_11 italian super cup clubs");
    finish_two_team_list(l)
}

/// The rules that virtual `+0x8c` (set_up_rules) of a cup with a group stage writes into the group's league, before the
/// round table.
///
/// Tie-breakers: the four codes at `+0xc5`..`+0xc8`.
#[derive(Clone, Copy)]
pub(crate) struct GroupStageRules {
    pub(crate) win: u8,     // +0xc2: points per win
    pub(crate) draw: u8,      // +0xc3: pontos por empate
    pub(crate) category: u8,   // +0xc4: the category of each match (goes to the match’s +0x3a)
    pub(crate) tiebreak: [u8; 4], // +0xc5..+0xc8
    pub(crate) slots: u8,       // +0xbe: top places (qualified per group)
    pub(crate) prize: Option<u32>, // +0x28: the prize fund (the Champions Cup does not write it)
    pub(crate) bits: Option<u16>,   // +0xd9: the rule bit word (only the Champions Cup writes it: 8)
}

pub(crate) const ITALIAN_CUP_GROUP_RULES: GroupStageRules = GroupStageRules { win: 3, draw: 1, category: 4, tiebreak: [4, 1, 2, 0], slots: 1, prize: Some(0xc3500), bits: None };
pub(crate) const SERIE_C_CUP_RULES: GroupStageRules = GroupStageRules { win: 3, draw: 1, category: 4, tiebreak: [4, 1, 2, 0], slots: 1, prize: Some(0x493e0), bits: None };
pub(crate) const CHAMPIONS_CUP_RULES: GroupStageRules = GroupStageRules { win: 3, draw: 1, category: 0x17, tiebreak: [3, 1, 2, 4], slots: 2, prize: None, bits: Some(8) };

/// Writes rules `g` into league `this` and builds its round table; returns 1.
///
/// Promotion/relegation targets set to none (+0x1c, +0x20 = −1), one leg (+0x3c = 1), type 1 (+0x42, clubs), no
/// play-offs and no relegation (+0xbf, +0xc0, +0xc1 = 0); then the round table from virtual +0x3c (push 0; push &+0x3a;
/// push &+0xa9; push −1; mov ecx, this -> thiscall, ret 0x10) stored at +0xba.
pub(crate) unsafe fn set_cup_league_rules(this: League, g: &GroupStageRules, rounds: i16) -> u32 {
    let b = |o: usize, v: u8| write_u8(this.addr() + o, v);
    b(league::WIN_POINTS, g.win);
    b(league::DRAW_POINTS, g.draw);
    b(league::MATCH_CATEGORY, g.category);
    for (k, &v) in g.tiebreak.iter().enumerate() {
        b(0xc5 + k, v);
    }
    b(league::PROMOTED_COUNT, g.slots);
    b(league::PROMOTION_PLAYOFF_COUNT, 0);
    b(league::RELEGATION_PLAYOFF_COUNT, 0);
    b(league::RELEGATED_COUNT, 0);
    b(league::CLUB_SIDES, 1);
    this.set_upper_division_id(-1);
    write_i32(this.addr() + league::LOWER_DIVISION_ID, -1);
    this.set_legs(rounds);
    if let Some(p) = g.prize {
        write_u32(this.addr() + league::PRIZE_FUND, p);
    }
    if let Some(w) = g.bits {
        write_u16(this.addr() + league::LEAGUE_FLAGS, w);
    }
    let vt = read_usize(this.addr());
    let table: unsafe extern "thiscall" fn(usize, u32, usize, usize, u32) -> usize = core::mem::transmute(read_usize(vt + 0x3c));
    let t = table(this.addr(), 0xffff_ffff, this.addr() + league::ROUND_COUNT, this.addr() + league::STAGE_ID, 0);
    write_u32(this.addr() + league::ROUND_DATES, t as u32);
    1
}

/// Checks after the original that the fields set_cup_league_rules writes have the planned values.
pub(crate) unsafe fn check_cup_league_rules(name: &str, this: League, g: &GroupStageRules, r: u32) {
    let lido = (this.win_points(), this.draw_points(), this.match_category(), [(this.tiebreaks() as u8), read_u8(this.addr() + league::TIEBREAKS + 1), read_u8(this.addr() + league::TIEBREAKS + 2), read_u8(this.addr() + league::TIEBREAKS + 3)], this.promoted_count(), [this.promotion_playoff_count(), this.relegation_playoff_count(), this.relegated_count()], this.club_sides(),
        this.upper_division_id(), (this.lower_division_id() as i32),
        this.legs());
    let predicted = (g.win, g.draw, g.category, g.tiebreak, g.slots, [0u8; 3], 1u8, -1i32, -1i32, 1i16);
    let premio = g.prize.map_or(true, |p| (this.prize_fund() as u32) == p);
    let bits = g.bits.map_or(true, |w| (this.league_flags() as u16) == w);
    SCOREBOARD.record(r == 1 && lido == predicted && premio && bits, || format!("{}({:#x}) returned {} rules {:?} predicted {:?} prize ok {} bits ok {}", name, this.addr(), r, lido, predicted, premio, bits));
}

/// rule: the Italian Cup groups are single round robin, 3 points a win and 1 a draw; tiebreak by codes 4, 1 and 2
/// [inference: head-to-head, goal difference, goals for]; one qualifier per group (the winner); category 4 (national
/// cup) on each match; no promotion or relegation; prize fund of 800,000
/// Original: `ItaCup::set_up_rules` (0x63f350, ita_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_cup_set_up_rules(this: usize) -> u32 {
    covered!("cqi_12 italy cup rules");
    let mut g = ITALIAN_CUP_GROUP_RULES;
    g.win = 3; // cqi12: the win in the Coppa Italia groups
    g.category = 4; // cqi12: the category of the Coppa Italia matches
    set_cup_league_rules(League(this), &g, 1)
}

// simplification: virtual +0x3c allocates the rounds table: it does not run twice. Original only; the plan checks the rules.

// simplification: virtual +0x3c allocates the rounds table: it does not run twice. Original only; the plan checks the rules.

// simplification: virtual +0x3c allocates the rounds table: it does not run twice. Original only; the plan checks the rules.

/// The season turnover of the Coppa Italia: as the Serie C cup's, with the 48 entrants (ItaCup::select_entrants), the
/// first group of 4 (ItaCup::create_first_group_table) and 7 group stages (ItaCup::create_group_stage 0..6).
///
/// `ita_group_cup_start_new_season` with 0x63faf0, 0x63f250, 0x63f640, 7 groups and the ita_cup.cpp boxes at lines
/// 0x210, 0x217, 0x21d and 0x224.
/// Original: `ItaCup::start_new_season` (0x63f3e0, ita_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_cup_start_new_season(this: usize) -> u32 {
    ita_group_cup_start_new_season(League(this), 0x63faf0, 0x63f250, 0x63f640, 7, 0x9ea23c, [0x210, 0x217, 0x21d, 0x224], 1, "mwf_9 coppa italia rollover") // mwf9: the Coppa Italia turnover
}

/// Comparer for `ita_cup_start_new_season` (original only; the year plus one).
pub(crate) unsafe extern "thiscall" fn compare_ita_cup_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_ITA_CUP_START_NEW_SEASON);
    compare_state_league_new_season("ita_cup_start_new_season", League(this), || o(this))
}

/// The predicted positions of the Coppa Italia (at creation): the 48 entrants by reputation; the knockout of stage 7
/// gives 1 and 2 to the final's pair, then a shared place to the losers of each round; the rest in bands of 8
/// (`italian_cup_predicted_positions`; the boxes at lines 0x438 and 0x440).
/// Original: `ItaCup::set_predicted_positions` (0x640210, ita_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ita_cup_set_predicted_positions(this: usize) {
    italian_cup_predicted_positions(this, 0x9ea23c, (0x438, 0x440), 7, 8, "cqx_7 coppa italia predicted") // cqx7: the Coppa Italia bands of 8
}

/// Comparer for `ita_cup_set_predicted_positions` (`compare_italian_cup_predicted`, side by side).
pub(crate) unsafe extern "thiscall" fn compare_ita_cup_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ITA_CUP_SET_PREDICTED_POSITIONS);
    compare_italian_cup_predicted("ita_cup_set_predicted_positions", this, ita_cup_set_predicted_positions, || o(this));
}

/// Rule: in the Coppa Italia, the clubs that get through the groups (stages below 7) get the qualified record (round
/// 0xa, weight 0x28) and those that do not the failed record; in the knockout (stage 7) elimination and qualification
/// weigh by round (50 to 100 over the 5 rounds), and the winner and runner-up get the final records
/// (`italian_cup_staff_records`).
/// Original: `ItaCup::update_staff_records_for_status` (0x63ff00, ita_cup.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn ita_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, final_: u32) -> u32 {
    italian_cup_staff_records(this, club, outcome, stage, game, final_, 7, 0xa, "cqx_7 coppa italia group qualified")
}

pub(crate) unsafe extern "thiscall" fn compare_ita_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, final_: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_ITA_CUP_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, final_);
    SCOREBOARD.record(r == 0, || format!("ita_cup_update_staff_records_for_status({:#x}, {}, {}) returned {}", club, outcome as u8, stage as u8, r));
    r
}

/// Rule: the Coppa Italia news of a club's fate: in the groups (stages below 7) qualification (outcome 6) and
/// elimination (0xfe) go through the generic cup news; a club going through with no news object gets the text
/// "through to first round" with a link to the club; in the knockout (stage 7) the generic knockout news.
///
/// `ItaCup::build_fate_news_text(club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)` (10 dwords, ret 0x28).
/// Stage (signed byte) below 7: outcome 6 with `news`: cdecl 0x4b4590(club_id, a4, the competition +4, 6, news, text)
/// (6 pushes; add esp, 0x18); outcome 6 without `news`: the club (`club_at`(club_id)) gives the text
/// (`exe::langlib_sprintf`(0xde1f64, 0x9ea270 "{}<%s - Team Name(e.g.Ajax)>{} through to first round", its byte +0x52
/// twice, its name +0x38): 5 pushes; add esp, 0x14 -> cdecl) set in `text` (Text::set_string 0x4ae660(text, 0xde1f64),
/// thiscall, ret 4) with the link (Text::add_link 0x4ae8a0(text, name, 0x7d5, club), thiscall, ret 0xc); outcome 0xfe:
/// 0x4b4590(club_id, a4, competition, −2, news, text); other outcomes nothing. Stage 7: with `news`, cdecl
/// 0x4b0b80(club_id, a5, a8, outcome, a6, text); without, cdecl 0x4b4420(club_id, a5, outcome, text). Stages above 7:
/// nothing.
/// Original: `ItaCup::build_fate_news_text` (0x63f130, ita_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn ita_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    let (d, f) = (outcome as u8, stage as u8 as i8);
    let comp = read_usize(this + 4);
    if f < 7 {
        if d == 6 {
            if news != 0 {
                return exe::comp_util_write_group_qualify_news(club_id, a4, comp, 6, news, text);
            }
            covered!("cqx_7 coppa italia through to first round");
            let club = Club(read_usize(G_CLUB_TABLE).wrapping_add((club_id as usize).wrapping_mul(club::SIZE)));
            let b = club.short_gender_name() as i8 as i32;
            let sprintf: unsafe extern "C" fn(usize, usize, i32, i32, usize) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
            sprintf(0xde1f64, 0x9ea270, b, b, club.addr() + club::SHORT_NAME);
            exe::text_set_string(text, (0xde1f64) as usize as *const u8);
            exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as usize as *const u8, 0x7d5, club); // cqx7: the club link
        } else if d == 0xfe {
            exe::comp_util_write_group_qualify_news(club_id, a4, comp, -2, news, text);
        }
    } else if f == 7 {
        if news != 0 {
            exe::comp_util_write_cup_tie_result_news(club_id, a5, a8, outcome, a6, text);
        } else {
            exe::comp_util_write_cup_win_or_defeat_news(club_id, a5, outcome, text);
        }
    }
}

/// Comparer for `ita_cup_build_fate_news_text`. On the paths that only write the text (a club going through the groups
/// without a news object: the "through to first round" text and its link) side by side with `compare_text_writer`: the
/// original into the caller's Text, the copy into a local one. On the paths that pass the news object to the generic
/// cup news (0x4b4590, 0x4b0b80, 0x4b4420) only the original (they may also write the news object, which takes its
/// text once).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_ita_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_ITA_CUP_BUILD_FATE_NEWS_TEXT);
    if (stage as u8 as i8) < 7 && outcome as u8 == 6 && news == 0 && text != 0 {
        return compare_text_writer(text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
            |t| ita_cup_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t),
            || format!("ita_cup_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, stage as u8 as i8));
    }
    o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)
}

/// The Coppa Italia constructor: see `ita_cup_constructor_body`.
/// Original: `ItaCup::ItaCup` (0x63e900, ita_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_ita_cup(this: usize, year: u32, owner: usize) -> usize {
    ita_cup_constructor_body(this, year, owner) // cqv8: the Coppa Italia
}

/// Only the original (it allocates, draws and reads the save file), checking the plan (`ita_cups_check_constructor_plan`).
pub(crate) unsafe extern "thiscall" fn compare_construct_ita_cup(this: usize, year: u32, owner: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_ITA_CUP)(this, year, owner);
    let error = ita_cups_check_constructor_plan(this, r, year, owner, 0x96c318, &COPPA_ITALIA_FIELDS, false);
    SCOREBOARD.record(error.is_none(), || format!("construct_ita_cup({:#x}, {}, {:#x}): {}", this, year as u16, owner, error.clone().unwrap_or_default()));
    r
}

/// The season turnover of a cup played as a league with group stages (the Coppa Italia, the Serie C cup and the Korean
/// League Cup: the same body, checked instruction by instruction for the two Italian ones and by reading for the Korean
/// one, which only uses another register as zero; only the routines, the number of groups, the source file and the box
/// lines change).
///
/// `league::SEASON_CLOSED` = 0; the table freed (League::free_table `exe::league_free_table`, thiscall(this, 0), ret 4);
/// `.round_dates()` freed (`exe::crt_free`) and zeroed; with statistics, Comp_Stats::archive_season_and_reset
/// (`exe::comp_stats_archive_season_and_reset`, thiscall(stats, 1), ret 4); the entrant list at `+0xee`
/// (`ita_cup_fields::ENTRANT_CLUBS`; the ten selected clubs in the Korean League Cup) freed when there is one, but not
/// zeroed (the entrants routine allocates a new one next); with a current stage ≥ 0, the stages 0..=`.current_stage()` destroyed (virtual 0 with 1); the year up by
/// `year` and `league::CURRENT_STAGE` = −1.
///
/// Then the entrants (`entrants`, thiscall, ret 0; its result is not checked) and the predicted positions (virtual
/// `comp_vtable::SET_PREDICTED_POSITIONS`); then, each with its own box (lines `rows`) when it returns 0: the rules
/// (virtual `comp_vtable::SET_UP_RULES`), the first group's table (`first_group`, thiscall, ret 0: the cup itself is
/// group 1), the fixtures (League::create_fixtures `exe::league_create_fixtures`) and the order (League::sort_table
/// `exe::league_sort_table`, thiscall(this, 0), ret 4). Finally the group stages `group_stage`(g) for g = 0 to
/// `groups` − 1 (thiscall, ret 4), the last one's eax returned. After a box the copy returns 0 (the original returns
/// the box's eax; the turnover's caller does not read it).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn ita_group_cup_start_new_season(this: League, entrants: usize, first_group: usize, group_stage: usize, groups: u32, file: usize, rows: [u32; 4], year: i16, ramo: &'static str) -> u32 {
    this.set_season_closed(0);
    exe::league_free_table(this, 0);
    let l = this.round_dates();
    if l != 0 {
        exe::crt_free(l);
        this.set_round_dates(0);
    }
    let stats = this.comp_stats();
    if stats != 0 {
        exe::comp_stats_archive_season_and_reset(stats, 1);
    }
    let list = read_usize(this.addr() + ita_cup_fields::ENTRANT_CLUBS);
    if list != 0 {
        exe::crt_free(list);
    }
    if (this.current_stage() as i32) >= 0 {
        let mut i = 0i32;
        loop {
            let f = read_usize(this.stages() + 4 * i as usize);
            if f != 0 {
                let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(f)));
                destroy(f, 1);
            }
            i += 1;
            if i > this.current_stage() as i32 {
                break;
            }
        }
    }
    let a = this.year();
    this.set_year(a.wrapping_add(year));
    write_i32(this.addr() + league::CURRENT_STAGE, -1);
    covered!(ramo);
    let entrants: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(entrants);
    entrants(this.addr());
    bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_PREDICTED_POSITIONS);
    if bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_UP_RULES) == 0 {
        show_error_at(file, rows[0]);
        return 0;
    }
    let first_group: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(first_group);
    if first_group(this.addr()) == 0 {
        show_error_at(file, rows[1]);
        return 0;
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(file, rows[2]);
        return 0;
    }
    if exe::league_sort_table(this, 0) == 0 {
        show_error_at(file, rows[3]);
        return 0;
    }
    let group_stage: unsafe extern "thiscall" fn(usize, u32) -> u32 = core::mem::transmute(group_stage);
    let mut r = 0;
    for g in 0..groups {
        r = group_stage(this.addr(), g);
    }
    r
}

/// The body of the two Italian cups' staff records (0x63ff00 and 0x63e270; only the knockout stage `limit` and the
/// group qualification round change), `update_staff_records_for_status(club, outcome, stage, _, fixture, final)` (the
/// virtual +0x44); returns 0. Stage (signed byte) below `limit`, the groups: outcome 6, the qualification
/// (`european_cup_add_qualified_record`: stage 0, round `group_round`, weight 0x28); 0xfe, the failure
/// (`european_cup_add_failed_to_qualify_record`: 0x41c, 0x28). Stage `limit`, the knockout, weight =
/// `scale_by_round`(0x32, 0x64, the fixture's `round_number()`, 5): 0xff, the elimination
/// (`european_cup_add_knocked_out_record`: the fixture's `round_prefix()` and `round_name()`, the weight); 0, the
/// qualification with `round_prefix()` and the name word (+0x6f) of the fixture's round in the round table of the
/// knockout stage ([`cup::STAGES`][`limit`] + `cup::ROUND_TABLE`; the high 16 bits the original pushes are the stage
/// pointer's); 1, the winner (Staff_Records 0x86a800); 2, the runner-up (0x86b0b0). Anything else: nothing. The
/// staff records are [`G_STAFF_RECORDS`] (thiscall: 0x86bdd0 ret 0x14, 0x86c1d0 ret 0x10, 0x86c000 ret 0x14,
/// 0x86a800 and 0x86b0b0 ret 0xc); words pushed with garbage in the high bits are passed clean (the callees read the
/// word).
pub(crate) unsafe fn italian_cup_staff_records(this: usize, club: usize, outcome: u32, stage: u32, game: usize, final_: u32, limit: i8, group_round: u32, label: &'static str) -> u32 {
    let game = Fixture(game);
    let (d, f) = (outcome as u8, stage as u8 as i8);
    let comp = read_usize(this + 4);
    if f < limit {
        if d == 6 {
            covered!(label);
            european_cup_add_qualified_record(club, comp, 0, group_round, 0x28);
        } else if d == 0xfe {
            european_cup_add_failed_to_qualify_record(club, comp, 0x41c, 0x28);
        }
    } else if f == limit {
        match d {
            0xff => {
                let weight = scale_by_round(0x32, 0x64, game.round_number(), 5);
                european_cup_add_knocked_out_record(club, comp, game.round_prefix() as u16 as u32, game.round_name() as u16 as u32, weight);
            }
            0 => {
                let weight = scale_by_round(0x32, 0x64, game.round_number(), 5);
                let knockout = read_usize(read_usize(this + cup::STAGES) + limit as usize * 4);
                let r = game.round_number() as isize;
                let name = read_u16(read_usize(knockout + cup::ROUND_TABLE).wrapping_add((r * cup_round::SIZE as isize) as usize) + cup_round::ROUND_CODE + 0x68) as u32;
                european_cup_add_qualified_record(club, comp, game.round_prefix() as u16 as u32, (knockout as u32 & 0xffff_0000) | name, weight);
            }
            1 => cup_record_final_result(0x86a800, club, game, final_),
            2 => cup_record_final_result(0x86b0b0, club, game, final_),
            _ => {}
        }
    }
    0
}

/// The plan the comparer checks after the original: the return value (this), the vtable, the competition record
/// (`league::COMPETITION`) and the year (`league::YEAR`); on a new cup (`league::STAGE_INDEX` = `stage_index::MAIN`),
/// each fixed field the constructor writes (offset, width, value) and the rounds (`cup::ROUND_TABLE`, when `rounds`)
/// and the statistics created.
pub(crate) unsafe fn ita_cups_check_constructor_plan(this: usize, r: usize, year: u32, owner: usize, vt: usize, fields: &[(usize, u8, u32)], rounds: bool) -> Option<String> {
    let this = League(this);
    if r != this.addr() || read_usize(this.addr()) != vt || this.competition().addr() != owner || (!league_will_load_saved_state(owner) && (this.year() as u16) != year as u16) {
        return Some(format!("returned {:#x}, vtable {:#x}, +4 {:#x}, year {}", r, read_usize(this.addr()), this.competition().addr(), (this.year() as u16)));
    }
    if this.stage_index() != stage_index::MAIN || league_will_load_saved_state(owner) {
        return None;
    }
    for &(o, t, v) in fields {
        let x = match t {
            1 => read_u8(this.addr() + o) as u32,
            2 => read_u16(this.addr() + o) as u32,
            _ => read_u32(this.addr() + o),
        };
        if x != v {
            return Some(format!("+{:#x} = {:#x}, the constructor writes {:#x}", o, x, v));
        }
    }
    if (rounds && read_usize(this.addr() + cup::ROUND_TABLE) == 0) || this.comp_stats() == 0 {
        return Some(format!("rounds {:#x}, statistics {:#x}", read_usize(this.addr() + cup::ROUND_TABLE), this.comp_stats()));
    }
    None
}

/// The constructor of the Coppa Italia, on the League base (`exe::new_league`, thiscall, ret 0): the fixed fields (the
/// vtable 0x96c318, the competition record in `league::COMPETITION`, the year in `league::YEAR`, 3 substitutions
/// allowed, 7 substitutes named, discipline rule `ITALY_CUP` (18), importance 0xc); if the saved state loads
/// (`exe::league_load_from_temp_file`(this, 1), thiscall, ret 4; returns != 0), returns this. On a new cup, in order:
/// `league::LEAGUE_FLAGS` = 0x28, `league::STAGE_INDEX` = `stage_index::MAIN`, `league::CURRENT_STAGE` = -1,
/// `league::STAGE_COUNT` = 8 and the stage array in `league::STAGES` (`exe::crt_malloc` of 0x20, cdecl, unchecked);
/// the 48 entrants (`ita_cup_select_entrants`, 0x63faf0, thiscall, ret 0, unchecked); the statistics in
/// `league::COMP_STATS` (the box for line 0x54 without them); the predicted positions (ItaCup::set_predicted_positions,
/// 0x640210, thiscall, ret 0, unchecked); the rules (`ita_cup_set_up_rules`, 0x63f350, thiscall, ret 0; the box for
/// line 0x5e if it returns 0); the first group table (`ita_cup_create_first_group_table`, 0x63f250, thiscall, ret 0;
/// the box for line 0x65 if it returns 0); the fixtures (`exe::league_create_fixtures`, thiscall, ret 0; the box for
/// line 0x6b if it returns 0); the table order (`exe::league_sort_table`(this, 0), thiscall, ret 4; the box for line
/// 0x72 if it returns 0); the stage of each group (`ita_cup_create_group_stage`, 0x63f640, push i; mov ecx, this ->
/// thiscall, ret 4) for groups 0 to 6. Every failing step shows its box (`show_error_at`) and returns this. Returns
/// this. Rule: no prize fund (`league::PRIZE_FUND` stays as the base left it); 7 substitutes on the bench and 3
/// substitutions; discipline rule 18 [`league::SUBSTITUTES_NAMED`/`SUBSTITUTIONS_ALLOWED`/`DISCIPLINE_RULE`/
/// `CLUB_SIDES` from the competitions reference reading, section 2.1].
/// Original: `ItaCup::ItaCup` (0x63e900, ita_cup.cpp, thiscall, ret 8).
pub(crate) unsafe fn ita_cup_constructor_body(this: usize, year: u32, owner: usize) -> usize {
    let this = League(this);
    let league = this;
    exe::new_league(league);
    write_usize(this.addr() + league::COMPETITION, owner);
    write_usize(this.addr(), 0x96c318);
    this.set_year((year as u16) as i16);
    league.set_substitutions_allowed(0x3);
    league.set_substitutes_named(0x7);
    league.set_discipline_rule(discipline_rule::ITALY_CUP);
    league.set_importance(0xc);
    if exe::league_load_from_temp_file(league, 1) != 0 {
        return this.addr();
    }
    covered!("cqv_8 coppa italia new");
    league.set_league_flags(0x28);
    league.set_stage_index(stage_index::MAIN);
    this.set_current_stage((0xffffffff) as usize);
    this.set_stage_count((0x8) as usize);
    league.set_stages(exe::crt_malloc(0x20));
    let f: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(FN_ITACUP_SELECT_ENTRANTS);
    f(this.addr());
    if !ita_cups_create_comp_stats(league) {
        show_error_at(0x9ea23c, 0x54);
        return this.addr();
    }
    let f: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(FN_ITACUP_SET_PREDICTED_POSITIONS);
    f(this.addr());
    let f: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(FN_ITACUP_SET_UP_RULES);
    let r = f(this.addr());
    if r == 0 {
        show_error_at(0x9ea23c, 0x5e);
        return this.addr();
    }
    let f: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(FN_ITACUP_CREATE_FIRST_GROUP_TABLE);
    let r = f(this.addr());
    if r == 0 {
        show_error_at(0x9ea23c, 0x65);
        return this.addr();
    }
    if exe::league_create_fixtures(league) == 0 {
        show_error_at(0x9ea23c, 0x6b);
        return this.addr();
    }
    if exe::league_sort_table(league, 0) == 0 {
        show_error_at(0x9ea23c, 0x72);
        return this.addr();
    }
    let f: unsafe extern "thiscall" fn(usize, u32) -> i32 = core::mem::transmute(FN_ITACUP_CREATE_GROUP_STAGE);
    for i in 0..7 {
        f(this.addr(), i);
    }
    this.addr()
}

/// The fixed fields the Coppa Italia constructor writes on a new cup (offset, width, value).
pub(crate) const COPPA_ITALIA_FIELDS: [(usize, u8, u32); 7] = [(league::STAGE_COUNT, 4, 0x8), (league::STAGE_INDEX, 1, 0xff), (league::SUBSTITUTES_NAMED, 1, 0x7), (league::SUBSTITUTIONS_ALLOWED, 1, 0x3), (league::DISCIPLINE_RULE, 1, 0x12), (league::IMPORTANCE, 1, 0xc), (league::LEAGUE_FLAGS, 2, 0x28)];

/// The Coppa Italia entrant list (`load_group_cup_entrants`, ita_cup.cpp lines 0x3cb, 0x3d3 and 0x3db).
/// Original: `ItaCup::load_extra_data` (0x640050, ita_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn ita_cup_load_extra_data(this: usize, file: usize) -> u32 {
    load_group_cup_entrants(this, file, 0x9ea23c, (0x3cb, 0x3d3, 0x3db), false)
}

pub(crate) unsafe extern "thiscall" fn compare_ita_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_ITA_CUP_LOAD_EXTRA_DATA);
    compare_group_cup_entrants_load("ita_cup_load_extra_data", this, file, || o(this, file), || ita_cup_load_extra_data(this, file))
}

/// Destroys the Coppa Italia (`drop_group_cup` with its entrant list).
/// Original: `ItaCup::~ItaCup` (0x63eb70, ita_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_ita_cup(this: usize) {
    drop_group_cup(this, 0x96c318, true);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_ita_cup(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_ITA_CUP)(this)
}

/// The scalar deleting destructor of the Italian Cup: `ItaCup::~ItaCup` (0x63eb70),
/// called through its detour, and, with bit 0 of `flags`, the object (`delete_through`). Returns the object.
/// Original: `ItaCup::scalar_deleting_destructor` (0x63eb50, ita_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_ita_cup(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x63eb70)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_ita_cup(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_ITA_CUP)(this, flags)
}

/// The Coppa Italia progress codes (`set_group_cup_club_progress` with `COPPA_ITALIA_PROGRESS`).
/// Original: `ItaCup::set_club_progress` (0x640480, ita_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ita_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    set_group_cup_club_progress(this, club, stage, current, best, worst, &COPPA_ITALIA_PROGRESS)
}

pub(crate) unsafe extern "thiscall" fn compare_ita_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ITA_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("ita_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || ita_cup_set_club_progress(this, club, stage, current, best, worst));
}

/// The Coppa Italia: seven groups (stages 0 to 6); the group places 1 to 4 become 1, 25, 33 and 41 (the worst place 1
/// becomes 17).
pub(crate) const COPPA_ITALIA_PROGRESS: GroupCupProgress = GroupCupProgress { knockout: 7, current: &[1, 25, 33, 41], best: &[1, 25, 33, 41], worst: &[17, 25, 33, 41] };

/// qsort callback ordering the Coppa Italia entrants by seeding pot (`coppa_italia_seeding_pot`): pot of a − pot of b.
/// Original: `compare_clubs_by_seeding_pot` (0x640590, ita_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn compare_clubs_by_seeding_pot(a: *const usize, b: *const usize) -> i32 {
    let (pa, pb) = (coppa_italia_seeding_pot(Club(*a)), coppa_italia_seeding_pot(Club(*b)));
    if pa == 4 {
        covered!("cx02_7 coppa italia pot 4");
    }
    pa as i32 - pb as i32
}

/// The Coppa Italia seeding pot of a club, from its last season (`club::LAST_DIVISION`, `club::LAST_POSITION` as a
/// signed byte) and its division: 4 for 3rd to 6th in Serie B, or relegated from Serie A into Serie B; 3 for 7th to
/// 14th in Serie B; 2 for 15th to 18th in Serie B, or a Serie B club that came from a division other than Serie B and
/// Serie A (promoted); 1 otherwise (and without a last division).
pub(crate) unsafe fn coppa_italia_seeding_pot(club: Club) -> i8 {
    let last = club.last_division();
    if last.is_null() {
        return 1;
    }
    let (serie_a, serie_b) = (read_u32(KEY_CLUB_COMP_ITALIAN_SERIE_A), read_u32(KEY_CLUB_COMP_ITALIAN_SERIE_B));
    let (id, position) = (read_u32(last.addr()), club.last_position() as i8);
    let division = club.division();
    if (id == serie_b && (3..=6).contains(&position)) || (id == serie_a && read_u32(division.addr()) == serie_b) {
        return 4;
    }
    if id == serie_b && (7..=14).contains(&position) {
        return 3;
    }
    if (id == serie_b && (15..=18).contains(&position)) || (read_u32(division.addr()) == serie_b && last != division && id != serie_a) {
        return 2;
    }
    1
}
