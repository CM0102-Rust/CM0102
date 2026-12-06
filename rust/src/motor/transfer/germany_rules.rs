use super::*;

/// the German rule (10): two windows, from 1 July to 15 August and from 1 July to 15 January [inference: the second for
/// free agents]
/// Original: `GERMANY_RULES::init_transfer_windows` (0x5dffe0, germany_rules.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn germany_rules_init_transfer_windows(this: usize) {
    covered!("cqk_3 germany");
    set_transfer_windows(this, 2, &GERMANY_TRANSFER_WINDOWS, 0x9cd538, 0x4d);
}

/// Tells whether a loan under the German rules can end early: never while the player's club is German (or has no club or
/// nation), unless asked with the flag.
///
/// `GERMANY_RULES::can_end_loan(club, player, msg, date, flag)`, the vtable slot `transfer_rules_vtable::CAN_END_LOAN` of
/// Germany, from `can_end_loan` (only when the player's club and `club` are in the same nation; the screens and the AI
/// loan request) and from `transfer_manager_can_loan_player` (each month of the loan of a player owned by a German
/// club). With `flag` (the loan check and the AI request pass 1; only the early-end screen 0x8fbcc0 passes 0): 1. The
/// player's club (`club_job()`) with a nation that is not `KEY_NATION_GERMANY`: 1. Otherwise 0 and, with a message, the
/// German adjective (`[G_NATION_TABLE] + [KEY_NATION_GERMANY] · nation::SIZE`, form 2) in "Players on loan from other
/// <adjective> clubs cannot be sent back until the end of the loan." (0x9cd5cc) when `club` is the player's club
/// (`club_job()`, read again), otherwise "Players on loan to other <adjective> clubs cannot be recalled." (0x9cd574).
/// `date` is not read.
/// Original: `GERMANY_RULES::can_end_loan` (0x5e0210, germany_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn germany_rules_can_end_loan(_this: usize, club: usize, player: usize, msg: usize, _date: usize, flag: u32) -> u32 {
    if flag != 0 {
        return 1;
    }
    let player = Staff(player);
    let key = read_usize(KEY_NATION_GERMANY);
    let current = player.club_job();
    if !current.is_null() && !current.nation().is_null() && read_usize(current.nation().addr()) != key {
        return 1;
    }
    covered!("mkc_6 germany no early end");
    if msg != 0 {
        let text: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
        let mut adjective = [0u8; 100];
        let nation = read_usize(G_NATION_TABLE).wrapping_add(key.wrapping_mul(nation::SIZE));
        exe::nation_get_nationality_adjective(nation, adjective.as_mut_ptr() as usize, 100, 2);
        let format = if player.club_job().addr() == club { 0x9cd5cc } else { 0x9cd574 };
        text(msg, format, 100, 100, adjective.as_ptr());
    }
    0 // mkc6: Germany, no early end
}

pub(crate) unsafe extern "thiscall" fn compare_germany_rules_can_end_loan(this: usize, club: usize, player: usize, msg: usize, date: usize, flag: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, u32) -> u32>(IDX_GERMANY_RULES_CAN_END_LOAN);
    nation_rules_compare_can_end_loan(o, germany_rules_can_end_loan, "germany_rules_can_end_loan", this, club, player, msg, date, flag)
}

/// Side-by-side comparer of a nation's `can_end_loan`: the return and the message text (the copy starts on an emptied
/// message and the original's text is put back).
pub(crate) unsafe fn nation_rules_compare_can_end_loan(o: unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, u32) -> u32, r: unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, u32) -> u32, name: &str, this: usize, club: usize, player: usize, msg: usize, date: usize, flag: u32) -> u32 {
    let ro = o(this, club, player, msg, date, flag);
    let to = message_text(msg);
    if msg != 0 {
        write_u8(msg, 0);
    }
    let rr = r(this, club, player, msg, date, flag);
    let tr = message_text(msg);
    if msg != 0 {
        core::ptr::copy_nonoverlapping(to.as_ptr(), msg as *mut u8, to.len());
    }
    SCOREBOARD.record(ro == rr && to == tr, || format!("{}(rules {:#x}, club {:#x}, player {:#x}, flag {}) original={} {:?} rust={} {:?}", name, this, club, player, flag, ro, String::from_utf8_lossy(&to), rr, String::from_utf8_lossy(&tr)));
    ro
}

/// Builds Germany's transfer rules: two windows, the base limits.
///
/// `GERMANY_RULES::GERMANY_RULES(a1..a5)`, once, when the transfer manager builds its rules. The base with the five
/// arguments (`construct_country_rules`), the vtable 0x96b3cc and the two windows (`germany_rules_init_transfer_windows`).
/// Returns the object.
/// Original: `GERMANY_RULES::GERMANY_RULES` (0x5dff70, germany_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn construct_germany_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    covered!("sx21_7 germany rules");
    construct_country_rules(this, [a1, a2, a3, a4, a5], 0x96b3cc, germany_rules_init_transfer_windows); // sx21_7: the Germany vtable
    this
}

/// Comparer for `construct_germany_rules` (`compare_transfer_rules_ctor`).
pub(crate) unsafe extern "thiscall" fn compare_construct_germany_rules(this: usize, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> usize>(IDX_CONSTRUCT_GERMANY_RULES);
    let mut r = 0usize;
    compare_transfer_rules_ctor("construct_germany_rules", this, || r = o(this, a1, a2, a3, a4, a5), |s| {
        construct_germany_rules(s, a1, a2, a3, a4, a5);
    });
    r
}

/// Posts Germany's transfer deadline news, except the lifted notices (kind 3) of the later windows.
///
/// `GERMANY_RULES::post_deadline_news(window, kind, year)`, the vtable slot `transfer_rules_vtable::POST_DEADLINE_NEWS`
/// of Germany: nothing for kind 3 in a window numbered other than 0; otherwise `post_country_deadline_news` with the id
/// of `KEY_NATION_GERMANY` in slot 5, sent to the rule set's nation (`transfer_rules::NATION_ID`).
/// Original: `GERMANY_RULES::post_deadline_news` (0x5e0310, germany_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn germany_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    if read_u8(window + 1) != 0 && kind as u8 == 3 {
        return;
    }
    covered!("sx21_25 germany deadline news");
    post_country_deadline_news(this, window, kind, year, read_u32(KEY_NATION_GERMANY), read_usize(this + transfer_rules::NATION_ID));
}

/// Comparer for `germany_rules_post_deadline_news`: only the original (it posts the news).
pub(crate) unsafe extern "thiscall" fn compare_germany_rules_post_deadline_news(this: usize, window: usize, kind: u32, year: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_GERMANY_RULES_POST_DEADLINE_NEWS)(this, window, kind, year)
}

/// The common shape of a country's transfer rules constructor: the base rules with the five arguments
/// (`exe::new_transfer_rules`), the country's vtable, then its windows (`init`, the country's `init_transfer_windows`).
pub(crate) unsafe fn construct_country_rules(this: usize, a: [u32; 5], vtable: u32, init: unsafe extern "thiscall" fn(usize)) {
    exe::new_transfer_rules(this, a[0], a[1], a[2], a[3], a[4]);
    write_u32(this, vtable);
    init(this);
}

/// Writes the German transfer deadline story: the lower league and inter-club deadlines of the two windows; the
/// headline is the base one.
///
/// `GERMANY_RULES::write_deadline_news_text(news, story, text)`, the vtable slot
/// `transfer_rules_vtable::WRITE_DEADLINE_NEWS_TEXT` of Germany. The news item's slots 1, 2 and 5 are read first
/// (`exe::newsitem_get_slot`). The headline (`story` 0): the base text (`transfer_rules_write_deadline_news_text`). The
/// story (`write_window_deadline_story`): state 3, 0x98a148 (clubs may buy again). State 0: window 0, 0x98a0c4 with the
/// adjective twice; window 1, 0x98a070 (no more transfers between the nation's clubs). State 1: window 0, 0x989fc8
/// (adjective form 0xe, last day for lower league transfers); window 1, 0x989f70. State 2: window 0, 0x989ec4 (form
/// 0xe); window 1, 0x989e70. The forms are 2 where not said. Another window: the text is set from the shared buffer
/// unchanged. A state above 3: nothing.
/// Defect of the original: a window other than 0 and 1 sets the text from whatever the shared buffer last held.
/// Original: `GERMANY_RULES::write_deadline_news_text` (0x5e0420, germany_rules.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn germany_rules_write_deadline_news_text(this: usize, news: usize, story: u32, text: usize) {
    if story == 0 {
        exe::newsitem_get_slot(news, 1);
        exe::newsitem_get_slot(news, 2);
        exe::newsitem_get_slot(news, 5);
        transfer_rules_write_deadline_news_text(this, news, 0, text);
        return;
    }
    let written = write_window_deadline_story(news, text, false, |state, window| match (state, window) {
        (3, _) => Some(Some((0x98a148, 2, false))),
        (0, 0) => Some(Some((0x98a0c4, 2, true))),
        (0, 1) => Some(Some((0x98a070, 2, false))),
        (1, 0) => Some(Some((0x989fc8, 0xe, false))), // sx21_31: the German lower league deadline today
        (1, 1) => Some(Some((0x989f70, 2, false))),
        (2, 0) => Some(Some((0x989ec4, 0xe, false))),
        (2, 1) => Some(Some((0x989e70, 2, false))),
        (0..=2, _) => Some(None),
        _ => None,
    });
    if written {
        covered!("sx21_31 germany deadline story");
    }
}

/// Comparer for `germany_rules_write_deadline_news_text` (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_germany_rules_write_deadline_news_text(this: usize, news: usize, story: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_GERMANY_RULES_WRITE_DEADLINE_NEWS_TEXT);
    compare_text_writer(text, || o(this, news, story, text), |t| germany_rules_write_deadline_news_text(this, news, story, t), || format!("germany_rules_write_deadline_news_text(story {})", story));
}

/// Germany's squad limits of a match: the non-EU players (byte +5): three in the German Cup, five elsewhere.
///
/// `GERMANY_RULES::fill_squad_restrictions(fixture, out)`: the 42-byte record at 0xff and byte +5 [inference: the non-EU
/// limit] 3 with a fixture whose `comp_id()` is `KEY_CLUB_COMP_GERMAN_CUP`, else 5.
/// Original: `GERMANY_RULES::fill_squad_restrictions` (0x5e02d0, germany_rules.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn germany_rules_fill_squad_restrictions(_this: usize, fixture: usize, out: usize) {
    covered!("sx21_19 germany squad limits");
    let cup = fixture != 0 && Fixture(fixture).comp_id() as u32 == read_u32(KEY_CLUB_COMP_GERMAN_CUP);
    fill_squad_restrictions_with(out, &[(5, if cup { 3 } else { 5 })]); // sx21_19: three in the German Cup
}

/// Comparer for `germany_rules_fill_squad_restrictions`.
pub(crate) unsafe extern "thiscall" fn compare_germany_rules_fill_squad_restrictions(this: usize, fixture: usize, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize)>(IDX_GERMANY_RULES_FILL_SQUAD_RESTRICTIONS);
    compare_squad_restrictions("germany_rules_fill_squad_restrictions", o, germany_rules_fill_squad_restrictions, this, fixture, out);
}

/// Whether a club may sign a player under the German rules: outside the windows no (9); in the first window the base
/// rules; in the second window a German club outside the top two divisions may not sign (9), nor buy from a German
/// club of a less reputed division or of none (9), and otherwise the base rules.
///
/// `GERMANY_RULES::can_sign_player(club, player, seller, date, reason)`, the vtable slot
/// `transfer_rules_vtable::CAN_SIGN_PLAYER` of Germany. No window open on `date` (`exe::transfer_rules_find_open_window`):
/// reason 9 and 0. The date in window 0 (`exe::transfer_window_contains_date` with the table at +4): the base answer
/// (`transfer_rules_can_sign_player`). Not in window 1 (+0xc either): reason 9 and 0. In window 1: a club of the rule
/// set's nation (`transfer_rules::NATION_ID`) with a division other than `KEY_CLUB_COMP_GERMAN_FIRST_DIVISION` and
/// `KEY_CLUB_COMP_GERMAN_SECOND_DIVISION`: 9. A selling club of the buyer's nation, with the buyer in a division, the
/// seller without one or with a division of lower `reputation()`: 9. Otherwise the base answer.
/// Original: `GERMANY_RULES::can_sign_player` (0x5e00e0, germany_rules.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn germany_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let refuse = || {
        if !reason.is_null() {
            *reason = 9;
        }
        0
    };
    let mut window = 0usize;
    if exe::transfer_rules_find_open_window(this, date, &mut window as *mut usize as usize as u32) == 0 {
        return refuse();
    }
    if exe::transfer_window_contains_date(this, date, read_usize(this + 4)) != 0 {
        return transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason);
    }
    if exe::transfer_window_contains_date(this, date, read_usize(this + 4) + 0xc) == 0 {
        return refuse();
    }
    let buyer = Club(club);
    if club != 0 && buyer.nation().addr() == read_usize(this + transfer_rules::NATION_ID) {
        let division = buyer.division().addr();
        if division != 0 && read_u32(division) != read_u32(KEY_CLUB_COMP_GERMAN_FIRST_DIVISION) && read_u32(division) != read_u32(KEY_CLUB_COMP_GERMAN_SECOND_DIVISION) {
            covered!("sx21_19 germany lower division in the second window");
            return refuse(); // sx21_19: only the top two divisions buy in the second window
        }
    }
    let from = Club(seller);
    if seller != 0 && from.nation() == buyer.nation() && buyer.division().addr() != 0
        && (from.division().addr() == 0 || from.division().reputation() < buyer.division().reputation()) {
        covered!("sx21_19 germany from a lower division");
        return refuse();
    }
    transfer_rules_can_sign_player(this, club, player, seller as u32, date, reason)
}

/// Comparer for `germany_rules_can_sign_player` (`compare_rule_check`).
pub(crate) unsafe extern "thiscall" fn compare_germany_rules_can_sign_player(this: usize, club: usize, player: usize, seller: usize, date: usize, reason: *mut u16) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, usize, *mut u16) -> u32>(IDX_GERMANY_RULES_CAN_SIGN_PLAYER);
    compare_rule_check("germany_rules_can_sign_player", reason, || o(this, club, player, seller, date, reason), || germany_rules_can_sign_player(this, club, player, seller, date, reason), || format!("rules {:#x}, club {:#x}, player {:#x}, seller {:#x}", this, club, player, seller))
}
