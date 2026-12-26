use super::*;

/// Rule: the FAI Senior Challenge Cup has six single-leg rounds with replays: the first drawn on 1/11 and played on 28/11
/// (20 clubs, 10 ties), the second drawn 6/12 and played 9/1 of the next year (32 clubs: the 10 winners and 22 entering
/// now), then 17/1 and 6/2 (16), 14/2 and 4/3 (quarter-finals), 13/3 and 2/4 (semi-finals) and the final drawn 3/4 and
/// played on 30/4 at a neutral ground [inference: venue 0x400], each moved to its weekday; two-leg tiebreak 3
/// [inference]; category 4, and 6 in the final; the tie winner's prize is a share of the prize fund (−1).
///
/// The cup's virtual `comp_vtable::CREATE_SCHEDULE` (create_round_table(stage, &rounds, &extra, &out)): only for stage
/// −1 (the byte); `out` (when given) = 0, `rounds` = 6, `extra` = 0; the table (`exe::crt_malloc` of 6 × 0x68; out of
/// memory, the error box at line 0x9c and 0) with the six rounds of `IRISH_CHALLENGE_CUP_ROUNDS`
/// (`eng_cc_cup_create_single_stage_round_table`, checked instruction by instruction: only the table, the file and the
/// line change). Returns the table.
/// Original: `IreChalCup::create_round_table` (0x634360, ire_chal_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn ire_chal_cup_create_round_table(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> u32 {
    eng_cc_cup_create_single_stage_round_table(Cup(this), stage, rounds, extra, out, &IRISH_CHALLENGE_CUP_ROUNDS, 0x9e9e94, 0x9c, "mwa_1 irish challenge cup rounds")
}

pub(crate) unsafe extern "thiscall" fn compare_ire_chal_cup_create_round_table(this: u32, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, *mut i16, *mut i16, *mut i32) -> u32>(IDX_IRE_CHAL_CUP_CREATE_ROUND_TABLE as u32);
    compare_cup_round_table("ire_chal_cup_create_round_table", stage, rounds, extra, out, || o(this, stage, rounds, extra, out),
        |r, e, s| ire_chal_cup_create_round_table(this, stage, r, e, s))
}

/// Rule: the FAI Senior Challenge Cup takes 42 clubs: five drawn at random from each of the four regional senior
/// leagues (Munster, Leinster, Ulster and Connacht, in that order) and the 22 clubs of the Premier and First Divisions.
/// Original: `IreChalCup::collect_entrants` (0x6347d0, ire_chal_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ire_chal_cup_collect_entrants(this: u32) -> i32 {
    collect_irish_challenge_cup_entrants(Cup(this)).0
}

pub(crate) unsafe extern "thiscall" fn compare_ire_chal_cup_collect_entrants(this: u32) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_IRE_CHAL_CUP_COLLECT_ENTRANTS as u32);
    compare_irish_cup_entrants("ire_chal_cup_collect_entrants", Cup(this), false, || o(this), || collect_irish_challenge_cup_entrants(Cup(this)))
}

/// Rule: at the season turn the FAI Senior Challenge Cup is rebuilt: last edition's tables are freed, the statistics
/// archived, the year goes up by one and the entrants, the rules, the tie tree and the predicted positions are made
/// again.
///
/// The knockout cups' turnover (`start_new_cup_season`, checked instruction by instruction against BraCup's: only the
/// entrant routine, IreChalCup::collect_entrants 0x6347d0, the file and the error box lines 0x1c4, 0x1cb and 0x1d2
/// change).
/// Original: `IreChalCup::start_new_season` (0x634a60, ire_chal_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ire_chal_cup_start_new_season(this: u32) -> u32 {
    start_new_cup_season(Cup(this), 0x6347d0, 0x9e9e94, [0x1c4, 0x1cb, 0x1d2], 1, "mwa_1 irish challenge cup turnover") // mwa1: the Irish Challenge Cup turnover
}

pub(crate) unsafe extern "thiscall" fn compare_ire_chal_cup_start_new_season(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_IRE_CHAL_CUP_START_NEW_SEASON as u32);
    compare_cup_new_season("ire_chal_cup_start_new_season", Cup(this), || o(this))
}

/// Rule: the FAI Senior Challenge Cup is a cup of one nation's clubs of the game's year, with a 100,000 prize fund, 5
/// substitutes on the bench and 3 substitutions, under the Irish discipline rules; with nothing saved, its 42 entrants,
/// the rounds, the tie tree, the statistics and the final ranking are made.
///
/// `construct_irish_cup` with `IRISH_CHALLENGE_CUP_CONSTRUCTOR` (checked instruction by instruction against
/// JapEmpCup::JapEmpCup 0x661d30: only the vtable, the discipline rule, the entrant routine, the prize, the file and the
/// lines change).
/// Original: `IreChalCup::IreChalCup` (0x6340a0, ire_chal_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_ire_chal_cup(this: u32, year: u32, record: u32) -> u32 {
    construct_irish_cup(Cup(this), year, record, &IRISH_CHALLENGE_CUP_CONSTRUCTOR, "mwa_7 irish challenge cup new") // mwa7: the Irish Challenge Cup
}

pub(crate) unsafe extern "thiscall" fn compare_construct_ire_chal_cup(this: u32, year: u32, record: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32) -> u32>(IDX_CONSTRUCT_IRE_CHAL_CUP as u32);
    compare_irish_cup_constructor("construct_ire_chal_cup", this, year, record, &IRISH_CHALLENGE_CUP_CONSTRUCTOR, || o(this, year, record))
}

/// The body of `ire_chal_cup_collect_entrants`; returns (the routine's return, the entries it writes).
///
/// `cup::TEAM_COUNT` = 42; the entrant table (`exe::crt_malloc` of 0xfc into `cup::TEAM_TABLE`; out of memory, the
/// error box at line 0x12d and −1). One pass over the clubs (`irish_cup_club_count`, in table order): a club of one of
/// the four regional senior leagues (Munster, Leinster, Ulster, Connacht: the key globals
/// `KEY_CLUB_COMP_IRISH_*_SENIOR_LEAGUE`) goes into a local pool while it holds fewer than 200; otherwise a club of the
/// Premier or First Division goes into the next entry from entry 20 on (the club and status 0; no bound check: the 22
/// League of Ireland clubs fill entries 20 to 41). Then five draws per league, in the order Munster (entries 0 to 4),
/// Leinster (5 to 9), Ulster (10 to 14) and Connacht (15 to 19): a random slot of the pool (`exe::utils_random`(pool
/// size), cdecl) is drawn again until it holds a club of that league, which takes the entry (status 0) and leaves the
/// pool. The class byte (+4) of the entries is not written. Returns 1.
/// (The original loops forever if a league has fewer than five clubs; so does the copy.)
pub(crate) unsafe fn collect_irish_challenge_cup_entrants(this: Cup) -> (i32, i32) {
    this.set_team_count(0x2a);
    let t = exe::crt_malloc(0xfc);
    this.set_team_table(t);
    if t == 0 {
        show_error_at(0x9e9e94, 0x12d);
        return (-1, 0);
    }
    let mut pool = [0u32; 200];
    let mut n = 0i16;
    let mut slot = 0u32;
    let regional = [KEY_CLUB_COMP_IRISH_MUNSTER_SENIOR_LEAGUE, KEY_CLUB_COMP_IRISH_LEINSTER_SENIOR_LEAGUE, KEY_CLUB_COMP_IRISH_CONNACHT_SENIOR_LEAGUE, KEY_CLUB_COMP_IRISH_ULSTER_SENIOR_LEAGUE];
    let mut i = 0i32;
    while i < irish_cup_club_count() {
        let c = club_at(i as i32);
        if let Some(id) = irish_club_division_id(c) {
            if n < 200 && regional.iter().any(|&k| id == read_usize(k)) {
                pool[n as u32 as usize] = c.addr();
                n += 1;
            } else if id == read_usize(KEY_CLUB_COMP_IRISH_PREMIER_DIVISION) || id == read_usize(KEY_CLUB_COMP_IRISH_FIRST_DIVISION) {
                slot += 6;
                write_usize(this.team_table() + slot + cup_team_entry::CLUB + 0x72, c.addr()); // mwa1: the League of Ireland clubs from entry 20
                write_u8(this.team_table() + slot + cup_team_entry::STATUS + 0x72, 0);
            }
        }
        i += 1;
    }
    covered!("mwa_1 irish challenge cup entrants");
    let order = [KEY_CLUB_COMP_IRISH_MUNSTER_SENIOR_LEAGUE, KEY_CLUB_COMP_IRISH_LEINSTER_SENIOR_LEAGUE, KEY_CLUB_COMP_IRISH_ULSTER_SENIOR_LEAGUE, KEY_CLUB_COMP_IRISH_CONNACHT_SENIOR_LEAGUE];
    for (g, &key) in order.iter().enumerate() {
        for k in 0..5u32 { // mwa1: five clubs of each regional league
            let p = loop {
                let r = exe::utils_random(n as i32) as u32;
                let c = pool[r as usize];
                if c != 0 && read_usize(Club(c).division().addr()) == read_usize(key) {
                    break r;
                }
            };
            let e = this.team_table() + (((g * 5 + (k as usize)) * 6) as u32);
            write_usize(e, pool[p as usize]);
            pool[p as usize] = 0;
            write_u8(e + 5, 0);
        }
    }
    (1, 42)
}

/// Side-by-side comparer for the Irish cups' entrant routines (they allocate `cup::TEAM_TABLE` and may draw): compares
/// `cup::TEAM_COUNT`, [0xb67a34], the generator state and, of the entries the routine writes, the club and the status
/// (+5), and the class (+4) when `class` (some routines leave it as malloc left it); frees the copy's table.
pub(crate) unsafe fn compare_irish_cup_entrants(name: &str, this: Cup, class: bool, o: impl FnOnce() -> i32, c: impl FnOnce() -> (i32, i32)) -> i32 {
    let lo = core::cell::Cell::new(0u32);
    let lr = core::cell::Cell::new(0u32);
    let nr = core::cell::Cell::new(0i32);
    let s = crate::rng::STATE_REGIONS;
    let reg = [(this.addr() + cup::TEAM_COUNT, 2u32), (G_MOUSE_LEFT_BUTTON_DOWN, 4), s[0], s[1]];
    let (a, b, equal, _, _) = crate::comparison::side_by_side(&reg, || {
        let r = o();
        lo.set(this.team_table());
        r
    }, || {
        let (r, n) = crate::rng::without_counting(c);
        lr.set(this.team_table());
        nr.set(n);
        this.set_team_table(lo.get());
        r
    });
    let (lo, lr) = (lo.get(), lr.get());
    let mut list = (lo == 0) == (lr == 0);
    if lo != 0 && lr != 0 {
        for k in 0..nr.get().max(0) as u32 {
            let (x, y) = (lo + k * 6, lr + k * 6);
            if read_u32(x) != read_u32(y) || read_u8(x + 5) != read_u8(y + 5) || (class && read_u8(x + 4) != read_u8(y + 4)) {
                list = false;
            }
        }
    }
    if lr != 0 && lr != lo {
        exe::crt_free(lr);
    }
    SCOREBOARD.record(equal && a == b && list, || format!("{}({:#x}) returned {} x {} memory {} list {} ({} entries)", name, this.addr(), a, b, equal, list, nr.get()));
    a
}

/// The body of the Irish cups' constructors (thiscall, ret 8: this, year, the competition record).
///
/// Over the base Cup::Cup (`exe::new_cup`, thiscall, ret 0): Comp +4 = the record, the vtable, `cup::YEAR` = the year
/// (word), `cup::CURRENT_ROUND` = 0, `cup::STAGE_INDEX` = `stage_index::MAIN` (0xff), `cup::CURRENT_STAGE` = −1,
/// `cup::STAGE_COUNT` = 0, `cup::CLUB_SIDES` = 1, the bench, the discipline rule and `cup::RUN_BY_STAGES` = 0. If the
/// saved state loads (Cup::load_from_disk 0x51fc00: push 1; mov ecx -> thiscall, ret 4; ≠ 0) it returns this. Otherwise,
/// in order: the entrants (the cup's routine; when it fails, the error box at the first line); the prize fund; the
/// round table (`jap_emp_cup_create_rounds`: the cup's own virtual `comp_vtable::CREATE_SCHEDULE` into
/// `cup::ROUND_TABLE`); the tie tree (Cup::map_fixture_tree 0x518790, thiscall, ret 0; failing, the second line); the
/// statistics at Comp +8 (`jap_emp_cup_create_comp_stats`; without them, the third line); the final ranking
/// (Cup::rank_teams 0x5223a0, thiscall, ret 0, unchecked) when `rank`. Each box returns this. Returns this.
pub(crate) unsafe fn construct_irish_cup(this: Cup, year: u32, record: u32, k: &IrishCupConstructor, branch: &'static str) -> u32 {
    exe::new_cup(this);
    write_usize(this.addr() + 4, record); // the competition record (Comp +4)
    write_usize(this.addr(), k.vtable);
    write_u16(this.addr() + cup::YEAR, year as u16);
    this.set_current_round(0);
    this.set_stage_index(stage_index::MAIN);
    write_i32(this.addr() + cup::CURRENT_STAGE, -1);
    this.set_stage_count(0);
    this.set_club_sides(1);
    if let Some((named, allowed)) = k.bench {
        this.set_substitutes_named(named);
        this.set_substitutions_allowed(allowed);
    }
    this.set_discipline_index(k.discipline);
    this.set_run_by_stages(0);
    let load: unsafe extern "thiscall" fn(u32, u32) -> u32 = core::mem::transmute(FN_CUP_LOAD_FROM_DISK as usize); // Cup::load_from_disk
    if load(this.addr(), 1) != 0 {
        return this.addr();
    }
    covered!(branch);
    let failed = |r: i32| if k.fails_when_negative { r < 0 } else { r == 0 };
    let entrants: unsafe extern "thiscall" fn(u32) -> i32 = core::mem::transmute(k.entrants as usize);
    if failed(entrants(this.addr())) {
        show_error_at(k.file, k.rows[0]);
        return this.addr();
    }
    if let Some(p) = k.prize {
        this.set_prize_fund(p);
    }
    jap_emp_cup_create_rounds(this);
    let map_fixture_tree: unsafe extern "thiscall" fn(u32) -> i32 = core::mem::transmute(FN_CUP_MAP_FIXTURE_TREE as usize); // Cup::map_fixture_tree
    if failed(map_fixture_tree(this.addr())) {
        show_error_at(k.file, k.rows[1]);
        return this.addr();
    }
    if !jap_emp_cup_create_comp_stats(this) {
        show_error_at(k.file, k.rows[2]);
        return this.addr();
    }
    if k.rank {
        let rank_teams: unsafe extern "thiscall" fn(u32) -> i32 = core::mem::transmute(FN_CUP_RANK_TEAMS as usize); // Cup::rank_teams
        rank_teams(this.addr());
    }
    this.addr()
}

/// The comparer of the Irish cups' constructors: only the original runs (it allocates, draws and reads the save file),
/// and the plan is checked (`jap_emp_cup_check_constructor_plan`): this, the vtable, Comp +4, the year and, on a new
/// cup, the fixed fields the constructor writes, the round table and the statistics.
pub(crate) unsafe fn compare_irish_cup_constructor(name: &str, this: u32, year: u32, record: u32, k: &IrishCupConstructor, original: impl FnOnce() -> u32) -> u32 {
    let r = original();
    let mut fields = vec![(cup::STAGE_COUNT, 4u8, 0u32), (cup::CURRENT_STAGE, 4, 0xffff_ffff), (cup::CLUB_SIDES, 1, 1), (cup::STAGE_INDEX, 1, 0xff),
        (cup::DISCIPLINE_INDEX, 1, k.discipline as u32), (cup::CURRENT_ROUND, 1, 0), (cup::RUN_BY_STAGES, 1, 0)];
    if let Some((named, allowed)) = k.bench {
        fields.push((cup::SUBSTITUTES_NAMED, 1, named as u32));
        fields.push((cup::SUBSTITUTIONS_ALLOWED, 1, allowed as u32));
    }
    if let Some(p) = k.prize {
        fields.push((cup::PRIZE_FUND, 4, p as u32));
    }
    let error = jap_emp_cup_check_constructor_plan(Cup(this), r, year, record, k.vtable, &fields, true);
    SCOREBOARD.record(error.is_none(), || format!("{}({:#x}, {}, {:#x}): {}", name, this, year as u16, record, error.clone().unwrap_or_default()));
    r
}

/// The id of the club's division competition (+0 of the `club::DIVISION` record), or None without a division.
pub(crate) unsafe fn irish_club_division_id(club: Club) -> Option<u32> {
    let d = club.division();
    if d.is_null() { None } else { Some(read_usize(d.addr())) }
}

/// The clubs the Irish cups go through: `G_CLUB_COUNT` − 2 × `G_NATION_COUNT` (the national sides at the end of the
/// table left out), re-read on every turn as the original does.
pub(crate) unsafe fn irish_cup_club_count() -> i32 {
    read_i32(G_CLUB_COUNT) - 2 * read_i32(G_NATION_COUNT)
}

/// Builds the cup's round table through its own virtual `comp_vtable::CREATE_SCHEDULE` (create_round_table(−1,
/// &`cup::ROUND_COUNT`, &`cup::STAGE_LABEL`, null): push 0; push &+0x3a; push &+0x3c; push −1; mov ecx, this ->
/// thiscall, ret 0x10) and stores it in `cup::ROUND_TABLE`.
pub(crate) unsafe fn jap_emp_cup_create_rounds(this: Cup) {
    let f: unsafe extern "thiscall" fn(u32, u32, u32, u32, u32) -> u32 = core::mem::transmute((read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE)) as usize);
    let t = f(this.addr(), 0xffff_ffff, this.addr() + cup::ROUND_COUNT, this.addr() + cup::STAGE_LABEL, 0);
    this.set_round_table(t);
}

/// Creates the cup's statistics at Comp +8 (operator new `exe::crt_operator_new` of 0x5ce, cdecl, and
/// Comp_Stats::Comp_Stats `exe::new_comp_stats`: push this; mov ecx, new -> thiscall, ret 4; the original's SEH frame
/// covers only that new; 0 without memory). Returns whether they were created.
pub(crate) unsafe fn jap_emp_cup_create_comp_stats(this: Cup) -> bool {
    let n = exe::crt_operator_new(0x5ce);
    let s = if n != 0 { exe::new_comp_stats(n, this) } else { 0 };
    write_usize(this.addr() + 8, s); // Comp +8: the Comp_Stats object
    s != 0
}

/// The FAI Senior Challenge Cup: six single-leg rounds with replays (`(1, 1, 0)`: replay on, one match, no gap), from
/// November to a final in late April of the next year at a neutral ground [inference: venue 0x400]; two-leg tiebreak 3
/// [inference]; category 4, and 6 in the final; the tie winner's prize is a share of the prize fund (−1).
pub(crate) const IRISH_CHALLENGE_CUP_ROUNDS: [EngCcCupCupRound; 6] = [
    cql10r((1, 0xa, 0, 0), (0x1c, 0xa, 0, 6, 1, 0), 0xa, (0, 0, 3), 4, (0x14, 0xa, 0x14, 0), (1, 1, 0), (0, 0xffffffff, 0)), // mwa1: the first round of the Irish Challenge Cup
    cql10r((6, 0xb, 0, 0), (9, 0, 1, 6, 1, 0), 0x14, (0, 0, 3), 4, (0x20, 0x10, 0x16, 0x14), (1, 1, 0), (0, 0xffffffff, 0)),
    cql10r((0x11, 0, 1, 0), (6, 1, 1, 6, 1, 0), 0x1e, (0, 0, 3), 4, (0x10, 8, 0, 0), (1, 1, 0), (0, 0xffffffff, 0)),
    cql10r((0xe, 1, 1, 0), (4, 2, 1, 5, 1, 0), 0x78, (0, 0, 3), 4, (8, 4, 0, 0), (1, 1, 0), (0, 0xffffffff, 0)),
    cql10r((0xd, 2, 1, 0), (2, 3, 1, 6, 1, 0), 0x82, (0, 0, 3), 4, (4, 2, 0, 0), (1, 1, 0), (0, 0xffffffff, 0)),
    cql10r((3, 3, 1, 0), (0x1e, 3, 1, 6, 1, 0x400), 0x96, (0, 0, 3), 6, (2, 1, 0, 0), (1, 1, 0), (0, 0xffffffff, 0)),
];

/// The FAI Senior Challenge Cup's constructor: the vtable 0x96bc2c, 5 substitutes on the bench and 3 substitutions,
/// discipline rule `discipline_rule::IRELAND`, the entrants IreChalCup::collect_entrants (0x6347d0; fails on 0), the
/// 100,000 prize fund, the final ranking; the error box lines 0x43, 0x51 and 0x58 of ire_chal_cup.cpp.
pub(crate) const IRISH_CHALLENGE_CUP_CONSTRUCTOR: IrishCupConstructor = IrishCupConstructor { vtable: 0x96bc2c, bench: Some((5, 3)), discipline: discipline_rule::IRELAND,
    entrants: 0x6347d0, fails_when_negative: false, prize: Some(0x186a0), rank: true, file: 0x9e9e94, rows: [0x43, 0x51, 0x58] };

/// Destroys the Irish Challenge Cup (`drop_national_cup`).
/// Original: `IreChalCup::~IreChalCup` (0x634290, ire_chal_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_ire_chal_cup(this: u32) {
    drop_national_cup(this, 0x96bc2c);
}

pub(crate) unsafe extern "thiscall" fn compare_drop_ire_chal_cup(this: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_DROP_IRE_CHAL_CUP as u32)(this)
}

/// The scalar deleting destructor of the Irish Challenge Cup: `IreChalCup::~IreChalCup` (0x634290),
/// called through its detour, and, with bit 0 of `flags`, the object (`delete_through`). Returns the object.
/// Original: `IreChalCup::scalar_deleting_destructor` (0x634270, ire_chal_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_ire_chal_cup(this: u32, flags: u32) -> u32 {
    delete_through(this, flags, 0x634290)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_ire_chal_cup(this: u32, flags: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_DELETE_IRE_CHAL_CUP as u32)(this, flags)
}

/// The rounds of the cups that share this virtual (the Irish Challenge Cup, the Leinster and Munster Cups and the
/// Croatian Cup): a prize fund of 100,000 and the round table (`set_up_prize_rounds`). Returns 1.
/// Original: `IreChalCup::set_up_rounds` (0x634c10, ire_chal_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn ire_chal_cup_set_up_rounds(this: u32) -> i32 {
    covered!("cx02_9 irish challenge cup rounds");
    set_up_prize_rounds(Cup(this), 100_000)
}

pub(crate) unsafe extern "thiscall" fn compare_ire_chal_cup_set_up_rounds(this: u32) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> i32>(IDX_IRE_CHAL_CUP_SET_UP_ROUNDS as u32);
    compare_set_up_prize_rounds("ire_chal_cup_set_up_rounds", Cup(this), || o(this), || ire_chal_cup_set_up_rounds(this))
}
