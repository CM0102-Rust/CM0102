// ---------- rxg_4: a negotiated loan contract submitted (transfer_manager.cpp) ----------

/// The "Error" box of transfer_manager.cpp at `line`, the offer's status 0x10 and the offer scheduled
/// (`exe::transfer_manager_schedule_offer` with 1, 0): the failed submission.
unsafe fn loan_contract_submission_failed(this: usize, offer: usize, line: u32) {
    show_error_at(TRANSFER_MANAGER_CPP, line);
    write_u8(offer + offer::STATUS, 0x10);
    exe::transfer_manager_schedule_offer(this, offer, 1, 0);
}

/// Submits a negotiated loan contract: the loan offer and the person's contract with the agreed share of the wage.
///
/// `TRANSFER_MANAGER::submit_loan_contract_offer(&offer)`: the person (`offer::TARGET_STAFF_ID`) and the club
/// (`offer::BUYER_CLUB_ID`); the loan negotiation item (`transfer_manager_fields::LOAN_NEGOTIATIONS`, a list of 0x50-byte
/// contracts: +0 the person's id, +4 the club's) of the two. With it and the person's contract (`exe::
/// contract_manager_get_contract`): the share of the wage the club pays = item +0xc × 100 / the contract's wage (+0xc),
/// as a signed byte, cut down to tens; then lowered by 10 while above 0 and the club's share (wage × share / 100) is
/// above the club's wage limit (`exe::finance_get_max_wage` with the person and -1); below 0 it is 0. The item's date
/// (+0x2d) becomes two weeks from today (`exe::date_add_weeks`) when it has passed or is less than 7 days away
/// (`exe::date_days_since`). Then a loan offer (`exe::transfer_offer_init_loan_offer`) and a contract from the current
/// one (`exe::staff_contract_init_from_current_contract` with the item's date, the share and the item's bytes +0x1c
/// and +0x1d), both added (`exe::transfer_manager_add_transfer_offer`, `exe::contract_manager_add_contract_offer` with
/// the offer's slot and serial, 0xb, 0, 1, 0), and the local offer destroyed. No item (or no list): the "Error" box at
/// line 0xb11; no contract: line 0xb1a; both mark the offer 0x10 and schedule it.
///
/// The original builds the offer and the contract in stack locals their constructors do not fill whole; the copy
/// starts them zeroed, as `make_loan_offer` does (the residue would go into the stored offer).
/// Original: `TRANSFER_MANAGER::submit_loan_contract_offer` (0x8c0f40, transfer_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn transfer_manager_submit_loan_contract_offer(this: usize, offer_ref: usize) {
    let offer = read_usize(offer_ref);
    let person = staff_at(read_i32(offer + offer::TARGET_STAFF_ID) as isize);
    let club = club_at(read_i32(offer + offer::BUYER_CLUB_ID) as isize);
    let loans = read_usize(this + transfer_manager_fields::LOAN_NEGOTIATIONS);
    let mut item = 0;
    if loans != 0 {
        llist_restart(Llist(loans));
        loop {
            let e = exe::llist_get_next(loans);
            if e == 0 || (read_i32(person.addr()) == read_i32(e) && read_i32(club.addr()) == read_i32(e + loan_negotiation::CLUB_ID)) {
                item = e;
                break;
            }
        }
    }
    if item == 0 {
        return loan_contract_submission_failed(this, offer, 0xb11);
    }
    let contracts = read_usize(G_CONTRACT_MANAGER);
    if exe::contract_manager_get_contract(contracts, person) == 0 {
        return loan_contract_submission_failed(this, offer, 0xb1a);
    }
    covered!("rxg_4 loan contract submitted");
    let wage = read_i32(exe::contract_manager_get_contract(contracts, person) + 0xc); // the contract's wage
    let raw = (read_i32(item + 0xc).wrapping_mul(100) / wage) as i8; // +0xc: the agreed amount
    let mut share = ((raw / 10) as u8).wrapping_mul(10) as i8;
    let limit = exe::finance_get_max_wage(exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), club), person, -1i32 as u32);
    while share > 0 && read_i32(exe::contract_manager_get_contract(contracts, person) + 0xc).wrapping_mul(share as i32) / 100 > limit {
        share = share.wrapping_sub(10); // rxg_4: ten points less
    }
    let share = share.max(0);
    let date = item + 0x2d; // the item's date (day +0x2d, year +0x2f)
    let today_day = read_i16(G_CURRENT_DATE);
    let today_year = read_u16(G_CURRENT_DATE + 2);
    let passed = today_year > read_u16(date + 2) || (today_year == read_u16(date + 2) && today_day > read_i16(date));
    if passed || exe::date_days_since(date, read_u32(G_CURRENT_DATE), read_u32(G_CURRENT_DATE + 4)) < 7 {
        let mut later = [0u8; 8];
        let mut scratch = [0u8; 8];
        let r = exe::date_add_weeks(G_CURRENT_DATE, &mut later, 2);
        exe::date_operator_3d(date, scratch.as_mut_ptr() as usize, r);
    }
    let (b1d, b1c) = (read_i8(item + 0x1d) as i32 as u32, read_i8(item + 0x1c) as i32 as u32);
    let mut o = [0u8; 0x44];
    exe::new_transfer_offer(o.as_mut_ptr() as usize);
    exe::transfer_offer_init_loan_offer(o.as_mut_ptr(), person, club);
    let mut c = [0u8; 0x50];
    exe::new_staff_contract(c.as_mut_ptr() as usize);
    exe::staff_contract_init_from_current_contract(c.as_mut_ptr() as usize, person, club, date as u32, share as u8 as u32, b1c, b1d);
    exe::transfer_manager_add_transfer_offer(this, o.as_mut_ptr(), c.as_mut_ptr());
    let field = |k: usize| u32::from_le_bytes([o[k], o[k + 1], o[k + 2], o[k + 3]]);
    exe::contract_manager_add_contract_offer(contracts, c.as_mut_ptr(), field(offer::SLOT_INDEX) as usize, field(offer::SERIAL) as usize, 0xb, 0, 1, 0);
    exe::drop_transfer_offer(o.as_mut_ptr() as usize);
}

/// Comparer for `transfer_manager_submit_loan_contract_offer`: the original only (it adds the offer and the contract).
pub(crate) unsafe extern "thiscall" fn compare_transfer_manager_submit_loan_contract_offer(this: usize, offer_ref: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_TRANSFER_MANAGER_SUBMIT_LOAN_CONTRACT_OFFER)(this, offer_ref)
}

// ---------- r7_06_1: the fixed matches of the 2002 World Cup qualifying campaigns and the South American one (wc_europe_league.cpp, wc_south_american_league.cpp) ----------

/// One fixed 2002 South American fixture: (day, month from 0, year, home nation key, home goals, away nation key, away
/// goals); goals −1: not played.
pub(crate) type Fixed2002Fixture = (u8, u8, u16, usize, i8, usize, i8);

/// WcSouthAmericanLeague::add_fixed_fixture (thiscall, ret 0x20; hooked: the copy below), called by the campaign load.
pub(crate) const FN_WC_SOUTH_AMERICAN_LEAGUE_ADD_FIXED_FIXTURE: usize = 0x922350;

/// Builds one fixed 2002 qualifying match of section `league` in record `r` (zeroed, `fixture::SIZE` bytes) and adds it
/// to the calendar; true when it carries a result (home goals not −1).
///
/// The record: `fixture::COMP_ID` and `fixture::COMPETITION` from the section's competition, the stats slot −1, the
/// season year (`year()`), round name 0, round prefix `stage_id`, round number 0, the round rules, tie rules and
/// category of the section (`round_draw_rules()`, `match_rules()`, `match_category()`), stage 0xff, result marks 0,
/// side marks 1, stage index `stage_index`, the goals given (0xff: none) and the half-time, extra-time, shoot-out and
/// aggregate bytes 0xff; the squad rules: substitutes named (`substitutes_named()`, low nibble) and substitutions
/// allowed (`substitutions_allowed()`, next nibble), bits 8..11 cleared. The date (Date::Date `exe::date_date_549f70`
/// of day, month, year, −1) as the match date and the next round date; the time slice 1 on weekday 5 or 6
/// (`exe::date_get_weekday`, asked a second time when the first is not 5), else 2. The clubs are the national teams of
/// the nation ids `home` and `away` (`national_team_of_id`; their ids read with no null check). The venue
/// (`exe::stadium_set_fixture_venue` of `G_STADIUM`: venue 0, the record, stadium −1). A date after the game's start
/// date (`G_GAME_START_DATE`: a later year, unsigned, or the same year and a later day, signed) clears both goals to
/// 0xff. Then `exe::fixture_manager_add_fixture`(record, 1).
///
/// Defect of the original: it reads the squad-rules word of its stack record before writing it and keeps bits 12..15
/// (the high nibble of `fixture::FLAGS`) from that uninitialised stack; the copy leaves them 0.
pub(crate) unsafe fn add_fixed_qualifying_fixture(league: League, r: Fixture, stage_id: i16, stage_index: u8, day: u32, month: u32, year: u32, home: u32,
    home_goals: u32, away: u32, away_goals: u32) -> bool {
    let competition = league.competition().addr();
    r.set_comp_id(read_i32(competition));
    r.set_competition(Competition(competition));
    r.set_match_stats_slot(u32::MAX as usize);
    r.set_season_year(league.year() as u16);
    r.set_round_name(round_name::NONE);
    r.set_round_prefix(stage_id);
    r.set_round_number(0);
    r.set_round_draw_rules(league.round_draw_rules() as u16);
    r.set_tie_rules(league.match_rules() as u16);
    r.set_category(league.match_category());
    r.set_stage(0xff);
    r.set_home_result_mark(result_mark::NONE);
    r.set_away_result_mark(result_mark::NONE);
    r.set_home_side_mark(1);
    r.set_away_side_mark(1);
    r.set_stage_index(stage_index);
    r.set_home_goals(home_goals as u8 as i8);
    r.set_away_goals(away_goals as u8 as i8);
    for k in fixture::HOME_GOALS_HALF_TIME..=fixture::AWAY_AGGREGATE {
        write_u8(r.addr() + k, 0xff);
    }
    r.set_squad_rules((league.substitutes_named() & 0xf) as u16 | ((league.substitutions_allowed() & 0xf) as u16) << 4);
    let mut date = [0u16; 4];
    exe::date_date_549f70(&mut date, day, month, year, u32::MAX);
    r.set_day(date[0]);
    r.set_year(date[1]);
    let weekend = exe::date_get_weekday(date.as_mut_ptr() as usize) as i16 == 5 || exe::date_get_weekday(date.as_mut_ptr() as usize) as i16 == 6;
    r.set_time_slice(if weekend { 1 } else { 2 }); // r7_06_1: weekend slice
    r.set_next_round_day(date[0]);
    r.set_next_round_year(date[1]);
    let (home_team, away_team) = (Club(national_team_of_id(home as usize)), Club(national_team_of_id(away as usize)));
    r.set_home_club(home_team);
    r.set_away_club(away_team);
    r.set_home_club_id(read_usize(home_team.addr()));
    r.set_away_club_id(read_usize(away_team.addr()));
    exe::stadium_set_fixture_venue(read_usize(G_STADIUM), 0usize, r.addr(), u32::MAX as usize);
    let (start_day, start_year) = (read_i16(G_GAME_START_DATE), read_u16(G_GAME_START_DATE + 2));
    if start_year < date[1] || (start_year == date[1] && start_day < date[0] as i16) {
        covered!("r7_06_1 fixed match still to play");
        r.set_home_goals(-1);
        r.set_away_goals(-1); // r7_06_1: future match without goals
    }
    exe::fixture_manager_add_fixture(read_usize(G_FIXTURE_MANAGER), r.addr(), 1);
    r.home_goals() != -1
}

/// The section's result method (`comp_vtable::ADD_RESULT`: thiscall(record, 0)) on a fixed match.
unsafe fn add_fixed_match_result(league: League, r: Fixture) {
    let add: unsafe extern "thiscall" fn(usize, usize, u32) -> i32 = core::mem::transmute(vtable_method(league, comp_vtable::ADD_RESULT));
    add(league.addr(), r.addr(), 0);
}

/// rule: a historical European qualifying match of the 2002 campaign goes into the calendar with its score; when it was
/// already played by the game's start date, its group table takes the result, and the runners-up table is redone
///
/// `this.add_fixed_result(stage, day, month, year, home, home_goals, away, away_goals)`, with stage a signed byte (−1:
/// the section's own group). Without a stage vector (`stages()`), with a stage after the current one
/// (`current_stage()`, signed) or a missing stage object: the error box of line 0xa32. A year outside 2000..=2001
/// (unsigned word) or a stage outside −1..=7: the box of line 0xa39. Otherwise the match
/// (`add_fixed_qualifying_fixture`, the round prefix the `stage_id()` of the stage object, or of the section for −1,
/// stage index the stage); with a result, the section's `comp_vtable::ADD_RESULT` and the stage's table sorted
/// (`exe::league_sort_table`, rows 0). In both cases the runners-up table filled again
/// (`exe::wceuropeleague_fill_runners_up_table`).
/// Original: `WcEuropeLeague::add_fixed_result` (0x91db60, wc_europe_league.cpp, thiscall, ret 0x20).
pub(crate) unsafe extern "thiscall" fn wc_europe_league_add_fixed_result(this: usize, stage: u32, day: u32, month: u32, year: u32, home: u32, home_goals: u32,
    away: u32, away_goals: u32) {
    let league = League(this);
    let stage = stage as u8 as i8;
    let stage_object = |s: i8| read_usize(league.stages().wrapping_add((s as isize as usize).wrapping_mul(4)));
    if league.stages() == 0 || stage as i32 > league.current_stage() as i32 || (stage != -1 && stage_object(stage) == 0) {
        show_error_at(wc_cup_turnover_consts::WC_EUROPE_LEAGUE_CPP, 0xa32);
        return;
    }
    if !(0x7d0..=0x7d1).contains(&(year as u16)) || !(-1..=7).contains(&stage) {
        show_error_at(wc_cup_turnover_consts::WC_EUROPE_LEAGUE_CPP, 0xa39);
        return;
    }
    covered!("r7_06_1 european fixed match");
    let stage_id = League(if stage == -1 { this } else { stage_object(stage) }).stage_id();
    let mut record = [0u8; 0x60];
    let r = Fixture(record.as_mut_ptr() as usize);
    if add_fixed_qualifying_fixture(league, r, stage_id, stage as u8, day, month, year, home, home_goals, away, away_goals) {
        add_fixed_match_result(league, r);
        exe::league_sort_table(if stage == -1 { this } else { stage_object(stage) }, 0usize); // r7_06_1: the group table sorted
    }
    exe::wceuropeleague_fill_runners_up_table(this);
}

/// rule: a historical South American qualifying fixture of the 2002 campaign goes into the calendar with its score; when
/// it was already played by the game's start date, the table takes the result
///
/// `this.add_fixed_fixture(stage, day, month, year, home, home_goals, away, away_goals)`, with stage a signed byte. A
/// stage after the current one (`current_stage()`, signed) or a missing stage object (the stage vector read with no null
/// check): the error box of line 0x3c7. A year outside 2000..=2001 (unsigned word) or a stage other than −1: the box of
/// line 0x3ce. Otherwise the fixture (`add_fixed_qualifying_fixture`: round prefix the section's `stage_id()`, stage
/// index 0xff); with a result, the section's `comp_vtable::ADD_RESULT` and its table sorted (`exe::league_sort_table`,
/// rows 0: the stage index 0xff always names the section's own table).
/// Original: `WcSouthAmericanLeague::add_fixed_fixture` (0x922350, wc_south_american_league.cpp, thiscall, ret 0x20).
pub(crate) unsafe extern "thiscall" fn wc_south_american_league_add_fixed_fixture(this: usize, stage: u32, day: u32, month: u32, year: u32, home: u32,
    home_goals: u32, away: u32, away_goals: u32) {
    let league = League(this);
    let stage = stage as u8 as i8;
    if stage as i32 > league.current_stage() as i32 || (stage != -1 && read_usize(league.stages().wrapping_add((stage as isize as usize).wrapping_mul(4))) == 0) {
        show_error_at(wc_turnover_consts::WC_SOUTH_AMERICAN_LEAGUE_CPP, 0x3c7);
        return;
    }
    if !(0x7d0..=0x7d1).contains(&(year as u16)) || stage != -1 {
        show_error_at(wc_turnover_consts::WC_SOUTH_AMERICAN_LEAGUE_CPP, 0x3ce);
        return;
    }
    covered!("r7_06_1 south american fixed fixture");
    let mut record = [0u8; 0x60];
    let r = Fixture(record.as_mut_ptr() as usize);
    if add_fixed_qualifying_fixture(league, r, league.stage_id(), 0xff, day, month, year, home, home_goals, away, away_goals) {
        add_fixed_match_result(league, r);
        exe::league_sort_table(this, 0usize);
    }
}

/// rule: the South American qualifying of a game whose year has reached the campaign year loads the real 2002 campaign:
/// the 90 fixtures of March 2000 to November 2001 with the scores known when the game was made
///
/// The predicted positions (`comp_vtable::SET_PREDICTED_POSITIONS`), the section active (`set_active(1)`), then each
/// fixture of `WC_SOUTH_AMERICA_2002_RESULTS` in order through WcSouthAmericanLeague::add_fixed_fixture (stage −1; the
/// nation ids read from the keys at each call; goals −1 pushed as −1). Only the constructor calls it, when the game's
/// year is not before the campaign year, which is never before 2004: with the game starting in 2001 it never runs.
/// Defects of the original: dead code in the game as it is (the 2004 floor of the campaign year); with a start year
/// patched to one after a campaign year (e.g. 2005), the 2000-2001 fixtures go into a later campaign, the played ones
/// into its table and the 15 without a score stay in the calendar, in the past, never played.
/// Original: `WcSouthAmericanLeague::load_2002_campaign` (0x9216d0, wc_south_american_league.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wc_south_american_league_load_2002_campaign(this: usize) {
    let league = League(this);
    let predicted: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(vtable_method(league, comp_vtable::SET_PREDICTED_POSITIONS));
    predicted(this);
    league.set_active(1);
    covered!("r7_06_1 south american 2002 campaign");
    let add: unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32) = core::mem::transmute(FN_WC_SOUTH_AMERICAN_LEAGUE_ADD_FIXED_FIXTURE);
    for &(day, month, year, home, home_goals, away, away_goals) in WC_SOUTH_AMERICA_2002_RESULTS.iter() {
        add(this, u32::MAX, day as u32, month as u32, year as u32, read_u32(home), home_goals as i32 as u32, read_u32(away), away_goals as i32 as u32);
    }
}

/// Comparers: the three add to the calendar and the tables (they cannot run twice), so only the original runs. They
/// never run in the game as it is (the 2002 campaign is dead code); the copies were checked against the originals by
/// emulation. The campaign load is then checked on its plan: the section active.
pub(crate) unsafe extern "thiscall" fn compare_wc_europe_league_add_fixed_result(this: usize, stage: u32, day: u32, month: u32, year: u32, home: u32,
    home_goals: u32, away: u32, away_goals: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32)>(IDX_WC_EUROPE_LEAGUE_ADD_FIXED_RESULT)(this, stage, day, month, year, home, home_goals, away, away_goals)
}

pub(crate) unsafe extern "thiscall" fn compare_wc_south_american_league_add_fixed_fixture(this: usize, stage: u32, day: u32, month: u32, year: u32, home: u32,
    home_goals: u32, away: u32, away_goals: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32)>(IDX_WC_SOUTH_AMERICAN_LEAGUE_ADD_FIXED_FIXTURE)(this, stage, day, month, year, home, home_goals, away, away_goals)
}

pub(crate) unsafe extern "thiscall" fn compare_wc_south_american_league_load_2002_campaign(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WC_SOUTH_AMERICAN_LEAGUE_LOAD_2002_CAMPAIGN)(this);
    SCOREBOARD.record(League(this).active() == 1, || format!("wc_south_american_league_load_2002_campaign({:#x}): active {}", this, League(this).active()));
}

/// The 90 South American matches of the 2002 campaign (28 March 2000 to 14 November 2001), in the original's order:
/// (day; month from 0; year; home nation key; its goals; away nation key; its goals); all in stage −1 (the section's
/// own table). Goals −1: the last three rounds (6 October, 7 and 14 November 2001), not played yet when the data was made.
pub(crate) const WC_SOUTH_AMERICA_2002_RESULTS: [Fixed2002Fixture; 90] = [
    (28, 2, 2000, KEY_NATION_COLOMBIA, 0, KEY_NATION_BRAZIL, 0), // r7_06_1: Colombia-Brazil
    (29, 2, 2000, KEY_NATION_ECUADOR, 2, KEY_NATION_VENEZUELA, 0),
    (29, 2, 2000, KEY_NATION_URUGUAY, 1, KEY_NATION_BOLIVIA, 0),
    (29, 2, 2000, KEY_NATION_PERU, 2, KEY_NATION_PARAGUAY, 0),
    (29, 2, 2000, KEY_NATION_ARGENTINA, 4, KEY_NATION_CHILE, 1),
    (26, 3, 2000, KEY_NATION_BOLIVIA, 1, KEY_NATION_COLOMBIA, 1),
    (26, 3, 2000, KEY_NATION_PARAGUAY, 1, KEY_NATION_URUGUAY, 0),
    (26, 3, 2000, KEY_NATION_VENEZUELA, 0, KEY_NATION_ARGENTINA, 4),
    (26, 3, 2000, KEY_NATION_CHILE, 1, KEY_NATION_PERU, 1),
    (26, 3, 2000, KEY_NATION_BRAZIL, 3, KEY_NATION_ECUADOR, 2),
    (3, 5, 2000, KEY_NATION_URUGUAY, 2, KEY_NATION_CHILE, 1),
    (3, 5, 2000, KEY_NATION_PARAGUAY, 3, KEY_NATION_ECUADOR, 1),
    (4, 5, 2000, KEY_NATION_ARGENTINA, 1, KEY_NATION_BOLIVIA, 0),
    (4, 5, 2000, KEY_NATION_PERU, 0, KEY_NATION_BRAZIL, 1),
    (4, 5, 2000, KEY_NATION_COLOMBIA, 3, KEY_NATION_VENEZUELA, 0),
    (28, 5, 2000, KEY_NATION_VENEZUELA, 4, KEY_NATION_BOLIVIA, 2),
    (28, 5, 2000, KEY_NATION_BRAZIL, 1, KEY_NATION_URUGUAY, 1),
    (29, 5, 2000, KEY_NATION_ECUADOR, 2, KEY_NATION_PERU, 1),
    (29, 5, 2000, KEY_NATION_CHILE, 3, KEY_NATION_PARAGUAY, 1),
    (29, 5, 2000, KEY_NATION_COLOMBIA, 1, KEY_NATION_ARGENTINA, 3),
    (18, 6, 2000, KEY_NATION_URUGUAY, 3, KEY_NATION_VENEZUELA, 1),
    (18, 6, 2000, KEY_NATION_PARAGUAY, 2, KEY_NATION_BRAZIL, 1),
    (19, 6, 2000, KEY_NATION_BOLIVIA, 1, KEY_NATION_CHILE, 0),
    (19, 6, 2000, KEY_NATION_ARGENTINA, 2, KEY_NATION_ECUADOR, 0),
    (19, 6, 2000, KEY_NATION_PERU, 0, KEY_NATION_COLOMBIA, 1),
    (25, 6, 2000, KEY_NATION_ECUADOR, 0, KEY_NATION_COLOMBIA, 0),
    (25, 6, 2000, KEY_NATION_VENEZUELA, 0, KEY_NATION_CHILE, 2),
    (26, 6, 2000, KEY_NATION_URUGUAY, 0, KEY_NATION_PERU, 0),
    (26, 6, 2000, KEY_NATION_BRAZIL, 3, KEY_NATION_ARGENTINA, 1),
    (27, 6, 2000, KEY_NATION_BOLIVIA, 0, KEY_NATION_PARAGUAY, 0),
    (15, 7, 2000, KEY_NATION_COLOMBIA, 1, KEY_NATION_URUGUAY, 0),
    (15, 7, 2000, KEY_NATION_CHILE, 3, KEY_NATION_BRAZIL, 0),
    (16, 7, 2000, KEY_NATION_ECUADOR, 2, KEY_NATION_BOLIVIA, 0),
    (16, 7, 2000, KEY_NATION_ARGENTINA, 1, KEY_NATION_PARAGUAY, 1),
    (16, 7, 2000, KEY_NATION_PERU, 1, KEY_NATION_VENEZUELA, 0),
    (2, 8, 2000, KEY_NATION_PARAGUAY, 3, KEY_NATION_VENEZUELA, 0),
    (2, 8, 2000, KEY_NATION_CHILE, 0, KEY_NATION_COLOMBIA, 1),
    (3, 8, 2000, KEY_NATION_URUGUAY, 4, KEY_NATION_ECUADOR, 0),
    (3, 8, 2000, KEY_NATION_PERU, 1, KEY_NATION_ARGENTINA, 2),
    (3, 8, 2000, KEY_NATION_BRAZIL, 5, KEY_NATION_BOLIVIA, 0),
    (7, 9, 2000, KEY_NATION_COLOMBIA, 0, KEY_NATION_PARAGUAY, 2),
    (8, 9, 2000, KEY_NATION_VENEZUELA, 0, KEY_NATION_BRAZIL, 6),
    (8, 9, 2000, KEY_NATION_BOLIVIA, 1, KEY_NATION_PERU, 0),
    (8, 9, 2000, KEY_NATION_ECUADOR, 1, KEY_NATION_CHILE, 0),
    (8, 9, 2000, KEY_NATION_ARGENTINA, 2, KEY_NATION_URUGUAY, 1),
    (15, 10, 2000, KEY_NATION_BRAZIL, 1, KEY_NATION_COLOMBIA, 0),
    (15, 10, 2000, KEY_NATION_BOLIVIA, 0, KEY_NATION_URUGUAY, 0),
    (15, 10, 2000, KEY_NATION_VENEZUELA, 1, KEY_NATION_ECUADOR, 2),
    (15, 10, 2000, KEY_NATION_PARAGUAY, 5, KEY_NATION_PERU, 1),
    (15, 10, 2000, KEY_NATION_CHILE, 0, KEY_NATION_ARGENTINA, 2),
    (27, 2, 2001, KEY_NATION_COLOMBIA, 2, KEY_NATION_BOLIVIA, 0),
    (27, 2, 2001, KEY_NATION_PERU, 3, KEY_NATION_CHILE, 1),
    (28, 2, 2001, KEY_NATION_ECUADOR, 1, KEY_NATION_BRAZIL, 0),
    (28, 2, 2001, KEY_NATION_URUGUAY, 0, KEY_NATION_PARAGUAY, 1),
    (28, 2, 2001, KEY_NATION_ARGENTINA, 5, KEY_NATION_VENEZUELA, 0),
    (24, 3, 2001, KEY_NATION_ECUADOR, 2, KEY_NATION_PARAGUAY, 1),
    (24, 3, 2001, KEY_NATION_VENEZUELA, 2, KEY_NATION_COLOMBIA, 2),
    (24, 3, 2001, KEY_NATION_CHILE, 0, KEY_NATION_URUGUAY, 1),
    (25, 3, 2001, KEY_NATION_BOLIVIA, 3, KEY_NATION_ARGENTINA, 3),
    (25, 3, 2001, KEY_NATION_BRAZIL, 1, KEY_NATION_PERU, 1),
    (2, 5, 2001, KEY_NATION_PARAGUAY, 1, KEY_NATION_CHILE, 0),
    (2, 5, 2001, KEY_NATION_PERU, 1, KEY_NATION_ECUADOR, 2),
    (3, 5, 2001, KEY_NATION_BOLIVIA, 5, KEY_NATION_VENEZUELA, 0),
    (3, 5, 2001, KEY_NATION_ARGENTINA, 3, KEY_NATION_COLOMBIA, 0),
    (1, 6, 2001, KEY_NATION_URUGUAY, 1, KEY_NATION_BRAZIL, 0),
    (14, 7, 2001, KEY_NATION_ECUADOR, 0, KEY_NATION_ARGENTINA, 2),
    (15, 7, 2001, KEY_NATION_VENEZUELA, 2, KEY_NATION_URUGUAY, 0),
    (15, 7, 2001, KEY_NATION_CHILE, 2, KEY_NATION_BOLIVIA, 2),
    (16, 7, 2001, KEY_NATION_BRAZIL, 2, KEY_NATION_PARAGUAY, 0),
    (17, 7, 2001, KEY_NATION_COLOMBIA, 0, KEY_NATION_PERU, 1),
    (5, 8, 2001, KEY_NATION_CHILE, 0, KEY_NATION_VENEZUELA, 2),
    (5, 8, 2001, KEY_NATION_PERU, 0, KEY_NATION_URUGUAY, 2),
    (6, 8, 2001, KEY_NATION_PARAGUAY, 5, KEY_NATION_BOLIVIA, 1),
    (6, 8, 2001, KEY_NATION_ARGENTINA, 2, KEY_NATION_BRAZIL, 1),
    (6, 8, 2001, KEY_NATION_COLOMBIA, 0, KEY_NATION_ECUADOR, 0),
    (6, 9, 2001, KEY_NATION_URUGUAY, -1, KEY_NATION_COLOMBIA, -1),
    (6, 9, 2001, KEY_NATION_BRAZIL, -1, KEY_NATION_CHILE, -1),
    (6, 9, 2001, KEY_NATION_BOLIVIA, -1, KEY_NATION_ECUADOR, -1),
    (6, 9, 2001, KEY_NATION_PARAGUAY, -1, KEY_NATION_ARGENTINA, -1),
    (6, 9, 2001, KEY_NATION_VENEZUELA, -1, KEY_NATION_PERU, -1),
    (7, 10, 2001, KEY_NATION_ARGENTINA, -1, KEY_NATION_PERU, -1),
    (7, 10, 2001, KEY_NATION_BOLIVIA, -1, KEY_NATION_BRAZIL, -1),
    (7, 10, 2001, KEY_NATION_ECUADOR, -1, KEY_NATION_URUGUAY, -1),
    (7, 10, 2001, KEY_NATION_COLOMBIA, -1, KEY_NATION_CHILE, -1),
    (7, 10, 2001, KEY_NATION_VENEZUELA, -1, KEY_NATION_PARAGUAY, -1),
    (14, 10, 2001, KEY_NATION_URUGUAY, -1, KEY_NATION_ARGENTINA, -1),
    (14, 10, 2001, KEY_NATION_BRAZIL, -1, KEY_NATION_VENEZUELA, -1),
    (14, 10, 2001, KEY_NATION_PARAGUAY, -1, KEY_NATION_COLOMBIA, -1),
    (14, 10, 2001, KEY_NATION_CHILE, -1, KEY_NATION_ECUADOR, -1),
    (14, 10, 2001, KEY_NATION_PERU, -1, KEY_NATION_BOLIVIA, -1), // r7_06_1: the last fixture
];

// ---------- r7_06_2: the European 2002 World Cup qualifying campaign (wc_europe_league.cpp) ----------

/// One fixed 2002 European match: (stage, day, month from 0, year, home nation key, home goals, away nation key, away
/// goals); stage −1 the section's own group; goals −1: not played.
pub(crate) type Fixed2002Match = (i8, u8, u8, u16, usize, i8, usize, i8);

/// WcEuropeLeague::add_fixed_result (thiscall, ret 0x20; hooked), called by the campaign load.
pub(crate) const FN_WC_EUROPE_LEAGUE_ADD_FIXED_RESULT: usize = 0x91db60;

/// rule: the European qualifying of a game whose year has reached the campaign year loads the real 2002 campaign: the
/// nine real groups (the section's own and eight group stages, six nations in the first five and five in the last
/// four), then the 230 matches of September 2000 to October 2001 with the scores known when the game was made
///
/// One exempt nation (`WC_EUROPE_EXEMPT` 1). The entry pool (+0xee, freed with `exe::crt_free` when set) made again for
/// 50 national teams (+0xf2 the count: 0x32 before the allocation, 0 after it; `exe::crt_malloc`(0xc8); none: the error
/// box of line 0x8ea and return). For each group of `WC_EUROPE_2002_GROUPS` in order, each nation (its id read from the
/// key) gives its national team (`national_team_of_id`) to the group's list, and asked again, to the pool (+0xee
/// [+0xf2], then +0xf2 + 1). The first group is the section's own table: `club_count` the group's size, the table
/// (`exe::crt_malloc` of `league_table_row::SIZE` × the size; none: the box of line 0x906 and return) and its rows
/// (`exe::league_init_table_row`(row, team, 0, 0)); each other group k (1..=8) is the group stage k − 1
/// (`exe::wceuropeleague_create_group_stage`(k − 1, list, size)). Then the runners-up stage
/// (`exe::wceuropeleague_create_runners_up_stage`), the predicted positions (`comp_vtable::SET_PREDICTED_POSITIONS`),
/// the pool freed and cleared (+0xee and +0xf2 0), the section active (`set_active(1)`), and each match of
/// `WC_EUROPE_2002_RESULTS` in order through WcEuropeLeague::add_fixed_result (the nation ids read from the keys at each
/// call; goals −1 pushed as −1). The original passes the row (`init_table_row`) and the size (`create_group_stage`)
/// with stack leftovers in the high bytes, which they do not read: the copy passes clean values.
/// Only the constructor calls it, when the game's year is not before the campaign year, never before 2004: with the
/// game starting in 2001 it never runs.
/// Defects of the original: dead code in the game as it is (the 2004 floor of the campaign year); with a start year
/// patched to one after a campaign year (e.g. 2005), the 2000-2001 groups and matches replace the drawn groups of a
/// later campaign, and the 23 matches without a score stay in the calendar, in the past, never played; the table's
/// error box (line 0x906) returns without freeing the pool.
/// Original: `WcEuropeLeague::load_2002_campaign` (0x91b760, wc_europe_league.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wc_europe_league_load_2002_campaign(this: usize) {
    let league = League(this);
    let cpp = wc_cup_turnover_consts::WC_EUROPE_LEAGUE_CPP;
    write_u8(this + WC_EUROPE_EXEMPT, 1);
    if read_usize(this + 0xee) != 0 {
        exe::crt_free(read_usize(this + 0xee)); // the entry pool
    }
    write_u32(this + 0xf2, 0x32); // its count
    let pool = exe::crt_malloc(0xc8);
    write_usize(this + 0xee, pool);
    if pool == 0 {
        show_error_at(cpp, 0x8ea);
        return;
    }
    write_u32(this + 0xf2, 0);
    covered!("r7_06_2 european 2002 campaign");
    let mut teams = [0usize; 6];
    for (group, nations) in WC_EUROPE_2002_GROUPS.iter().enumerate() {
        for (k, &key) in nations.iter().enumerate() {
            let id = read_usize(key);
            teams[k] = national_team_of_id(id);
            let count = read_u32(this + 0xf2);
            write_usize(read_usize(this + 0xee) + count as usize * 4, national_team_of_id(id)); // the original asks again
            write_u32(this + 0xf2, count + 1);
        }
        let size = nations.len();
        if group == 0 {
            league.set_club_count(size as i16); // r7_06_2: the own group's size
            let table = exe::crt_malloc((size * league_table_row::SIZE) as u32);
            league.set_table(table);
            if table == 0 {
                show_error_at(cpp, 0x906);
                return;
            }
            let mut row = 0usize;
            while (row as i16) < league.club_count() {
                exe::league_init_table_row(this, row as u32, teams[row], 0, 0);
                row += 1;
            }
        } else {
            exe::wceuropeleague_create_group_stage(this, group as i32 - 1, teams.as_ptr() as usize, size as u32); // r7_06_2: group stage k - 1
        }
    }
    exe::wceuropeleague_create_runners_up_stage(this);
    let predicted: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(vtable_method(league, comp_vtable::SET_PREDICTED_POSITIONS));
    predicted(this);
    exe::crt_free(read_usize(this + 0xee));
    write_u32(this + 0xee, 0);
    write_u32(this + 0xf2, 0);
    league.set_active(1);
    let add: unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32) = core::mem::transmute(FN_WC_EUROPE_LEAGUE_ADD_FIXED_RESULT);
    for &(stage, day, month, year, home, home_goals, away, away_goals) in WC_EUROPE_2002_RESULTS.iter() {
        add(this, stage as i32 as u32, day as u32, month as u32, year as u32, read_u32(home), home_goals as i32 as u32, read_u32(away), away_goals as i32 as u32);
    }
}

/// Comparer for `wc_europe_league_load_2002_campaign`: it allocates and builds the stages and the calendar (it cannot run
/// twice), so only the original runs; then the plan: the section active, the pool freed and cleared, one exempt nation
/// and six nations in the own table. It never runs in the game as it is; the copy was checked by emulation.
pub(crate) unsafe extern "thiscall" fn compare_wc_europe_league_load_2002_campaign(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_WC_EUROPE_LEAGUE_LOAD_2002_CAMPAIGN)(this);
    let league = League(this);
    let ok = league.active() == 1 && read_usize(this + 0xee) == 0 && read_u32(this + 0xf2) == 0 && read_u8(this + WC_EUROPE_EXEMPT) == 1 && league.club_count() == 6;
    SCOREBOARD.record(ok, || format!("wc_europe_league_load_2002_campaign({:#x}): active {}, pool {:#x}/{}, clubs {}", this, league.active(), read_usize(this + 0xee),
        read_u32(this + 0xf2), league.club_count()));
}

/// The 230 European matches of the 2002 campaign (2 September 2000 to 7 October 2001), in the original's order:
/// (stage: −1 the section's own group, 0..=7 the other eight; day; month from 0; year; home nation key; its goals;
/// away nation key; its goals). Goals −1: the last round (6 and 7 October 2001), not played yet when the data was made.
pub(crate) const WC_EUROPE_2002_RESULTS: [Fixed2002Match; 230] = [
    (-1, 2, 8, 2000, KEY_NATION_SWITZERLAND, 0, KEY_NATION_RUSSIA, 1), // r7_06_2: Switzerland-Russia
    (-1, 2, 8, 2000, KEY_NATION_FAROE_ISLANDS, 2, KEY_NATION_SLOVENIA, 2),
    (-1, 2, 8, 2000, KEY_NATION_LUXEMBOURG, 0, KEY_NATION_YUGOSLAVIA, 2),
    (-1, 7, 9, 2000, KEY_NATION_LUXEMBOURG, 1, KEY_NATION_SLOVENIA, 2),
    (-1, 7, 9, 2000, KEY_NATION_SWITZERLAND, 5, KEY_NATION_FAROE_ISLANDS, 1),
    (-1, 11, 9, 2000, KEY_NATION_RUSSIA, 3, KEY_NATION_LUXEMBOURG, 0),
    (-1, 11, 9, 2000, KEY_NATION_SLOVENIA, 2, KEY_NATION_SWITZERLAND, 2),
    (-1, 24, 2, 2001, KEY_NATION_YUGOSLAVIA, 1, KEY_NATION_SWITZERLAND, 1),
    (-1, 24, 2, 2001, KEY_NATION_RUSSIA, 1, KEY_NATION_SLOVENIA, 1),
    (-1, 24, 2, 2001, KEY_NATION_LUXEMBOURG, 0, KEY_NATION_FAROE_ISLANDS, 2),
    (-1, 28, 2, 2001, KEY_NATION_RUSSIA, 1, KEY_NATION_FAROE_ISLANDS, 0),
    (-1, 28, 2, 2001, KEY_NATION_SWITZERLAND, 5, KEY_NATION_LUXEMBOURG, 0),
    (-1, 28, 2, 2001, KEY_NATION_SLOVENIA, 1, KEY_NATION_YUGOSLAVIA, 1),
    (-1, 25, 3, 2001, KEY_NATION_YUGOSLAVIA, 0, KEY_NATION_RUSSIA, 1),
    (-1, 2, 5, 2001, KEY_NATION_RUSSIA, 1, KEY_NATION_YUGOSLAVIA, 1),
    (-1, 2, 5, 2001, KEY_NATION_FAROE_ISLANDS, 0, KEY_NATION_SWITZERLAND, 1),
    (-1, 2, 5, 2001, KEY_NATION_SLOVENIA, 2, KEY_NATION_LUXEMBOURG, 0),
    (-1, 6, 5, 2001, KEY_NATION_SWITZERLAND, 0, KEY_NATION_SLOVENIA, 1),
    (-1, 6, 5, 2001, KEY_NATION_LUXEMBOURG, 1, KEY_NATION_RUSSIA, 2),
    (-1, 6, 5, 2001, KEY_NATION_FAROE_ISLANDS, 0, KEY_NATION_YUGOSLAVIA, 6),
    (-1, 15, 7, 2001, KEY_NATION_YUGOSLAVIA, 2, KEY_NATION_FAROE_ISLANDS, 0),
    (-1, 1, 8, 2001, KEY_NATION_SWITZERLAND, 1, KEY_NATION_YUGOSLAVIA, 2),
    (-1, 1, 8, 2001, KEY_NATION_SLOVENIA, 2, KEY_NATION_RUSSIA, 1),
    (-1, 1, 8, 2001, KEY_NATION_FAROE_ISLANDS, 1, KEY_NATION_LUXEMBOURG, 0),
    (-1, 5, 8, 2001, KEY_NATION_YUGOSLAVIA, 1, KEY_NATION_SLOVENIA, 1),
    (-1, 5, 8, 2001, KEY_NATION_LUXEMBOURG, 0, KEY_NATION_SWITZERLAND, 3),
    (-1, 5, 8, 2001, KEY_NATION_FAROE_ISLANDS, 0, KEY_NATION_RUSSIA, 3),
    (-1, 6, 9, 2001, KEY_NATION_YUGOSLAVIA, -1, KEY_NATION_LUXEMBOURG, -1),
    (-1, 6, 9, 2001, KEY_NATION_RUSSIA, -1, KEY_NATION_SWITZERLAND, -1),
    (-1, 6, 9, 2001, KEY_NATION_SLOVENIA, -1, KEY_NATION_FAROE_ISLANDS, -1),
    (0, 16, 7, 2000, KEY_NATION_ESTONIA, 1, KEY_NATION_ANDORRA, 0),
    (0, 2, 8, 2000, KEY_NATION_ANDORRA, 2, KEY_NATION_CYPRUS, 3),
    (0, 2, 8, 2000, KEY_NATION_HOLLAND, 2, KEY_NATION_REPUBLIC_OF_IRELAND, 2),
    (0, 3, 8, 2000, KEY_NATION_ESTONIA, 1, KEY_NATION_PORTUGAL, 3),
    (0, 7, 9, 2000, KEY_NATION_PORTUGAL, 1, KEY_NATION_REPUBLIC_OF_IRELAND, 1),
    (0, 7, 9, 2000, KEY_NATION_ANDORRA, 1, KEY_NATION_ESTONIA, 2),
    (0, 7, 9, 2000, KEY_NATION_CYPRUS, 0, KEY_NATION_HOLLAND, 4),
    (0, 11, 9, 2000, KEY_NATION_REPUBLIC_OF_IRELAND, 2, KEY_NATION_ESTONIA, 0),
    (0, 11, 9, 2000, KEY_NATION_HOLLAND, 0, KEY_NATION_PORTUGAL, 2),
    (0, 15, 10, 2000, KEY_NATION_CYPRUS, 5, KEY_NATION_ANDORRA, 0),
    (0, 14, 1, 2001, KEY_NATION_PORTUGAL, 3, KEY_NATION_ANDORRA, 0),
    (0, 24, 2, 2001, KEY_NATION_ANDORRA, 0, KEY_NATION_HOLLAND, 5),
    (0, 24, 2, 2001, KEY_NATION_CYPRUS, 0, KEY_NATION_REPUBLIC_OF_IRELAND, 4),
    (0, 28, 2, 2001, KEY_NATION_PORTUGAL, 2, KEY_NATION_HOLLAND, 2),
    (0, 28, 2, 2001, KEY_NATION_CYPRUS, 2, KEY_NATION_ESTONIA, 2),
    (0, 28, 2, 2001, KEY_NATION_ANDORRA, 0, KEY_NATION_REPUBLIC_OF_IRELAND, 3),
    (0, 25, 3, 2001, KEY_NATION_HOLLAND, 4, KEY_NATION_CYPRUS, 0),
    (0, 25, 3, 2001, KEY_NATION_REPUBLIC_OF_IRELAND, 3, KEY_NATION_ANDORRA, 1),
    (0, 2, 5, 2001, KEY_NATION_REPUBLIC_OF_IRELAND, 1, KEY_NATION_PORTUGAL, 1),
    (0, 2, 5, 2001, KEY_NATION_ESTONIA, 2, KEY_NATION_HOLLAND, 4),
    (0, 6, 5, 2001, KEY_NATION_ESTONIA, 0, KEY_NATION_REPUBLIC_OF_IRELAND, 2),
    (0, 6, 5, 2001, KEY_NATION_PORTUGAL, 6, KEY_NATION_CYPRUS, 0),
    (0, 15, 7, 2001, KEY_NATION_ESTONIA, 2, KEY_NATION_CYPRUS, 2),
    (0, 1, 8, 2001, KEY_NATION_ANDORRA, 1, KEY_NATION_PORTUGAL, 7),
    (0, 1, 8, 2001, KEY_NATION_REPUBLIC_OF_IRELAND, 1, KEY_NATION_HOLLAND, 0),
    (0, 5, 8, 2001, KEY_NATION_HOLLAND, 5, KEY_NATION_ESTONIA, 0),
    (0, 5, 8, 2001, KEY_NATION_CYPRUS, 1, KEY_NATION_PORTUGAL, 3),
    (0, 6, 9, 2001, KEY_NATION_HOLLAND, -1, KEY_NATION_ANDORRA, -1),
    (0, 6, 9, 2001, KEY_NATION_PORTUGAL, -1, KEY_NATION_ESTONIA, -1),
    (0, 6, 9, 2001, KEY_NATION_REPUBLIC_OF_IRELAND, -1, KEY_NATION_CYPRUS, -1),
    (1, 2, 8, 2000, KEY_NATION_ICELAND, 1, KEY_NATION_DENMARK, 2),
    (1, 2, 8, 2000, KEY_NATION_BULGARIA, 0, KEY_NATION_CZECH_REPUBLIC, 1),
    (1, 2, 8, 2000, KEY_NATION_NORTHERN_IRELAND, 1, KEY_NATION_MALTA, 0),
    (1, 7, 9, 2000, KEY_NATION_BULGARIA, 3, KEY_NATION_MALTA, 0),
    (1, 7, 9, 2000, KEY_NATION_NORTHERN_IRELAND, 1, KEY_NATION_DENMARK, 1),
    (1, 7, 9, 2000, KEY_NATION_CZECH_REPUBLIC, 4, KEY_NATION_ICELAND, 0),
    (1, 11, 9, 2000, KEY_NATION_ICELAND, 1, KEY_NATION_NORTHERN_IRELAND, 0),
    (1, 11, 9, 2000, KEY_NATION_DENMARK, 1, KEY_NATION_BULGARIA, 1),
    (1, 11, 9, 2000, KEY_NATION_MALTA, 0, KEY_NATION_CZECH_REPUBLIC, 0),
    (1, 24, 2, 2001, KEY_NATION_NORTHERN_IRELAND, 0, KEY_NATION_CZECH_REPUBLIC, 1),
    (1, 25, 2, 2001, KEY_NATION_BULGARIA, 2, KEY_NATION_ICELAND, 1),
    (1, 25, 2, 2001, KEY_NATION_MALTA, 0, KEY_NATION_DENMARK, 5),
    (1, 28, 2, 2001, KEY_NATION_CZECH_REPUBLIC, 0, KEY_NATION_DENMARK, 0),
    (1, 28, 2, 2001, KEY_NATION_BULGARIA, 4, KEY_NATION_NORTHERN_IRELAND, 3),
    (1, 25, 3, 2001, KEY_NATION_MALTA, 1, KEY_NATION_ICELAND, 4),
    (1, 2, 5, 2001, KEY_NATION_ICELAND, 3, KEY_NATION_MALTA, 0),
    (1, 2, 5, 2001, KEY_NATION_NORTHERN_IRELAND, 0, KEY_NATION_BULGARIA, 1),
    (1, 2, 5, 2001, KEY_NATION_DENMARK, 2, KEY_NATION_CZECH_REPUBLIC, 1),
    (1, 6, 5, 2001, KEY_NATION_ICELAND, 1, KEY_NATION_BULGARIA, 1),
    (1, 6, 5, 2001, KEY_NATION_DENMARK, 2, KEY_NATION_MALTA, 1),
    (1, 6, 5, 2001, KEY_NATION_CZECH_REPUBLIC, 3, KEY_NATION_NORTHERN_IRELAND, 1),
    (1, 1, 8, 2001, KEY_NATION_ICELAND, 3, KEY_NATION_CZECH_REPUBLIC, 1),
    (1, 1, 8, 2001, KEY_NATION_MALTA, 0, KEY_NATION_BULGARIA, 2),
    (1, 1, 8, 2001, KEY_NATION_DENMARK, 1, KEY_NATION_NORTHERN_IRELAND, 1),
    (1, 5, 8, 2001, KEY_NATION_CZECH_REPUBLIC, 3, KEY_NATION_MALTA, 2),
    (1, 5, 8, 2001, KEY_NATION_BULGARIA, 0, KEY_NATION_DENMARK, 2),
    (1, 5, 8, 2001, KEY_NATION_NORTHERN_IRELAND, 3, KEY_NATION_ICELAND, 0),
    (1, 6, 9, 2001, KEY_NATION_CZECH_REPUBLIC, -1, KEY_NATION_BULGARIA, -1),
    (1, 6, 9, 2001, KEY_NATION_DENMARK, -1, KEY_NATION_ICELAND, -1),
    (1, 6, 9, 2001, KEY_NATION_MALTA, -1, KEY_NATION_NORTHERN_IRELAND, -1),
    (2, 2, 8, 2000, KEY_NATION_TURKEY, 2, KEY_NATION_MOLDOVA, 0),
    (2, 2, 8, 2000, KEY_NATION_AZERBAIJAN, 0, KEY_NATION_SWEDEN, 1),
    (2, 2, 8, 2000, KEY_NATION_SLOVAKIA, 2, KEY_NATION_FYR_OF_MACEDONIA, 0),
    (2, 7, 9, 2000, KEY_NATION_FYR_OF_MACEDONIA, 3, KEY_NATION_AZERBAIJAN, 0),
    (2, 7, 9, 2000, KEY_NATION_SWEDEN, 1, KEY_NATION_TURKEY, 1),
    (2, 7, 9, 2000, KEY_NATION_MOLDOVA, 0, KEY_NATION_SLOVAKIA, 1),
    (2, 11, 9, 2000, KEY_NATION_SLOVAKIA, 0, KEY_NATION_SWEDEN, 0),
    (2, 11, 9, 2000, KEY_NATION_AZERBAIJAN, 0, KEY_NATION_TURKEY, 1),
    (2, 11, 9, 2000, KEY_NATION_MOLDOVA, 0, KEY_NATION_FYR_OF_MACEDONIA, 0),
    (2, 24, 2, 2001, KEY_NATION_SWEDEN, 1, KEY_NATION_FYR_OF_MACEDONIA, 0),
    (2, 24, 2, 2001, KEY_NATION_TURKEY, 1, KEY_NATION_SLOVAKIA, 1),
    (2, 24, 2, 2001, KEY_NATION_AZERBAIJAN, 0, KEY_NATION_MOLDOVA, 0),
    (2, 28, 2, 2001, KEY_NATION_MOLDOVA, 0, KEY_NATION_SWEDEN, 2),
    (2, 28, 2, 2001, KEY_NATION_SLOVAKIA, 3, KEY_NATION_AZERBAIJAN, 1),
    (2, 28, 2, 2001, KEY_NATION_FYR_OF_MACEDONIA, 1, KEY_NATION_TURKEY, 2),
    (2, 2, 5, 2001, KEY_NATION_TURKEY, 3, KEY_NATION_AZERBAIJAN, 0),
    (2, 2, 5, 2001, KEY_NATION_FYR_OF_MACEDONIA, 2, KEY_NATION_MOLDOVA, 2),
    (2, 2, 5, 2001, KEY_NATION_SWEDEN, 2, KEY_NATION_SLOVAKIA, 0),
    (2, 6, 5, 2001, KEY_NATION_TURKEY, 3, KEY_NATION_FYR_OF_MACEDONIA, 3),
    (2, 6, 5, 2001, KEY_NATION_SWEDEN, 6, KEY_NATION_MOLDOVA, 0),
    (2, 6, 5, 2001, KEY_NATION_AZERBAIJAN, 2, KEY_NATION_SLOVAKIA, 0),
    (2, 1, 8, 2001, KEY_NATION_FYR_OF_MACEDONIA, 1, KEY_NATION_SWEDEN, 2),
    (2, 1, 8, 2001, KEY_NATION_MOLDOVA, 2, KEY_NATION_AZERBAIJAN, 0),
    (2, 1, 8, 2001, KEY_NATION_SLOVAKIA, 0, KEY_NATION_TURKEY, 1),
    (2, 5, 8, 2001, KEY_NATION_TURKEY, 1, KEY_NATION_SWEDEN, 2),
    (2, 5, 8, 2001, KEY_NATION_SLOVAKIA, 4, KEY_NATION_MOLDOVA, 2),
    (2, 5, 8, 2001, KEY_NATION_AZERBAIJAN, 1, KEY_NATION_FYR_OF_MACEDONIA, 1),
    (2, 7, 9, 2001, KEY_NATION_FYR_OF_MACEDONIA, -1, KEY_NATION_SLOVAKIA, -1),
    (2, 7, 9, 2001, KEY_NATION_MOLDOVA, -1, KEY_NATION_TURKEY, -1),
    (2, 7, 9, 2001, KEY_NATION_SWEDEN, -1, KEY_NATION_AZERBAIJAN, -1),
    (3, 2, 8, 2000, KEY_NATION_BELARUS, 2, KEY_NATION_WALES, 1),
    (3, 2, 8, 2000, KEY_NATION_NORWAY, 0, KEY_NATION_ARMENIA, 0),
    (3, 2, 8, 2000, KEY_NATION_UKRAINE, 1, KEY_NATION_POLAND, 3),
    (3, 7, 9, 2000, KEY_NATION_WALES, 1, KEY_NATION_NORWAY, 1),
    (3, 7, 9, 2000, KEY_NATION_ARMENIA, 2, KEY_NATION_UKRAINE, 3),
    (3, 7, 9, 2000, KEY_NATION_POLAND, 3, KEY_NATION_BELARUS, 1),
    (3, 11, 9, 2000, KEY_NATION_POLAND, 0, KEY_NATION_WALES, 0),
    (3, 11, 9, 2000, KEY_NATION_NORWAY, 0, KEY_NATION_UKRAINE, 1),
    (3, 11, 9, 2000, KEY_NATION_BELARUS, 2, KEY_NATION_ARMENIA, 1),
    (3, 24, 2, 2001, KEY_NATION_UKRAINE, 0, KEY_NATION_BELARUS, 0),
    (3, 24, 2, 2001, KEY_NATION_NORWAY, 2, KEY_NATION_POLAND, 3),
    (3, 24, 2, 2001, KEY_NATION_ARMENIA, 2, KEY_NATION_WALES, 2),
    (3, 28, 2, 2001, KEY_NATION_POLAND, 4, KEY_NATION_ARMENIA, 0),
    (3, 28, 2, 2001, KEY_NATION_WALES, 1, KEY_NATION_UKRAINE, 1),
    (3, 28, 2, 2001, KEY_NATION_BELARUS, 2, KEY_NATION_NORWAY, 1),
    (3, 2, 5, 2001, KEY_NATION_ARMENIA, 0, KEY_NATION_BELARUS, 0),
    (3, 2, 5, 2001, KEY_NATION_WALES, 1, KEY_NATION_POLAND, 2),
    (3, 2, 5, 2001, KEY_NATION_UKRAINE, 0, KEY_NATION_NORWAY, 0),
    (3, 6, 5, 2001, KEY_NATION_NORWAY, 1, KEY_NATION_BELARUS, 1),
    (3, 6, 5, 2001, KEY_NATION_UKRAINE, 1, KEY_NATION_WALES, 1),
    (3, 6, 5, 2001, KEY_NATION_ARMENIA, 1, KEY_NATION_POLAND, 1),
    (3, 1, 8, 2001, KEY_NATION_BELARUS, 0, KEY_NATION_UKRAINE, 2),
    (3, 1, 8, 2001, KEY_NATION_WALES, 0, KEY_NATION_ARMENIA, 0),
    (3, 1, 8, 2001, KEY_NATION_POLAND, 0, KEY_NATION_NORWAY, 0),
    (3, 5, 8, 2001, KEY_NATION_UKRAINE, 3, KEY_NATION_ARMENIA, 0),
    (3, 5, 8, 2001, KEY_NATION_BELARUS, 4, KEY_NATION_POLAND, 1),
    (3, 5, 8, 2001, KEY_NATION_NORWAY, 3, KEY_NATION_WALES, 2),
    (3, 6, 9, 2001, KEY_NATION_WALES, -1, KEY_NATION_BELARUS, -1),
    (3, 6, 9, 2001, KEY_NATION_ARMENIA, -1, KEY_NATION_NORWAY, -1),
    (3, 6, 9, 2001, KEY_NATION_POLAND, -1, KEY_NATION_UKRAINE, -1),
    (4, 2, 8, 2000, KEY_NATION_LATVIA, 0, KEY_NATION_SCOTLAND, 1),
    (4, 2, 8, 2000, KEY_NATION_BELGIUM, 0, KEY_NATION_CROATIA, 0),
    (4, 7, 9, 2000, KEY_NATION_LATVIA, 0, KEY_NATION_BELGIUM, 4),
    (4, 7, 9, 2000, KEY_NATION_SAN_MARINO, 0, KEY_NATION_SCOTLAND, 2),
    (4, 11, 9, 2000, KEY_NATION_CROATIA, 1, KEY_NATION_SCOTLAND, 1),
    (4, 15, 10, 2000, KEY_NATION_SAN_MARINO, 0, KEY_NATION_LATVIA, 1),
    (4, 14, 1, 2001, KEY_NATION_BELGIUM, 10, KEY_NATION_SAN_MARINO, 1),
    (4, 24, 2, 2001, KEY_NATION_CROATIA, 4, KEY_NATION_LATVIA, 1),
    (4, 24, 2, 2001, KEY_NATION_SCOTLAND, 2, KEY_NATION_BELGIUM, 2),
    (4, 28, 2, 2001, KEY_NATION_SCOTLAND, 4, KEY_NATION_SAN_MARINO, 0),
    (4, 25, 3, 2001, KEY_NATION_LATVIA, 1, KEY_NATION_SAN_MARINO, 1),
    (4, 2, 5, 2001, KEY_NATION_CROATIA, 4, KEY_NATION_SAN_MARINO, 0),
    (4, 2, 5, 2001, KEY_NATION_BELGIUM, 3, KEY_NATION_LATVIA, 1),
    (4, 6, 5, 2001, KEY_NATION_LATVIA, 0, KEY_NATION_CROATIA, 1),
    (4, 6, 5, 2001, KEY_NATION_SAN_MARINO, 1, KEY_NATION_BELGIUM, 4),
    (4, 1, 8, 2001, KEY_NATION_SCOTLAND, 0, KEY_NATION_CROATIA, 0),
    (4, 5, 8, 2001, KEY_NATION_SAN_MARINO, 0, KEY_NATION_CROATIA, 4),
    (4, 5, 8, 2001, KEY_NATION_BELGIUM, 2, KEY_NATION_SCOTLAND, 0),
    (4, 6, 9, 2001, KEY_NATION_CROATIA, -1, KEY_NATION_BELGIUM, -1),
    (4, 6, 9, 2001, KEY_NATION_SCOTLAND, -1, KEY_NATION_LATVIA, -1),
    (5, 2, 8, 2000, KEY_NATION_BOSNIA_HERZEGOVINA, 1, KEY_NATION_SPAIN, 2),
    (5, 3, 8, 2000, KEY_NATION_ISRAEL, 2, KEY_NATION_LIECHTENSTEIN, 0),
    (5, 7, 9, 2000, KEY_NATION_LIECHTENSTEIN, 0, KEY_NATION_AUSTRIA, 1),
    (5, 7, 9, 2000, KEY_NATION_SPAIN, 2, KEY_NATION_ISRAEL, 0),
    (5, 11, 9, 2000, KEY_NATION_ISRAEL, 3, KEY_NATION_BOSNIA_HERZEGOVINA, 1),
    (5, 11, 9, 2000, KEY_NATION_AUSTRIA, 1, KEY_NATION_SPAIN, 1),
    (5, 24, 2, 2001, KEY_NATION_BOSNIA_HERZEGOVINA, 1, KEY_NATION_AUSTRIA, 1),
    (5, 24, 2, 2001, KEY_NATION_SPAIN, 5, KEY_NATION_LIECHTENSTEIN, 0),
    (5, 28, 2, 2001, KEY_NATION_LIECHTENSTEIN, 0, KEY_NATION_BOSNIA_HERZEGOVINA, 3),
    (5, 28, 2, 2001, KEY_NATION_AUSTRIA, 2, KEY_NATION_ISRAEL, 1),
    (5, 25, 3, 2001, KEY_NATION_AUSTRIA, 2, KEY_NATION_LIECHTENSTEIN, 0),
    (5, 2, 5, 2001, KEY_NATION_SPAIN, 4, KEY_NATION_BOSNIA_HERZEGOVINA, 1),
    (5, 2, 5, 2001, KEY_NATION_LIECHTENSTEIN, 0, KEY_NATION_ISRAEL, 3),
    (5, 6, 5, 2001, KEY_NATION_ISRAEL, 1, KEY_NATION_SPAIN, 1),
    (5, 1, 8, 2001, KEY_NATION_BOSNIA_HERZEGOVINA, 0, KEY_NATION_ISRAEL, 0),
    (5, 1, 8, 2001, KEY_NATION_SPAIN, 4, KEY_NATION_AUSTRIA, 0),
    (5, 5, 8, 2001, KEY_NATION_LIECHTENSTEIN, 0, KEY_NATION_SPAIN, 2),
    (5, 5, 8, 2001, KEY_NATION_AUSTRIA, 2, KEY_NATION_BOSNIA_HERZEGOVINA, 0),
    (5, 7, 9, 2001, KEY_NATION_ISRAEL, -1, KEY_NATION_AUSTRIA, -1),
    (5, 7, 9, 2001, KEY_NATION_BOSNIA_HERZEGOVINA, -1, KEY_NATION_LIECHTENSTEIN, -1),
    (6, 2, 8, 2000, KEY_NATION_ROMANIA, 1, KEY_NATION_LITHUANIA, 0),
    (6, 2, 8, 2000, KEY_NATION_HUNGARY, 2, KEY_NATION_ITALY, 2),
    (6, 7, 9, 2000, KEY_NATION_LITHUANIA, 0, KEY_NATION_GEORGIA, 4),
    (6, 7, 9, 2000, KEY_NATION_ITALY, 3, KEY_NATION_ROMANIA, 0),
    (6, 11, 9, 2000, KEY_NATION_LITHUANIA, 1, KEY_NATION_HUNGARY, 6),
    (6, 11, 9, 2000, KEY_NATION_ITALY, 2, KEY_NATION_GEORGIA, 0),
    (6, 24, 2, 2001, KEY_NATION_HUNGARY, 1, KEY_NATION_LITHUANIA, 1),
    (6, 24, 2, 2001, KEY_NATION_ROMANIA, 0, KEY_NATION_ITALY, 2),
    (6, 28, 2, 2001, KEY_NATION_GEORGIA, 0, KEY_NATION_ROMANIA, 2),
    (6, 28, 2, 2001, KEY_NATION_ITALY, 4, KEY_NATION_LITHUANIA, 0),
    (6, 2, 5, 2001, KEY_NATION_ROMANIA, 2, KEY_NATION_HUNGARY, 0),
    (6, 2, 5, 2001, KEY_NATION_GEORGIA, 1, KEY_NATION_ITALY, 2),
    (6, 6, 5, 2001, KEY_NATION_LITHUANIA, 1, KEY_NATION_ROMANIA, 2),
    (6, 6, 5, 2001, KEY_NATION_HUNGARY, 4, KEY_NATION_GEORGIA, 1),
    (6, 1, 8, 2001, KEY_NATION_GEORGIA, 3, KEY_NATION_HUNGARY, 1),
    (6, 1, 8, 2001, KEY_NATION_LITHUANIA, 0, KEY_NATION_ITALY, 0),
    (6, 5, 8, 2001, KEY_NATION_GEORGIA, 2, KEY_NATION_LITHUANIA, 0),
    (6, 5, 8, 2001, KEY_NATION_HUNGARY, 0, KEY_NATION_ROMANIA, 2),
    (6, 6, 9, 2001, KEY_NATION_ITALY, -1, KEY_NATION_HUNGARY, -1),
    (6, 6, 9, 2001, KEY_NATION_ROMANIA, -1, KEY_NATION_GEORGIA, -1),
    (7, 2, 8, 2000, KEY_NATION_FINLAND, 2, KEY_NATION_ALBANIA, 1),
    (7, 2, 8, 2000, KEY_NATION_GERMANY, 2, KEY_NATION_GREECE, 0),
    (7, 7, 9, 2000, KEY_NATION_GREECE, 1, KEY_NATION_FINLAND, 0),
    (7, 7, 9, 2000, KEY_NATION_ENGLAND, 0, KEY_NATION_GERMANY, 1),
    (7, 11, 9, 2000, KEY_NATION_ALBANIA, 2, KEY_NATION_GREECE, 0),
    (7, 11, 9, 2000, KEY_NATION_FINLAND, 0, KEY_NATION_ENGLAND, 0),
    (7, 24, 2, 2001, KEY_NATION_ENGLAND, 2, KEY_NATION_FINLAND, 1),
    (7, 24, 2, 2001, KEY_NATION_GERMANY, 2, KEY_NATION_ALBANIA, 1),
    (7, 28, 2, 2001, KEY_NATION_ALBANIA, 1, KEY_NATION_ENGLAND, 3),
    (7, 28, 2, 2001, KEY_NATION_GREECE, 2, KEY_NATION_GERMANY, 4),
    (7, 2, 5, 2001, KEY_NATION_GREECE, 1, KEY_NATION_ALBANIA, 0),
    (7, 2, 5, 2001, KEY_NATION_FINLAND, 2, KEY_NATION_GERMANY, 2),
    (7, 6, 5, 2001, KEY_NATION_GREECE, 0, KEY_NATION_ENGLAND, 2),
    (7, 6, 5, 2001, KEY_NATION_ALBANIA, 0, KEY_NATION_GERMANY, 2),
    (7, 1, 8, 2001, KEY_NATION_GERMANY, 1, KEY_NATION_ENGLAND, 5),
    (7, 1, 8, 2001, KEY_NATION_ALBANIA, 0, KEY_NATION_FINLAND, 2),
    (7, 5, 8, 2001, KEY_NATION_ENGLAND, 2, KEY_NATION_ALBANIA, 0),
    (7, 5, 8, 2001, KEY_NATION_FINLAND, 5, KEY_NATION_GREECE, 1),
    (7, 6, 9, 2001, KEY_NATION_GERMANY, -1, KEY_NATION_FINLAND, -1),
    (7, 6, 9, 2001, KEY_NATION_ENGLAND, -1, KEY_NATION_GREECE, -1), // r7_06_2: the last match
];

/// The nine groups of the 2002 European section (the order of the original's local table): the section's own group
/// first, then the eight group stages; the last four groups have five nations.
pub(crate) const WC_EUROPE_2002_GROUPS: [&[usize]; 9] = [
    &[KEY_NATION_SWITZERLAND, KEY_NATION_RUSSIA, KEY_NATION_FAROE_ISLANDS, KEY_NATION_SLOVENIA, KEY_NATION_LUXEMBOURG, KEY_NATION_YUGOSLAVIA],
    &[KEY_NATION_ANDORRA, KEY_NATION_CYPRUS, KEY_NATION_HOLLAND, KEY_NATION_REPUBLIC_OF_IRELAND, KEY_NATION_ESTONIA, KEY_NATION_PORTUGAL],
    &[KEY_NATION_ICELAND, KEY_NATION_DENMARK, KEY_NATION_BULGARIA, KEY_NATION_CZECH_REPUBLIC, KEY_NATION_NORTHERN_IRELAND, KEY_NATION_MALTA],
    &[KEY_NATION_TURKEY, KEY_NATION_MOLDOVA, KEY_NATION_AZERBAIJAN, KEY_NATION_SWEDEN, KEY_NATION_SLOVAKIA, KEY_NATION_FYR_OF_MACEDONIA],
    &[KEY_NATION_BELARUS, KEY_NATION_WALES, KEY_NATION_NORWAY, KEY_NATION_ARMENIA, KEY_NATION_UKRAINE, KEY_NATION_POLAND],
    &[KEY_NATION_LATVIA, KEY_NATION_SCOTLAND, KEY_NATION_BELGIUM, KEY_NATION_CROATIA, KEY_NATION_SAN_MARINO],
    &[KEY_NATION_BOSNIA_HERZEGOVINA, KEY_NATION_SPAIN, KEY_NATION_ISRAEL, KEY_NATION_LIECHTENSTEIN, KEY_NATION_AUSTRIA],
    &[KEY_NATION_ITALY, KEY_NATION_HUNGARY, KEY_NATION_ROMANIA, KEY_NATION_GEORGIA, KEY_NATION_LITHUANIA],
    &[KEY_NATION_FINLAND, KEY_NATION_ALBANIA, KEY_NATION_GERMANY, KEY_NATION_GREECE, KEY_NATION_ENGLAND],
];

// ---------- sbC_5: the game's message box (goldcup.cpp by the map; the graphics library) ----------

/// Nonzero while the game runs (WinMain's loop).
const GAME_RUNNING: usize = 0xb67a30;
/// Nonzero while a game message box is open (a box asked meanwhile returns at once).
const MESSAGE_BOX_OPEN: usize = 0xb0be30;
/// The box's fixed rows: the box from y 242 to 357, the title band to 264, the text from 266 to 315, the buttons from
/// 318 to 342; a button is 74 pixels wide.
const BOX_TOP: i32 = 0xf2;
const BOX_BOTTOM: i32 = 0x165;
const BUTTON_TOP: i32 = 0x13e;
const BUTTON_BOTTOM: i32 = 0x156;
const BUTTON_WIDTH: i32 = 0x4a;
/// The immediates of the box's width cap and the screen width it is centred on (600 and 800 in cm0102.exe, 1080 and
/// 1920 in the 1080 exe built by resolucao.py): read from the running exe's code.
const BOX_WIDTH_CAP_COMPARED: usize = 0x5e82f5;
const BOX_WIDTH_CAP: usize = 0x5e8305;
const BOX_SCREEN_WIDTH: usize = 0x5e830a;
/// "Ok" and "Quit <%s - COMMENT - Option to quit the game>", formatted by the language library (the %s with
/// `EMPTY_STRING`).
const OK_TEXT: usize = 0x990f7c;
const QUIT_TEXT: usize = 0x9cda80;
/// The key code of Enter (`DISPLAY_KEY_CODE`).
const KEY_ENTER: u32 = 0xd;

/// Where the box goes: its left and right edges, the OK button's left edge and the Quit button's box (all −1 without
/// it).
struct MessageBoxLayout {
    left: i32,
    right: i32,
    ok_left: i32,
    quit: [i32; 4],
}

impl MessageBoxLayout {
    /// The box is the text's width in font 1 plus 24, between 200 and the exe's cap, centred on the exe's screen width;
    /// the OK button centred, or OK and Quit side by side (85 pixels apart) centred with `allow_exit`.
    unsafe fn new(text: usize, allow_exit: bool) -> Self {
        let width = exe::font_text_width(1i32, text as *const u8) + 0x18;
        let width = if width <= 0xc8 {
            0xc8
        } else if width >= exe_immediate(BOX_WIDTH_CAP_COMPARED as *const i32) {
            exe_immediate(BOX_WIDTH_CAP as *const i32)
        } else {
            width
        };
        let left = (exe_immediate(BOX_SCREEN_WIDTH as *const i32) - width) / 2;
        let right = left + width - 1;
        if allow_exit {
            let ok_left = (width - 0x8c) / 2 + left;
            MessageBoxLayout { left, right, ok_left, quit: [ok_left + 0x55, BUTTON_TOP, ok_left + 0x55 + BUTTON_WIDTH, BUTTON_BOTTOM] }
        } else {
            MessageBoxLayout { left, right, ok_left: (width - 0x4b) / 2 + left, quit: [-1; 4] }
        }
    }

    fn ok(&self) -> [i32; 4] {
        [self.ok_left, BUTTON_TOP, self.ok_left + BUTTON_WIDTH, BUTTON_BOTTOM]
    }
}

/// (x, y) lies in the box `b` (edges included).
fn point_in(b: [i32; 4], x: i32, y: i32) -> bool {
    x >= b[0] && y >= b[1] && x <= b[2] && y <= b[3]
}

/// Draws a button of the box: pressed, a sunken panel (flags 0x70) with its label two pixels down and right; otherwise
/// a raised panel (0x30) with the label centred on it (font 1, pale grey).
unsafe fn draw_message_box_button(b: [i32; 4], pressed: bool, label: usize) {
    let grey = read_u16(G_GUI_COLOUR_GREY) as u32;
    let pale_grey = read_u16(G_GUI_COLOUR_PALE_GREY) as u32;
    let (flags, shift) = if pressed { (0x70, 2) } else { (0x30, 0) };
    exe::gui_draw_panel(b[0], b[1], b[2], b[3], flags, grey, 0);
    exe::gui_draw_text_box(b[0] + shift, b[1] + shift, b[2] + shift, b[3] + shift, 0xc, 1, pale_grey, label, -1);
}

/// Draws the whole box: the grey panel, the dark blue title band with the title, the text (word-wrapped), the OK button
/// and, with `allow_exit`, the Quit button (their labels through the language library), then flips it to the screen and
/// clears the screen-updated mark.
unsafe fn draw_message_box(layout: &MessageBoxLayout, title: usize, text: usize, allow_exit: bool, ok_pressed: bool, quit_pressed: bool) {
    let (left, right) = (layout.left, layout.right);
    let pale_grey = read_u16(G_GUI_COLOUR_PALE_GREY) as u32;
    exe::gui_draw_panel(left, BOX_TOP, right, BOX_BOTTOM, 0x30, read_u16(G_GUI_COLOUR_GREY) as u32, 0);
    exe::gui_draw_panel(left + 2, 0xf4, right - 2, 0x108, 0x210, read_u16(G_GUI_COLOUR_DARK_BLUE) as u32, 0);
    exe::gui_draw_text_box(left + 10, 0xf4, right - 10, 0x108, 9, 1, pale_grey, title, -1);
    exe::gui_draw_text_box(left + 12, 0x10a, right - 12, 0x13b, 0x10c, 1, pale_grey, text, -1);
    let format: unsafe extern "C" fn(usize, usize, ...) -> usize = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let mut label = [0u8; 0x100];
    let label_at = label.as_mut_ptr() as usize;
    format(label_at, OK_TEXT);
    draw_message_box_button(layout.ok(), ok_pressed, label_at);
    if allow_exit {
        format(label_at, QUIT_TEXT, EMPTY_STRING);
        draw_message_box_button(layout.quit, quit_pressed, label_at);
    }
    exe::graphics_flip_rect(left as u32, BOX_TOP as u32, right as u32, BOX_BOTTOM as u32);
    write_u32(SCREEN_UPDATED, 0);
}

/// Sets the cursor of `mode` when the cursor mode is another one (hidden and shown around it).
unsafe fn switch_cursor_mode(mode: u32) {
    if read_u32(CURSOR_MODE) == mode {
        return;
    }
    user32_show_cursor(0);
    write_u32(CURSOR_MODE, mode);
    if let Some(cursor) = cursor_of_mode(mode) {
        user32_set_cursor(cursor);
    }
    user32_show_cursor(1);
}

/// Shows the game's own message box with `title` and `text` and waits for OK (a click released on it, or Enter); with
/// `allow_exit` a Quit button ends the game.
///
/// Before the game runs, or with the display off, it is a Windows box instead (MessageBoxA on the game window, its
/// result returned). While another game box is open it returns 1 at once. Otherwise (`MessageBoxLayout`) the screen
/// under the box is saved and the cursor mode kept; then, until it closes: the box drawn when needed
/// (`draw_message_box`), the messages pumped, the pointing cursor over a button and the normal one elsewhere, a button
/// pressed by the left button over it and released (outside: back up; on Quit: game_fatal_cleanup and exit(−1)), Enter
/// closes it too (except in the pass where the Quit button went down or back up), and the box is drawn again when
/// something else updated the screen.
/// On closing the cursor mode is put back, the screen under the box restored and flipped, and the saved image freed.
/// Returns 0 then (the original leaves an undefined value; nobody reads it).
/// Original: `gui_show_message_box` (0x5e8290, goldcup.cpp, cdecl; its width cap and screen width read from the exe's
/// immediates).
pub(crate) unsafe extern "C" fn gui_show_message_box(title: usize, text: usize, allow_exit: u32) -> u32 {
    if read_u32(GAME_RUNNING) == 0 || read_u32(DISPLAY_OFF) != 0 {
        let message_box: unsafe extern "system" fn(usize, usize, usize, u32) -> i32 = core::mem::transmute(read_usize(0x9671d4)); // MessageBoxA
        return message_box(read_usize(MAIN_WINDOW), text, title, 0) as u32;
    }
    if read_u32(MESSAGE_BOX_OPEN) != 0 {
        return 1;
    }
    write_u32(MESSAGE_BOX_OPEN, 1);
    let allow_exit = allow_exit != 0;
    let layout = MessageBoxLayout::new(text, allow_exit);
    let saved = exe::gui_save_screen_image(layout.left, BOX_TOP, layout.right, BOX_BOTTOM, 0usize);
    let saved_cursor_mode = read_u32(CURSOR_MODE);
    let (mut redraw, mut ok_pressed, mut quit_pressed) = (true, false, false);
    loop {
        if redraw {
            draw_message_box(&layout, title, text, allow_exit, ok_pressed, quit_pressed);
            redraw = false;
        }
        exe::pump_messages();
        let over = |b: [i32; 4]| point_in(b, read_i32(DISPLAY_MOUSE_X), read_i32(DISPLAY_MOUSE_Y));
        let over_a_button = over(layout.ok()) || (allow_exit && over(layout.quit));
        switch_cursor_mode(if over_a_button { 2 } else { 0 });
        let down = read_u32(G_MOUSE_LEFT_BUTTON_DOWN) != 0;
        if !ok_pressed {
            if down && over(layout.ok()) {
                ok_pressed = true;
                redraw = true;
            }
        } else if !down {
            if over(layout.ok()) {
                break;
            }
            ok_pressed = false;
            redraw = true;
        }
        let mut quit_changed = false;
        if allow_exit {
            if !quit_pressed {
                if down && over(layout.quit) {
                    quit_pressed = true;
                    redraw = true;
                    quit_changed = true;
                }
            } else if !down {
                if over(layout.quit) {
                    covered!("sbC_5 quit");
                    exe::game_fatal_cleanup();
                    exe::shared_noop_ret0_5a8f60();
                    exe::crt_exit(-1);
                }
                quit_pressed = false;
                redraw = true;
                quit_changed = true;
            }
        }
        if !quit_changed && read_u32(DISPLAY_KEY_CODE) == KEY_ENTER {
            write_u32(DISPLAY_KEY_CODE, 0);
            break;
        }
        if read_u32(SCREEN_UPDATED) != 0 {
            redraw = true;
        }
    }
    covered!("sbC_5 box closed");
    switch_cursor_mode(saved_cursor_mode);
    exe::gui_restore_screen_image(layout.left, BOX_TOP, saved);
    exe::graphics_flip_rect(layout.left as u32, BOX_TOP as u32, layout.right as u32, BOX_BOTTOM as u32);
    gui_free_image(saved);
    write_u32(MESSAGE_BOX_OPEN, 0);
    0
}

/// Comparer: only the original (it waits for the player's click).
pub(crate) unsafe extern "C" fn compare_gui_show_message_box(title: usize, text: usize, allow_exit: u32) -> u32 {
    original_fn::<unsafe extern "C" fn(usize, usize, u32) -> u32>(IDX_GUI_SHOW_MESSAGE_BOX)(title, text, allow_exit)
}
