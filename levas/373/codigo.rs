// ---------- cx02_12: the Serie C cup fate news and the Italian cups' progress codes (ita_c_cup.cpp, ita_cup.cpp) ----------

/// The Serie C cup fate news: `group_cup_fate_news_text` with the knockout at stage 15 and "through to second round"
/// (0x9a7e24).
/// Original: `ItaCCup::build_fate_news_text` (0x63d4c0, ita_c_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn ita_c_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    group_cup_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 15, 0x9a7e24)
}

/// The Serie C cup: fifteen groups (stages 0 to 14); the group places 1 to 4 become 1, 33, 59 and 75 (the worst place
/// 1 becomes 17 and 4 becomes 71).
pub(crate) const SERIE_C_CUP_PROGRESS: GroupCupProgress = GroupCupProgress { knockout: 15, current: &[1, 33, 59, 75], best: &[1, 33, 59, 75], worst: &[17, 33, 59, 71] };

/// The Coppa Italia: seven groups (stages 0 to 6); the group places 1 to 4 become 1, 25, 33 and 41 (the worst place 1
/// becomes 17).
pub(crate) const COPPA_ITALIA_PROGRESS: GroupCupProgress = GroupCupProgress { knockout: 7, current: &[1, 25, 33, 41], best: &[1, 25, 33, 41], worst: &[17, 25, 33, 41] };

/// The Serie C cup progress codes (`set_group_cup_club_progress` with `SERIE_C_CUP_PROGRESS`).
/// Original: `ItaCCup::set_club_progress` (0x63e7f0, ita_c_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ita_c_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    set_group_cup_club_progress(this, club, stage, current, best, worst, &SERIE_C_CUP_PROGRESS)
}

/// The Coppa Italia progress codes (`set_group_cup_club_progress` with `COPPA_ITALIA_PROGRESS`).
/// Original: `ItaCup::set_club_progress` (0x640480, ita_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn ita_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    set_group_cup_club_progress(this, club, stage, current, best, worst, &COPPA_ITALIA_PROGRESS)
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_ita_c_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    compare_group_cup_fate_news_text("ita_c_cup_build_fate_news_text", original_fn::<FateNewsText>(IDX_ITA_C_CUP_BUILD_FATE_NEWS_TEXT), ita_c_cup_build_fate_news_text,
        this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text, 15)
}

pub(crate) unsafe extern "thiscall" fn compare_ita_c_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ITA_C_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("ita_c_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || ita_c_cup_set_club_progress(this, club, stage, current, best, worst));
}

pub(crate) unsafe extern "thiscall" fn compare_ita_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ITA_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("ita_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || ita_cup_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx03_14: the fate news of the three American continental cups (con_merc_cup.cpp, conmebol_liber.cpp, conmebol_merc.cpp) ----------

/// rule: the Copa Merconorte news of a club's fate: in the groups (stages below 3) qualification and elimination
/// through the generic group sentence, or "{club} through to semi finals" for a club going through with no news object;
/// in the knockout (stage 3) the tie result (`write_group_cup_fate_news`).
/// Original: `ConMercCup::build_fate_news_text` (0x4c1cc0, con_merc_cup.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn con_merc_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    write_group_cup_fate_news(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 3, 0x9a7dac, "cx03_14 merconorte through to semi finals") // cx03_14: the knockout at stage 3
}

/// rule: the Copa Libertadores news of a club's fate: in the groups (stages below 7) as the Merconorte's,
/// with "{club} through to second round"; in the knockout (stage 7) the tie result (`write_group_cup_fate_news`).
/// Original: `ConmebolLiber::build_fate_news_text` (0x4c3680, conmebol_liber.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn conmebol_liber_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    write_group_cup_fate_news(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 7, 0x9a7e24, "cx03_14 libertadores through to second round") // cx03_14: the knockout at stage 7
}

/// rule: the Copa Mercosur news of a club's fate: in the groups (stages below 4) as the Merconorte's, with
/// "{club} through to quarter finals"; in the knockout (stage 4) the tie result (`write_group_cup_fate_news`).
/// Original: `ConmebolMerc::build_fate_news_text` (0x4c4d40, conmebol_merc.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn conmebol_merc_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    write_group_cup_fate_news(this, club_id, outcome, stage, a4, a5, a6, a8, news, text, 4, 0x9a7e9c, "cx03_14 mercosur through to quarter finals") // cx03_14: the knockout at stage 4
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_con_merc_cup_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_CON_MERC_CUP_BUILD_FATE_NEWS_TEXT);
    compare_group_cup_fate_news("con_merc_cup_build_fate_news_text", 3, club_id, outcome, stage, news, text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| con_merc_cup_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t));
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_conmebol_liber_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_CONMEBOL_LIBER_BUILD_FATE_NEWS_TEXT);
    compare_group_cup_fate_news("conmebol_liber_build_fate_news_text", 7, club_id, outcome, stage, news, text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| conmebol_liber_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t));
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_conmebol_merc_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_CONMEBOL_MERC_BUILD_FATE_NEWS_TEXT);
    compare_group_cup_fate_news("conmebol_merc_build_fate_news_text", 4, club_id, outcome, stage, news, text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
        |t| conmebol_merc_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t));
}

// ---------- cx03_15: the progress codes of the three South American continental cups (con_merc_cup.cpp, conmebol_liber.cpp, conmebol_merc.cpp) ----------

/// A group progress code 1 to 4 turned into its place in the whole cup (`to[code − 1]`); any other code as it comes.
pub(crate) fn remap_group_code(code: u8, to: [u8; 4]) -> u8 {
    if (1..=4).contains(&code) { to[code as usize - 1] } else { code }
}

/// The body of the South American cups' `set_club_progress(club, stage, current, best, worst)` (virtual
/// `comp_vtable::SET_CLUB_PROGRESS`, ret 0x14): in the groups (stages, a signed byte, below `knockout`) each code goes
/// through its table (`remap_group_code`); in the knockout as they come; then `store_club_progress`.
#[allow(clippy::too_many_arguments)]
unsafe fn conmebol_group_cup_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32, knockout: i8,
    to: ([u8; 4], [u8; 4], [u8; 4]), branch: &'static str) {
    let (mut current, mut best, mut worst) = (current as u8, best as u8, worst as u8);
    if (stage as u8 as i8) < knockout {
        covered!(branch);
        current = remap_group_code(current, to.0);
        best = remap_group_code(best, to.1);
        worst = remap_group_code(worst, to.2);
    }
    store_club_progress(this, club, current, best, worst);
}

/// rule: in the Copa Merconorte groups (stages below 3) the group places 1 to 4 become the cup places 1, 5, 9 and 13 for
/// the current and best codes, and 3, 5, 9 and 13 for the worst; from the knockout on the codes stay as they come.
/// Original: `ConMercCup::set_club_progress` (0x4c2e40, con_merc_cup.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn con_merc_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    conmebol_group_cup_club_progress(this, club, stage, current, best, worst, 3, ([1, 5, 9, 0xd], [1, 5, 9, 0xd], [3, 5, 9, 0xd]), "cx03_15 merconorte group progress")
}

/// rule: in the Copa Libertadores groups (stages below 7) places 1 to 3 become the cup place 17 and place 4 the place 25
/// for the current and best codes; for the worst places 1 and 2 give 9, place 3 gives 17 and place 4 gives 25; from the
/// knockout on the codes stay as they come.
/// Original: `ConmebolLiber::set_club_progress` (0x4c4610, conmebol_liber.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn conmebol_liber_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    conmebol_group_cup_club_progress(this, club, stage, current, best, worst, 7, ([0x11, 0x11, 0x11, 0x19], [0x11, 0x11, 0x11, 0x19], [9, 9, 0x11, 0x19]), "cx03_15 libertadores group progress")
}

/// rule: in the Copa Mercosur groups (stages below 4) the best code gives 1 for places 1 and 2, 11 for place 3 and 16
/// for place 4; the current and worst codes give 5 for place 1, 11 for places 2 and 3 and 16 for place 4; from the
/// knockout on the codes stay as they come.
/// Original: `ConmebolMerc::set_club_progress` (0x4c5ee0, conmebol_merc.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn conmebol_merc_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    conmebol_group_cup_club_progress(this, club, stage, current, best, worst, 4, ([5, 0xb, 0xb, 0x10], [1, 1, 0xb, 0x10], [5, 0xb, 0xb, 0x10]), "cx03_15 mercosur group progress")
}

pub(crate) unsafe extern "thiscall" fn compare_con_merc_cup_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_CON_MERC_CUP_SET_CLUB_PROGRESS);
    compare_club_progress("con_merc_cup_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || con_merc_cup_set_club_progress(this, club, stage, current, best, worst));
}

pub(crate) unsafe extern "thiscall" fn compare_conmebol_liber_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_CONMEBOL_LIBER_SET_CLUB_PROGRESS);
    compare_club_progress("conmebol_liber_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || conmebol_liber_set_club_progress(this, club, stage, current, best, worst));
}

pub(crate) unsafe extern "thiscall" fn compare_conmebol_merc_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_CONMEBOL_MERC_SET_CLUB_PROGRESS);
    compare_club_progress("conmebol_merc_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || conmebol_merc_set_club_progress(this, club, stage, current, best, worst));
}

// ---------- cx03_16: the progress codes of the two Asian club cups and the Asian Cup Winners' Cup fate news (asia_club_champ.cpp, asia_cup_winner.cpp) ----------

/// rule: the Asian Club Championship progress codes: in the zone rounds (stages below 1) places 1, 2 and 3 become the
/// cup places 1, 9 and 17 for the current and best codes, and 7, 9 and 17 for the worst; in the two groups (stages 1
/// and 2) the best code gives 1 for places 1 and 2, 5 for 3 and 7 for 4, the worst 4, 9 and 17 for places 1 to 3, the
/// current 1, 9 and 17; a 4th place in the worst or the current code keeps that code and makes the best 7; from the
/// semi-finals on the codes stay as they come. Other codes stay.
///
/// `set_club_progress(club, stage, current, best, worst)` (virtual `comp_vtable::SET_CLUB_PROGRESS`, ret 0x14; the
/// jump tables 0x40cb64, 0x40cb74 and 0x40cb84 read); the codes are bytes (`store_club_progress`).
/// Original: `AsiaClubChamp::set_club_progress` (0x40ca20, asia_club_champ.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn asia_club_champ_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let (mut current, mut best, mut worst) = (current as u8, best as u8, worst as u8);
    let stage = stage as u8 as i8;
    if stage < 1 {
        covered!("cx03_16 asian club championship zone progress");
        best = remap_group_code(best, [1, 9, 0x11, 4]);
        worst = remap_group_code(worst, [7, 9, 0x11, 4]);
        current = remap_group_code(current, [1, 9, 0x11, 4]);
    } else if stage < 3 {
        covered!("cx03_16 asian club championship group progress");
        best = remap_group_code(best, [1, 1, 5, 7]);
        if worst == 4 {
            best = 7;
        } else {
            worst = remap_group_code(worst, [4, 9, 0x11, 4]);
        }
        if current == 4 {
            best = 7;
        } else {
            current = remap_group_code(current, [1, 9, 0x11, 4]);
        }
    }
    store_club_progress(this, club, current, best, worst);
}

/// rule: in the Asian Cup Winners' Cup zone rounds (stages below 1) places 1, 2, 3 and 4 become the cup places 1, 9, 17
/// and 17 for the current and best codes, and 7, 9, 17 and 17 for the worst; from the next stage on the codes stay as
/// they come (`store_club_progress`; the jump tables 0x40e778, 0x40e788 and 0x40e798 read).
/// Original: `AsiaCupWinner::set_club_progress` (0x40e6b0, asia_cup_winner.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn asia_cup_winner_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let (mut current, mut best, mut worst) = (current as u8, best as u8, worst as u8);
    if (stage as u8 as i8) < 1 {
        covered!("cx03_16 asian cup winners zone progress");
        best = remap_group_code(best, [1, 9, 0x11, 0x11]);
        worst = remap_group_code(worst, [7, 9, 0x11, 0x11]);
        current = remap_group_code(current, [1, 9, 0x11, 0x11]);
    }
    store_club_progress(this, club, current, best, worst);
}

/// rule: the Asian Cup Winners' Cup news of a club's fate: in the zone rounds (stages below 1) the cup tie result; from
/// the next stage on the generic competition news.
///
/// `build_fate_news_text(club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)` (10 dwords, ret 0x28). Stage (a
/// signed byte) below 1: `exe::comp_util_write_cup_tie_result_news`(club_id, a5, a8, outcome, a6, text) (cdecl);
/// otherwise Comp::build_fate_news_text (`exe::comp_build_fate_news_text`, thiscall, ret 0x28) with the same arguments
/// but a7 cleared.
/// Original: `AsiaCupWinner::build_fate_news_text` (0x40d460, asia_cup_winner.cpp, thiscall, ret 0x28).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn asia_cup_winner_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, _a7: u32, a8: u32, news: u32, text: usize) {
    if (stage as u8 as i8) < 1 {
        covered!("cx03_16 asian cup winners zone news");
        return exe::comp_util_write_cup_tie_result_news(club_id, a5, a8, outcome, a6, text);
    }
    exe::comp_build_fate_news_text(this, club_id, outcome, stage as i32, a4, a5 as usize, a6, 0, a8, news, text);
}

pub(crate) unsafe extern "thiscall" fn compare_asia_club_champ_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ASIA_CLUB_CHAMP_SET_CLUB_PROGRESS);
    compare_club_progress("asia_club_champ_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || asia_club_champ_set_club_progress(this, club, stage, current, best, worst));
}

pub(crate) unsafe extern "thiscall" fn compare_asia_cup_winner_set_club_progress(this: usize, club: usize, stage: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_ASIA_CUP_WINNER_SET_CLUB_PROGRESS);
    compare_club_progress("asia_cup_winner_set_club_progress", this, club, stage, || o(this, club, stage, current, best, worst),
        || asia_cup_winner_set_club_progress(this, club, stage, current, best, worst));
}

/// Comparer for `asia_cup_winner_build_fate_news_text`: in the zone rounds the tie result (a text writer alone,
/// 0x4b0b80) side by side with `compare_text_writer`; the generic competition news (which may also write the news
/// object) only the original.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "thiscall" fn compare_asia_cup_winner_build_fate_news_text(this: usize, club_id: u32, outcome: u32, stage: u32, a4: u32, a5: u32, a6: u32, a7: u32, a8: u32, news: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32, u32, u32, u32, u32, usize)>(IDX_ASIA_CUP_WINNER_BUILD_FATE_NEWS_TEXT);
    if (stage as u8 as i8) < 1 && text != 0 {
        return compare_text_writer(text, || o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text),
            |t| asia_cup_winner_build_fate_news_text(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, t),
            || format!("asia_cup_winner_build_fate_news_text(club {}, outcome {}, stage {})", club_id, outcome as u8, stage as u8 as i8));
    }
    o(this, club_id, outcome, stage, a4, a5, a6, a7, a8, news, text)
}
