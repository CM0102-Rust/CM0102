// ---------- sx04c_11: the Portuguese awards: the object, its twelve awards and the season's end (award/portugal_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\portugal_awards.cpp" (the error box).
const PORTUGAL_AWARDS_CPP: usize = 0xa7880c;
/// `PortugalAwards::init_awards(file)` (0x7d36c0, thiscall, ret 4), through its hook.
const FN_PORTUGAL_AWARDS_INIT: usize = 0x7d36c0;

/// The Portuguese awards' class: the vtable 0x96e9ac, Portugal (`KEY_NATION_PORTUGAL`), nation id 0x10, type 1, no
/// month ratings.
const PORTUGAL_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96e9ac, nation_key: Some(KEY_NATION_PORTUGAL), nation_id: 0x10, kind: 1, month_ratings: None };

/// Portugal's two divisions: the competition key and the first slot of the division's block (team of the week,
/// player, most man of the match awards, top goalscorer, team of the year, manager of the year).
const PORTUGAL_DIVISIONS: [(usize, usize); 2] = [(KEY_CLUB_COMP_PORTUGUESE_PREMIER_DIVISION, 0), (KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION, 6)];

/// Builds the Portuguese awards (`nation_awards_construct` with `PORTUGAL_AWARDS`): the saved awards with a file, else
/// `PortugalAwards::init_awards(file)`. Returns this.
/// Original: `PortugalAwards::PortugalAwards` (0x7d3630, portugal_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn portugal_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &PORTUGAL_AWARDS, file, core::mem::transmute(FN_PORTUGAL_AWARDS_INIT))
}

/// Builds the twelve Portuguese awards (`nation_awards_build`, the error box at line 0x68), kind 1, no scope; for each
/// division the team of the week (team award, national and world reputations 0/0, span 1), the player (Premier
/// Division 5000/1750, Second 2500/500), the most man of the match awards (5000/1500, 2500/500), the top goalscorer
/// (5000/2000, 2500/750, option 1), the team of the year (4500/1500, 2200/750) and the manager of the year (6000/3000,
/// 3000/1500, not for players).
/// Original: `PortugalAwards::init_awards` (0x7d36c0, portugal_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn portugal_awards_init(this: usize, file: usize) {
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let (d1, d2) = (k(KEY_CLUB_COMP_PORTUGUESE_PREMIER_DIVISION), k(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION));
    let year = |i: u32, key: usize, national: u32, world: u32, comp: u32, option: u32, players: u32| AwardSpec::Year([n, i, k(key), national, world, comp, 1, 0, option, f, players]);
    let team = |i: u32, key: usize, national: u32, world: u32, comp: u32| AwardSpec::Team([n, i, k(key), national, world, comp, 1, 0, f, 1]);
    let specs = [
        team(0, KEY_STAFF_COMP_PORTUGUESE_PREMIER_DIVISION_TEAM_OF_THE_9CFCA4, 0, 0, d1),
        year(1, KEY_STAFF_COMP_PORTUGUESE_PREMIER_DIVISION_PLAYER_OF_TH, 5000, 1750, d1, 0, 1),
        year(2, KEY_STAFF_COMP_PORTUGUESE_PREMIER_DIVISION_MOST_MAN_OF, 5000, 1500, d1, 0, 1),
        year(3, KEY_STAFF_COMP_PORTUGUESE_PREMIER_DIVISION_TOP_GOALSCOR, 5000, 2000, d1, 1, 1),
        team(4, KEY_STAFF_COMP_PORTUGUESE_PREMIER_DIVISION_TEAM_OF_THE_9CFC9C, 4500, 1500, d1),
        year(5, KEY_STAFF_COMP_PORTUGUESE_PREMIER_LEAGUE_MANAGER_OF_THE, 6000, 3000, d1, 0, 0),
        team(6, KEY_STAFF_COMP_PORTUGUESE_SECOND_DIVISION_TEAM_OF_THE_W, 0, 0, d2),
        year(7, KEY_STAFF_COMP_PORTUGUESE_SECOND_DIVISION_PLAYER_OF_THE, 2500, 500, d2, 0, 1),
        year(8, KEY_STAFF_COMP_PORTUGUESE_SECOND_DIVISION_MOST_MAN_OF_T, 2500, 500, d2, 0, 1),
        year(9, KEY_STAFF_COMP_PORTUGUESE_SECOND_DIVISION_TOP_GOALSCORE, 2500, 750, d2, 1, 1),
        team(10, KEY_STAFF_COMP_PORTUGUESE_SECOND_DIVISION_TEAM_OF_THE_Y, 2200, 750, d2),
        year(11, KEY_STAFF_COMP_PORTUGUESE_SECOND_LEAGUE_MANAGER_OF_THE, 3000, 1500, d2, 0, 0),
    ];
    covered!("sx04c_11 portuguese awards built");
    nation_awards_build(this, &specs, PORTUGAL_AWARDS_CPP, 0x68);
}

/// The Portuguese awards' day: on 6 June (`awards_day_is`), for each division, from its stats
/// (`award_player_of_year`), the most man of the match awards (statistic 0xc), the top goalscorer (2) and the player
/// (0x11) of the year, its team of the season and its manager of the year; then, every day, the base daily update.
/// Original: `PortugalAwards::daily_update` (0x7d3be0, portugal_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn portugal_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 6, 5) {
        covered!("sx04c_11 portuguese awards day");
        for &(key, first) in &PORTUGAL_DIVISIONS {
            for (k, stat) in [(2, 0xc), (3, 2), (1, 0x11)] {
                award_player_of_year(this, key, today, nation_award(this, first + k), [-1, 0, stat, -1, -1, -1, -1]);
            }
            award_team_of_season(this, key, nation_award(this, first + 4));
            award_manager_of_year(this, today, nation_award(this, first + 5), key);
        }
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_portugal_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_PORTUGAL_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &PORTUGAL_AWARDS, 12, "portugal_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_portugal_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_PORTUGAL_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "portugal_awards_init");
}

/// Comparer for `portugal_awards_daily_update`: the awards cannot be given twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_portugal_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_PORTUGAL_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- sx18_18: the Finnish league ruling body (constructor and card rules) and the Finnish cup body's constructor (ruling_body/rb_finland_league.cpp, rb_finland_cup.cpp) ----------

/// The Finnish league ruling body: vtable 0x96eb74, record slot 0, rule set 0xa, ban scale 7, Finland in Europe, league
/// rule 0xa, cup rule 0xb, the European rule 1.
pub(crate) const FINLAND_LEAGUE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96eb74, record_slot: 0, rule_set: 0xa, scale: 7,
    nation: Some(KEY_NATION_FINLAND), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0xa, cup_rule: 0xb, continental_rule: 1 };

/// The Finnish cup ruling body: vtable 0x96eb54, record slot 1, rule set 0xb, ban scale 7, Finland in Europe, league
/// rule 0xa, cup rule 0xb, the European rule 1.
pub(crate) const FINLAND_CUP_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96eb54, record_slot: 1, rule_set: 0xb, scale: 7,
    nation: Some(KEY_NATION_FINLAND), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0xa, cup_rule: 0xb, continental_rule: 1 };

/// The Finnish card rules' verdict (league and cup, with their `rules`). A booking adds one to the entry's count and
/// every third bans for one match (reason 1, amount 3). A red card (exactly one) queues a points ban
/// (`pending_points_ban`) from a week after today and bans for one more match (reason 2, amount 1). The ban starts
/// today.
pub(crate) unsafe fn finland_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize, rules: [u8; 4]) -> CardVerdict {
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, 0i16, Vec::new());
    if row.yellow_cards() != 0 {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count % 3 == 0 { // sx18_18: every third Finnish booking
            covered!("sx18_18 finnish booking ban");
            matches = 1;
            reason = 1;
            amount = 3;
        }
    }
    if row.red_card() == 1 {
        covered!("sx18_18 finnish red card");
        pending.extend(pending_points_ban(this, row, fixture, rules, || ban_start_in_weeks(1)));
        matches += 1;
        reason = 2;
        amount = 1;
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules, start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// The Finnish league rules, under the league rule set in the first slot.
unsafe fn finland_league_card_verdict(this: usize, row: usize, fixture: usize, e: usize) -> CardVerdict {
    finland_card_verdict(this, MatchRecordRow(row), fixture, e, [FINLAND_LEAGUE_RULING_BODY.rule_set, 0xff, 0xff, 0xff])
}

/// Builds the Finnish league ruling body (`ruling_body_class_construct` with `FINLAND_LEAGUE_RULING_BODY`). Returns this.
/// Original: `RbFinlandLeague::RbFinlandLeague` (0x7dd990, rb_finland_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_finland_league_construct(this: usize, file: usize) -> usize {
    covered!("sx18_18 finnish league body built");
    ruling_body_class_construct(this, file, &FINLAND_LEAGUE_RULING_BODY)
}

/// Applies a player's cards of one match under the Finnish league rules (`finland_card_verdict`).
/// Original: `RbFinlandLeague::process_match_cards` (0x7dd9e0, rb_finland_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_finland_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| finland_league_card_verdict(this, row, fixture, e));
}

/// Builds the Finnish cup ruling body (`ruling_body_class_construct` with `FINLAND_CUP_RULING_BODY`). Returns this.
/// Original: `RbFinlandCup::RbFinlandCup` (0x7dd660, rb_finland_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_finland_cup_construct(this: usize, file: usize) -> usize {
    covered!("sx18_18 finnish cup body built");
    ruling_body_class_construct(this, file, &FINLAND_CUP_RULING_BODY)
}

pub(crate) unsafe extern "thiscall" fn compare_rb_finland_league_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_FINLAND_LEAGUE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &FINLAND_LEAGUE_RULING_BODY, "rb_finland_league_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_finland_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_FINLAND_LEAGUE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| finland_league_card_verdict(this, row, fixture, e), "rb_finland_league_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_finland_cup_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_FINLAND_CUP_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &FINLAND_CUP_RULING_BODY, "rb_finland_cup_construct")
}

// ---------- sx18_19: the Finnish cup card rules and the Norwegian cup ruling body (constructor and card rules) (ruling_body/rb_finland_cup.cpp, rb_norway_cup.cpp) ----------

/// The Norwegian cup ruling body: vtable 0x96ed34, record slot 1, rule set 0x16, ban scale 10, Norway in Europe, league
/// rule 0x15, cup rule 0x16, the European rule 1.
pub(crate) const NORWAY_CUP_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ed34, record_slot: 1, rule_set: 0x16, scale: 0xa,
    nation: Some(KEY_NATION_NORWAY), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x15, cup_rule: 0x16, continental_rule: 1 };

/// The Finnish cup rules, under the cup rule set in the second slot.
unsafe fn finland_cup_card_verdict(this: usize, row: usize, fixture: usize, e: usize) -> CardVerdict {
    finland_card_verdict(this, MatchRecordRow(row), fixture, e, [0xff, FINLAND_CUP_RULING_BODY.rule_set, 0xff, 0xff]) // sx18_19: the Finnish cup rules
}

/// Applies a player's cards of one match under the Finnish cup rules (`finland_card_verdict`).
/// Original: `RbFinlandCup::process_match_cards` (0x7dd6b0, rb_finland_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_finland_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    covered!("sx18_19 finnish cup cards");
    run_card_rules(this, row, fixture, |e| finland_cup_card_verdict(this, row, fixture, e));
}

/// Builds the Norwegian cup ruling body (`ruling_body_class_construct` with `NORWAY_CUP_RULING_BODY`). Returns this.
/// Original: `RbNorwayCup::RbNorwayCup` (0x7e0ef0, rb_norway_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_norway_cup_construct(this: usize, file: usize) -> usize {
    covered!("sx18_19 norwegian cup body built");
    ruling_body_class_construct(this, file, &NORWAY_CUP_RULING_BODY)
}

/// The Norwegian cup card rules' verdict: always a one-match ban, from today, under the cup rule set in the second slot.
/// A red card (exactly one) gives it (reason 2, amount 1) and the match's bookings are not counted. Otherwise a booking
/// adds one to the entry's count and every booking from the second gives it (reason 1, amount 2 at the second, then 1).
pub(crate) unsafe fn norway_cup_card_verdict(row: MatchRecordRow, entry: usize) -> CardVerdict {
    let (reason, amount) = if row.red_card() == 1 {
        covered!("sx18_19 norwegian cup red card");
        (2, 1)
    } else {
        if row.yellow_cards() == 0 {
            return CardVerdict { pending: Vec::new(), ban: None };
        }
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count <= 1 { // sx18_19: the first Norwegian cup booking is free
            return CardVerdict { pending: Vec::new(), ban: None };
        }
        covered!("sx18_19 norwegian cup booking ban");
        (1, if count == 2 { 2 } else { 1 })
    };
    let rules = [0xff, NORWAY_CUP_RULING_BODY.rule_set, 0xff, 0xff];
    CardVerdict { pending: Vec::new(), ban: Some(ImmediateBan { matches: 1, reason, amount, rules, start: ban_start_today() }) }
}

/// Applies a player's cards of one match under the Norwegian cup rules (`norway_cup_card_verdict`).
/// Original: `RbNorwayCup::process_match_cards` (0x7e0f40, rb_norway_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_norway_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| norway_cup_card_verdict(MatchRecordRow(row), e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_finland_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_FINLAND_CUP_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| finland_cup_card_verdict(this, row, fixture, e), "rb_finland_cup_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_norway_cup_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_NORWAY_CUP_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &NORWAY_CUP_RULING_BODY, "rb_norway_cup_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_norway_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_NORWAY_CUP_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| norway_cup_card_verdict(MatchRecordRow(row), e), "rb_norway_cup_process_match_cards");
}

// ---------- sx19_5: the Norwegian league ruling body (constructor and card rules) and the Portuguese body's constructor (ruling_body/rb_norway_league.cpp, rb_portugal.cpp) ----------

/// The Norwegian league ruling body: vtable 0x96ed54, record slot 0, rule set 0x15, ban scale 10, Norway in Europe,
/// league rule 0x15, cup rule 0x16, the European rule 1.
pub(crate) const NORWAY_LEAGUE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ed54, record_slot: 0, rule_set: 0x15, scale: 0xa,
    nation: Some(KEY_NATION_NORWAY), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x15, cup_rule: 0x16, continental_rule: 1 };

/// The Portuguese ruling body: vtable 0x96edb4, record slot 0, rule set 0x17, ban scale 8, Portugal in Europe, league
/// rule 0x17, no cup rule, the European rule 1.
pub(crate) const PORTUGAL_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96edb4, record_slot: 0, rule_set: 0x17, scale: 8,
    nation: Some(KEY_NATION_PORTUGAL), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x17, cup_rule: 0xff, continental_rule: 1 };

/// Builds the Norwegian league ruling body (`ruling_body_class_construct` with `NORWAY_LEAGUE_RULING_BODY`). Returns
/// this.
/// Original: `RbNorwayLeague::RbNorwayLeague` (0x7e1150, rb_norway_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_norway_league_construct(this: usize, file: usize) -> usize {
    covered!("sx19_5 norwegian league body built");
    ruling_body_class_construct(this, file, &NORWAY_LEAGUE_RULING_BODY)
}

/// Builds the Portuguese ruling body (`ruling_body_class_construct` with `PORTUGAL_RULING_BODY`). Returns this.
/// Original: `RbPortugal::RbPortugal` (0x7e1a60, rb_portugal.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_portugal_construct(this: usize, file: usize) -> usize {
    covered!("sx19_5 portuguese body built");
    ruling_body_class_construct(this, file, &PORTUGAL_RULING_BODY)
}

/// The Norwegian league card rules' verdict: always a one-match ban, from today, under the league rule set. Exactly one
/// red card bans (reason 2, amount 1) and the match's bookings are then not counted. Otherwise a booking adds one to
/// the entry's count (one per match): the third bans with amount 3, the fifth with amount 2 and each one after with
/// amount 1 (reason 1); the fourth does not ban.
pub(crate) unsafe fn norway_league_card_verdict(row: MatchRecordRow, entry: usize) -> CardVerdict {
    let none = CardVerdict { pending: Vec::new(), ban: None };
    let (reason, amount) = if row.red_card() == 1 {
        covered!("sx19_5 norwegian red card");
        (2, 1)
    } else {
        if row.yellow_cards() == 0 {
            return none;
        }
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        match count {
            3 => (1, 3), // sx19_5: the third Norwegian booking
            0..=4 => return none,
            5 => (1, 2),
            _ => (1, 1),
        }
    };
    covered!("sx19_5 norwegian ban");
    let ban = ImmediateBan { matches: 1, reason, amount, rules: own_rules(&NORWAY_LEAGUE_RULING_BODY), start: ban_start_today() };
    CardVerdict { pending: Vec::new(), ban: Some(ban) }
}

/// Applies a player's cards of one match under the Norwegian league rules (`norway_league_card_verdict`): nothing
/// without a booking or a red card; the ban, when there is one, goes to the discipline with its news.
/// Original: `RbNorwayLeague::process_match_cards` (0x7e11a0, rb_norway_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_norway_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| norway_league_card_verdict(MatchRecordRow(row), e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_norway_league_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_NORWAY_LEAGUE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &NORWAY_LEAGUE_RULING_BODY, "rb_norway_league_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_norway_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_NORWAY_LEAGUE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| norway_league_card_verdict(MatchRecordRow(row), e), "rb_norway_league_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_portugal_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_PORTUGAL_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &PORTUGAL_RULING_BODY, "rb_portugal_construct")
}

// ---------- sx19_6: the Portuguese body's card rules and the Swedish league ruling body (constructor and card rules) (ruling_body/rb_portugal.cpp, rb_sweden_league.cpp) ----------

/// The Portuguese card rules' verdict (`stepped_card_verdict`): a red card queues a points ban from tomorrow and bans
/// for one match; every fifth booking (one per match) bans for one more (amount 5); under the Portuguese rule set.
pub(crate) unsafe fn portugal_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    covered!("sx19_6 portuguese cards");
    stepped_card_verdict(this, row, fixture, entry, &PORTUGAL_RULING_BODY, 5) // sx19_6: every fifth Portuguese booking
}

/// Applies a player's cards of one match under the Portuguese rules (`portugal_card_verdict`).
/// Original: `RbPortugal::process_match_cards` (0x7e1ab0, rb_portugal.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_portugal_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| portugal_card_verdict(this, MatchRecordRow(row), fixture, e));
}

/// The Swedish league ruling body: vtable 0x96eeb4, record slot 0, rule set 0x1c, ban scale 12, Sweden in Europe,
/// league rule 0x1c, cup rule 0x1d, the European rule 1.
pub(crate) const SWEDEN_LEAGUE_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96eeb4, record_slot: 0, rule_set: 0x1c, scale: 0xc,
    nation: Some(KEY_NATION_SWEDEN), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x1c, cup_rule: 0x1d, continental_rule: 1 };

/// Builds the Swedish league ruling body (`ruling_body_class_construct` with `SWEDEN_LEAGUE_RULING_BODY`). Returns this.
/// Original: `RbSwedenLeague::RbSwedenLeague` (0x7e3650, rb_sweden_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_sweden_league_construct(this: usize, file: usize) -> usize {
    covered!("sx19_6 swedish league body built");
    ruling_body_class_construct(this, file, &SWEDEN_LEAGUE_RULING_BODY)
}

/// The Swedish card rules' verdict (league and cup). Exactly one red card queues a points ban
/// (`pending_points_ban`, from tomorrow); it also bans for one match (reason 2, amount 1) in the league, and in the cup
/// only when the player has exactly two bookings in the match (a second yellow). A booking adds one to the entry's count
/// (one per match): the third bans for one more match with amount 3, and from the fifth every odd count with amount 2
/// (reason 1). The ban starts today, under the body's own rule set.
pub(crate) unsafe fn sweden_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize, class: &RulingBodyClass, cup: bool) -> CardVerdict {
    let rules = own_rules(class);
    let (mut matches, mut reason, mut amount, mut pending) = (0u8, 0xffu8, -1i16, Vec::new());
    if row.red_card() == 1 {
        covered!("sx19_6 swedish red card");
        pending.extend(pending_points_ban(this, row, fixture, rules, || ban_start_in(1)));
        if !cup || row.yellow_cards() == 2 {
            matches = 1;
            reason = 2;
            amount = 1;
        }
    }
    if row.yellow_cards() != 0 {
        let count = read_u8(entry + ruling_body_entry::YELLOW_CARDS).wrapping_add(1);
        write_u8(entry + ruling_body_entry::YELLOW_CARDS, count);
        if count == 3 || (count > 4 && count % 2 == 1) { // sx19_6: the Swedish booking bans
            covered!("sx19_6 swedish booking ban");
            matches += 1;
            reason = 1;
            amount = if count == 3 { 3 } else { 2 };
        }
    }
    let ban = (matches != 0).then(|| ImmediateBan { matches, reason, amount, rules, start: ban_start_today() });
    CardVerdict { pending, ban }
}

/// Applies a player's cards of one match under the Swedish league rules (`sweden_card_verdict`): nothing without a
/// booking or a red card; the pending ban goes to the body's list and the ban, when there is one, starts today and goes
/// to the discipline with its news.
/// Original: `RbSwedenLeague::process_match_cards` (0x7e36a0, rb_sweden_league.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_sweden_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| sweden_card_verdict(this, MatchRecordRow(row), fixture, e, &SWEDEN_LEAGUE_RULING_BODY, false));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_portugal_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_PORTUGAL_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| portugal_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_portugal_process_match_cards");
}

pub(crate) unsafe extern "thiscall" fn compare_rb_sweden_league_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_SWEDEN_LEAGUE_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &SWEDEN_LEAGUE_RULING_BODY, "rb_sweden_league_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_sweden_league_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_SWEDEN_LEAGUE_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture),
        |e| sweden_card_verdict(this, MatchRecordRow(row), fixture, e, &SWEDEN_LEAGUE_RULING_BODY, false), "rb_sweden_league_process_match_cards");
}

// ---------- sx19_7: the Swedish cup ruling body (constructor and card rules) (ruling_body/rb_sweden_cup.cpp) ----------

/// The Swedish cup ruling body: vtable 0x96ee94, record slot 1, rule set 0x1d, ban scale 12, Sweden in Europe, league
/// rule 0x1c, cup rule 0x1d, the European rule 1.
pub(crate) const SWEDEN_CUP_RULING_BODY: RulingBodyClass = RulingBodyClass { vtable: 0x96ee94, record_slot: 1, rule_set: 0x1d, scale: 0xc,
    nation: Some(KEY_NATION_SWEDEN), continent: Some(KEY_CONTINENT_EUROPE), league_rule: 0x1c, cup_rule: 0x1d, continental_rule: 1 };

/// Builds the Swedish cup ruling body (`ruling_body_class_construct` with `SWEDEN_CUP_RULING_BODY`). Returns this.
/// Original: `RbSwedenCup::RbSwedenCup` (0x7e32d0, rb_sweden_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn rb_sweden_cup_construct(this: usize, file: usize) -> usize {
    covered!("sx19_7 swedish cup body built");
    ruling_body_class_construct(this, file, &SWEDEN_CUP_RULING_BODY)
}

/// The Swedish cup card rules' verdict (`sweden_card_verdict` with `cup`: a red card bans on the spot only after a
/// second yellow).
pub(crate) unsafe fn sweden_cup_card_verdict(this: usize, row: MatchRecordRow, fixture: usize, entry: usize) -> CardVerdict {
    covered!("sx19_7 swedish cup cards");
    sweden_card_verdict(this, row, fixture, entry, &SWEDEN_CUP_RULING_BODY, true) // sx19_7: the cup's red card rule
}

/// Applies a player's cards of one match under the Swedish cup rules (`sweden_cup_card_verdict`).
/// Original: `RbSwedenCup::process_match_cards` (0x7e3320, rb_sweden_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn rb_sweden_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    run_card_rules(this, row, fixture, |e| sweden_cup_card_verdict(this, MatchRecordRow(row), fixture, e));
}

pub(crate) unsafe extern "thiscall" fn compare_rb_sweden_cup_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_RB_SWEDEN_CUP_CONSTRUCT)(this, file);
    compare_ruling_body_class_built(r, this, &SWEDEN_CUP_RULING_BODY, "rb_sweden_cup_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_rb_sweden_cup_process_match_cards(this: usize, row: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_RB_SWEDEN_CUP_PROCESS_MATCH_CARDS);
    compare_card_rules(this, row, || o(this, row, fixture), |e| sweden_cup_card_verdict(this, MatchRecordRow(row), fixture, e), "rb_sweden_cup_process_match_cards");
}

// ---------- sbE_1: the Finnish turnover steps: the First Division clubs refreshed, its groups and the chain (fin_prm.cpp) ----------

/// The Ykkönen field holding the indices of four clubs (four dwords) [inference: the four clubs the Ykkönen's
/// create_play_off_stages (0x594080) keeps for the Premier Division].
pub(crate) const FIN_FIRST_KEPT_CLUBS: usize = 0xee;

/// Rule: at the Finnish turnover, the play-off winners and the four clubs kept by the Ykkönen go into the Ykkönen, and
/// the Ykkönen's relegated clubs (its North group table and its South group stage) go down to the Kakkonen North.
///
/// The Ykkönen (`G_COMP_OBJECT_TABLE` by `KEY_CLUB_COMP_FINNISH_FIRST_DIVISION`): each team of its play-off cup (stage
/// slot 2, `Cup::team_table`, 6-byte entries, 16-bit index up to `.team_count()`) whose outcome byte (+5) is 1 and whose
/// division (`club::DIVISION`, not checked for null) is not the Ykkönen's record (`league::COMPETITION`) is moved there
/// (League::move_club_to_division `exe::league_move_club_to_division`(this, club, record, 1), thiscall, ret 0xc). Then,
/// for the Ykkönen's own table and for its stage 0, each row with `league_table_row::STATUS` 3 goes down
/// (League::relegate_club_to_division `exe::league_relegate_club_to_division`(this, club, the record of
/// `KEY_CLUB_COMP_FINNISH_SECOND_DIVISION_NORTH`, 1)). Last, the four clubs whose indices are at
/// `FIN_FIRST_KEPT_CLUBS` are moved to the Ykkönen's record (without checking where they are).
/// Original: `FinPrm::refresh_first_division_clubs` (0x595f00, fin_prm.cpp, thiscall: ecx = the Veikkausliiga, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_prm_refresh_first_division_clubs(this: usize) {
    let first = League(comp_by_global(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION));
    let play_off = Cup(read_usize(first.stages() + 8));
    let mut k: i16 = 0;
    while k < play_off.team_count() {
        let entry = play_off.team_table() + 6 * k as usize;
        let club = read_usize(entry);
        if read_u8(entry + 5) == 1 && read_usize(club + club::DIVISION) != first.competition().addr() {
            covered!("sbE_1 finnish play-off winner up");
            exe::league_move_club_to_division(this, club, first.competition(), 1);
        }
        k += 1;
    }
    for group in [-1i8, 0] {
        let g = if group == -1 { first } else { League(read_usize(first.stages() + 4 * group as usize)) };
        let mut k: i16 = 0;
        while k < g.club_count() {
            let row = LeagueTableRow(g.table() + k as usize * league_table_row::SIZE);
            if row.status() == 3 { // sbE_1: the Ykkonen's relegated clubs
                exe::league_relegate_club_to_division(this, row.club() as usize, comp_record_of(KEY_CLUB_COMP_FINNISH_SECOND_DIVISION_NORTH), 1);
            }
            k += 1;
        }
    }
    for i in 0..4 {
        let club = club_at(read_i32(first.addr() + FIN_FIRST_KEPT_CLUBS + 4 * i) as isize);
        exe::league_move_club_to_division(this, club, comp_record_of(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION), 1);
    }
}

/// Comparer for `fin_prm_refresh_first_division_clubs`: only the original runs (it moves clubs between divisions);
/// afterwards the four kept clubs must be in the Ykkönen.
pub(crate) unsafe extern "thiscall" fn compare_fin_prm_refresh_first_division_clubs(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FIN_PRM_REFRESH_FIRST_DIVISION_CLUBS)(this);
    let first = League(comp_by_global(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION));
    let wrong: Vec<usize> = (0..4).map(|i| club_at(read_i32(first.addr() + FIN_FIRST_KEPT_CLUBS + 4 * i) as isize))
        .filter(|c| c.division().addr() != comp_record_of(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION)).map(|c| c.addr()).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("fin_prm_refresh_first_division_clubs({:#x}): kept clubs outside the Ykkonen {:x?}", this, wrong));
}

/// The Ykkönen clubs in database order (16-bit index up to `G_CLUB_COUNT`, at most 20): those whose division
/// (`club::DIVISION`) has the id of `KEY_CLUB_COMP_FINNISH_FIRST_DIVISION`.
pub(crate) unsafe fn finnish_first_division_clubs() -> Vec<usize> {
    let mut v = Vec::new();
    let mut i: i16 = 0;
    while (i as i32) < read_i32(G_CLUB_COUNT) && v.len() < 0x14 {
        let c = club_at(i as isize);
        let d = c.division().addr();
        if d != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION) {
            v.push(c.addr());
        }
        i = i.wrapping_add(1);
    }
    v
}

/// Rule: the Ykkönen's clubs are split into its two groups by latitude: sorted from south to north, the first ten go
/// to the South group and the rest to the North group.
///
/// `finnish_first_division_clubs` (up to 20) sorted by `exe::crt_qsort`(list, n, 4, 0x53fd40) (cdecl; 0x53fd40 is the
/// comparer of the clubs' city latitude [inference: from the map's purpose]); then each club's `club::RESERVE_DIVISION`
/// (here the regional group) is the record of `KEY_CLUB_COMP_FINNISH_FIRST_DIVISION_SOUTH` for the first ten (16-bit
/// index) and of `KEY_CLUB_COMP_FINNISH_FIRST_DIVISION_NORTH` for the others. The object it is called on is not read.
/// Original: `FinPrm::assign_first_division_groups` (0x596050, fin_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_prm_assign_first_division_groups(_this: usize) {
    let north = comp_record_of(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION_NORTH);
    let south = comp_record_of(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION_SOUTH);
    let mut list = finnish_first_division_clubs();
    exe::crt_qsort(list.as_mut_ptr() as usize, list.len() as u32, 4, 0x53fd40usize);
    covered!("sbE_1 finnish groups by latitude");
    for (k, &club) in list.iter().enumerate() {
        let group = if k < 10 { south } else { north }; // sbE_1: the ten southernmost
        write_usize(club + club::RESERVE_DIVISION, group);
    }
}

/// Comparer for `fin_prm_assign_first_division_groups`: side by side on the reserve division of the Ykkönen's clubs
/// (the sort only reads, so both run).
pub(crate) unsafe extern "thiscall" fn compare_fin_prm_assign_first_division_groups(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FIN_PRM_ASSIGN_FIRST_DIVISION_GROUPS);
    let regions: Vec<(usize, usize)> = finnish_first_division_clubs().iter().map(|&c| (c + club::RESERVE_DIVISION, 4)).collect();
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this), || fin_prm_assign_first_division_groups(this));
    SCOREBOARD.record(same, || format!("fin_prm_assign_first_division_groups: original={:x?} rust={:x?}", mo, mr));
}

/// Rule: Finnish promotion and relegation: the final positions of the Veikkausliiga, the Ykkönen and the Ykkönen's
/// stage 0 recorded, and the marked clubs swapped between the Veikkausliiga and each of the two.
///
/// Virtual `league_vtable::RECORD_FINAL_POSITIONS` on the objects of `KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION` and
/// `KEY_CLUB_COMP_FINNISH_FIRST_DIVISION` and on the Ykkönen's stage 0; League::promote_and_relegate
/// (`exe::league_promote_and_relegate`(this, above, below, 1, 1, −1, −1), thiscall, ret 0x18) Veikkausliiga / Ykkönen
/// and Veikkausliiga / Ykkönen stage 0, whose eax is returned. The argument is not read.
/// Original: `FinPrm::process_promotion_relegation_chain` (0x596110, fin_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn fin_prm_process_promotion_relegation_chain(this: usize, _pairs: u32) -> u32 {
    let premier = || comp_by_global(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION);
    let first = || comp_by_global(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION);
    bra_nat_first_call_virtual_no_args(premier(), league_vtable::RECORD_FINAL_POSITIONS);
    bra_nat_first_call_virtual_no_args(first(), league_vtable::RECORD_FINAL_POSITIONS);
    bra_nat_first_call_virtual_no_args(read_usize(League(first()).stages()), league_vtable::RECORD_FINAL_POSITIONS);
    covered!("sbE_1 finnish promotion and relegation");
    exe::league_promote_and_relegate(this, premier(), first(), 1, 1, -1, -1); // sbE_1: the Veikkausliiga and the Ykkonen
    exe::league_promote_and_relegate(this, premier(), read_usize(League(first()).stages()), 1, 1, -1, -1)
}

/// Comparer for `fin_prm_process_promotion_relegation_chain`: only the original runs (it moves clubs between divisions).
pub(crate) unsafe extern "thiscall" fn compare_fin_prm_process_promotion_relegation_chain(this: usize, pairs: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_FIN_PRM_PROCESS_PROMOTION_RELEGATION_CHAIN)(this, pairs)
}

// ---------- sbE_2: the Finnish Premier Division constructor and the Liga de Honra exchanged with the zones (fin_prm.cpp, por_prm.cpp) ----------

/// The Finnish Premier Division (Veikkausliiga) as a nation division: no bench written, the Finnish league discipline
/// rule, no stages; FinPrm::set_up_rules and FinPrm::create_table; fin_prm.cpp (0x9c8254) with the boxes of the rules,
/// the table, the fixtures, the order and the statistics.
pub(crate) const FIN_PRM_DIVISION: NationDivision = NationDivision {
    vtable: 0x96a4c0,
    bench: None,
    discipline: discipline_rule::FINLAND_LEAGUE,
    stages: 0,
    set_up_rules: 0x595c90,
    create_table: 0x595b70,
    source_file: 0x9c8254,
    box_lines: [0x59, 0x60, 0x67, 0x70, 0x77],
};

/// The fixed start of a nation division's constructor: League::League (`exe::new_league`, thiscall, ret 0), the
/// competition record (`league::COMPETITION`), the vtable, the year (`league::YEAR`, word), the discipline rule and the
/// class's own fields (`before_load`); then the saved state (League::load_from_temp_file
/// `exe::league_load_from_temp_file`(this, 1), thiscall, ret 4). Returns true when it loaded.
pub(crate) unsafe fn open_nation_division(this: League, year: u32, record: usize, p: &NationDivision, before_load: impl FnOnce()) -> bool {
    exe::new_league(this);
    write_usize(this.addr() + league::COMPETITION, record);
    write_usize(this.addr(), p.vtable);
    this.set_year(year as u16 as i16);
    this.set_discipline_rule(p.discipline);
    before_load();
    exe::league_load_from_temp_file(this, 1) != 0
}

/// The new league of a nation division's constructor: the stage index 0xff, the current stage −1, the stage count and
/// the stage vector (`exe::crt_malloc` of 4 per stage, unchecked; 0 without stages); then the rules, the table (direct
/// calls, thiscall, ret 0), the fixtures (`exe::league_create_fixtures`), the order (`exe::league_sort_table`(this, 0))
/// and the statistics (operator new of 0x5ce, `exe::new_comp_stats`) into `league::COMP_STATS`; the first step that
/// fails shows the box of its line and gives false. The same steps as `construct_nation_division`, for the
/// constructors that do something else between the load and these steps or after them.
pub(crate) unsafe fn build_new_nation_division(this: League, p: &NationDivision) -> bool {
    let set_up_rules: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(p.set_up_rules);
    let create_table: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(p.create_table);
    this.set_stage_index(stage_index::MAIN);
    this.set_current_stage(0xffff_ffff);
    this.set_stage_count(p.stages as usize);
    this.set_stages(if p.stages != 0 { exe::crt_malloc(p.stages * 4) } else { 0 });
    let step = |done: bool, k: usize| {
        if !done {
            show_error_at(p.source_file, p.box_lines[k]);
        }
        done
    };
    if !step(set_up_rules(this.addr()) != 0, 0) || !step(create_table(this.addr()) != 0, 1)
        || !step(exe::league_create_fixtures(this) != 0, 2) || !step(exe::league_sort_table(this, 0) != 0, 3) {
        return false;
    }
    let e = exe::crt_operator_new(0x5ce);
    let s = if e != 0 { exe::new_comp_stats(e, this) } else { 0 };
    this.set_comp_stats(s);
    if s == 0 {
        show_error_at(p.source_file, p.box_lines[4]);
        return false;
    }
    true
}

/// Moves into the division of key `target` every club (index up to `injury_club_count_without_nations`, read again at
/// each step) whose division (`club::DIVISION`) has the id of one of the `groups` keys: its old division is kept as its
/// reserve division (`club::RESERVE_DIVISION`) and the target's competition record becomes its division.
pub(crate) unsafe fn move_group_clubs_to_division(groups: &[usize], target: usize) {
    let mut i = 0i32;
    while i < injury_club_count_without_nations() {
        let c = club_at(i as isize);
        let d = c.division();
        if !d.is_null() && groups.iter().any(|&g| read_u32(d.addr()) == read_u32(g)) {
            c.set_reserve_division(d);
            c.set_division(Competition(comp_record_of(target)));
        }
        i += 1;
    }
}

/// Rule: the Finnish Premier Division (Veikkausliiga) at career creation: the Finnish league discipline rule and, with
/// no saved state, the clubs of the Ykkönen's North and South groups gathered into the Ykkönen (their group kept as the
/// reserve division), then the rules, the table, the fixtures, the order, the statistics and the predicted positions.
///
/// `open_nation_division` with `FIN_PRM_DIVISION`; loaded: done. Otherwise `move_group_clubs_to_division` of
/// `KEY_CLUB_COMP_FINNISH_FIRST_DIVISION_NORTH` and `_SOUTH` into `KEY_CLUB_COMP_FINNISH_FIRST_DIVISION`,
/// `build_new_nation_division` and, when it went through, League::set_predicted_positions
/// (`exe::league_set_predicted_positions`). Returns this.
/// Original: `FinPrm::FinPrm` (0x595170, fin_prm.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_fin_prm(this: usize, year: u32, record: usize) -> usize {
    let l = League(this);
    if open_nation_division(l, year, record, &FIN_PRM_DIVISION, || {}) {
        return this;
    }
    covered!("sbE_2 new veikkausliiga");
    move_group_clubs_to_division(&[KEY_CLUB_COMP_FINNISH_FIRST_DIVISION_NORTH, KEY_CLUB_COMP_FINNISH_FIRST_DIVISION_SOUTH], KEY_CLUB_COMP_FINNISH_FIRST_DIVISION); // sbE_2: the Ykkonen groups gathered
    if build_new_nation_division(l, &FIN_PRM_DIVISION) {
        exe::league_set_predicted_positions(l);
    }
    this
}

/// Comparer for `construct_fin_prm`: only the original runs (`compare_nation_division_ctor`); afterwards, in a new
/// league, no club may still be in the Ykkönen's North or South group.
pub(crate) unsafe extern "thiscall" fn compare_construct_fin_prm(this: usize, year: u32, record: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_FIN_PRM);
    let loaded = league_will_load_saved_state(record);
    let r = compare_nation_division_ctor("construct_fin_prm", League(this), year, record, &FIN_PRM_DIVISION, || o(this, year, record));
    if !loaded {
        let groups = [read_u32(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION_NORTH), read_u32(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION_SOUTH)];
        let left = (0..injury_club_count_without_nations()).map(|i| club_at(i as isize)).filter(|c| !c.division().is_null() && groups.contains(&read_u32(c.division().addr()))).count();
        SCOREBOARD.record(left == 0, || format!("construct_fin_prm({:#x}): {} clubs left in the Ykkonen groups", this, left));
    }
    r
}

/// Rule: at the Portuguese turnover without the Second Division B, a B team in the Liga de Honra whose senior club is
/// also there (and not in the Premier Division) is marked relegated with the override news; the Liga de Honra's
/// relegated clubs go down to the North zone, and as many Portuguese clubs of the three zones, sorted by strength with
/// the best ones shuffled, go up to the Liga de Honra (only when there are at least as many candidates).
///
/// The candidates: a list of `G_CLUB_COUNT` pointers (`exe::crt_malloc`; none: the box of por_prm.cpp (0xa78724) at line
/// 0x28d and return) with the clubs in database order whose division (`club::DIVISION`) is one of the zones
/// (`KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_NORTH`, `_CENTRAL`, `_SOUTH`) and whose nation (`club::NATION`) is
/// `KEY_NATION_PORTUGAL` (16-bit count). Then each row k of the Liga de Honra (`KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION`,
/// its club count read again at each step; League::get_table_row): with a partner (`exe::club_get_linked_b_team`(club,
/// &flag, 1), cdecl) and the flag 0, the partner in the Liga de Honra and the club itself not in the Premier Division
/// (`KEY_CLUB_COMP_PORTUGUESE_PREMIER_DIVISION`; its division read without a null check), the row's status becomes 3 and
/// the Liga de Honra sends the override news (Comp::send_promotion_relegation_override_news
/// `exe::comp_send_promotion_relegation_override_news`(Liga de Honra, this competition, club, partner, 1), thiscall, ret
/// 0x10); then a row with status 3 counts one more relegated club (a byte) and goes down (League::relegate_club_to_division
/// `exe::league_relegate_club_to_division`(this, club, the North zone's record, 1)). With at least as many candidates
/// as relegated clubs: `exe::comp_util_sort_and_shuffle_top_clubs`(list, n, relegated) and the first `relegated`
/// candidates move up (League::move_club_to_division(this, club, the Liga de Honra's record, 1)). The list is freed.
/// Original: `PorPrm::exchange_second_division_with_zones` (0x7cfd30, por_prm.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn por_prm_exchange_second_division_with_zones(this: usize) {
    let honra = comp_by_global(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION);
    let list = exe::crt_malloc((read_i32(G_CLUB_COUNT) as u32).wrapping_mul(4));
    if list == 0 {
        return show_error_at(0xa78724, 0x28d);
    }
    let zones = [KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_NORTH, KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_CENTRAL, KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_SOUTH];
    let mut n: i16 = 0;
    let mut i = 0i32;
    while i < read_i32(G_CLUB_COUNT) {
        let c = club_at(i as isize);
        let (d, nation) = (c.division().addr(), read_usize(c.addr() + club::NATION));
        if d != 0 && nation != 0 && zones.iter().any(|&z| read_u32(d) == read_u32(z)) && read_u32(nation) == read_u32(KEY_NATION_PORTUGAL) {
            write_usize(list + 4 * n as usize, c.addr());
            n = n.wrapping_add(1);
        }
        i += 1;
    }
    let mut relegated: i8 = 0;
    let mut flag: u32 = 0;
    let mut k = 0i32;
    while k < League(honra).club_count() as i32 {
        let club = read_usize(exe::league_get_table_row(honra, k));
        let partner = exe::club_get_linked_b_team(club, &mut flag, 1);
        if partner != 0 && flag == 0 {
            let pd = read_usize(partner + club::DIVISION);
            if pd != 0 && read_u32(pd) == read_u32(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION)
                && read_u32(read_usize(club + club::DIVISION)) != read_u32(KEY_CLUB_COMP_PORTUGUESE_PREMIER_DIVISION) {
                covered!("sbE_2 portuguese b team down");
                write_u8(exe::league_get_table_row(honra, k) + league_table_row::STATUS, 3);
                exe::comp_send_promotion_relegation_override_news(honra, League(this).competition(), club, partner, 1);
            }
        }
        if read_u8(exe::league_get_table_row(honra, k) + league_table_row::STATUS) == 3 {
            relegated = relegated.wrapping_add(1);
            let down = read_usize(exe::league_get_table_row(honra, k));
            exe::league_relegate_club_to_division(this, down, comp_record_of(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_NORTH), 1); // sbE_2: down to the North zone
        }
        k += 1;
    }
    if n >= relegated as i16 {
        covered!("sbE_2 portuguese zones up");
        exe::comp_util_sort_and_shuffle_top_clubs(list, n as i32 as u32, relegated as i16 as i32 as u32);
        for j in 0..(relegated as i32).max(0) as usize {
            exe::league_move_club_to_division(this, read_usize(list + 4 * j), comp_record_of(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION), 1);
        }
    }
    exe::crt_free(list);
}

/// Comparer for `por_prm_exchange_second_division_with_zones`: only the original runs (it draws and moves clubs); the
/// Liga de Honra's relegated rows must end in the North zone.
pub(crate) unsafe extern "thiscall" fn compare_por_prm_exchange_second_division_with_zones(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_POR_PRM_EXCHANGE_SECOND_DIVISION_WITH_ZONES)(this);
    let honra = League(comp_by_global(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION));
    let wrong: Vec<usize> = (0..honra.club_count().max(0) as usize).map(|k| honra.table() + k * league_table_row::SIZE)
        .filter(|&row| read_u8(row + league_table_row::STATUS) == 3 && read_usize(read_usize(row) + club::DIVISION) != comp_record_of(KEY_CLUB_COMP_PORTUGUESE_SECOND_DIVISION_B_NORTH))
        .map(|row| read_usize(row)).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("por_prm_exchange_second_division_with_zones({:#x}) relegated clubs not in the North zone: {:x?}", this, wrong));
}

// ---------- cx03_21: the Swedish Cup's club pool, entrants and round tables (swe_cup.cpp) ----------

/// The Swedish Cup's pool of clubs (+0xb2): an array of club pointers, dealt into sections by `swe_cup_build_club_pool`
/// and emptied slot by slot as the entrants and the preliminary stages take them.
pub(crate) const SWE_CUP_CLUB_POOL: usize = 0xb2;
/// The size of the pool (+0xb6, a signed word): 244.
pub(crate) const SWE_CUP_CLUB_POOL_SIZE: usize = 0xb6;

/// The club pool of a Swedish Cup and its size.
pub(crate) unsafe fn swe_cup_pool(this: Cup) -> (usize, i16) {
    (read_usize(this.addr() + SWE_CUP_CLUB_POOL), read_i16(this.addr() + SWE_CUP_CLUB_POOL_SIZE))
}

/// One pass of the Swedish Cup's club pool over the club table: each club `accept`ed (with the count so far) goes to
/// slot `k` of the pool.
unsafe fn swe_cup_pool_pass(pool: usize, k: &mut i32, accept: impl Fn(Club, i32) -> bool) {
    let mut i = 0i32;
    while i < read_i32(G_CLUB_COUNT) {
        let c = Club(eng_cc_cup_club_by_index(i as i16));
        if accept(c, *k) {
            write_usize(pool + *k as usize * 4, c.addr());
            *k += 1;
        }
        i += 1;
    }
}

/// rule: the Swedish Cup's 244 clubs are all the Second Division clubs, the Swedish clubs of the lower divisions (up to
/// 214 in all), the First Division clubs (the last 16 added shuffled) and the Allsvenskan clubs; the first 232 are
/// sorted (`exe::crt_qsort` with 0x53fd40) and dealt in order into eight sections, alternately 30 (with 2 seeds) and 31
/// (with 1 seed) clubs: the unseeded slots from the front of the pool, the seeds at the back of the section, drawn at
/// random among the last 12 of the pool (`exe::utils_random`(12) + 232, again while the slot is taken). The dealt
/// sections become the new pool. Returns 1; out of memory 0.
///
/// `SWE_CUP_CLUB_POOL_SIZE` = 244; the pool (`exe::crt_malloc` of 0x3d0 into `SWE_CUP_CLUB_POOL`; none: the box of
/// line 0x29e of swe_cup.cpp and 0); four passes over the club table: the Second Division (key
/// `KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION`, no size check), the lower division clubs of Sweden (`club.nation()` key
/// `KEY_NATION_SWEDEN` and division `KEY_CLUB_COMP_SWEDISH_LOWER_DIVISION`) while fewer than size − 30, the First
/// Division while fewer than the size, then 16 entries before the end shuffled (`exe::comp_util_shuffle_pointer_array`,
/// cdecl), and the Premier Division while fewer than the size. The sections (`exe::crt_malloc` of 4 per club; none: the
/// box of line 0x2d9 and 0) as above; the old pool freed (`exe::crt_free`) and the sections stored in its place.
/// Original: `SweCup::build_club_pool` (0x88da20, swe_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_cup_build_club_pool(this: usize) -> u32 {
    let this = Cup(this);
    write_i16(this.addr() + SWE_CUP_CLUB_POOL_SIZE, 0xf4);
    let pool = exe::crt_malloc(0x3d0);
    write_usize(this.addr() + SWE_CUP_CLUB_POOL, pool);
    if pool == 0 {
        show_error_at(0xa8b4a0, 0x29e);
        return 0;
    }
    let size = || read_i16(this.addr() + SWE_CUP_CLUB_POOL_SIZE) as i32;
    let in_division = |c: Club, key: usize| division_comp_id(c.addr()) == Some(read_usize(key));
    let mut k = 0i32;
    swe_cup_pool_pass(pool, &mut k, |c, _| in_division(c, KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION));
    swe_cup_pool_pass(pool, &mut k, |c, k| {
        let nation = c.nation().addr();
        nation != 0 && read_usize(nation) == read_usize(KEY_NATION_SWEDEN) && in_division(c, KEY_CLUB_COMP_SWEDISH_LOWER_DIVISION) && k < size() - 0x1e
    });
    swe_cup_pool_pass(pool, &mut k, |c, k| in_division(c, KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION) && k < size());
    exe::comp_util_shuffle_pointer_array(pool + k as usize * 4 - 0x40, 0x10); // the last 16 added
    swe_cup_pool_pass(pool, &mut k, |c, k| in_division(c, KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION) && k < size());
    exe::crt_qsort(pool, 0xe8, 4, 0x53fd40usize);
    let sections = exe::crt_malloc(size() as u32 * 4);
    if sections == 0 {
        show_error_at(0xa8b4a0, 0x2d9);
        return 0;
    }
    covered!("cx03_21 swedish cup club pool");
    let mut start: i16 = 0;
    for g in 0..8i32 {
        let (count, seeds): (i8, i8) = if g % 2 == 0 { (0x1e, 2) } else { (0x1f, 1) };
        let unseeded = count as i32 - seeds as i32;
        let (mut taken, mut i) = (0i32, 0i32);
        while taken < unseeded && i < size() {
            let club = read_usize(pool + i as usize * 4);
            if club != 0 {
                write_usize(sections + (start as i32 + taken) as usize * 4, club);
                taken += 1;
                write_usize(pool + i as usize * 4, 0);
            }
            i += 1;
        }
        let mut slot = count as i32;
        for _ in 0..seeds {
            let mut r = exe::utils_random(0xc) + 0xe8; // one of the last 12 of the pool
            while read_usize(pool + r as usize * 4) == 0 {
                r = exe::utils_random(0xc) + 0xe8;
            }
            write_usize(sections + (start as i32 + slot - 1) as usize * 4, read_usize(pool + r as usize * 4));
            slot -= 1;
            write_usize(pool + r as usize * 4, 0);
        }
        start = start.wrapping_add(count as i16);
    }
    exe::crt_free(pool);
    write_usize(this.addr() + SWE_CUP_CLUB_POOL, sections);
    1
}

/// rule: the Swedish Cup's own entrants are the first 30 clubs of the pool (the first section), taken out of it.
///
/// `cup::TEAM_COUNT` = 30; the list (`exe::crt_malloc` of 0xb4 into `cup::TEAM_TABLE`; none: the box of line 0x1a4 and
/// −1); entry k the pool's club k with class and status 0, and the pool slot cleared. Returns 1.
/// Original: `SweCup::collect_entrants` (0x88d5a0, swe_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_cup_collect_entrants(this: usize) -> i32 {
    collect_swedish_cup_entrants(Cup(this)).0
}

/// The body of `swe_cup_collect_entrants`: the result and the number of entrants.
unsafe fn collect_swedish_cup_entrants(this: Cup) -> (i32, i32) {
    this.set_team_count(0x1e);
    let list = exe::crt_malloc(0xb4);
    this.set_team_table(list);
    if list == 0 {
        show_error_at(0xa8b4a0, 0x1a4);
        return (-1, 0);
    }
    covered!("cx03_21 swedish cup entrants");
    let pool = read_usize(this.addr() + SWE_CUP_CLUB_POOL);
    let mut k = 0i32;
    while k < this.team_count() as i32 {
        eng_cc_cup_write_entrant(this, k, read_usize(pool + k as usize * 4), 0);
        write_usize(pool + k as usize * 4, 0);
        k += 1;
    }
    (1, k)
}

/// A preliminary section of the Swedish Cup with an even stage: a first round of 30 clubs.
pub(crate) const SWEDISH_CUP_EVEN_SECTION_ROUNDS: [FraSuperCupRound; 2] = [
    cql12r((0xf, 6, 0, 5), (0x1b, 6, 0, 6, 1, 0), 0xa, (1, 0x83, 0), 4, (0x1e, 0xf, 0x1e, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql12r((0x1c, 6, 0, 0), (0x1b, 7, 0, 2, 2, 0), 0x14, (1, 0x83, 0), 4, (0x10, 8, 1, 0x1e), (0, 1, 0), (0, 0xffff_ffff, 0)),
];

/// A preliminary section of the Swedish Cup with an odd stage: a first round of 28 clubs.
pub(crate) const SWEDISH_CUP_ODD_SECTION_ROUNDS: [FraSuperCupRound; 2] = [
    cql12r((0xf, 6, 0, 5), (0x1b, 6, 0, 6, 1, 0), 0xa, (1, 0x83, 0), 4, (0x1c, 0xe, 0x1c, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql12r((0x1c, 6, 0, 0), (0x1b, 7, 0, 2, 2, 0), 0x14, (1, 0x83, 0), 4, (0x10, 8, 2, 0x1c), (0, 1, 0), (0, 0xffff_ffff, 0)),
];

/// The Swedish Cup's main draw: six rounds of 64 clubs, from August to the final in May.
pub(crate) const SWEDISH_CUP_MAIN_DRAW_ROUNDS: [FraSuperCupRound; 6] = [
    cql12r((0x1d, 7, 0, 3), (0x19, 8, 0, 2, 2, 0), 0x1e, (1, 0x83, 0), 4, (0x40, 0x20, 0x40, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql12r((0x1a, 8, 0, 3), (0x1d, 2, 1, 6, 1, 0), 0x28, (1, 0x83, 0), 4, (0x20, 0x10, 0, 0), (0, 0, 0), (0, 0xffff_ffff, 0)),
    cql12r((0x1e, 2, 1, 0), (9, 3, 1, 2, 2, 0), 0x32, (1, 0x83, 3), 4, (0x10, 8, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql12r((0xa, 3, 1, 3), (0x1e, 3, 1, 2, 2, 0), 0x78, (0, 0x83, 0), 6, (8, 4, 0, 0), (0, 1, 0), (0, 0xffff_ffff, 0)),
    cql12r((1, 4, 1, 3), (7, 4, 1, 2, 1, 0), 0x82, (0, 0x83, 0), 6, (4, 2, 0, 0), (0, 0, 0), (0, 0xffff_ffff, 0)),
    cql12r((8, 4, 1, 3), (0x15, 4, 1, 2, 1, 4), 0x96, (0, 0, 0x83), 6, (2, 1, 0, 0), (0, 2, 7), (0, 0xffff_ffff, 0)),
];

/// rule: each of the Swedish Cup's seven preliminary sections (stages below 7) plays two single-match rounds: 30 clubs
/// (even stages) or 28 (odd stages) on 27/7, and the 16 left on 27/8 with one or two clubs entering there; the main
/// draw (stage 7) has six rounds: 64 clubs on 25/9, then 29/3, 9/4, the quarter-finals on 30/4, the semi-finals on 7/5
/// of the next year and the two-legged final from 21/5; the round prizes a share of the fund (−1); category 4 up to the
/// round of 16, 6 after.
///
/// `create_round_table(stage, &rounds, &extra, &out)` (virtual `comp_vtable::CREATE_SCHEDULE`). Stage (a signed byte)
/// below 7: `out` (if requested) = 0, 2 rounds, the extra label 0x464 + stage, the table (`exe::crt_malloc` of 0xd0;
/// none: the box of line 0xcb and 0) with `SWEDISH_CUP_EVEN_SECTION_ROUNDS` or `SWEDISH_CUP_ODD_SECTION_ROUNDS` by the
/// stage's parity (the remainder of a negative stage is −1: odd). Stage 7: `out` = 0, 6 rounds, extra 0, the table
/// (0x270; the box of line 0x119) with `SWEDISH_CUP_MAIN_DRAW_ROUNDS`. Above: 0, nothing written. Each round through
/// `fra_super_write_cup_round` (the dates, then the fields, as the original).
/// Original: `SweCup::create_round_table` (0x88cf40, swe_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn swe_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let cup = Cup(this);
    let s = stage as u8 as i8;
    let (table, label, row): (&[FraSuperCupRound], i16, u32) = if s < 7 {
        (if s % 2 == 0 { &SWEDISH_CUP_EVEN_SECTION_ROUNDS } else { &SWEDISH_CUP_ODD_SECTION_ROUNDS }, 0x464 + s as i16, 0xcb)
    } else if s == 7 {
        (&SWEDISH_CUP_MAIN_DRAW_ROUNDS, 0, 0x119)
    } else {
        return 0;
    };
    if !out.is_null() {
        *out = 0;
    }
    *rounds = table.len() as i16;
    *extra = label;
    let t = exe::crt_malloc(table.len() as u32 * 0x68);
    if t == 0 {
        show_error_at(0xa8b4a0, row);
        return 0;
    }
    covered!("cx03_21 swedish cup round table");
    let year = cup.year() as i32 as u32;
    for (i, r) in table.iter().enumerate() {
        fra_super_write_cup_round(t, i as u32, r, year);
    }
    t
}

/// Comparer for `swe_cup_build_club_pool`: side by side (the random generator in the compared regions, the copy's draws
/// not counted: `without_counting`); the original's
/// sections kept, the copy's compared with them (the 244 club pointers) and freed.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_build_club_pool(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_SWE_CUP_BUILD_CLUB_POOL);
    let cup = Cup(this);
    let before = read_usize(this + SWE_CUP_CLUB_POOL);
    let (lo, lr) = (core::cell::Cell::new(0usize), core::cell::Cell::new(0usize));
    let mut regions = crate::rng::STATE_REGIONS.to_vec();
    regions.push((this + SWE_CUP_CLUB_POOL_SIZE, 2));
    regions.push((0xb67a34, 4));
    let (a, b, same, mo, mc) = crate::comparison::side_by_side(&regions, || {
        let r = o(this);
        lo.set(read_usize(this + SWE_CUP_CLUB_POOL));
        write_usize(this + SWE_CUP_CLUB_POOL, before);
        r
    }, || crate::rng::without_counting(|| {
        let r = swe_cup_build_club_pool(this);
        lr.set(read_usize(this + SWE_CUP_CLUB_POOL));
        write_usize(this + SWE_CUP_CLUB_POOL, lo.get());
        r
    }));
    let (lo, lr) = (lo.get(), lr.get());
    let n = 4 * swe_cup_pool(cup).1.max(0) as usize;
    let pools = a == 0 || (lo != 0 && lr != 0 && core::slice::from_raw_parts(lo as *const u8, n) == core::slice::from_raw_parts(lr as *const u8, n));
    if lr != 0 && lr != lo && a != 0 {
        exe::crt_free(lr);
    }
    SCOREBOARD.record(same && a == b && pools, || format!("swe_cup_build_club_pool({:#x}) returned {} x {} memory {} pools {} {:x?} {:x?}", this, a, b, same, pools, mo, mc));
    a
}

/// Comparer for `swe_cup_collect_entrants`: side by side over the team count and the first 30 pool slots (which it
/// clears), the return and the list (`eng_cc_cup_compare_entrant_list`, the copy's list freed).
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_collect_entrants(this: usize) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_SWE_CUP_COLLECT_ENTRANTS);
    let cup = Cup(this);
    let pool = read_usize(this + SWE_CUP_CLUB_POOL);
    eng_cc_cup_compare_entrant_list("swe_cup_collect_entrants", cup, &[(this + cup::TEAM_COUNT, 2), (pool, 0x78)], || o(this),
        || collect_swedish_cup_entrants(cup), |_, n| 6 * n.max(0) as usize)
}

/// Comparer for `swe_cup_create_round_table`: side by side for every stage (the table bytes the rounds write, the
/// outputs and the return); the copy's table freed. Unlike the single-stage cups, every stage up to 7 builds a table.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_SWE_CUP_CREATE_ROUND_TABLE);
    if (stage as u8 as i8) > 7 {
        let a = o(this, stage, rounds, extra, out);
        SCOREBOARD.record(a == 0, || format!("swe_cup_create_round_table(stage {}) returned {:#x}", stage as u8 as i8, a));
        return a;
    }
    let (mut r2, mut e2) = (*rounds, *extra);
    let mut s2 = if out.is_null() { 0 } else { *out };
    let (a, b, same, _, _) = crate::comparison::side_by_side(&[(0xb67a34usize, 4usize)], || o(this, stage, rounds, extra, out),
        || swe_cup_create_round_table(this, stage, &mut r2, &mut e2, if out.is_null() { core::ptr::null_mut() } else { &mut s2 }));
    let outs = *rounds == r2 && *extra == e2 && (out.is_null() || *out == s2);
    let table = if a != 0 && b != 0 { eng_cc_cup_written_round_bytes(a, *rounds) == eng_cc_cup_written_round_bytes(b, r2) } else { a == 0 && b == 0 };
    if b != 0 {
        exe::crt_free(b);
    }
    SCOREBOARD.record(same && outs && table, || format!("swe_cup_create_round_table(stage {}): outs {} ({} x {}) table {}", stage as u8 as i8, outs, *rounds, r2, table));
    a
}

// ---------- cx03_22: the Swedish Cup's preliminary stages, the next stage and the main draw (swe_cup.cpp) ----------

/// Builds a Cup_Stage of the cup for `stage` with `n` clubs from `teams`: the rounds by virtual
/// `comp_vtable::CREATE_SCHEDULE` (stage, &rounds, &extra, 0), the stage object (`exe::crt_operator_new`(0xb2);
/// Cup_Stage::Cup_Stage, thiscall, ret 0x3c: the cup, n, the vector, the rounds, the competition `+4`, the round table,
/// the year, the stage, 1, the extra, `bias`, 0, 0, 0 and no seeds) stored in `cup::STAGES`[stage]; returns it (null
/// without memory) and the round table, which the caller frees.
unsafe fn swe_cup_new_stage(this: Cup, stage: u32, n: u32, teams: usize, bias: u32) -> (usize, usize) {
    let slot = stage as u8 as i8 as usize;
    let rounds_of_cup: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, usize) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = rounds_of_cup(this.addr(), stage, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let created = if p != 0 {
        #[allow(clippy::type_complexity)]
        let construct: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32, usize, usize, u32, u32, u32, u32, u32, u32, u32, u32, usize) -> usize =
            core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this.addr(), n, teams, rounds as u16 as u32, League(this.addr()).competition().addr(), table, this.year() as u16 as u32, stage, 1,
            extra as u16 as u32, bias, 0, 0, 0, 0)
    } else {
        0
    };
    write_usize(this.stages() + slot * 4, created);
    (created, table)
}

/// rule: each of the Swedish Cup's seven preliminary sections is a stage of its own: the next 31 clubs of the pool for
/// even stages, 30 for odd ones (the pool's sections, after the cup's own first 30), taken out of the pool.
///
/// `create_preliminary_stage(stage)` (thiscall, ret 4; the stage a signed byte): the vector (`exe::crt_malloc` of 4 per
/// club; none: the box of line 0x32b of swe_cup.cpp); the first non-empty pool slots (`SWE_CUP_CLUB_POOL`, up to the
/// pool size) cleared into it; the stage (`swe_cup_new_stage` with the stage, the count and the importance bias
/// `cup::IMPORTANCE_BIAS`); the vector and the round table freed; no stage: the box of line 0x347; otherwise
/// `cup::CURRENT_STAGE` = stage. Its first round is not drawn here.
/// Original: `SweCup::create_preliminary_stage` (0x88dda0, swe_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn swe_cup_create_preliminary_stage(this: usize, stage: u32) {
    let this = Cup(this);
    let g = stage as u8 as i8 as i32;
    let n: i16 = if g % 2 == 0 { 0x1f } else { 0x1e };
    let teams = exe::crt_malloc(n as i32 as u32 * 4);
    if teams == 0 {
        return show_error_at(0xa8b4a0, 0x32b);
    }
    covered!("cx03_22 swedish cup preliminary stage");
    let (pool, size) = swe_cup_pool(this);
    let (mut k, mut i): (i16, i16) = (0, 0);
    while k < n && i < size {
        let club = read_usize(pool + i as usize * 4);
        if club != 0 {
            write_usize(teams + k as usize * 4, club);
            k += 1;
            write_usize(pool + i as usize * 4, 0);
        }
        i += 1;
    }
    // the stage goes on as the caller passed it (only its low byte is meaningful; the slot uses the signed byte)
    let (created, table) = swe_cup_new_stage(this, stage, n as i32 as u32, teams, this.importance_bias() as u32);
    exe::crt_free(teams);
    exe::crt_free(table);
    if created == 0 {
        return show_error_at(0xa8b4a0, 0x347);
    }
    this.set_current_stage(g as usize);
}

/// rule: the Swedish Cup moves to its next stage; on reaching stage 7 it builds the main draw.
///
/// `advance_stage` (virtual `comp_vtable::ADVANCE_STAGE`): already at the last stage (`cup::CURRENT_STAGE` ≥
/// `cup::STAGE_COUNT` − 1): the box of line 0x35b; otherwise the stage + 1, and at 7 `swe_cup_create_main_draw_stage`
/// (thiscall, ret 0, through its detour).
/// Original: `SweCup::advance_stage` (0x88dfd0, swe_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_cup_advance_stage(this: usize) {
    let cup = Cup(this);
    let current = cup.current_stage() as i32;
    if current >= cup.stage_count() as i32 - 1 {
        return show_error_at(0xa8b4a0, 0x35b);
    }
    cup.set_current_stage((current + 1) as usize);
    if current + 1 == 7 {
        covered!("cx03_22 swedish cup main draw due");
        let main_draw: unsafe extern "thiscall" fn(usize) = core::mem::transmute(0x88e060usize); // SweCup::create_main_draw_stage
        main_draw(this);
    }
}

/// rule: the Swedish Cup's main draw (stage 7) has the 64 clubs still in: those through (status 1) in the cup's own
/// first section and in each of the seven preliminary sections, in that order; its first round is drawn at once.
///
/// The vector (`exe::crt_malloc`(0x100); none: the box of line 0x380); for the cup itself and stages 0 to 6, each
/// entry of their team tables (`cup::TEAM_TABLE`, `cup::TEAM_COUNT`) with status (+5) 1 goes into it; a 65th: the box of
/// line 0x393 and nothing more (the vector stays allocated). The stage (`swe_cup_new_stage`: stage 7, 64 clubs, the
/// importance 0x14); the round table freed; no stage: the box of line 0x3a8 (the vector stays allocated); otherwise its
/// first round drawn (`exe::cup_draw_round`(stage, 0)) and the vector freed.
/// Original: `SweCup::create_main_draw_stage` (0x88e060, swe_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_cup_create_main_draw_stage(this: usize) {
    let this = Cup(this);
    let teams = exe::crt_malloc(0x100);
    if teams == 0 {
        return show_error_at(0xa8b4a0, 0x380);
    }
    let mut n: i16 = 0;
    for g in -1i8..7 {
        let section = if g == -1 { this } else { Cup(read_usize(this.stages() + g as usize * 4)) };
        let mut i = 0i32;
        while i < section.team_count() as i32 {
            let entry = section.team_table() + i as usize * 6;
            if read_u8(entry + 5) == 1 {
                if n == 0x40 {
                    return show_error_at(0xa8b4a0, 0x393);
                }
                write_usize(teams + n as usize * 4, read_usize(entry));
                n += 1;
            }
            i += 1;
        }
    }
    covered!("cx03_22 swedish cup main draw");
    let (_, table) = swe_cup_new_stage(this, 7, 0x40, teams, 0x14);
    exe::crt_free(table);
    let main_draw = read_usize(this.stages() + 7 * 4);
    if main_draw == 0 {
        return show_error_at(0xa8b4a0, 0x3a8);
    }
    exe::cup_draw_round(main_draw, 0);
    exe::crt_free(teams);
}

/// Comparer for `swe_cup_create_preliminary_stage`: only the original runs (it allocates the stage); the plan: with a
/// stage in its slot, `cup::CURRENT_STAGE` is the stage.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_create_preliminary_stage(this: usize, stage: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_SWE_CUP_CREATE_PRELIMINARY_STAGE)(this, stage);
    let cup = Cup(this);
    let g = stage as u8 as i8 as i32;
    let created = read_usize(cup.stages() + g as usize * 4);
    SCOREBOARD.record(created == 0 || cup.current_stage() as i32 == g, || format!("swe_cup_create_preliminary_stage({:#x}, {}) stage {:#x} current {}", this, g, created, cup.current_stage() as i32));
}

/// Comparer for `swe_cup_advance_stage`: only the original runs (at stage 7 it builds and draws the main draw); the
/// plan: the stage up by one unless it was the last.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_advance_stage(this: usize) {
    let cup = Cup(this);
    let before = cup.current_stage() as i32;
    let last = before >= cup.stage_count() as i32 - 1;
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SWE_CUP_ADVANCE_STAGE)(this);
    let after = cup.current_stage() as i32;
    SCOREBOARD.record(after == if last { before } else { before + 1 }, || format!("swe_cup_advance_stage({:#x}) {} -> {}", this, before, after));
}

/// Comparer for `swe_cup_create_main_draw_stage`: only the original runs (it allocates and draws); the plan: a stage
/// of 64 clubs in slot 7, all of them through (status 1) in the sections before.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_create_main_draw_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SWE_CUP_CREATE_MAIN_DRAW_STAGE)(this);
    let stage = Cup(read_usize(Cup(this).stages() + 7 * 4));
    SCOREBOARD.record(!stage.is_null() && stage.team_count() == 0x40, || format!("swe_cup_create_main_draw_stage({:#x}) stage {:#x}", this, stage.addr()));
}

// ---------- cx03_23: the Swedish Cup's constructor, season turnover and predicted positions (swe_cup.cpp) ----------

/// SweCup::build_club_pool (thiscall, ret 0).
const FN_SWECUP_BUILD_CLUB_POOL: usize = 0x88da20;
/// SweCup::collect_entrants (thiscall, ret 0).
const FN_SWECUP_COLLECT_ENTRANTS: usize = 0x88d5a0;
/// SweCup::create_preliminary_stage (thiscall, ret 4).
const FN_SWECUP_CREATE_PRELIMINARY_STAGE: usize = 0x88dda0;
/// SweCup::rank_teams (thiscall, ret 0).
const FN_SWECUP_RANK_TEAMS: usize = 0x88e420;

/// Calls one of the Swedish Cup's own routines with no argument (thiscall, ret 0), through its detour.
unsafe fn swe_cup_call(this: Cup, f: usize) -> i32 {
    let f: unsafe extern "thiscall" fn(usize) -> i32 = core::mem::transmute(f);
    f(this.addr())
}

/// The seven preliminary stages (`create_preliminary_stage` 0..6; the stage pushed as a dword whose high bytes the
/// original leaves as they were: the routine reads the low byte), then a fresh pool for the predicted positions:
/// the pool freed and cleared, built again (`build_club_pool`), `ranking` run, the pool freed and cleared.
unsafe fn swe_cup_stages_and_ranking(this: Cup, ranking: impl FnOnce()) {
    let stage: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(FN_SWECUP_CREATE_PRELIMINARY_STAGE);
    for g in 0..7u32 {
        stage(this.addr(), g);
    }
    let pool = this.addr() + SWE_CUP_CLUB_POOL;
    exe::crt_free(read_usize(pool));
    write_usize(pool, 0);
    swe_cup_call(this, FN_SWECUP_BUILD_CLUB_POOL);
    ranking();
    exe::crt_free(read_usize(pool));
    write_usize(pool, 0);
}

/// The fixed fields the Swedish Cup's constructor leaves on a new cup, for the comparer.
pub(crate) const SWEDISH_CUP_CONSTRUCTOR_FIELDS: [(usize, u8, u32); 10] = [(cup::PRIZE_FUND, 4, 0xc3500), (cup::STAGE_COUNT, 4, 8), (cup::CURRENT_STAGE, 4, 6),
    (cup::CLUB_SIDES, 1, 1), (cup::STAGE_INDEX, 1, 0xff), (cup::SUBSTITUTES_NAMED, 1, 5), (cup::SUBSTITUTIONS_ALLOWED, 1, 3), (cup::DISCIPLINE_INDEX, 1, 0x1d),
    (cup::CURRENT_ROUND, 1, 0), (SWE_CUP_CLUB_POOL, 4, 0)];

/// The Swedish Cup at career creation (`SweCup(year, record)`): 5 substitutes named and 3 substitutions, discipline rule
/// 0x1d, eight stages (seven preliminary sections and the main draw), a prize fund of 800,000; a new cup builds its
/// pool, its own 30 entrants, its rounds and tie tree, its statistics, the seven preliminary stages and the predicted
/// positions.
///
/// On the Cup base (`exe::new_cup`): the competition record (+4), the vtable 0x970044, the year, `cup::CURRENT_ROUND` =
/// 0, `cup::STAGE_INDEX` 0xff, `cup::CURRENT_STAGE` −1, `cup::STAGE_COUNT` 8, `cup::CLUB_SIDES` 1, 5 substitutes, 3
/// substitutions, `cup::DISCIPLINE_INDEX` 0x1d, `cup::RUN_BY_STAGES` 0 and the pool (`SWE_CUP_CLUB_POOL`) null. If the
/// saved state loads (`exe::cup_load_from_disk`(this, 1) ≠ 0), returns this. Otherwise: the stage vector
/// (`exe::crt_malloc` of 4 per stage; none with no stages); the pool (`build_club_pool`); the entrants
/// (`collect_entrants`; only 0 shows the box of line 0x55 and returns: its −1 for no memory goes on); the prize fund
/// 800,000 and the round table (`build_cup_round_table_by_vtable`); the tie tree (`exe::cup_map_fixture_tree`; 0: the
/// box of line 0x63 and this); the statistics (`create_comp_stats_at_8`; none: the box of line 0x6a and this); the
/// stages and the predicted positions (`swe_cup_stages_and_ranking` with `rank_teams`). Returns this.
/// Original: `SweCup::SweCup` (0x88cbb0, swe_cup.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_swe_cup(this: usize, year: u32, record: usize) -> usize {
    let cup = Cup(this);
    exe::new_cup(this);
    write_usize(this + 4, record);
    write_usize(this, 0x970044); // the Swedish Cup vtable
    cup.set_year(year as i16);
    cup.set_current_round(0);
    cup.set_stage_index(0xff);
    cup.set_current_stage(0xffff_ffff);
    cup.set_stage_count(8);
    cup.set_club_sides(1);
    cup.set_substitutes_named(5);
    cup.set_substitutions_allowed(3);
    cup.set_discipline_index(0x1d);
    cup.set_run_by_stages(0);
    write_usize(this + SWE_CUP_CLUB_POOL, 0);
    if exe::cup_load_from_disk(this, 1) != 0 {
        return this;
    }
    covered!("cx03_23 swedish cup new");
    let stages = cup.stage_count() as i32;
    cup.set_stages(if stages > 0 { exe::crt_malloc(stages as u32 * 4) } else { 0 });
    swe_cup_call(cup, FN_SWECUP_BUILD_CLUB_POOL);
    if swe_cup_call(cup, FN_SWECUP_COLLECT_ENTRANTS) == 0 {
        show_error_at(0xa8b4a0, 0x55);
        return this;
    }
    cup.set_prize_fund(800_000);
    build_cup_round_table_by_vtable(cup);
    if exe::cup_map_fixture_tree(this) == 0 {
        show_error_at(0xa8b4a0, 0x63);
        return this;
    }
    if !create_comp_stats_at_8(this) {
        show_error_at(0xa8b4a0, 0x6a);
        return this;
    }
    swe_cup_stages_and_ranking(cup, || {
        swe_cup_call(cup, FN_SWECUP_RANK_TEAMS);
    });
    this
}

/// rule: at the turnover the Swedish Cup frees last season's teams, rounds and ties, archives its statistics and
/// moves to the next year; then a new pool, the cup's own 30 entrants, the rounds, the tie tree, the seven preliminary
/// stages and the predicted positions. Last season's stage objects are not destroyed (the new stages take their slots:
/// the old ones are lost; `DEFEITOS`).
///
/// `cup::SEASON_CLOSED` = 0; the team table and the round table freed and cleared; each round's tie table freed and
/// cleared, then the array freed and cleared; the season archived (`exe::comp_stats_archive_season_and_reset`(stats, 1),
/// with statistics); the year up by one, `cup::CURRENT_ROUND` and `cup::RUN_BY_STAGES` 0; the pool (`build_club_pool`);
/// the entrants (`collect_entrants`; negative: the box of line 0x1f1 and out), the rules (virtual
/// `comp_vtable::SET_UP_RULES`; negative: 0x1f8), the tie tree (virtual `cup_vtable::MAP_FIXTURE_TREE`; negative:
/// 0x1ff); then `swe_cup_stages_and_ranking` with the virtual `comp_vtable::SET_PREDICTED_POSITIONS`. The original
/// returns what the last call left in eax; the copy returns 0.
/// Original: `SweCup::start_new_season` (0x88d690, swe_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_cup_start_new_season(this: usize) -> u32 {
    let cup = Cup(this);
    cup.set_season_closed(0);
    if cup.team_table() != 0 {
        exe::crt_free(cup.team_table());
        cup.set_team_table(0);
    }
    if cup.round_table() != 0 {
        exe::crt_free(cup.round_table());
        cup.set_round_table(0);
    }
    if cup.tie_tables() != 0 {
        let mut r = 0i32;
        while r < cup.round_count() as i32 {
            let slot = cup.tie_tables() + r as usize * 4;
            if read_usize(slot) != 0 {
                exe::crt_free(read_usize(slot));
                write_usize(slot, 0);
            }
            r += 1;
        }
        exe::crt_free(cup.tie_tables());
        cup.set_tie_tables(0);
    }
    let stats = League(this).comp_stats();
    if stats != 0 {
        exe::comp_stats_archive_season_and_reset(stats, 1);
    }
    cup.set_year(cup.year().wrapping_add(1)); // the next edition
    cup.set_current_round(0);
    cup.set_run_by_stages(0);
    swe_cup_call(cup, FN_SWECUP_BUILD_CLUB_POOL);
    if swe_cup_call(cup, FN_SWECUP_COLLECT_ENTRANTS) < 0 {
        show_error_at(0xa8b4a0, 0x1f1);
        return 0;
    }
    if call_cup_virtual(cup, comp_vtable::SET_UP_RULES) < 0 {
        show_error_at(0xa8b4a0, 0x1f8);
        return 0;
    }
    if call_cup_virtual(cup, cup_vtable::MAP_FIXTURE_TREE) < 0 {
        show_error_at(0xa8b4a0, 0x1ff);
        return 0;
    }
    covered!("cx03_23 swedish cup turnover");
    swe_cup_stages_and_ranking(cup, || {
        call_cup_virtual(cup, comp_vtable::SET_PREDICTED_POSITIONS);
    });
    0
}

/// How many clubs share each predicted place, from the first group of the pool on: 32, 16, 8, 4, 2 and 1 (read from the
/// last byte of the original's table backwards).
pub(crate) const SWEDISH_CUP_PLACE_GROUPS: [u8; 6] = [0x20, 0x10, 8, 4, 2, 1];

/// rule: the Swedish Cup's predicted positions: the pool sorted by reputation (`exe::crt_qsort` with 0x4b07d0); from
/// the pool's second club on, 32 clubs share place 1, the next 16 place 33, then 8 at 49, 4 at 57, 2 at 61 and 1 at 63;
/// every club after them place 63 as well. The pool's first club gets no place (`DEFEITOS`: the count starts at 1).
///
/// Without statistics (+8): the box of line 0x408 and nothing. Each place through Comp_Stats::set_club_final_position
/// (`exe::comp_stats_set_club_final_position`(stats, club, place), thiscall, ret 8; the original pushes the place byte
/// in a dword whose high bytes are stack garbage: the routine reads the byte).
/// Original: `SweCup::rank_teams` (0x88e420, swe_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_cup_rank_teams(this: usize) {
    let cup = Cup(this);
    let stats = League(this).comp_stats();
    if stats == 0 {
        return show_error_at(0xa8b4a0, 0x408);
    }
    covered!("cx03_23 swedish cup predicted positions");
    let (pool, size) = swe_cup_pool(cup);
    exe::crt_qsort(pool, size as i32 as u32, 4, 0x4b07d0usize);
    let mut k: i16 = 1;
    let mut next: u8 = 1;
    let mut place: u8 = 0;
    for &count in SWEDISH_CUP_PLACE_GROUPS.iter() {
        place = next;
        next = next.wrapping_add(count);
        for _ in 0..count {
            exe::comp_stats_set_club_final_position(stats, read_usize(pool + k as usize * 4), place as u32);
            k += 1;
        }
    }
    while k < size {
        exe::comp_stats_set_club_final_position(stats, read_usize(pool + k as usize * 4), place as u32);
        k += 1;
    }
}

/// Comparer for `construct_swe_cup`: only the original runs (it allocates, draws and reads the save file), then the
/// plan is checked (`cup_constructor_plan_mismatch`).
pub(crate) unsafe extern "thiscall" fn compare_construct_swe_cup(this: usize, year: u32, record: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize) -> usize>(IDX_CONSTRUCT_SWE_CUP)(this, year, record);
    let error = cup_constructor_plan_mismatch(this, r, year, record, 0x970044, &SWEDISH_CUP_CONSTRUCTOR_FIELDS, false);
    SCOREBOARD.record(error.is_none(), || format!("construct_swe_cup({:#x}, {}, {:#x}): {}", this, year as u16, record, error.clone().unwrap_or_default()));
    r
}

/// Comparer for `swe_cup_start_new_season`: only the original runs; the plan: the year up by one.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_SWE_CUP_START_NEW_SEASON);
    compare_cup_new_season("swe_cup_start_new_season", Cup(this), || o(this))
}

/// The predicted place of each club of the pool (`comp_stats_club::FINAL_POSITION`; 0 without an entry).
unsafe fn swe_cup_pool_places(this: Cup) -> Vec<u8> {
    let stats = League(this.addr()).comp_stats();
    let (pool, size) = swe_cup_pool(this);
    (0..size.max(0) as usize).map(|i| {
        let club = read_usize(pool + i * 4);
        let e = if club != 0 { exe::comp_stats_find_club_entry(stats, club) } else { 0 };
        if e != 0 { read_u8(e + comp_stats_club::FINAL_POSITION) } else { 0 }
    }).collect()
}

/// Comparer for `swe_cup_rank_teams`: the original first; the pool's order put back, the copy run, and the pool and
/// every pool club's place compared.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_rank_teams(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SWE_CUP_RANK_TEAMS);
    let cup = Cup(this);
    let (pool, size) = swe_cup_pool(cup);
    if League(this).comp_stats() == 0 || pool == 0 || size <= 0 {
        return o(this);
    }
    let n = 4 * size as usize;
    let before = core::slice::from_raw_parts(pool as *const u8, n).to_vec();
    o(this);
    let order = core::slice::from_raw_parts(pool as *const u8, n).to_vec();
    let places = swe_cup_pool_places(cup);
    core::ptr::copy_nonoverlapping(before.as_ptr(), pool as *mut u8, n);
    swe_cup_rank_teams(this);
    let same_order = core::slice::from_raw_parts(pool as *const u8, n) == &order[..];
    let after = swe_cup_pool_places(cup);
    SCOREBOARD.record(same_order && after == places, || format!("swe_cup_rank_teams({:#x}): order {} places {:?} x {:?}", this, same_order, places, after));
}

// ---------- cx03_24: the Swedish Cup's fate news and staff records (swe_cup.cpp) ----------

/// rule: the Swedish Cup news of a club's fate: with a news object, the cup tie result; without one, a club winning
/// (outcome 1) a preliminary section (stages below 7) gets "{club} through to {competition} Third Round." (0xa8b4d4,
/// the competition's short name); otherwise the generic competition news.
///
/// `build_fate_news_text(club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)` (10 dwords, ret 0x28). With `news`:
/// `exe::comp_util_write_cup_tie_result_news`(club_id, a5, a8, outcome, a6, text) (cdecl). Without: stage (a signed
/// byte) below 7 and outcome (a byte) 1, `european_cup_fate_text` with the format 0xa8b4d4,
/// `competition::SHORT_GENDER_NAME` and `competition::SHORT_NAME` of the competition `+4`, the competition linked;
/// anything else Comp::build_fate_news_text (`exe::comp_build_fate_news_text`, thiscall, ret 0x28) with a7 and `news`
/// cleared.
/// Original: `SweCup::build_fate_news_text` (0x88d910, swe_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn swe_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    if news != 0 {
        return exe::comp_util_write_cup_tie_result_news(club_id, a5, a8, outcome, a6, text);
    }
    if (stage as u8 as i8) < 7 && outcome as u8 == 1 {
        covered!("cx03_24 swedish cup through to the third round");
        let comp = Competition(read_usize(this + 4));
        return european_cup_fate_text(text, club_id, 0xa8b4d4, comp.short_gender_name(), comp.addr() + competition::SHORT_NAME, comp.addr());
    }
    exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, a5 as usize, a6, 0, a8, 0, text);
}

/// rule: the Swedish Cup's staff records: in the preliminary sections (stages below 7) a club going out (0xff) or
/// beaten (2) gets the knocked-out record, a club going through (0) the record of the next round, a section winner (1)
/// the record of qualifying for the main draw (round 0x1e, weight 0x5a); the weights from 1 to 80 by round (of 2); in
/// the main draw (stage 7) the winner and the runner-up get the final records.
///
/// `update_staff_records_for_status(club, outcome, stage, _, fixture, final)` (virtual
/// `comp_vtable::UPDATE_STAFF_RECORDS_FOR_STATUS`, ret 0x18); returns 0. Stage (a signed byte) below 7, weight =
/// `scale_by_round`(1, 0x50, the fixture's `round_number()`, 2): 0xff or 2, the knocked-out record
/// (`european_cup_add_knocked_out_record`: `round_prefix()`, `round_name()`, the weight); 0, the qualified record with
/// `round_prefix()` and the code (+7) of the round after the fixture's in `cup::ROUND_TABLE`; 1, the qualified record with
/// 0, 0x1e and 0x5a. Stage 7: 1, the winners record (0x86a800); 2, the runners-up record (0x86b0b0)
/// (`cup_record_final_result`). Anything else: nothing.
/// Original: `SweCup::update_staff_records_for_status` (0x88e2f0, swe_cup.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn swe_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, _a4: u32, game: usize, final_: u32) -> u32 {
    let g = Fixture(game);
    let (d, f) = (outcome as u8, stage as u8 as i8);
    let comp = read_usize(this + 4);
    if f < 7 {
        match d {
            0xff | 2 => {
                let weight = scale_by_round(1, 0x50, g.round_number(), 2);
                european_cup_add_knocked_out_record(club, comp, g.round_prefix() as u16 as u32, g.round_name() as u16 as u32, weight);
            }
            0 => {
                covered!("cx03_24 swedish cup section round won");
                let weight = scale_by_round(1, 0x50, g.round_number(), 2);
                let next = read_u16(Cup(this).round_table() + (g.round_number() as i32 as usize + 1) * cup_round::SIZE + cup_round::ROUND_CODE) as u32;
                european_cup_add_qualified_record(club, comp, g.round_prefix() as u16 as u32, next, weight);
            }
            1 => european_cup_add_qualified_record(club, comp, 0, 0x1e, 0x5a), // through to the main draw
            _ => {}
        }
    } else if f == 7 {
        match d {
            1 => cup_record_final_result(0x86a800, club, g, final_),
            2 => cup_record_final_result(0x86b0b0, club, g, final_),
            _ => {}
        }
    }
    0
}

/// Comparer for `swe_cup_build_fate_news_text`: the paths that only write the text (the tie result 0x4b0b80 and the
/// "through" text) side by side with `compare_text_writer`; the generic competition news only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_SWE_CUP_BUILD_FATE_NEWS_TEXT);
    let text_only = text != 0 && (news != 0 || ((stage as u8 as i8) < 7 && outcome as u8 == 1));
    if !text_only {
        return o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| swe_cup_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t),
        || format!("swe_cup_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, stage as u8 as i8));
}

/// Comparer for `swe_cup_update_staff_records_for_status`: only the original runs (the records go to the history);
/// the plan: it returns 0.
pub(crate) unsafe extern "thiscall" fn compare_swe_cup_update_staff_records_for_status(this: usize, club: usize, outcome: u32, stage: u32, a4: u32, game: usize, final_: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, usize, u32) -> u32>(IDX_SWE_CUP_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, outcome, stage, a4, game, final_);
    SCOREBOARD.record(r == 0, || format!("swe_cup_update_staff_records_for_status({:#x}, {}, {}) returned {}", club, outcome as u8, stage as u8, r));
    r
}

// ---------- cx09_14: the Finnish First Division staff records by outcome, predicted positions and season honours (fin_first.cpp) ----------

/// The fin_first.cpp source path, for the error boxes.
const FIN_FIRST_SOURCE: usize = 0x9c818c;

/// The staff record an outcome of the Finnish First Division adds.
#[derive(Clone, Copy, PartialEq, Debug)]
enum FinFirstRecord {
    None,
    /// Qualified for the play-offs (0x458, 0x82, 0x28).
    Qualified,
    Champions,
    /// Relegation from the given competition record.
    Relegation(usize),
    Promotion,
}

/// What `fin_first_update_staff_records_for_status` does for an outcome: the record first, then the row status (if
/// any), and the value returned.
struct FinFirstStatusPlan {
    record: FinFirstRecord,
    row: usize,
    status: Option<u8>,
    result: i32,
}

/// The club's table row in the North group (this league) or else the South group (stage 0), by League::find_club_row
/// (`exe::league_find_club_row`(league, club, 0)); 0 when in neither.
unsafe fn fin_first_group_row(l: League, club: usize) -> usize {
    let row = exe::league_find_club_row(l, club, 0);
    if row != 0 {
        row
    } else {
        exe::league_find_club_row(read_usize(l.stages()), club, 0)
    }
}

/// The plan of the Finnish First Division status update (no side effects). The stage is a signed byte. Below stage 1
/// (the groups): status 6 is the play-off qualification, 0; any other −1. Stage 1 (the promotion play-off): status 1 is
/// the champions record and the club's group row (if any) status 5; 0. Stage 2 (the relegation play-off): status 2 is
/// the group row (if any) status 3 and relegation; 0. Stage 3 (the play-off against the Veikkausliiga): a club of the
/// Veikkausliiga (its `club::DIVISION` id is [`KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION`]) found in that league's table
/// (scanned row by row; none: 0) stays up with status 1 (row 0xfe) or goes down (relegation from the Veikkausliiga
/// record, row 3), returning the Veikkausliiga id; any other club, in its group row (none: 0), goes up with status 1
/// (promotion weighing 0x32, row 0) or stays (row 0xfe), returning the First Division id
/// ([`KEY_CLUB_COMP_FINNISH_FIRST_DIVISION`]). Other stages, or another status where none is named: 0.
unsafe fn fin_first_status_plan(l: League, club: usize, status: u8, stage: u8) -> FinFirstStatusPlan {
    let plan = |record: FinFirstRecord, row: usize, status: Option<u8>, result: i32| FinFirstStatusPlan { record, row, status, result };
    let nothing = plan(FinFirstRecord::None, 0, None, 0);
    match stage as i8 {
        s if s < 1 => {
            if status == 6 {
                plan(FinFirstRecord::Qualified, 0, None, 0)
            } else {
                plan(FinFirstRecord::None, 0, None, -1)
            }
        }
        1 if status == 1 => {
            let row = fin_first_group_row(l, club);
            plan(FinFirstRecord::Champions, row, (row != 0).then_some(5), 0)
        }
        2 if status == 2 => {
            let row = fin_first_group_row(l, club);
            plan(FinFirstRecord::Relegation(l.competition().addr()), row, (row != 0).then_some(3), 0)
        }
        3 => {
            let premier_id = read_i32(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION);
            if read_i32(Club(club).division().addr()) == premier_id {
                let premier = League(comp_object_of_key(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION));
                let Some(k) = (0..premier.club_count() as i32).find(|&k| LeagueTableRow(premier.table() + k as usize * league_table_row::SIZE).club() as usize == club) else {
                    return nothing;
                };
                let row = premier.table() + k as usize * league_table_row::SIZE;
                if status == 1 {
                    plan(FinFirstRecord::None, row, Some(0xfe), premier_id)
                } else {
                    let record = read_usize(G_CLUB_COMP_TABLE) + premier_id as usize * 0x6b; // the Veikkausliiga competition record
                    plan(FinFirstRecord::Relegation(record), row, Some(3), premier_id)
                }
            } else {
                let row = fin_first_group_row(l, club);
                if row == 0 {
                    return nothing;
                }
                let id = read_i32(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION);
                if status == 1 {
                    plan(FinFirstRecord::Promotion, row, Some(0), id)
                } else {
                    plan(FinFirstRecord::None, row, Some(0xfe), id)
                }
            }
        }
        _ => nothing,
    }
}

/// Updates the staff records by a club's outcome in the Finnish First Division (`fin_first_status_plan`): the record on
/// the Staff_Records object (`G_STAFF_RECORDS`) first, with this competition unless named, then the row status.
/// Returns the plan's value.
/// Original: `FinFirst::update_staff_records_for_status` (0x594810, fin_first.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn fin_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> i32 {
    let l = League(this);
    let p = fin_first_status_plan(l, club, status as u8, stage as u8);
    let (records, comp) = (read_usize(G_STAFF_RECORDS), l.competition().addr());
    match p.record {
        FinFirstRecord::None => {}
        FinFirstRecord::Qualified => {
            covered!("cx09_14 finnish play-off place");
            exe::staff_records_add_qualified_for_round_record(records, club, comp, 0x458, 0x82, 0x28);
        }
        FinFirstRecord::Champions => exe::staff_records_add_league_champions_record(records, club, comp),
        FinFirstRecord::Relegation(from) => exe::staff_records_add_relegation_record(records, club, from),
        FinFirstRecord::Promotion => {
            covered!("cx09_14 finnish promotion to the veikkausliiga");
            exe::staff_records_add_promotion_record(records, club, comp, 0x32);
        }
    }
    if let Some(s) = p.status {
        LeagueTableRow(p.row).set_status(s);
    }
    p.result
}

/// Gives the Finnish First Division clubs their predicted positions: a list of 10 (malloc of 0x28; without statistics
/// `league::COMP_STATS` the fin_first.cpp box of line 0x593, without memory the box of line 0x59b), then
/// `two_group_predicted_positions` with each group's own club count and 2k + 1, stored through
/// Comp_Stats::set_club_final_position (`exe::comp_stats_set_club_final_position`); the list freed.
/// Original: `FinFirst::set_predicted_positions` (0x594ff0, fin_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_first_set_predicted_positions(this: usize) {
    let l = League(this);
    if l.comp_stats() == 0 {
        return show_error_at(FIN_FIRST_SOURCE, 0x593);
    }
    let list = exe::crt_malloc(0x28);
    if list == 0 {
        return show_error_at(FIN_FIRST_SOURCE, 0x59b);
    }
    covered!("cx09_14 finnish predicted positions");
    two_group_predicted_positions(l, list, true, 2, |club, position| {
        exe::comp_stats_set_club_final_position(l.comp_stats(), club, position as u32);
    });
    exe::crt_free(list);
}

/// Records the Finnish First Division's season honours through its second stage (the promotion play-off, stage 1): that
/// stage's virtual `comp_vtable::RECORD_SEASON_HONOURS` (a tail jump in the original), whose value is returned.
/// Original: `FinFirst::record_season_honours` (0x595160, fin_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_first_record_season_honours(this: usize) -> usize {
    covered!("cx09_14 finnish season honours");
    let stage = read_usize(League(this).stages() + 4);
    let honours: unsafe extern "thiscall" fn(usize) -> usize = core::mem::transmute(read_usize(read_usize(stage) + comp_vtable::RECORD_SEASON_HONOURS));
    honours(stage)
}

/// Comparer for `fin_first_update_staff_records_for_status`: only the original (it adds the records); the copy's plan,
/// made before, must give the same return and the same row status.
pub(crate) unsafe extern "thiscall" fn compare_fin_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> i32 {
    let p = fin_first_status_plan(League(this), club, status as u8, stage as u8);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> i32>(IDX_FIN_FIRST_UPDATE_STAFF_RECORDS_FOR_STATUS)(this, club, status, stage, a4, a5, a6);
    let row_ok = p.status.map_or(true, |s| LeagueTableRow(p.row).status() == s);
    SCOREBOARD.record(r == p.result && row_ok, || format!("fin_first_update_staff_records_for_status({:#x}, {:#x}, status {}, stage {:#x}): original {} copy {} {:?} row {:#x} status {:?}", this, club, status as u8, stage as u8, r, p.result, p.record, p.row, p.status));
    r
}

/// Comparer for `fin_first_set_predicted_positions`: only the original (it writes the statistics); afterwards each club's
/// `comp_stats_club::FINAL_POSITION` must be the copy's (its sort on a local list).
pub(crate) unsafe extern "thiscall" fn compare_fin_first_set_predicted_positions(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FIN_FIRST_SET_PREDICTED_POSITIONS)(this);
    let l = League(this);
    if l.comp_stats() == 0 {
        return;
    }
    let most = l.club_count().max(League(read_usize(l.stages())).club_count()).max(0) as usize;
    let mut list = vec![0usize; most];
    let mut plan = Vec::new();
    two_group_predicted_positions(l, list.as_mut_ptr() as usize, true, 2, |c, p| plan.push((c, p)));
    let wrong: Vec<(usize, u8, u8)> = plan.iter().filter_map(|&(c, p)| {
        let e = exe::comp_stats_find_club_entry(l.comp_stats(), c);
        let got = if e != 0 { read_u8(e + comp_stats_club::FINAL_POSITION) } else { 0 };
        (got != p).then_some((c, p, got))
    }).collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("fin_first_set_predicted_positions({:#x}): (club, copy, original) {:x?}", this, wrong));
}

/// Comparer for `fin_first_record_season_honours`: only the original (it writes the history).
pub(crate) unsafe extern "thiscall" fn compare_fin_first_record_season_honours(this: usize) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_FIN_FIRST_RECORD_SEASON_HONOURS)(this)
}

// ---------- cx09_20: the Finnish First Division south group and the play-off against the Veikkausliiga (fin_first.cpp) ----------

/// Builds the Finnish First Division south group (`create_second_group_stage`): the clubs whose reserve division is
/// the South group ([`KEY_CLUB_COMP_FINNISH_FIRST_DIVISION_SOUTH`]), three legs, with the fin_first.cpp boxes of lines
/// 0x52f, 0x540, 0x54d and 0x558.
/// Original: `FinFirst::create_south_group_stage` (0x594cd0, fin_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_first_create_south_group_stage(this: usize) {
    if create_second_group_stage(League(this), KEY_CLUB_COMP_FINNISH_FIRST_DIVISION_SOUTH, 3, FIN_FIRST_SOURCE, [0x52f, 0x540, 0x54d, 0x558]) {
        covered!("cx09_20 finnish south group");
    }
}

/// The pair of the Finnish play-off against the Veikkausliiga, written into `pair` (two slots): the first entry of the
/// promotion play-off (stage 1, a cup stage) whose `cup_team_entry::STATUS` is 2, among its team count (+0x3e), and the
/// first Veikkausliiga ([`KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION`]) table row with `league_table_row::STATUS` 2. A slot
/// with nobody found is left as it was (the original's fresh malloc, uninitialised: a defect).
unsafe fn fin_first_premier_playoff_pair(l: League, pair: usize) {
    let stage = read_usize(l.stages() + 4);
    let teams = Cup(stage).team_table();
    let count = read_i16(stage + 0x3e) as i32; // the stage's team count
    if let Some(k) = (0..count).find(|&k| read_u8(teams + 6 * k as usize + cup_team_entry::STATUS) == 2) {
        write_usize(pair, read_usize(teams + 6 * k as usize + cup_team_entry::CLUB));
    }
    let premier = League(comp_by_global(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION));
    if let Some(k) = (0..premier.club_count() as i32).find(|&k| LeagueTableRow(premier.table() + k as usize * league_table_row::SIZE).status() == 2) {
        write_usize(pair + 4, LeagueTableRow(premier.table() + k as usize * league_table_row::SIZE).club() as usize);
    }
}

/// Builds the Finnish play-off against the Veikkausliiga (stage 3): a pair (malloc of 8; none: the fin_first.cpp box of
/// line 0x3bb) with the First Division's play-off winner and the Veikkausliiga's play-off club
/// (`fin_first_premier_playoff_pair`); the round table through virtual `comp_vtable::CREATE_SCHEDULE` (3, &rounds,
/// &extra, 0) and a Cup_Stage (`exe::crt_operator_new`(0xb2); 0x522e00: this league, 2 clubs, the pair, the rounds,
/// the competition, the table, the year, stage 3, 1, the extra, 0x14, 0, 0, 0, no seeds) into stage slot 3. Without a
/// stage: the box of line 0x3e0 (the table and the pair are not freed). With one: the table and the pair freed and
/// `league::CURRENT_STAGE` = 3 (no Cup::set_up_round here, unlike the other play-offs).
/// Original: `FinFirst::create_premier_play_off_stage` (0x594610, fin_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_first_create_premier_play_off_stage(this: usize) {
    let l = League(this);
    let pair = exe::crt_malloc(8);
    if pair == 0 {
        return show_error_at(FIN_FIRST_SOURCE, 0x3bb);
    }
    fin_first_premier_playoff_pair(l, pair);
    let schedule: unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, u32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let (mut rounds, mut extra) = (0i16, 0i16);
    let table = schedule(this, 3, &mut rounds, &mut extra, 0);
    let p = exe::crt_operator_new(0xb2);
    let stage = if p != 0 {
        let construct: BelThirdCupStageCtor = core::mem::transmute(FN_CUP_STAGE_CUP_STAGE);
        construct(p, this, 2, pair, rounds as u16 as u32, l.competition().addr(), table, l.year() as u16 as u32, 3, 1, extra as u16 as u32, 0x14, 0, 0, 0, 0)
    } else {
        0
    };
    write_usize(l.stages() + 4 * 3, stage);
    if stage == 0 {
        return show_error_at(FIN_FIRST_SOURCE, 0x3e0);
    }
    covered!("cx09_20 finnish play-off against the veikkausliiga");
    exe::crt_free(table);
    exe::crt_free(pair);
    l.set_current_stage(3);
}

/// Comparer for `fin_first_create_south_group_stage`: only the original (it builds the stage); afterwards stage 0 must
/// exist and be the current one.
pub(crate) unsafe extern "thiscall" fn compare_fin_first_create_south_group_stage(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FIN_FIRST_CREATE_SOUTH_GROUP_STAGE)(this);
    let l = League(this);
    let s = read_usize(l.stages());
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == 0, || format!("fin_first_create_south_group_stage({:#x}): stage {:#x}, current {}", this, s, l.current_stage() as i32));
}

/// Comparer for `fin_first_create_premier_play_off_stage`: the copy's pair is worked out before; only the original runs
/// (it builds the stage); afterwards stage 3 must exist, be the current one and hold the copy's pair (its team table's
/// first two clubs, in either order).
pub(crate) unsafe extern "thiscall" fn compare_fin_first_create_premier_play_off_stage(this: usize) {
    let l = League(this);
    let mut pair = [0usize; 2];
    fin_first_premier_playoff_pair(l, pair.as_mut_ptr() as usize);
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FIN_FIRST_CREATE_PREMIER_PLAY_OFF_STAGE)(this);
    let s = read_usize(l.stages() + 4 * 3);
    let got = if s != 0 { [read_usize(Cup(s).team_table()), read_usize(Cup(s).team_table() + 6)] } else { [0, 0] };
    let (mut a, mut b) = (got, pair);
    a.sort();
    b.sort();
    SCOREBOARD.record(s != 0 && l.current_stage() as i32 == 3 && a == b, || format!("fin_first_create_premier_play_off_stage({:#x}): stage {:#x}, current {}, teams {:x?} copy {:x?}", this, s, l.current_stage() as i32, got, pair));
}

// ---------- cx12_13: the Norwegian Premier and First Division schedules (nor_prm.cpp, nor_first.cpp) ----------

/// A round of a Norwegian league table: day, month (0 = January), years to add, weekday (−1 none), code, and the match
/// slots written (slot index, a, b, c), in the original's order (a slot may be written twice).
pub(crate) type NorwayRound = (i8, i8, i8, i8, i8, &'static [(i8, i8, i8, i8)]);

/// Writes `rounds` from round `*k` on (`exe::league_round_set_date` with value 0, then each slot with
/// `exe::league_round_set_match_slot`, value 0), moving `*k` on.
unsafe fn write_norway_rounds(t: usize, year: u32, k: &mut i32, rounds: &[NorwayRound]) {
    for &(day, month, years, weekday, code, slots) in rounds {
        exe::league_round_set_date(t, *k, day as i32, month as i32, years as i32, weekday as i32, code as i32, year, 0);
        for &(j, a, b, c) in slots {
            exe::league_round_set_match_slot(t, *k, j as i32, a as i32, b as i32, c as i32, 0);
        }
        *k += 1;
    }
}

/// Picks between two pairs of rounds by the calendar: the dates `first` and `second` of the league's year (day, month,
/// weekday; Date::Date `exe::date_date_549f70`, which moves a date to the weekday when one is given) and, when `second`
/// falls less than two days after `first` (Date::days_since `exe::date_days_since`), `near`, otherwise `far`.
unsafe fn write_norway_choice(t: usize, year: u32, k: &mut i32, first: (u32, u32, i32), second: (u32, u32, i32), near: &[NorwayRound], far: &[NorwayRound]) {
    let (mut a, mut b) = ([0u16; 4], [0u16; 4]);
    exe::date_date_549f70(&mut a, first.0, first.1, year, first.2 as u32);
    exe::date_date_549f70(&mut b, second.0, second.1, year, second.2 as u32);
    let days = exe::date_days_since(b.as_ptr() as usize, a[0] as u32 | (a[1] as u32) << 16, a[2] as u32 | (a[3] as u32) << 16);
    write_norway_rounds(t, year, k, if days < 2 { near } else { far });
}

/// The rounds of a Norwegian league season (`start`, the two spring choices (late April, mid-May), the rounds of
/// early May between them, and `end`) into a fresh table of `n` rounds. `*out` (when given) = 1, `*rounds` = n,
/// `*extra` = 0; out of memory, the error box at `row` of `file` and 0. Returns the table and the rounds written.
unsafe fn norway_league_schedule(this: League, n: i16, rounds: *mut i16, extra: *mut i16, out: *mut i32, start: &[NorwayRound], end: &[NorwayRound], file: usize, row: u32) -> (usize, i32) {
    if !out.is_null() {
        *out = 1;
    }
    *rounds = n;
    *extra = 0;
    let t = exe::crt_malloc(n as u32 * 0x41);
    if t == 0 {
        show_error_at(file, row);
        return (0, 0);
    }
    let year = this.year() as u16 as u32;
    let mut k = 0;
    write_norway_rounds(t, year, &mut k, start);
    write_norway_choice(t, year, &mut k, (30, 3, -1), (3, 4, 6), &NORWAY_LATE_APRIL_NEAR, &NORWAY_LATE_APRIL_FAR); // cx12_13: 30 April or 3 May
    write_norway_rounds(t, year, &mut k, &NORWAY_EARLY_MAY);
    write_norway_choice(t, year, &mut k, (13, 4, 2), (16, 4, -1), &NORWAY_MID_MAY_NEAR, &NORWAY_MID_MAY_FAR);
    write_norway_rounds(t, year, &mut k, end);
    (t, k)
}

/// The Norwegian Premier Division schedule: only stage −1 (the byte; otherwise 0 with nothing written), 26 rounds from
/// April to October, with one set of dates in even years and another in odd ones (the signed year's remainder by 2).
///
/// Defect of the original: in odd years round 0's first match slot is written twice, the fixed match (5, 1, 1) and then
/// the terminator over it, so that round keeps no fixed match.
/// Original: `NorPrm::create_schedule` (0x7917c0, nor_prm.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn nor_prm_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    if stage as u8 != 0xff {
        return 0;
    }
    let this = League(this);
    let odd = this.year() as i32 % 2 != 0;
    let (start, end): (&[NorwayRound], &[NorwayRound]) = if odd {
        (&NORWEGIAN_PREMIER_ODD_START, &NORWEGIAN_PREMIER_ODD_END)
    } else {
        (&NORWEGIAN_PREMIER_EVEN_START, &NORWEGIAN_PREMIER_EVEN_END) // cx12_13: the even years
    };
    covered!("cx12_13 norwegian premier schedule");
    norway_league_schedule(this, 0x1a, rounds, extra, out, start, end, 0xa6977c, 0xa0).0
}

/// The Norwegian First Division play-off against a Premier Division club: drawn on 19 October, one
/// two-legged tie from 25 October (weekday 6), seven days apart.
pub(crate) const NORWEGIAN_PLAY_OFF: EngCcCupCupRound = cql10r((0x13, 9, 0, 0), (0x19, 9, 0, 6, 1, 0), 0xa0, (0, 0, 3), 5, (2, 1, 2, 0), (0, 2, 7), (0, 0, 0));

/// The Norwegian First Division schedule. Stage −1: 30 rounds when 16 clubs have the First Division as their
/// `club::DIVISION` (all the clubs of the database, `G_CLUB_COUNT`, counted), otherwise 26, from 19 April to 4 October;
/// past the rounds, a count different from the rounds written shows the box at line 0x211 (never with these tables).
/// Stage 0: the play-off (`*out` (when given) = 0, `*rounds` = 1, `*extra` = 0, a cup round table of 0x68 bytes with
/// `NORWEGIAN_PLAY_OFF`; out of memory the box at line 0x224 and 0). Other stages: 0.
///
/// Defect of the original: with 16 clubs, 17 June is written for two rounds in a row.
/// Original: `NorFirst::create_schedule` (0x790040, nor_first.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn nor_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let this = League(this);
    match stage as u8 {
        0xff => {
            let first = read_u32(KEY_CLUB_COMP_NORWEGIAN_FIRST_DIVISION);
            let mut clubs = 0i16;
            for k in 0..read_i32(G_CLUB_COUNT).max(0) as isize {
                let division = club_at(k).division().addr();
                if division != 0 && read_u32(division) == first {
                    clubs = clubs.wrapping_add(1);
                }
            }
            let (n, end): (i16, &[NorwayRound]) = if clubs == 0x10 { (0x1e, &NORWEGIAN_FIRST_END_16) } else { (0x1a, &NORWEGIAN_FIRST_END_14) }; // cx12_13: 16 clubs, 30 rounds
            let (t, written) = norway_league_schedule(this, n, rounds, extra, out, &NORWEGIAN_FIRST_START, end, 0xa69740, 0xc1);
            if t != 0 && written as i16 != n {
                show_error_at(0xa69740, 0x211);
            }
            covered!("cx12_13 norwegian first schedule");
            t
        }
        0 => {
            if !out.is_null() {
                *out = 0;
            }
            *rounds = 1;
            *extra = 0;
            let t = exe::crt_malloc(0x68);
            if t == 0 {
                show_error_at(0xa69740, 0x224);
                return 0;
            }
            covered!("cx12_13 norwegian play-off round");
            eng_cc_cup_write_cup_round(t, 0, &NORWEGIAN_PLAY_OFF, this.year() as i32 as u32);
            t
        }
        _ => 0,
    }
}

/// Comparer for `nor_prm_create_schedule`: side by side over the outputs and the written table (`compare_c1_schedule`).
pub(crate) unsafe extern "thiscall" fn compare_nor_prm_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_NOR_PRM_CREATE_SCHEDULE);
    compare_c1_schedule("nor_prm_create_schedule", stage, rounds, extra, out, || o(this, stage, rounds, extra, out), |r, e, l| nor_prm_create_schedule(this, stage, r, e, l))
}

/// Comparer for `nor_first_create_schedule`: the same.
pub(crate) unsafe extern "thiscall" fn compare_nor_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, out: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_NOR_FIRST_CREATE_SCHEDULE);
    compare_c1_schedule("nor_first_create_schedule", stage, rounds, extra, out, || o(this, stage, rounds, extra, out), |r, e, l| nor_first_create_schedule(this, stage, r, e, l))
}

/// The two rounds when 3 May (moved to weekday 6) falls less than two days after 30 April: 26 April and 30 April (midweek).
pub(crate) const NORWAY_LATE_APRIL_NEAR: [NorwayRound; 2] = [
    (26, 3, 0, 6, 1, &[(0, -1, -1, -1)]), // 26 apr
    (30, 3, 0, -1, 2, &[(0, -1, -1, -1)]), // 30 apr
];

/// Otherwise: 30 April (midweek) and 3 May.
pub(crate) const NORWAY_LATE_APRIL_FAR: [NorwayRound; 2] = [
    (30, 3, 0, -1, 2, &[(0, -1, -1, -1)]), // 30 apr
    (3, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 3 may
];

/// The two rounds between the choices: 6 May (midweek) and 10 May.
pub(crate) const NORWAY_EARLY_MAY: [NorwayRound; 2] = [
    (6, 4, 0, 2, 2, &[(0, -1, -1, -1)]), // 6 may
    (10, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 10 may
];

/// The two rounds when 16 May falls less than two days after 13 May (moved to weekday 2): 16 May and 20 May (midweek).
pub(crate) const NORWAY_MID_MAY_NEAR: [NorwayRound; 2] = [
    (16, 4, 0, -1, 1, &[(0, -1, -1, -1)]), // 16 may
    (20, 4, 0, 2, 2, &[(0, -1, -1, -1)]), // 20 may
];

/// Otherwise: 13 May (midweek) and 16 May.
pub(crate) const NORWAY_MID_MAY_FAR: [NorwayRound; 2] = [
    (13, 4, 0, 2, 2, &[(0, -1, -1, -1)]), // 13 may
    (16, 4, 0, -1, 1, &[(0, -1, -1, -1)]), // 16 may
];

/// The Norwegian Premier Division's first rounds in odd years.
pub(crate) const NORWEGIAN_PREMIER_ODD_START: [NorwayRound; 2] = [
    (12, 3, 0, 6, 1, &[(0, 5, 1, 1), (0, -1, -1, -1)]), // 12 apr
    (19, 3, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 19 apr
];

/// The Norwegian Premier Division's rounds after mid-May in odd years.
pub(crate) const NORWEGIAN_PREMIER_ODD_END: [NorwayRound; 18] = [
    (24, 4, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 24 may
    (31, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 31 may
    (14, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 14 jun
    (17, 5, 0, 2, 2, &[(0, -1, -1, -1)]), // 17 jun
    (21, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 21 jun
    (28, 5, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 28 jun
    (5, 6, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 5 jul
    (12, 6, 0, 6, 1, &[(0, -1, -1, -1)]), // 12 jul
    (26, 6, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 26 jul
    (2, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 2 aug
    (9, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 9 aug
    (23, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 23 aug
    (30, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 30 aug
    (13, 8, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 13 sep
    (20, 8, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 20 sep
    (27, 8, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 27 sep
    (4, 9, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 4 oct
    (18, 9, 0, 6, 1, &[(0, -1, -1, -1)]), // 18 oct
];

/// The Norwegian Premier Division's first rounds in even years.
pub(crate) const NORWEGIAN_PREMIER_EVEN_START: [NorwayRound; 5] = [
    (5, 3, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 5 apr
    (8, 3, 0, 2, 2, &[(0, -1, -1, -1)]), // 8 apr
    (12, 3, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 12 apr
    (15, 3, 0, 2, 2, &[(0, -1, -1, -1)]), // 15 apr
    (19, 3, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 19 apr
];

/// The Norwegian Premier Division's rounds after mid-May in even years.
pub(crate) const NORWEGIAN_PREMIER_EVEN_END: [NorwayRound; 15] = [
    (24, 4, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 24 may
    (31, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 31 may
    (26, 6, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 26 jul
    (29, 6, 0, 2, 2, &[(0, -1, -1, -1)]), // 29 jul
    (2, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 2 aug
    (5, 7, 0, 2, 2, &[(0, -1, -1, -1)]), // 5 aug
    (9, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 9 aug
    (23, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 23 aug
    (30, 7, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 30 aug
    (13, 8, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 13 sep
    (20, 8, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 20 sep
    (27, 8, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 27 sep
    (30, 8, 0, 2, 2, &[(0, -1, -1, -1)]), // 30 sep
    (4, 9, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 4 oct
    (18, 9, 0, 6, 1, &[(0, 5, 1, 1), (1, -1, -1, -1)]), // 18 oct
];

/// The Norwegian First Division's first round, 19 April.
pub(crate) const NORWEGIAN_FIRST_START: [NorwayRound; 1] = [
    (19, 3, 0, 6, 1, &[(0, -1, -1, -1)]), // 19 apr
];

/// The Norwegian First Division's rounds after mid-May with 14 clubs (26 rounds in all).
pub(crate) const NORWEGIAN_FIRST_END_14: [NorwayRound; 19] = [
    (24, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 24 may
    (27, 4, 0, 2, 2, &[(0, -1, -1, -1)]), // 27 may
    (31, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 31 may
    (14, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 14 jun
    (17, 5, 0, 2, 2, &[(0, -1, -1, -1)]), // 17 jun
    (21, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 21 jun
    (28, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 28 jun
    (5, 6, 0, 6, 1, &[(0, -1, -1, -1)]), // 5 jul
    (12, 6, 0, 6, 1, &[(0, -1, -1, -1)]), // 12 jul
    (26, 6, 0, 6, 1, &[(0, -1, -1, -1)]), // 26 jul
    (2, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 2 aug
    (5, 7, 0, 2, 2, &[(0, -1, -1, -1)]), // 5 aug
    (9, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 9 aug
    (23, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 23 aug
    (30, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 30 aug
    (13, 8, 0, 6, 1, &[(0, -1, -1, -1)]), // 13 sep
    (20, 8, 0, 6, 1, &[(0, -1, -1, -1)]), // 20 sep
    (27, 8, 0, 6, 1, &[(0, -1, -1, -1)]), // 27 sep
    (4, 9, 0, 6, 1, &[(0, -1, -1, -1)]), // 4 oct
];

/// The Norwegian First Division's rounds after mid-May with 16 clubs (30 rounds in all; 17 June twice).
pub(crate) const NORWEGIAN_FIRST_END_16: [NorwayRound; 23] = [
    (24, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 24 may
    (27, 4, 0, 2, 2, &[(0, -1, -1, -1)]), // 27 may
    (31, 4, 0, 6, 1, &[(0, -1, -1, -1)]), // 31 may
    (7, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 7 jun
    (14, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 14 jun
    (17, 5, 0, 2, 2, &[(0, -1, -1, -1)]), // 17 jun
    (17, 5, 0, 2, 2, &[(0, -1, -1, -1)]), // 17 jun
    (21, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 21 jun
    (28, 5, 0, 6, 1, &[(0, -1, -1, -1)]), // 28 jun
    (5, 6, 0, 6, 1, &[(0, -1, -1, -1)]), // 5 jul
    (12, 6, 0, 6, 1, &[(0, -1, -1, -1)]), // 12 jul
    (26, 6, 0, 6, 1, &[(0, -1, -1, -1)]), // 26 jul
    (29, 6, 0, 2, 2, &[(0, -1, -1, -1)]), // 29 jul
    (2, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 2 aug
    (5, 7, 0, 2, 2, &[(0, -1, -1, -1)]), // 5 aug
    (9, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 9 aug
    (16, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 16 aug
    (23, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 23 aug
    (30, 7, 0, 6, 1, &[(0, -1, -1, -1)]), // 30 aug
    (13, 8, 0, 6, 1, &[(0, -1, -1, -1)]), // 13 sep
    (20, 8, 0, 6, 1, &[(0, -1, -1, -1)]), // 20 sep
    (27, 8, 0, 6, 1, &[(0, -1, -1, -1)]), // 27 sep
    (4, 9, 0, 6, 1, &[(0, -1, -1, -1)]), // 4 oct
];

// ---------- cx14_8: the Superettan's staff records, fate news text and progress codes (swe_first.cpp) ----------

/// The Superettan and its promotion play-off against the Allsvenskan (`play_off_record_plan`): the play-off clubs of
/// the Allsvenskan in its own table, the winner's status 1 and the season's play-off place with 0, 0xa0, 0x28.
pub(crate) const SWEDISH_FIRST_PLAY_OFF: PlayOffDivision = PlayOffDivision {
    own_key: KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION,
    upper_key: KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION,
    upper_stage: None,
    winner: 1, // cx14_8: the play-off winner's status
    qualified: (0, 0xa0, 0x28),
};

/// Updates the staff records by a club's status in the Superettan and its play-off (stage 0): the season (stage 0xff)
/// and the play-off by `play_off_update_staff_records` with `SWEDISH_FIRST_PLAY_OFF` (in the play-off the result is
/// the value of the club's own key); any other stage nothing and 0. The last three arguments are not read.
/// Original: `SweFirst::update_staff_records_for_status` (0x88f600, swe_first.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn swe_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, _a4: u32, _a5: u32, _a6: u32) -> u32 {
    if stage as u8 != 0xff && stage as u8 != 0 {
        return 0;
    }
    covered!("cx14_8 superettan records");
    play_off_update_staff_records(this, club, status, stage, &SWEDISH_FIRST_PLAY_OFF)
}

/// Comparer for `swe_first_update_staff_records_for_status` (`compare_play_off_staff_records`; other stages only the
/// original, which must return 0).
pub(crate) unsafe extern "thiscall" fn compare_swe_first_update_staff_records_for_status(this: usize, club: usize, status: u32, stage: u32, a4: u32, a5: u32, a6: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32, u32) -> u32>(IDX_SWE_FIRST_UPDATE_STAFF_RECORDS_FOR_STATUS);
    if stage as u8 != 0xff && stage as u8 != 0 {
        let r = o(this, club, status, stage, a4, a5, a6);
        SCOREBOARD.record(r == 0, || format!("swe_first_update_staff_records_for_status({:#x}, stage {}) returned {}", this, stage as u8, r));
        return r;
    }
    compare_play_off_staff_records("swe_first_update_staff_records_for_status", this, club, status, stage, &SWEDISH_FIRST_PLAY_OFF, || o(this, club, status, stage, a4, a5, a6))
}

/// The fate news text of a Superettan club. With a news item, the common text (`exe::comp_build_fate_news_text`, a7 =
/// 0, the rest as they came). Without one (the common texts below pass the news item 0 and a7 = 0):
/// - play-off (stage 0): outcome 1 gives 0x987594 "{club} avoid relegation" for an Allsvenskan club (`a7`, its
///   division, is [`KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION`]) and 0x989c18 "{club} win promotion" for the others; any
///   other outcome 0x987564 "{club} relegated" for an Allsvenskan club and the common text (stage 0) for the others;
/// - stage 1: outcome 1 "{club} avoid relegation", outcome 0xff or 2 "{club} relegated", others the common text
///   (stage 1);
/// - other stages: the common text.
/// The club texts by `play_off_club_text`.
/// Original: `SweFirst::build_fate_news_text` (0x88f7f0, swe_first.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn swe_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let common = |stage: u32, news: u32| exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, a5 as usize, a6, 0, a8, news, text);
    if news != 0 {
        return common(stage, news);
    }
    let premier = a7 == read_u32(KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION);
    match stage as u8 {
        0 => {
            covered!("cx14_8 superettan play-off text");
            if outcome as u8 == 1 {
                play_off_club_text(club_id, if premier { 0x987594 } else { 0x989c18 }, text); // cx14_8: avoid relegation / win promotion
            } else if premier {
                play_off_club_text(club_id, 0x987564, text); // "relegated"
            } else {
                common(0, 0);
            }
        }
        1 => match outcome as u8 {
            1 => play_off_club_text(club_id, 0x987594, text),
            0xff | 2 => play_off_club_text(club_id, 0x987564, text),
            _ => common(1, 0),
        },
        _ => common(stage, 0),
    }
}

/// Comparer for `swe_first_build_fate_news_text`: the club texts side by side with `compare_text_writer`; the common
/// text only the original (it writes the Text once).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_swe_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_SWE_FIRST_BUILD_FATE_NEWS_TEXT);
    let premier = a7 == read_u32(KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION);
    let own = news == 0 && match stage as u8 {
        0 => outcome as u8 == 1 || premier,
        1 => matches!(outcome as u8, 1 | 2 | 0xff),
        _ => false,
    };
    if !own || text == 0 {
        return o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text);
    }
    compare_text_writer(text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| swe_first_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t),
        || format!("swe_first_build_fate_news_text(club {}, outcome {}, stage {}, premier {})", club_id, outcome as u8, stage as u8 as i8, premier));
}

/// Stores a Superettan club's progress codes in the competition statistics (`exe::comp_stats_find_club_entry`, not
/// checked):
/// - league (stage 0xff): a best code 3 becomes 1, the rest as they came;
/// - play-off (stage 0), a Superettan club (its division's id is not the Allsvenskan's): 2 × code − 1 each (bytes);
/// - play-off, an Allsvenskan club: its entry in the Allsvenskan's statistics (`G_COMP_OBJECT_TABLE` by the id of
///   [`KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION`]) gets the best and worst codes 1 → 10 and 2 → 13 and the current code
///   1 → 10 and 2 → 13, then all three codes as they came over them (a defect of the original: the mapped codes are
///   overwritten at once); the Superettan entry is not written;
/// - other stages: the codes as they came.
/// The club's division is read without a null check (as the original).
/// Original: `SweFirst::set_club_progress` (0x88fa10, swe_first.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn swe_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let entry = exe::comp_stats_find_club_entry(League(this).comp_stats(), club);
    let (c, b, w) = (current as u8, best as u8, worst as u8);
    match stage as u8 {
        0xff => write_progress_codes(entry, c, if b == 3 { 1 } else { b }, w),
        0 if read_usize(read_usize(club + club::DIVISION)) == read_usize(KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION) => {
            covered!("cx14_8 superettan play-off progress of an allsvenskan club");
            let premier = League(comp_by_global(KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION));
            let e = CompStatsClub(exe::comp_stats_find_club_entry(premier.comp_stats(), club));
            let map = |v: u8| match v {
                1 => Some(0xa),
                2 => Some(0xd),
                _ => None,
            };
            if let Some(v) = map(b) {
                e.set_best_position(v);
            }
            if let Some(v) = map(w) {
                e.set_worst_position(v);
            }
            if let Some(v) = map(c) {
                e.set_current_position(v);
            }
            write_progress_codes(e.addr(), c, b, w);
        }
        0 => {
            covered!("cx14_8 superettan play-off progress");
            let twice = |v: u8| v.wrapping_mul(2).wrapping_sub(1); // cx14_8: 2 x code - 1
            write_progress_codes(entry, twice(c), twice(b), twice(w));
        }
        _ => write_progress_codes(entry, c, b, w),
    }
}

/// Comparer for `swe_first_set_club_progress`: side by side over the three bytes of the club's Superettan entry and,
/// for an Allsvenskan club in the play-off, of its Allsvenskan entry (only the original when an entry is missing).
pub(crate) unsafe extern "thiscall" fn compare_swe_first_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_SWE_FIRST_SET_CLUB_PROGRESS);
    let stats = League(this).comp_stats();
    let entry = if stats != 0 { exe::comp_stats_find_club_entry(stats, club) } else { 0 };
    let division = read_usize(club + club::DIVISION);
    let premier = League(comp_by_global(KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION));
    let other = if stage as u8 == 0 && division != 0 && read_usize(division) == read_usize(KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION) && !premier.is_null() && premier.comp_stats() != 0 {
        exe::comp_stats_find_club_entry(premier.comp_stats(), club)
    } else {
        1
    };
    if entry == 0 || other == 0 || division == 0 {
        return o(this, club, stage, current, best, worst);
    }
    let mut regions = vec![(entry + comp_stats_club::CURRENT_POSITION, 3)];
    if other != 1 {
        regions.push((other + comp_stats_club::CURRENT_POSITION, 3));
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, club, stage, current, best, worst), || swe_first_set_club_progress(this, club, stage, current, best, worst));
    SCOREBOARD.record(same, || format!("swe_first_set_club_progress({:#x}, club {:#x}, stage {}, {}, {}, {}): original {:x?} rust {:x?}", this, club, stage as u8 as i8,
        current as u8, best as u8, worst as u8, mo, mr));
}

// ---------- cx14_9: the Allsvenskan's promotion chain, the regional clubs going up and its progress codes (swe_prm.cpp) ----------

/// The Swedish promotion and relegation chain at the turnover: the final positions (`finalize_league_table`, virtual
/// `league_vtable::RECORD_FINAL_POSITIONS`) of the Allsvenskan ([`KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION`]) and the
/// Superettan ([`KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION`]), both from `G_COMP_OBJECT_TABLE` and not checked; League::promote_and_relegate (`exe::league_promote_and_relegate`(this,
/// upper, lower, 1, 1, −1, −1)) between them. Then, when the Second Division ([`KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION`])
/// exists (only with a larger database), its final positions and the exchanges of the Superettan with it and with each
/// of its five section stages (`league::STAGES`[0..4]). The argument is not read; returns the last call's eax (the
/// competition table pointer when there is no Second Division, as the original).
/// Original: `SwePrm::process_promotion_relegation_chain` (0x8907f0, swe_prm.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn swe_prm_process_promotion_relegation_chain(this: usize, _pairs: u32) -> u32 {
    let premier = comp_by_global(KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION);
    finalize_league_table(League(premier));
    finalize_league_table(League(comp_by_global(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION)));
    let first = comp_by_global(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION);
    exe::league_promote_and_relegate(this, comp_by_global(KEY_CLUB_COMP_SWEDISH_PREMIER_DIVISION), first, 1, 1, -1, -1); // cx14_9: the Allsvenskan and the Superettan
    let second = comp_by_global(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION);
    if second == 0 {
        covered!("cx14_9 swedish chain without the second division");
        return read_usize(G_COMP_OBJECT_TABLE) as u32;
    }
    covered!("cx14_9 swedish chain with the second division");
    finalize_league_table(League(second));
    let mut r = exe::league_promote_and_relegate(this, comp_by_global(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION), comp_by_global(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION), 1, 1, -1, -1);
    for k in 0..5 {
        let section = read_usize(League(comp_by_global(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION)).stages() + 4 * k);
        r = exe::league_promote_and_relegate(this, comp_by_global(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION), section, 1, 1, -1, -1);
    }
    r
}

/// Comparer for `swe_prm_process_promotion_relegation_chain`: only the original runs (it moves clubs between the
/// divisions); nothing is compared.
pub(crate) unsafe extern "thiscall" fn compare_swe_prm_process_promotion_relegation_chain(this: usize, pairs: u32) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> u32>(IDX_SWE_PRM_PROCESS_PROMOTION_RELEGATION_CHAIN)(this, pairs)
}

/// The clubs of the Swedish regional sections: in database order (up to [`G_CLUB_COUNT`]), those with a division and a
/// nation (`club::NATION`) whose division's id is one of `SWEDISH_SECOND_DIVISION_SECTIONS` (the original tests North, East
/// Gotaland, West Gotaland, East Svealand, West Svealand, South Gotaland: the order does not matter); the scan stops at 72.
pub(crate) unsafe fn swedish_regional_clubs() -> Vec<usize> {
    let mut v = Vec::new();
    let mut club = read_usize(G_CLUB_TABLE);
    let mut i = 0i32;
    while i < read_usize(G_CLUB_COUNT) as i32 && v.len() < 0x48 {
        let d = read_usize(club + club::DIVISION);
        if d != 0 && read_usize(club + club::NATION) != 0 && SWEDISH_SECOND_DIVISION_SECTIONS.iter().any(|&k| read_usize(d) == read_usize(k)) {
            v.push(club);
        }
        i += 1;
        club = club.wrapping_add(club::SIZE);
    }
    v
}

/// When the Swedish Second Division is not played (the smaller databases), three clubs of its regional sections go up
/// into the Superettan and the Superettan's relegated clubs go down to the North section.
///
/// A list of 72 (`exe::crt_malloc` of 0x120; none: the box of swe_prm.cpp (0xa8b578) line 0x224 and nothing else) with
/// `swedish_regional_clubs`. With at least one: sorted with the best ones shuffled (`exe::comp_util_sort_and_shuffle_top_clubs`
/// (list, n, 3)) and the first three moved to the Superettan (League::move_club_to_division
/// `exe::league_move_club_to_division`(this, club, its record, 1); with fewer than three clubs the original moves the
/// list's leftovers too); then each Superettan row of status 3 (in table order, the Superettan from `G_COMP_OBJECT_TABLE`)
/// goes down (League::relegate_club_to_division `exe::league_relegate_club_to_division`(this, club, the North
/// section's record, 1)). The list is freed.
/// Original: `swe_prm_promote_regional_clubs_to_first_division` (0x890980, swe_prm.cpp, thiscall: ecx = the Allsvenskan, ret 0).
pub(crate) unsafe extern "thiscall" fn swe_prm_promote_regional_clubs_to_first_division(this: usize) {
    let first = League(comp_by_global(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION));
    let list = exe::crt_malloc(0x120);
    if list == 0 {
        return show_error_at(0xa8b578, 0x224);
    }
    let clubs = swedish_regional_clubs();
    for (k, &c) in clubs.iter().enumerate() {
        write_usize(list + 4 * k, c);
    }
    if !clubs.is_empty() {
        covered!("cx14_9 swedish regional clubs up");
        exe::comp_util_sort_and_shuffle_top_clubs(list, clubs.len() as u32, 3);
        for k in 0..3 {
            exe::league_move_club_to_division(this, read_usize(list + 4 * k), comp_record_of(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION), 1);
        }
        let mut i = 0i32;
        while i < first.club_count() as i32 {
            let row = first.table() + i as usize * league_table_row::SIZE;
            if read_u8(row + league_table_row::STATUS) == 3 {
                exe::league_relegate_club_to_division(this, read_usize(row), comp_record_of(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_NORTH), 1); // cx14_9: down to the North section
            }
            i += 1;
        }
    }
    exe::crt_free(list);
}

/// Comparer for `swe_prm_promote_regional_clubs_to_first_division`: only the original runs (it draws); with regional
/// clubs, three of them must now be in the Superettan and the Superettan's clubs of status 3 (planned beforehand) in the
/// North section.
pub(crate) unsafe extern "thiscall" fn compare_swe_prm_promote_regional_clubs_to_first_division(this: usize) {
    let candidates = swedish_regional_clubs();
    let first = League(comp_by_global(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION));
    let down: Vec<usize> = (0..first.club_count().max(0) as usize).map(|i| first.table() + i * league_table_row::SIZE)
        .filter(|&r| read_u8(r + league_table_row::STATUS) == 3).map(|r| read_usize(r)).collect();
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_SWE_PRM_PROMOTE_REGIONAL_CLUBS_TO_FIRST_DIVISION)(this);
    if candidates.len() < 3 {
        return;
    }
    let up = candidates.iter().filter(|&&c| read_usize(c + club::DIVISION) == comp_record_of(KEY_CLUB_COMP_SWEDISH_FIRST_DIVISION)).count();
    let north = comp_record_of(KEY_CLUB_COMP_SWEDISH_SECOND_DIVISION_NORTH);
    let wrong: Vec<usize> = down.iter().copied().filter(|&c| read_usize(c + club::DIVISION) != north).collect();
    SCOREBOARD.record(up == 3 && wrong.is_empty(), || format!("swe_prm_promote_regional_clubs_to_first_division({:#x}): {} up, relegated not in the North section {:x?}", this, up, wrong));
}

/// Stores an Allsvenskan club's progress codes in the competition statistics (`exe::comp_stats_find_club_entry`, not
/// checked): the current code as it came; the best code 11 or 12 becomes 10 and the worst code 11 or 12 becomes 13
/// (the play-off codes). The stage is not read.
/// Original: `SwePrm::set_club_progress` (0x8916b0, swe_prm.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn swe_prm_set_club_progress(this: usize, club: usize, _stage: u32, current: u32, best: u32, worst: u32) {
    covered!("cx14_9 allsvenskan progress");
    let entry = exe::comp_stats_find_club_entry(League(this).comp_stats(), club);
    let play_off = |v: u8, to: u8| if v == 0xb || v == 0xc { to } else { v };
    write_progress_codes(entry, current as u8, play_off(best as u8, 0xa), play_off(worst as u8, 0xd)); // cx14_9: 10 and 13
}

/// Comparer for `swe_prm_set_club_progress`: the three position bytes of the club's entry side by side.
pub(crate) unsafe extern "thiscall" fn compare_swe_prm_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_SWE_PRM_SET_CLUB_PROGRESS);
    let stats = League(this).comp_stats();
    let entry = if stats != 0 { exe::comp_stats_find_club_entry(stats, club) } else { 0 };
    if entry == 0 {
        return o(this, club, stage, current, best, worst);
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(entry + comp_stats_club::CURRENT_POSITION, 3)], || o(this, club, stage, current, best, worst),
        || swe_prm_set_club_progress(this, club, stage, current, best, worst));
    SCOREBOARD.record(same, || format!("swe_prm_set_club_progress({:#x}, club {:#x}, {}, {}, {}): original {:x?} rust {:x?}", this, club, current as u8, best as u8, worst as u8, mo, mr));
}

// ---------- sbH_2: the Finnish First Division promotion and relegation play-offs (fin_first.cpp) ----------

/// The latitude splitting the Finnish clubs into north and south (the double 61.08 at 0x96a4b8).
const FINNISH_NORTH_LATITUDE: usize = 0x96a4b8;
/// The ids of the four Kakkonen clubs promoted to the Ykkönen (four dwords at League +0xee of the Ykkönen; read by
/// FinPrm::refresh_first_division_clubs on the turnover).
const FIN_FIRST_PROMOTED_IDS: usize = 0xee;

/// The side of the Finnish split a club lies on, by the latitude of its stadium's city (`club::STADIUM`,
/// `stadium::CITY`, `city::LATITUDE`): `Some(true)` north (above `FINNISH_NORTH_LATITUDE`), `Some(false)` south (at or
/// below it, or not a number: the x87 compare of the original), `None` without a stadium or a city.
unsafe fn finnish_club_is_north(club: usize) -> Option<bool> {
    let stadium = Club(club).stadium();
    if stadium.0 == 0 || stadium.city() == 0 {
        return None;
    }
    Some(City(stadium.city()).latitude() > read_f64(FINNISH_NORTH_LATITUDE))
}

/// The Kakkonen clubs, at most 50 in club table order (indexes below `G_CLUB_COUNT` − 2 × `G_NATION_COUNT`): those with
/// a nation (`club::NATION`) and a division (`club::DIVISION`) whose id is that of one of the four Kakkonen groups
/// ([`KEY_CLUB_COMP_FINNISH_SECOND_DIVISION_NORTH`], `_SOUTH`, `_WEST`, `_EAST`).
unsafe fn kakkonen_clubs() -> ([usize; 50], usize) {
    let groups = [KEY_CLUB_COMP_FINNISH_SECOND_DIVISION_NORTH, KEY_CLUB_COMP_FINNISH_SECOND_DIVISION_SOUTH,
                  KEY_CLUB_COMP_FINNISH_SECOND_DIVISION_WEST, KEY_CLUB_COMP_FINNISH_SECOND_DIVISION_EAST];
    let (mut list, mut n) = ([0usize; 50], 0);
    for i in 0..read_i32(G_CLUB_COUNT) - 2 * read_i32(G_NATION_COUNT) {
        let club = club_at(i as isize);
        let division = club.division().addr();
        if club.nation().addr() != 0 && division != 0 && groups.iter().any(|&g| read_u32(division) == read_u32(g)) {
            list[n] = club.addr();
            n += 1;
            if n == list.len() {
                break;
            }
        }
    }
    (list, n)
}

/// Takes from `list` (its first `n` slots) the first club that `pick` accepts: the slot is emptied and the club
/// returned.
fn take_club(list: &mut [usize; 50], n: usize, pick: impl Fn(usize) -> bool) -> Option<usize> {
    let k = (0..n).find(|&k| list[k] != 0 && pick(list[k]))?;
    Some(core::mem::replace(&mut list[k], 0))
}

/// Picks the four Kakkonen clubs going up (their ids into `FIN_FIRST_PROMOTED_IDS`, in this order): up to two from the
/// north, then from the south up to two in all, then any up to four; each club taken leaves `list`.
unsafe fn pick_promoted_kakkonen_clubs(l: League, list: &mut [usize; 50], n: usize) {
    let mut done = 0;
    for (side, upto) in [(Some(true), 2), (Some(false), 2), (None, 4)] {
        while done < upto {
            let Some(club) = take_club(list, n, |c| side.is_none() || finnish_club_is_north(c) == side) else { break };
            write_u32(l.addr() + FIN_FIRST_PROMOTED_IDS + 4 * done, read_u32(club));
            done += 1;
        }
    }
}

/// The club of row `k` of a league's table.
unsafe fn table_club(l: League, k: usize) -> usize {
    LeagueTableRow(l.table() + k * league_table_row::SIZE).club() as usize
}

/// Rule: the Finnish First Division (Ykkönen) play-offs. Four Kakkonen clubs go up: two from the north and two from
/// the south (by latitude), among the strongest by reputation shuffled, completed by any. The promotion play-off pairs
/// the top two of the north group with the top two of the south group, crossed (first against second); the relegation
/// play-off pairs the eighth of each group with a remaining Kakkonen club from the north and one from the south.
///
/// `FinFirst::create_play_off_stages()`: `kakkonen_clubs`; fewer than 6 (or no index to look at): the fin_first.cpp box
/// of line 0x312. `exe::comp_util_sort_and_shuffle_top_clubs`(list, n, 6) (cdecl); `pick_promoted_kakkonen_clubs`. The
/// list of four (`exe::crt_malloc`(0x10); none: the box of line 0x33f): this league's (the north group) table rows 0
/// and 1 and stage 0's (the south group) rows 1 and 0, as [this 0, south 1, this 1, south 0]; stage 1
/// (`league_knockout_stage`(1, 4 clubs, flag 0)) into slot 1 (without it the box of line 0x352; the list and the round
/// table not freed); the table freed. The list again: this row 7, the first Kakkonen club left in the north, stage 0's
/// row 7, the first left in the south; an empty slot of the two takes the first club left, in order; stage 2 into slot
/// 2 (the box of line 0x393); the table freed, Cup::set_up_round (`exe::cup_set_up_round`(stage, 0)) on stages 1 and
/// 2, the list freed and `league::CURRENT_STAGE` = 2.
/// Original: `FinFirst::create_play_off_stages` (0x594080, fin_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fin_first_create_play_off_stages(this: usize) {
    let l = League(this);
    let (mut list, n) = kakkonen_clubs();
    if n < 6 {
        return show_error_at(FIN_FIRST_SOURCE, 0x312);
    }
    exe::comp_util_sort_and_shuffle_top_clubs(list.as_mut_ptr() as usize, n as u32, 6);
    pick_promoted_kakkonen_clubs(l, &mut list, n);
    let pair = exe::crt_malloc(0x10);
    if pair == 0 {
        return show_error_at(FIN_FIRST_SOURCE, 0x33f);
    }
    let south = League(read_usize(l.stages()));
    for (k, club) in [table_club(l, 0), table_club(south, 1), table_club(l, 1), table_club(south, 0)].into_iter().enumerate() {
        write_usize(pair + 4 * k, club);
    }
    let (promotion, table) = league_knockout_stage(l, 1, 4, pair, 0);
    write_usize(l.stages() + 4, promotion);
    if promotion == 0 {
        return show_error_at(FIN_FIRST_SOURCE, 0x352);
    }
    exe::crt_free(table);
    let mut clubs = [table_club(l, 7), 0, table_club(south, 7), 0];
    clubs[1] = take_club(&mut list, n, |c| finnish_club_is_north(c) == Some(true)).unwrap_or(0);
    clubs[3] = take_club(&mut list, n, |c| finnish_club_is_north(c) == Some(false)).unwrap_or(0);
    for slot in [1, 3] {
        if clubs[1] != 0 && clubs[3] != 0 {
            break;
        }
        if clubs[slot] == 0 {
            clubs[slot] = take_club(&mut list, n, |_| true).unwrap_or(0);
        }
    }
    for (k, &club) in clubs.iter().enumerate() {
        write_usize(pair + 4 * k, club);
    }
    let (relegation, table) = league_knockout_stage(l, 2, 4, pair, 0);
    write_usize(l.stages() + 8, relegation);
    if relegation == 0 {
        return show_error_at(FIN_FIRST_SOURCE, 0x393);
    }
    covered!("sbH_2 finnish first division play-offs");
    exe::crt_free(table);
    exe::cup_set_up_round(read_usize(l.stages() + 4), 0);
    exe::cup_set_up_round(read_usize(l.stages() + 8), 0);
    exe::crt_free(pair);
    l.set_current_stage(2);
}

/// Comparer for `fin_first_create_play_off_stages`: only the original (the Kakkonen clubs are shuffled by the game's
/// random numbers, and it builds the stages); afterwards stages 1 and 2 must exist, 2 be the current one, stage 1 hold
/// the four group clubs, stage 2 the two eighths, and the four promoted ids be four different Kakkonen clubs.
pub(crate) unsafe extern "thiscall" fn compare_fin_first_create_play_off_stages(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FIN_FIRST_CREATE_PLAY_OFF_STAGES)(this);
    let l = League(this);
    let south = League(read_usize(l.stages()));
    let (s1, s2) = (read_usize(l.stages() + 4), read_usize(l.stages() + 8));
    let teams = |s: usize| -> Vec<usize> { (0..4).map(|k| read_usize(Cup(s).team_table() + 6 * k + cup_team_entry::CLUB)).collect() };
    let (mut plan1, mut got1) = (vec![table_club(l, 0), table_club(south, 1), table_club(l, 1), table_club(south, 0)], if s1 != 0 { teams(s1) } else { Vec::new() });
    plan1.sort();
    got1.sort();
    let got2 = if s2 != 0 { teams(s2) } else { Vec::new() };
    let eighths = got2.contains(&table_club(l, 7)) && got2.contains(&table_club(south, 7));
    let (list, n) = kakkonen_clubs();
    let mut ids: Vec<u32> = (0..4).map(|k| read_u32(this + FIN_FIRST_PROMOTED_IDS + 4 * k)).collect();
    let kakkonen = ids.iter().all(|&id| list[..n].iter().any(|&c| read_u32(c) == id));
    ids.sort();
    ids.dedup();
    SCOREBOARD.record(s1 != 0 && s2 != 0 && l.current_stage() as i32 == 2 && got1 == plan1 && eighths && kakkonen && ids.len() == 4,
        || format!("fin_first_create_play_off_stages({:#x}): stages {:#x} {:#x}, current {}, stage 1 {:x?} copy {:x?}, stage 2 {:x?}, promoted {:x?}", this, s1, s2, l.current_stage() as i32, got1, plan1, got2, ids));
}

// ---------- rx12_1: the Finnish awards: the object, its fourteen awards and the season's end (award/finland_awards.cpp) ----------

/// "E:\dev\CM3\cm3 00-01\cm3\code\award\finland_awards.cpp" (the error boxes).
const FINLAND_AWARDS_CPP: usize = 0x9cc0fc;
/// `FinlandAwards::init_awards(file)` (0x5a90b0, thiscall, ret 4), through its hook.
const FN_FINLAND_AWARDS_INIT: usize = 0x5a90b0;

/// The Finnish awards' class: the vtable 0x96a748, Finland (`KEY_NATION_FINLAND`), nation id 8, type 1, with month
/// ratings (the error box at line 0x51 when they cannot be built).
const FINLAND_AWARDS: NationAwardsClass = NationAwardsClass { vtable: 0x96a748, nation_key: Some(KEY_NATION_FINLAND), nation_id: 8, kind: 1,
    month_ratings: Some((FINLAND_AWARDS_CPP, 0x51)) };

/// Builds the Finnish awards (`nation_awards_construct` with `FINLAND_AWARDS`): the saved awards with a file, else the
/// month ratings and `FinlandAwards::init_awards(file)`. Returns this.
/// Original: `FinlandAwards::FinlandAwards` (0x5a8f70, finland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn finland_awards_construct(this: usize, file: usize) -> usize {
    nation_awards_construct(this, &FINLAND_AWARDS, file, core::mem::transmute(FN_FINLAND_AWARDS_INIT))
}

/// Builds the fourteen Finnish awards (`nation_awards_build`, the error box at line 0x79), kind 0, no scope: the
/// Finnish player (national and world reputations 3000/1500), young player (1500/1000), goalkeeper (1000/500) and
/// manager of the year (2000/1000, not for players), no competition; for the Premier Division the top goalscorer
/// (2500/1250, option 1), the player and the manager of the month (month awards from May to October of the current
/// year, 1000/500), the team of the year and the team of the week (team awards, 0/0, span 0, mode 0); the same five for
/// the First Division (1200/600 and 500/200).
/// Original: `FinlandAwards::init_awards` (0x5a90b0, finland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn finland_awards_init(this: usize, file: usize) {
    let y = read_u16(G_CURRENT_DATE_YEAR) as u32;
    let n = read_u32(this + nation_awards_fields::NATION_ID);
    let f = file as u32;
    let k = |key: usize| read_u32(key);
    let (d1, d2) = (k(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION), k(KEY_CLUB_COMP_FINNISH_FIRST_DIVISION));
    let year = |i: u32, key: usize, national: u32, world: u32, comp: u32, option: u32, players: u32| AwardSpec::Year([n, i, k(key), national, world, comp, 0, 0, option, f, players]);
    let month = |i: u32, key: usize, national: u32, world: u32, comp: u32, players: u32| AwardSpec::Month([n, i, k(key), national, world, comp, 4, y, 9, y, f, players]);
    let team = |i: u32, key: usize, comp: u32| AwardSpec::Team([n, i, k(key), 0, 0, comp, 0, 0, f, 1]);
    let specs = [
        year(0, KEY_STAFF_COMP_FINNISH_PLAYER_OF_THE_YEAR, 3000, 1500, u32::MAX, 0, 1), // rx12_1: the player of the year
        year(1, KEY_STAFF_COMP_FINNISH_YOUNG_PLAYER_OF_THE_YEAR, 1500, 1000, u32::MAX, 0, 1),
        year(2, KEY_STAFF_COMP_FINNISH_GOALKEEPER_OF_THE_YEAR, 1000, 500, u32::MAX, 0, 1),
        year(3, KEY_STAFF_COMP_FINNISH_MANAGER_OF_THE_YEAR, 2000, 1000, u32::MAX, 0, 0),
        year(4, KEY_STAFF_COMP_FINNISH_PREMIER_DIVISION_TOP_GOALSCORER, 2500, 1250, d1, 1, 1),
        month(5, KEY_STAFF_COMP_FINNISH_PREMIER_DIVISION_PLAYER_OF_THE_M, 1000, 500, d1, 1),
        month(6, KEY_STAFF_COMP_FINNISH_PREMIER_DIVISION_MANAGER_OF_THE, 1000, 500, d1, 0),
        team(7, KEY_STAFF_COMP_FINNISH_PREMIER_DIVISION_TEAM_OF_THE_YEA, d1),
        team(8, KEY_STAFF_COMP_FINNISH_PREMIER_DIVISION_TEAM_OF_THE_WEE, d1),
        year(9, KEY_STAFF_COMP_FINNISH_FIRST_DIVISION_TOP_GOALSCORER, 1200, 600, d2, 1, 1),
        month(10, KEY_STAFF_COMP_FINNISH_FIRST_DIVISION_PLAYER_OF_THE_MON, 500, 200, d2, 1),
        month(11, KEY_STAFF_COMP_FINNISH_FIRST_DIVISION_MANAGER_OF_THE_MO, 500, 200, d2, 0),
        team(12, KEY_STAFF_COMP_FINNISH_FIRST_DIVISION_TEAM_OF_THE_YEAR, d2),
        team(13, KEY_STAFF_COMP_FINNISH_FIRST_DIVISION_TEAM_OF_THE_WEEK, d2),
    ];
    covered!("rx12_1 finnish awards built");
    nation_awards_build(this, &specs, FINLAND_AWARDS_CPP, 0x79);
}

/// The Finnish awards' day: on 15 November (`awards_day_is`, month index 10), the Finnish player, young player (up to
/// 21) and goalkeeper (position mask 1) of the year from the year ratings' top three (`award_top_three_from_ratings`,
/// with the filters as the original passes them), the manager of the year (from the Premier Division), the Premier
/// Division top goalscorer (statistic 2) and team of the season, and the First Division's. Every day, on the nation's
/// season end day (`is_season_end_day`), the four month awards move on to next year (today's year + 1); then the base
/// daily update.
/// Original: `FinlandAwards::daily_update` (0x5a96e0, finland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn finland_awards_daily_update(this: usize, today: usize) {
    if awards_day_is(today, 0xf, 0xa) { // rx12_1: 15 November
        covered!("rx12_1 finnish awards day");
        let fin = read_i32(KEY_NATION_FINLAND);
        award_top_three_from_ratings(this, today, nation_award(this, 0), [-1, -1, -1, fin, -1, 0, 0x11]); // rx12_1: the player
        award_top_three_from_ratings(this, today, nation_award(this, 1), [fin, fin, -1, -1, 0x15, 0, 0x11]); // rx12_1: the young player
        award_top_three_from_ratings(this, today, nation_award(this, 2), [-1, fin, -1, -1, -1, 1, 0x11]); // rx12_1: the goalkeeper
        let (d1, d2) = (KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION, KEY_CLUB_COMP_FINNISH_FIRST_DIVISION);
        award_manager_of_year(this, today, nation_award(this, 3), d1);
        award_player_of_year(this, d1, today, nation_award(this, 4), [-1, 0, 2, -1, -1, -1, -1]);
        award_team_of_season(this, d1, nation_award(this, 7));
        award_player_of_year(this, d2, today, nation_award(this, 9), [-1, 0, 2, -1, -1, -1, -1]);
        award_team_of_season(this, d2, nation_award(this, 12));
    }
    if is_season_end_day(read_usize(this + nation_awards_fields::NATION), today) {
        covered!("rx12_1 month awards move on");
        let next = read_u16(today + cm_date::YEAR).wrapping_add(1);
        for k in [5, 6, 10, 11] {
            month_award_start_new_season(nation_award(this, k), next);
        }
    }
    nation_awards_base_daily_update(this, today);
}

pub(crate) unsafe extern "thiscall" fn compare_finland_awards_construct(this: usize, file: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_FINLAND_AWARDS_CONSTRUCT)(this, file);
    compare_nation_awards_built(r, this, file, &FINLAND_AWARDS, 14, "finland_awards_construct")
}

pub(crate) unsafe extern "thiscall" fn compare_finland_awards_init(this: usize, file: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_FINLAND_AWARDS_INIT);
    compare_nation_awards_init(this, || o(this, file), "finland_awards_init");
}

/// Comparer for `finland_awards_daily_update`: the awards cannot be given twice; only the original runs (the copy is
/// proven by the career).
pub(crate) unsafe extern "thiscall" fn compare_finland_awards_daily_update(this: usize, today: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_FINLAND_AWARDS_DAILY_UPDATE)(this, today)
}

// ---------- rx12_2: the Finnish month awards and team of the week (award/finland_awards.cpp) ----------

/// The Finnish month: the managers of the month of the Premier Division (award 6) and of the First Division (award 11,
/// `award_month_manager`), then the players of the month of both (awards 5 and 10, `award_month_player`, no age limit).
/// Original: `FinlandAwards::on_month_change` (0x5a9890, finland_awards.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn finland_awards_on_month_change(this: usize) {
    covered!("rx12_2 finnish month awards");
    award_month_manager(nation_award(this, 6), KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION); // rx12_2: the Premier Division manager
    award_month_manager(nation_award(this, 11), KEY_CLUB_COMP_FINNISH_FIRST_DIVISION);
    award_month_player(this, nation_award(this, 5), -1); // rx12_2: the Premier Division player
    award_month_player(this, nation_award(this, 10), -1);
}

/// Builds the team of the week of a Finnish team award: only for the two teams of the week (awards 8 and 13 of the
/// table; the teams of the year, 7 and 12, are not).
/// Original: `FinlandAwards::update_team_of_the_week` (0x5a9930, finland_awards.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn finland_awards_team_of_the_week(this: usize, award: usize) {
    nation_awards_team_of_the_week_of(this, award, &[8, 13]);
}

/// Comparer for `finland_awards_on_month_change`: the awards cannot be given twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_finland_awards_on_month_change(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FINLAND_AWARDS_ON_MONTH_CHANGE)(this)
}

/// Comparer for `finland_awards_team_of_the_week`: the team of the week cannot be built twice; only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_finland_awards_team_of_the_week(this: usize, award: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_FINLAND_AWARDS_TEAM_OF_THE_WEEK)(this, award)
}

// ---------- rx13_11: the fate news text of the Finnish First Division (fin_first.cpp) ----------

/// "{club} have qualified for the promotion playoffs of the {league}." and "{club} qualify for playoffs" (the first
/// stage); "{club} avoid relegation", "{club} relegated" and "{club} win promotion" (the play-offs).
const FIN_PLAYOFFS_TEXT: usize = 0x9c81f0;
const FIN_PLAYOFFS_SHORT_TEXT: usize = 0x9c81c8;
const FIN_AVOID_RELEGATION_TEXT: usize = 0x987594;
const FIN_RELEGATED_TEXT: usize = 0x987564;
const FIN_PROMOTION_TEXT: usize = 0x989c18;

/// The headline a Finnish First Division fate gets, with whether it carries the competition's words and link, or None:
/// a club through (6) in the first stage (signed byte below 1): the play-off headline (the long one with the
/// competition's words with `news`, else the short one; both links); without `news`, in the relegation play-off (2)
/// outcome 1 "avoid relegation" and outcomes 2 and 0xff "relegated", and in the promotion play-off (3) outcome 1 "avoid
/// relegation" for the Premier Division's own club (`a7`, the club's division [inference], equal to
/// `KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION`) and "win promotion" for the First Division's (only the club's words and
/// link).
unsafe fn fin_first_headline(outcome: u32, stage: u32, a7: u32, news: u32) -> Option<(usize, bool)> {
    let (o, s) = (outcome as u8, stage as u8 as i8);
    if o == 6 && s < 1 {
        return Some(if news != 0 { (FIN_PLAYOFFS_TEXT, true) } else { (FIN_PLAYOFFS_SHORT_TEXT, false) });
    }
    if news != 0 {
        return None;
    }
    match (s, o) {
        (2, 1) => Some((FIN_AVOID_RELEGATION_TEXT, false)),
        (2, 2) | (2, 0xff) => Some((FIN_RELEGATED_TEXT, false)),
        (3, 1) if a7 == read_u32(KEY_CLUB_COMP_FINNISH_PREMIER_DIVISION) => Some((FIN_AVOID_RELEGATION_TEXT, false)), // rx13_11: the Premier club stays up
        (3, 1) => Some((FIN_PROMOTION_TEXT, false)),
        _ => None,
    }
}

/// rule: the Finnish First Division news of a club's fate: a club through to the promotion play-offs ("{club} have
/// qualified for the promotion playoffs of the {league}." with the full news, else "{club} qualify for playoffs");
/// in the relegation play-off, "{club} avoid relegation" or "{club} relegated"; in the promotion play-off against the
/// Premier Division's club, "{club} avoid relegation" for that club and "{club} win promotion" for the First
/// Division's; with the full news, the play-offs go through the generic tie result and the base text
///
/// `FinFirst::build_fate_news_text(club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)` (10 dwords, ret 0x28).
/// The headlines of `fin_first_headline` (`fate_headline`; the play-off headline with both links, the others only the
/// club's). Otherwise: stage 1, the base text with stage 1; stage 2 with `news`, the tie result
/// (`exe::comp_util_write_cup_tie_result_news`(club_id, a5, a8, outcome, a6, text)); stage 3 with `news`, the base text
/// with stage 3; anything else, nothing.
/// Original: `FinFirst::build_fate_news_text` (0x594a10, fin_first.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn fin_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let comp = read_usize(this + 4);
    if let Some((t, comp_words)) = fin_first_headline(outcome, stage, a7, news) {
        covered!("rx13_11 finnish first headline");
        return fate_headline(text, club_id, comp, competition::SHORT_NAME, t, comp_words, t == FIN_PLAYOFFS_TEXT || t == FIN_PLAYOFFS_SHORT_TEXT);
    }
    match stage as u8 as i8 {
        1 => fate_base_text(this, club_id, outcome, 1, a4, a5, a6, a8, news, text),
        2 if news != 0 => exe::comp_util_write_cup_tie_result_news(club_id, a5, a8, outcome, a6, text),
        3 if news != 0 => fate_base_text(this, club_id, outcome, 3, a4, a5, a6, a8, news, text),
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_fin_first_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_FIN_FIRST_BUILD_FATE_NEWS_TEXT);
    compare_fate_text("fin_first_build_fate_news_text", fin_first_headline(outcome, stage, a7, news).is_some(), club_id, outcome, stage, news, text,
        || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| fin_first_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t));
}
