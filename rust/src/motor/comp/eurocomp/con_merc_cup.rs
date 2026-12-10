use super::*;

/// Qualifiers per group (+0xbe, signed byte).
pub(crate) unsafe fn qualifiers_per_group(this: League) -> i32 {
    (this.promoted_count() as i8) as i32
}

/// Club in row i of group 1's table (the cup's own +0xb1, 0x3b-byte rows).
pub(crate) unsafe fn group_one_club(this: League, i: usize) -> usize {
    read_usize(this.table() + i * league_table_row::SIZE) // cqs10: the group 1 row
}

/// Club at position j of stage f (League::get_table_row).
pub(crate) unsafe fn stage_club_at(this: League, f: usize, j: i32) -> usize {
    let stage = read_usize(this.stages() + f * 4);
    read_usize(exe::league_get_table_row(stage, j)) // cqs10: position j of the stage
}

/// Builds the knockout stage after the groups (qualifier list, round table, Cup_Stage) and draws round 0.
///
/// The same template is used in the Libertadores and the Merconorte, checked instruction by instruction: only the list
/// size, the group stages, the knockout stage, the source file and the error-box lines change.
///
/// The list (`exe::crt_malloc`(4 × times): push; add esp, 4 -> cdecl; when out of memory, the error box `linha_sem_lista` and
/// return) gets the first +0xbe of group 1 (in row order) and, from each group stage 0..`fases` − 1, the first +0xbe
/// (positions 0, 1...). The round table comes from virtual +0x3c (push 0; push &id; push &rodadas; push `mata`; mov
/// ecx, this -> thiscall, ret 0x10). The stage (`exe::crt_operator_new`(0xb2) push; add esp, 4 -> cdecl; Cup_Stage::Cup_Stage
/// `construct_cup_stage`, thiscall, ret 0x3c: the cup, `times`, the list, the rounds, +4, the table, the year +0x40, `mata`, 2, the
/// id, 0x14, 0, 0, 0 and no seeds; the original routine pushes the rounds, the id and the year with garbage in the high
/// 16 bits, which the constructor does not read) goes into [+0xc][`mata`]; the list and the table are freed (`exe::crt_free`).
///
/// Without a stage: the error box `linha_sem_fase`. With one: the draw of round 0 (`draw_round` Cup::draw_round: push 0;
/// mov ecx, stage -> thiscall, ret 4).
///
/// The original routine's SEH frame only covers the constructor (no destructor).
pub(crate) unsafe fn build_knockout_stage(this: League, teams: u32, stages: usize, knockout: u32, file: usize, row_without_list: u32, row_without_stage: u32, ramo: &'static str) {
    let list = exe::crt_malloc(teams * 4);
    if list == 0 {
        return show_error_at(file, row_without_list);
    }
    let mut n = 0usize;
    let mut i = 0i32;
    while i < qualifiers_per_group(this) {
        write_usize(list + n * 4, group_one_club(this, i as usize));
        n += 1;
        i += 1;
    }
    for f in 0..stages {
        let mut j = 0i32;
        while j < qualifiers_per_group(this) {
            covered!(ramo);
            write_usize(list + n * 4, stage_club_at(this, f, j)); // cqs10: the qualifiers of each stage
            n += 1;
            j += 1;
        }
    }
    let rounds_of_cup: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rodadas, mut id) = (0i16, 0i16);
    let table = rounds_of_cup(this.addr(), knockout, &mut rodadas, &mut id, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, *const u8) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this.addr(), teams, list, rodadas as u16 as u32, this.competition().addr(), table, this.year() as u16 as u32, knockout, 2, id as u16 as u32, 0x14, 0, 0, 0, core::ptr::null())
    } else {
        0
    };
    write_usize(this.stages() + knockout as usize * 4, stage);
    exe::crt_free(list);
    exe::crt_free(table);
    let f = read_usize(this.stages() + knockout as usize * 4);
    if f == 0 {
        return show_error_at(file, row_without_stage);
    }
    exe::cup_draw_round(f, 0);
}

/// The knockout plan (the comparer runs only the original routine: the list, the table and the stage are allocated and
/// the round is drawn).
///
/// The qualifiers are read first (group 1 in the rows, the stages through the rows of their table +0xb1, like
/// `league_record`); then the stage in [+0xc][`mata`] is checked: +0x3e = `times`, the cup's +4, and the clubs of its list
/// (+0xa7, 6 bytes) equal to the plan's as a set (the draw may reorder them).
pub(crate) unsafe fn con_merc_cup_compare_knockout_stage(name: &str, this: League, teams: usize, stages: usize, knockout: usize, original: impl FnOnce()) {
    let q = qualifiers_per_group(this).max(0) as usize;
    let mut plan: Vec<usize> = (0..q).map(|i| read_usize(this.table() + i * league_table_row::SIZE)).collect();
    for f in 0..stages {
        let stage = read_usize(this.stages() + f * 4);
        for j in 0..q {
            plan.push(read_usize(read_usize(stage + league::TABLE) + j * league_table_row::SIZE));
        }
    }
    original();
    let stage = read_usize(this.stages() + knockout * 4);
    if stage == 0 {
        SCOREBOARD.record(false, || format!("{}({:#x}) without stage", name, this.addr()));
        return;
    }
    let list = read_usize(stage + cup::TEAM_TABLE);
    let mut found: Vec<usize> = (0..teams).map(|k| read_usize(list + 6 * k)).collect();
    let (pl, ac) = (plan.clone(), found.clone());
    plan.sort_unstable();
    found.sort_unstable();
    let same = plan == found && read_i16(stage + cup::TEAM_COUNT) as usize == teams && read_usize(stage + 4) == this.competition().addr();
    SCOREBOARD.record(same, || format!("{}({:#x}) plan={:x?} stage={:#x} list={:x?} +0x3e={}", name, this.addr(), pl, stage, ac, read_i16(stage + cup::TEAM_COUNT)));
}

/// rule: the Merconorte semi-finals have 4 clubs: the winner (+0xbe = 1) of each of the 4 groups, in a cup stage (stage
/// 3); the first round is drawn at once
/// Original: `ConMercCup::create_semi_final_stage` (0x4c2330, con_merc_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn con_merc_cup_create_semi_final_stage(this: usize) {
    build_knockout_stage(League(this), 4, 3, 3, 0x9a7d6c, 0x21d, 0x23b, "cqs_10 classificados da merconorte");
}

/// rule: the Merconorte moves on one stage when the current one ends; after the 3 group stages (on reaching 3) it
/// builds the semi-finals; going past the last stage is an error
/// Original: `ConMercCup::advance_stage` (0x4c20b0, con_merc_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn con_merc_cup_advance_stage(this: usize) {
    let this = League(this);
    let f = this.current_stage() as i32;
    if f >= (this.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(0x9a7d6c, 0x1c7);
    }
    let f = f + 1;
    this.set_current_stage(f as usize);
    if f == 3 { // cqs10: the Merconorte semifinals after the groups
        covered!("cqs_10 merconorte semifinals");
        exe::conmerccup_create_semi_final_stage(this);
    }
}

// simplification: the semi-finals (0x4c2330) allocate and roll: they do not run twice. Original only; the plan: +0x30 goes up one
// (outside the last stage, which shows the box and changes nothing).

/// A nation's clubs for the Merconorte: up to 30, in club table order.
pub(crate) struct NationClubList {
    pub(crate) clubs: [usize; 30],
    pub(crate) n: u8,
}

impl NationClubList {
    pub(crate) fn new() -> Self {
        NationClubList { clubs: [0; 30], n: 0 }
    }

    pub(crate) fn por(&mut self, c: usize) {
        if self.n < 0x1e {
            self.clubs[self.n as usize] = c;
            self.n += 1;
        }
    }
}

/// `ConMercCup::select_invited_clubs()` (`con_merc_cup_select_invited_clubs`, thiscall, ret 0, con_merc_cup.cpp): builds the 16 invited clubs from
/// Mexico, Colombia, Peru, Bolivia and the MLS, shuffled. +0xf2 = 16 and the list +0xee (`exe::crt_malloc`(0x40): push; add esp,
/// 4 -> cdecl; out of memory, the box for line 0x262 and returns 0).
///
/// The clubs of the table ([0xae23b4], 0x245 bytes, [0xae235c] of them; the first national team, `exe::database_is_national_team`
/// database_is_national_team: push club; add esp, 4 -> cdecl, ends the search) with a nation (+0x53) go, by the
/// nation's id (its +0), to the lists of Mexico ([0x9cf3d0]), Colombia ([0x9cf29c]), Peru ([0x9cf428]) and Bolivia
/// ([0x9cf254]), up to 30 in each; those of another nation whose league (+0x57) is [0x9cf590] (the MLS) go to the
/// American league list, up to 12.
///
/// Each list is sorted by reputation and has its top band shuffled (`comp_util_sort_and_shuffle_top_clubs` comp_util_sort_and_shuffle_top_clubs: push
/// how many; push the count (word); push list; add esp, 0xc -> cdecl; uses random draws): Mexico 4, Colombia 5, Peru 3,
/// Bolivia 2, the American league 2.
///
/// The list: in slots 2..5 the top 4 of Mexico, 6..10 the 5 of Colombia, 11..13 the 3 of Peru, 14..15 the 2 of Bolivia;
/// in slots 0 and 1, without the American league competition ([[0xadadfc] + 4 × [0x9cf728]] = 0) the top 2 of its list;
/// with it, the champion of the last record of competition [0x9cf590] (0xae23d0 + 0x6b × id) and that of its
/// competition +4 (`comp_util_get_latest_placed_club` comp_util_get_latest_placed_club: push place; push competition; add esp -> cdecl), and, if
/// they are the same club, the runner-up of the first in slot 0.
///
/// The list is shuffled (`comp_util_shuffle_pointer_array`(list, 16): push; push; add esp, 8 -> cdecl; 3 × 16 random swaps). Returns 1.
///
/// The original keeps the lists on the stack without zeroing them: with fewer clubs than slots, it reads leftovers; the
/// copy reads zero [inference: in this career the four nations and the MLS have enough clubs; the comparer checks the
/// list].
pub(crate) unsafe fn select_invited_clubs(this: usize) -> u32 {
    write_usize(this + con_merc_cup::DRAWN_CLUB_COUNT, 0x10);
    let americana = read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_usize(KEY_CLUB_COMP_US_OPEN_CUP) * 4);
    let list = exe::crt_malloc(0x40);
    write_usize(this + con_merc_cup::DRAWN_CLUBS, list);
    if list == 0 {
        show_error_at(0x9a7d6c, 0x262);
        return 0;
    }
    let (mut mexico, mut colombia, mut peru, mut bolivia) = (NationClubList::new(), NationClubList::new(), NationClubList::new(), NationClubList::new());
    let mut mls = [0usize; 12];
    let mut n_mls = 0i8;
    let mut i = 0i32;
    let mut c = read_usize(G_CLUB_TABLE);
    while i < read_usize(G_CLUB_COUNT) as i32 {
        if exe::database_is_national_team(c) != 0 {
            break;
        }
        let nation = read_usize(c + club::NATION);
        if nation != 0 {
            let id = read_usize(nation);
            if id == read_usize(KEY_NATION_MEXICO) {
                mexico.por(c);
            } else if id == read_usize(KEY_NATION_COLOMBIA) {
                colombia.por(c);
            } else if id == read_usize(KEY_NATION_PERU) {
                peru.por(c);
            } else if id == read_usize(KEY_NATION_BOLIVIA) {
                bolivia.por(c);
            } else {
                let league = read_usize(c + club::DIVISION);
                if league != 0 && read_usize(league) == read_usize(KEY_CLUB_COMP_AMERICAN_MAJOR_LEAGUE) && n_mls < 0xc {
                    mls[n_mls as usize] = c;
                    n_mls += 1;
                }
            }
        }
        i += 1;
        c += club::SIZE;
    }
    covered!("cqs_11 merconorte guests");
    exe::comp_util_sort_and_shuffle_top_clubs(mexico.clubs.as_mut_ptr() as usize, mexico.n as u32, 4); // cqs11: the 4 from Mexico
    exe::comp_util_sort_and_shuffle_top_clubs(colombia.clubs.as_mut_ptr() as usize, colombia.n as u32, 5);
    exe::comp_util_sort_and_shuffle_top_clubs(peru.clubs.as_mut_ptr() as usize, peru.n as u32, 3);
    exe::comp_util_sort_and_shuffle_top_clubs(bolivia.clubs.as_mut_ptr() as usize, bolivia.n as u32, 2);
    exe::comp_util_sort_and_shuffle_top_clubs(mls.as_mut_ptr() as usize, n_mls as i16 as u16 as u32, 2);
    let slot = |k: usize, v: usize| write_usize(read_usize(this + con_merc_cup::DRAWN_CLUBS) + k * 4, v);
    slot(2, mexico.clubs[0]);
    slot(3, mexico.clubs[1]);
    slot(4, mexico.clubs[2]);
    slot(5, mexico.clubs[3]);
    for k in 0..5 {
        slot(6 + k, colombia.clubs[k]);
    }
    for k in 0..3 {
        slot(11 + k, peru.clubs[k]);
    }
    slot(14, bolivia.clubs[0]);
    slot(15, bolivia.clubs[1]);
    if americana == 0 {
        slot(0, mls[0]);
        slot(1, mls[1]);
    } else {
        let record = read_usize(G_CLUB_COMP_TABLE) + read_usize(KEY_CLUB_COMP_AMERICAN_MAJOR_LEAGUE) * 0x6b;
        covered!("cqs_11 american league champion");
        slot(0, exe::comp_util_get_latest_placed_club(record, 0)); // cqs11: the American league champion
        slot(1, exe::comp_util_get_latest_placed_club(read_usize(americana + 4), 0));
        let l = read_usize(this + con_merc_cup::DRAWN_CLUBS);
        if read_usize(l) == read_usize(l + 4) {
            slot(0, exe::comp_util_get_latest_placed_club(record, 1));
        }
    }
    exe::comp_util_shuffle_pointer_array(read_usize(this + con_merc_cup::DRAWN_CLUBS), 0x10);
    1
}

/// rule: the Merconorte invites 16: the best 4 of Mexico, 5 of Colombia, 3 of Peru and 2 of Bolivia (each list sorted
/// by reputation, with the top band shuffled: 3 times the places) and 2 from the American league (with its competition:
/// the latest MLS champion and that of its other competition, and the MLS runner-up if they are the same club; without
/// it, the 2 best MLS clubs); the final list is shuffled (3 × 16 swaps) before the groups
/// Original: `ConMercCup::select_invited_clubs` (0x4c2560, con_merc_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn con_merc_cup_select_invited_clubs(this: usize) -> u32 {
    select_invited_clubs(this)
}

/// The next stage of a tournament with groups and a knockout (`advance_stage`, virtual `+0x28`).
///
/// At the last stage (`+0x30` ≥ `+0x2c` − 1, signed), the box of the line and return; otherwise `+0x30` is incremented
/// and, on reaching `mata`, the knockout routine runs (direct call with the cup's ecx -> thiscall, ret 0).
pub(crate) unsafe fn con_merc_cup_advance_stage_cqs11_next_stage(this: League, file: usize, row: u32, knockout: i32, routine: usize, ramo: &'static str) {
    let f = this.current_stage() as i32;
    if f >= (this.stage_count() as i32).wrapping_sub(1) {
        return show_error_at(file, row);
    }
    let f = f + 1;
    this.set_current_stage(f as usize);
    if f == knockout {
        covered!(ramo);
        let m: unsafe extern "thiscall" fn(usize) = core::mem::transmute(routine);
        m(this.addr());
    }
}

// simplification: the knockout allocates and draws: it does not run twice. Original only; the plan: +0x30 goes up one (outside the last
// stage, which shows the box and changes nothing).
/// Comparer: runs only the original and checks +0x30 increased by one (unchanged on the last stage).
pub(crate) unsafe fn con_merc_cup_compare_advance_stage(name: &str, this: League, original: impl FnOnce()) {
    let f = this.current_stage() as i32;
    let last = f >= (this.stage_count() as i32).wrapping_sub(1);
    original();
    let after = this.current_stage() as i32;
    SCOREBOARD.record(after == if last { f } else { f + 1 }, || format!("{}({:#x}) stage {} -> {}", name, this.addr(), f, after));
}

/// Club k of the drawn list (+0xee pointers).
pub(crate) unsafe fn con_merc_cup_drawn_club(this: League, k: usize) -> usize {
    read_usize(read_usize(this.addr() + con_merc_cup::DRAWN_CLUBS) + k * 4) // cqr12: o sorteado k
}

/// rule: the Merconorte has 16 invited clubs (the best of four nations and two clubs of the American league
/// [inference], shuffled) in 4 groups of 4, home and away (3/1 points, one qualifies from each group, to the
/// semi-finals); it starts on 1 August; on the draw day group 1 stays in the cup's own table (drawn clubs 0 to 3) and
/// groups 2 to 4 are stages (4g + 4 to 4g + 7, always 4 teams); on the draw day: the clubs (`con_merc_cup_select_invited_clubs` (the 16 invited
/// clubs, shuffled)), the group 1 table, the fixtures, the sorted table, the other groups' stages and the predicted
/// positions; then the league day
/// Original: `ConMercCup::update_for_date` (0x4c2c90, con_merc_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn con_merc_cup_update_for_date(this: usize, today: usize, full: u32) -> u32 {
    let this = League(this);
    if this.active() == 0 && full != 0 {
        let day = this.next_draw_day() as u16; // cqr12: the draw day
        let year = (this.next_draw_year_offset() as u16).wrapping_add(this.year() as u16);
        if year == read_u16(today + 2) && day == read_u16(today) {
            covered!("cqr_12 merconorte draw");
            exe::conmerccup_select_invited_clubs(this);
            if exe::conmerccup_create_first_group_table(this) == 0 {
                show_error_at(0x9a7d6c, 0x385);
                // simplification: the original returns only al = 0 (the rest of eax is what the box left); the caller reads the byte
                return 0;
            }
            if exe::league_create_fixtures(this) == 0 {
                show_error_at(0x9a7d6c, 0x38b);
                // simplification: the original returns only al = 0 (the rest of eax is what the box left); the caller reads the byte
                return 0;
            }
            if exe::league_sort_table(this, 0) == 0 {
                show_error_at(0x9a7d6c, 0x392);
                // simplification: the original returns only al = 0 (the rest of eax is what the box left); the caller reads the byte
                return 0;
            }
            for g in 0..3i32 {
                exe::conmerccup_create_group_stage(this, g);
            }
            let predicted: unsafe extern "thiscall" fn(usize) = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::SET_PREDICTED_POSITIONS));
            predicted(this.addr());
            exe::crt_free(read_usize(this.addr() + con_merc_cup::DRAWN_CLUBS));
            write_usize(this.addr() + con_merc_cup::DRAWN_CLUBS, 0);
            this.set_active(1);
        }
    }
    exe::league_update_for_date(this, today, full) as u32 
}

// simplification: the clubs (shuffled), the tables, the matches and the league day do not run twice. Original only; the plan
// on the draw day (the copy’s condition): +0x45 = 1, the list +0xee cleared, the table of the first group and the 3 stages
// created and the current stage (+0x30) the last of them.

/// Rule: group 1 of the Copa Merconorte has 4 clubs, the first 4 drawn, each in the row of its order; human managers
/// get the group draw news.
///
/// The table of the Merconorte's first group: 4 teams (`.set_club_count(4)`), the table `.set_table()`
/// (`exe::crt_malloc`(0xec): push 0xec; add esp, 4 -> cdecl; 4 rows of 0x3b bytes; out of memory, the error box at line
/// 0x145 and returns 0), each row i with drawn club i (`con_merc_cup_drawn_club`) (`exe::league_init_table_row`
/// League::init_table_row: push 0; push 0; push club; push i; mov ecx, this -> thiscall, ret 0x10), the group draw news
/// (`exe::league_send_group_draw_news`: mov ecx, this -> thiscall, ret 0) and returns 1. The same body as
/// `init_group_a_table` of the African Cup (only the file and the error box line change).
/// Original: `ConMercCup::create_first_group_table` (0x4c1de0, con_merc_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn con_merc_cup_create_first_group_table(this: usize) -> u32 {
    let this = League(this);
    this.set_club_count(4);
    let t = exe::crt_malloc(0xec);
    this.set_table(t);
    if t == 0 {
        show_error_at(0x9a7d6c, 0x145);
        return 0;
    }
    let mut i = 0i8;
    while (i as i16) < this.club_count() {
        covered!("cqr_12 first group row");
        // simplification: the index goes in a dword whose 3 high bytes are stack leftovers; 0x687430 reads only the byte (char)
        exe::league_init_table_row(this, i as u8 as u32, con_merc_cup_drawn_club(this, i as usize), 0, 0);
        i = i.wrapping_add(1);
    }
    exe::league_send_group_draw_news(this);
    1
}

// simplification: the table is allocated (and each row allocates the history) and the news goes to the managers: does not run twice. Only the
// original; the plan: returns 1, 4 teams and in row i (0x3b bytes) the drawn team i with position i (+4).

/// Rule: each of the other groups of the Copa Merconorte is a league stage with the next 4 drawn clubs (4g + 4 to 4g +
/// 7), the cup's rules and year and the cup's round table for the group; human managers get the news.
///
/// SEH frame only for the stage's new: no destructor on the normal path. Builds the stage of group g + 1 (g from 0 to
/// 2, on the draw day). The teams in a vector of 4 pointers (`exe::crt_malloc`(0x10): push; add esp, 4 -> cdecl; out of
/// memory, the error box at line 0x1e9 and 0): drawn clubs 4g + 4 to 4g + 7 (`con_merc_cup_drawn_club`); the round
/// table through virtual `comp_vtable::CREATE_SCHEDULE` (push 0; push &id; push &rounds; push g; mov ecx, this ->
/// thiscall, ret 0x10); the stage (`exe::crt_operator_new`(0xee) push; add esp, 4 -> cdecl; the League_Stage
/// constructor `FN_LEAGUE_STAGE_LEAGUE_STAGE`, thiscall, ret 0x58, 22 arguments: the cup, the teams (4), the vector,
/// `.legs()` (word), `.competition()`, the round table, the rounds (word), `.win_points()`, `.draw_points()`,
/// `.match_category()`, &`league::TIEBREAKS`, &`league::PROMOTED_COUNT`, the year `.year()` (word), g, the id (word),
/// `.importance()`, 2, 0, `.league_flags()` (word), −1, 0, 2; the original pushes the words and bytes with garbage in
/// the high bytes, which the constructor does not read: the copy passes clean values) into `.stages()`[g]; the vector
/// and the round table freed (`exe::crt_free`). No stage: the error box at line 0x1ff and 0. With it: the group news
/// (`exe::league_send_group_draw_news` on the stage), `.set_current_stage(g)` and 1.
/// Original: `ConMercCup::create_group_stage` (0x4c2140, con_merc_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn con_merc_cup_create_group_stage(this: usize, g: i32) -> u32 {
    let this = League(this);
    #[allow(clippy::type_complexity)]
    let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, i32, u32, u32) -> usize =
        core::mem::transmute(FN_LEAGUE_STAGE_LEAGUE_STAGE);
    let teams = exe::crt_malloc(0x10);
    if teams == 0 {
        show_error_at(0x9a7d6c, 0x1e9);
        return 0;
    }
    let mut k = g * 4 + 4;
    while k < g * 4 + 8 {
        let n = (k - (g * 4 + 4)) as usize;
        covered!("cqr_12 group team");
        write_usize(teams + n * 4, con_merc_cup_drawn_club(this, k as usize)); // cqr12: the team in the group slot
        k += 1;
    }
    let rounds_of_cup: unsafe extern "thiscall" fn(usize, i32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rodadas, mut id) = (0i16, 0i16);
    let table = rounds_of_cup(this.addr(), g, &mut rodadas, &mut id, 0);
    let p = exe::crt_operator_new(0xee);
    let stage = if p != 0 {
        construct(
            p,
            this.addr(),
            4,
            teams,
            this.legs() as u16 as u32,
            this.competition().addr(),
            table,
            rodadas as u16 as u32,
            this.win_points() as u32 ,
            this.draw_points() as u32 ,
            this.match_category() as u32 ,
            this.addr() + league::TIEBREAKS,
            this.addr() + league::PROMOTED_COUNT,
            this.year() as u16 as u32,
            g as u32,
            id as u16 as u32,
            this.importance() as u32 ,
            2,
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
        show_error_at(0x9a7d6c, 0x1ff);
        return 0;
    }
    exe::league_send_group_draw_news(f);
    this.set_current_stage(g as usize);
    1
}

// simplification: the stage is allocated and the news goes to the managers: does not run twice. Original only; the plan: returns 1 with the
// stage in [+0xc][g], +0x30 = g, the stage with the teams and the cup year and, in its table (+0xb1, rows of 0x3b bytes), the
// drawn 4g + 4 to 4g + 7 (in any order: the constructor sorts the table).

/// rule: the Copa Merconorte starts with groups (stages below 3, id 0x3e9 + stage: 4 groups [inference]) of six rounds
/// on Tuesdays every 15 days, from 9/9 to 18/11; the knockout (stage 3): semi-final drawn on 19/11 and played on 25/11
/// over two legs (7 days), final drawn on 3/12 and a single match on 9/12; category 8; tie-break 3
/// Original: `ConMercCup::create_schedule` (0x4c1960, con_merc_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn con_merc_cup_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    build_stage_schedule(Cup(this), merconorte_stage(stage), rounds, extra, league, 0x9a7d6c)
}

/// rule: the Copa Merconorte groups are home and away, 3/1 points, tiebreak 1, 2, 3, one qualifier per group, category
/// 7, starts on day 1 of month 7 [inference: 1 August], prize fund of 2,000,000
/// Original: `ConMercCup::set_up_rules` (0x4c1ed0, con_merc_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn con_merc_cup_set_up_rules(this: usize) -> u32 {
    covered!("cqj_11 merconorte rules");
    apply_cup_rules(League(this), &MERCONORTE_RULES, MERCONORTE_RULES.day, 3)
}

/// Rule: the Merconorte records: in the groups (stages below 3) the qualified club gets the record of round 0x82 and
/// the club going out the failed record (weight 0x28 both); in the knockout (stage 3) elimination and qualification
/// weigh by round (50 to 100 over the 2 rounds) and the winner and runner-up get the final records.
///
/// `ConMercCup::update_staff_records_for_status(club, outcome, stage, _, fixture, final)` (the virtual +0x44); returns
/// 0. Stage (signed byte) below 3: outcome 6, the qualification (`european_cup_add_qualified_record`: 0, 0x82, 0x28);
/// 0xfe, the failure (`european_cup_add_failed_to_qualify_record`: 0x41c, 0x28). Stage 3, weight =
/// `scale_by_round`(0x32, 0x64, the fixture's `round_number()`, 2): 0xff, the elimination
/// (`european_cup_add_knocked_out_record`: `round_prefix()`, `round_name()`, the weight); 0, the qualification with
/// `round_prefix()` and the name word +0x6f of the fixture's round in the round table of stage 3 ([`cup::STAGES`][3] +
/// `cup::ROUND_TABLE`; the high 16 bits the original pushes are the stage pointer's); 1, the winner (0x86a800); 2, the
/// runner-up (0x86b0b0). Anything else, and above stage 3: nothing.
/// Original: `ConMercCup::update_staff_records_for_status` (0x4c2940, con_merc_cup.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn con_merc_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, final_: u32) -> u32 {
    let g = Fixture(game);
    let (d, f) = (outcome as u8, stage as u8 as i8);
    let comp = read_usize(this + 4);
    if f < 3 {
        if d == 6 {
            covered!("cqx_10 merconorte group qualified");
            european_cup_add_qualified_record(club, comp, 0, 0x82, 0x28);
        } else if d == 0xfe {
            european_cup_add_failed_to_qualify_record(club, comp, 0x41c, 0x28);
        }
    } else if f == 3 {
        match d {
            0xff => {
                let weight = scale_by_round(0x32, 0x64, g.round_number(), 2);
                european_cup_add_knocked_out_record(club, comp, g.round_prefix() as u16 as u32, g.round_name() as u16 as u32, weight);
            }
            0 => {
                let weight = scale_by_round(0x32, 0x64, g.round_number(), 2);
                let knockout = read_usize(read_usize(this + cup::STAGES) + 0xc);
                let name = read_u16(read_usize(knockout + cup::ROUND_TABLE).wrapping_add((g.round_number() as isize * cup_round::SIZE as isize) as usize) + cup_round::ROUND_CODE + 0x68) as u32;
                european_cup_add_qualified_record(club, comp, g.round_prefix() as u16 as u32, (knockout as u32 & 0xffff_0000) | name, weight);
            }
            1 => cup_record_final_result(0x86a800, club, g, final_),
            2 => cup_record_final_result(0x86b0b0, club, g, final_),
            _ => {}
        }
    }
    0
}

pub(crate) unsafe extern "thiscall" fn compare_con_merc_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, final_: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_CON_MERC_CUP_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, final_);
    SCOREBOARD.record(r == 0, || format!("con_merc_cup_update_staff_records_for_status({:#x}, {}, {}) returned {}", club, outcome as u8, stage as u8, r));
    r
}

/// The Mercosur Cup at career creation: the year and the database competition, discipline rule 255 and importance 15;
/// a new cup has league flags 0x28, four stages, the rules and the statistics (see `build_mercosur_cup`).
/// Original: `ConMercCup::ConMercCup` (0x4c16f0, con_merc_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_con_merc_cup(this: usize, year: u32, record: usize) -> usize {
    build_mercosur_cup(League(this), year, record) // cqw5: the Mercosur Cup
}

/// Comparer for `construct_con_merc_cup`: only the original runs (it allocates and reads the save file), then the plan
/// is checked (`cup_constructor_plan_mismatch`, without the round table).
pub(crate) unsafe extern "thiscall" fn compare_construct_con_merc_cup(this: usize, year: u32, record: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_CON_MERC_CUP)(this, year, record);
    let error = cup_constructor_plan_mismatch(this, r, year, record, 0x968b40, &MERCOSUR_CUP_CTOR_FIELDS, false);
    SCOREBOARD.record(error.is_none(), || format!("construct_con_merc_cup({:#x}, {}, {:#x}): {}", this, year as u16, record, error.clone().unwrap_or_default()));
    r
}

/// The Merconorte season turnover: the first half (`conmebol_free_season`), the next year and the rules; only with them
/// `league::ACTIVE` = 0 (the box for line 0x1b1 leaves it as it was).
/// Original: `ConMercCup::start_new_season` (0x4c1fb0, con_merc_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn con_merc_cup_start_new_season(this: usize) -> u32 {
    let this = League(this);
    let league = this;
    conmebol_free_season(league);
    conmebol_next_year(league);
    let r = conmebol_set_up_rules_again(league, 0x9a7d6c, 0x1b1);
    if r != 0 {
        this.set_active((0) as usize);
    }
    r
}

pub(crate) unsafe extern "thiscall" fn compare_con_merc_cup_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_CON_MERC_CUP_START_NEW_SEASON);
    conmebol_compare_new_season("con_merc_cup_start_new_season", this, false, || o(this))
}

/// The Merconorte predicted positions, by the rounds of stage 3 (the knockout) and in blocks of 4 for those staying in
/// the groups (the error box at line 0x32e).
/// Original: `ConMercCup::set_predicted_positions` (0x4c2a90, con_merc_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn con_merc_cup_set_predicted_positions(this: usize) {
    con_merc_cup_predicted_positions(this, 3, 4, 0x9a7d6c, 0x32e)
}

pub(crate) unsafe extern "thiscall" fn compare_con_merc_cup_set_predicted_positions(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_CON_MERC_CUP_SET_PREDICTED_POSITIONS);
    con_merc_cup_check_predicted("con_merc_cup_set_predicted_positions", this, 3, 4, || o(this))
}

/// The constructor of the Mercosur Cup (`ConMercCup::ConMercCup(year, record)`), run once, at career creation.
///
/// On the League base (League::League `exe::new_league`, thiscall, ret 0): the competition record (`league::COMPETITION`),
/// the vtable 0x968b40, the year (`set_year`), `discipline_rule` 0xff, the drawn club list `con_merc_cup::DRAWN_CLUBS` = 0 and `importance` 0xf;
/// substitutes, substitutions and the prize fund stay as the base left them. If the saved state loads
/// (`exe::league_load_from_temp_file`: push 1; mov ecx, this -> thiscall, ret 4; returns nonzero), returns this.
///
/// On a new cup, in order: `league_flags` 0x28, `stage_index` 0xff, `current_stage` −1, `stage_count` 4 and the stage
/// vector (`exe::crt_malloc` of 0x10: push; add esp, 4 -> cdecl, unchecked); the rules (ConMercCup::set_up_rules
/// 0x4c1ed0, thiscall, ret 0; the error box of line 0x4d, source 0x9a7d6c, and this when it returns 0); `club_count` 0
/// and `table` 0; the statistics (`create_comp_stats_at_8`; the box of line 0x59 and this without them); `active` 0.
/// Returns this.
pub(crate) unsafe fn build_mercosur_cup(this: League, year: u32, record: usize) -> usize {
    exe::new_league(this);
    write_u32(this.addr() + league::COMPETITION, record as u32);
    write_u32(this.addr(), 0x968b40);
    this.set_year(year as u16 as i16);
    this.set_discipline_rule(0xff);
    write_u32(this.addr() + con_merc_cup::DRAWN_CLUBS, 0);
    this.set_importance(0xf);
    if exe::league_load_from_temp_file(this, 1) != 0 {
        return this.addr();
    }
    covered!("cqw_5 mercosur cup new");
    this.set_league_flags(0x28);
    this.set_stage_index(stage_index::MAIN);
    this.set_current_stage((0xffff_ffff) as usize);
    this.set_stage_count((0x4) as usize);
    this.set_stages((exe::crt_malloc(0x10) as u32) as usize);
    let set_up_rules: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(FN_CONMERCCUP_SET_UP_RULES); // ConMercCup::set_up_rules
    if set_up_rules(this.addr()) == 0 {
        show_error_at(0x9a7d6c, 0x4d);
        return this.addr();
    }
    this.set_club_count(0);
    this.set_table((0) as usize);
    if !create_comp_stats_at_8(this.addr()) {
        show_error_at(0x9a7d6c, 0x59);
        return this.addr();
    }
    this.set_active((0) as usize);
    this.addr()
}

/// The predicted positions body: without statistics (+8), the error box `line`; the list +0xee of +0xf2 invited clubs
/// sorted by reputation (`exe::crt_qsort`(list, n, 4, 0x4b07d0), cdecl); the round table of stage `stage` through
/// `comp_vtable::CREATE_SCHEDULE` (push 0; push &extra; push &rounds; push stage; mov ecx, this -> thiscall, ret
/// 0x10); each club of the plan with its position (`exe::comp_stats_set_club_final_position`(stats, club, position),
/// thiscall, ret 8; the original pushes the byte with garbage in the high bytes, the routine reads the byte); the table
/// freed (`exe::crt_free`).
pub(crate) unsafe fn con_merc_cup_predicted_positions(this: usize, stage: u32, group: u32, file: usize, line: u32) {
    if read_usize(this + 8) == 0 {
        return show_error_at(file, line);
    }
    exe::crt_qsort(read_usize(this + con_merc_cup::DRAWN_CLUBS), read_usize(this + con_merc_cup::DRAWN_CLUB_COUNT) as u32, 4, 0x4b07d0usize);
    let create_schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = create_schedule(this, stage, &mut rounds, &mut extra, 0);
    for (c, p) in con_merc_cup_predicted_plan(this, table, rounds, group) {
        exe::comp_stats_set_club_final_position(read_usize(this + 8), c, p as u32);
    }
    exe::crt_free(table);
}

pub(crate) unsafe fn con_merc_cup_check_predicted(name: &str, this: usize, _stage: u32, _group: u32, o: impl FnOnce()) {
    o();
    let stats = read_usize(this + 8);
    let list = read_usize(this + con_merc_cup::DRAWN_CLUBS);
    let n = read_usize(this + con_merc_cup::DRAWN_CLUB_COUNT) as i32;
    if stats == 0 || list == 0 || !(1..=256).contains(&n) {
        return;
    }
    let mut read: Vec<i32> = Vec::new();
    for k in 0..n as usize {
        let c = read_usize(list + k * 4);
        let e = if c != 0 { exe::comp_stats_find_club_entry(stats, c) } else { 0 };
        read.push(if e != 0 { read_u8(e + comp_stats_club::FINAL_POSITION) as i32 } else { -1 });
    }
    let ok = read[0] == 1 && read.iter().all(|&x| x >= 1) && read.windows(2).all(|w| w[0] <= w[1]);
    SCOREBOARD.record(ok, || format!("{}({:#x}): positions {:?}", name, this, read));
}

/// The calls of the CONMEBOL cups' predicted positions (0x4c2a90, 0x4c4210 and 0x4c5a90, the same body), in order: the
/// invited list (+0xee, +0xf2 clubs) already sorted; the rounds of the table `table` (`cup_round::SIZE`-byte records;
/// the word `cup_round::TIES` of each, those leaving in it), from the last to the first: the last gives position 1 to
/// those leaving in it and, like all of them, the running position (which goes up with each club) to as many again;
/// those remaining go in blocks of `group` with the position of the block's start. Returns (club, position).
pub(crate) unsafe fn con_merc_cup_predicted_plan(this: usize, table: usize, rounds: i16, group: u32) -> Vec<(usize, u8)> {
    let mut v = Vec::new();
    let list = read_usize(this + con_merc_cup::DRAWN_CLUBS);
    let mut i: i16 = 0;
    let mut bl: u8 = 1;
    let mut current: u8 = 1;
    let mut r = rounds as i32 - 1;
    while r >= 0 {
        let p = table + r as usize * cup_round::SIZE + cup_round::TIES;
        if r == rounds as i32 - 1 {
            let mut j: i16 = 0;
            while j < read_i16(p) {
                v.push((read_usize(list + i as isize as usize * 4), current));
                i = i.wrapping_add(1);
                bl = bl.wrapping_add(1);
                j += 1;
            }
        }
        current = bl;
        let mut j: i16 = 0;
        while j < read_i16(p) {
            v.push((read_usize(list + i as isize as usize * 4), current));
            i = i.wrapping_add(1);
            bl = bl.wrapping_add(1);
            j += 1;
        }
        r -= 1;
    }
    let mut pos = bl;
    while (i as i32) < read_usize(this + con_merc_cup::DRAWN_CLUB_COUNT) as i32 {
        v.push((read_usize(list + i as isize as usize * 4), pos));
        bl = bl.wrapping_add(1);
        if bl as u32 == pos as u32 + group {
            pos = bl;
        }
        i = i.wrapping_add(1);
    }
    v
}

/// The fixed fields the Mercosur Cup constructor writes (offset, width, value), checked by the comparer.
pub(crate) const MERCOSUR_CUP_CTOR_FIELDS: [(usize, u8, u32); 10] = [(league::STAGE_COUNT, 4, 0x4), (league::CURRENT_STAGE, 4, 0xffffffff), (league::CLUB_COUNT, 2, 0x0), (league::STAGE_INDEX, 1, 0xff), (league::ACTIVE, 4, 0x0), (league::DISCIPLINE_RULE, 1, 0xff), (league::IMPORTANCE, 1, 0xf), (league::TABLE, 4, 0x0), (league::LEAGUE_FLAGS, 2, 0x28), (con_merc_cup::DRAWN_CLUBS, 4, 0x0)];

/// Destroys the Copa Merconorte (`drop_group_cup` without an entrant list).
/// Original: `ConMercCup::~ConMercCup` (0x4c18a0, con_merc_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_con_merc_cup(this: usize) {
    drop_group_cup(this, 0x968b40, false);
}

/// The comparers of the destructors: they free memory (cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_drop_con_merc_cup(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_CON_MERC_CUP)(this)
}

/// The scalar deleting destructor of the Copa Merconorte: `ConMercCup::~ConMercCup` and, with bit 0 of `flags`, the object (`delete_through`).
/// Original: `ConMercCup::scalar_deleting_destructor` (0x4c1880, con_merc_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_con_merc_cup(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x4c18a0)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_con_merc_cup(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_CON_MERC_CUP)(this, flags)
}

/// rule: the Copa Merconorte news of a club's fate: in the groups (stages below 3) qualification and elimination
/// through the generic group sentence, or "{club} through to semi finals" for a club going through with no news object;
/// in the knockout (stage 3) the tie result (`write_group_cup_fate_news`).
/// Original: `ConMercCup::build_fate_news_text` (0x4c1cc0, con_merc_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn con_merc_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    write_group_cup_fate_news(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 3, 0x9a7dac, "cx03_14 merconorte through to semi finals") // cx03_14: the knockout at stage 3
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_con_merc_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_CON_MERC_CUP_BUILD_FATE_NEWS_TEXT);
    compare_group_cup_fate_news("con_merc_cup_build_fate_news_text", 3, club_id, outcome, stage, news, text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| con_merc_cup_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t));
}

/// rule: in the Copa Merconorte groups (stages below 3) the group places 1 to 4 become the cup places 1, 5, 9 and 13 for
/// the current and best codes, and 3, 5, 9 and 13 for the worst; from the knockout on the codes stay as they come.
/// Original: `ConMercCup::set_club_progress` (0x4c2e40, con_merc_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn con_merc_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    conmebol_group_cup_club_progress(this, club, stage, current, best, worst, 3, ([1, 5, 9, 0xd], [1, 5, 9, 0xd], [3, 5, 9, 0xd]), "cx03_15 merconorte group progress")
}

pub(crate) unsafe extern "thiscall" fn compare_con_merc_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_CON_MERC_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("con_merc_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || con_merc_cup_set_club_progress(this, club, stage, current, best, worst));
}
