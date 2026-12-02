// ---------- cx04_9: the player-and-manager stories: thanks, turnaround, first-team chance (european_cup.cpp) ----------

/// Whether a player-and-manager story can be told: a player with a player sheet and a nation (`staff::NATION`), and a
/// club with a nation, a stadium with a city (`stadium::CITY`) and a manager.
unsafe fn club_player_story_ready(player: Staff, club: Club) -> bool {
    !player.is_null() && !player.player().is_null() && read_usize(player.addr() + staff::NATION) != 0 && !club.is_null()
        && read_usize(club.addr() + club::NATION) != 0 && read_usize(club.addr() + club::STADIUM) != 0
        && read_usize(read_usize(club.addr() + club::STADIUM) + stadium::CITY) != 0 && read_usize(club.addr() + club::MANAGER) != 0
}

/// Builds a player-and-manager story of `kind` in `item`: the player (slots 0..3), the club's id (4), 2 when the
/// player's current reputation is above 7250 or else 1 (5), and the club's manager (6..9).
unsafe fn club_player_story(item: &mut [u32; LOCAL_NEWS_WORDS], kind: u32, player: Staff, club: Club) -> usize {
    let n = new_local_news(item, kind);
    set_news_person_slots(n, 0, player);
    set_news_slot(n, 4, read_u32(club.addr()));
    set_news_slot(n, 5, if player.player().current_reputation() > 0x1c52 { 2 } else { 1 });
    set_news_person_slots(n, 6, Staff(read_usize(club.addr() + club::MANAGER)));
    n
}

/// Posts the story that a player credits his manager for his form this season (news 0xbde) to the club's manager.
///
/// `news_post_player_thanks_manager(player, club)`: nothing unless `club_player_story_ready`. The news
/// (`club_player_story`) is sent to `club`'s manager. SEH frame for the local news.
/// Original: `news_post_player_thanks_manager` (0x589300, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_player_thanks_manager(player: usize, club: usize) {
    let (player, club) = (Staff(player), Club(club));
    if !club_player_story_ready(player, club) {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    covered!("cx04_9 player thanks manager story");
    let n = club_player_story(&mut item, 0xbde, player, club);
    post_story(n, StoryTo::Club(club.addr()));
}

/// Posts the story that a player is ecstatic at his club's win after a run without one (news 0xbe1) to the club's
/// manager.
///
/// `news_post_player_ecstatic_at_turnaround(player, club, opponent, run)`: nothing unless `club_player_story_ready` and
/// an opponent. The news (`club_player_story`) with the opponent's id (10) and the length of the run (11), sent to
/// `club`'s manager. SEH frame for the local news.
/// Original: `news_post_player_ecstatic_at_turnaround` (0x5896d0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_player_ecstatic_at_turnaround(player: usize, club: usize, opponent: usize, run: u32) {
    let (player, club) = (Staff(player), Club(club));
    if !club_player_story_ready(player, club) || opponent == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    covered!("cx04_9 player ecstatic story");
    let n = club_player_story(&mut item, 0xbe1, player, club);
    set_news_slot(n, 0xa, read_u32(opponent));
    set_news_slot(n, 0xb, run);
    post_story(n, StoryTo::Club(club.addr()));
}

/// Posts the story that a player is pleased with his first-team chance (news 0xbe2) to the club's manager.
///
/// `news_post_player_pleased_with_chance(player, club)`: nothing unless `club_player_story_ready`. The news
/// (`club_player_story`) with a wording (10): a draw of 2 at clubs of reputation above 6250 (`.reputation()`), else 0;
/// sent to `club`'s manager. SEH frame for the local news.
/// Original: `news_post_player_pleased_with_chance` (0x589bc0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_player_pleased_with_chance(player: usize, club: usize) {
    let (player, club) = (Staff(player), Club(club));
    if !club_player_story_ready(player, club) {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    covered!("cx04_9 player pleased with chance story");
    let n = club_player_story(&mut item, 0xbe2, player, club);
    set_news_slot(n, 0xa, if club.reputation() > 0x186a { exe::utils_random(2) as u32 } else { 0 });
    post_story(n, StoryTo::Club(club.addr()));
}

/// Comparers of the story posters (`compare_story_post`).
pub(crate) unsafe extern "C" fn compare_news_post_player_thanks_manager(player: usize, club: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_NEWS_POST_PLAYER_THANKS_MANAGER);
    compare_story_post("news_post_player_thanks_manager", || o(player, club), || news_post_player_thanks_manager(player, club));
}

pub(crate) unsafe extern "C" fn compare_news_post_player_ecstatic_at_turnaround(player: usize, club: usize, opponent: usize, run: u32) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, usize, u32)>(IDX_NEWS_POST_PLAYER_ECSTATIC_AT_TURNAROUND);
    compare_story_post("news_post_player_ecstatic_at_turnaround", || o(player, club, opponent, run), || news_post_player_ecstatic_at_turnaround(player, club, opponent, run));
}

pub(crate) unsafe extern "C" fn compare_news_post_player_pleased_with_chance(player: usize, club: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_NEWS_POST_PLAYER_PLEASED_WITH_CHANCE);
    compare_story_post("news_post_player_pleased_with_chance", || o(player, club), || news_post_player_pleased_with_chance(player, club));
}

// ---------- cx04_10: the award credit, FA disciplinary fine and transfer system stories (european_cup.cpp) ----------

/// Posts the story that a player credits his manager for an award he won (news 0xbe3) to the club's manager.
///
/// `news_post_player_credits_manager_for_award(player, club, award)`: nothing unless `club_player_story_ready` and an
/// award. The news (`club_player_story`) with the award's id (10), sent to `club`'s manager. SEH frame for the local
/// news.
/// Original: `news_post_player_credits_manager_for_award` (0x58a070, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_player_credits_manager_for_award(player: usize, club: usize, award: usize) {
    let (player, club) = (Staff(player), Club(club));
    if !club_player_story_ready(player, club) || award == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    covered!("cx04_10 award credit story");
    let n = club_player_story(&mut item, 0xbe3, player, club);
    set_news_slot(n, 0xa, read_u32(award));
    post_story(n, StoryTo::Club(club.addr()));
}

/// Posts the story that the national FA fines a club for its disciplinary record (news 0x178c).
///
/// `news_post_fa_disciplinary_fine(club, kind, amount)`: nothing without a club, its nation or its manager. The news:
/// the club's id (slot 0), the manager (1..4; −1 in all four when there is none, a branch the check above makes
/// unreachable), the nation's id (5), the kind (6, signed byte) and the amount (7). With a kind and a club of
/// reputation above 4750 (`.reputation()`) it goes to the nation's managers, otherwise to the club's manager. SEH frame
/// for the local news.
/// Original: `news_post_fa_disciplinary_fine` (0x58a4d0, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_fa_disciplinary_fine(club: usize, kind: u32, amount: u32) {
    let club = Club(club);
    if club.is_null() || read_usize(club.addr() + club::NATION) == 0 || read_usize(club.addr() + club::MANAGER) == 0 {
        return;
    }
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0x178c);
    set_news_slot(n, 0, read_u32(club.addr()));
    let manager = read_usize(club.addr() + club::MANAGER);
    if manager != 0 {
        set_news_person_slots(n, 1, Staff(manager));
    } else {
        for k in 1..=4 {
            set_news_slot(n, k, u32::MAX);
        }
    }
    let nation = read_usize(club.addr() + club::NATION);
    set_news_slot(n, 5, read_u32(nation));
    let kind = kind as u8;
    set_news_slot(n, 6, kind as i8 as i32 as u32);
    set_news_slot(n, 7, amount);
    if kind != 0 && club.reputation() > 0x128e {
        covered!("cx04_10 fa fine story to the nation");
        post_story(n, StoryTo::Nation(read_usize(club.addr() + club::NATION)));
    } else {
        covered!("cx04_10 fa fine story to the club");
        post_story(n, StoryTo::Club(club.addr()));
    }
}

/// Posts the FIFA transfer system change story, or the earlier one of clubs rushing to renew contracts (news 0xfc1,
/// slot 0 the kind as a signed byte), to every manager. SEH frame for the local news.
/// Original: `news_post_transfer_system_change` (0x58a890, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_transfer_system_change(kind: u32) {
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0xfc1);
    covered!("cx04_10 transfer system story");
    set_news_slot(n, 0, kind as u8 as i8 as i32 as u32);
    post_story(n, StoryTo::All);
}

/// Comparers of the story posters (`compare_story_post`).
pub(crate) unsafe extern "C" fn compare_news_post_player_credits_manager_for_award(player: usize, club: usize, award: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, usize)>(IDX_NEWS_POST_PLAYER_CREDITS_MANAGER_FOR_AWARD);
    compare_story_post("news_post_player_credits_manager_for_award", || o(player, club, award), || news_post_player_credits_manager_for_award(player, club, award));
}

pub(crate) unsafe extern "C" fn compare_news_post_fa_disciplinary_fine(club: usize, kind: u32, amount: u32) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, u32)>(IDX_NEWS_POST_FA_DISCIPLINARY_FINE);
    compare_story_post("news_post_fa_disciplinary_fine", || o(club, kind, amount), || news_post_fa_disciplinary_fine(club, kind, amount));
}

pub(crate) unsafe extern "C" fn compare_news_post_transfer_system_change(kind: u32) {
    let o = original_fn::<unsafe extern "C" fn(u32)>(IDX_NEWS_POST_TRANSFER_SYSTEM_CHANGE);
    compare_story_post("news_post_transfer_system_change", || o(kind), || news_post_transfer_system_change(kind));
}

// ---------- cx04_11: the insurance payout story (european_cup.cpp) ----------

/// Posts the story that a club receives an insurance payout after a player retires early through injury (news 0xfc2)
/// to the club's manager: the player (slots 0..3), the amount (4) and the club's id (5); no checks. SEH frame for the
/// local news.
/// Original: `news_post_insurance_payout` (0x58a980, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_post_insurance_payout(club: usize, player: usize, amount: u32) {
    let mut item = [0u32; LOCAL_NEWS_WORDS];
    let n = new_local_news(&mut item, 0xfc2);
    set_news_person_slots(n, 0, Staff(player));
    covered!("cx04_11 insurance payout story");
    set_news_slot(n, 4, amount);
    set_news_slot(n, 5, read_u32(club));
    post_story(n, StoryTo::Club(club));
}

/// Comparer of the story poster (`compare_story_post`).
pub(crate) unsafe extern "C" fn compare_news_post_insurance_payout(club: usize, player: usize, amount: u32) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, u32)>(IDX_NEWS_POST_INSURANCE_PAYOUT);
    compare_story_post("news_post_insurance_payout", || o(club, player, amount), || news_post_insurance_payout(club, player, amount));
}

// ---------- cx04_12: the texts of the scout watching, transfer system and insurance payout stories (european_cup.cpp) ----------

/// Links a formatted name to the person of the given id (`exe::text_add_link`, 0x7d7) when he still bears the names
/// (`exe::database_staff_matches_names`); as `news_text_link_person`, for a name buffer of any size.
unsafe fn link_story_person(text: usize, name: usize, id: u32, names: [u32; 3]) {
    let person = staff_at(id as i32 as isize);
    if exe::database_staff_matches_names(person, names[0], names[1], names[2], 0usize) != 0 {
        exe::text_add_link(text, name as *const u8, 0x7d7, person.addr());
    }
}

/// Writes the headline or body of the scout watching story (news 0xfbd): slots 0..3 the player (id and name ids), 4
/// the watching club, 6 the wording. Body: the player's full name (`exe::database_format_name_from_ids`, 0x190 bytes,
/// style 1) and, by the wording, 0 the template 0x9c4b04, 1 0x9c4b9c, others 0x9c4c50, each with the club's short name
/// and its gender (`FN_LANGLIB_SPRINTF` into the shared buffer 0xde1f64, with 100 among the arguments as the original
/// passes it); then the name's link to the player (0x7d7, when the names still match, `exe::database_staff_matches_names`)
/// and the club's (0x7d5). Headline: "<player> watched" (0x9c4ad4) with the short name (style 5) and the player's link.
/// Original: `news_write_scout_watching_text` (0x587370, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_write_scout_watching_text(news: usize, body: u32, text: usize) {
    let slot = |k: i8| exe::newsitem_get_slot(news, k as u32);
    let mut name = [0u8; 0x190];
    let nm = name.as_ptr() as usize;
    let (id, names) = (slot(0), [slot(1), slot(2), slot(3)]);
    let club_id = slot(4);
    slot(5);
    let wording = slot(6);
    if body != 0 {
        exe::database_format_name_from_ids(names[0], names[1], names[2], name.as_mut_ptr(), 0x190, 1, id);
        let club = club_at(club_id as i32 as isize);
        let g = club.short_gender_name() as i8 as i32;
        let format = match wording {
            0 => 0x9c4b04,
            1 => 0x9c4b9c,
            _ => 0x9c4c50,
        };
        covered!("cx04_12 scout watching text body");
        story_lang!(PRAISE_TEXT_BUFFER, format, g, g, 0x64, club.addr() + club::SHORT_NAME, nm);
        exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
        link_story_person(text, nm, id, names);
        exe::text_add_link(text, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club.addr());
    } else {
        exe::database_format_name_from_ids(names[0], names[1], names[2], name.as_mut_ptr(), 0x190, 5, id);
        story_lang!(PRAISE_TEXT_BUFFER, 0x9c4ad4, nm); // "<player> watched"
        exe::text_set_string(text, PRAISE_TEXT_BUFFER as *const u8);
        link_story_person(text, nm, id, names);
    }
}

/// Writes the headline or body of the transfer system story (news 0xfc1, slot 0 the kind): kind not 0, the FIFA
/// transfer system change (headline 0x9c7034, body 0x9c71b4); kind 0, the clubs rushing to renew contracts (headline
/// 0x9c7010, body 0x9c705c). Formatted (`FN_LANGLIB_SPRINTF`) into a frame buffer and set into the Text.
/// Original: `news_transfer_system_change_text` (0x58a900, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_transfer_system_change_text(news: usize, body: u32, text: usize) {
    let change = exe::newsitem_get_slot(news, 0) != 0;
    let format = match (body != 0, change) {
        (true, true) => 0x9c71b4,
        (true, false) => 0x9c705c,
        (false, true) => 0x9c7034,   // "FIFA announce transfer system change"
        (false, false) => 0x9c7010, // "Clubs desperate to renew contracts"
    };
    covered!("cx04_12 transfer system text");
    let mut buf = [0u8; 0x1388];
    story_lang!(buf.as_mut_ptr() as usize, format);
    exe::text_set_string(text, buf.as_ptr());
}

/// Writes the headline or body of the insurance payout story (news 0xfc2): slots 0..3 the player, 4 the amount, 5 the
/// club. Body: the amount for display (`exe::cash_get_display_amount` with 6, `exe::cash_format_money` into 100 bytes),
/// the player's full name (0x190, style 1) and the template 0x9c7334 with the club's short name and gender, 100, the
/// amount and the name; links: the name to the player (0x7d7, when the names match) and, for a club id above −1, the
/// club's long name (`club::NAME`) to the club (0x7d5). Headline: the template 0x9c72cc with the club's short name and
/// the player's short name (style 5), and the player's link. Defect of the original: the name is formatted with room
/// for 0x190 bytes into a frame buffer that the amount's text follows after 100 bytes (harmless for real names).
/// Original: `news_insurance_payout_text` (0x58aa60, european_cup.cpp, cdecl).
pub(crate) unsafe extern "C" fn news_insurance_payout_text(news: usize, body: u32, text: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let (id, names) = (slot(0), [slot(1), slot(2), slot(3)]);
    let amount = slot(4);
    let club_id = slot(5) as i32;
    let club = club_at(club_id as isize);
    let g = club.short_gender_name() as i8 as i32;
    let mut name = [0u8; 0x190];
    let nm = name.as_ptr() as usize;
    let mut out = [0u8; 0x1400];
    let o = out.as_mut_ptr() as usize;
    if body != 0 {
        covered!("cx04_12 insurance payout text body");
        let mut money = [0u8; 0x64];
        exe::cash_format_money(money.as_mut_ptr() as usize, 0x64, exe::cash_get_display_amount(&amount as *const u32, 6), 6);
        exe::database_format_name_from_ids(names[0], names[1], names[2], name.as_mut_ptr(), 0x190, 1, id);
        story_lang!(o, 0x9c7334, g, g, 0x64, club.addr() + club::SHORT_NAME, money.as_ptr() as usize, nm);
        exe::text_set_string(text, out.as_ptr());
        link_story_person(text, nm, id, names);
        if club_id > -1 {
            exe::text_add_link(text, (club.addr() + club::NAME) as *const u8, 0x7d5, club.addr());
        }
    } else {
        exe::database_format_name_from_ids(names[0], names[1], names[2], name.as_mut_ptr(), 0x190, 5, id);
        story_lang!(o, 0x9c72cc, g, g, club.addr() + club::SHORT_NAME, nm);
        exe::text_set_string(text, out.as_ptr());
        link_story_person(text, nm, id, names);
    }
}

/// Comparers of the text writers: `compare_text_writer` (the original into the Text, the copy into a local one).
pub(crate) unsafe extern "C" fn compare_news_write_scout_watching_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_WRITE_SCOUT_WATCHING_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_write_scout_watching_text(news, body, t), || format!("news_write_scout_watching_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_transfer_system_change_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_TRANSFER_SYSTEM_CHANGE_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_transfer_system_change_text(news, body, t), || format!("news_transfer_system_change_text(body {})", body));
}

pub(crate) unsafe extern "C" fn compare_news_insurance_payout_text(news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, usize)>(IDX_NEWS_INSURANCE_PAYOUT_TEXT);
    compare_text_writer(text, || o(news, body, text), |t| news_insurance_payout_text(news, body, t), || format!("news_insurance_payout_text(body {})", body));
}

// ---------- cx05_12: the friendly mini cup: the constructor, the round table and the four clubs (mini_cup.cpp) ----------

/// The mini cup's vtable.
const MINI_CUP_VTABLE_12: usize = 0x96d8ac;
/// The source file of the mini cup's error boxes.
const MINI_CUP_FILE: usize = 0xa5ab00;
/// The mini cup's start date (8 bytes: day of the year, year, leap-year dword) [inference: the tournament's start].
const MINI_CUP_START_DATE: usize = 0xb2;
/// The mini cup's tie rules word, copied into each round's `cup_round::TIE_RULES`.
const MINI_CUP_TIE_RULES: usize = 0xba;
/// `MiniCup::set_up_clubs(clubs)` (thiscall, ret 4), called by the constructor through its detour.
const FN_MINICUP_SET_UP_CLUBS: usize = 0x766290;

/// A club's stadium id for the competition's fixed venue: the id (+0) of the stadium record at +0x69, or −1 without
/// one [inference: +0x69 is the club's stadium pointer].
unsafe fn venue_of_club(club: usize) -> i32 {
    let stadium = read_usize(club + 0x69); // the club's stadium record
    if stadium != 0 { read_i32(stadium) } else { -1 }
}

/// Builds a four-club friendly mini cup.
///
/// Cup::Cup (`exe::new_cup`), the start date constructed (`exe::date_date_54a110`); the year (word), the competition
/// record, the vtable, `cup::CURRENT_STAGE` −1, `cup::STAGE_COUNT` 0, `cup::STAGE_INDEX` 0xff, `cup::COMP_TYPE` 1 (cup),
/// `cup::RUN_BY_STAGES` 0, `cup::CURRENT_ROUND` 0, `cup::CLUB_SIDES` = `club_sides`, `cup::STAGE_LABEL` 0xffff; the
/// start date copied from `start` (Date::operator= `exe::date_operator_3d`); the tie rules word, 9 substitutes named and
/// 9 allowed, `cup::NEXT_DRAW_ROUND` 0; the venue `cup::VENUE_STADIUM_ID` from the first club (`venue_of_club`). Then
/// the clubs (`MiniCup::set_up_clubs`; 0: the box at line 0x3c and this), the statistics (`exe::crt_operator_new`
/// (0x5ce), Comp_Stats::Comp_Stats; null: the box at line 0x44 and this), the round table of stage −1 (virtual
/// `comp_vtable::CREATE_SCHEDULE`(−1, &`cup::ROUND_COUNT`, &`cup::STAGE_LABEL`, 0)) into `cup::ROUND_TABLE` and the
/// fixture tree (`exe::cup_map_fixture_tree`; negative: the box at line 0x4e). Returns this.
/// Original: `MiniCup::MiniCup` (0x765bf0, mini_cup.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn construct_mini_cup(this: usize, clubs: usize, record: usize, start: usize, year: u32, club_sides: u32, tie_rules: u32) -> usize {
    exe::new_cup(this);
    exe::date_date_54a110(this + MINI_CUP_START_DATE);
    write_u16(this + cup::YEAR, year as u16);
    write_usize(this + league::COMPETITION, record);
    write_usize(this, MINI_CUP_VTABLE_12);
    write_i32(this + cup::CURRENT_STAGE, -1);
    write_u32(this + cup::STAGE_COUNT, 0);
    write_u8(this + cup::STAGE_INDEX, 0xff);
    write_u8(this + cup::COMP_TYPE, 1);
    write_u8(this + cup::RUN_BY_STAGES, 0);
    write_u8(this + cup::CURRENT_ROUND, 0);
    write_u8(this + cup::CLUB_SIDES, club_sides as u8);
    write_u16(this + cup::STAGE_LABEL, 0xffff);
    let mut copy = [0u32; 2];
    exe::date_operator_3d(this + MINI_CUP_START_DATE, copy.as_mut_ptr() as usize, start);
    write_u16(this + MINI_CUP_TIE_RULES, tie_rules as u16);
    write_u8(this + cup::SUBSTITUTES_NAMED, 9); // cx05_12: the friendly bench
    write_u8(this + cup::SUBSTITUTIONS_ALLOWED, 9);
    write_u8(this + cup::NEXT_DRAW_ROUND, 0);
    write_i32(this + cup::VENUE_STADIUM_ID, venue_of_club(read_usize(clubs))); // cx05_12: the host's ground
    let set_up_clubs: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_MINICUP_SET_UP_CLUBS);
    if set_up_clubs(this, clubs) == 0 {
        show_error_at(MINI_CUP_FILE, 0x3c);
        return this;
    }
    let p = exe::crt_operator_new(0x5ce);
    let stats = if p != 0 { exe::new_comp_stats(p, this) } else { 0 };
    write_usize(this + league::COMP_STATS, stats);
    if stats == 0 {
        show_error_at(MINI_CUP_FILE, 0x44);
        return this;
    }
    let create: unsafe extern "thiscall" fn(usize, i32, usize, usize, usize) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    write_usize(this + cup::ROUND_TABLE, create(this, -1, this + cup::ROUND_COUNT, this + cup::STAGE_LABEL, 0));
    covered!("cx05_12 mini cup built");
    if exe::cup_map_fixture_tree(this) < 0 {
        show_error_at(MINI_CUP_FILE, 0x4e);
    }
    this
}

/// Comparer for `construct_mini_cup`: only the original (it allocates the tables, the statistics and the fixture
/// tree); then the plan: this, the vtable, the record, the year, four teams and the three rounds.
pub(crate) unsafe extern "thiscall" fn compare_construct_mini_cup(this: usize, clubs: usize, record: usize, start: usize, year: u32, club_sides: u32, tie_rules: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32, u32, u32) -> usize>(IDX_CONSTRUCT_MINI_CUP);
    let r = o(this, clubs, record, start, year, club_sides, tie_rules);
    let ok = r == this && read_usize(this) == MINI_CUP_VTABLE_12 && read_usize(this + league::COMPETITION) == record && read_u16(this + cup::YEAR) == year as u16
        && read_i16(this + cup::TEAM_COUNT) == 4 && read_i16(this + cup::ROUND_COUNT) == 3 && read_u16(this + MINI_CUP_TIE_RULES) == tie_rules as u16;
    SCOREBOARD.record(ok, || format!("construct_mini_cup({:#x}): teams {}, rounds {}", this, read_i16(this + cup::TEAM_COUNT), read_i16(this + cup::ROUND_COUNT)));
    r
}

/// One knockout round of the mini cup in the round table (records of `cup_round::SIZE`): the round's date (day and
/// year offset from `cup::YEAR`) at +3/+5 after the draw date at +0/+2, the time +6, the round code and number, the
/// tie rules (the cup's word, `extra_tie_rules` added), +0x13 0x10 or 1, the teams, the ties, the new teams, one leg.
#[allow(clippy::too_many_arguments)]
unsafe fn mini_cup_round(t: usize, draw: (u16, u8), date: (u16, u8), time: u8, code: u16, number: u16, tie_rules: u16, b13: u32, teams: u16, ties: u16, new_teams: u16) {
    write_u16(t, draw.0);
    write_u8(t + 2, draw.1);
    write_u16(t + cup_round::DAY, date.0);
    write_u8(t + cup_round::YEAR_OFFSET, date.1);
    write_u8(t + cup_round::TIME_SLICE, time);
    write_u16(t + cup_round::ROUND_CODE, code);
    write_u16(t + cup_round::ROUND_NUMBER, number);
    write_u16(t + cup_round::DRAW_RULES, 0);
    write_u16(t + cup_round::TIE_RULES, tie_rules);
    write_u16(t + cup_round::TWO_LEG_TIE_RULES, 0);
    write_u32(t + cup_round::VENUE_VALUE, b13);
    write_u8(t + 0x17, 1);
    write_u16(t + 0x18, teams);
    write_u16(t + 0x1a, ties);
    write_u16(t + 0x1c, new_teams);
    write_u16(t + 0x1e, 0);
    write_u8(t + 0x20, 0);
    write_u8(t + 0x21, 1); // one leg
    write_u8(t + 0x22, 0);
    write_u32(t + 0x5c, 0);
    write_u32(t + 0x60, 0);
    write_u32(t + 0x64, 0);
}

/// The round table of the mini cup, for the whole cup only (stage 0xff; any other: 0 without writing).
///
/// `*league` 0 (when given), `*rounds` 3 and `*extra` 0; the table of three rounds (`exe::crt_malloc`(0x138); out of
/// memory: the box at line 0xa1 and 0). From the start date (`MINI_CUP_START_DATE`): the semi-finals (code 0x82, round
/// 0, the cup's tie rules with 0x100, 4 teams, 2 ties, 4 new) on the start day, with the two semi-final days on the
/// start date's weekday (`exe::cup_set_round_match_day`(t, 0, slot, weekday, time, 3, 0x10): slot 0 at time 2, slot 1
/// at time 1, slot 2 none); the final (code 0x96, round 1, 2 teams, 1 tie, none new) and the third place (code 0x8c,
/// round 2, the same) the next day (Date::add_days), both drawn on the start day.
/// Original: `MiniCup::create_round_table` (0x765f70, mini_cup.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn mini_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    if stage as u8 != 0xff {
        return 0;
    }
    let mut date = [read_u32(this + MINI_CUP_START_DATE), read_u32(this + MINI_CUP_START_DATE + 4)];
    let d = date.as_mut_ptr() as usize;
    if !league.is_null() {
        *league = 0;
    }
    *rounds = 3;
    *extra = 0;
    let t = exe::crt_malloc(0x138);
    if t == 0 {
        show_error_at(MINI_CUP_FILE, 0xa1);
        return 0;
    }
    covered!("cx05_12 mini cup rounds");
    let start = (read_u16(d), 0u8);
    let rules = read_u16(this + MINI_CUP_TIE_RULES);
    // the semi-finals: the draw and the date at the start, the fixtures by weekday
    write_u16(t, start.0);
    write_u8(t + 2, 0);
    write_u8(t + cup_round::TIME_SLICE, 1);
    write_u16(t + cup_round::DAY, start.0);
    write_u8(t + cup_round::YEAR_OFFSET, 0);
    write_u32(t + cup_round::VENUE_VALUE, 1);
    exe::cup_set_round_match_day(t, 0, 0, exe::date_get_weekday(d), 2, 3, 0x10);
    exe::cup_set_round_match_day(t, 0, 1, exe::date_get_weekday(d), 1, 3, 0x10);
    exe::cup_set_round_match_day(t, 0, 2, -1, -1, -1, 0);
    mini_cup_round(t, start, start, 1, 0x82, 0, rules | 0x100, 1, 4, 2, 4); // cx05_12: the semi-finals
    // the final and the third place: the next day
    let mut next = [0u32; 2];
    let n = exe::date_add_days(d, next.as_mut_ptr() as usize, 1); // cx05_12: the final the next day
    let mut copy = [0u32; 2];
    exe::date_operator_3d(d, copy.as_mut_ptr() as usize, n);
    let day = read_u16(d);
    let offset = read_u8(d + 2).wrapping_sub(read_u8(this + cup::YEAR));
    let semi = (read_u16(t + cup_round::DAY), read_u8(t + cup_round::YEAR_OFFSET));
    mini_cup_round(t + cup_round::SIZE, semi, (day, offset), 2, 0x96, 1, rules, 0x10, 2, 1, 0);
    mini_cup_round(t + 2 * cup_round::SIZE, semi, (day, offset), 1, 0x8c, 2, rules, 0x10, 2, 1, 0);
    t
}

/// Comparer for `mini_cup_create_round_table`: only the original (it allocates the table; the unwritten bytes are the
/// allocator's), then the plan: 3 rounds, extra 0, the round codes 0x82, 0x96 and 0x8c and the semi-finals on the start
/// day.
pub(crate) unsafe extern "thiscall" fn compare_mini_cup_create_round_table(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_MINI_CUP_CREATE_ROUND_TABLE);
    let t = o(this, stage, rounds, extra, league);
    if t != 0 {
        let codes = [0usize, 1, 2].map(|k| read_u16(t + k * cup_round::SIZE + cup_round::ROUND_CODE));
        let ok = *rounds == 3 && *extra == 0 && codes == [0x82, 0x96, 0x8c] && read_u16(t + cup_round::DAY) == read_u16(this + MINI_CUP_START_DATE);
        SCOREBOARD.record(ok, || format!("mini_cup_create_round_table({:#x}): codes {:x?}, rounds {}", this, codes, *rounds));
    }
    t
}

/// The mini cup's four clubs: `cup::TEAM_COUNT` 4 and the team table (`exe::crt_malloc`(0x18): six bytes per team; out
/// of memory: the box at line 0x105 and 0) with each club of `clubs` and its +4 and +5 bytes cleared. Returns 1.
/// Original: `MiniCup::set_up_clubs` (0x766290, mini_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn mini_cup_set_up_clubs(this: usize, clubs: usize) -> u32 {
    write_i16(this + cup::TEAM_COUNT, 4); // cx05_12: the four clubs of a mini cup
    let table = exe::crt_malloc(0x18);
    write_usize(this + cup::TEAM_TABLE, table);
    if table == 0 {
        show_error_at(MINI_CUP_FILE, 0x105);
        return 0;
    }
    let mut k = 0i32;
    while k < read_i16(this + cup::TEAM_COUNT) as i32 {
        let entry = table + k as usize * 6;
        write_usize(entry, read_usize(clubs + k as usize * 4));
        write_u8(entry + 5, 0);
        write_u8(entry + 4, 0);
        k += 1;
    }
    1
}

/// Comparer for `mini_cup_set_up_clubs`: only the original (it allocates the table), then the plan: four teams, the
/// clubs in order with their two bytes cleared.
pub(crate) unsafe extern "thiscall" fn compare_mini_cup_set_up_clubs(this: usize, clubs: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_MINI_CUP_SET_UP_CLUBS);
    let r = o(this, clubs);
    if r == 1 {
        let table = read_usize(this + cup::TEAM_TABLE);
        let ok = read_i16(this + cup::TEAM_COUNT) == 4 && (0..4usize).all(|k| read_usize(table + k * 6) == read_usize(clubs + k * 4) && read_u16(table + k * 6 + 4) == 0);
        SCOREBOARD.record(ok, || format!("mini_cup_set_up_clubs({:#x}): the team table does not match the clubs", this));
    }
    r
}

// ---------- cx05_13: the friendly mini league: the constructor, the schedule and the table (mini_league.cpp) ----------

/// The mini league's vtable.
const MINI_LEAGUE_VTABLE_13: usize = 0x96d94c;
/// The source file of the mini league's error boxes.
const MINI_LEAGUE_FILE: usize = 0xa5ab3c;
/// The mini league's start date (8 bytes: day of the year, year, leap-year dword) [inference: the tournament's start].
const MINI_LEAGUE_START_DATE: usize = 0xee;
/// `MiniLeague::alloc_table(clubs)` (thiscall, ret 4), called by the constructor through its detour.
const FN_MINILEAGUE_ALLOC_TABLE: usize = 0x766bf0;
/// `League::set_predicted_positions` (thiscall, ret 0).
const FN_LEAGUE_SET_PREDICTED_POSITIONS_13: usize = 0x68a850;

/// Builds a friendly mini league of `club_count` clubs.
///
/// League::League (`exe::new_league`), the start date constructed (`exe::date_date_54a110`); `league::CLUB_COUNT`, the
/// draw points, the vtable, the competition record, the win points, `league::MATCH_CATEGORY` 1, the four tie-break
/// codes from `tiebreaks`, the four promotion bytes from `promotion` (cleared again below), the year, `club_sides`,
/// `league::CURRENT_STAGE`, `league::LOWER_DIVISION_ID` and `league::UPPER_DIVISION_ID` −1, `league::STAGE_INDEX`
/// 0xff, `league::STAGE_COUNT` 0, `league::COMP_TYPE` 2 (league), `league::STAGE_ID` 0, `league::MATCH_RULES`; the
/// start date copied from `start` (Date::operator=); `league::LEAGUE_FLAGS` 0; the venue from the first club
/// (`venue_of_club` of cx05_12); 9 substitutes named and 9 allowed, `league::LEGS` 1, `league::ROUND_DRAW_RULES` 0 and
/// the promotion bytes 0; the round table of stage −1 (virtual `comp_vtable::CREATE_SCHEDULE`(−1,
/// &`league::ROUND_COUNT`, &`league::STAGE_ID`, 0)) into `league::ROUND_DATES`. Then the table (`MiniLeague::
/// alloc_table`; 0: the box at line 0x56), the fixtures (`exe::league_create_fixtures`; 0: the box at line 0x5c), the
/// sorted table (`exe::league_sort_table`(this, 0); 0: the box at line 0x63), the statistics (Comp_Stats; null: the box
/// at line 0x6a) and the predicted positions (League::set_predicted_positions). Returns this.
/// Original: `MiniLeague::MiniLeague` (0x766500, mini_league.cpp, thiscall, ret 0x2c).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn construct_mini_league(this: usize, club_count: u32, clubs: usize, record: usize, start: usize, win: u32, draw: u32, tiebreaks: usize,
        promotion: usize, year: u32, club_sides: u32, match_rules: u32) -> usize {
    let league = League(this);
    exe::new_league(league);
    exe::date_date_54a110(this + MINI_LEAGUE_START_DATE);
    write_u16(this + league::CLUB_COUNT, club_count as u16);
    write_u8(this + league::DRAW_POINTS, draw as u8);
    write_usize(this, MINI_LEAGUE_VTABLE_13);
    write_usize(this + league::COMPETITION, record);
    write_u8(this + league::WIN_POINTS, win as u8);
    write_u8(this + league::MATCH_CATEGORY, 1);
    for k in 0..4usize {
        write_u8(this + league::TIEBREAKS + k, read_u8(tiebreaks + k));
    }
    for k in 0..4usize {
        write_u8(this + league::PROMOTED_COUNT + k, read_u8(promotion + k));
    }
    write_u16(this + league::YEAR, year as u16);
    write_u8(this + league::CLUB_SIDES, club_sides as u8);
    write_i32(this + league::CURRENT_STAGE, -1);
    write_i32(this + league::LOWER_DIVISION_ID, -1);
    write_i32(this + league::UPPER_DIVISION_ID, -1);
    write_u8(this + league::STAGE_INDEX, 0xff);
    write_u32(this + league::STAGE_COUNT, 0);
    write_u8(this + league::COMP_TYPE, 2);
    write_u16(this + league::STAGE_ID, 0);
    write_u16(this + league::MATCH_RULES, match_rules as u16);
    let mut copy = [0u32; 2];
    exe::date_operator_3d(this + MINI_LEAGUE_START_DATE, copy.as_mut_ptr() as usize, start);
    write_u16(this + league::LEAGUE_FLAGS, 0);
    write_i32(this + league::FIXED_STADIUM_ID, venue_of_club(read_usize(clubs)));
    mini_league_rules(this);
    let alloc_table: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_MINILEAGUE_ALLOC_TABLE);
    if alloc_table(this, clubs) == 0 {
        show_error_at(MINI_LEAGUE_FILE, 0x56);
        return this;
    }
    if exe::league_create_fixtures(league) == 0 {
        show_error_at(MINI_LEAGUE_FILE, 0x5c);
        return this;
    }
    if exe::league_sort_table(league, 0) == 0 {
        show_error_at(MINI_LEAGUE_FILE, 0x63);
        return this;
    }
    let p = exe::crt_operator_new(0x5ce);
    let stats = if p != 0 { exe::new_comp_stats(p, this) } else { 0 };
    write_usize(this + league::COMP_STATS, stats);
    if stats == 0 {
        show_error_at(MINI_LEAGUE_FILE, 0x6a);
        return this;
    }
    covered!("cx05_13 mini league built");
    let predicted: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_LEAGUE_SET_PREDICTED_POSITIONS_13);
    predicted(this);
    this
}

/// The rule fields a mini league writes before its round table (the constructor and `MiniLeague::set_up_rules`): 9
/// substitutes named and 9 allowed, one leg, no round draw rules, the four promotion bytes cleared, and the round table
/// of stage −1 (virtual `comp_vtable::CREATE_SCHEDULE`(−1, &`league::ROUND_COUNT`, &`league::STAGE_ID`, 0)) into
/// `league::ROUND_DATES` (the old one is not freed).
pub(crate) unsafe fn mini_league_rules(this: usize) {
    write_u8(this + league::SUBSTITUTES_NAMED, 9); // cx05_13: the friendly bench
    write_u8(this + league::SUBSTITUTIONS_ALLOWED, 9);
    write_u16(this + league::LEGS, 1); // cx05_13: each pair meets once
    write_u16(this + league::ROUND_DRAW_RULES, 0);
    for k in 0..4usize {
        write_u8(this + league::PROMOTED_COUNT + k, 0);
    }
    let create: unsafe extern "thiscall" fn(usize, i32, usize, usize, usize) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    write_usize(this + league::ROUND_DATES, create(this, -1, this + league::ROUND_COUNT, this + league::STAGE_ID, 0));
}

/// Comparer for `construct_mini_league`: only the original (it allocates the table, the fixtures and the statistics);
/// then the plan: this, the vtable, the record, the year, the club count, one leg and three rounds.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_construct_mini_league(this: usize, club_count: u32, clubs: usize, record: usize, start: usize, win: u32, draw: u32, tiebreaks: usize,
        promotion: usize, year: u32, club_sides: u32, match_rules: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, usize, usize, usize, u32, u32, usize, usize, u32, u32, u32) -> usize>(IDX_CONSTRUCT_MINI_LEAGUE);
    let r = o(this, club_count, clubs, record, start, win, draw, tiebreaks, promotion, year, club_sides, match_rules);
    let ok = r == this && read_usize(this) == MINI_LEAGUE_VTABLE_13 && read_usize(this + league::COMPETITION) == record && read_u16(this + league::YEAR) == year as u16
        && read_u16(this + league::CLUB_COUNT) == club_count as u16 && read_u16(this + league::LEGS) == 1 && read_i16(this + league::ROUND_COUNT) == 3;
    SCOREBOARD.record(ok, || format!("construct_mini_league({:#x}): clubs {}, rounds {}", this, read_u16(this + league::CLUB_COUNT), read_i16(this + league::ROUND_COUNT)));
    r
}

/// One round of the mini league's round dates (records of 0x41 bytes): the day, the year offset from `league::YEAR`,
/// the byte +4 = 1, the dword +0x3d = 1 and its three match slots: on the date's weekday at time 2 and at time 1
/// (`exe::league_round_set_match_slot`(t, round, slot, weekday, time, 3, 0x10), cdecl), the third empty.
unsafe fn mini_league_round(this: usize, t: usize, round: i32, date: usize) {
    let r = t + round as usize * 0x41;
    write_u16(r, read_u16(date));
    write_u16(r + 2, read_u16(date + 2).wrapping_sub(read_u16(this + league::YEAR)));
    write_u8(r + 4, 1);
    write_u32(r + 0x3d, 1);
    exe::league_round_set_match_slot(t, round, 0, exe::date_get_weekday(date), 2, 3, 0x10);
    exe::league_round_set_match_slot(t, round, 1, exe::date_get_weekday(date), 1, 3, 0x10);
    exe::league_round_set_match_slot(t, round, 2, -1, -1, -1, 0);
}

/// The round dates of the mini league, for the whole league only (stage 0xff; any other: 0 without writing).
///
/// `*league` 1 (when given), `*rounds` 3 and `*extra` 0; the table of three rounds of 0x41 bytes
/// (`exe::crt_malloc`(0xc3); out of memory: the box at line 0xb6 and 0): round 0 on the start date
/// (`MINI_LEAGUE_START_DATE`), rounds 1 and 2 on the following days (Date::add_days by 1 each time), each with two
/// matches on its weekday (`mini_league_round`).
/// Original: `MiniLeague::create_schedule` (0x766970, mini_league.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn mini_league_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    if stage as u8 != 0xff {
        return 0;
    }
    if !league.is_null() {
        *league = 1;
    }
    *rounds = 3;
    *extra = 0;
    let t = exe::crt_malloc(0xc3);
    if t == 0 {
        show_error_at(MINI_LEAGUE_FILE, 0xb6);
        return 0;
    }
    covered!("cx05_13 mini league schedule");
    let mut date = [read_u32(this + MINI_LEAGUE_START_DATE), read_u32(this + MINI_LEAGUE_START_DATE + 4)];
    let d = date.as_mut_ptr() as usize;
    for round in 0..3i32 {
        if round > 0 {
            let mut next = [0u32; 2];
            let n = exe::date_add_days(d, next.as_mut_ptr() as usize, 1); // cx05_13: one round a day
            let mut copy = [0u32; 2];
            exe::date_operator_3d(d, copy.as_mut_ptr() as usize, n);
        }
        mini_league_round(this, t, round, d);
    }
    t
}

/// Comparer for `mini_league_create_schedule`: only the original (it allocates the table; the unwritten bytes are the
/// allocator's), then the plan: 3 rounds, extra 0 and the rounds on the start date and the two following days.
pub(crate) unsafe extern "thiscall" fn compare_mini_league_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, *mut i16, *mut i16, *mut i32) -> usize>(IDX_MINI_LEAGUE_CREATE_SCHEDULE);
    let t = o(this, stage, rounds, extra, league);
    if t != 0 {
        let days = [0usize, 1, 2].map(|k| read_u16(t + k * 0x41));
        let first = read_u16(this + MINI_LEAGUE_START_DATE);
        let ok = *rounds == 3 && *extra == 0 && days[0] == first && (days[1] == first.wrapping_add(1) || days[1] == 0) && read_u8(t + 4) == 1;
        SCOREBOARD.record(ok, || format!("mini_league_create_schedule({:#x}): days {:?} from {}", this, days, first));
    }
    t
}

/// The mini league table: `league::CLUB_COUNT` rows of `league_table_row::SIZE` (`exe::crt_malloc`; out of memory: the
/// box at line 0xee and 0), row i with club i of `clubs` (or no club when `clubs` is null) (`exe::league_init_table_row`
/// (this, i, club, 0, 0)). Returns 1.
/// Original: `MiniLeague::alloc_table` (0x766bf0, mini_league.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn mini_league_alloc_table(this: usize, clubs: usize) -> u32 {
    let league = League(this);
    let n = read_i16(this + league::CLUB_COUNT) as i32;
    let t = exe::crt_malloc((n * league_table_row::SIZE as i32) as u32);
    league.set_table(t);
    if t == 0 {
        show_error_at(MINI_LEAGUE_FILE, 0xee);
        return 0;
    }
    let mut i = 0i8;
    while (i as i16) < read_i16(this + league::CLUB_COUNT) {
        let club = if clubs != 0 { read_usize(clubs + i as isize as usize * 4) } else { 0 }; // cx05_13: the club of the row
        // simplification: the row goes in a dword whose 3 high bytes are stack leftovers; 0x687430 reads only the byte
        exe::league_init_table_row(league, i as u8 as u32, club, 0, 0);
        i = i.wrapping_add(1);
    }
    1
}

/// Comparer for `mini_league_alloc_table`: only the original (each row allocates its history), then the plan: row i
/// with club i of the list.
pub(crate) unsafe extern "thiscall" fn compare_mini_league_alloc_table(this: usize, clubs: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_MINI_LEAGUE_ALLOC_TABLE);
    let r = o(this, clubs);
    let t = League(this).table();
    if r == 1 && clubs != 0 && t != 0 {
        let n = read_i16(this + league::CLUB_COUNT).clamp(0, 64) as usize;
        let ok = (0..n).all(|i| read_usize(t + i * league_table_row::SIZE) == read_usize(clubs + i * 4) && read_u8(t + i * league_table_row::SIZE + league_table_row::POSITION) == i as u8);
        SCOREBOARD.record(ok, || format!("mini_league_alloc_table({:#x}): the rows do not match the clubs", this));
    }
    r
}

// ---------- cx05_17: the mini league rules and the friendly tournament slot constructor (mini_league.cpp, friendly.cpp) ----------

/// Sets the mini league's rules again (`mini_league_rules` of cx05_13: 9 substitutes named and 9 allowed, one leg, no
/// round draw rules, the promotion bytes cleared and the round table of stage −1; the old round table is not freed).
/// Returns 1.
/// Original: `MiniLeague::set_up_rules` (0x766db0, mini_league.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn mini_league_set_up_rules(this: usize) -> u32 {
    covered!("cx05_17 mini league rules");
    mini_league_rules(this);
    1
}

/// Comparer for `mini_league_set_up_rules`: only the original (the round table allocates), then the plan: 1, one
/// leg, 9 and 9 and a round table.
pub(crate) unsafe extern "thiscall" fn compare_mini_league_set_up_rules(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_MINI_LEAGUE_SET_UP_RULES)(this);
    let ok = r == 1 && read_u16(this + league::LEGS) == 1 && read_u8(this + league::SUBSTITUTES_NAMED) == 9 && read_usize(this + league::ROUND_DATES) != 0;
    SCOREBOARD.record(ok, || format!("mini_league_set_up_rules({:#x}) returned {}", this, r));
    r
}

/// Constructs one friendly tournament slot: the start date (`tournament_slot::START_DATE`) constructed
/// (`exe::date_date_54a110`). Returns the slot. Called by the C runtime's vector constructor over the 127 slots of the
/// friendlies.
/// Original: `friendly_tournament_slot_construct` (0x5c22c0, friendly.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn friendly_tournament_slot_construct(this: usize) -> usize {
    exe::date_date_54a110(this + tournament_slot::START_DATE); // cx05_17: the slot's start date
    this
}

/// Comparer for `friendly_tournament_slot_construct`: side by side on the slot's date (the Date constructor only writes
/// it).
pub(crate) unsafe extern "thiscall" fn compare_friendly_tournament_slot_construct(this: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_FRIENDLY_TOURNAMENT_SLOT_CONSTRUCT);
    let (r, c, same, mo, mr) = crate::comparison::side_by_side_light(&[(this, 0x10)], || o(this), || friendly_tournament_slot_construct(this));
    SCOREBOARD.record(same && r == c, || format!("friendly_tournament_slot_construct({:#x}) original={:x?} rust={:x?}", this, mo, mr));
    r
}

// ---------- cx05_21: the friendly tournament invitations and the replacement of a declined invitee (friendly.cpp) ----------

/// Queues a friendly tournament on the pending list and sends its invitations.
///
/// Without the pending list (`friendly::PENDING_TOURNAMENT_LIST`) a new one (`alloc_empty_list`; out of memory: the box
/// at line 0x944 and nothing more). The tournament pointer is taken off the list (`exe::llist_remove` with a pointer to
/// it) and added at its end (`exe::llist_add_tail`, 4 bytes). Then each invited club of places 1 to
/// `tournament_slot::TEAM_COUNT` − 1 (place 0 is the host) still pending (`tournament_slot::INVITE_PENDING` 1) and run
/// by a human manager (`club_has_human_manager`) gets the pending mark 2 and the invitation news (`exe::new_newsitem`
/// type 9; slots 0 the host's id, 1 the club's id, 2 the slot index (`tournament_slot::SLOT_INDEX`, signed), 3 the
/// pending mark, 5 the start day (signed), 6 the start year; `exe::news_send_to_club_manager` to the club).
/// Original: `Friendly::send_tournament_invitations` (0x5c5310, friendly.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn send_tournament_invitations(this: usize, tournament: usize) {
    let friendly = Friendly(this);
    if friendly.pending_tournament_list().is_null() {
        let list = alloc_empty_list();
        write_usize(this + friendly::PENDING_TOURNAMENT_LIST, list);
        if list == 0 {
            return show_error_at(0x9cd0a0, 0x944);
        }
    }
    let pointer = tournament;
    exe::llist_remove(friendly.pending_tournament_list(), (&pointer) as *const usize as usize);
    exe::llist_add_tail(friendly.pending_tournament_list(), (&pointer) as *const usize as usize, 4);
    let mut k = 1i8;
    while (k as i16) < read_i16(tournament + tournament_slot::TEAM_COUNT) {
        let place = k as usize;
        let club = read_usize(tournament + tournament_slot::INVITED_CLUBS + place * 4);
        if club != 0 && read_u8(tournament + tournament_slot::INVITE_PENDING + place) == 1 && club_has_human_manager(club) {
            covered!("cx05_21 tournament invitation sent");
            write_u8(tournament + tournament_slot::INVITE_PENDING + place, 2); // cx05_21: the invitation is out
            let mut news = [0u32; 0x38];
            let n = news.as_mut_ptr() as usize;
            exe::new_newsitem(n, 9, 0);
            exe::newsitem_set_slot(n, 0, read_u32(read_usize(tournament + tournament_slot::HOST)));
            exe::newsitem_set_slot(n, 1, read_u32(club));
            exe::newsitem_set_slot(n, 2, read_i8(tournament + tournament_slot::SLOT_INDEX) as i32 as u32);
            exe::newsitem_set_slot(n, 3, read_i8(tournament + tournament_slot::INVITE_PENDING + place) as i32 as u32);
            exe::newsitem_set_slot(n, 5, read_i16(tournament + tournament_slot::START_DATE) as i32 as u32);
            exe::newsitem_set_slot(n, 6, read_u16(tournament + tournament_slot::START_DATE + 2) as u32);
            exe::news_send_to_club_manager(read_usize(G_NEWS), n, club);
        }
        k = k.wrapping_add(1);
    }
}

/// Comparer for `send_tournament_invitations`: the list moves and the news go out (they cannot run twice); only the
/// original, then the plan: the tournament is on the pending list and no human-run invitee is left with mark 1.
pub(crate) unsafe extern "thiscall" fn compare_send_tournament_invitations(this: usize, tournament: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_SEND_TOURNAMENT_INVITATIONS)(this, tournament);
    let list = Friendly(this).pending_tournament_list();
    let queued = list_item_ids(list.addr()).contains(&(tournament as u32));
    let n = read_i16(tournament + tournament_slot::TEAM_COUNT).clamp(0, 5) as usize;
    let left = (1..n).any(|k| {
        let club = read_usize(tournament + tournament_slot::INVITED_CLUBS + k * 4);
        club != 0 && read_u8(tournament + tournament_slot::INVITE_PENDING + k) == 1 && club_has_human_manager(club)
    });
    SCOREBOARD.record(queued && !left, || format!("send_tournament_invitations({:#x}): queued {}, human invitee left pending {}", tournament, queued, left));
}

/// A club's reputation band for the friendly tournaments: the reputation (`club::REPUTATION`, signed) / 500.
fn reputation_band(reputation: i16) -> i32 {
    reputation as i32 / 500
}

/// Picks the replacement for place `place` of `tournament` (its invited clubs) after a refusal.
///
/// With a national team as host (`exe::database_is_national_team`): among the nations of the host nation's region
/// (`nation::CONTINENT` of the host's `club::NATION`) whose reputation (`nation::REPUTATION`) is not above the host's
/// band (its reputation / 500 + 1), each one's score is a random 0 to 4 (`exe::utils_random`(5)) plus its reputation
/// − 2 (bytes); the best score so far takes the place (its national team, `exe::database_get_national_team`), and the
/// search ends once the best score is above the host's band − 4. With a club as host: among the clubs of the host's
/// nation, each one's score is a random 0 to 4 plus its own band (its reputation / 500) − 2; a score not above the
/// host's band and above the best so far takes the place, the best becoming the club's band (not the score), with the
/// same early end. With a candidate, it goes into `tournament_slot::INVITED_CLUBS`[place]; otherwise nothing changes.
/// Original: `Friendly::pick_replacement_invitee` (0x5c6350, friendly.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn pick_replacement_invitee(_this: usize, tournament: usize, place: u32) {
    let host = Club(read_usize(tournament + tournament_slot::HOST));
    let host_band = (reputation_band(read_i16(host.addr() + club::REPUTATION)) + 1) as i8;
    let (mut best, mut best_band) = (0usize, 0i8);
    if exe::database_is_national_team(host) != 0 {
        let region = host.nation().continent();
        let mut i = 0i16;
        while (i as i32) < read_i32(G_NATION_COUNT) {
            let nation = Nation(read_usize(G_NATION_TABLE) + i as isize as usize * nation::SIZE);
            if nation.continent() == region && read_i16(nation.addr() + nation::REPUTATION) <= host_band as i16 {
                let score = (exe::utils_random(5) as u8).wrapping_add(read_u8(nation.addr() + nation::REPUTATION).wrapping_sub(2)) as i8; // cx05_21: the nation's draw
                if score > best_band {
                    best = exe::database_get_national_team(nation);
                    best_band = score;
                }
                if best_band as i32 > host_band as i32 - 4 {
                    break;
                }
            }
            i = i.wrapping_add(1);
        }
    } else {
        let nation = host.nation().addr();
        let mut i = 0i16;
        while (i as i32) < read_i32(G_CLUB_COUNT) {
            let club = club_at(i as isize);
            if club.nation().addr() == nation {
                let band = reputation_band(read_i16(club.addr() + club::REPUTATION)) as u8;
                let score = (exe::utils_random(5) as u8).wrapping_add(band.wrapping_sub(2)) as i8;
                if score <= host_band {
                    if score > best_band {
                        best = club.addr();
                        best_band = band as i8; // cx05_21: the club's band, not its score
                    }
                    if best_band as i32 > host_band as i32 - 4 {
                        break;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
    if best != 0 {
        covered!("cx05_21 replacement invitee");
        write_usize(tournament + tournament_slot::INVITED_CLUBS + (place as u8 as i8 as isize as usize) * 4, best);
    }
}

/// Comparer for `pick_replacement_invitee`: it draws at random, so only the original runs; then the plan: the place
/// holds a club or national team that is not the host.
pub(crate) unsafe extern "thiscall" fn compare_pick_replacement_invitee(this: usize, tournament: usize, place: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_PICK_REPLACEMENT_INVITEE)(this, tournament, place);
    let picked = read_usize(tournament + tournament_slot::INVITED_CLUBS + (place as u8 as i8 as isize as usize) * 4);
    SCOREBOARD.record(picked != read_usize(tournament + tournament_slot::HOST) || picked == 0, || format!("pick_replacement_invitee({:#x}, {}): the host invited itself", tournament, place as u8));
}

// ---------- cx10_5: the finance boost, stand closed and financial crisis news (fin_prm.cpp, finance.CPP) ----------

/// A local news item of `kind` (`exe::new_newsitem` with 0) with the club id in data slot 0, as the finance news
/// posters build it; the 0xe0-byte frame of the original's local NewsItem.
unsafe fn finance_news_item(n: &mut [u8; 0xe0], kind: u32, club_id: u32) -> usize {
    let p = n.as_mut_ptr() as usize;
    exe::new_newsitem(p, kind, 0);
    exe::newsitem_set_slot(p, 0, club_id);
    p
}

/// Posts the board finance news 0x1779 (slots: 0 the club id, 1 `amount`, 2 `budget`, 3 `kind` as a signed byte).
/// Nothing is sent for a club of professional status 3. A takeover (kind 2) or a PLC flotation (kind 7) of a club with a
/// nation goes to every manager of the nation (`exe::news_send_to_nation_managers`); any other goes to the club's
/// manager (`exe::news_send_to_club_manager`).
///
/// SEH frame only for the local news item, no destructor on the normal path. Called from the finance boost
/// (`try_finance_boost_event`), the board takeover and the cash injection. `exe::new_newsitem` (lea ecx, local; push 0;
/// push 0x1779 -> thiscall, ret 8), `exe::newsitem_set_slot` (2 pushes -> thiscall, ret 8), the two senders (ecx =
/// `[G_NEWS]`; 2 pushes -> thiscall, ret 8).
/// Original: `finance_post_finance_boost_news` (0x59f300, fin_prm.cpp (finance.CPP), thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn finance_post_finance_boost_news(_this: usize, club: usize, amount: u32, budget: u32, kind: u32) {
    let club = Club(club);
    let kind = kind as u8 as i8;
    let mut n = [0u8; 0xe0];
    let p = finance_news_item(&mut n, 0x1779, read_u32(club.addr()));
    exe::newsitem_set_slot(p, 1, amount);
    exe::newsitem_set_slot(p, 2, budget);
    exe::newsitem_set_slot(p, 3, kind as i32 as u32);
    if club.professional_status() == 3 {
        return;
    }
    if (kind == 2 || kind == 7) && !club.nation().is_null() {
        covered!("cx10_5 boost news to the nation");
        exe::news_send_to_nation_managers(read_usize(G_NEWS), p, club.nation());
    } else {
        exe::news_send_to_club_manager(read_usize(G_NEWS), p, club);
    }
}

/// Posts the news 0x177a that the safety inspector closed part of the ground (slots: 0 the club id, 1 the stadium id or
/// -1 without a stadium, 2 `seats` as a signed word, 3 `kind` as a signed byte) to the club's manager.
///
/// SEH frame only for the local news item, no destructor on the normal path. Called from the week's finance events
/// (`process_club_finance_events`, squeeze above 50). `exe::new_newsitem`, `exe::newsitem_set_slot` and
/// `exe::news_send_to_club_manager` as in the boost news.
/// Original: `finance_post_stand_closed_news` (0x59f900, fin_prm.cpp (finance.CPP), thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn finance_post_stand_closed_news(_this: usize, club: usize, seats: u32, kind: u32) {
    let club = Club(club);
    let mut n = [0u8; 0xe0];
    let p = finance_news_item(&mut n, 0x177a, read_u32(club.addr()));
    let stadium = club.stadium();
    exe::newsitem_set_slot(p, 1, if stadium.is_null() { 0xffff_ffff } else { read_u32(stadium.addr()) });
    exe::newsitem_set_slot(p, 2, seats as u16 as i16 as i32 as u32);
    exe::newsitem_set_slot(p, 3, kind as u8 as i8 as i32 as u32);
    exe::news_send_to_club_manager(read_usize(G_NEWS), p, club);
}

/// Posts the news 0x177b that the club is in financial crisis (slots: 0 the club id, 1 the wording, random(2) as a
/// signed word) to the club's manager.
///
/// SEH frame only for the local news item, no destructor on the normal path. Called from the week's finance events
/// (`process_club_finance_events`, finance band -2). `exe::utils_random` (push 2; add esp, 4 -> cdecl).
/// Original: `finance_post_financial_crisis_news` (0x59fc60, fin_prm.cpp (finance.CPP), thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn finance_post_financial_crisis_news(_this: usize, club: usize) {
    covered!("cx10_5 financial crisis news");
    let mut n = [0u8; 0xe0];
    let p = finance_news_item(&mut n, 0x177b, read_u32(club));
    let wording = exe::utils_random(2) as u16 as i16 as i32;
    exe::newsitem_set_slot(p, 1, wording as u32);
    exe::news_send_to_club_manager(read_usize(G_NEWS), p, club);
}

/// Comparers: the posters send news (they cannot run twice); only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_finance_post_finance_boost_news(this: usize, club: usize, amount: u32, budget: u32, kind: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32)>(IDX_FINANCE_POST_FINANCE_BOOST_NEWS)(this, club, amount, budget, kind)
}

pub(crate) unsafe extern "thiscall" fn compare_finance_post_stand_closed_news(this: usize, club: usize, seats: u32, kind: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_FINANCE_POST_STAND_CLOSED_NEWS)(this, club, seats, kind)
}

pub(crate) unsafe extern "thiscall" fn compare_finance_post_financial_crisis_news(this: usize, club: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_FINANCE_POST_FINANCIAL_CRISIS_NEWS)(this, club)
}

// ---------- cx10_6: the receivers appeased and ground upgrade plans news and the Date-led record constructor ----------

/// Posts the news 0x1783 that the club's bankers are satisfied (slot 0 the club id) to the club's manager.
///
/// SEH frame only for the local news item, no destructor on the normal path. Called from the week's finance events
/// (`leave_crisis`, out of the crisis). `exe::new_newsitem` (lea ecx, local; push 0; push 0x1783 -> thiscall, ret 8),
/// `exe::newsitem_set_slot` (thiscall, ret 8), `exe::news_send_to_club_manager` (ecx = `[G_NEWS]`; push club; push
/// &local -> thiscall, ret 8) with the club of the id (`club_at`).
/// Original: `finance_post_receivers_appeased_news` (0x5a02f0, fin_prm.cpp (finance.CPP), thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn finance_post_receivers_appeased_news(_this: usize, club_id: u32) {
    covered!("cx10_6 receivers appeased news");
    let mut n = [0u8; 0xe0];
    let p = n.as_mut_ptr() as usize;
    exe::new_newsitem(p, 0x1783, 0);
    exe::newsitem_set_slot(p, 0, club_id);
    exe::news_send_to_club_manager(read_usize(G_NEWS), p, club_at(club_id as i32 as isize));
}

/// Posts the news 0x1780 that the board plans to enlarge or redevelop the ground so the club can enter a competition
/// (slots: 0 the club id, 1 `comp`, 2 `kind` as a signed byte) to the club's manager.
///
/// SEH frame only for the local news item, no destructor on the normal path. Called twice from the stadium upgrade for
/// a league's minimums (`Finance::upgrade_stadium_for_league`, 0x599e00). Calls as in the receivers news.
/// Original: `finance_post_ground_upgrade_plans_news` (0x5a0410, fin_prm.cpp (finance.CPP), thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn finance_post_ground_upgrade_plans_news(_this: usize, club_id: u32, comp: u32, kind: u32) {
    let mut n = [0u8; 0xe0];
    let p = n.as_mut_ptr() as usize;
    exe::new_newsitem(p, 0x1780, 0);
    exe::newsitem_set_slot(p, 0, club_id);
    exe::newsitem_set_slot(p, 1, comp);
    exe::newsitem_set_slot(p, 2, kind as u8 as i8 as i32 as u32);
    exe::news_send_to_club_manager(read_usize(G_NEWS), p, club_at(club_id as i32 as isize));
}

/// Default-constructs a record that starts with a Date (the 16-byte fixed fixture and the other Date-led records that
/// share this constructor): the leading Date's default (`exe::date_date_54a110`), and returns the record.
/// Original: `FixedFixture::FixedFixture` (0x645800, ita_ser_a.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn new_fixed_fixture(this: usize) -> usize {
    exe::date_date_54a110(this);
    this
}

/// Comparers: the posters send news (they cannot run twice), only the original runs; the constructor side by side,
/// the original on the record and the copy on a local 16-byte record (the Date's 8 bytes and the return).
pub(crate) unsafe extern "thiscall" fn compare_finance_post_receivers_appeased_news(this: usize, club_id: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32)>(IDX_FINANCE_POST_RECEIVERS_APPEASED_NEWS)(this, club_id)
}

pub(crate) unsafe extern "thiscall" fn compare_finance_post_ground_upgrade_plans_news(this: usize, club_id: u32, comp: u32, kind: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32)>(IDX_FINANCE_POST_GROUND_UPGRADE_PLANS_NEWS)(this, club_id, comp, kind)
}

pub(crate) unsafe extern "thiscall" fn compare_new_fixed_fixture(this: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_NEW_FIXED_FIXTURE)(this);
    let mut local = [0u8; 16];
    let lp = local.as_mut_ptr() as usize;
    let c = new_fixed_fixture(lp);
    let original = core::slice::from_raw_parts(this as *const u8, 8);
    SCOREBOARD.record(r == this && c == lp && original == &local[..8],
        || format!("new_fixed_fixture({:#x}): original {:x?} rust {:x?}", this, original, &local[..8]));
    r
}

// ---------- cx10_7: the texts of the stand closed, works cancelled and financial crisis news (fin_prm.cpp, finance.CPP) ----------

/// The size of the local text buffer of the finance news text writers (`_chkstk` 0x1388).
const FINANCE_TEXT_SIZE: usize = 0x1388;

/// Runs `write` on a zeroed local text buffer of the finance news writers and gives it to Text `out`
/// (`exe::text_set_string`). A line the original never formats leaves its stack buffer as it was; the copy leaves it
/// empty (see each writer's defect).
unsafe fn finance_news_text(out: usize, write: impl FnOnce(usize)) {
    let mut text = [0u8; FINANCE_TEXT_SIZE];
    let tp = text.as_mut_ptr() as usize;
    write(tp);
    exe::text_set_string(out, tp as *const u8);
}

/// A club's long name and its gender byte (signed), as the finance news texts pass them.
pub(crate) unsafe fn club_long_name(id: u32) -> (usize, u32) {
    let club = club_at(id as i32 as isize);
    (club.addr() + club::NAME, club.gender_name() as i8 as i32 as u32)
}

/// A stadium's name and its gender byte (signed), from the stadium table (`G_STADIUM_TABLE`, `stadium::SIZE`).
pub(crate) unsafe fn stadium_name(id: u32) -> (usize, u32) {
    let s = read_usize(G_STADIUM_TABLE).wrapping_add((id as i32 as isize as usize).wrapping_mul(stadium::SIZE));
    (s + stadium::NAME, read_u8(s + stadium::GENDER_NAME) as i8 as i32 as u32)
}

/// Writes the headline or the body of the news that the safety inspector closed part of the ground (slots: 1 the
/// stadium id or -1, 2 the seats, 3 the kind as a signed byte).
///
/// The headline: "Stand closed" with a kind, else "Terracing closed due to lack of maintainance". The body: with a
/// stadium, a kind and seating (`stadium::SEATING_CAPACITY`), the west stand closed, seating reduced by the seats; a
/// kind and no seating, the north stand closed and no seats left; no kind, the east terrace closed and the capacity
/// (`stadium::CAPACITY`) minus the seats. Without a stadium: a kind, by the seating of the record before the table (see
/// the defect), the west stand with the kind as the number, or the north stand; no kind, the west stand and no seats
/// left. No links.
/// Defect of the original: without a stadium (id -1) the body reads the seating of the record before the stadium table
/// (`[G_STADIUM_TABLE] - 0xe`) and prints the kind (1) as the remaining seating.
/// Original: `FinanceTable::write_stand_closed_news_text` (0x59f9c0, fin_prm.cpp (finance.CPP), thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_stand_closed_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    finance_news_text(out, |buf| {
        if full == 0 {
            if exe::newsitem_get_slot(news, 3) != 0 {
                fmt(buf, 0x9c9300); // "Stand closed"
            } else {
                fmt(buf, 0x9c92d0); // "Terracing closed due to lack of maintainance"
            }
            return;
        }
        let stadium_id = exe::newsitem_get_slot(news, 1) as i32;
        let seats = exe::newsitem_get_slot(news, 2) as i32;
        let kind = exe::newsitem_get_slot(news, 3) as u8 as i8 as i32;
        if stadium_id != -1 {
            let s = Stadium(read_usize(G_STADIUM_TABLE).wrapping_add((stadium_id as isize as usize).wrapping_mul(stadium::SIZE)));
            if kind != 0 {
                if s.seating_capacity() != 0 {
                    fmt(buf, 0x9c9250, seats); // the west stand, seating reduced by <seats>
                } else {
                    fmt(buf, 0x9c9158); // the north stand, no seats remaining
                }
            } else if !s.is_null() {
                covered!("cx10_7 east terrace closed");
                fmt(buf, 0x9c91cc, s.capacity().wrapping_sub(seats)); // the east terrace, capacity down to <n>
            } else {
                fmt(buf, 0x9c9158);
            }
        } else if kind != 0 {
            if read_i32(read_usize(G_STADIUM_TABLE).wrapping_sub(0xe)) != 0 {
                fmt(buf, 0x9c90d0, kind); // the west stand, seating down to <kind>
            } else {
                fmt(buf, 0x9c9064); // the north stand, no seats remaining
            }
        } else {
            fmt(buf, 0x9c8ff0); // the west stand, no seats remaining
        }
    });
}

/// Writes the headline or the body of the news that stadium or training works are shelved, cancelled or refused
/// (slots: 1 the subject, 2 the reason).
///
/// Subjects 1 to 4 and 6 are the stadium, any other the training ground. The headline: for the stadium, reason 0
/// "Stadium Expansion plans shelved", 1 "Stadium Expansion cancelled", other "Local council blocks planning
/// permission"; else "Training ground improvements cancelled". The body: for the stadium, reason 0 or 1 the expansion
/// on hold for lack of funding, other the planning permission denied; else the training plans cancelled for lack of
/// funds. Both slots are read for the headline too. No links.
/// Original: `FinanceTable::write_works_cancelled_news_text` (0x59fb90, fin_prm.cpp (finance.CPP), thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_works_cancelled_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    let subject = exe::newsitem_get_slot(news, 1) as i32;
    let reason = exe::newsitem_get_slot(news, 2) as i32;
    let stadium = subject > 0 && (subject <= 4 || subject == 6);
    finance_news_text(out, |buf| {
        if full == 0 {
            let line = match (stadium, reason) {
                (true, 0) => 0x9c9484, // "Stadium Expansion plans shelved"
                (true, 1) => 0x9c94a4, // "Stadium Expansion cancelled"
                (true, _) => 0x9c94c0, // "Local council blocks planning permission"
                (false, _) => 0x9c945c, // "Training ground improvements cancelled"
            };
            fmt(buf, line);
        } else if stadium {
            covered!("cx10_7 stadium works cancelled body");
            fmt(buf, if (0..=1).contains(&reason) { 0x9c93f0 } else { 0x9c9370 });
        } else {
            fmt(buf, 0x9c9310); // the training plans cancelled
        }
    });
}

/// Writes the headline or the body of the financial crisis news (slots: 0 the club id, 1 the wording as a signed word).
///
/// The headline: "Receivers called in" with a wording, else "Club in financial crisis". The body: wording 0, the
/// club's board called an emergency meeting; 1, receivers appointed (both: the club can no longer refuse offers); the
/// club's link (long name, 0x7d5) is added before the text is set.
/// Defect of the original: a wording other than 0 or 1 formats nothing and the text is whatever its stack buffer held
/// (the wording is random(2), so it never happens); the copy leaves it empty.
/// Original: `FinanceTable::write_financial_crisis_news_text` (0x59fcf0, fin_prm.cpp (finance.CPP), thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_financial_crisis_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    let mut text = [0u8; FINANCE_TEXT_SIZE];
    let buf = text.as_mut_ptr() as usize;
    if full == 0 {
        if exe::newsitem_get_slot(news, 1) as u16 != 0 {
            fmt(buf, 0x9c96a4); // "Receivers called in"
        } else {
            fmt(buf, 0x9c9688); // "Club in financial crisis"
        }
    } else {
        let id = exe::newsitem_get_slot(news, 0);
        let wording = exe::newsitem_get_slot(news, 1) as u16 as i16;
        let (name, g) = club_long_name(id);
        match wording {
            0 => fmt(buf, 0x9c94ec, g, g, name), // the emergency board meeting
            1 => fmt(buf, 0x9c95c4, g, g, name), // the receivers appointed
            _ => 0,
        };
        let club = club_at(id as i32 as isize);
        exe::text_add_link(out, (club.addr() + club::NAME) as *const u8, 0x7d5, club);
    }
    exe::text_set_string(out, buf as *const u8);
}

pub(crate) unsafe extern "thiscall" fn compare_write_stand_closed_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_STAND_CLOSED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_stand_closed_news_text(this, news, full, t),
        || format!("write_stand_closed_news_text(news {:#x}, full {})", news, full));
}

pub(crate) unsafe extern "thiscall" fn compare_write_works_cancelled_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_WORKS_CANCELLED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_works_cancelled_news_text(this, news, full, t),
        || format!("write_works_cancelled_news_text(news {:#x}, full {})", news, full));
}

pub(crate) unsafe extern "thiscall" fn compare_write_financial_crisis_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_FINANCIAL_CRISIS_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_financial_crisis_news_text(this, news, full, t),
        || format!("write_financial_crisis_news_text(news {:#x}, full {})", news, full));
}

// ---------- cx10_8: the texts of the dividend, stadium works and club relocation news (fin_prm.cpp, finance.CPP) ----------

/// Writes the headline or the body of the shareholder dividend news (slots: 1 the amount, 2 the PLC flag as a byte).
///
/// The headline: "Shareholders dividend payout". The body: the board announces dividends totalling the amount, shown
/// through `Cash::get_display_amount` (flags 4) and `cash_format_money` (0x3e8 bytes, flags 4). Both slots are read;
/// the PLC flag picks between two calls with the same line, so it changes nothing. No links. The text goes through a
/// local buffer (`FINANCE_TEXT_SIZE`).
/// Original: `FinanceTable::write_dividend_news_text` (0x59feb0, fin_prm.cpp (finance.CPP), thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_dividend_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    finance_news_text(out, |buf| {
        if full == 0 {
            fmt(buf, 0x9c9720); // "Shareholders dividend payout"
            return;
        }
        let amount = exe::newsitem_get_slot(news, 1);
        let _plc = exe::newsitem_get_slot(news, 2) as u8;
        let mut money = [0u8; 0x3e8];
        let mp = money.as_mut_ptr() as usize;
        exe::cash_format_money(mp, 0x3e8, exe::cash_get_display_amount(&amount, 4), 4);
        fmt(buf, 0x9c96b8, mp); // "The board have announced dividends totalling <amount> ..."
    });
}

/// Writes the headline or the body of the stadium works news (slots: 1 the number, 2 the kind as a signed byte).
///
/// The headline by kind: 4 "Stadium purchase announced", 5 "Shock stadium sale announced", 6 "Undersoil heating
/// installed", 7 "Stadium Facilities reduced", 8 "Training facility upgraded", any other "Stadium expansion plans
/// announced". The body by kind: 1 the stadium enlarged by the number of seats, 2 the standing area for that many
/// supporters, 3 that many seats installed, 4 the purchase, 5 the sale and 6 the undersoil heating of the stadium whose
/// id is the number (its name), 7 the heating failed and not repaired, 8 the training facilities completed. No links.
/// Defect of the original: a body kind outside 1..8 formats nothing and the text is whatever its stack buffer held; the
/// copy leaves it empty.
/// Original: `FinanceTable::write_stadium_works_news_text` (0x5a0050, fin_prm.cpp (finance.CPP), thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_stadium_works_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    finance_news_text(out, |buf| {
        if full == 0 {
            let line = match exe::newsitem_get_slot(news, 2) as u8 as i8 {
                4 => 0x9c9b9c, // "Stadium purchase announced"
                5 => 0x9c9bb8, // "Shock stadium sale announced"
                6 => 0x9c9b80, // "Undersoil heating installed"
                7 => 0x9c9bd8, // "Stadium Facilities reduced"
                8 => 0x9c9b64, // "Training facility upgraded"
                _ => 0x9c9b40, // "Stadium expansion plans announced"
            };
            fmt(buf, line);
            return;
        }
        let number = exe::newsitem_get_slot(news, 1);
        let kind = exe::newsitem_get_slot(news, 2) as u8 as i8;
        match kind {
            1 => fmt(buf, 0x9c987c, number), // enlarge the stadium by <n> seats
            2 => fmt(buf, 0x9c9800, number), // the standing area for <n> more supporters
            3 => fmt(buf, 0x9c97ac, number), // install <n> seats
            4 | 5 | 6 => {
                covered!("cx10_8 stadium works body with the stadium");
                let (name, g) = stadium_name(number);
                let line = match kind {
                    4 => 0x9c98cc, // the purchase
                    5 => 0x9c9958, // the sale
                    _ => 0x9c9a00, // the undersoil heating
                };
                fmt(buf, line, g, g, name)
            }
            7 => fmt(buf, 0x9c9ac8), // the heating failed
            8 => fmt(buf, 0x9c9740), // the training facilities completed
            _ => 0,
        };
    });
}

/// Writes the headline or the body of the club relocation news (slots: 0 the club id, 1 read and unused, 2 the stadium
/// id).
///
/// The headline: "Club relocation plans completed". The body: the club's board (long name) announces the move to its
/// new stadium (name). No links.
/// Original: `FinanceTable::write_club_relocation_news_text` (0x5a0230, fin_prm.cpp (finance.CPP), thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_club_relocation_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    finance_news_text(out, |buf| {
        if full == 0 {
            fmt(buf, 0x9c9cf0); // "Club relocation plans completed"
            return;
        }
        let club_id = exe::newsitem_get_slot(news, 0);
        exe::newsitem_get_slot(news, 1);
        let stadium_id = exe::newsitem_get_slot(news, 2);
        let (sname, sg) = stadium_name(stadium_id);
        let (cname, cg) = club_long_name(club_id);
        fmt(buf, 0x9c9bf4, cg, cg, sg, sg, cname, sname); // the club's move to its new stadium
    });
}

pub(crate) unsafe extern "thiscall" fn compare_write_dividend_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_DIVIDEND_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_dividend_news_text(this, news, full, t),
        || format!("write_dividend_news_text(news {:#x}, full {})", news, full));
}

pub(crate) unsafe extern "thiscall" fn compare_write_stadium_works_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_STADIUM_WORKS_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_stadium_works_news_text(this, news, full, t),
        || format!("write_stadium_works_news_text(news {:#x}, full {})", news, full));
}

pub(crate) unsafe extern "thiscall" fn compare_write_club_relocation_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_CLUB_RELOCATION_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_club_relocation_news_text(this, news, full, t),
        || format!("write_club_relocation_news_text(news {:#x}, full {})", news, full));
}

// ---------- cx10_9: the texts of the receivers appeased and ground upgrade plans news (fin_prm.cpp, finance.CPP) ----------

/// Writes the headline or the body of the news that the club's bankers are satisfied (slot 0 the club id).
///
/// The headline: "Receivers appeased". The body: the club's bankers (long name) let it refuse and negotiate transfer
/// offers again. No links.
/// Original: `FinanceTable::write_receivers_appeased_news_text` (0x5a0380, fin_prm.cpp (finance.CPP), thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_receivers_appeased_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    finance_news_text(out, |buf| {
        if full == 0 {
            fmt(buf, 0x9c9da0); // "Receivers appeased"
            return;
        }
        let (name, g) = club_long_name(exe::newsitem_get_slot(news, 0));
        fmt(buf, 0x9c9d10, g, g, name); // the bankers let the club refuse offers again
    });
}

/// Writes the headline or the body of the news that the board plans to enlarge or redevelop the ground to enter a
/// competition (slots: 1 the club competition id, 2 the kind as a signed byte).
///
/// The headline: "Stadium expansion plans announced". The body: kind 0, plans to redevelop the stadium; 1, to enlarge
/// it; both to allow entry into the competition (long name and gender from the club competition table
/// `G_CLUB_COMP_TABLE`, 0x6b bytes a record). No links.
/// Defect of the original: a kind other than 0 or 1 formats nothing and the text is whatever its stack buffer held; the
/// copy leaves it empty.
/// Original: `FinanceTable::write_ground_upgrade_plans_news_text` (0x5a04c0, fin_prm.cpp (finance.CPP), thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_ground_upgrade_plans_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    finance_news_text(out, |buf| {
        if full == 0 {
            fmt(buf, 0x9c9b40); // "Stadium expansion plans announced"
            return;
        }
        let comp_id = exe::newsitem_get_slot(news, 1);
        let kind = exe::newsitem_get_slot(news, 2) as u8 as i8;
        let comp = read_usize(G_CLUB_COMP_TABLE).wrapping_add((comp_id as i32 as isize as usize).wrapping_mul(0x6b)); // the club competition record size
        let (name, g) = (comp + competition::NAME, read_u8(comp + competition::GENDER_NAME) as i8 as i32 as u32);
        match kind {
            0 => fmt(buf, 0x9c9db4, g, g, name), // redevelop the stadium to enter <comp>
            1 => fmt(buf, 0x9c9e34, g, g, name), // enlarge the stadium to enter <comp>
            _ => 0,
        };
    });
}

pub(crate) unsafe extern "thiscall" fn compare_write_receivers_appeased_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_RECEIVERS_APPEASED_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_receivers_appeased_news_text(this, news, full, t),
        || format!("write_receivers_appeased_news_text(news {:#x}, full {})", news, full));
}

pub(crate) unsafe extern "thiscall" fn compare_write_ground_upgrade_plans_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_GROUND_UPGRADE_PLANS_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_ground_upgrade_plans_news_text(this, news, full, t),
        || format!("write_ground_upgrade_plans_news_text(news {:#x}, full {})", news, full));
}

// ---------- cx15_2: the UEFA seeding: a nation's season points, its European places and the registration deadlines ----------

/// Adds `points` (a signed byte) to the season points (`uefa_seeding_nation::SEASON_POINTS`, a word) of a nation's
/// seeding entry. The entry is found through the nation's national team (`exe::database_get_national_team`, cdecl):
/// its seeding rank (`club::EURO_SEEDING`, a signed byte, the position written by `roll_coefficients`) indexes the
/// 0x12-byte entries from `this`. Returns the address of the points word.
///
/// Called by the European cups for each club result (`exe::uefaseeding_add_nation_points` on `G_UEFA_SEEDING`).
/// Original: `UefaSeeding::add_nation_points` (0x9058b0, uefa_seeding.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn uefa_seeding_add_nation_points(this: usize, nation: usize, points: u32) -> usize {
    covered!("cx15_2 nation points");
    let team = Club(exe::database_get_national_team(nation));
    let at = seeding_nation_entry(this, team.euro_seeding() as i8 as i32) + uefa_seeding_nation::SEASON_POINTS;
    write_i16(at, read_i16(at).wrapping_add(points as u8 as i8 as i16));
    at
}

/// A nation's Champions League and UEFA Cup places: both 1 first (the UEFA Cup one written first), then every seeding
/// entry (the count, `uefa_seeding::NATION_COUNT`, a signed byte read again on each pass) whose nation (+4) is `nation`
/// overwrites them with its `uefa_seeding_nation::CHAMPIONS_LEAGUE_PLACES` and `uefa_seeding_nation::UEFA_CUP_PLACES`
/// (the last match wins; a nation outside the table keeps 1 and 1).
/// Original: `UefaSeeding::get_nation_places` (0x905c60, uefa_seeding.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn uefa_seeding_get_nation_places(this: usize, nation: usize, champions_league: *mut i8, uefa_cup: *mut i8) {
    *uefa_cup = 1;
    *champions_league = 1;
    let mut i = 0i32;
    while i < read_i8(this + uefa_seeding::NATION_COUNT) as i32 {
        let e = seeding_nation_entry(this, i);
        if read_usize(e + 4) == nation {
            covered!("cx15_2 nation places");
            *champions_league = read_i8(e + uefa_seeding_nation::CHAMPIONS_LEAGUE_PLACES);
            *uefa_cup = read_i8(e + uefa_seeding_nation::UEFA_CUP_PLACES);
        }
        i += 1;
    }
}

/// `SQUAD_MANAGER::process_euro_registration` (thiscall(step), ret 4; already Rust, called through the exe).
const FN_SQUAD_MANAGER_PROCESS_EURO_REGISTRATION: usize = 0x85a9b0;

/// The European registration step of today, if any: 1 on 4 July, 2 on 1 August, 3 on 2 January except in 2001. Each
/// date is built with `make_date_dword` (Date::Date) in the game's year (`G_CURRENT_DATE_YEAR`) with the weekday the
/// original passes (4, 4 and 1), all three before any test, and compared with today (`G_CURRENT_DATE`) by year and day.
unsafe fn registration_deadline_step() -> Option<u32> {
    let year = read_u16(G_CURRENT_DATE_YEAR) as u32;
    let qualifying = make_date_dword(4, 7, year, 4);
    let group_stage = make_date_dword(1, 8, year, 4);
    let knockout = make_date_dword(2, 1, year, 1);
    if is_date_today(qualifying, G_CURRENT_DATE) {
        Some(1)
    } else if is_date_today(group_stage, G_CURRENT_DATE) {
        Some(2)
    } else if is_date_today(knockout, G_CURRENT_DATE) && read_i16(G_CURRENT_DATE_YEAR) != 0x7d1 {
        Some(3)
    } else {
        None
    }
}

/// The European squad registration deadlines: on each of the three dates of `registration_deadline_step` the squad
/// manager (`G_SQUAD_MANAGER`) runs the registration of that step (`SQUAD_MANAGER::process_euro_registration`, which
/// picks the registered players of every club in the Champions League, the UEFA Cup and the Intertoto and sends the
/// human managers the registration news). Any other day, nothing. `this` is not read.
///
/// Called by the daily pass of the UEFA seeding (`update_season` with `diario`). SEH frame only for the three local
/// dates.
/// Original: `uefa_check_registration_deadlines` (0x9058e0, uefa_seeding.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn uefa_check_registration_deadlines(_this: usize) {
    if let Some(step) = registration_deadline_step() {
        covered!("cx15_2 registration deadline");
        let register: unsafe extern "thiscall" fn(usize, u32) = core::mem::transmute(FN_SQUAD_MANAGER_PROCESS_EURO_REGISTRATION);
        register(read_usize(G_SQUAD_MANAGER), step);
    }
}

/// Comparer for `uefa_seeding_add_nation_points`: side by side on the seeding table, and the returned address.
pub(crate) unsafe extern "thiscall" fn compare_uefa_seeding_add_nation_points(this: usize, nation: usize, points: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32) -> usize>(IDX_UEFA_SEEDING_ADD_NATION_POINTS);
    let reg = [(this, uefa_seeding::NATION_COUNT)];
    let (a, b, same, mo, mr) = crate::comparison::side_by_side(&reg, || o(this, nation, points), || uefa_seeding_add_nation_points(this, nation, points));
    SCOREBOARD.record(same && a == b, || format!("uefa_seeding_add_nation_points(nation {:#x}, {}): {:#x}/{:#x}, differences at {:x?}", nation, points as u8 as i8, a, b,
        memory_diff_addresses(&mo, &mr)));
    a
}

/// Comparer for `uefa_seeding_get_nation_places`: the original writes the caller's bytes, the copy two locals.
pub(crate) unsafe extern "thiscall" fn compare_uefa_seeding_get_nation_places(this: usize, nation: usize, champions_league: *mut i8, uefa_cup: *mut i8) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, *mut i8, *mut i8)>(IDX_UEFA_SEEDING_GET_NATION_PLACES)(this, nation, champions_league, uefa_cup);
    let (mut cl, mut uefa) = (0i8, 0i8);
    uefa_seeding_get_nation_places(this, nation, &mut cl, &mut uefa);
    SCOREBOARD.record(*champions_league == cl && *uefa_cup == uefa, || format!("uefa_seeding_get_nation_places(nation {:#x}): original {} {} rust {} {}", nation,
        *champions_league, *uefa_cup, cl, uefa));
}

/// Comparer for `uefa_check_registration_deadlines`: the registration sends news (it cannot run twice), so only the
/// original runs (the copy's rule is proved by the career mutations).
pub(crate) unsafe extern "thiscall" fn compare_uefa_check_registration_deadlines(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_UEFA_CHECK_REGISTRATION_DEADLINES)(this)
}

// ---------- cx15_3: the UEFA seeding's sort orders: nations by coefficient, clubs for the seeding and for the qualifiers news ----------

/// qsort order of the seeding nation entries (0x12 bytes) by the five-season coefficient (the float at +8), highest
/// first: -1 when `a`'s is greater, 0 when equal, otherwise 1 (also when either is not a number: the x87 compare is
/// unordered, as in the original).
/// Original: `uefa_compare_nations_by_coefficient` (0x905cb0, uefa_seeding.cpp, cdecl).
pub(crate) unsafe extern "C" fn uefa_compare_nations_by_coefficient(a: usize, b: usize) -> i32 {
    covered!("cx15_3 nations by coefficient");
    let (x, y) = (read_f32(a + 8), read_f32(b + 8)); // the coefficient total written by roll_coefficients
    if x > y {
        -1
    } else if !(x >= y) {
        1
    } else {
        0
    }
}

/// qsort and bsearch order of the 12-byte European club entries (`european_club_entry`): by nation id (+4, ascending,
/// the dword difference); in the same nation, 0 when either reputation band (+8) is 0xff (an entry used as a search key
/// for the nation only); otherwise by division reputation (+9, a signed word, highest first), then by last league
/// position (`european_club_entry::LAST_POSITION`, signed byte, lowest first), then by reputation band (+8, signed
/// byte, highest first).
/// Original: `uefa_compare_seed_clubs` (0x905ce0, uefa_seeding.cpp, cdecl).
pub(crate) unsafe extern "C" fn uefa_compare_seed_clubs(a: usize, b: usize) -> i32 {
    let nation = read_u32(a + 4).wrapping_sub(read_u32(b + 4)) as i32;
    if nation != 0 {
        return nation;
    }
    let (band_a, band_b) = (read_u8(a + 8), read_u8(b + 8)); // the club's reputation / 500
    if band_a == 0xff || band_b == 0xff {
        return 0;
    }
    let division = read_i16(b + 9) as i32 - read_i16(a + 9) as i32; // the reputation of the club's division
    if division != 0 {
        return division;
    }
    let position = read_i8(a + european_club_entry::LAST_POSITION) as i32 - read_i8(b + european_club_entry::LAST_POSITION) as i32;
    if position != 0 {
        return position;
    }
    covered!("cx15_3 seed clubs by reputation");
    band_b as i8 as i32 - band_a as i8 as i32
}

/// The database's order of two clubs by name (qsort comparer over club pointers, cdecl(a, b)).
const FN_DATABASE_COMPARE_CLUBS_BY_NAME: usize = 0x540080;

/// qsort order of the qualified clubs of the European qualifiers news (entries that start with the club pointer): by
/// the nation id of the clubs' nations (`club::NATION`, only when the nation records differ, ascending); then by the
/// reputation of the club's European competition (`club::CONTINENTAL_COMP_ID`, `competition_reputation`, highest first,
/// only when the ids differ); then by the entry round (`club::EURO_SEEDING`, signed byte, lowest first); then by name
/// (`FN_DATABASE_COMPARE_CLUBS_BY_NAME` with the two entries).
/// Original: `uefa_compare_qualified_clubs` (0x906410, uefa_seeding.cpp, cdecl).
pub(crate) unsafe extern "C" fn uefa_compare_qualified_clubs(a: usize, b: usize) -> i32 {
    let (ca, cb) = (Club(read_usize(a)), Club(read_usize(b)));
    let (na, nb) = (ca.nation(), cb.nation());
    if na.addr() != nb.addr() {
        return read_u32(na.addr()).wrapping_sub(read_u32(nb.addr())) as i32;
    }
    let (ka, kb) = (ca.continental_comp_id(), cb.continental_comp_id());
    if ka != kb {
        covered!("cx15_3 qualified clubs by competition");
        return competition_reputation(kb as i32) as i32 - competition_reputation(ka as i32) as i32;
    }
    let (ra, rb) = (ca.euro_seeding(), cb.euro_seeding());
    if ra != rb {
        return ra as i8 as i32 - rb as i8 as i32;
    }
    let by_name: unsafe extern "C" fn(usize, usize) -> i32 = core::mem::transmute(FN_DATABASE_COMPARE_CLUBS_BY_NAME);
    by_name(a, b)
}

/// Comparers of the three sort orders: both run on the same pair and the results must be equal.
pub(crate) unsafe extern "C" fn compare_uefa_compare_nations_by_coefficient(a: usize, b: usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_UEFA_COMPARE_NATIONS_BY_COEFFICIENT)(a, b);
    let n = uefa_compare_nations_by_coefficient(a, b);
    SCOREBOARD.record(r == n, || format!("uefa_compare_nations_by_coefficient({:#x}, {:#x}) original={} rust={}", a, b, r, n));
    r
}

pub(crate) unsafe extern "C" fn compare_uefa_compare_seed_clubs(a: usize, b: usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_UEFA_COMPARE_SEED_CLUBS)(a, b);
    let n = uefa_compare_seed_clubs(a, b);
    SCOREBOARD.record(r == n, || format!("uefa_compare_seed_clubs({:#x}, {:#x}) original={} rust={}", a, b, r, n));
    r
}

pub(crate) unsafe extern "C" fn compare_uefa_compare_qualified_clubs(a: usize, b: usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_UEFA_COMPARE_QUALIFIED_CLUBS)(a, b);
    let n = uefa_compare_qualified_clubs(a, b);
    SCOREBOARD.record(r == n, || format!("uefa_compare_qualified_clubs({:#x}, {:#x}) original={} rust={}", a, b, r, n));
    r
}

// ---------- cx15_4: the neutral venue orders by nation and by continent (stadium.cpp) ----------

/// qsort order of the 16-byte neutral venues by nation id (+0, the dword difference), then by stadium capacity, the
/// largest first (`stadium_compare_venues_by_capacity`). The order `build_venue_list` leaves (`stadium_obj::VENUE_SORT` 1) and that
/// `find_available_venue` sorts back to before looking in a nation.
/// Original: `stadium_compare_venues_by_nation` (0x85e2f0, stadium.cpp, cdecl).
pub(crate) unsafe extern "C" fn stadium_compare_venues_by_nation(a: usize, b: usize) -> i32 {
    let nation = read_u32(a).wrapping_sub(read_u32(b)) as i32; // the venue's nation id
    if nation != 0 {
        return nation;
    }
    covered!("cx15_4 venues of one nation by capacity");
    stadium_compare_venues_by_capacity(a, b)
}

/// qsort order of the 16-byte neutral venues by continent id (+4, the dword difference), then by stadium capacity, the
/// largest first (`stadium_compare_venues_by_capacity`). `find_available_venue` sorts the list this way (`stadium_obj::VENUE_SORT` 2)
/// before looking in a continent.
/// Original: `stadium_compare_venues_by_continent` (0x85e320, stadium.cpp, cdecl).
pub(crate) unsafe extern "C" fn stadium_compare_venues_by_continent(a: usize, b: usize) -> i32 {
    let continent = read_u32(a + 4).wrapping_sub(read_u32(b + 4)) as i32; // the venue's continent id
    if continent != 0 {
        return continent;
    }
    covered!("cx15_4 venues of one continent by capacity");
    stadium_compare_venues_by_capacity(a, b)
}

/// Comparers of the two orders: both run on the same pair and the results must be equal.
pub(crate) unsafe extern "C" fn compare_stadium_compare_venues_by_nation(a: usize, b: usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_STADIUM_COMPARE_VENUES_BY_NATION)(a, b);
    let n = stadium_compare_venues_by_nation(a, b);
    SCOREBOARD.record(r == n, || format!("stadium_compare_venues_by_nation({:#x}, {:#x}) original={} rust={}", a, b, r, n));
    r
}

pub(crate) unsafe extern "C" fn compare_stadium_compare_venues_by_continent(a: usize, b: usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_STADIUM_COMPARE_VENUES_BY_CONTINENT)(a, b);
    let n = stadium_compare_venues_by_continent(a, b);
    SCOREBOARD.record(r == n, || format!("stadium_compare_venues_by_continent({:#x}, {:#x}) original={} rust={}", a, b, r, n));
    r
}

// ---------- cx15_6: the squad numbers request news, its text and the European registration news (squad_manager.cpp) ----------

/// Sends a club's manager the news 0x18 asking for the squad numbers list (slots: 0 the club id, 1 = 0, the list not
/// yet submitted). `this` is not read.
///
/// SEH frame only for the local news item (0xe0 bytes), no destructor on the normal path. Called by
/// `assign_league_squad_numbers` for a human-managed club. `exe::new_newsitem` (lea ecx, local; push 0; push 0x18 ->
/// thiscall, ret 8), `exe::newsitem_set_slot` (thiscall, ret 8), `exe::news_send_to_club_manager` (ecx = [`G_NEWS`];
/// 2 pushes -> thiscall, ret 8).
/// Original: `SQUAD_MANAGER::send_squad_numbers_request_news` (0x85aec0, squad_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn send_squad_numbers_request_news(_this: usize, club: usize) {
    covered!("cx15_6 squad numbers request");
    let mut n = [0u8; 0xe0];
    let p = n.as_mut_ptr() as usize;
    exe::new_newsitem(p, 0x18, 0);
    exe::newsitem_set_slot(p, 0, read_u32(club));
    exe::newsitem_set_slot(p, 1, 0);
    exe::news_send_to_club_manager(read_usize(G_NEWS), p, club);
}

/// Writes the text of the squad numbers request (news 0x18) into Text `text`: the club is club index slot 0 (its short
/// name and short-name gender). The body (`body` not 0) is "<club> have been requested to submit their squad numbers
/// list for the forthcoming season." (0xa82c34) and, when slot 1 is set, the line "The list has been submitted."
/// (0xa82c14) appended (`exe::text_append_string`); the headline is "<club> squad numbers to be decided" (0xa82bd4).
/// Each line goes to the global text buffer 0xde1f64 (`FN_LANGLIB_SPRINTF`, cdecl, the gender twice first), then
/// `exe::text_set_string` and the club link (0x7d5). `this` is not read.
///
/// Called by the news text dispatcher (`NewsItem::write_text`, type 0x18).
/// Original: `SQUAD_MANAGER::write_squad_numbers_news_text` (0x85af40, squad_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_squad_numbers_news_text(_this: usize, news: usize, body: u32, text: usize) {
    let lang_sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let c = club_at(exe::newsitem_get_slot(news, 0) as i32 as isize);
    let submitted = exe::newsitem_get_slot(news, 1);
    let g = c.short_gender_name() as i8 as i32;
    let name = c.addr() + club::SHORT_NAME;
    lang_sprintf(0xde1f64, if body != 0 { 0xa82c34 } else { 0xa82bd4 }, g, g, name);
    exe::text_set_string(text, 0xde1f64 as *const u8);
    exe::text_add_link(text, name as *const u8, 0x7d5, c);
    if body != 0 && submitted != 0 {
        covered!("cx15_6 squad numbers list submitted");
        lang_sprintf(0xde1f64, 0xa82c14);
        exe::text_append_string(text, 0xde1f64);
    }
}

/// The number of players of a club registered for Europe: the club's squad (`exe::database_collect_club_squad`, 50
/// people, cdecl) counted where the person is real (id below [`G_STAFF_COUNT`], signed), has a registration mark
/// (`squad_selected_for()`) and the mark has neither bit 3 nor bit 4 (0x18), in a byte.
unsafe fn euro_registered_count(club: usize) -> i8 {
    let mut squad = [0usize; 50];
    exe::database_collect_club_squad(club, squad.as_mut_ptr(), 0);
    let mut count = 0i8;
    for &p in squad.iter() {
        let s = Staff(p);
        if p != 0 && (read_i32(p) < read_i32(G_STAFF_COUNT)) && s.squad_selected_for() != 0 && s.squad_selected_for() & 0x18 == 0 {
            count = count.wrapping_add(1);
        }
    }
    count
}

/// Sends a club's manager the European registration news 0x19 of registration `step` in competition `comp_id`, unless
/// the club already has 25 registered players (`euro_registered_count`) and the step is not the third. The places:
/// 25, or at the third step the registered count plus two, at most 25. An Intertoto club
/// (`KEY_CLUB_COMP_INTER_TOTO_CUP`) is told about the UEFA Cup (`KEY_CLUB_COMP_UEFA_CUP`). Slots: 0 the club id, 1 the
/// competition id, 2 the step (signed byte), 3 = 0, 4 the places, 5 the registered count, 6 = 0 (signed bytes). `this`
/// is not read.
///
/// SEH frame only for the local news item (0xe0 bytes), no destructor on the normal path. Called by
/// `process_euro_registration` for a human-managed club. The news calls as in `send_squad_numbers_request_news`.
/// Original: `SQUAD_MANAGER::send_euro_registration_news` (0x85b020, squad_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn send_euro_registration_news(_this: usize, club: usize, comp_id: u32, step: u32) {
    let step = step as u8 as i8;
    let count = euro_registered_count(club);
    if count == 25 && step != 3 {
        return;
    }
    let places = if step == 3 { (count as i32 + 2).min(25) as i8 } else { 25 };
    covered!("cx15_6 euro registration news");
    let comp = if comp_id == read_u32(KEY_CLUB_COMP_INTER_TOTO_CUP) { read_u32(KEY_CLUB_COMP_UEFA_CUP) } else { comp_id };
    let mut n = [0u8; 0xe0];
    let p = n.as_mut_ptr() as usize;
    exe::new_newsitem(p, 0x19, 0);
    exe::newsitem_set_slot(p, 0, read_u32(club));
    exe::newsitem_set_slot(p, 1, comp);
    exe::newsitem_set_slot(p, 2, step as i32 as u32);
    exe::newsitem_set_slot(p, 3, 0);
    exe::newsitem_set_slot(p, 4, places as i32 as u32);
    exe::newsitem_set_slot(p, 5, count as i32 as u32);
    exe::newsitem_set_slot(p, 6, 0);
    exe::news_send_to_club_manager(read_usize(G_NEWS), p, club);
}

/// Comparers: the senders deliver news (they cannot run twice), so only the original runs; the text side by side
/// (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_send_squad_numbers_request_news(this: usize, club: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_SEND_SQUAD_NUMBERS_REQUEST_NEWS)(this, club)
}

pub(crate) unsafe extern "thiscall" fn compare_write_squad_numbers_news_text(this: usize, news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_SQUAD_NUMBERS_NEWS_TEXT);
    compare_text_writer(text, || o(this, news, body, text), |t| write_squad_numbers_news_text(this, news, body, t),
        || format!("write_squad_numbers_news_text(news {:#x}, body {})", news, body));
}

pub(crate) unsafe extern "thiscall" fn compare_send_euro_registration_news(this: usize, club: usize, comp_id: u32, step: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_SEND_EURO_REGISTRATION_NEWS)(this, club, comp_id, step)
}

// ---------- cx15_7: the text of the European registration news (squad_manager.cpp) ----------

/// The slots of the European registration news 0x19 (`send_euro_registration_news`) that its text reads.
struct EuroRegistrationNews {
    club: Club,
    comp: Competition,
    step: i8,
    /// Slot 3, a dword: whether the registration was made (the "registered" lines follow).
    made: u32,
    places: i8,
    registered: i8,
    /// Slot 6: how many players were registered (−1 or below: none counted).
    done: i8,
}

/// Reads the slots of the registration news in the original's order (0 to 6): the club by index (slot 0) and the
/// competition record by id (slot 1, 0x6b-byte records from [`G_CLUB_COMP_TABLE`]).
unsafe fn read_euro_registration_news(news: usize) -> EuroRegistrationNews {
    let club = club_at(exe::newsitem_get_slot(news, 0) as i32 as isize);
    let comp = Competition(read_usize(G_CLUB_COMP_TABLE).wrapping_add((exe::newsitem_get_slot(news, 1) as usize).wrapping_mul(0x6b)));
    let step = exe::newsitem_get_slot(news, 2) as u8 as i8;
    let made = exe::newsitem_get_slot(news, 3);
    let places = exe::newsitem_get_slot(news, 4) as u8 as i8;
    let registered = exe::newsitem_get_slot(news, 5) as u8 as i8;
    let done = exe::newsitem_get_slot(news, 6) as u8 as i8;
    EuroRegistrationNews { club, comp, step, made, places, registered, done }
}

/// The body line of the second step (the first group stage of the Champions League, `KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE`,
/// or the first three rounds of the other cups) and its number: one more player (no number), or with players already
/// registered the difference of the places and the registered, otherwise the places.
unsafe fn group_stage_line(r: &EuroRegistrationNews) -> (usize, Option<i32>) {
    let champions_league = read_u32(r.comp.addr()) == read_u32(KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE);
    let left = r.places as i32 - r.registered as i32;
    // (one more, n more, n players): the Champions League's group stage, the other cups' first three rounds
    let formats = if champions_league { (0xa8340c, 0xa83360, 0xa832b8) } else { (0xa8321c, 0xa8316c, 0xa830c4) };
    if left == 1 {
        (formats.0, None)
    } else if r.registered != 0 {
        (formats.1, Some(left))
    } else {
        (formats.2, Some(r.places as i32))
    }
}

/// The closing line of the second step, when the registration was made (slot 3): none (0xa8309c), one more (0xa83074),
/// n more (0xa8303c) when players were already registered, n (0xa8300c) otherwise; a negative count gives an empty
/// line (the empty string 0xad9c64 copied into the buffer).
unsafe fn group_stage_done_line(r: &EuroRegistrationNews, lang_sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32) {
    match r.done {
        0 => {
            lang_sprintf(0xde1f64, 0xa8309c);
        }
        1 => {
            lang_sprintf(0xde1f64, 0xa83074);
        }
        n if n < 0 => {
            covered!("cx15_7 registration count negative");
            write_u8(0xde1f64, 0); // strcpy of the empty string 0xad9c64
        }
        n => {
            lang_sprintf(0xde1f64, if r.registered != 0 { 0xa8303c } else { 0xa8300c }, n as i32);
        }
    }
}

/// Writes the text of the European registration news (type 0x19) into Text `text`. `this` is not read.
///
/// The headline (`body` 0), by the step (slot 2): "<club> to register players for" the qualifying phase (1, 0xa82d3c),
/// the next phase (2, 0xa82cf4) or the later stages (3, 0xa82cac), with the club link (0x7d5); any other step leaves
/// the text untouched. The body, with the club (short name and gender, link 0x7d5) and the competition (short name and
/// gender, link 0x7d0):
/// - step 1: the request to register at most the places (slot 4) for the qualifying phase (0xa834dc); when the
///   registration was made (slot 3) and the count (slot 6) is not negative, "<n> players were registered." (0xa834a8)
///   appended;
/// - step 2: `group_stage_line` and, when the registration was made, `group_stage_done_line` appended;
/// - step 3: by 25 − registered: from 2, two additional and two replacement players (0xa82dc4); 0, two additional
///   players (0xa82f34); 1, one additional and two replacement players (0xa82e7c); a negative difference falls to the
///   first; when the registration was made, "The registration list for this season has been finalised." (0xa82d88);
/// - any other step: the text untouched.
/// Each line goes to the global text buffer 0xde1f64 (`FN_LANGLIB_SPRINTF`, cdecl, the club's gender twice and the
/// competition's twice first), then `exe::text_set_string` or `exe::text_append_string`.
///
/// Called by the news text dispatcher (`NewsItem::write_text`, type 0x19).
/// Original: `SQUAD_MANAGER::write_euro_registration_news_text` (0x85b190, squad_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_euro_registration_news_text(_this: usize, news: usize, body: u32, text: usize) {
    let lang_sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    if body == 0 {
        let c = club_at(exe::newsitem_get_slot(news, 0) as i32 as isize);
        let format = match exe::newsitem_get_slot(news, 2) as u8 {
            1 => 0xa82d3c,
            2 => 0xa82cf4,
            3 => 0xa82cac,
            _ => return,
        };
        let g = c.short_gender_name() as i8 as i32;
        let name = c.addr() + club::SHORT_NAME;
        lang_sprintf(0xde1f64, format, g, g, name);
        exe::text_set_string(text, 0xde1f64 as *const u8);
        exe::text_add_link(text, name as *const u8, 0x7d5, c);
        return;
    }
    let r = read_euro_registration_news(news);
    let (cg, kg) = (r.club.short_gender_name() as i8 as i32, r.comp.short_gender_name() as i8 as i32);
    let (club_name, comp_name) = (r.club.addr() + club::SHORT_NAME, r.comp.short_name_addr());
    match r.step {
        1 => {
            covered!("cx15_7 qualifying phase request");
            lang_sprintf(0xde1f64, 0xa834dc, cg, cg, kg, kg, club_name, r.places as i32, comp_name);
        }
        2 => match group_stage_line(&r) {
            (format, None) => {
                lang_sprintf(0xde1f64, format, cg, cg, kg, kg, club_name, comp_name);
            }
            (format, Some(n)) => {
                lang_sprintf(0xde1f64, format, cg, cg, kg, kg, club_name, n, comp_name);
            }
        },
        3 => {
            let left = 25 - r.registered as i32;
            let format = if left >= 2 {
                0xa82dc4
            } else if left as u8 == 0 {
                0xa82f34
            } else if left as u8 == 1 {
                0xa82e7c
            } else {
                0xa82dc4
            };
            lang_sprintf(0xde1f64, format, cg, cg, kg, kg, club_name, comp_name);
        }
        _ => return,
    }
    exe::text_set_string(text, 0xde1f64 as *const u8);
    exe::text_add_link(text, club_name as *const u8, 0x7d5, r.club);
    exe::text_add_link(text, comp_name as *const u8, 0x7d0, r.comp);
    if r.made == 0 {
        return;
    }
    match r.step {
        1 => {
            if r.done < 0 {
                return;
            }
            lang_sprintf(0xde1f64, 0xa834a8, r.done as i32);
        }
        2 => group_stage_done_line(&r, lang_sprintf),
        _ => {
            lang_sprintf(0xde1f64, 0xa82d88);
        }
    }
    exe::text_append_string(text, 0xde1f64);
}

/// Comparer for `write_euro_registration_news_text`: side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_write_euro_registration_news_text(this: usize, news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_EURO_REGISTRATION_NEWS_TEXT);
    compare_text_writer(text, || o(this, news, body, text), |t| write_euro_registration_news_text(this, news, body, t),
        || format!("write_euro_registration_news_text(news {:#x}, body {})", news, body));
}

// ---------- cx15_8: the European qualifiers news and its text (uefa_seeding.cpp) ----------

/// The first slot of each list in the European qualifiers news 0x2f: the Champions League from 0, the UEFA Cup from 10
/// and the Intertoto from 20 (each list ends with −1).
const QUALIFIERS_LIST_SLOTS: [i8; 3] = [0, 10, 20];

/// Slot of the season year in the European qualifiers news.
const QUALIFIERS_YEAR_SLOT: i8 = 0x1e;

/// Slot of the nation id in the European qualifiers news.
const QUALIFIERS_NATION_SLOT: i8 = 0x1f;

/// The clubs with a European place: every club of the club table except the last 2 × nation count records (the
/// national teams), with a nation, a European competition (`club::CONTINENTAL_COMP_ID` not −1), the nation selected for
/// the game (`league_selected()` not 0) and in Europe (`continent()` with the id of `KEY_CONTINENT_EUROPE`), in table
/// order (the count is a 16-bit word, as in the original).
unsafe fn european_qualified_clubs() -> Vec<usize> {
    let mut list = Vec::new();
    let count = read_i32(G_CLUB_COUNT) - 2 * read_i32(G_NATION_COUNT);
    let europe = read_u32(KEY_CONTINENT_EUROPE);
    for i in 0..count.max(0) {
        let c = club_at(i as isize);
        let nation = c.nation();
        if nation.is_null() || c.continental_comp_id() == u32::MAX || nation.league_selected() == 0 {
            continue;
        }
        let continent = nation.continent();
        if continent != 0 && read_u32(continent) == europe {
            list.push(c.addr());
        }
    }
    list
}

/// Ends a nation's three lists with −1 (at the next free slot of each) and sends the news to the managers of the
/// nation's clubs (`exe::news_send_to_nation_club_managers`, ecx = [`G_NEWS`]; push nation; push news -> thiscall, ret 8).
unsafe fn send_nation_qualifiers(news: usize, nation: usize, next: [i8; 3]) {
    for slot in next {
        exe::newsitem_set_slot(news, slot, u32::MAX);
    }
    exe::news_send_to_nation_club_managers(read_usize(G_NEWS), news, nation);
}

/// Posts the European qualifiers news (0x2f): one news item, built once (the season year in `QUALIFIERS_YEAR_SLOT`),
/// sent nation by nation to the managers of that nation's clubs. The clubs with a European place
/// (`european_qualified_clubs`) are sorted by `uefa_compare_qualified_clubs` (`exe::crt_qsort`, 4-byte entries); on each
/// new nation the previous one's lists are closed and sent (`send_nation_qualifiers`), the counters go back to the
/// first slots and the nation id goes into `QUALIFIERS_NATION_SLOT`; each club's id goes to the next slot of the list of
/// its competition (the Champions League, the UEFA Cup and the Intertoto keys; a club of another competition is not
/// listed). The last nation is sent at the end. The same item is reused, so a nation's slots beyond its −1 keep the
/// previous nation's clubs (never read). The club list is a 600-entry stack array in the original, without a bound.
/// `this` is not read.
///
/// SEH frame only for the local news item. Called by `update_season` when the seeding is redone.
/// Original: `uefa_post_qualifiers_news` (0x905f00, uefa_seeding.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn uefa_post_qualifiers_news(_this: usize) {
    let mut clubs = european_qualified_clubs();
    exe::crt_qsort(clubs.as_mut_ptr() as usize, clubs.len() as i16 as i32 as u32, 4, 0x906410); // uefa_compare_qualified_clubs
    let mut n = [0u8; 0xe0];
    let news = n.as_mut_ptr() as usize;
    exe::new_newsitem(news, 0x2f, 0);
    exe::newsitem_set_slot(news, QUALIFIERS_YEAR_SLOT, read_u16(G_CURRENT_DATE_YEAR) as u32);
    let keys = [KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE, KEY_CLUB_COMP_UEFA_CUP, KEY_CLUB_COMP_INTER_TOTO_CUP];
    let mut next = QUALIFIERS_LIST_SLOTS;
    let mut nation = 0usize;
    for &c in clubs.iter() {
        let c = Club(c);
        if c.nation().addr() != nation {
            if nation != 0 {
                covered!("cx15_8 qualifiers of a nation sent");
                send_nation_qualifiers(news, nation, next);
                next = QUALIFIERS_LIST_SLOTS;
            }
            nation = c.nation().addr();
            exe::newsitem_set_slot(news, QUALIFIERS_NATION_SLOT, read_u32(nation));
        }
        if let Some(k) = keys.iter().position(|&key| c.continental_comp_id() == read_u32(key)) {
            exe::newsitem_set_slot(news, next[k], read_u32(c.addr()));
            next[k] = next[k].wrapping_add(1);
        }
    }
    if nation != 0 {
        send_nation_qualifiers(news, nation, next);
    }
}

/// Writes the text of the European qualifiers news (0x2f) into Text `text`. `this` is not read.
///
/// The headline (`body` 0): "<year>/<year + 1 mod 100> European qualifiers decided" (0xaa1b50, the year slot as an
/// unsigned word). The body: "The following teams have qualified for European competitions next season." (0xaa1b04);
/// then for each competition (the Champions League, the UEFA Cup and the Intertoto keys, from their first slot
/// `QUALIFIERS_LIST_SLOTS`) with a first club (slot not −1): "<competition>: " (0xaa1ae4, the competition's short name
/// and gender, link 0x7d0) and up to ten clubs, each "<club>, " (0xaa1ab4) or, when the next slot is −1, "<club>.\n"
/// (0xaa1acc), with the club link (0x7d5). Each line goes to the global text buffer 0xde1f64 (`FN_LANGLIB_SPRINTF`,
/// cdecl, the gender twice first), the heading by `exe::text_set_string`, the rest by `exe::text_append_string`.
///
/// Called by the news text dispatcher (`NewsItem::write_text`, type 0x2f).
/// Original: `uefa_write_qualifiers_news_text` (0x906130, uefa_seeding.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn uefa_write_qualifiers_news_text(_this: usize, news: usize, body: u32, text: usize) {
    let lang_sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    if body == 0 {
        let year = exe::newsitem_get_slot(news, QUALIFIERS_YEAR_SLOT as u32) & 0xffff;
        lang_sprintf(0xde1f64, 0xaa1b50, year, (year as i32 + 1) % 100);
        exe::text_set_string(text, 0xde1f64 as *const u8);
        return;
    }
    let keys = [KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE, KEY_CLUB_COMP_UEFA_CUP, KEY_CLUB_COMP_INTER_TOTO_CUP].map(|k| read_u32(k));
    lang_sprintf(0xde1f64, 0xaa1b04);
    exe::text_set_string(text, 0xde1f64 as *const u8);
    for (id, first) in keys.into_iter().zip(QUALIFIERS_LIST_SLOTS) {
        let slot = |k: i8| exe::newsitem_get_slot(news, k as u8 as u32);
        if slot(first) == u32::MAX {
            continue;
        }
        let comp = Competition(read_usize(G_CLUB_COMP_TABLE).wrapping_add((id as usize).wrapping_mul(0x6b)));
        let g = comp.short_gender_name() as i8 as i32;
        lang_sprintf(0xde1f64, 0xaa1ae4, g, g, comp.short_name_addr());
        exe::text_append_string(text, 0xde1f64);
        exe::text_add_link(text, comp.short_name_addr() as *const u8, 0x7d0, comp);
        let mut k = first;
        while (k as i32) < first as i32 + 10 {
            if slot(k) == u32::MAX {
                break;
            }
            let last = slot(k.wrapping_add(1)) == u32::MAX;
            let c = club_at(slot(k) as i32 as isize);
            let cg = c.short_gender_name() as i8 as i32;
            let name = c.addr() + club::SHORT_NAME;
            if last {
                covered!("cx15_8 last qualified club");
            }
            lang_sprintf(0xde1f64, if last { 0xaa1acc } else { 0xaa1ab4 }, cg, cg, name);
            exe::text_append_string(text, 0xde1f64);
            exe::text_add_link(text, name as *const u8, 0x7d5, c);
            k = k.wrapping_add(1);
        }
    }
}

/// Comparer for `uefa_post_qualifiers_news`: it sends news (it cannot run twice), so only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_uefa_post_qualifiers_news(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_UEFA_POST_QUALIFIERS_NEWS)(this)
}

/// Comparer for `uefa_write_qualifiers_news_text`: side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_uefa_write_qualifiers_news_text(this: usize, news: usize, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_UEFA_WRITE_QUALIFIERS_NEWS_TEXT);
    compare_text_writer(text, || o(this, news, body, text), |t| uefa_write_qualifiers_news_text(this, news, body, t),
        || format!("uefa_write_qualifiers_news_text(news {:#x}, body {})", news, body));
}

// ---------- cx15_10: the African World Cup qualifiers: the entrants and the first round entries (wc_african_cup.cpp) ----------

/// The African qualifiers' fields beyond the Cup body: the exempt count (`wc_cup_turnover_consts::AFRICAN_FORMAT`, the
/// hosts and the holder that are African), the entrant list (`wc_cup_turnover_consts::CUP_ENTRANT_LIST`, 52 national
/// team pointers) and the number of places in it (+0xb6, a dword).
const AFRICAN_PLACES: usize = 0xb6;

/// Whether a nation record is in Africa (`continent()` with the id of `KEY_CONTINENT_AFRICA`).
unsafe fn is_african(nation: Nation) -> bool {
    let c = nation.continent();
    c != 0 && read_usize(c) == read_usize(KEY_CONTINENT_AFRICA)
}

/// The African World Cup qualifying entrants: 50 places minus the African nations exempt (the hosts of the next World
/// Cup and the last winner when African), filled with the other African national teams in database order and sorted by
/// strength.
///
/// The exempt count (`wc_cup_turnover_consts::AFRICAN_FORMAT`, a byte) = 0. Without [`G_HOST_COUNTRY`]: the error box of
/// line 0x3b7 and no hosts; otherwise the hosts of the World Cup two years later (`exe::hostcountry_find_hosts`: 5
/// pushes; mov ecx -> thiscall, ret 0x14; the year with garbage in the high 16 bits, read as a word); for each (k signed
/// byte below the count) up to the first −1, an African one adds one. The last World Cup winner
/// (`exe::comp_util_get_latest_placed_club`(World Cup record, 0)): its nation, with a continent, African and neither
/// host, adds one. `AFRICAN_PLACES` = 50 − exempt (signed byte) and the list (`exe::crt_malloc(0xd0)`, 52 entries
/// whatever the places; out of memory, the box of line 0x3e6 and 0). Over the nations (i word signed), each African one
/// while the list holds fewer than 52: its national team (`exe::database_get_national_team`), when the nation is neither
/// host and the team is not the winner, goes into the list. Short of the places it returns 0 (unsorted); otherwise the
/// list sorted by strength (`exe::crt_qsort`(list, n, 4, 0x4b07d0)) and 1. The same body as the Asian
/// `wc_asia_league_build_entrant_list`, with a fixed list and no cap.
/// Original: `WcAfricanCup::collect_entrants` (0x9106a0, wc_african_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_collect_entrants(this: usize) -> u32 {
    let cup = Cup(this);
    let exempt = this + wc_cup_turnover_consts::AFRICAN_FORMAT;
    write_u8(exempt, 0);
    let mut hosts = [-1i32; 2];
    if read_usize(G_HOST_COUNTRY) == 0 {
        show_error_at(wc_cup_turnover_consts::WC_AFRICAN_CUP_CPP, 0x3b7);
    } else {
        let (a, b) = hosts.split_at_mut(1);
        let n = exe::hostcountry_find_hosts(read_usize(G_HOST_COUNTRY), read_usize(KEY_CLUB_COMP_FIFA_WORLD_CUP), (cup.year() as u16).wrapping_add(2) as u32, &mut a[0], &mut b[0], 1) as i8;
        let mut k = 0i8;
        // simplification: the original reads the host slot k of its two locals for any k below the count; find_hosts gives at most two
        while k < n && (k as usize) < hosts.len() {
            let id = hosts[k as usize];
            if id == -1 {
                break;
            }
            if is_african(Nation(read_usize(G_NATION_TABLE).wrapping_add((id as usize).wrapping_mul(nation::SIZE)))) {
                covered!("cx15_10 african host exempt");
                write_u8(exempt, read_u8(exempt).wrapping_add(1));
            }
            k += 1;
        }
    }
    let world_cup = read_usize(G_CLUB_COMP_TABLE).wrapping_add(read_usize(KEY_CLUB_COMP_FIFA_WORLD_CUP).wrapping_mul(0x6b));
    let winner = exe::comp_util_get_latest_placed_club(world_cup, 0);
    if winner != 0 {
        let nation = Club(winner).nation();
        if !nation.is_null() && is_african(nation) {
            let id = read_usize(nation.addr()) as i32;
            if id != hosts[0] && id != hosts[1] {
                write_u8(exempt, read_u8(exempt).wrapping_add(1));
            }
        }
    }
    let places = 0x32 - read_u8(exempt) as i8 as i32;
    write_u32(this + AFRICAN_PLACES, places as u32);
    let list = exe::crt_malloc(0xd0);
    write_usize(this + wc_cup_turnover_consts::CUP_ENTRANT_LIST, list);
    if list == 0 {
        show_error_at(wc_cup_turnover_consts::WC_AFRICAN_CUP_CPP, 0x3e6);
        return 0;
    }
    let mut count = 0i32;
    let mut i = 0i16;
    while (i as i32) < read_i32(G_NATION_COUNT) {
        let nation = Nation(read_usize(G_NATION_TABLE).wrapping_add((i as isize as usize).wrapping_mul(nation::SIZE)));
        if is_african(nation) && count < 0x34 {
            let team = exe::database_get_national_team(nation);
            let id = read_usize(nation.addr()) as i32;
            if id != hosts[0] && id != hosts[1] && team != winner {
                write_usize(list + count as usize * 4, team);
                count += 1;
            }
        }
        i = i.wrapping_add(1);
    }
    if count < read_i32(this + AFRICAN_PLACES) {
        return 0;
    }
    covered!("cx15_10 african entrants sorted");
    exe::crt_qsort(list, count as u32, 4, 0x4b07d0);
    1
}

/// The African first round entries: the entry count (`cup::TEAM_COUNT`) by the exempt count
/// (`wc_cup_turnover_consts::AFRICAN_FORMAT`, signed byte): 0 gives 50, below 3 gives 48, otherwise 46. The team table
/// (`cup.team_table()`, 6-byte entries) is allocated for them (`exe::crt_malloc`; out of memory, the error box of line
/// 0x2c5 and −1). Entry k takes the entrant from the end of the sorted list (index `AFRICAN_PLACES` − 1 − k, the
/// weakest first), which is cleared in the list; its +4 byte is 1 for the first half (k below the count / 2, truncated)
/// and 2 for the rest, its +5 byte 0. Returns 1.
/// Original: `WcAfricanCup::build_first_round_entries` (0x910120, wc_african_cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn wc_african_cup_build_first_round_entries(this: usize) -> i32 {
    let cup = Cup(this);
    let exempt = read_i8(this + wc_cup_turnover_consts::AFRICAN_FORMAT);
    let entries: i16 = if exempt == 0 { 0x32 } else if exempt < 3 { 0x30 } else { 0x2e };
    cup.set_team_count(entries);
    let table = exe::crt_malloc((entries as i32 * 6) as u32);
    cup.set_team_table(table);
    if table == 0 {
        show_error_at(wc_cup_turnover_consts::WC_AFRICAN_CUP_CPP, 0x2c5);
        return -1;
    }
    covered!("cx15_10 african first round entries");
    let list = this + wc_cup_turnover_consts::CUP_ENTRANT_LIST;
    let mut from = read_i32(this + AFRICAN_PLACES) - 1;
    let mut k = 0i32;
    while k < cup.team_count() as i32 {
        let e = cup.team_table() + 6 * k as usize;
        write_u8(e + 4, if k < cup.team_count() as i32 / 2 { 1 } else { 2 }); // the round the entrant starts in
        let slot = read_usize(list) + 4 * from as usize;
        write_usize(e, read_usize(slot));
        write_u8(e + 5, 0);
        write_usize(slot, 0);
        from -= 1;
        k += 1;
    }
    1
}

/// Comparer for `wc_african_cup_collect_entrants`, side by side by hand: the original first (its list stays), then,
/// with a host object (without one the copy would show the box again), the copy with the same fields, which allocates
/// its own list; the result, the exempt count, the places and the filled part of the lists must be equal; the copy's
/// list is freed and the original's put back.
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_collect_entrants(this: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_WC_AFRICAN_CUP_COLLECT_ENTRANTS)(this);
    let list_at = this + wc_cup_turnover_consts::CUP_ENTRANT_LIST;
    let original = (read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT), read_u32(this + AFRICAN_PLACES), read_usize(list_at));
    if read_usize(G_HOST_COUNTRY) == 0 || original.2 == 0 {
        return r;
    }
    let c = wc_african_cup_collect_entrants(this);
    let copy = (read_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT), read_u32(this + AFRICAN_PLACES), read_usize(list_at));
    let n = if r == 1 { original.1 as usize } else { 0 };
    let same_list = copy.2 != 0 && (0..n.min(0x34)).all(|k| read_usize(original.2 + 4 * k) == read_usize(copy.2 + 4 * k));
    if copy.2 != 0 {
        exe::crt_free(copy.2);
    }
    write_u8(this + wc_cup_turnover_consts::AFRICAN_FORMAT, original.0);
    write_u32(this + AFRICAN_PLACES, original.1);
    write_usize(list_at, original.2);
    SCOREBOARD.record(r == c && original.0 == copy.0 && original.1 == copy.1 && same_list, || format!("wc_african_cup_collect_entrants({:#x}): original {} exempt {} places {}, rust {} exempt {} places {}, list {}",
        this, r, original.0, original.1, c, copy.0, copy.1, same_list));
    r
}

/// Comparer for `wc_african_cup_build_first_round_entries`, side by side by hand: the entrant list (which the routine
/// clears) and the entry count saved; the original first (its table stays); the list and the count put back; the copy,
/// which allocates its own table; the result, the count, the tables and the lists after must be equal; the copy's table
/// is freed and the original's state put back.
pub(crate) unsafe extern "thiscall" fn compare_wc_african_cup_build_first_round_entries(this: usize) -> i32 {
    let cup = Cup(this);
    let list = read_usize(this + wc_cup_turnover_consts::CUP_ENTRANT_LIST);
    let places = read_i32(this + AFRICAN_PLACES).clamp(0, 0x34) as usize;
    let snapshot = |p: usize, n: usize| -> Vec<u8> { if p == 0 { Vec::new() } else { core::slice::from_raw_parts(p as *const u8, n).to_vec() } };
    let list_before = snapshot(list, 4 * places);
    let count_before = cup.team_count();
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> i32>(IDX_WC_AFRICAN_CUP_BUILD_FIRST_ROUND_ENTRIES)(this);
    let (table_o, count_o) = (cup.team_table(), cup.team_count());
    if r != 1 || list == 0 || table_o == 0 {
        return r;
    }
    let (rows_o, list_o) = (snapshot(table_o, 6 * count_o.max(0) as usize), snapshot(list, 4 * places));
    core::ptr::copy_nonoverlapping(list_before.as_ptr(), list as *mut u8, list_before.len());
    cup.set_team_count(count_before);
    let c = wc_african_cup_build_first_round_entries(this);
    let (table_c, count_c) = (cup.team_table(), cup.team_count());
    let same = c == r && count_c == count_o && table_c != 0 && snapshot(table_c, 6 * count_c.max(0) as usize) == rows_o && snapshot(list, 4 * places) == list_o;
    if table_c != 0 {
        exe::crt_free(table_c);
    }
    core::ptr::copy_nonoverlapping(list_o.as_ptr(), list as *mut u8, list_o.len());
    cup.set_team_table(table_o);
    cup.set_team_count(count_o);
    SCOREBOARD.record(same, || format!("wc_african_cup_build_first_round_entries({:#x}): original {} with {} entries, rust {} with {}", this, r, count_o, c, count_c));
    r
}

// ---------- sbA_3: the text of the board's finance news (fin_prm.cpp, finance.CPP) ----------

/// A cash amount as the finance news show it: `Cash::get_display_amount` with flag 4 and `cash_format_money` into a
/// 1000-byte buffer.
unsafe fn finance_news_money(amount: u32, buf: &mut [u8; 1000]) {
    let cash = [amount];
    exe::cash_format_money(buf.as_mut_ptr() as usize, 1000, exe::cash_get_display_amount(cash.as_ptr(), 4), 4);
}

/// Writes the headline or the body of the board's finance news (slots: 0 the club id, 1 the first amount, 2 the second
/// amount, 3 the kind).
///
/// The headline by the kind: 1 "Transfer funds made available", 2 "New Board take control of" the club (short name,
/// with its link), 3 and 4 the first amount and "Cash Injection", 5 "Share issue announced", 6 "New sponsorship deal
/// announced", 7 the club (short name, link) "become a PLC". The body, with the two amounts as money (flag 4): kind 1,
/// a second amount above the club's reputation² × 0.025 (truncated) reads, above 50000, both amounts and else the
/// first; at or below it, a negative or a not negative wording with the first; kind 2, the new board of the club (long
/// name, link), with the second amount when it is above 50000 and above that limit, else with the first when it is
/// above 50000, else alone; kinds 3 to 6 one wording each with the first amount; kind 7 the club becoming a PLC (long
/// name, link).
/// Defect of the original: a kind outside 1 to 7 formats nothing and the text is whatever its stack buffer held (the
/// kinds the game posts are 1 to 7); the copy leaves it empty.
/// Original: `FinanceTable::write_finance_boost_news_text` (0x59f3e0, fin_prm.cpp (finance.CPP), thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_finance_boost_news_text(_this: usize, news: usize, full: u32, out: usize) {
    let fmt = news_text_format();
    let mut text = [0u8; FINANCE_TEXT_SIZE];
    let buf = text.as_mut_ptr() as usize;
    if full == 0 {
        let id = exe::newsitem_get_slot(news, 0);
        let first = exe::newsitem_get_slot(news, 1);
        let kind = exe::newsitem_get_slot(news, 3);
        let club = club_at(id as i32 as isize);
        let short = club.addr() + club::SHORT_NAME;
        let g = read_u8(club.addr() + club::SHORT_GENDER_NAME) as i8 as i32 as u32;
        match kind {
            1 => { fmt(buf, 0x9c8f98); } // "Transfer funds made available"
            2 => {
                fmt(buf, 0x9c8f60, g, g, short); // "New Board take control of {}<%s - Club (eg. Everton)>{}"
                exe::text_add_link(out, short as *const u8, 0x7d5, club);
            }
            3 | 4 => {
                let mut money = [0u8; 1000];
                finance_news_money(first, &mut money);
                fmt(buf, 0x9c8f00, money.as_ptr()); // "<%s - Cash Amount (eg. $2 million)> Cash Injection"
            }
            5 => { fmt(buf, 0x9c8fb8); } // "Share issue announced"
            6 => { fmt(buf, 0x9c8fd0); } // "New sponsorship deal announced"
            7 => {
                fmt(buf, 0x9c8f34, g, g, short); // "{}<%s - Club (eg. Everton)>{} become a PLC"
                exe::text_add_link(out, short as *const u8, 0x7d5, club);
            }
            _ => {}
        }
    } else {
        let id = exe::newsitem_get_slot(news, 0);
        let first = exe::newsitem_get_slot(news, 1);
        let second = exe::newsitem_get_slot(news, 2) as i32;
        let kind = exe::newsitem_get_slot(news, 3);
        let (mut a, mut b) = ([0u8; 1000], [0u8; 1000]);
        finance_news_money(first, &mut a);
        finance_news_money(second as u32, &mut b);
        let (a, b) = (a.as_ptr() as usize, b.as_ptr() as usize);
        let club = club_at(id as i32 as isize);
        let rep = club.reputation() as f64;
        let limit = || ftol(rep * rep * read_f64(rdata::F64_0_025));
        let (name, g) = club_long_name(id);
        match kind {
            1 => {
                if second > limit() {
                    if second > 50000 {
                        fmt(buf, 0x9c8ca4, a, b); // injected, now <b> available
                    } else {
                        fmt(buf, 0x9c8c10, a); // injected, only a very small amount
                    }
                } else if second < 0 {
                    fmt(buf, 0x9c8b78, a); // injected into the accounts, still in debt
                } else {
                    fmt(buf, 0x9c8ac8, a); // injected into the club, very little left
                }
            }
            2 => {
                if second > 50000 && second > limit() {
                    covered!("sbA_3 new board with funds");
                    fmt(buf, 0x9c8a00, g, g, name, b); // new board, debts cleared, <b> available
                } else if first as i32 > 50000 {
                    fmt(buf, 0x9c8934, g, g, name, a); // new board with <a>
                } else {
                    fmt(buf, 0x9c8878, g, g, name); // new board, a financial package agreed
                }
                exe::text_add_link(out, name as *const u8, 0x7d5, club);
            }
            3 => { fmt(buf, 0x9c8d90, a); } // the board paid <a> of the debts
            4 => { fmt(buf, 0x9c8d2c, a); } // injected for the running costs
            5 => { fmt(buf, 0x9c8e08, a); } // <a> from new shares
            6 => { fmt(buf, 0x9c8e7c, a); } // a new sponsorship deal of <a>
            7 => {
                fmt(buf, 0x9c87d0, g, g, name); // the club became a PLC
                exe::text_add_link(out, name as *const u8, 0x7d5, club);
            }
            _ => {}
        }
    }
    exe::text_set_string(out, buf as *const u8);
}

pub(crate) unsafe extern "thiscall" fn compare_write_finance_boost_news_text(this: usize, news: usize, full: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_FINANCE_BOOST_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, full, out), |t| write_finance_boost_news_text(this, news, full, t),
        || format!("write_finance_boost_news_text(news {:#x}, full {})", news, full));
}

// ---------- sbI_1: the UEFA seeding object, the euro.cfg club order and the euro.cfg check ----------

/// Builds the UEFA seeding object, for a new game or from UefaSeeding.tmp.
///
/// - The CD check (`find_game_cd`, the no-CD patch read at 0x9033a2 and 0x9033e4).
/// - `intertoto_volunteers()` 0, `intertoto_volunteer_count()` 0 and the 50 national cup finals (`cup_finals_addr()`,
/// 600 bytes) all −1.
/// - When `uefa_seeding_load_from_temp_file` reads the temporary file, nothing else.
/// - Otherwise `season_year()` 0 and the nation table rebuilt: each nation of `G_NATION_TABLE` (in table order) whose
/// continent is Europe (`KEY_CONTINENT_EUROPE`) gets the next entry (`seeding_nation_entry`): its id, the nation, the
/// coefficient 0, the Champions League, UEFA Cup and Intertoto places 0, the season points 0 and the clubs in the cups
/// 0; `nation_count()` counts them.
///
/// Returns this.
///
/// Defect of the original: the table has room for 60 entries (up to `uefa_seeding::NATION_COUNT`) and the count is
/// a signed byte, with no bound: a database with more European nations writes over the count and what follows.
/// Original: `UefaSeeding::UefaSeeding` (0x903360, uefa_seeding.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn new_uefa_seeding(this: usize) -> usize {
    let seeding = UefaSeeding(this);
    find_game_cd(0x9033a2, 0x9033e4);
    seeding.set_intertoto_volunteers(0);
    seeding.set_intertoto_volunteer_count(0);
    for k in 0..0x96 {
        write_i32(seeding.cup_finals_addr() + 4 * k, -1);
    }
    if uefa_seeding_load_from_temp_file(this) != 0 {
        covered!("sbI_1 seeding from the temporary file");
        return this;
    }
    covered!("sbI_1 new seeding table");
    seeding.set_season_year(0);
    seeding.set_nation_count(0);
    for nation in european_nations() {
        let e = seeding_nation_entry(this, seeding.nation_count() as i32);
        write_u32(e, read_u32(nation.addr())); // +0: the nation id
        write_usize(e + 4, nation.addr()); // +4: the nation
        write_u32(e + 8, 0); // +8: the coefficient (float)
        write_u8(e + uefa_seeding_nation::CHAMPIONS_LEAGUE_PLACES, 0);
        write_u8(e + uefa_seeding_nation::UEFA_CUP_PLACES, 0);
        write_u8(e + uefa_seeding_nation::INTERTOTO_PLACES, 0);
        write_i16(e + uefa_seeding_nation::SEASON_POINTS, 0);
        write_u8(e + uefa_seeding_nation::CLUBS_IN_CUPS, 0);
        seeding.set_nation_count(seeding.nation_count().wrapping_add(1)); // sbI_1: one more European nation
    }
    this
}

/// The nations of `G_NATION_TABLE` whose continent is Europe (`KEY_CONTINENT_EUROPE`), in table order.
pub(crate) unsafe fn european_nations() -> Vec<Nation> {
    (0..read_i32(G_NATION_COUNT).max(0) as usize)
        .map(|i| Nation(read_usize(G_NATION_TABLE) + i * nation::SIZE))
        .filter(|n| n.continent() != 0 && read_u32(n.continent()) == read_u32(KEY_CONTINENT_EUROPE))
        .collect()
}

/// Comparer for `new_uefa_seeding`: only the original runs (it waits for the CD and reads the temporary file). The 50
/// cup finals must be empty when the table is new (`season_year()` 0, which the saved games never have) and the nation
/// table must hold the European nations in order, with everything else 0.
pub(crate) unsafe extern "thiscall" fn compare_new_uefa_seeding(this: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_NEW_UEFA_SEEDING)(this);
    let seeding = UefaSeeding(this);
    if seeding.season_year() != 0 {
        SCOREBOARD.record(r == this, || format!("new_uefa_seeding (from the file): returned {:#x}, this {:#x}", r, this));
        return r;
    }
    let plan = european_nations();
    let finals_empty = (0..0x96).all(|k| read_i32(seeding.cup_finals_addr() + 4 * k) == -1);
    let wrong = (0..plan.len()).find(|&k| {
        let e = seeding_nation_entry(this, k as i32);
        read_u32(e) != read_u32(plan[k].addr()) || read_usize(e + 4) != plan[k].addr()
            || core::slice::from_raw_parts((e + 8) as *const u8, 10).iter().any(|&b| b != 0)
    });
    SCOREBOARD.record(r == this && finals_empty && seeding.nation_count() as usize == plan.len() && wrong.is_none()
        && seeding.intertoto_volunteers() == 0 && seeding.intertoto_volunteer_count() == 0,
        || format!("new_uefa_seeding: {} nations (plan {}), cup finals empty {}, first wrong entry {:?}, volunteers {:#x}/{}",
            seeding.nation_count(), plan.len(), finals_empty, wrong, seeding.intertoto_volunteers(), seeding.intertoto_volunteer_count()));
    r
}

pub(crate) const FN_NATION_GET_ENGLISH_NAME_SBI: usize = 0x5453f0; // nation_get_english_name cdecl(nation) -> text

/// The English name of a nation (`nation_get_english_name`).
pub(crate) unsafe fn english_nation_name(nation: usize) -> usize {
    let name: unsafe extern "C" fn(usize) -> usize = core::mem::transmute(FN_NATION_GET_ENGLISH_NAME_SBI);
    name(nation)
}

/// Puts the clubs listed in euro.cfg at the front of their nation's block in the European clubs table.
///
/// - `table` holds `count` (short) 12-byte entries (`european_club_entry`: +0 the club, +4 the nation id), sorted by
/// nation. CM3_DATA\euro.cfg ("r") is read line by line (`exe::utils_read_config_line` into the text buffer 0xde1f64);
/// without the file, nothing.
/// - A header "*<nation>": the first seeding entry (`seeding_nation_entry`, up to `nation_count()`) whose nation's
/// English name is in the line (`exe::crt_strstr`). None, or a null nation: the next line is read and taken as a header.
/// - The nation's first entry in the table: `exe::crt_bsearch` with the key (nation id at +4, 0xff at +8) and the game's
/// comparer 0x905ce0, then back while the entry before has the same nation id. Not found: the next line is read and
/// taken as a header.
/// - Each following line up to the next header: from the cursor (the nation's first entry at the start), the first
/// entry of the nation (the scan stops at an entry of another nation, `club::NATION`) whose club's English name is in
/// the line is swapped with the cursor's entry and the cursor moves on one.
/// - The file is closed when the lines end.
///
/// Defects of the original: a line that is not a header where a header is expected (the first line, or the line after
/// a header whose nation is not found) makes it spin forever on that line; the table's last entry is never looked at.
/// Original: `UefaSeeding::apply_euro_cfg_order` (0x9059e0, uefa_seeding.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn apply_euro_cfg_order(this: usize, table: usize, count: u32) {
    let seeding = UefaSeeding(this);
    let n = count as i16 as i32;
    let last = (table as isize + (n as isize - 1) * 12) as usize;
    let f = exe::crt_fopen(exe::utils_build_file_path(0x9b5348, 0xaa1a64), 0x9899fc); // "CM3_DATA", "euro.cfg", "r"
    if f == 0 {
        return;
    }
    let line = 0xde1f64usize; // the shared text buffer
    let read = || exe::utils_read_config_line(f, line as *mut u8) != 0;
    if !read() {
        exe::crt_fclose(f);
        return;
    }
    'header: loop {
        if read_u8(line) != b'*' {
            covered!("sbI_1 euro.cfg stuck");
            loop {
                core::hint::spin_loop(); // the original tests the same line forever
            }
        }
        let mut found = 0usize;
        let mut k = 0i8;
        while k < seeding.nation_count() {
            let e = seeding_nation_entry(this, k as i32);
            if exe::crt_strstr(line, english_nation_name(read_usize(e + 4))) != 0 {
                found = e;
                break;
            }
            k += 1;
        }
        let nation = if found != 0 { read_usize(found + 4) } else { 0 };
        let mut first = 0usize;
        if nation != 0 {
            let mut key = [0u8; 12];
            key[4..8].copy_from_slice(&read_u32(nation).to_le_bytes()); // the nation id
            key[8] = 0xff;
            first = exe::crt_bsearch(key.as_ptr() as usize, table, n as u32, 12, 0x905ce0usize);
        }
        if first == 0 {
            if !read() {
                break;
            }
            continue 'header;
        }
        covered!("sbI_1 euro.cfg nation");
        let id = read_u32(nation);
        while first > table && read_u32(first - 12 + 4) == id {
            first -= 12;
        }
        let mut cursor = first;
        loop {
            if !read() {
                break 'header;
            }
            if read_u8(line) == b'*' {
                continue 'header;
            }
            let mut q = cursor;
            while q < last {
                if exe::crt_strstr(line, exe::club_get_english_name(read_usize(q))) != 0 {
                    covered!("sbI_1 euro.cfg club moved up");
                    for b in 0..12 {
                        let (x, y) = (read_u8(cursor + b), read_u8(q + b));
                        write_u8(cursor + b, y); // sbI_1: the listed club to the cursor
                        write_u8(q + b, x);
                    }
                    cursor += 12;
                    break;
                }
                q += 12;
                if Club(read_usize(q)).nation().addr() != nation {
                    break;
                }
            }
        }
    }
    exe::crt_fclose(f);
}

/// Comparer for `apply_euro_cfg_order`: both run side by side on the table (they read the same file).
pub(crate) unsafe extern "thiscall" fn compare_apply_euro_cfg_order(this: usize, table: usize, count: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_APPLY_EURO_CFG_ORDER);
    let n = (count as i16 as i32).max(0) as usize;
    let regions = [(table, n * 12)];
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, table, count), || apply_euro_cfg_order(this, table, count));
    SCOREBOARD.record(equal, || format!("apply_euro_cfg_order({} entries) original={:x?} rust={:x?}", n, mo, mr));
}

/// Walks euro.cfg as `validate_euro_cfg` does and calls `report` with the format and the line of each box it shows;
/// returns false where the original spins forever. The line buffer is local.
///
/// - CM3_DATA\euro.cfg ("r"; none: nothing), line by line (`exe::utils_read_config_line`).
/// - A header "*<nation>": the first nation of `G_NATION_TABLE` whose English name is in the line (`exe::crt_strstr`);
/// none: the box "Euro config, nation %s not found" (0xaa1a90) and the next line is taken as a header.
/// - The lines up to the next header: the first club of `G_CLUB_TABLE` whose English name is in the line; the box
/// "Euro config, club %s not found" (0xaa1a70) only with no clubs at all.
///
/// Defects of the original: a line that is not a header where a header is expected (the first one, or the line after
/// a nation not found) makes it spin forever on that line; a club not found shows no box (the pointer it tests is
/// the club count × the record size, not 0).
pub(crate) unsafe fn scan_euro_cfg(report: &mut dyn FnMut(usize, usize)) -> bool {
    let f = exe::crt_fopen(exe::utils_build_file_path(0x9b5348, 0xaa1a64), 0x9899fc); // "CM3_DATA", "euro.cfg", "r"
    if f == 0 {
        return true;
    }
    // simplification: a bigger line buffer; the original's 200 bytes would overflow its frame with a longer line
    let mut buffer = [0u8; 0x800];
    let line = buffer.as_mut_ptr() as usize;
    let read = || exe::utils_read_config_line(f, line as *mut u8) != 0;
    let mut more = read();
    let mut ends = true;
    'header: while more {
        if read_u8(line) != b'*' {
            ends = false;
            break;
        }
        let nation = (0..read_i32(G_NATION_COUNT).max(0) as usize)
            .map(|i| read_usize(G_NATION_TABLE) + i * nation::SIZE)
            .find(|&p| exe::crt_strstr(line, english_nation_name(p)) != 0)
            .unwrap_or(0);
        if nation == 0 {
            covered!("sbI_1 euro.cfg unknown nation");
            report(0xaa1a90, line); // "Euro config, nation %s not found"
            more = read();
            continue;
        }
        loop {
            if !read() {
                break 'header;
            }
            if read_u8(line) == b'*' {
                continue 'header;
            }
            let clubs = read_i32(G_CLUB_COUNT);
            let known = (0..clubs.max(0) as isize).any(|i| exe::crt_strstr(line, exe::club_get_english_name(club_at(i))) != 0);
            if !known && clubs <= 0 {
                report(0xaa1a70, line); // "Euro config, club %s not found"
            }
        }
    }
    exe::crt_fclose(f);
    ends
}

/// Checks euro.cfg against the database ("-verifyeurocfg" on the command line, at game creation): for each "*<nation>"
/// header whose nation is not found, the "Error" box "Euro config, nation %s not found" (formatted into 0xde1f64); for
/// the club lines, the box "Euro config, club %s not found" only when there are no clubs (`scan_euro_cfg`).
///
/// Defects of the original: see `scan_euro_cfg` (it spins forever on a line that is not a header where one is expected,
/// and never reports an unknown club).
/// Original: `validate_euro_cfg` (0x905d40, uefa_seeding.cpp [inference: between the UefaSeeding routines], cdecl).
pub(crate) unsafe extern "C" fn validate_euro_cfg() {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let ends = scan_euro_cfg(&mut |text, line| {
        format(0xde1f64, text, line);
        exe::gui_show_message_box(0x9870e0, 0xde1f64usize, 0); // "Error"
    });
    if !ends {
        covered!("sbI_1 euro.cfg check stuck");
        loop {
            core::hint::spin_loop(); // the original tests the same line forever
        }
    }
}

/// Comparer for `validate_euro_cfg`: only the original runs (it shows the boxes). Each box formats its text into the
/// text buffer 0xde1f64 first, so its first byte is cleared before and, afterwards, the buffer must still be empty when
/// the copy (without boxes) finds nothing, or hold the copy's last text.
pub(crate) unsafe extern "C" fn compare_validate_euro_cfg() {
    let first = read_u8(0xde1f64);
    write_u8(0xde1f64, 0);
    original_fn::<unsafe extern "C" fn()>(IDX_VALIDATE_EURO_CFG)();
    let shown = c_string_bytes(0xde1f64);
    if shown.is_empty() {
        write_u8(0xde1f64, first);
    }
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let mut last = Vec::new();
    let mut boxes = 0;
    let ends = scan_euro_cfg(&mut |text, line| {
        let mut b = [0u8; 0x900];
        format(b.as_mut_ptr() as usize, text, line);
        last = c_string_bytes(b.as_ptr() as usize);
        boxes += 1;
    });
    SCOREBOARD.record(ends && shown == last, || format!("validate_euro_cfg: original's last box {:?}, the copy's {} boxes, last {:?}, ends {}",
        String::from_utf8_lossy(&shown), boxes, String::from_utf8_lossy(&last), ends));
}

// ---------- sbI_2: the friendlies competition, the host table and the weather objects ----------

pub(crate) const FN_FRIENDLY_LOAD_FROM_TEMP_FILE_SBI: usize = 0x5c8a00; // Friendly::load_from_temp_file thiscall(this, unused) ret 4 -> 1/0

/// Builds the friendlies competition, for a new game or from Friendly.tmp.
///
/// - The Comp base (`exe::new_comp`), `preseason_base_date_addr()` an empty date (`exe::date_date_54a110`), the 127
/// tournament slots (`friendly::TOURNAMENT_SLOTS`, 0x69 bytes each; `exe::crt_vector_constructor_iterator` with the
/// slot constructor 0x5c22c0 and the empty destructor 0x5a53c0), the Friendly vtable (0x96ae7c) and
/// `league::STAGE_INDEX` 0xff (the main competition).
/// - The CD check (`find_game_cd`, the no-CD patch read at 0x5c2026 and 0x5c2068).
/// - `league::COMPETITION` = the friendlies record (`KEY_CLUB_COMP_FRIENDLY` in `G_CLUB_COMP_TABLE`, 0x6b bytes each);
/// `first_tournament_comp_id()` = `G_CLUB_COMP_COUNT` − 127.
/// - `friendly::PRESEASON_PLAN_DAY_A` = the day of 24 June 1998 and `friendly::PRESEASON_PLAN_DAY_B` the day of 3
/// January 1998 (`exe::date_date_549f70`, months from 0).
/// - The friendly, scheduled slot, pending tournament and request reply lists, the planned friendlies, their count and
/// capacity 0 (`planned_next_index()` is not touched).
/// - The international date table (`build_international_date_table`), the sorted nation list (`build_nation_list`) and
/// the banned nation pairs (`init_banned_nation_pairs`).
/// - `friendly::NATION_LISTS` = malloc of 4 × `G_NATION_COUNT`; none: the "Error" box (friendly.cpp line 0x69) and stop.
/// - When `Friendly::load_from_temp_file` (with 1) reads the temporary file, nothing else. Otherwise each tournament
/// slot is emptied (owner 0, its index at +0x64, created competition +0x65 0) and each nation gets a new empty list
/// (`exe::crt_operator_new` of 0xe bytes, `exe::new_llist`; 0 when the allocation fails).
///
/// Returns this.
/// Original: `Friendly::Friendly` (0x5c1f80, friendly.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn new_friendly(this: usize) -> usize {
    let fr = Friendly(this);
    exe::new_comp(this);
    exe::date_date_54a110(fr.preseason_base_date_addr());
    exe::crt_vector_constructor_iterator(this + friendly::TOURNAMENT_SLOTS, 0x69, 0x7f, 0x5c22c0usize, 0x5a53c0usize); // the slot constructor, the empty destructor
    write_usize(this, 0x96ae7c); // the Friendly vtable
    write_u8(this + league::STAGE_INDEX, 0xff);
    find_game_cd(0x5c2026, 0x5c2068);
    write_usize(this + league::COMPETITION, read_usize(G_CLUB_COMP_TABLE) + read_usize(KEY_CLUB_COMP_FRIENDLY) * 0x6b);
    fr.set_first_tournament_comp_id(read_i32(G_CLUB_COMP_COUNT).wrapping_sub(0x7f) as i16);
    let (mut june, mut january) = ([0u16; 4], [0u16; 4]);
    exe::date_date_549f70(&mut june, 0x18, 5, 0x7ce, u32::MAX); // sbI_2: 24 June 1998
    exe::date_date_549f70(&mut january, 3, 0, 0x7ce, u32::MAX); // 3 January 1998
    write_u16(this + friendly::PRESEASON_PLAN_DAY_A, june[0]);
    write_u16(this + friendly::PRESEASON_PLAN_DAY_B, january[0]);
    for field in [friendly::FRIENDLY_MATCH_LIST, friendly::SCHEDULED_SLOT_LIST, friendly::PENDING_TOURNAMENT_LIST,
                  friendly::REQUEST_REPLY_LIST, friendly::PLANNED_FRIENDLIES, friendly::PLANNED_COUNT, friendly::PLANNED_CAPACITY] {
        write_u32(this + field, 0);
    }
    build_international_date_table(this);
    build_nation_list(this);
    init_banned_nation_pairs(this);
    let lists = exe::crt_malloc(read_u32(G_NATION_COUNT).wrapping_mul(4));
    write_usize(this + friendly::NATION_LISTS, lists);
    if lists == 0 {
        show_error_box(0x9cd0a0, 0x69); // friendly.cpp
        return this;
    }
    let load: unsafe extern "thiscall" fn(usize, u32) -> u32 = core::mem::transmute(FN_FRIENDLY_LOAD_FROM_TEMP_FILE_SBI);
    if load(this, 1) != 0 {
        covered!("sbI_2 friendlies from the temporary file");
        return this;
    }
    covered!("sbI_2 new friendlies");
    for k in 0..0x7f {
        let slot = this + friendly::TOURNAMENT_SLOTS + k * 0x69;
        write_u32(slot, 0); // +0: the owner
        write_u8(slot + 0x64, k as u8); // +0x64: the slot index
        write_u32(slot + 0x65, 0); // +0x65: the created competition
    }
    let mut k = 0usize;
    while (k as i32) < read_i32(G_NATION_COUNT) {
        let mut list = exe::crt_operator_new(0xe);
        if list != 0 {
            list = exe::new_llist(list);
        }
        write_usize(read_usize(this + friendly::NATION_LISTS) + 4 * k, list);
        k += 1;
    }
    this
}

/// Comparer for `new_friendly`: only the original runs (it builds the Comp base and the lists, which cannot be built
/// twice). It checks what the constructor sets whatever the path: the vtable, the competition record, the first
/// tournament id, both planning days and the per-nation list array.
pub(crate) unsafe extern "thiscall" fn compare_new_friendly(this: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_NEW_FRIENDLY)(this);
    let fr = Friendly(this);
    let (mut june, mut january) = ([0u16; 4], [0u16; 4]);
    exe::date_date_549f70(&mut june, 0x18, 5, 0x7ce, u32::MAX);
    exe::date_date_549f70(&mut january, 3, 0, 0x7ce, u32::MAX);
    let competition = read_usize(G_CLUB_COMP_TABLE) + read_usize(KEY_CLUB_COMP_FRIENDLY) * 0x6b;
    SCOREBOARD.record(r == this && read_usize(this) == 0x96ae7c && read_usize(this + league::COMPETITION) == competition
        && fr.first_tournament_comp_id() == read_i32(G_CLUB_COMP_COUNT).wrapping_sub(0x7f) as i16
        && read_u16(this + friendly::PRESEASON_PLAN_DAY_A) == june[0] && read_u16(this + friendly::PRESEASON_PLAN_DAY_B) == january[0]
        && read_usize(this + friendly::NATION_LISTS) != 0,
        || format!("new_friendly: vtable {:#x}, competition {:#x} (plan {:#x}), first tournament {}, days {}/{} (plan {}/{}), nation lists {:#x}",
            read_usize(this), read_usize(this + league::COMPETITION), competition, fr.first_tournament_comp_id(),
            read_u16(this + friendly::PRESEASON_PLAN_DAY_A), read_u16(this + friendly::PRESEASON_PLAN_DAY_B), june[0], january[0],
            read_usize(this + friendly::NATION_LISTS)));
    r
}

/// Builds the host table of the international competitions, for a new game or from HostCountry.tmp.
///
/// - The CD check (`find_game_cd`, the no-CD patch read at 0x5f97fa and 0x5f983d).
/// - When `load_temp_file` reads the temporary file, nothing else.
/// - Otherwise the count (+4, short) is 57 and the table ([this]) a malloc of 57 × `HOST_ENTRY_SIZE`; none: the
/// "Error" box (host_country.cpp line 0x50) and stop. The default table (`init_default_table`) sorted by edition year,
/// then decision day (`exe::crt_qsort` with the game's comparer 0x5fb3f0).
///
/// Returns this.
/// Original: `HostCountry::HostCountry` (0x5f97c0, host_country.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn new_host_country(this: usize) -> usize {
    find_game_cd(0x5f97fa, 0x5f983d);
    if load_temp_file(this) != 0 {
        covered!("sbI_2 hosts from the temporary file");
        return this;
    }
    covered!("sbI_2 new host table");
    write_i16(this + 4, 0x39); // +4: the entry count, 57
    let table = exe::crt_malloc((0x39 * HOST_ENTRY_SIZE) as u32);
    write_usize(this, table); // +0: the entries
    if table == 0 {
        show_error_box(0x9cf0d8, 0x50); // host_country.cpp
        return this;
    }
    init_default_table(this);
    exe::crt_qsort(read_usize(this), read_i16(this + 4) as i32 as u32, HOST_ENTRY_SIZE as u32, 0x5fb3f0usize); // sbI_2: sorted
    this
}

/// Comparer for `new_host_country`: only the original runs (it allocates the table and draws the decision days); the
/// table must be there and in the order of the game's comparer 0x5fb3f0.
pub(crate) unsafe extern "thiscall" fn compare_new_host_country(this: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_NEW_HOST_COUNTRY)(this);
    let order: unsafe extern "C" fn(usize, usize) -> i32 = core::mem::transmute(0x5fb3f0usize);
    let (table, n) = (read_usize(this), read_i16(this + 4) as i32);
    let unsorted = if table == 0 { None } else {
        (1..n.max(0) as usize).find(|&k| order(table + (k - 1) * HOST_ENTRY_SIZE, table + k * HOST_ENTRY_SIZE) > 0)
    };
    SCOREBOARD.record(r == this && table != 0 && n > 0 && unsorted.is_none(),
        || format!("new_host_country: table {:#x}, {} entries, first out of order {:?}", table, n, unsorted));
    r
}

/// Builds the weather object: the CD check (`find_game_cd`, the no-CD patch read at 0x9226fe and 0x922741), the region
/// count (+8), the regions (+0) and the city table (+4) zeroed, and the regions and the cities' weather from
/// CM3_DATA\weather.cfg (`load_config`). Returns this.
/// Original: `Weather::Weather` (0x9226c0, weather.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn new_weather(this: usize) -> usize {
    find_game_cd(0x9226fe, 0x922741);
    write_u32(this + 8, 0); // +8: the region count
    write_u32(this, 0); // +0: the regions
    write_u32(this + 4, 0); // +4: the city table
    covered!("sbI_2 new weather");
    load_config(this); // sbI_2: the weather.cfg
    this
}

/// Comparer for `new_weather`: only the original runs (it reads weather.cfg and draws each city's weather); the regions,
/// the city table and the region count must be there.
pub(crate) unsafe extern "thiscall" fn compare_new_weather(this: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_NEW_WEATHER)(this);
    SCOREBOARD.record(r == this && read_usize(this) != 0 && read_usize(this + 4) != 0 && read_i32(this + 8) > 0,
        || format!("new_weather: regions {:#x}, cities {:#x}, {} regions", read_usize(this), read_usize(this + 4), read_i32(this + 8)));
    r
}

// ---------- sbI_3: the stadium bookings and venues object ----------

/// Builds the stadium object (bookings and neutral venues), for a new game or from Stadium.tmp.
///
/// - The CD check (`find_game_cd`, the no-CD patch read at 0x85b6b0 and 0x85b6f4).
/// - The bookings, their count and capacity and the venues, their count and capacity (`stadium_obj`) 0
/// (`stadium_obj::VENUE_SORT` is not touched).
/// - When `stadium_load_from_temp_file` reads the temporary file, nothing else.
/// - Otherwise the national teams lose their ground: from the last club of `G_CLUB_TABLE` down to the first of the
/// national team rows (`G_CLUB_COUNT` − `G_NATION_COUNT`, both read again at each step), each one that is a national
/// team (`exe::club_is_national_team`) gets no stadium (`set_stadium`); then the neutral venues list
/// (`build_venue_list`).
///
/// Returns this.
/// Original: `Stadium::Stadium` (0x85b670, stadium.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn new_stadium_manager(this: usize) -> usize {
    find_game_cd(0x85b6b0, 0x85b6f4);
    for field in [stadium_obj::BOOKINGS, stadium_obj::BOOKING_COUNT, stadium_obj::BOOKING_CAPACITY,
                  stadium_obj::VENUES, stadium_obj::VENUE_COUNT, stadium_obj::VENUE_CAPACITY] {
        write_u32(this + field, 0);
    }
    if stadium_load_from_temp_file(this) != 0 {
        covered!("sbI_3 stadiums from the temporary file");
        return this;
    }
    covered!("sbI_3 new stadium object");
    let mut i = read_i32(G_CLUB_COUNT) - 1;
    while i >= read_i32(G_CLUB_COUNT) - read_i32(G_NATION_COUNT) {
        let club = club_at(i as isize);
        if exe::club_is_national_team(club) != 0 {
            club.set_stadium(Stadium(0)); // sbI_3: a national team without a ground
        }
        i -= 1;
    }
    build_venue_list(this);
    this
}

/// Comparer for `new_stadium_manager`: only the original runs (it waits for the CD, reads the temporary file and
/// allocates the venues); the bookings must be within their capacity and the venues there.
pub(crate) unsafe extern "thiscall" fn compare_new_stadium_manager(this: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_NEW_STADIUM_MANAGER)(this);
    let (bookings, capacity) = (read_i32(this + stadium_obj::BOOKING_COUNT), read_i32(this + stadium_obj::BOOKING_CAPACITY));
    let (venues, count) = (read_usize(this + stadium_obj::VENUES), read_i32(this + stadium_obj::VENUE_COUNT));
    SCOREBOARD.record(r == this && bookings <= capacity && venues != 0 && count > 0,
        || format!("new_stadium_manager: bookings {}/{}, venues {:#x} ({})", bookings, capacity, venues, count));
    r
}

/// The id of the club of the person's main contract (`transfer_manager_main_contract_stored`, not of type 5), or −1.
/// The original looks the contract up twice (both lookups land in `G_CONTRACT_LOOKUP_RESULT`); a contract that
/// vanished between them would read address 0, as the copy does.
pub(crate) unsafe fn news_contract_club_id_or_none(p: Staff) -> u32 {
    let c = transfer_manager_main_contract_stored(p.addr());
    if c.is_null() || c.contract_type() & 0x3f == 5 || friendly_club_by_id(c.club()).is_null() {
        return u32::MAX;
    }
    read_u32(offer_contract_club(transfer_manager_main_contract_stored(p.addr()), true))
}

/// The id of the club of the person's main contract (not of type 5) for a news slot; without one the original reads
/// address 0 (and crashes), as the copy does.
pub(crate) unsafe fn news_contract_club_id(p: Staff) -> u32 {
    read_u32(offer_contract_club(transfer_manager_main_contract_stored(p.addr()), true))
}

/// Sends the local news item to the first `count` clubs of `clubs` (`exe::news_send_to_club_manager`).
pub(crate) unsafe fn send_news_to_clubs(n: usize, clubs: &[usize], count: i8) {
    for &c in clubs.iter().take(if count > 0 { count as usize } else { 0 }) {
        exe::news_send_to_club_manager(read_usize(G_NEWS), n, c);
    }
}

/// Posts the news that the selling club answered a transfer bid with a counter demand, to the bidding club.
///
/// `post_offer_negotiation_news(negotiation, offer)`, from `add_transfer_negotiation` (0x8be9d0) when the buyer is
/// human and the offer is not a loan. The recipients come from the offer
/// (`exe::transfer_manager_collect_offer_news_recipients` with 1, up to 30); the news 0xfa2 is built even with none.
/// Slots: 0..3 the player (the negotiation's `target_staff_id()`, `write_person_news_slots`), 4 the negotiation's
/// `buyer_club_id()`, 5 the club of the player's main contract (`news_contract_club_id`), 6 and 7 the offer's
/// `slot_index()` and `serial()`, 8 and 9 the negotiation's, 10 the negotiation's `fee()`, 11 the offer's `status()`
/// (signed), 12 the negotiation's total value (`exe::transfer_offer_get_total_value` with 0, 1, 0, 1); from 14, four
/// slots for each of the first three exchange players of the negotiation (`exchange_players()`, rewound), and 13 the
/// count of all of them. Then the item goes to each recipient.
/// Original: `TRANSFER_MANAGER::post_offer_negotiation_news` (0x8d6bf0, transfer_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn post_offer_negotiation_news(this: usize, negotiation: usize, offer: usize) {
    let negotiation = Offer(negotiation);
    let offer = Offer(offer);
    let p = staff_records_staff_by_id(negotiation.target_staff_id());
    let mut clubs = [0usize; 30];
    let q = exe::transfer_manager_collect_offer_news_recipients(this, offer, 1, clubs.as_mut_ptr(), 0x1e) as i8;
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xfa2, 0);
    write_person_news_slots(n, 0, p);
    exe::newsitem_set_slot(n, 4, negotiation.buyer_club_id() as u32);
    exe::newsitem_set_slot(n, 5, news_contract_club_id(p));
    exe::newsitem_set_slot(n, 6, offer.slot_index() as u32);
    exe::newsitem_set_slot(n, 7, offer.serial() as u32);
    exe::newsitem_set_slot(n, 8, negotiation.slot_index() as u32);
    exe::newsitem_set_slot(n, 9, negotiation.serial() as u32);
    exe::newsitem_set_slot(n, 10, negotiation.fee() as u32);
    exe::newsitem_set_slot(n, 11, offer.status() as i8 as i32 as u32);
    exe::newsitem_set_slot(n, 12, exe::transfer_offer_get_total_value(negotiation, 0, 1, 0, 1) as u32);
    let mut count: i8 = 0;
    let list = negotiation.exchange_players();
    if !list.is_null() {
        transfer_manager_llist_rewind(list);
        let mut x = exe::llist_get_next(list);
        while x != 0 {
            let e = staff_records_staff_by_id(read_usize(x));
            if count < 3 {
                covered!("rx05_1 exchange player in the negotiation news");
                write_person_news_slots(n, 0xe + 4 * count, e);
            }
            count += 1;
            x = exe::llist_get_next(negotiation.exchange_players());
        }
    }
    exe::newsitem_set_slot(n, 0xd, count as i32 as u32);
    send_news_to_clubs(n, &clubs, q);
}

/// Comparer for `post_offer_negotiation_news`: the original only (the item goes to the managers' inboxes).
pub(crate) unsafe extern "thiscall" fn compare_post_offer_negotiation_news(this: usize, negotiation: usize, offer: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_POST_OFFER_NEGOTIATION_NEWS)(this, negotiation, offer) // simplification: original only
}

/// Posts the news that the player's club wants to negotiate over a loan offer, to the bidding club.
///
/// `post_loan_negotiation_news(negotiation, offer)`, from `add_transfer_negotiation` (0x8be9d0) when the buyer is human
/// and the offer is a loan. News 0xfc0: 0..3 the player (the offer's `target_staff_id()`), 4 the negotiation's
/// `buyer_club_id()`, 5 the club of the player's main contract (`news_contract_club_id`), 6 and 7 the offer's
/// `slot_index()` and `serial()`, 8 and 9 the negotiation's, 10 the offer's `status()` (signed); it goes to the club
/// of the offer's `buyer_club_id()`.
/// Original: `TRANSFER_MANAGER::post_loan_negotiation_news` (0x8e4610, transfer_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn post_loan_negotiation_news(_this: usize, negotiation: usize, offer: usize) {
    let negotiation = Offer(negotiation);
    let offer = Offer(offer);
    let p = staff_records_staff_by_id(offer.target_staff_id());
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xfc0, 0);
    write_person_news_slots(n, 0, p);
    exe::newsitem_set_slot(n, 4, negotiation.buyer_club_id() as u32);
    exe::newsitem_set_slot(n, 5, news_contract_club_id(p));
    exe::newsitem_set_slot(n, 6, offer.slot_index() as u32);
    exe::newsitem_set_slot(n, 7, offer.serial() as u32);
    exe::newsitem_set_slot(n, 8, negotiation.slot_index() as u32);
    exe::newsitem_set_slot(n, 9, negotiation.serial() as u32);
    exe::newsitem_set_slot(n, 10, offer.status() as i8 as i32 as u32);
    covered!("rx05_1 loan negotiation news");
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, friendly_club_by_id(offer.buyer_club_id()));
}

/// Comparer for `post_loan_negotiation_news`: the original only (the item goes to the manager's inbox).
pub(crate) unsafe extern "thiscall" fn compare_post_loan_negotiation_news(this: usize, negotiation: usize, offer: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_POST_LOAN_NEGOTIATION_NEWS)(this, negotiation, offer) // simplification: original only
}

/// Posts the news that a player offered in a part exchange refused the move and left the deal.
///
/// `post_swap_player_rejects_news(offer, person, reason)`, from `accept_transfer_bid` (0x8c0080). The recipients come
/// from the offer (`exe::transfer_manager_collect_offer_news_recipients` with 3, up to 2); with none, nothing. News
/// 0xfaf: 0 the id of the club of the target's main contract (`news_contract_club_id`; none reads address 0), 1 the
/// offer's `buyer_club_id()`, 2..5 the target (`target_staff_id()`), 6..9 the exchange player `person`, 10 `reason`,
/// 11 the offer's `fee()`.
/// Original: `TRANSFER_MANAGER::post_swap_player_rejects_news` (0x8d8910, transfer_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn post_swap_player_rejects_news(this: usize, offer: usize, person: usize, reason: u32) {
    let offer = Offer(offer);
    let p = staff_records_staff_by_id(offer.target_staff_id());
    let seller = offer_contract_club(transfer_manager_main_contract_stored(p.addr()), true);
    let buyer = friendly_club_by_id(offer.buyer_club_id());
    let mut clubs = [0usize; 2];
    let q = exe::transfer_manager_collect_offer_news_recipients(this, offer, 3, clubs.as_mut_ptr(), 2) as i8;
    if q == 0 {
        return;
    }
    covered!("rx05_1 swap player rejects news");
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xfaf, 0);
    exe::newsitem_set_slot(n, 0, read_u32(seller));
    exe::newsitem_set_slot(n, 1, read_u32(buyer.addr()));
    write_person_news_slots(n, 2, p);
    write_person_news_slots(n, 6, Staff(person));
    exe::newsitem_set_slot(n, 10, reason);
    exe::newsitem_set_slot(n, 11, offer.fee() as u32);
    send_news_to_clubs(n, &clubs, q);
}

/// Comparer for `post_swap_player_rejects_news`: the original only (the item goes to the managers' inboxes).
pub(crate) unsafe extern "thiscall" fn compare_post_swap_player_rejects_news(this: usize, offer: usize, person: usize, reason: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32)>(IDX_POST_SWAP_PLAYER_REJECTS_NEWS)(this, offer, person, reason) // simplification: original only
}

/// Posts the news that a player left a part exchange deal, to the buying club when a human manages it.
///
/// `post_exchange_player_removed_news(offer, person, value, reason)`, from `remove_exchange_player` (0x8c41c0) and the
/// release of the exchange players (0x8c6ae0). The selling club is the club of the target's main contract (not of
/// type 5; none reads address 0 below, as the original); the buyer is the offer's `buyer_club_id()`. Without a human
/// manager at the buyer (`exe::news_club_has_human_manager`), nothing. News 0xfad: 0 the seller's id, 1 the buyer's,
/// 2..5 the target (`target_staff_id()`), 6..9 the exchange player `person`, 10 `value`, 11 the offer's `fee()`, 12
/// `reason` (signed word); it goes to the buyer.
/// Original: `TRANSFER_MANAGER::post_exchange_player_removed_news` (0x8de150, transfer_manager.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn post_exchange_player_removed_news(_this: usize, offer: usize, person: usize, value: u32, reason: u32) {
    let offer = Offer(offer);
    let p = staff_records_staff_by_id(offer.target_staff_id());
    let seller = offer_contract_club(transfer_manager_main_contract_stored(p.addr()), true);
    let buyer = friendly_club_by_id(offer.buyer_club_id());
    if exe::news_club_has_human_manager(read_usize(G_NEWS), buyer) == 0 {
        return;
    }
    covered!("rx05_2 exchange player removed news");
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xfad, 0);
    exe::newsitem_set_slot(n, 0, read_u32(seller));
    exe::newsitem_set_slot(n, 1, read_u32(buyer.addr()));
    write_person_news_slots(n, 2, p);
    write_person_news_slots(n, 6, Staff(person));
    exe::newsitem_set_slot(n, 10, value);
    exe::newsitem_set_slot(n, 11, offer.fee() as u32);
    exe::newsitem_set_slot(n, 12, reason as i16 as i32 as u32);
    exe::news_send_to_club_manager(read_usize(G_NEWS), n, buyer);
}

/// Comparer for `post_exchange_player_removed_news`: the original only (the item goes to the manager's inbox).
pub(crate) unsafe extern "thiscall" fn compare_post_exchange_player_removed_news(this: usize, offer: usize, person: usize, value: u32, reason: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, u32, u32)>(IDX_POST_EXCHANGE_PLAYER_REMOVED_NEWS)(this, offer, person, value, reason) // simplification: original only
}

/// Posts the news that a transfer is put on hold by a nation's transfer deadline, to the human clubs involved.
///
/// `post_offer_on_hold_news(offer, nation)`, from `hold_offers_at_window_close` (0x8c4e10) when the transfer window of
/// the buyer's or the seller's nation shuts. The recipients: `exe::transfer_manager_collect_offer_news_recipients` with
/// 0xf, up to 30; with none, nothing. News 0xfb4: 0..3 the target (`target_staff_id()`), 4 the offer's
/// `buyer_club_id()`, 5 the club of his main contract or −1 (`news_contract_club_id_or_none`), 6 the `fee()`, 7
/// `pre_contract()` (signed), 8 the total value (`exe::transfer_offer_get_total_value` with 0, 0, 0, 1), 9 the
/// nation's id, 10 the `status()`, 11 `slot_index()`, 12 `serial()`, 13 `offer_type()` (signed bytes).
/// Original: `TRANSFER_MANAGER::post_offer_on_hold_news` (0x8e1150, transfer_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn post_offer_on_hold_news(this: usize, offer: usize, nation: usize) {
    let offer = Offer(offer);
    let p = staff_records_staff_by_id(offer.target_staff_id());
    let mut clubs = [0usize; 30];
    let q = exe::transfer_manager_collect_offer_news_recipients(this, offer, 0xf, clubs.as_mut_ptr(), 0x1e) as i8;
    if q == 0 {
        return;
    }
    covered!("rx05_2 offer on hold news");
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xfb4, 0);
    write_person_news_slots(n, 0, p);
    exe::newsitem_set_slot(n, 4, offer.buyer_club_id() as u32);
    exe::newsitem_set_slot(n, 5, news_contract_club_id_or_none(p));
    exe::newsitem_set_slot(n, 6, offer.fee() as u32);
    exe::newsitem_set_slot(n, 7, offer.pre_contract() as i8 as i32 as u32);
    exe::newsitem_set_slot(n, 8, exe::transfer_offer_get_total_value(offer, 0, 0, 0, 1) as u32);
    exe::newsitem_set_slot(n, 9, read_u32(nation));
    exe::newsitem_set_slot(n, 10, offer.status() as i8 as i32 as u32);
    exe::newsitem_set_slot(n, 11, offer.slot_index() as u32);
    exe::newsitem_set_slot(n, 12, offer.serial() as u32);
    exe::newsitem_set_slot(n, 13, offer.offer_type() as i8 as i32 as u32);
    send_news_to_clubs(n, &clubs, q);
}

/// Comparer for `post_offer_on_hold_news`: the original only (the item goes to the managers' inboxes).
pub(crate) unsafe extern "thiscall" fn compare_post_offer_on_hold_news(this: usize, offer: usize, nation: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_POST_OFFER_ON_HOLD_NEWS)(this, offer, nation) // simplification: original only
}

/// Posts the news that a player accepted a loan move until a date, to the human clubs involved.
///
/// `post_loan_accepted_news(offer, terms)`, from `handle_player_accepted_terms` (0x8c2180) when the loan completes at
/// once. The recipients: `exe::transfer_manager_collect_offer_news_recipients` with 0x5f, up to 30; with none,
/// nothing. News 0xfb6: 0..3 the player (`target_staff_id()`), 4 the offer's `buyer_club_id()`, 5 the club of his
/// main contract (`news_contract_club_id`; none reads address 0, as the original), 7 = 0 (slot 6 stays unset), 8 and 9
/// the loan's end (`contract_expires()` signed, `contract_expires_year()` unsigned) from `terms`.
/// Original: `TRANSFER_MANAGER::post_loan_accepted_news` (0x8e1f10, transfer_manager.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn post_loan_accepted_news(this: usize, offer: usize, terms: usize) {
    let offer = Offer(offer);
    let terms = Contract(terms);
    let p = staff_records_staff_by_id(offer.target_staff_id());
    let mut clubs = [0usize; 30];
    let q = exe::transfer_manager_collect_offer_news_recipients(this, offer, 0x5f, clubs.as_mut_ptr(), 0x1e) as i8;
    if q == 0 {
        return;
    }
    covered!("rx05_2 loan accepted news");
    let mut local = [0u32; 0x38]; // the local news item (0xe0 bytes)
    let n = local.as_mut_ptr() as usize;
    exe::new_newsitem(n, 0xfb6, 0);
    write_person_news_slots(n, 0, p);
    exe::newsitem_set_slot(n, 4, offer.buyer_club_id() as u32);
    exe::newsitem_set_slot(n, 5, news_contract_club_id(p));
    exe::newsitem_set_slot(n, 7, 0);
    exe::newsitem_set_slot(n, 8, terms.contract_expires() as i32 as u32);
    exe::newsitem_set_slot(n, 9, terms.contract_expires_year() as u16 as u32);
    send_news_to_clubs(n, &clubs, q);
}

/// Comparer for `post_loan_accepted_news`: the original only (the item goes to the managers' inboxes).
pub(crate) unsafe extern "thiscall" fn compare_post_loan_accepted_news(this: usize, offer: usize, terms: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_POST_LOAN_ACCEPTED_NEWS)(this, offer, terms) // simplification: original only
}
