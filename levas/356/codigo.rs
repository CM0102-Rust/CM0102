// --- sx01b_1: Media::write_board_fans_reaction_news_text (0x738d50, media.cpp, 23,328 bytes), the whole routine in named pieces ---

/// Writes a langlib template into the shared text buffer (`BACKGROUND_TEXT`, 0xde1f64) the original writes the
/// reaction into before copying it to the Text.
macro_rules! reaction {
    ($tpl:expr $(, $a:expr)* $(,)?) => {
        story_lang!(BACKGROUND_TEXT, $tpl $(, $a)*)
    };
}

/// What `write_board_fans_reaction_news_text` reads from the news item and prepares before writing (the original's
/// frame). The news is posted by `adjust_board_confidence` (board) and `adjust_supporter_confidence` (supporters).
pub(crate) struct ReactionText {
    board: bool,
    topic: i32,
    variant: i32,
    draw: i32,
    club: Club,
    degree: i32,
    manager: Staff,
    manager_ids: [u32; 3],
    subject: Staff,
    subject_ids: [u32; 3],
    chairman: Staff,
    chairman_ids: [u32; 3],
    confidence: i32,
    expectations: u32,
    status_flag: u32,
    form_flag: u32,
    loyalty_flag: u32,
    professionalism_flag: u32,
    days_flag: u32,
    reputation_flag: u32,
    on_screen: bool,
    named: bool,
    subject_name: [u8; 0x78],
    subject_short: [u8; 0x78],
    chairman_name: [u8; 0x78],
    chairman_short: [u8; 0x78],
    manager_name: [u8; 0x78],
    manager_short: [u8; 0x78],
}

/// The arguments the templates take: the club's short name and its gender byte, and the six names.
#[derive(Clone, Copy)]
struct ReactionArgs {
    cg: i32,
    cs: usize,
    chair: usize,
    chair_s: usize,
    subj: usize,
    subj_s: usize,
    mgr: usize,
    mgr_s: usize,
}

/// The praise topics (0x28..0x3b): the media praised the subject.
fn praise_topic(t: i32) -> bool {
    (0x28..=0x3b).contains(&t)
}

/// The topics about the subject's recent actions rather than his performances.
fn actions_topic(t: i32) -> bool {
    matches!(t, 30 | 31 | 32 | 3 | 8 | 10 | 11 | 82 | 35 | 34)
}

/// The team media story kinds (0x3c..0x44, 0x5a..0x63; the original's byte-indexed jump tables).
fn team_story_kind(t: i32) -> bool {
    matches!(t, 0x3c..=0x44 | 0x5a..=0x63)
}

impl ReactionText {
    fn args(&self) -> ReactionArgs {
        let p = |b: &[u8; 0x78]| b.as_ptr() as usize;
        ReactionArgs {
            cg: unsafe { self.club.short_gender_name() as i8 as i32 },
            cs: self.club.addr() + club::SHORT_NAME,
            chair: p(&self.chairman_name),
            chair_s: p(&self.chairman_short),
            subj: p(&self.subject_name),
            subj_s: p(&self.subject_short),
            mgr: p(&self.manager_name),
            mgr_s: p(&self.manager_short),
        }
    }
    /// The reaction is about the subject (there is one and the topic is not a team story).
    fn about_subject(&self) -> bool {
        !self.subject.is_null() && !team_story_kind(self.topic)
    }
    /// The subject is one of the club's three favoured (`club::FAV_STAFF1`) or disliked (`club::DIS_STAFF1`) staff.
    unsafe fn subject_in(&self, first: usize) -> bool {
        (0..3).any(|k| read_usize(self.club.addr() + first + 4 * k) == self.subject.addr())
    }
    /// The chairman's name to you, or the board: `named` (0x64, chairman, subject) or `board` (0x64, subject).
    unsafe fn to_you(&self, named: usize, board: usize) {
        let a = self.args();
        if self.named {
            reaction!(named, 0x64, a.chair, a.subj);
        } else {
            reaction!(board, 0x64, a.subj);
        }
    }
    /// As `to_you` without the subject: `named` (chairman) or `board` ().
    unsafe fn to_you_plain(&self, named: usize, board: usize) {
        let a = self.args();
        if self.named {
            reaction!(named, a.chair);
        } else {
            reaction!(board);
        }
    }
    /// The club's chairman or board on the manager and the subject (another club's manager on the screen).
    unsafe fn of_manager(&self, named: usize, board: usize) {
        let a = self.args();
        if self.named {
            reaction!(named, a.cg, a.cg, 0x64, 0x64, a.cs, a.chair, a.mgr, a.subj);
        } else {
            self.club_manager_subject(board);
        }
    }
    /// As `of_manager` without the subject.
    unsafe fn of_manager_plain(&self, named: usize, board: usize) {
        let a = self.args();
        if self.named {
            reaction!(named, a.cg, a.cg, 0x64, a.cs, a.chair, a.mgr);
        } else {
            self.club_manager(board);
        }
    }
    /// A line with (0x64, subject).
    unsafe fn subject_line(&self, tpl: usize) {
        let a = self.args();
        reaction!(tpl, 0x64, a.subj);
    }
    /// A line with (club gender ×2, 0x64 ×2, club, manager, subject).
    unsafe fn club_manager_subject(&self, tpl: usize) {
        let a = self.args();
        reaction!(tpl, a.cg, a.cg, 0x64, 0x64, a.cs, a.mgr, a.subj);
    }
    /// A line with (club gender ×2, 0x64, club, manager).
    unsafe fn club_manager(&self, tpl: usize) {
        let a = self.args();
        reaction!(tpl, a.cg, a.cg, 0x64, a.cs, a.mgr);
    }
    /// A line with (club gender ×2, 0x64, club, subject): the supporters' club representative.
    unsafe fn club_subject(&self, tpl: usize) {
        let a = self.args();
        reaction!(tpl, a.cg, a.cg, 0x64, a.cs, a.subj);
    }
    /// A line with (club gender ×2, 0x64, club, subject's short name).
    unsafe fn club_subject_short(&self, tpl: usize) {
        let a = self.args();
        reaction!(tpl, a.cg, a.cg, 0x64, a.cs, a.subj_s);
    }
}

/// Reads the news slots (laid out by `adjust_board_confidence` and `adjust_supporter_confidence`): 0 board (1) or
/// supporters, 1 topic, 2 variant (the manager's answer: 1 backing or optimism, 2 criticism or caution, other
/// silence), 3 draw, 4 club, 5 degree (2 delighted, 3 pleased, 4 disappointed, 5 distressed, 9 surprised), 6..9 the
/// manager; 10..13 the subject when slot 10 is set (slot 14, the chairman's liking, is read and not used); then the
/// chairman (or -1), the confidence, the expectations (after a set flag) and the subject's flags: squad status, form,
/// loyalty, professionalism, days at the club, value (read and not used) and reputation.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x738d50..0x739063).
pub(crate) unsafe fn reaction_text_read(news: usize) -> ReactionText {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let board = slot(0) == 1;
    let topic = slot(1) as i32;
    let variant = slot(2) as i32;
    let draw = slot(3) as i32;
    let club = club_at(slot(4) as i32 as isize);
    let degree = slot(5) as i32;
    let manager = staff_at(slot(6) as i32 as isize);
    let manager_ids = [slot(7), slot(8), slot(9)];
    let (mut subject, mut subject_ids, mut k) = (Staff(0), [0u32; 3], 0xbu32);
    if slot(10) as i32 > -1 {
        subject = staff_at(slot(10) as i32 as isize);
        subject_ids = [slot(11), slot(12), slot(13)];
        k = 0xf;
        slot(14);
    }
    let (mut chairman, mut chairman_ids) = (Staff(0), [0u32; 3]);
    if slot(k) as i32 > -1 {
        chairman = staff_at(slot(k) as i32 as isize);
        chairman_ids = [slot(k + 1), slot(k + 2), slot(k + 3)];
        k += 4;
    } else {
        k += 1;
    }
    let confidence = slot(k) as i32;
    let mut expectations = 0;
    if slot(k + 1) != 0 {
        expectations = slot(k + 2);
        k += 3;
    } else {
        k += 2;
    }
    let (status_flag, form_flag, loyalty_flag) = (slot(k), slot(k + 1), slot(k + 2));
    let (professionalism_flag, days_flag) = (slot(k + 3), slot(k + 4));
    slot(k + 5);
    let reputation_flag = slot(k + 6);
    let mut empty = [0u8; 0x78];
    empty[0] = read_u8(0xad9c64); // the empty string
    ReactionText {
        board, topic, variant, draw, club, degree, manager, manager_ids, subject, subject_ids, chairman, chairman_ids,
        confidence, expectations, status_flag, form_flag, loyalty_flag, professionalism_flag, days_flag,
        reputation_flag, on_screen: false, named: false, subject_name: empty, subject_short: empty, chairman_name: empty,
        chairman_short: empty, manager_name: empty, manager_short: empty,
    }
}

/// The names (styles 1 and 5) of the subject, the chairman and the manager; `on_screen` when the manager is the human
/// on screen (`G_SCREEN_RECORDS_MANAGER` of `G_SCREEN_MANAGER_CURRENT_SLOT`); `named` (the chairman speaks by name)
/// when there is a chairman with a non-player sheet whose interference % 20 is at least the confidence % 5.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x739063..0x7391dd).
pub(crate) unsafe fn reaction_text_names(s: &mut ReactionText) {
    let name = |ids: [u32; 3], buf: &mut [u8; 0x78], style: u32, p: Staff| {
        exe::database_format_name_from_ids(ids[0], ids[1], ids[2], buf.as_mut_ptr(), 0x78, style, read_u32(p.addr()));
    };
    if !s.subject.is_null() {
        name(s.subject_ids, &mut s.subject_name, 1, s.subject);
        name(s.subject_ids, &mut s.subject_short, 5, s.subject);
    }
    if !s.chairman.is_null() {
        name(s.chairman_ids, &mut s.chairman_name, 1, s.chairman);
        name(s.chairman_ids, &mut s.chairman_short, 5, s.chairman);
    }
    name(s.manager_ids, &mut s.manager_name, 1, s.manager);
    name(s.manager_ids, &mut s.manager_short, 5, s.manager);
    let screen = read_usize(G_SCREEN_RECORDS_MANAGER.wrapping_add((read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300)));
    s.on_screen = screen == s.manager.addr();
    s.named = !s.chairman.is_null() && {
        let sheet = s.chairman.non_player();
        !sheet.is_null() && sheet.interference() as i32 % 20 >= s.confidence % 5
    };
}

/// The board's headline: on the subject's settling (topic 1: confident of his loyalty, or concerned by the
/// revelations when surprised or distressed); on the media's praise of the subject (topics 0x28..0x3b with a
/// subject: pleased by the recognition or the handling, or concerned; a degree other than 2..5 or 9 writes nothing);
/// otherwise by degree and the manager's answer: backs, slams, unhappy with, delighted with, fine with or happy with
/// the manager, by the chairman's name or the board.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x7391f7..0x739a39).
pub(crate) unsafe fn reaction_headline_board(s: &ReactionText) {
    covered!("sx01b_1 reaction headline board");
    let a = s.args();
    let (v, named) = (s.variant, s.named);
    if s.topic == 1 {
        if matches!(s.degree, 9 | 5) {
            reaction!(0xa36c74, 0x64, a.subj_s);
        } else {
            reaction!(0xa36cb8, 0x64, a.subj_s);
        }
        return;
    }
    if praise_topic(s.topic) && !s.subject.is_null() {
        match s.degree {
            9 | 5 | 4 => {
                if named {
                    reaction!(0xa36b28, a.chair_s);
                } else {
                    reaction!(0xa36af8);
                }
            }
            2 | 3 => match v {
                1 if named => reaction!(0xa36be8, a.chair_s),
                1 => reaction!(0xa36c30, 0x64, a.subj_s),
                2 if named => reaction!(0xa36be8, a.chair_s),
                2 => reaction!(0xa36ba8, a.subj_s),
                _ => reaction!(0xa36b70),
            },
            _ => {} // writes nothing: the shared buffer keeps its last text
        }
        return;
    }
    let about = s.about_subject();
    match s.degree {
        9 if about => match v {
            1 if named => reaction!(0xa36ac8, a.chair_s),
            1 => reaction!(0xa36aa0, a.subj_s),
            2 if named => reaction!(0xa36a4c, a.chair_s, a.subj_s),
            _ => reaction!(0xa36a0c, a.subj_s),
        },
        9 => match v {
            1 | 2 if named => reaction!(0xa3691c, 0x64, a.chair_s, a.mgr_s),
            1 | 2 => reaction!(0xa368f4),
            _ if named => reaction!(0xa369b4, 0x64, a.chair_s, a.mgr_s),
            _ => reaction!(0xa36974, 0x64, a.mgr_s),
        },
        5 if about => match v {
            1 if named => reaction!(0xa368c4, a.chair_s),
            1 => reaction!(0xa3689c, a.subj_s),
            2 if named => reaction!(0xa3684c, 0x64, a.chair_s, a.subj_s),
            2 => reaction!(0xa36814, 0x64, a.subj_s),
            _ => reaction!(0xa367e0, 0x64, a.subj_s),
        },
        5 => match v {
            1 | 2 if named => reaction!(0xa36700, 0x64, a.chair_s, a.mgr_s),
            1 | 2 => reaction!(0xa366e0),
            _ if named => reaction!(0xa3678c, 0x64, a.chair_s, a.mgr_s),
            _ => reaction!(0xa36754, 0x64, a.mgr_s),
        },
        4 if about => match v {
            1 if named => reaction!(0xa36694, a.chair_s, a.mgr_s),
            1 => reaction!(0xa36664, a.subj_s),
            2 if named => reaction!(0xa36620, a.chair_s, a.subj_s),
            2 => reaction!(0xa365f4, a.subj_s),
            _ => reaction!(0xa367e0, 0x64, a.subj_s),
        },
        4 => match v {
            2 if named => reaction!(0xa36598, 0x64, a.chair_s, a.mgr_s),
            1 if named => reaction!(0xa36540, 0x64, a.chair_s, a.mgr_s),
            1 | 2 => reaction!(0xa36518),
            _ => reaction!(0xa364f0),
        },
        2 if about => {
            if named {
                reaction!(0xa36318, a.chair_s, a.subj_s);
            } else if v == 1 {
                reaction!(0xa364b4, a.subj_s);
            } else {
                reaction!(0xa36480, a.subj_s);
            }
        }
        2 => match v {
            2 if named => reaction!(0xa36428, 0x64, a.chair_s, a.mgr_s),
            2 => reaction!(0xa36404),
            1 if named => reaction!(0xa363c8, a.chair_s),
            1 => reaction!(0xa363a8),
            _ => reaction!(0xa3636c, 0x64, a.mgr_s),
        },
        _ if about => match v {
            1 if named => reaction!(0xa36318, a.chair_s, a.subj_s),
            1 => reaction!(0xa362e0, 0x64, a.subj_s),
            _ if named => reaction!(0xa3628c, 0x64, 0x64, a.subj_s, a.chair_s),
            _ => reaction!(0xa3624c, 0x64, a.subj_s),
        },
        _ => match v {
            2 if named => reaction!(0xa36214, a.chair_s),
            2 => reaction!(0xa361dc, 0x64, a.mgr_s),
            1 if named => reaction!(0xa361a0, a.chair_s),
            1 => reaction!(0xa36164, 0x64, a.mgr_s),
            _ => reaction!(0xa3612c, 0x64, a.mgr_s),
        },
    }
}

/// The supporters' headline: on the media's praise of the subject (pleased by your praise or firm handling, or
/// worried); on the subject's settling (topic 1: happy with him, or concerned); on the team's performances (topics
/// 0x3c, 0x3d: reassured, want changes, unconvinced, worried, complain about the silence); otherwise by degree and
/// answer: surprised, slam, unhappy with, pay tribute, disgusted, delighted, pleased.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x739a39..0x739f1a).
pub(crate) unsafe fn reaction_headline_fans(s: &ReactionText) {
    covered!("sx01b_1 reaction headline fans");
    let a = s.args();
    let (t, v) = (s.topic, s.variant);
    if praise_topic(t) && !s.subject.is_null() {
        match (s.degree, v) {
            (9 | 5 | 4, 1) => reaction!(0xa36030, a.subj_s),
            (9 | 5 | 4, _) => reaction!(0xa36000),
            (_, 1) => reaction!(0xa360e8, 0x64, a.subj_s),
            (_, 2) => reaction!(0xa360a0, 0x64, a.subj_s),
            _ => reaction!(0xa36074),
        }
        return;
    }
    if t == 1 {
        if matches!(s.degree, 9 | 5) {
            reaction!(0xa35e50, 0x64, a.subj_s);
        } else {
            reaction!(0xa35fd0, 0x64, a.subj_s);
        }
        return;
    }
    if t == 60 || t == 61 {
        match (s.degree, v) {
            (9 | 5 | 4, 1) => reaction!(0xa35ae8),
            (9 | 5 | 4, 2) => reaction!(0xa35ac8),
            (9 | 5 | 4, _) => reaction!(0xa35aa4),
            (_, 1) => reaction!(0xa35b14),
            (_, 2) => reaction!(0xa35b00),
            _ => reaction!(0xa35aa4),
        }
        return;
    }
    let about = s.about_subject();
    match s.degree {
        9 if about => match v {
            1 => reaction!(0xa35f88, 0x64, a.subj_s),
            2 => reaction!(0xa35f40, 0x64, a.subj_s),
            _ => reaction!(0xa35e50, 0x64, a.subj_s),
        },
        9 => match v {
            2 => reaction!(0xa35f14),
            1 => reaction!(0xa35ef0),
            _ => reaction!(0xa35ee0),
        },
        5 if about => match v {
            1 => reaction!(0xa35eb8, a.subj_s),
            2 => reaction!(0xa35e84, 0x64, a.subj_s),
            _ => reaction!(0xa35e50, 0x64, a.subj_s),
        },
        5 => match v {
            2 => reaction!(0xa35e28),
            1 => reaction!(0xa35e04),
            _ => reaction!(0xa35dec),
        },
        4 if about => match v {
            1 => reaction!(0xa35dbc, 0x64, a.subj_s),
            2 => reaction!(0xa35d90, 0x64, a.subj_s),
            _ => reaction!(0xa35e50, 0x64, a.subj_s),
        },
        4 => match v {
            2 => reaction!(0xa35d64),
            1 => reaction!(0xa35d40),
            _ => reaction!(0xa35d1c),
        },
        2 if about => {
            if t == 33 {
                reaction!(0xa35ce0, 0x64, a.subj_s);
            } else if v == 1 {
                reaction!(0xa35cac, 0x64, a.subj_s);
            } else {
                reaction!(0xa35c70, 0x64, a.subj_s);
            }
        }
        2 => {
            if v == 2 {
                reaction!(0xa35c4c);
            } else {
                reaction!(0xa35c24);
            }
        }
        _ if about => {
            if v != 1 {
                reaction!(0xa35b74, 0x64, a.subj_s);
            } else if t == 82 {
                reaction!(0xa35be8, 0x64, a.subj_s);
            } else if t == 33 {
                reaction!(0xa35ce0, 0x64, a.subj_s);
            } else {
                reaction!(0xa35bb0, 0x64, a.subj_s);
            }
        }
        _ => {
            if v == 2 {
                reaction!(0xa35b50);
            } else {
                reaction!(0xa35b30);
            }
        }
    }
}

/// The board on the subject's outburst (topic 33): believes you were right to admit he is unhappy (answer 2) or are
/// handling it correctly; when surprised, distressed or disappointed, worried your reaction unsettles him further or
/// disappointed by your defence of him.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x739f41..0x73a08e).
pub(crate) unsafe fn reaction_board_outburst(s: &ReactionText) {
    covered!("sx01b_1 reaction board outburst");
    let a = s.args();
    let two = s.variant == 2;
    if !matches!(s.degree, 9 | 5 | 4) {
        match (s.named, two) {
            (true, true) => reaction!(0xa35974, 0x64, a.chair, a.subj, a.chair_s),
            (true, false) => reaction!(0xa35898, 0x64, a.chair, a.subj, a.chair_s),
            (false, true) => reaction!(0xa357b0, 0x64, a.subj),
            (false, false) => reaction!(0xa35720, 0x64, a.subj),
        }
        return;
    }
    match (s.named, two) {
        (true, true) => reaction!(0xa3562c, 0x64, a.chair, a.subj, a.chair_s),
        (false, true) => reaction!(0xa35530, 0x64, a.subj_s),
        (true, false) => reaction!(0xa3548c, 0x64, a.chair, a.subj),
        (false, false) => reaction!(0xa35414, 0x64, a.subj_s),
    }
}

/// The board on the rumours that the subject is not settling in the area (topic 1): pleased with your handling, or
/// (surprised, distressed, disappointed) worried, and with answer 2 that admitting it attracts more attention.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73a08e..0x73a172).
pub(crate) unsafe fn reaction_board_unsettled(s: &ReactionText) {
    covered!("sx01b_1 reaction board unsettled");
    let a = s.args();
    if !matches!(s.degree, 9 | 5 | 4) {
        if s.named {
            reaction!(0xa3530c, 0x64, a.chair, a.subj, a.chair_s);
        } else {
            reaction!(0xa3525c, 0x64, a.subj_s);
        }
    } else if !s.named {
        reaction!(0xa35008, 0x64, a.subj_s);
    } else if s.variant == 2 {
        reaction!(0xa35108, 0x64, a.chair, a.subj, a.chair_s);
    } else {
        reaction!(0xa35070, 0x64, a.chair, a.subj);
    }
}

/// The board on the media's praise of the subject (topics 0x28..0x3b, with or without a subject). Pleased or
/// delighted: your praise (answer 1: a role model when a senior squad member with professionalism, commended when in
/// form, loyal and professional, otherwise building his confidence), your words of wisdom (answer 2; without the
/// chairman's name the template still names "Marc Vaughan"), or not pandering to the media. Surprised, distressed or
/// disappointed: over-confidence, dented self-belief, or the media turning on you. Another degree writes nothing.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73a172..0x73a352).
pub(crate) unsafe fn reaction_board_praise(s: &ReactionText) {
    covered!("sx01b_1 reaction board praise");
    let a = s.args();
    match (s.degree, s.variant) {
        (2 | 3, 1) if s.named => {
            if s.status_flag != 0 && s.professionalism_flag != 0 {
                reaction!(0xa34f10, 0x64, a.chair, a.subj);
            } else if s.form_flag != 0 && s.loyalty_flag != 0 && s.professionalism_flag != 0 {
                reaction!(0xa34e18, 0x64, a.chair, a.subj);
            } else {
                reaction!(0xa34d4c, 0x64, a.chair, a.subj);
            }
        }
        (2 | 3, 1) => reaction!(0xa34cb4, 0x64, a.subj_s),
        (2 | 3, 2) if s.named => reaction!(0xa34bd0, 0x64, a.chair_s, a.subj_s),
        (2 | 3, 2) => reaction!(0xa34bd0, 0x64, 0x99adf0, a.subj_s), // "Marc Vaughan"
        (2 | 3, _) => reaction!(0xa34b6c),
        (9 | 5 | 4, 1) if s.named => reaction!(0xa34aa4, 0x64, a.chair, a.subj),
        (9 | 5 | 4, 1) => reaction!(0xa34a3c, 0x64, a.subj_s),
        (9 | 5 | 4, 2) if s.named => reaction!(0xa34960, 0x64, a.chair, a.subj),
        (9 | 5 | 4, 2) => reaction!(0xa34890, 0x64, a.subj_s, a.subj_s),
        (9 | 5 | 4, _) => reaction!(0xa34820),
        _ => {} // writes nothing: the shared buffer keeps its last text
    }
}

/// The board surprised (degree 9). About the subject: by your defence of his performances (the money invested for
/// topic 9) or of his actions (wages and training for topic 8), by your lack of support (rest for topic 7, a special
/// talent for topic 6 with the reputation flag), by your criticism, or "career effectively over" (topic 3) when the
/// manager is not on screen. Otherwise: your lack of optimism (answer 2), false hopes (1), your silence.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73a352..0x73aaf8).
pub(crate) unsafe fn reaction_board_surprised(s: &ReactionText) {
    covered!("sx01b_1 reaction board surprised");
    let a = s.args();
    let t = s.topic;
    let act = actions_topic(t);
    if !s.about_subject() {
        match (s.variant, s.on_screen) {
            (2, true) => s.to_you_plain(0xa33160, 0xa33100),
            (2, false) => s.of_manager_plain(0xa33044, 0xa32fa0),
            (1, true) => s.to_you_plain(0xa32e8c, 0xa32d94),
            (1, false) => s.of_manager_plain(0xa31844, 0xa31764),
            (_, true) => s.to_you_plain(0xa32cb8, 0xa32bec),
            (_, false) => s.of_manager_plain(0xa32b34, 0xa32a8c),
        }
        return;
    }
    match (s.variant, s.on_screen) {
        (1, true) if !act => {
            if !s.named {
                reaction!(0xa3455c, 0x64, a.subj);
            } else if t == 9 {
                reaction!(0xa346f8, 0x64, a.chair, a.subj);
            } else {
                reaction!(0xa34628, 0x64, a.chair, a.subj);
            }
        }
        (1, true) => match (s.named, t == 8) {
            (true, true) => reaction!(0xa34440, 0x64, a.chair, a.subj),
            (true, false) => reaction!(0xa343b0, 0x64, a.chair, a.subj),
            (false, true) => reaction!(0xa342a8, 0x64, a.subj),
            (false, false) => reaction!(0xa34230, 0x64, a.subj),
        },
        (1, false) if !act => s.of_manager(0xa3417c, 0xa340d4),
        (1, false) => s.of_manager(0xa34024, 0xa33f90),
        (2, true) if t == 7 => s.to_you(0xa33eb0, 0xa33e34),
        (2, true) if t == 6 => {
            if !s.named {
                reaction!(0xa33c64, 0x64, a.subj);
            } else if s.reputation_flag != 0 {
                reaction!(0xa33d5c, 0x64, a.chair, a.subj);
            } else {
                reaction!(0xa33cd4, 0x64, a.chair, a.subj);
            }
        }
        (2, true) if !act => s.to_you(0xa33b68, 0xa33ad0),
        (2, true) => s.to_you(0xa33a30, 0xa33400),
        (2, false) if !act => s.of_manager(0xa33938, 0xa33860),
        (2, false) => match (s.named, t == 3) {
            (true, true) => reaction!(0xa3371c, a.cg, a.cg, 0x64, a.cg, a.cg, a.cs, a.chair, a.mgr, a.subj, a.cs),
            (true, false) => reaction!(0xa33634, a.cg, a.cg, 0x64, 0x64, a.cs, a.chair, a.mgr, a.subj),
            (false, true) => reaction!(0xa33560, a.cg, a.cg, 0x64, a.cs, a.mgr, a.subj),
            (false, false) => s.club_manager_subject(0xa33490),
        },
        (_, true) => s.subject_line(if act { 0xa33400 } else { 0xa33ad0 }),
        (_, false) => s.club_manager_subject(if act { 0xa33248 } else { 0xa33318 }),
    }
}

/// The board distressed (degree 5): extremely disappointed by your defence of the subject, upset by your lack of
/// support (rest for topic 7, special talent for topic 6) or angry at your criticism; otherwise angered by your lack
/// of optimism, concerned by false hopes (the degree-9 text when on screen) or by your lack of comment.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73aaf8..0x73b1de).
pub(crate) unsafe fn reaction_board_distressed(s: &ReactionText) {
    covered!("sx01b_1 reaction board distressed");
    let a = s.args();
    let t = s.topic;
    let act = actions_topic(t);
    if !s.about_subject() {
        match (s.variant, s.on_screen) {
            (2, true) => s.to_you_plain(0xa31b04, 0xa31aa4),
            (2, false) => s.of_manager_plain(0xa319e4, 0xa31940),
            (1, true) => s.to_you_plain(0xa32e8c, 0xa32d94),
            (1, false) => s.of_manager_plain(0xa31844, 0xa31764),
            (_, true) => s.to_you_plain(0xa3168c, 0xa315bc),
            (_, false) => s.of_manager_plain(0xa31504, 0xa3145c),
        }
        return;
    }
    match (s.variant, s.on_screen) {
        (1, true) if !act => s.to_you(0xa329f4, 0xa32974),
        (1, true) => s.to_you(0xa328e0, 0xa32864),
        (1, false) if !act => s.of_manager(0xa32784, 0xa326bc),
        (1, false) => s.of_manager(0xa325e0, 0xa3251c),
        (2, true) if t == 7 => s.to_you(0xa33eb0, 0xa33e34),
        (2, true) if t == 6 => {
            if !s.named {
                reaction!(0xa323d0, 0x64, a.subj);
            } else if s.reputation_flag != 0 {
                reaction!(0xa32440, 0x64, a.chair, a.subj);
            } else {
                reaction!(0xa33cd4, 0x64, a.chair, a.subj);
            }
        }
        (2, true) if !act => s.to_you(0xa3231c, 0xa31da8),
        (2, true) => s.to_you(0xa32280, 0xa321f0),
        (2, false) if !act => s.of_manager(0xa320f4, 0xa32010),
        (2, false) => s.of_manager(0xa31f20, 0xa31e44),
        (_, true) => s.subject_line(if act { 0xa321f0 } else { 0xa31da8 }),
        (_, false) => s.club_manager_subject(if act { 0xa31bec } else { 0xa31cc0 }),
    }
}

/// The board disappointed (degree 4): somewhat disappointed by your defence of the subject, upset by your refusal to
/// back him, surprised at your lack of support; otherwise surprised at your lack of optimism, a little concerned by
/// false hopes, a little surprised at your lack of comment.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73b1de..0x73b845).
pub(crate) unsafe fn reaction_board_disappointed(s: &ReactionText) {
    covered!("sx01b_1 reaction board disappointed");
    let a = s.args();
    let act = actions_topic(s.topic);
    if !s.about_subject() {
        match (s.variant, s.on_screen) {
            (2, true) => s.to_you_plain(0xa30500, 0xa30438),
            (2, false) if s.named => reaction!(0xa302f4, a.cg, a.cg, 0x64, a.cs, a.chair, a.mgr, a.chair_s),
            (2, false) => s.club_manager(0xa30250),
            (1, true) => s.to_you_plain(0xa3013c, 0xa30048),
            (1, false) => s.of_manager_plain(0xa2ff4c, 0xa2fe64),
            (_, true) => reaction!(0xa2fdfc),
            (_, false) => s.club_manager(0xa2fd4c),
        }
        return;
    }
    match (s.variant, s.on_screen) {
        (1, true) if !act => s.to_you(0xa313c8, 0xa31348),
        (1, true) => s.to_you(0xa312b8, 0xa3123c),
        (1, false) if !act => s.of_manager(0xa3115c, 0xa31094),
        (1, false) => s.of_manager(0xa30fbc, 0xa30ef8),
        (2, true) if !act => s.to_you(0xa30e58, 0xa30dd0),
        (2, true) => s.to_you(0xa30d3c, 0xa30cb8),
        (2, false) if !act => s.of_manager(0xa30bc8, 0xa30af4),
        (2, false) => s.of_manager(0xa30a14, 0xa30948),
        (_, true) if !act => s.to_you(0xa308a4, 0xa30814),
        (_, true) => s.subject_line(0xa3078c),
        (_, false) => s.club_manager_subject(if act { 0xa305d8 } else { 0xa306b0 }),
    }
}

/// The board delighted (degree 2): by your defence of the subject, in agreement with your criticism, happy at your
/// lack of support (the club's boss criticising him, with the chairman's name, when not on screen); otherwise
/// approving your caution (a title or promotion bid for topics 63 and 96), delighted with your optimism or your
/// unwillingness to comment.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73b845..0x73bf4b).
pub(crate) unsafe fn reaction_board_delighted(s: &ReactionText) {
    covered!("sx01b_1 reaction board delighted");
    let a = s.args();
    let bid = matches!(s.topic, 63 | 96);
    let act = actions_topic(s.topic);
    if !s.about_subject() {
        match (s.variant, s.on_screen) {
            (2, true) => s.to_you_plain(if bid { 0xa2ed90 } else { 0xa2ee6c }, 0xa2ed38),
            (2, false) if s.named => reaction!(if bid { 0xa2ead0 } else { 0xa2ec04 }, a.cg, a.cg, 0x64, a.cs, a.chair, a.mgr, a.chair_s),
            (2, false) => s.club_manager(0xa2ea30),
            (1, true) => s.to_you_plain(0xa2e9c4, 0xa2e96c),
            (1, false) if s.named && bid => reaction!(0xa2e710, a.cg, a.cg, 0x64, a.cs, a.chair, a.mgr, a.chair_s),
            (1, false) if s.named => reaction!(0xa2e834, a.cg, a.cg, 0x64, 0x64, a.cs, a.chair, a.mgr, a.chair_s, a.mgr_s),
            (1, false) => s.club_manager(0xa2e67c),
            (_, true) => reaction!(0xa2e614),
            (_, false) => s.club_manager(0xa2e564),
        }
        return;
    }
    match (s.variant, s.on_screen) {
        (1, true) if !act => s.to_you(0xa2fcc4, 0xa2fc50),
        (1, true) => s.to_you(0xa2fbcc, 0xa2fb5c),
        (1, false) if !act => s.of_manager(0xa2fa84, 0xa2f9c8),
        (1, false) => s.of_manager(0xa2f8f8, 0xa2f840),
        (2, true) if !act => s.to_you(0xa2f778, 0xa2f6d4),
        (2, true) => s.to_you(0xa2f5e4, 0xa2f50c),
        (2, false) if !act => s.of_manager(0xa2f424, 0xa2f350),
        (2, false) => s.club_manager_subject(0xa2f298),
        (_, true) => s.subject_line(if act { 0xa2f184 } else { 0xa2f20c }),
        (_, false) if !act => s.club_manager_subject(0xa2f0ac),
        (_, false) if s.named => reaction!(0xa2ef44, a.cg, a.cg, 0x64, 0x64, a.cs, a.mgr, a.subj, a.chair, a.chair_s),
        (_, false) => s.club_manager_subject(0xa2d8f8),
    }
}

/// The board pleased (degree 3 and any other): by your defence of the subject (the board's "we" by the draw's
/// parity; the chairman's personal backing above 7,500 confidence when not on screen), agreeing with your criticism,
/// unperturbed by your lack of support; otherwise glad you are not over-confident, pleased at your confidence,
/// reassured by your unwillingness to comment.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73bf4b..0x73c646).
pub(crate) unsafe fn reaction_board_pleased(s: &ReactionText) {
    covered!("sx01b_1 reaction board pleased");
    let a = s.args();
    let bid = matches!(s.topic, 63 | 96);
    let act = actions_topic(s.topic);
    if !s.about_subject() {
        match (s.variant, s.on_screen) {
            (2, true) if bid => s.to_you_plain(0xa2d744, 0xa2d6c8),
            (2, true) => s.to_you_plain(0xa2d860, 0xa2d7e4),
            (2, false) => s.of_manager_plain(0xa2d614, 0xa2d578),
            (1, true) if bid => s.to_you_plain(0xa2d40c, 0xa2d3ac),
            (1, true) => s.to_you_plain(0xa2d4f8, 0xa2d498),
            (1, false) => s.club_manager(0xa2d30c),
            (_, true) => reaction!(0xa2d298),
            (_, false) => s.of_manager_plain(0xa2d1c0, 0xa2d104),
        }
        return;
    }
    match (s.variant, s.on_screen) {
        (1, true) if act => s.subject_line(0xa2e290),
        (1, true) if s.named => reaction!(0xa2e464, 0x64, a.chair, a.subj),
        (1, true) => s.subject_line(if s.draw % 2 != 0 { 0xa2e3a0 } else { 0xa2e2fc }),
        (1, false) if act => s.club_manager_subject(0xa2dee4),
        (1, false) if !s.named => s.club_manager_subject(0xa2df9c),
        (1, false) if s.confidence > 7500 => reaction!(0xa2e12c, a.cg, a.cg, 0x64, 0x64, a.cs, a.chair, a.mgr, a.subj, a.chair_s),
        (1, false) => reaction!(0xa2e058, a.cg, a.cg, 0x64, 0x64, a.cs, a.chair, a.mgr, a.subj),
        (2, true) if !act => s.to_you(0xa2de28, 0xa2dd90),
        (2, true) => s.to_you(0xa2dc6c, 0xa2dbec),
        (2, false) if !act => s.club_manager_subject(0xa2f350),
        (2, false) => s.of_manager(0xa2db18, 0xa2f298),
        (_, true) => s.subject_line(if act { 0xa2d9c4 } else { 0xa2da84 }),
        (_, false) => s.club_manager_subject(if act { 0xa2d8f8 } else { 0xa2f0ac }),
    }
}

/// The supporters on the subject's future (topic 3): reassured he features in the manager's plans, pleased by the
/// announcement, or the supporters' club spokesman; when surprised, distressed or disappointed: unconvinced, shocked,
/// or the spokesman on the manager.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73c646..0x73c760).
pub(crate) unsafe fn reaction_fans_future(s: &ReactionText) {
    covered!("sx01b_1 reaction fans future");
    let a = s.args();
    match (matches!(s.degree, 9 | 5 | 4), s.variant) {
        (true, 1) => reaction!(0xa2cd4c, a.cg, a.cg, a.cs, a.subj),
        (true, 2) => reaction!(0xa2cc60, a.cg, a.cg, a.cs, a.subj),
        (true, _) => reaction!(0xa2cb24, a.cg, a.cg, a.cs, a.mgr),
        (false, 1) => reaction!(0xa2d058, a.cg, a.cg, a.cs, a.subj),
        (false, 2) => reaction!(0xa2cf60, a.cg, a.cg, a.cs, a.subj),
        (false, _) => reaction!(0xa2ce10, a.cg, a.cg, a.cs, a.mgr, a.subj),
    }
}

/// The supporters on the subject's outburst (topic 33): disgust, or (surprised, distressed, disappointed) disgust when
/// he is one of the club's disliked staff and disappointment otherwise.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73c760..0x73c814).
pub(crate) unsafe fn reaction_fans_outburst(s: &ReactionText) {
    covered!("sx01b_1 reaction fans outburst");
    if !matches!(s.degree, 9 | 5 | 4) {
        s.club_subject(0xa2ca2c);
    } else if !s.subject.is_null() && s.subject_in(club::DIS_STAFF1) {
        s.club_subject(0xa2c9a8);
    } else {
        s.club_subject(0xa2c91c);
    }
}

/// The supporters on the team's performances (topics 60, 61): appreciate the reassurances, or feel the manager is out
/// of touch; when surprised, distressed or disappointed: unconvinced, fed up with excuses, out of touch.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73df7e..0x73e048).
pub(crate) unsafe fn reaction_fans_performances(s: &ReactionText) {
    covered!("sx01b_1 reaction fans performances");
    let a = s.args();
    match (matches!(s.degree, 9 | 5 | 4), s.variant) {
        (true, 1) => reaction!(0xa28368, a.cg, a.cg, a.cs),
        (true, 2) => reaction!(0xa2828c, a.cg, a.cg, a.cs),
        (true, _) => reaction!(0xa281cc, a.cg, a.cg, a.cs),
        (false, 1) => s.club_manager(0xa28638),
        (false, 2) => s.club_manager(0xa28530),
        (false, _) => reaction!(0xa2844c, a.cg, a.cg, a.cs, a.mgr),
    }
}

/// The supporters on the media's praise of the subject (topics 0x28..0x3b with a subject). Pleased or delighted:
/// you acknowledged his contribution (by topic), your cautious reaction (by topic, a disliked player, his ambition,
/// loyalty and pressure), your non-reaction. Otherwise: your praise worries them (a disliked player by his work rate,
/// pressure, professionalism and aggression; a club reputation below 4,250 with a hard-working player), or your lack
/// of praise (a favourite with long service, a hard-working professional).
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73c848..0x73cd34).
pub(crate) unsafe fn reaction_fans_praise(s: &ReactionText) {
    covered!("sx01b_1 reaction fans praise");
    let a = s.args();
    let (t, p) = (s.topic, s.subject);
    if !matches!(s.degree, 9 | 5 | 4) {
        match s.variant {
            1 => match t {
                48 | 45 => s.club_subject_short(0xa2c294),
                46 => reaction!(0xa2c814, a.cg, a.cg, 0x64, a.cg, a.cg, a.cs, a.subj_s, a.cs),
                49 => reaction!(0xa2c720, a.cg, a.cg, 0x64, a.cg, a.cg, a.cs, a.subj_s, a.cs),
                50 => reaction!(0xa2c608, a.cg, a.cg, 0x64, a.cg, a.cg, a.cs, a.subj_s, a.cs),
                42 => s.club_subject_short(0xa2c518),
                41 | 44 => s.club_subject_short(0xa2c380),
                _ => s.club_subject_short(0xa2c47c),
            },
            2 => {
                let tpl = if t == 41 || t == 44 {
                    0xa2bd74
                } else if t == 42 {
                    0xa2be5c
                } else if s.subject_in(club::DIS_STAFF1) {
                    0xa2bf58
                } else if p.ambition() as i32 > 15 && (p.loyalty() as i32) < 6 {
                    0xa2c1a8
                } else if (p.pressure() as i32) < 6 {
                    0xa2c0c8
                } else {
                    0xa2c038
                };
                s.club_subject_short(tpl);
            }
            _ => s.club_subject_short(0xa2bce8),
        }
        return;
    }
    if s.variant == 1 {
        let tpl = if s.subject_in(club::DIS_STAFF1) {
            let sheet = p.player();
            if (sheet.work_rate() as i32) < 6 {
                0xa2baec
            } else if ((p.pressure() as i32) < 10 || (p.professionalism() as i32) < 10) && sheet.aggression() as i32 > 15 {
                0xa2b9fc
            } else if p.professionalism() == 1 {
                0xa2b900
            } else {
                0xa2bbac
            }
        } else if (s.club.reputation() as i32) < 4250 && !p.player().is_null() && p.player().work_rate() as i32 > 15 {
            0xa2bc48
        } else {
            // the original also compares the sheet's work rate with 10 here and ignores the result
            0xa2bbac
        };
        reaction!(tpl, a.cg, a.cg, a.cs, a.subj_s);
    } else if s.subject_in(club::FAV_STAFF1) && s.days_flag != 0 {
        s.club_subject_short(0xa2b83c);
    } else if p.player().work_rate() as i32 > 15 && p.professionalism() as i32 > 10 {
        s.club_subject_short(0xa2b74c);
    } else {
        s.club_subject_short(0xa2b6a4);
    }
}

/// The supporters surprised (degree 9). About the subject: by the manager's backing (by the draw's parity; on
/// actions; a spokesman or spokeswoman by the club's id % 7), by his criticism, by his silence; topic 1 is the
/// representative echoing the disappointment at his not settling. Otherwise: his caution, his optimism, his silence.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73cd38..0x73d159).
pub(crate) unsafe fn reaction_fans_surprised(s: &ReactionText) {
    covered!("sx01b_1 reaction fans surprised");
    let a = s.args();
    let t = s.topic;
    let act = actions_topic(t);
    if !s.about_subject() {
        match s.variant {
            2 => s.club_manager(0xa2aecc),
            1 => reaction!(0xa2adb4, a.cg, a.cg, 0x64, a.cs, a.mgr, a.mgr_s),
            _ => s.club_manager(0xa2ad24),
        }
        return;
    }
    let echo = 0xa2b504;
    match s.variant {
        1 if s.draw % 2 != 0 => {
            if act {
                s.club_manager_subject(0xa2b450);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                s.club_manager_subject(0xa2b5f4);
            }
        }
        1 => {
            if act {
                s.club_manager_subject(0xa2b220);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                s.club_manager_subject(if read_i32(s.club.addr()) % 7 != 0 { 0xa2b39c } else { 0xa2b2e4 }); // the club's id
            }
        }
        2 => {
            if act {
                s.club_manager_subject(0xa2b000);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                reaction!(0xa2b0bc, a.cg, a.cg, 0x64, 0x64, a.cs, a.mgr, a.subj, a.mgr_s);
            }
        }
        _ => {
            if act {
                s.club_manager_subject(0xa29d24);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                s.club_manager_subject(0xa2af50);
            }
        }
    }
}

/// The supporters distressed (degree 5): extremely distressed by the manager's backing (spokesman or spokeswoman by
/// the club's id % 7), the spokesman criticising or slamming him; topic 1 is the representative echoing the
/// supporters. Otherwise: slammed lack of caution, mocked optimism, hit out at the silence.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73d159..0x73d4f8).
pub(crate) unsafe fn reaction_fans_distressed(s: &ReactionText) {
    covered!("sx01b_1 reaction fans distressed");
    let a = s.args();
    let t = s.topic;
    let act = actions_topic(t);
    if !s.about_subject() {
        match s.variant {
            2 => reaction!(0xa2a5bc, a.cg, a.cg, 0x64, a.cs, a.mgr, a.mgr_s),
            1 => reaction!(0xa2a4b8, a.cg, a.cg, 0x64, a.cs, a.mgr, a.mgr_s),
            _ => s.club_manager(0xa2a428),
        }
        return;
    }
    let echo = 0xa29e8c;
    match s.variant {
        1 if s.draw % 2 != 0 => {
            if act {
                s.club_manager_subject(0xa2abb0);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                s.club_manager_subject(0xa2ac68);
            }
        }
        1 => {
            if act {
                s.club_manager_subject(0xa2a980);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                s.club_manager_subject(if read_i32(s.club.addr()) % 7 != 0 { 0xa2aaf4 } else { 0xa2aa38 }); // the club's id
            }
        }
        2 => {
            if act {
                s.club_manager_subject(0xa2a6bc);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                reaction!(0xa2a820, a.cg, a.cg, 0x64, 0x64, a.cs, a.mgr, a.subj, a.mgr_s);
            }
        }
        _ => s.club_manager_subject(if act || t == 1 { 0xa2a6bc } else { 0xa2a770 }),
    }
}

/// The supporters disappointed (degree 4): somewhat disappointed or disillusioned by the manager's backing, the
/// spokesman (or spokeswoman, by the club's id % 7) criticising or questioning him; topic 1 is the representative
/// echoing the supporters. Otherwise: disappointment at the caution, expectations, concern (a title or promotion bid
/// for topics 63 and 96).
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73d4f8..0x73d912).
pub(crate) unsafe fn reaction_fans_disappointed(s: &ReactionText) {
    covered!("sx01b_1 reaction fans disappointed");
    let a = s.args();
    let t = s.topic;
    let act = actions_topic(t);
    if !s.about_subject() {
        match s.variant {
            2 => reaction!(0xa29c10, a.cg, a.cg, 0x64, a.cs, a.mgr, a.mgr_s),
            1 => s.club_manager(0xa29b40),
            _ => s.club_manager(if matches!(t, 96 | 63) { 0xa299f4 } else { 0xa29a9c }),
        }
        return;
    }
    let echo = 0xa29e8c;
    match s.variant {
        1 if s.draw % 2 != 0 => s.club_manager_subject(if act || t == 1 { 0xa2a2bc } else { 0xa2a36c }),
        1 => {
            if act {
                s.club_manager_subject(0xa2a08c);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                s.club_manager_subject(if read_i32(s.club.addr()) % 7 != 0 { 0xa2a200 } else { 0xa2a138 }); // the club's id
            }
        }
        2 => {
            if act {
                s.club_manager_subject(0xa29ddc);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                reaction!(0xa29f68, a.cg, a.cg, 0x64, 0x64, a.cs, a.mgr, a.subj, a.mgr_s);
            }
        }
        _ => {
            if act {
                s.club_manager_subject(0xa29d24);
            } else if t == 1 {
                s.club_subject(echo);
            } else {
                s.club_manager_subject(0xa2af50);
            }
        }
    }
}

/// The supporters delighted (degree 2): delighted by the manager's backing (a high-profile supporter for topic 82),
/// backing his criticism, pleased at his silence; topic 1 is the representative echoing the supporters. Otherwise:
/// the caution, the confidence (title or promotion bid for topics 63 and 96), delight.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73d912..0x73dc30).
pub(crate) unsafe fn reaction_fans_delighted(s: &ReactionText) {
    covered!("sx01b_1 reaction fans delighted");
    let t = s.topic;
    let act = actions_topic(t);
    if !s.about_subject() {
        match s.variant {
            2 => s.club_manager(0xa2922c),
            1 => s.club_manager(if matches!(t, 96 | 63) { 0xa29070 } else { 0xa29158 }),
            _ => s.club_manager(0xa28fd0),
        }
        return;
    }
    match s.variant {
        1 if t == 82 => s.club_manager_subject(0xa2987c),
        1 if act => s.club_manager_subject(0xa28d28),
        1 if t == s.variant => s.club_subject(0xa29748),
        1 => s.club_manager_subject(0xa29948),
        2 if act => s.club_manager_subject(0xa29490),
        2 if t == 1 => s.club_subject(0xa2954c),
        2 => s.club_manager_subject(0xa2967c),
        _ => s.club_manager_subject(if act || t == 1 { 0xa2930c } else { 0xa293cc }),
    }
}

/// The supporters pleased (degree 3 and any other): pleased at the manager's backing (a high-profile supporter on
/// actions), a telephone poll (65..84 percent, the confidence % 20 + 65) backing his criticism, pleased at his
/// silence; topic 1 is the representative. Otherwise: the caution, the confidence, reassured.
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73dc30..0x73df7e).
pub(crate) unsafe fn reaction_fans_pleased(s: &ReactionText) {
    covered!("sx01b_1 reaction fans pleased");
    let a = s.args();
    let t = s.topic;
    let act = actions_topic(t);
    if !s.about_subject() {
        match s.variant {
            2 => s.club_manager(0xa2897c),
            1 => s.club_manager(if matches!(t, 96 | 63) { 0xa287b4 } else { 0xa28898 }),
            _ => s.club_manager(0xa28718),
        }
        return;
    }
    match s.variant {
        1 if act => s.club_manager_subject(if t == 82 { 0xa2987c } else { 0xa28d28 }),
        1 if t == s.variant => s.club_subject(0xa28dec),
        1 => s.club_manager_subject(0xa28f28),
        2 if act => {
            covered!("sx01b_1 reaction fans poll");
            reaction!(0xa28a48, a.cg, a.cg, 0x64, 0x64, s.confidence % 20 + 65, a.cs, a.mgr, a.subj);
        }
        2 if t == 1 => s.club_subject(0xa28b20),
        2 => s.club_manager_subject(0xa28c5c),
        _ if act => s.club_manager_subject(0xa2930c),
        _ if t == 1 => s.club_subject(0xa28b20),
        _ => s.club_manager_subject(0xa293cc),
    }
}

/// The body's paragraph by who reacts and the topic: the board (outburst, settling, praise, then by degree) or the
/// supporters (future, outburst, performances, praise with a subject, then by degree).
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x739f32..0x73e048).
pub(crate) unsafe fn reaction_body(s: &ReactionText) {
    let t = s.topic;
    if s.board {
        match t {
            33 => reaction_board_outburst(s),
            1 => reaction_board_unsettled(s),
            _ if praise_topic(t) => reaction_board_praise(s),
            _ => match s.degree {
                9 => reaction_board_surprised(s),
                5 => reaction_board_distressed(s),
                4 => reaction_board_disappointed(s),
                2 => reaction_board_delighted(s),
                _ => reaction_board_pleased(s),
            },
        }
        return;
    }
    match t {
        3 => reaction_fans_future(s),
        33 => reaction_fans_outburst(s),
        60 | 61 => reaction_fans_performances(s),
        _ if praise_topic(t) && !s.subject.is_null() => reaction_fans_praise(s),
        _ => match s.degree {
            9 => reaction_fans_surprised(s),
            5 => reaction_fans_distressed(s),
            4 => reaction_fans_disappointed(s),
            2 => reaction_fans_delighted(s),
            _ => reaction_fans_pleased(s),
        },
    }
}

/// The body's closing paragraph, appended after the text is set (topic 1 has none). The supporters: above 9,500
/// confidence when delighted, the manager's respect (by the confidence % 3); below 4,250 when distressed or
/// disappointed, his failing to impress. The board, to the manager on screen with expectations set: the first
/// expectation bit by the confidence % 3: a place in Europe (bit 0x1, unless the club's nation is outside Europe), the
/// championship (0x2), promotion (0x4), the play-offs (0x8), survival (0x10), continental or European glory (0x400);
/// % 3 = 2 is always "raise their expectations".
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73e048..0x73e349).
pub(crate) unsafe fn reaction_follow_up(s: &ReactionText, out: usize) {
    let a = s.args();
    let c = s.confidence % 3;
    if !s.board && s.topic != 1 {
        if s.confidence > 9500 && s.degree == 2 {
            reaction!(by_confidence(c, 0xa27fd0, 0xa2806c, 0xa2811c), 0x64, a.mgr_s);
        } else if s.confidence < 4250 && matches!(s.degree, 5 | 4) {
            reaction!(by_confidence(c, 0xa27e28, 0xa27eb0, 0xa27f34), 0x64, a.mgr_s);
        } else {
            return;
        }
        covered!("sx01b_1 reaction fans follow-up");
    } else {
        let e = s.expectations;
        if e == 0 || !s.on_screen || s.topic == 1 {
            return;
        }
        let nation = s.club.nation();
        let outside_europe = !nation.is_null() && nation.continent() != 0 && read_u32(nation.continent()) != read_u32(KEY_CONTINENT_EUROPE);
        let raise = 0xa27db0;
        let tpl = if e & 1 != 0 && !outside_europe {
            by_confidence(c, 0xa27cd8, 0xa27d38, raise)
        } else if e & 2 != 0 {
            by_confidence(c, 0xa27c14, 0xa27c6c, raise)
        } else if e & 4 != 0 {
            by_confidence(c, 0xa27b50, 0xa27ba8, raise)
        } else if e & 8 != 0 {
            by_confidence(c, 0xa27a80, 0xa27ae8, raise)
        } else if e & 0x10 != 0 {
            by_confidence(c, 0xa279bc, 0xa27a18, raise)
        } else if e & 0x400 != 0 {
            match c {
                0 if outside_europe => 0xa27874,
                0 => 0xa27814,
                1 if outside_europe => 0xa27948,
                1 => 0xa278d8,
                _ => raise,
            }
        } else {
            return;
        };
        covered!("sx01b_1 reaction board expectations");
        reaction!(tpl);
    }
    exe::text_append_string(out, BACKGROUND_TEXT);
}

/// The template by the confidence % 3: 0, 1, or any other remainder (as the original's `sub`/`dec` chain).
fn by_confidence(c: i32, zero: usize, one: usize, other: usize) -> usize {
    match c {
        0 => zero,
        1 => one,
        _ => other,
    }
}

/// The links: the club (0x7d5, name and short name), the subject (0x7d7, both names) and the chairman (his name) when
/// their name ids still match (`database_staff_matches_names`), and the manager (both names).
/// Original: part of `Media::write_board_fans_reaction_news_text` (0x73e349..0x73e464).
pub(crate) unsafe fn reaction_links(s: &ReactionText, out: usize) {
    covered!("sx01b_1 reaction links");
    let c = s.club;
    exe::text_add_link(out, c.name_addr() as *const u8, 0x7d5, c.addr());
    exe::text_add_link(out, (c.addr() + club::SHORT_NAME) as *const u8, 0x7d5, c.addr());
    let matches = |p: Staff, ids: [u32; 3]| exe::database_staff_matches_names(p.addr(), ids[0], ids[1], ids[2], 0usize) != 0;
    if !s.subject.is_null() && matches(s.subject, s.subject_ids) {
        exe::text_add_link(out, s.subject_name.as_ptr(), 0x7d7, s.subject.addr());
        exe::text_add_link(out, s.subject_short.as_ptr(), 0x7d7, s.subject.addr());
    }
    if !s.chairman.is_null() && matches(s.chairman, s.chairman_ids) {
        exe::text_add_link(out, s.chairman_name.as_ptr(), 0x7d7, s.chairman.addr());
    }
    if !s.manager.is_null() && matches(s.manager, s.manager_ids) {
        exe::text_add_link(out, s.manager_name.as_ptr(), 0x7d7, s.manager.addr());
        exe::text_add_link(out, s.manager_short.as_ptr(), 0x7d7, s.manager.addr()); // sx01b_1: the manager's links
    }
}

/// `Media::write_board_fans_reaction_news_text(news, body, out)`: writes the headline or the body of the story where
/// the board, its chairman or the supporters react to the manager's answer to the media (news 0xbe0, posted by
/// `adjust_board_confidence` and `adjust_supporter_confidence`) into `out`, with the links.
///
/// The slots and the names (`reaction_text_read`, `reaction_text_names`). The text is written into the shared buffer
/// `BACKGROUND_TEXT` (0xde1f64) and set on `out`: the headline (`reaction_headline_board`, `reaction_headline_fans`),
/// or the body (`reaction_body`, one piece per topic or degree) and its closing paragraph (`reaction_follow_up`,
/// appended). Then the links (`reaction_links`).
///
/// Defects of the original: a board headline or body on a praise topic (0x28..0x3b) with a degree other than 2..5 or 9
/// writes nothing, so the Text gets whatever the shared buffer held (unreachable: the posters only use 2, 3, 4, 5, 9);
/// without the chairman's name the board's "words of wisdom" body names "Marc Vaughan"; the supporters' praise piece
/// reads the subject's player sheet without a null check when it is one of the club's disliked staff or when the
/// club's reputation is 4,250 or more, and another read of the sheet's work rate is compared and ignored; the
/// chairman's liking (slot 14) and the value flag are read and not used.
/// Original: `Media::write_board_fans_reaction_news_text` (0x738d50, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_board_fans_reaction_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut s = Box::new(reaction_text_read(news));
    reaction_text_names(&mut s);
    if s.board {
        covered!("sx01b_1 reaction board");
    }
    if body == 0 {
        if s.board {
            reaction_headline_board(&s);
        } else {
            reaction_headline_fans(&s);
        }
        exe::text_set_string(out, BACKGROUND_TEXT as *const u8);
    } else {
        covered!("sx01b_1 reaction body");
        reaction_body(&s);
        exe::text_set_string(out, BACKGROUND_TEXT as *const u8);
        reaction_follow_up(&s, out);
    }
    reaction_links(&s, out);
}

/// Comparer for `write_board_fans_reaction_news_text` (`compare_text_writer`): the text and the links side by side.
pub(crate) unsafe extern "thiscall" fn compare_write_board_fans_reaction_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_BOARD_FANS_REACTION_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, body, out), |t| write_board_fans_reaction_news_text(this, news, body, t), || {
        let slot = |k: u32| exe::newsitem_get_slot(news, k) as i32;
        format!("write_board_fans_reaction_news_text(board {}, topic {}, variant {}, degree {}, body {})", slot(0), slot(1), slot(2), slot(5), body)
    });
}

// --- sx01e_3: the media text writers (media.cpp): apology, backing request, criticism reaction, FA complaint ---

/// Set by a media text copy where the original hands the Text its frame buffer without writing a template into it (a
/// kind or variant with no case: the text is whatever the stack held). The copy writes an empty text there and
/// `compare_media_text_writer` accepts any text.
pub(crate) static MEDIA_TEXT_UNSET: AtomicBool = AtomicBool::new(false);

/// The media text a copy writes: its own buffer (the originals' frame buffers hold 0x400 to 0x4000 bytes) or, as some
/// originals do, the shared buffer `PRAISE_TEXT_BUFFER` (0xde1f64), and the Text.
pub(crate) struct MediaText {
    out: usize,
    shared: bool,
    text: [u8; 0x4000],
}

/// Writes a langlib template (`FN_LANGLIB_SPRINTF`) into a `MediaText`'s buffer.
macro_rules! media_text {
    ($t:expr, $tpl:expr $(, $a:expr)* $(,)?) => {
        story_lang!($t.buf(), $tpl $(, $a)*)
    };
}

impl MediaText {
    fn new(out: usize) -> Self {
        MediaText { out, shared: false, text: [0; 0x4000] }
    }
    /// A text formatted in the shared buffer 0xde1f64.
    fn shared(out: usize) -> Self {
        MediaText { out, shared: true, text: [0; 0x4000] }
    }
    fn buf(&mut self) -> usize {
        if self.shared { PRAISE_TEXT_BUFFER } else { self.text.as_mut_ptr() as usize }
    }
    /// The original copies its unwritten frame buffer: an empty text here (`MEDIA_TEXT_UNSET`).
    unsafe fn unset(&mut self) {
        MEDIA_TEXT_UNSET.store(true, Relaxed);
        write_u8(self.buf(), 0);
    }
    /// Puts the text into the Text (`exe::text_set_string`).
    unsafe fn set(&mut self) {
        let b = self.buf();
        exe::text_set_string(self.out, b as *const u8);
    }
    /// Links a text to a record (`exe::text_add_link`: 0x7d5 club, 0x7d7 person...).
    unsafe fn link(&self, text: usize, kind: u32, record: usize) {
        exe::text_add_link(self.out, text as *const u8, kind, record);
    }
    /// Links a club's short name to the club (0x7d5).
    unsafe fn link_club_short(&self, c: Club) {
        self.link(c.addr() + club::SHORT_NAME, 0x7d5, c.addr());
    }
}

/// A person named in a media text: his staff id and three name ids from the news slots, and the name written by
/// `exe::database_format_name_from_ids` (style 1 the full name, 5 the short one) into a buffer of the original's size.
pub(crate) struct NewsName {
    id: u32,
    names: [u32; 3],
    text: [u8; 0x190],
}

impl NewsName {
    /// The person of slots k (id) and k + 1..k + 3 (names), formatted with the buffer size and style.
    unsafe fn read(news: usize, k: u32, size: u32, style: u32) -> Self {
        let s = |i: u32| exe::newsitem_get_slot(news, k + i);
        Self::new(s(0), [s(1), s(2), s(3)], size, style)
    }
    unsafe fn new(id: u32, names: [u32; 3], size: u32, style: u32) -> Self {
        let mut n = NewsName { id, names, text: [0; 0x190] };
        exe::database_format_name_from_ids(names[0], names[1], names[2], n.text.as_mut_ptr(), size, style, id);
        n
    }
    fn ptr(&self) -> usize {
        self.text.as_ptr() as usize
    }
    /// The same person in another style (the original formats a second buffer from the same slots).
    unsafe fn restyled(&self, size: u32, style: u32) -> Self {
        Self::new(self.id, self.names, size, style)
    }
    /// The person still bears the names (`exe::database_staff_matches_names`).
    unsafe fn matches(&self) -> bool {
        exe::database_staff_matches_names(staff_at(self.id as i32 as isize), self.names[0], self.names[1], self.names[2], 0usize) != 0
    }
    /// Links the name to the person (0x7d7).
    unsafe fn link(&self, t: &MediaText) {
        t.link(self.ptr(), 0x7d7, staff_at(self.id as i32 as isize).addr());
    }
}

/// A club's long name and its gender byte (`club::NAME`, `.gender_name()`).
unsafe fn club_long_name(c: Club) -> (i32, usize) {
    (c.gender_name() as i32, c.addr() + club::NAME)
}

/// A club's short name and its gender byte (`club::SHORT_NAME`, `.short_gender_name()`).
unsafe fn club_short_name(c: Club) -> (i32, usize) {
    (c.short_gender_name() as i8 as i32, c.addr() + club::SHORT_NAME)
}

/// The comparer of the media text writers of sx01e: `compare_text_writer` (the original into `out`, the copy into a
/// local Text, the generator restored and checked), the text not compared when the copy left it unset
/// (`MEDIA_TEXT_UNSET`); the message names the writer, the part and the slot `kind_slot`.
pub(crate) unsafe fn compare_media_text_writer(what: &str, news: usize, body: u32, kind_slot: u32, out: usize, original: impl FnOnce(), rust: impl FnOnce(usize)) {
    MEDIA_TEXT_UNSET.store(false, Relaxed);
    let mut local = [0usize; 2];
    let lp = local.as_mut_ptr() as usize;
    let (_, _, same_rng, _, _) = crate::comparison::side_by_side(&crate::rng::STATE_REGIONS, original, || crate::rng::without_counting(|| rust(lp)));
    let (mo, mr) = (text_contents(out), text_contents(lp));
    exe::drop_text(local.as_mut_ptr());
    let unset = MEDIA_TEXT_UNSET.swap(false, Relaxed);
    let show = |t: &(Vec<u8>, Vec<(Vec<u8>, u32, u32)>)| {
        format!("{:?} {:x?}", String::from_utf8_lossy(&t.0), t.1.iter().map(|l| (String::from_utf8_lossy(&l.0).into_owned(), l.1, l.2)).collect::<Vec<_>>())
    };
    SCOREBOARD.record(same_rng && (unset || mo.0 == mr.0) && mo.1 == mr.1, || {
        format!("{}({}, slot {} = {}, unset {}): original {} rust {}", what, if body != 0 { "body" } else { "headline" }, kind_slot,
            exe::newsitem_get_slot(news, kind_slot) as i32, unset, show(&mo), show(&mr))
    });
}

/// Writes the body of news item 0xbdb, a player's apology (`write_player_apology_news_text`): slots 0..3 the player,
/// 4 the club, 5 the kind, 7 the variant; the player's full name (0x190, style 1). By kind: 0x25 he will fight for
/// his place; 0x78 sorry for his form, thanks for your defence; 0x11 his form fell short, your defence is
/// appreciated; 0, 2..5, 0xd, 0xe by variant (0 his form not up to the club's standards, with the club's long name; 1
/// a press report of his apology; 2 sorry, your criticism was fair; other an apology to the supporters); 1 embarrassed
/// about media quotes; 0x1e an apology to his team-mates; 0x20 an apology to the club's supporters over quotes, with
/// the club's short name; 6 his disciplinary record; 0x23 comments about you; 8 missing training; 0x13 his playing
/// position; 0xa petulance after a substitution; others (and kinds above 0x78) his unprofessional behaviour. The name
/// links to the player when the names match.
unsafe fn apology_body(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 1);
    let club = club_at(exe::newsitem_get_slot(news, 4) as i32 as isize);
    let kind = exe::newsitem_get_slot(news, 5);
    exe::newsitem_get_slot(news, 6);
    let variant = exe::newsitem_get_slot(news, 7) as i32;
    let p = player.ptr();
    covered!("sx01e_3 apology text body");
    match kind {
        0x25 => media_text!(t, 0xa18840, p), // "... is prepared to fight for his place in the team."
        0x78 => media_text!(t, 0xa1877c, p),
        0x11 => media_text!(t, 0xa18694, p),
        0 | 2..=5 | 0xd | 0xe => match variant {
            0 => {
                let (g, name) = club_long_name(club);
                media_text!(t, 0xa183c0, g, g, p, name); // "... not been up to the standards expected by {}<club>{} ..."
            }
            1 => media_text!(t, 0xa1848c, 0x64, p), // "A press report appeared today containing an apology by ..."
            2 => media_text!(t, 0xa18510, p),
            _ => media_text!(t, 0xa185d0, p), // "... has publicly apologised to club supporters ..."
        },
        1 => media_text!(t, 0xa18308, p),
        0x1e => media_text!(t, 0xa18228, p),
        0x20 => {
            let (g, name) = club_short_name(club);
            media_text!(t, 0xa18130, g, g, p, name); // "... publicly apologised to {}<club>{} supporters over quotes ..."
        }
        6 => media_text!(t, 0xa18078, p),
        0x23 => media_text!(t, 0xa17f8c, p),
        8 => media_text!(t, 0xa17f00, p),
        0x13 => media_text!(t, 0xa17e34, p),
        0xa => media_text!(t, 0xa17d98, p),
        _ => media_text!(t, 0xa17cd8, p), // "... letting the club down with his recent unprofessional behaviour ..."
    }
    t.set();
    if player.matches() {
        player.link(t);
    }
}

/// Writes the headline of news item 0xbdb: the player's short name (0x190, style 5); kind 0x25 "will fight for his
/// place", otherwise by the variant's parity "apologises" (odd) or "admits his mistake" (even); the name links to the
/// player when the names match.
unsafe fn apology_headline(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 5);
    let kind = exe::newsitem_get_slot(news, 5);
    let variant = exe::newsitem_get_slot(news, 7) as i32;
    covered!("sx01e_3 apology text headline");
    let tpl = if kind == 0x25 {
        0xa17c80 // "... indicates he will fight for his place in the team"
    } else if variant % 2 != 0 {
        0xa17c54 // "... apologises"
    } else {
        0xa17c20 // "... admits his mistake"
    };
    media_text!(t, tpl, player.ptr());
    t.set();
    if player.matches() {
        player.link(t);
    }
}

/// Writes the headline or body of news item 0xbdb, in which a player apologises for an outburst, his form, media
/// quotes or his behaviour (`apology_body`, `apology_headline`).
/// Original: `Media::write_player_apology_news_text` (0x72bd50, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_player_apology_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    if body != 0 {
        apology_body(news, &mut t);
    } else {
        apology_headline(news, &mut t);
    }
}

/// Comparer for `write_player_apology_news_text` (`compare_media_text_writer`, the kind in slot 5).
pub(crate) unsafe extern "thiscall" fn compare_write_player_apology_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_APOLOGY_NEWS_TEXT);
    compare_media_text_writer("write_player_apology_news_text", news, body, 5, out, || o(this, news, body, out), |t| write_player_apology_news_text(this, news, body, t));
}

/// Writes the body of news item 0xbcf, a player or his agent asking you for support against the media: slots 0..3 the
/// player (full name, 0x190, style 1), 4 the club, 5 the kind, 6 the media topic, 7 your reply, 8 the case, 9 the
/// "no longer needed" mark. Kind 2 is the player himself: case 3 the end of his career at the club; topic 2 he wants
/// public support; topic 3 misquoted (reply 2), upset at your answer to his honesty (reply 4) or doubts about his
/// future; other topics a training ground argument. Otherwise his agent: case 3 his player talks to other clubs (with
/// the mark) or wants your help to leave the club (short name); topic 2 or 3 more support (3: misquoted); reply 4 a
/// fax to accept the player's assessment or he moves on; reply 0 disbelief at your attack; others more support or he
/// moves on. The name links to the player when the names match.
unsafe fn backing_request_body(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 1);
    let club = club_at(exe::newsitem_get_slot(news, 4) as i32 as isize);
    let s = |k: u32| exe::newsitem_get_slot(news, k) as i32;
    let (kind, topic, reply, case, unwanted) = (s(5), s(6), s(7), s(8), s(9));
    let p = player.ptr();
    if kind == 2 {
        covered!("sx01e_3 backing request text from the player");
        if case == 3 {
            media_text!(t, 0xa3879c, p); // "... very disappointed by your public announcement of the end of his career ..."
        } else if topic == 2 {
            media_text!(t, 0xa386f0, 0x64, p);
        } else if topic == 3 {
            match reply {
                2 => media_text!(t, 0xa385d0, p), // "... upset that he has been misquoted by the media ..."
                4 => media_text!(t, 0xa384fc, p), // "... upset at your response to his honesty to the press ..."
                _ => media_text!(t, 0xa38408, p), // "... the media are casting doubts on his future at the club ..."
            }
        } else {
            media_text!(t, 0xa3834c, p); // "In a training ground argument ..."
        }
    } else {
        covered!("sx01e_3 backing request text from the agent");
        if case == 3 {
            let (g, name) = club_short_name(club);
            let tpl = if unwanted != 0 { 0xa38d18 } else { 0xa38c2c }; // "... talking to other clubs" / "... facilitate his player's move"
            media_text!(t, tpl, 0x64, g, g, p, name);
        } else if topic == 2 {
            media_text!(t, 0xa38ba4, 0x64, p);
        } else if topic == 3 {
            media_text!(t, 0xa38ad0, 0x64, p);
        } else if reply == 4 {
            media_text!(t, 0xa38a04, 0x64, p); // "... informed you in a fax ..."
        } else if reply == 0 {
            media_text!(t, 0xa38928, 0x64, p); // "... expressed disbelief at your vicious attack on him ..."
        } else {
            media_text!(t, 0xa3882c, 0x64, p, p);
        }
    }
    t.set();
    if player.matches() {
        player.link(t);
    }
}

/// Writes the headline of news item 0xbcf (the player's short name, 0x190, style 5): kind 2 "requests backing"
/// (topic 2), "responds to criticism" (reply 4) or "demands support"; otherwise the agent's "request", "responds to
/// criticism" or "Agent demands support"; the name links to the player when the names match.
unsafe fn backing_request_headline(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 5);
    let s = |k: u32| exe::newsitem_get_slot(news, k) as i32;
    let (kind, topic, reply) = (s(5), s(6), s(7));
    let p = player.ptr();
    match (kind == 2, topic == 2, reply == 4) {
        (true, true, _) => media_text!(t, 0xa38264, p), // "... requests backing"
        (true, false, true) => media_text!(t, 0xa3822c, p), // "... responds to criticism"
        (true, false, false) => media_text!(t, 0xa381f8, p), // "... demands support"
        (false, true, _) => media_text!(t, 0xa38318, 0x64, p), // "...{} agent request"
        (false, false, true) => media_text!(t, 0xa382d8, 0x64, p), // "...{} agent responds to criticism"
        (false, false, false) => media_text!(t, 0xa38298, 0x64, p), // "Agent demands support for ..."
    }
    t.set();
    if player.matches() {
        player.link(t);
    }
}

/// Writes the headline or body of news item 0xbcf, where a player or his agent asks the manager for support against
/// the media (`backing_request_body`, `backing_request_headline`).
/// Original: `Media::write_player_backing_request_news_text` (0x7435a0, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_player_backing_request_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    if body != 0 {
        backing_request_body(news, &mut t);
    } else {
        backing_request_headline(news, &mut t);
    }
}

/// Comparer for `write_player_backing_request_news_text` (`compare_media_text_writer`, the topic in slot 6).
pub(crate) unsafe extern "thiscall" fn compare_write_player_backing_request_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_BACKING_REQUEST_NEWS_TEXT);
    compare_media_text_writer("write_player_backing_request_news_text", news, body, 6, out, || o(this, news, body, out), |t| write_player_backing_request_news_text(this, news, body, t));
}

/// Writes the body of news item 0xbdc, a player answering his manager's criticism or the media attention: slots 0..3
/// the player (full and short names, 0x78), 4 the club (short name), 5 the case, 6 the variant, 9..12 the manager
/// (full and short names, 0x78). Case 0: variant 2 he acknowledged the criticism, otherwise he is unperturbed; case 1:
/// variant 1 or 3 unaffected (a player of his ability), 2 he is too important for the manager to act; case 2 (and any
/// case above 4): variant 1 or 3 unruffled (the fans will back him), 2 unconcerned (a loyal servant); case 3 he
/// dismissed the criticism (the manager will not keep his job), 4 likewise (he will outlast the manager). Cases 1 and
/// 2 with another variant leave the text unwritten (the original copies its uninitialised buffer, `MEDIA_TEXT_UNSET`).
/// Links: the player's two names and the manager's two names when the names match, the club's short name.
unsafe fn criticism_reaction_body(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x78, 1);
    let player_short = player.restyled(0x78, 5);
    let club = club_at(exe::newsitem_get_slot(news, 4) as i32 as isize);
    let case = exe::newsitem_get_slot(news, 5);
    let variant = exe::newsitem_get_slot(news, 6) as i32;
    exe::newsitem_get_slot(news, 7);
    let manager = NewsName::read(news, 9, 0x78, 1);
    let manager_short = manager.restyled(0x78, 5);
    let (g, name) = club_short_name(club);
    let (p, m, ms) = (player.ptr(), manager.ptr(), manager_short.ptr());
    covered!("sx01e_3 criticism reaction text body");
    match case {
        0 if variant == 2 => media_text!(t, 0xa392a0, g, g, 0x64, name, p, m, ms), // "... has acknowledged manager ...{s} criticism"
        0 => media_text!(t, 0xa393a4, g, g, name, p), // "... appears to be unperturbed by the media attention ..."
        3 => media_text!(t, 0xa395d8, g, g, 0x64, name, p, m, ms), // "... doesn't expect ... to keep his job ..."
        4 => media_text!(t, 0xa39498, g, g, 0x64, name, p, m, ms), // "... is likely to leave the club before he does."
        1 => match variant {
            1 | 3 => media_text!(t, 0xa39064, g, g, name, p), // "... a player of his own ability is not easily distracted ..."
            2 => media_text!(t, 0xa39158, g, g, 0x64, name, p, m, ms), // "... so important to the club ..."
            _ => t.unset(),
        },
        _ => match variant {
            1 | 3 => media_text!(t, 0xa38e40, g, g, name, p), // "... the fans will back him through any difficulties ..."
            2 => media_text!(t, 0xa38f40, g, g, 0x64, name, p, m), // "... a loyal servant of the club ..."
            _ => t.unset(),
        },
    }
    t.set();
    if player.matches() {
        player.link(t);
        player_short.link(t);
    }
    if manager.matches() {
        manager.link(t);
        manager_short.link(t);
    }
    t.link_club_short(club);
}

/// Writes the headline of news item 0xbdc (the player's short name, 0x190, style 5): "questions boss" with slot 7 set
/// and case 3 or 4, otherwise "quoted in media"; the name links to the player when the names match.
unsafe fn criticism_reaction_headline(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 5);
    let case = exe::newsitem_get_slot(news, 5);
    let reply = exe::newsitem_get_slot(news, 7);
    let tpl = if reply != 0 && (case == 3 || case == 4) { 0xa38e10 } else { 0xa38ddc }; // "... questions boss" / "... quoted in media"
    media_text!(t, tpl, player.ptr());
    t.set();
    if player.matches() {
        player.link(t);
    }
}

/// Writes the headline or body of news item 0xbdc, where a player answers his manager's criticism or the media
/// attention he receives (`criticism_reaction_body`, `criticism_reaction_headline`).
/// Original: `Media::write_player_criticism_reaction_news_text` (0x743d30, media.cpp, thiscall, ret 0xc). Defect of
/// the original: cases 1 and 2 (and any case above 4) with a variant other than 1, 2 or 3 copy the uninitialised text
/// buffer into the Text.
pub(crate) unsafe extern "thiscall" fn write_player_criticism_reaction_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    if body != 0 {
        criticism_reaction_body(news, &mut t);
    } else {
        criticism_reaction_headline(news, &mut t);
    }
}

/// Comparer for `write_player_criticism_reaction_news_text` (`compare_media_text_writer`, the case in slot 5).
pub(crate) unsafe extern "thiscall" fn compare_write_player_criticism_reaction_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_CRITICISM_REACTION_NEWS_TEXT);
    compare_media_text_writer("write_player_criticism_reaction_news_text", news, body, 5, out, || o(this, news, body, out), |t| write_player_criticism_reaction_news_text(this, news, body, t));
}

/// Writes the body of news item (6, 0x178e), a manager complaining to the FA: slots 0 the club (long and short names),
/// 1..4 the manager (full and short names, 0x190), 5 the case, 6..9 the player (full name), 10 the games of his ban
/// (-1 for a ban in days), 11 the days, 12 a nation (its adjective, `exe::nation_get_nationality_adjective`, fetched
/// and not used), 13 the matches of the touchline ban. Case 0 the manager stood by the player; 1 cap in hand to the
/// FA for the removal of his ban (games or days); 2 outspoken against the refereeing; 3 a refereeing conspiracy; 4 the
/// FA losing patience; 5 the FA fined the club 25000 (`exe::cash_get_display_amount`, `exe::cash_format_money`) and a
/// touchline ban; above 5 the text is unwritten (`MEDIA_TEXT_UNSET`). Links: the club's short and long names, the
/// player and the manager when the names match.
unsafe fn fa_complaint_body(news: usize, t: &mut MediaText, club: Club) {
    let manager = NewsName::read(news, 1, 0x190, 1);
    let manager_short = manager.restyled(0x190, 5);
    let player = NewsName::read(news, 6, 0x190, 1);
    let s = |k: u32| exe::newsitem_get_slot(news, k) as i32;
    let (case, games, days, matches) = (s(5), s(10), s(11), s(13));
    let (lg, long) = club_long_name(club);
    let (sg, short) = club_short_name(club);
    let (m, ms, p) = (manager.ptr(), manager_short.ptr(), player.ptr());
    covered!("sx01e_3 FA complaint text body");
    match case {
        0 => media_text!(t, 0xa56984, lg, lg, long, m, p, ms), // "... stood by ... today."
        1 if games != -1 => media_text!(t, 0xa567e8, lg, lg, 0x64, games, sg, sg, games, long, m, p, games, short, p, games),
        1 => media_text!(t, 0xa5665c, lg, lg, 0x64, sg, sg, long, m, p, days, short, p, days), // "... day ban."
        2 => media_text!(t, 0xa564c4, lg, lg, sg, sg, long, m, ms, short), // "Outspoken ... manager ..."
        3 => media_text!(t, 0xa56360, lg, lg, long, m, ms), // "... a refereeing conspiracy against his side."
        4 => media_text!(t, 0xa561e0, lg, lg, long, m, ms), // "Sources at the FA have said that they are losing patience ..."
        5 => {
            let fine: u32 = 0x61a8;
            let amount = exe::cash_get_display_amount(&fine, 6);
            let mut money = [0u8; 0x1f4];
            exe::cash_format_money(money.as_mut_ptr() as usize, 0x1f4, amount, 6);
            media_text!(t, 0xa56064, lg, lg, 0x64, matches, long, money.as_ptr(), m, ms, matches); // "The Football Association have fined ..."
        }
        _ => t.unset(),
    }
    t.set();
    t.link_club_short(club);
    t.link(long, 0x7d5, club.addr());
    if player.matches() {
        player.link(t);
    }
    if manager.matches() {
        manager.link(t);
    }
}

/// Writes the headline of news item (6, 0x178e) (the manager's and the player's short names, 0x190, style 5): 0 the
/// manager defends the player, 1 clutches at straws, 2 criticises refereeing, 3 attacks a referee conspiracy, 4 the FA
/// losing patience, 5 the FA fine the club (short name) over his outburst; above 5 unwritten (`MEDIA_TEXT_UNSET`).
/// Links: the manager when the names match, the club's short name.
unsafe fn fa_complaint_headline(news: usize, t: &mut MediaText, club: Club) {
    let manager = NewsName::read(news, 1, 0x190, 5);
    let player = NewsName::read(news, 6, 0x190, 5);
    let case = exe::newsitem_get_slot(news, 5);
    let m = manager.ptr();
    match case {
        0 => media_text!(t, 0xa56018, m, player.ptr()), // "... defends ..."
        1 => media_text!(t, 0xa55fe0, m), // "... clutches at straws"
        2 => media_text!(t, 0xa55f98, m), // "... criticises poor refereeing standards"
        3 => media_text!(t, 0xa55f58, m), // "... attacks referee conspiracy"
        4 => media_text!(t, 0xa55f0c, m), // "FA rumoured to be losing patience with ..."
        5 => {
            let (g, short) = club_short_name(club);
            media_text!(t, 0xa55eac, g, g, 0x64, short, m); // "FA fine {}<club>{} over ...{s} outburst"
        }
        _ => t.unset(),
    }
    t.set();
    if manager.matches() {
        manager.link(t);
    }
    t.link_club_short(club);
}

/// Writes the headline or body of news item (6, 0x178e), where a manager defends a player, attacks referees or annoys
/// the FA (`fa_complaint_body`, `fa_complaint_headline`). Before either, the nationality adjective of the nation in
/// slot 12 (-1 none) is written into a buffer that no template uses.
/// Original: `Media::write_manager_fa_complaint_news_text` (0x758fe0, media.cpp, thiscall, ret 0xc). Defect of the
/// original: a case above 5 copies the uninitialised text buffer into the Text.
pub(crate) unsafe extern "thiscall" fn write_manager_fa_complaint_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    let club = club_at(exe::newsitem_get_slot(news, 0) as i32 as isize);
    let nation = exe::newsitem_get_slot(news, 12) as i32;
    let mut adjective = [0u8; 0x78];
    if nation != -1 {
        let n = read_usize(G_NATION_TABLE).wrapping_add((nation as usize).wrapping_mul(nation::SIZE));
        exe::nation_get_nationality_adjective(n, adjective.as_mut_ptr() as usize, 0x78, 9);
    }
    if body != 0 {
        fa_complaint_body(news, &mut t, club);
    } else {
        fa_complaint_headline(news, &mut t, club);
    }
}

/// Comparer for `write_manager_fa_complaint_news_text` (`compare_media_text_writer`, the case in slot 5).
pub(crate) unsafe extern "thiscall" fn compare_write_manager_fa_complaint_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_MANAGER_FA_COMPLAINT_NEWS_TEXT);
    compare_media_text_writer("write_manager_fa_complaint_news_text", news, body, 5, out, || o(this, news, body, out), |t| write_manager_fa_complaint_news_text(this, news, body, t));
}

// --- sx01e_4: the media text writers (media.cpp): obscene gesture, sale unrest, sending off ---

/// The match of a media story, as `exe::read_match_record_from_news` reads it from the news slots (0x1f bytes, after
/// `exe::date_date_54a110`): +0 and +2 the date, +8 the competition index, +0x11 the first club's id, +0x15 the other
/// club's id, +0x19 and +0x1a the goals, +0x1b the match statistics index.
pub(crate) struct NewsMatch {
    record: [u8; 0x20],
}

impl NewsMatch {
    /// Reads the record from slot `k` on; `k` is left on the slot after it.
    unsafe fn read(news: usize, k: &mut u8) -> Self {
        let mut m = NewsMatch { record: [0; 0x20] };
        exe::date_date_54a110(m.record.as_mut_ptr() as usize);
        exe::read_match_record_from_news(news, k, m.record.as_mut_ptr());
        m
    }
    fn dword(&self, at: usize) -> i32 {
        i32::from_le_bytes([self.record[at], self.record[at + 1], self.record[at + 2], self.record[at + 3]])
    }
    fn goals(&self) -> (i8, i8) {
        (self.record[0x19] as i8, self.record[0x1a] as i8)
    }
    unsafe fn competition(&self) -> usize {
        read_usize(G_CLUB_COMP_TABLE).wrapping_add((self.dword(8) as usize).wrapping_mul(0x6b)) // the 0x6b-byte competition records
    }
    unsafe fn other_club(&self) -> Club {
        club_at(self.dword(0x15) as isize)
    }
    /// Links the score text to the match (0x7d3, the statistics index) when `Match_Stats::fixture_entry_matches` finds
    /// it.
    unsafe fn link_score(&self, t: &MediaText, score: usize) {
        if exe::match_stats_fixture_entry_matches(read_usize(G_MATCH_STATS), self.dword(0x1b), self.dword(0x11), self.dword(0x15), self.dword(0), self.dword(2)) != 0 {
            t.link(score, 0x7d3, self.dword(0x1b) as u32 as usize);
        }
    }
}

/// The penalty shoot-out sentence appended to a drawn match (`story_strcat` into the text): slot value 1 the club won
/// after a penalty shoot-out, 2 lost on penalties, 3 won after a shoot-out, 4 lost on a shoot-out (with the club's
/// short name); other values nothing.
unsafe fn append_shootout(t: &mut MediaText, result: u32, club: Club) {
    let tpl = match result {
        1 => 0xa21e0c,
        2 => 0xa21684,
        3 => 0xa21dc0,
        4 => 0xa21d74,
        _ => return,
    };
    covered!("sx01e_4 shoot-out sentence");
    let (g, short) = club_short_name(club);
    let mut line = [0u8; 0x200];
    story_lang!(line.as_mut_ptr(), tpl, g, g, short);
    story_strcat(t.buf(), line.as_ptr() as usize);
}

/// Writes the body of news item 0xbcb, a player filmed making obscene gestures to the fans (into the shared buffer
/// 0xde1f64): slots 0..3 the player (full and short names, 0x190), 4 his club, 5 the form of the story, the match
/// record from slot 6 and the shoot-out after it. The score is "%d-%d" with the higher goals first. With slot 5 set:
/// "During {club}'s {score} {competition} draw / win / defeat against {opponent}, {player} incited fury ..."; without
/// it "{player} has been captured on camera making obscene gestures to {opponent} fans during ..."; a draw gets the
/// shoot-out sentence (`append_shootout`). Links: the club's long and short names, the opponent's, the competition
/// (0x7d0), the score (`NewsMatch::link_score`) and the player's two names when they match.
unsafe fn obscene_gesture_body(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 1);
    let club = club_at(exe::newsitem_get_slot(news, 4) as i32 as isize);
    let filmed_at_match = exe::newsitem_get_slot(news, 5) != 0;
    let mut k: u8 = 6;
    let m = NewsMatch::read(news, &mut k);
    let shootout = exe::newsitem_get_slot(news, k as u32);
    let short = player.restyled(0x190, 5);
    let (g1, g2) = m.goals();
    let mut score = [0u8; 0x20];
    story_crt!(score.as_mut_ptr(), 0x98c114, g1.max(g2) as i32, g1.min(g2) as i32); // "%d-%d"
    let comp = m.competition();
    let other = m.other_club();
    let (pg, own) = club_short_name(club);
    let (og, other_long) = club_long_name(other);
    let cg = read_i8(comp + competition::SHORT_GENDER_NAME) as i32;
    let comp_short = comp + competition::SHORT_NAME;
    let (full, sc) = (player.ptr(), score.as_ptr() as usize);
    if filmed_at_match {
        covered!("sx01e_4 obscene gesture text during the match");
        let tpl = if g1 == g2 { 0xa55d48 } else if g1 > g2 { 0xa55be4 } else { 0xa55a7c }; // draw / win / defeat
        media_text!(t, tpl, pg, pg, cg, cg, og, og, own, sc, comp_short, other_long, full, short.ptr());
    } else if g1 == g2 {
        media_text!(t, 0xa55924, 0x64, pg, pg, og, og, cg, cg, own, full, other_long, sc, comp_short);
    } else {
        let tpl = if g1 > g2 { 0xa557cc } else { 0xa55674 }; // win / defeat
        media_text!(t, tpl, 0x64, 0x64, og, og, pg, pg, 0x64, cg, cg, full, other_long, own, sc, comp_short);
    }
    if g1 == g2 {
        append_shootout(t, shootout, club);
    }
    t.set();
    t.link(club.addr() + club::NAME, 0x7d5, club.addr());
    t.link_club_short(club);
    t.link(other_long, 0x7d5, other.addr());
    t.link_club_short(other);
    t.link(comp_short, 0x7d0, comp);
    m.link_score(t, sc);
    if player.matches() {
        player.link(t);
        short.link(t);
    }
}

/// Writes the headline of news item 0xbcb (into 0xde1f64): the player's short name (0x190, style 5); "caught on camera"
/// when (slot 5 + 1) × his id mod 7 is above 3, otherwise "banned for gesture"; the name links to him with type
/// 0x7da when the names match.
unsafe fn obscene_gesture_headline(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 5);
    let form = exe::newsitem_get_slot(news, 5) as i32;
    let tpl = if form.wrapping_add(1).wrapping_mul(player.id as i32) % 7 > 3 { 0xa55640 } else { 0xa55608 };
    media_text!(t, tpl, 0x64, player.ptr());
    t.set();
    if player.matches() {
        t.link(player.ptr(), 0x7da, staff_at(player.id as i32 as isize).addr());
    }
}

/// Writes the headline or body of news item 0xbcb, about a player filmed making obscene gestures to the fans, with the
/// score and any shoot-out (`obscene_gesture_body`, `obscene_gesture_headline`). Both go through the shared buffer
/// 0xde1f64, as the original.
/// Original: `Media::write_obscene_gesture_news_text` (0x7572a0, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_obscene_gesture_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::shared(out);
    if body != 0 {
        obscene_gesture_body(news, &mut t);
    } else {
        obscene_gesture_headline(news, &mut t);
    }
}

/// Comparer for `write_obscene_gesture_news_text` (`compare_media_text_writer`, the form in slot 5).
pub(crate) unsafe extern "thiscall" fn compare_write_obscene_gesture_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_OBSCENE_GESTURE_NEWS_TEXT);
    compare_media_text_writer("write_obscene_gesture_news_text", news, body, 5, out, || o(this, news, body, out), |t| write_obscene_gesture_news_text(this, news, body, t));
}

/// The media outlet of a story about `club` (its index, -1 none), written into `out` as the originals do before
/// choosing the text: with the club, the outlet type, the pundit, the club's nation and the human manager on screen at
/// home (his club job's nation, or his own nation without one, is the club's), the pundit's name
/// (`exe::punditlist_get_pundit_name`); otherwise by type the national or local newspaper, radio station, the
/// magazine, the sports paper or the website, plain at home or "{nationality} ..." abroad
/// (`exe::nation_get_nationality_adjective`). The gender byte: the pundit's, or 1 for the magazine in language 8.
unsafe fn media_story_outlet(club: Club, club_index: i32, outlet: i32, pundit: i32, out: &mut [u8; 0x78]) -> u8 {
    let human = Staff(read_usize(G_SCREEN_RECORDS_MANAGER.wrapping_add((read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300))));
    let nation = read_usize(club.addr() + club::NATION);
    let home = !human.is_null() && if !human.club_job().is_null() { human.club_job().nation().addr() == nation } else { nation == human.nation().addr() };
    if club_index != -1 && outlet != -1 && pundit != -1 && nation != 0 && home {
        let mut gender = 0u8;
        exe::punditlist_get_pundit_name(read_usize(G_PUNDIT_LIST), outlet as u32, pundit as u32, out.as_mut_ptr() as usize, &mut gender);
        return gender;
    }
    let (plain, form, abroad) = match outlet.wrapping_sub(1) {
        0 => (0xa242cc, 0x16, 0xa24294), // national newspaper
        1 => (0xa24284, 0x17, 0xa24250), // local newspaper
        2 => (0xa24238, 0x18, 0xa24208), // national radio station
        3 => (0xa241f4, 0x18, 0xa241bc), // local radio station
        4 => (0xa241b0, 0x19, 0xa24184), // magazine
        5 => (0xa24174, 0x1a, 0xa24144), // sports paper
        _ => (0xa2413c, 0x1a, 0xa24110), // website
    };
    if home {
        story_lang!(out.as_mut_ptr(), plain);
    } else {
        let mut adjective = [0u8; 0x78];
        exe::nation_get_nationality_adjective(nation, adjective.as_mut_ptr() as usize, 0x78, form);
        story_lang!(out.as_mut_ptr(), abroad, 0x64, adjective.as_ptr());
    }
    if outlet.wrapping_sub(1) == 4 { (exe::langlib_get_language() == 8) as u8 } else { 0 }
}

/// The people and clubs of news item 0xbe4 (a player unhappy at a team mate's sale): slots 0..3 the manager, 4..7 the
/// player, 8..11 the sold player (all full and short names, 0x190), 12 the selling club, 13 the buying club, 14 the
/// case, 15 the outlet type, 16 the pundit, 17 the form (2 the story, otherwise the tea lady).
struct SaleUnrest {
    manager: NewsName,
    manager_short: NewsName,
    player: NewsName,
    player_short: NewsName,
    sold: NewsName,
    sold_short: NewsName,
    seller: Club,
    buyer: Club,
    case: i32,
    story: bool,
}

/// Reads news item 0xbe4 and writes its outlet (`media_story_outlet`, which no template uses).
unsafe fn sale_unrest_read(news: usize) -> SaleUnrest {
    let s = |k: u32| exe::newsitem_get_slot(news, k) as i32;
    let player = NewsName::read(news, 4, 0x190, 1);
    let player_short = player.restyled(0x190, 5);
    let manager = NewsName::read(news, 0, 0x190, 1);
    let manager_short = manager.restyled(0x190, 5);
    let sold = NewsName::read(news, 8, 0x190, 1);
    let sold_short = sold.restyled(0x190, 5);
    let seller = club_at(s(12) as isize);
    let mut outlet = [0u8; 0x78];
    media_story_outlet(seller, s(12), s(15), s(16), &mut outlet);
    SaleUnrest { manager, manager_short, player, player_short, sold, sold_short, seller, buyer: club_at(s(13) as isize), case: s(14), story: s(17) == 2 }
}

/// Writes the body of news item 0xbe4: without the story form the tea lady's line ("Mary the tea-lady was upset by
/// the sale of Roy Keane ..."); otherwise by case: 0 several players declined to comment, 1 the manager's decision
/// sparked rumours of discontent, 2 the buyer's acquisition prompted the player to speak out against the manager,
/// other the player is unhappy that his former colleague was transferred. Links: the seller's and buyer's short and
/// long names and the player's two names when they match.
unsafe fn sale_unrest_body(u: &SaleUnrest, t: &mut MediaText) {
    let (sl, seller_long) = club_long_name(u.seller);
    let (ss, seller_short) = club_short_name(u.seller);
    let (bl, buyer_long) = club_long_name(u.buyer);
    let (bs, buyer_short) = club_short_name(u.buyer);
    if !u.story {
        covered!("sx01e_4 sale unrest text tea lady");
        story_crt!(t.buf(), 0xa5a304); // "Mary the tea-lady was upset by the sale of Roy Keane ..."
    } else {
        covered!("sx01e_4 sale unrest text body");
        match u.case {
            0 => media_text!(t, 0xa59e14, sl, sl, 0x64, bs, bs, seller_long, u.sold.ptr(), buyer_short), // "Several ... players have declined to comment ..."
            1 => media_text!(t, 0xa59f70, bl, bl, ss, ss, 0x64, u.manager.ptr(), u.sold.ptr(), buyer_long, seller_short), // "Manager ...{s} decision ..."
            2 => media_text!(t, 0xa5a080, bl, bl, ss, ss, 0x64, buyer_long, seller_short, u.sold.ptr(), u.player.ptr(), u.manager_short.ptr()),
            _ => media_text!(t, 0xa5a1ec, sl, sl, 0x64, 0x64, bs, bs, seller_long, u.player.ptr(), u.sold.ptr(), buyer_short), // "Worried ... star ..."
        }
    }
    t.set();
    t.link_club_short(u.seller);
    t.link(seller_long, 0x7d5, u.seller.addr());
    t.link_club_short(u.buyer);
    t.link(buyer_long, 0x7d5, u.buyer.addr());
    if u.player.matches() {
        u.player.link(t);
        u.player_short.link(t);
    }
}

/// Writes the headline of news item 0xbe4 (the player's name formatted again in style 5): without the story form "Mary
/// the tea lady celebrates victory"; cases 0 and 1 "{sold player} sale causes unrest", others "{player} worried by sale
/// of {sold player}". Links: the player's and the sold player's short names when they match.
unsafe fn sale_unrest_headline(news: usize, u: &SaleUnrest, t: &mut MediaText) {
    NewsName::read(news, 4, 0x190, 5);
    if !u.story {
        story_crt!(t.buf(), 0xa593a4); // "Mary the tea lady celebrates victory"
    } else if (0..=1).contains(&u.case) {
        media_text!(t, 0xa59dd4, u.sold_short.ptr());
    } else {
        media_text!(t, 0xa59d70, u.player_short.ptr(), u.sold_short.ptr());
    }
    t.set();
    if u.player.matches() {
        u.player_short.link(t);
    }
    if u.sold.matches() {
        u.sold_short.link(t);
    }
}

/// Writes the headline or body of news item 0xbe4, where a player is unhappy at a team mate's sale
/// (`sale_unrest_read`, `sale_unrest_body`, `sale_unrest_headline`).
/// Original: `media_write_sale_unrest_news_text` (0x75d210, media.cpp, thiscall, ret 0xc). The outlet it writes
/// first (the "named media outlet" of the map) is used by no template.
pub(crate) unsafe extern "thiscall" fn media_write_sale_unrest_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    let u = sale_unrest_read(news);
    if body != 0 {
        sale_unrest_body(&u, &mut t);
    } else {
        sale_unrest_headline(news, &u, &mut t);
    }
}

/// Comparer for `media_write_sale_unrest_news_text` (`compare_media_text_writer`, the case in slot 14).
pub(crate) unsafe extern "thiscall" fn compare_media_write_sale_unrest_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_MEDIA_WRITE_SALE_UNREST_NEWS_TEXT);
    compare_media_text_writer("media_write_sale_unrest_news_text", news, body, 14, out, || o(this, news, body, out), |t| media_write_sale_unrest_news_text(this, news, body, t));
}

/// The story paragraph of news item 0xbe6 (a sending off), into `story`: slot 8 picks the form (set: "{player}" with
/// the clubs, the score, the opponent and his red cards in slot 11; clear: with the ordinal of slot 11
/// (`exe::utils_format_ordinal`), the other club's manager and his own), the result picks the text (0 draw, 1 win,
/// other defeat). The result and the score come from the match record: when the player's club is the record's first
/// club, a win is 1 and "g1-g2", a draw 0, a defeat 0xff and "g2-g1"; when it is the second club, its win is 1 with
/// "g1-g2", a draw 0 and its defeat also 0 with "g2-g1" (a defect of the original: a defeat away reads as a draw).
unsafe fn sent_off_story(news: usize, story: &mut [u8; 0x1400], names: &SentOffNames, own: Club, other: Club, m: &NewsMatch) {
    let red_cards = exe::newsitem_get_slot(news, 11) as i32;
    let mut ordinal = [0u8; 0x80];
    praise_strcpy(ordinal.as_mut_ptr() as usize, exe::utils_format_ordinal(red_cards, -1));
    let (g1, g2) = m.goals();
    let first = m.dword(0x11) == read_i32(own.addr());
    let (result, high, low): (u8, i8, i8) = if first {
        if g1 > g2 { (1, g1, g2) } else if g1 == g2 { (0, g1, g2) } else { (0xff, g2, g1) }
    } else if g1 > g2 {
        (0, g2, g1)
    } else if g1 == g2 {
        (0, g1, g2)
    } else {
        (1, g1, g2)
    };
    let mut score = [0u8; 0x20];
    story_lang!(score.as_mut_ptr(), 0x9c116c, high as i32, low as i32); // "<%d - goals 1>-<%d - goals 2>"
    let (og, own_long) = club_long_name(own);
    let (tg, other_long) = club_long_name(other);
    let (sc, full) = (score.as_ptr() as usize, names.player.ptr());
    let s = story.as_mut_ptr();
    if exe::newsitem_get_slot(news, 8) != 0 {
        let tpl = match result { 0 => 0xa576a0, 1 => 0xa57504, _ => 0xa5736c };
        story_lang!(s, tpl, 0x64, og, og, tg, tg, full, own_long, sc, other_long, names.player_short.ptr(), red_cards);
    } else {
        let tpl = match result { 0 => 0xa5719c, 1 => 0xa56fcc, _ => 0xa56dfc };
        story_lang!(s, tpl, og, og, tg, tg, full, ordinal.as_ptr(), own_long, sc, other_long, names.other_manager.ptr(), names.manager.ptr());
    }
}

/// The names of news item 0xbe6 (0x190 each): slots 0..3 the player (full and short), 4..7 the other player (full),
/// 12..15 the player's club manager (short), 16..19 the other club's manager (short).
struct SentOffNames {
    player: NewsName,
    player_short: NewsName,
    other_player: NewsName,
    manager: NewsName,
    other_manager: NewsName,
}

/// The reply paragraph of news item 0xbe6 (slot 20, the response), into `reply`. When the player himself is the human
/// manager on screen (the original compares the player, not his manager: a defect, the second person is never used
/// otherwise): 1 and 2 two answers in the second person, 3 "You have chosen to ignore this story"; otherwise the
/// manager's comment for 1 and 2, or 3 his club's short name and the manager. Another response leaves the reply
/// unwritten (`MEDIA_TEXT_UNSET`). False without a response (slot 20 = 0).
unsafe fn sent_off_reply(news: usize, reply: &mut [u8; 0x1400], names: &SentOffNames, own: Club) -> bool {
    let response = exe::newsitem_get_slot(news, 20) as i32;
    if response == 0 {
        return false;
    }
    let human = read_usize(G_SCREEN_RECORDS_MANAGER.wrapping_add((read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300)));
    let r = reply.as_mut_ptr();
    let (full, manager) = (names.player.ptr(), names.manager.ptr());
    if staff_at(names.player.id as i32 as isize).addr() == human {
        covered!("sx01e_4 sending off text your reply");
        match response {
            1 => story_lang!(r, 0xa56cf8, 0x64, full),
            2 => story_lang!(r, 0xa56d68, 0x64, full),
            3 => story_lang!(r, 0xa56dd4), // "You have chosen to ignore this story"
            _ => MEDIA_TEXT_UNSET.store(true, Relaxed),
        }
    } else {
        match response {
            1 => story_lang!(r, 0xa56b14, 0x64, 0x64, manager, full),
            2 => story_lang!(r, 0xa56bb8, 0x64, 0x64, manager, full),
            3 => {
                let (g, short) = (own.gender_name() as i32, own.addr() + club::SHORT_NAME);
                story_lang!(r, 0xa56c58, g, g, short, manager);
            }
            _ => MEDIA_TEXT_UNSET.store(true, Relaxed),
        }
    }
    true
}

/// Writes the body of news item 0xbe6: slots 0..19 the people, 8 the form, 9 the player's club, 10 the other club, 11
/// his red cards, 20 the response, the match record from 21. The story (`sent_off_story`) and, with a response, the
/// reply (`sent_off_reply`) joined by "%s\n\n%s". Links: the other club's short and long names, the player's club's,
/// the player's two names, his club manager, the other player and the other manager, each when the names match.
unsafe fn sent_off_body(news: usize, t: &mut MediaText) {
    let names = SentOffNames {
        player: NewsName::read(news, 0, 0x190, 1),
        player_short: NewsName::read(news, 0, 0x190, 5),
        other_player: NewsName::read(news, 4, 0x190, 1),
        manager: NewsName::read(news, 12, 0x190, 5),
        other_manager: NewsName::read(news, 16, 0x190, 5),
    };
    let own = club_at(exe::newsitem_get_slot(news, 9) as i32 as isize);
    let other_id = exe::newsitem_get_slot(news, 10) as i32;
    let other = if other_id != -1 { club_at(other_id as isize) } else { Club(0) }; // the original keeps a stale register
    let mut k: u8 = 21;
    let m = NewsMatch::read(news, &mut k);
    covered!("sx01e_4 sending off text body");
    let mut story = [0u8; 0x1400];
    let mut reply = [0u8; 0x1400];
    sent_off_story(news, &mut story, &names, own, other, &m);
    if sent_off_reply(news, &mut reply, &names, own) {
        story_crt!(t.buf(), 0x991948, story.as_ptr(), reply.as_ptr()); // "%s\n\n%s"
    } else {
        story_crt!(t.buf(), 0x991944, story.as_ptr()); // "%s"
    }
    t.set();
    t.link_club_short(other);
    t.link(other.addr() + club::NAME, 0x7d5, other.addr());
    t.link_club_short(own);
    t.link(own.addr() + club::NAME, 0x7d5, own.addr());
    if names.player.matches() {
        names.player.link(t);
        names.player_short.link(t);
    }
    for n in [&names.manager, &names.other_player, &names.other_manager] {
        if n.matches() {
            n.link(t);
        }
    }
}

/// Writes the headline of news item 0xbe6 (the player's short name, 0x190, style 5): with slot 8 "{player} lashes out",
/// otherwise "{player} should be put on a leash"; the name links to the player when the names match.
unsafe fn sent_off_headline(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 5);
    covered!("sx01e_4 sending off text headline");
    let tpl = if exe::newsitem_get_slot(news, 8) != 0 { 0xa56ae4 } else { 0xa56aa4 };
    media_text!(t, tpl, player.ptr());
    t.set();
    if player.matches() {
        player.link(t);
    }
}

/// Writes the headline or body of news item 0xbe6, about a player's sending off, adding your reply or the manager's
/// comment (`sent_off_body`, `sent_off_headline`).
/// Original: `Media::write_player_sent_off_news_text` (0x759a10, media.cpp, thiscall, ret 0xc). Defects of the
/// original: a defeat of the player's club as the record's second club reads as a draw; the second-person reply is
/// chosen when the player (not his manager) is the human manager on screen; a response above 3 joins an unwritten
/// reply buffer.
pub(crate) unsafe extern "thiscall" fn write_player_sent_off_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    if body != 0 {
        sent_off_body(news, &mut t);
    } else {
        sent_off_headline(news, &mut t);
    }
}

/// Comparer for `write_player_sent_off_news_text` (`compare_media_text_writer`, the response in slot 20).
pub(crate) unsafe extern "thiscall" fn compare_write_player_sent_off_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_SENT_OFF_NEWS_TEXT);
    compare_media_text_writer("write_player_sent_off_news_text", news, body, 20, out, || o(this, news, body, out), |t| write_player_sent_off_news_text(this, news, body, t));
}

// --- sx01e_5: the media text writers (media.cpp): signing celebration, trophy praise, gratitude ---

/// The name of a club's stadium record (`club::STADIUM`: +4 the name, +0x37 its gender byte).
unsafe fn club_stadium_name(c: Club) -> (i32, usize) {
    let stadium = read_usize(c.addr() + club::STADIUM);
    (read_i8(stadium + 0x37) as i32, stadium + 4)
}

/// What news item 0xbe5 (a new signing welcomed) holds: slots 0..3 the player (full and short, 0x190), 4 the club, 5
/// the form, 6 the outlet type, 7 the pundit, 8 his position, 9 who welcomes him (1 the fans, 2 a squad spokesman,
/// other the tea lady); with 2, slots 11..14 the spokesman (full name), otherwise the name "Jake Vaughan"; then, from
/// slot 11 or 15, the mark of a named person, the person and his names (short).
struct SigningText {
    player: NewsName,
    player_short: NewsName,
    club: Club,
    form: u32,
    who: i32,
    spokesman_id: i32,
    spokesman: NewsName,
    named: u32,
    person: NewsName,
    position: [u8; 0xc8],
    position_gender: i32,
    outlet: [u8; 0x78],
    outlet_gender: i32,
}

/// Reads news item 0xbe5 and writes the names, the position (`exe::write_position_name`) and the outlet
/// (`media_story_outlet`).
unsafe fn signing_text_read(news: usize) -> SigningText {
    let s = |k: u32| exe::newsitem_get_slot(news, k);
    let club_index = s(4) as i32;
    let who = s(9) as i32;
    let (spokesman_id, spokesman, k) = if who == 2 {
        (s(11) as i32, NewsName::read(news, 11, 0x190, 1), 15)
    } else {
        let mut n = NewsName { id: 0, names: [0; 3], text: [0; 0x190] };
        story_crt!(n.text.as_mut_ptr(), 0xa592c8); // "Jake Vaughan"
        (0, n, 11)
    };
    let named = s(k);
    let person = NewsName::new(s(k + 1), [s(k + 2), s(k + 3), s(k + 4)], 0x190, 5);
    let player = NewsName::read(news, 0, 0x190, 1);
    let player_short = player.restyled(0x190, 5);
    let mut t = SigningText {
        player, player_short, club: club_at(club_index as isize), form: s(5), who, spokesman_id, spokesman, named, person,
        position: [0; 0xc8], position_gender: 0, outlet: [0; 0x78], outlet_gender: 0,
    };
    t.position_gender = exe::write_position_name(s(8), t.position.as_mut_ptr() as usize, 0xc8, 1) as i8 as i32;
    t.outlet_gender = media_story_outlet(t.club, club_index, s(6) as i32, s(7) as i32, &mut t.outlet) as i8 as i32;
    t
}

/// Writes the body of news item 0xbe5: the squad (2) with or without a named spokesman and by the form, the stadium's
/// name in the texts; the fans (1) with the named person, or by the form with the position (and the outlet); others
/// the tea lady ("Mary the tea lady was pleased by signing of %s ..."). Links: the club's short and long names, the
/// spokesman (2) and the player's two names when they match.
unsafe fn signing_body(s: &SigningText, t: &mut MediaText) {
    let (lg, long) = club_long_name(s.club);
    let (sg, short) = club_short_name(s.club);
    let (p, spokes, person) = (s.player.ptr(), s.spokesman.ptr(), s.person.ptr());
    match s.who {
        2 => {
            covered!("sx01e_5 signing text squad");
            let (stg, stadium) = club_stadium_name(s.club);
            match (s.named != 0, s.form != 0) {
                (true, true) => media_text!(t, 0xa59144, lg, lg, 0x64, stg, stg, 0x64, long, spokes, stadium, p),
                (true, false) => media_text!(t, 0xa58fe4, lg, lg, 0x64, stg, stg, 0x64, sg, sg, long, spokes, stadium, p, short),
                (false, true) => media_text!(t, 0xa58df0, lg, lg, 0x64, stg, stg, 0x64, sg, sg, long, p, stadium, spokes, short),
                (false, false) => media_text!(t, 0xa58d0c, lg, lg, 0x64, 0x64, long, p, spokes),
            }
        }
        1 => {
            covered!("sx01e_5 signing text fans");
            let (pg, og) = (s.position_gender, s.outlet_gender);
            let pos = s.position.as_ptr() as usize;
            if s.named != 0 {
                media_text!(t, 0xa58b9c, lg, lg, 0x64, 0x64, long, person, p);
            } else if s.form != 0 {
                media_text!(t, 0xa58a78, lg, lg, 0x64, pg, pg, 0x64, sg, sg, long, person, pos, p, short);
            } else {
                media_text!(t, 0xa588cc, lg, lg, pg, pg, 0x64, og, og, 0x64, sg, sg, long, pos, p, s.outlet.as_ptr(), person, short);
            }
        }
        _ => story_crt!(t.buf(), 0xa5922c, p), // "Mary the tea lady was pleased by signing of %s ..."
    }
    t.set();
    t.link_club_short(s.club);
    t.link(long, 0x7d5, s.club.addr());
    if s.who == 2 && s.spokesman.matches() {
        s.spokesman.link(t);
    }
    if s.player.matches() {
        s.player.link(t);
        s.player_short.link(t);
    }
}

/// Writes the headline of news item 0xbe5 (the player's short name, and the spokesman's short name when there is one):
/// the fans celebrate (1), the players celebrate or the spokesman celebrates (2), or the tea lady is pleased. Links:
/// the spokesman (2) and the player when the names match.
unsafe fn signing_headline(s: &mut SigningText, t: &mut MediaText) {
    let player = s.player.restyled(0x190, 5);
    if s.who == 2 && s.spokesman_id != -1 {
        s.spokesman = s.spokesman.restyled(0x190, 5);
    }
    let p = player.ptr();
    match s.who {
        1 => media_text!(t, 0xa587b0, 0x64, p), // "Fans celebrate signing of ..."
        2 if s.spokesman_id == -1 => media_text!(t, 0xa5885c, 0x64, p), // "Players celebrate signing of ..."
        2 => media_text!(t, 0xa587f4, 0x64, s.spokesman.ptr(), p), // "... celebrates signing ..."
        _ => story_crt!(t.buf(), 0xa588a0, p), // "Mary the tea lady pleased by signing of %s"
    }
    t.set();
    if s.who == 2 && s.spokesman.matches() {
        s.spokesman.link(t);
    }
    if player.matches() {
        player.link(t);
    }
}

/// Writes the headline or body of news item 0xbe5, where the fans, a squad spokesman or the tea lady welcome a new
/// signing (`signing_text_read`, `signing_body`, `signing_headline`). The outlet is written and used only by the
/// fans' text without a named person and a form.
/// Original: `Media::write_signing_celebration_news_text` (0x75b9c0, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_signing_celebration_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    let mut s = signing_text_read(news);
    if body != 0 {
        signing_body(&s, &mut t);
    } else {
        signing_headline(&mut s, &mut t);
    }
}

/// Comparer for `write_signing_celebration_news_text` (`compare_media_text_writer`, who welcomes him in slot 9).
pub(crate) unsafe extern "thiscall" fn compare_write_signing_celebration_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_SIGNING_CELEBRATION_NEWS_TEXT);
    compare_media_text_writer("write_signing_celebration_news_text", news, body, 9, out, || o(this, news, body, out), |t| write_signing_celebration_news_text(this, news, body, t));
}

/// What news item (2, 0x2e) (a trophy won) holds: slots 0..3 the manager (full and short, 0x190), 4 the club, 5 the
/// competition index (records of 0x6b bytes in `G_CLUB_COMP_TABLE`; its word +0x69 [inference: its standing]), 7
/// and 8 the outlet type and pundit, 9 who praises (1 the fans, 3 the board, other the tea lady), 10 and 13 two ratings
/// [inference: his reputation before and now], 11 a mark, 12 his days at the club.
struct TrophyText {
    manager: NewsName,
    manager_short: NewsName,
    club: Club,
    comp: usize,
    who: i32,
    before: i32,
    mark: u32,
    days: i32,
    now: i32,
}

impl TrophyText {
    unsafe fn standing(&self) -> i32 {
        read_i16(self.comp + 0x69) as i32
    }
}

/// Reads news item (2, 0x2e) and writes the outlet (`media_story_outlet`, used by no template).
unsafe fn trophy_text_read(news: usize) -> TrophyText {
    let s = |k: u32| exe::newsitem_get_slot(news, k) as i32;
    let manager = NewsName::read(news, 0, 0x190, 1);
    let manager_short = manager.restyled(0x190, 5);
    let club = club_at(s(4) as isize);
    let mut outlet = [0u8; 0x78];
    media_story_outlet(club, s(4), s(7), s(8), &mut outlet);
    TrophyText {
        manager, manager_short, club,
        comp: read_usize(G_CLUB_COMP_TABLE).wrapping_add((s(5) as usize).wrapping_mul(0x6b)),
        who: s(9), before: s(10), mark: s(11) as u32, days: s(12), now: s(13),
    }
}

/// The board's second paragraph: the template and its arguments (0 none, 1 the manager's short name, 2 the club's
/// short name with its gender and the manager's short name); `None`: no second paragraph. With the mark: a first
/// season (under 365 days), a remarkable feat (now − 1500 below 500 × the standing), a rise (now below 7250, before
/// above 7250) or more of the same (now above 7250, before below 6750). Without it: the board's private praise (before
/// below 4750), a first season, a remarkable feat, a rise (now below 5250 or 7250, before above 7250), more of the
/// same (standing above 10, now above 7250, before below 6750) or "they expect" (now below 7250, before below 6750).
unsafe fn trophy_board_second(s: &TrophyText) -> Option<(usize, u8)> {
    let feat = s.now - 1500 < s.standing() * 500;
    let more_of_the_same = (0xa59a08, 0); // "They expect him to continue this success next season."
    if s.mark != 0 {
        if s.days < 365 {
            Some((0xa59b78, 1))
        } else if feat {
            Some((0xa59abc, 2))
        } else if s.now < 0x1c52 && s.before > 0x1c52 {
            Some((0xa59a40, 1))
        } else if s.now > 0x1c52 && s.before < 0x1a5e {
            Some(more_of_the_same)
        } else {
            None
        }
    } else if s.before < 0x128e {
        Some((0xa59874, 0))
    } else if s.days < 365 {
        Some((0xa59b78, 1))
    } else if feat {
        Some((0xa597bc, 2))
    } else if s.now < 0x1482 && s.before > 0x1c52 {
        Some((0xa59748, 1))
    } else if s.now < 0x1c52 && s.before > 0x1c52 {
        Some((0xa59a40, 1))
    } else if s.standing() > 10 && s.now > 0x1c52 && s.before < 0x1a5e {
        Some(more_of_the_same)
    } else if s.now < 0x1c52 && s.before < 0x1a5e {
        Some((0xa596c4, 1))
    } else {
        None
    }
}

/// Writes the body of news item (2, 0x2e): the board (3) or the supporters (1) praise the manager after the title or
/// cup, with a second paragraph by his ratings and time at the club, joined by "%s\n\n%s"; others the tea lady.
/// Links: the club's short and long names, the manager's two names when they match and the competition's name (0x7d0).
unsafe fn trophy_body(s: &TrophyText, t: &mut MediaText) {
    let (lg, long) = club_long_name(s.club);
    let (sg, short) = club_short_name(s.club);
    let (kg, comp_short) = (read_i8(s.comp + competition::SHORT_GENDER_NAME) as i32, s.comp + competition::SHORT_NAME);
    let ms = s.manager_short.ptr();
    let mut head = [0u8; 0x1400];
    let mut second = [0u8; 0x1400];
    let (h, x) = (head.as_mut_ptr(), second.as_mut_ptr());
    let joined = match s.who {
        3 => {
            covered!("sx01e_5 trophy text board");
            let tpl = if s.mark != 0 { 0xa59c18 } else if s.before < 0x128e { 0xa5997c } else { 0xa598e8 };
            story_lang!(h, tpl, lg, lg, kg, kg, long, comp_short);
            let paragraph = trophy_board_second(s);
            match paragraph {
                Some((tpl, 0)) => story_lang!(x, tpl),
                Some((tpl, 1)) => story_lang!(x, tpl, ms),
                Some((tpl, _)) => story_lang!(x, tpl, sg, sg, short, ms),
                None => {}
            }
            paragraph.is_some()
        }
        1 => {
            covered!("sx01e_5 trophy text supporters");
            let tpl = if s.mark != 0 { 0xa59604 } else { 0xa5955c };
            story_lang!(h, tpl, lg, lg, 0x64, kg, kg, long, s.manager.ptr(), comp_short);
            if s.standing() > 10 && s.now < 0x1a5e && s.before > 0x1f40 {
                story_lang!(x, 0xa594e0, ms);
                true
            } else if s.now < 0x1c52 && s.before < 0x1a5e {
                story_lang!(x, 0xa59444, 0x64, ms);
                true
            } else if s.standing() > 10 && s.now < 0x1c52 && s.now > 0x1482 {
                story_lang!(x, 0xa593cc, 0x64, ms);
                true
            } else {
                false
            }
        }
        _ => {
            story_crt!(t.buf(), 0xa59cd0); // "Mary the tea lady was pleased by the team winning ..."
            t.set();
            trophy_body_links(s, t, long);
            return;
        }
    };
    if joined {
        story_crt!(t.buf(), 0x991948, h, x); // "%s\n\n%s"
    } else {
        story_crt!(t.buf(), 0x991944, h); // "%s"
    }
    t.set();
    trophy_body_links(s, t, long);
}

/// The links of the trophy body: the club's short and long names, the manager's two names when they match and the
/// competition's long name (0x7d0).
unsafe fn trophy_body_links(s: &TrophyText, t: &MediaText, long: usize) {
    t.link_club_short(s.club);
    t.link(long, 0x7d5, s.club.addr());
    if s.manager.matches() {
        s.manager.link(t);
        s.manager_short.link(t);
    }
    t.link(s.comp + competition::NAME, 0x7d0, s.comp);
}

/// Writes the headline of news item (2, 0x2e) (the manager's short name formatted again): the fans celebrate winning
/// the competition (1), the board is pleased (before below 5250) or delighted (3), or the tea lady celebrates. Links:
/// the manager when the names match, the competition's short name (0x7d0).
unsafe fn trophy_headline(s: &TrophyText, t: &mut MediaText) {
    let manager = s.manager.restyled(0x190, 5);
    covered!("sx01e_5 trophy text headline");
    let (kg, comp_short) = (read_i8(s.comp + competition::SHORT_GENDER_NAME) as i32, s.comp + competition::SHORT_NAME);
    match s.who {
        1 => media_text!(t, 0xa592d8, kg, kg, comp_short), // "Fans celebrate winning the ..."
        3 => media_text!(t, if s.before < 0x1482 { 0xa59360 } else { 0xa5931c }, kg, kg, comp_short), // "Board pleased / delighted by ..."
        _ => story_crt!(t.buf(), 0xa593a4), // "Mary the tea lady celebrates victory"
    }
    t.set();
    if manager.matches() {
        manager.link(t);
    }
    t.link(comp_short, 0x7d0, s.comp);
}

/// Writes the headline or body of news item (2, 0x2e), where the board, the fans or the tea lady praise the manager
/// after a league title or cup win (`trophy_text_read`, `trophy_body`, `trophy_headline`).
/// Original: `Media::write_trophy_praise_news_text` (0x75c5a0, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_trophy_praise_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::new(out);
    let s = trophy_text_read(news);
    if body != 0 {
        trophy_body(&s, &mut t);
    } else {
        trophy_headline(&s, &mut t);
    }
}

/// Comparer for `write_trophy_praise_news_text` (`compare_media_text_writer`, who praises in slot 9).
pub(crate) unsafe extern "thiscall" fn compare_write_trophy_praise_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_TROPHY_PRAISE_NEWS_TEXT);
    compare_media_text_writer("write_trophy_praise_news_text", news, body, 9, out, || o(this, news, body, out), |t| write_trophy_praise_news_text(this, news, body, t));
}

/// Writes the body of news item 0xbda (into the shared buffer 0xde1f64), a player thanking the manager: slots 0..3 the
/// player (full and short), 4 the club, 5 the topic, 6 a mark, 7 the variant, 8..11 the manager (full and short), 12
/// 0x420e9 when slots 13..16 hold the assistant (full name; empty without one). By topic and variant (the
/// original's two jump tables): private meetings, the assistant's report, your dismissal of press criticism, the
/// club's youngster or starlet, the manager's response... Links: the player's and the manager's two names when they
/// match, the club's short and long names.
unsafe fn gratitude_body(news: usize, t: &mut MediaText) {
    let s = |k: u32| exe::newsitem_get_slot(news, k);
    let player = NewsName::read(news, 0, 0x190, 1);
    let player_short = player.restyled(0x190, 5);
    let manager = NewsName::read(news, 8, 0x190, 1);
    let manager_short = manager.restyled(0x190, 5);
    let club = club_at(s(4) as i32 as isize);
    let (topic, mark, variant) = (s(5), s(6), s(7));
    let assistant_id = if s(12) == 0x420e9 { s(13) as i32 } else { -1 };
    let mut assistant = NewsName { id: 0, names: [0; 3], text: [0; 0x190] };
    assistant.text[0] = read_u8(0xad9c64); // the empty string
    if assistant_id > -1 {
        assistant = NewsName::new(assistant_id as u32, [s(14), s(15), s(16)], 0x190, 1);
    }
    let (g, short) = club_short_name(club);
    let (p, m, ms, a, ps) = (player.ptr(), manager.ptr(), manager_short.ptr(), assistant.ptr(), player_short.ptr());
    covered!("sx01e_5 gratitude text body");
    match topic {
        0x82 => media_text!(t, 0xa25de8, p), // "After training today ..."
        0x13 => media_text!(t, 0xa25d30, p),
        5 | 7 => match variant {
            0 => media_text!(t, 0xa2596c, p, m),
            1 => media_text!(t, 0xa25a78, g, g, short, p, m), // "... youngster ..."
            2 => media_text!(t, 0xa25b40, g, g, p, short, m), // "Press speculation that ..."
            _ => media_text!(t, 0xa25c58, g, g, 0x64, short, p, m), // "... starlet ..."
        },
        9 => match variant {
            0 => media_text!(t, 0xa25730, p),
            1 => media_text!(t, 0xa257cc, p), // "Your rebuttal of press criticism of your new ..."
            _ => media_text!(t, 0xa258a0, p),
        },
        2 if variant != 0 => media_text!(t, 0xa2568c, g, g, p, short),
        2 => media_text!(t, 0xa2558c, 0x64, g, g, p, m, short),
        4 if mark == 1 => media_text!(t, 0xa254cc, p), // "In a private meeting ..."
        4 => match variant {
            0 => media_text!(t, 0xa251e0, 0x64, 0x64, m, p, ms), // "...{s} response ..."
            1 => media_text!(t, 0xa252f4, p, m),
            _ => media_text!(t, 0xa253b0, 0x64, p, m, ms), // "Press speculation that ..."
        },
        0x23 => media_text!(t, 0xa25120, p),
        0 | 6 | 0xd | 0xe | 0x11 if mark == 1 => media_text!(t, 0xa25060, p),
        0 | 6 | 0xd | 0xe | 0x11 => match variant {
            0 if assistant_id > -1 => media_text!(t, 0xa24f80, a, p), // "Your assistant ..."
            0 => media_text!(t, 0xa24eb4, p), // "A member of your coaching staff reported that ..."
            1 if assistant_id > -1 => media_text!(t, 0xa24ddc, a, p),
            1 => media_text!(t, 0xa24d1c, p),
            2 => media_text!(t, 0xa24c5c, 0x64, p), // "Your dismissal of press criticism of ..."
            3 => media_text!(t, 0xa24b90, 0x64, p, m),
            _ => media_text!(t, 0xa24ad0, p),
        },
        0x21 => match variant {
            0 => media_text!(t, 0xa248c0, 0x64, p, m),
            1 => media_text!(t, 0xa24950, 0x64, m, p), // "In the wake of ..."
            _ => media_text!(t, 0xa24a60, p),
        },
        0xc | 0x12 | 0x22 => media_text!(t, 0xa24a60, p),
        3 => media_text!(t, 0xa247ec, p),
        0x25 => media_text!(t, 0xa24750, p),
        0x1e if variant == 0 => media_text!(t, 0xa244d8, 0x64, g, g, m, p, short, ps),
        0x1e if variant == 1 => media_text!(t, 0xa24638, p, m, ps), // "... is pleased ..."
        0x28..=0x34 => media_text!(t, 0xa24474, p),
        _ => media_text!(t, 0xa243f8, p), // "In a private meeting ..."
    }
    t.set();
    if player.matches() {
        player.link(t);
        player_short.link(t);
    }
    if manager.matches() {
        manager.link(t);
        manager_short.link(t);
    }
    if club.addr() != 0 {
        t.link_club_short(club);
        t.link(club.addr() + club::NAME, 0x7d5, club.addr());
    }
}

/// Writes the headline of news item 0xbda (into 0xde1f64; the player's short name): topic 0x13 he accepts your
/// decision; 0, 6, 0xd, 0xe, 0x11 and 0x23 with the mark he reacts to the manager, with variant 0 or 1 the "Report from
/// assistant manager"; 0x12, 0x21 and 0x22 he acknowledges support; otherwise he thanks the manager. The name links to
/// him when the names match.
unsafe fn gratitude_headline(news: usize, t: &mut MediaText) {
    let player = NewsName::read(news, 0, 0x190, 5);
    let (topic, mark, variant) = (exe::newsitem_get_slot(news, 5), exe::newsitem_get_slot(news, 6), exe::newsitem_get_slot(news, 7));
    let p = player.ptr();
    covered!("sx01e_5 gratitude text headline");
    match topic {
        0x13 => media_text!(t, 0xa243bc, p), // "... accepts your decision"
        0 | 6 | 0xd | 0xe | 0x11 | 0x23 if mark == 1 => media_text!(t, 0xa24384, p), // "... reacts to manager"
        0 | 6 | 0xd | 0xe | 0x11 | 0x23 if variant <= 1 => media_text!(t, 0xa24364), // "Report from assistant manager"
        0x12 | 0x21 | 0x22 => media_text!(t, 0xa24328, p), // "... acknowledges support"
        _ => media_text!(t, 0xa242f0, p), // "... thanks manager"
    }
    t.set();
    if player.matches() {
        player.link(t);
    }
}

/// Writes the headline or body of news item 0xbda, in which a player thanks the manager for his support against press
/// criticism (`gratitude_body`, `gratitude_headline`), through the shared buffer 0xde1f64 as the original.
/// Original: `Media::write_player_gratitude_news_text` (0x733000, media.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn write_player_gratitude_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut t = MediaText::shared(out);
    if body != 0 {
        gratitude_body(news, &mut t);
    } else {
        gratitude_headline(news, &mut t);
    }
}

/// Comparer for `write_player_gratitude_news_text` (`compare_media_text_writer`, the topic in slot 5).
pub(crate) unsafe extern "thiscall" fn compare_write_player_gratitude_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_GRATITUDE_NEWS_TEXT);
    compare_media_text_writer("write_player_gratitude_news_text", news, body, 5, out, || o(this, news, body, out), |t| write_player_gratitude_news_text(this, news, body, t));
}

// ---------- batch 356: the news texts of the board memos and the FA replies (manager_manager.cpp) ----------

/// The nation with id `id` (`G_NATION_TABLE`, `nation::SIZE` bytes each).
unsafe fn manager_news_nation(id: u32) -> usize {
    read_usize(G_NATION_TABLE).wrapping_add((id as usize).wrapping_mul(nation::SIZE))
}

/// The nationality adjective of `nation` into `buf` (`exe::nation_get_nationality_adjective`, form 9).
unsafe fn manager_news_adjective(nation: usize, buf: &mut [u8], size: u32) {
    exe::nation_get_nationality_adjective(nation, buf.as_mut_ptr() as usize, size, 9);
}

/// Writes the headline or body of a club's reply to the human manager's job application (news 0x1773).
///
/// `news_job_application_reply_text(news, body, out)`: slot 0 the club, slot 1 dismissed (else acknowledged). Headline
/// "<club> dismiss / acknowledge your job application" (0xa04f48 / 0xa04f04), body 0xa04e70 / 0xa04df4, both with the
/// club's `.gender_name()` and name, written into a local buffer; the link to the club's name (0x7d5) goes in before
/// the text (`exe::text_set_string`).
/// Original: `news_job_application_reply_text` (0x69c6b0, manager_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn news_job_application_reply_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut text = [0u8; 5000];
    let club = club_at(exe::newsitem_get_slot(news, 0) as i32 as isize);
    let dismissed = exe::newsitem_get_slot(news, 1) as u8 != 0;
    let template = match (body != 0, dismissed) {
        (false, true) => 0xa04f48,  // "<club> dismiss your job application"
        (false, false) => 0xa04f04, // "<club> acknowledge your job application"
        (true, true) => 0xa04e70,
        (true, false) => 0xa04df4,
    };
    covered!("sx14_4 application reply");
    let g = club.gender_name() as i32;
    story_lang!(text.as_mut_ptr(), template, g, g, club.name_addr());
    exe::text_add_link(out, club.name_addr() as *const u8, 0x7d5, club);
    exe::text_set_string(out, text.as_ptr());
}

/// Writes the headline or body of the board's memo about the manager's interest in another club's job (news 0x1390).
///
/// `news_board_interest_memo_text(news, body, out)`: slot 1 the other club; the body by (slot 0 + slot 2) mod 3
/// (0xa04fa4, 0xa050b0, else 0xa051a0, with the club's `.short_gender_name()` and short name); the headline "Memo from
/// board received" (0xa04f88); the link to the club's short name (0x7d5).
/// Original: `news_board_interest_memo_text` (0x69c910, manager_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn news_board_interest_memo_text(_this: usize, news: usize, body: u32, out: usize) {
    let (a, club, b) = (exe::newsitem_get_slot(news, 0) as i32, exe::newsitem_get_slot(news, 1), exe::newsitem_get_slot(news, 2) as i32);
    let club = club_at(club as i32 as isize);
    if body != 0 {
        covered!("sx14_4 memo body");
        let template = match b.wrapping_add(a) % 3 {
            0 => 0xa04fa4,
            1 => 0xa050b0,
            _ => 0xa051a0,
        };
        let g = club.short_gender_name() as i8 as i32;
        story_lang!(NEWS_TEXT_BUFFER, template, g, g, club.addr() + club::SHORT_NAME);
    } else {
        story_lang!(NEWS_TEXT_BUFFER, 0xa04f88); // "Memo from board received"
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    exe::text_add_link(out, (club.addr() + club::SHORT_NAME) as *const u8, 0x7d5, club);
}

/// Writes the headline or body of the FA's verdict on the national team manager in a competition (news 0x1781).
///
/// `news_fa_performance_assessment_text(news, body, out)`: slot 0 the national team, 1 the competition, 2 the grade.
/// The nationality of the team's `.nation()` ("Sedgefordian" without one); the headline "<nationality> FA performance
/// assessment" (0xa0ba48, 100 as the genders); the body by the grade (3 0xa0b9a0, 2 0xa0b8f8, 0 0xa0b850, −1 0xa0b7a0,
/// −2 0xa0b6f8, else 0xa0b648) with the competition's gender and name; the links to the national team (0x7d5, on the
/// nationality) and to the competition's name (0x7d0).
/// Original: `news_fa_performance_assessment_text` (0x6a5b40, manager_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn news_fa_performance_assessment_text(_this: usize, news: usize, body: u32, out: usize) {
    let team = club_at(exe::newsitem_get_slot(news, 0) as i32 as isize);
    let comp = read_usize(G_CLUB_COMP_TABLE).wrapping_add((exe::newsitem_get_slot(news, 1) as usize).wrapping_mul(0x6b));
    let grade = exe::newsitem_get_slot(news, 2) as u8;
    let mut adjective = [0u8; 100];
    if team.nation().is_null() {
        story_crt!(adjective.as_mut_ptr(), 0x991944, 0xa09ba0); // "%s", "Sedgefordian"
    } else {
        manager_news_adjective(team.nation().addr(), &mut adjective, 100);
    }
    let mut text = [0u8; 500];
    if body == 0 {
        story_lang!(text.as_mut_ptr(), 0xa0ba48, 100, 100, adjective.as_ptr()); // "<nationality> FA performance assessment"
    } else {
        covered!("sx14_4 FA assessment body");
        let template = match grade {
            3 => 0xa0b9a0,
            2 => 0xa0b8f8,
            0 => 0xa0b850,
            0xff => 0xa0b7a0,
            0xfe => 0xa0b6f8,
            _ => 0xa0b648,
        };
        let g = read_i8(comp + competition::GENDER_NAME) as i32;
        story_lang!(text.as_mut_ptr(), template, 100, 100, g, g, adjective.as_ptr(), comp + competition::NAME);
    }
    exe::text_set_string(out, text.as_ptr());
    exe::text_add_link(out, adjective.as_ptr(), 0x7d5, team);
    exe::text_add_link(out, (comp + competition::NAME) as *const u8, 0x7d0, comp);
}

/// Writes the headline or body of the news that supporters protested against the manager (news 0x1782).
///
/// `news_supporter_protest_text(news, body, out)`: the headline "Supporter Protest" (0xa0bb3c); the body from slot 0
/// (the club) and slots 1..4 (the manager's id and name ids, `exe::database_format_name_from_ids`, 400 bytes, mode 1):
/// 0xa0ba88 with the club's `.gender_name()`, 100, its name and the manager's name; the links to the club (0x7d5) and
/// to the manager (0x7db) when the names still match him (`exe::database_staff_matches_names`).
/// Original: `news_supporter_protest_text` (0x6a5e30, manager_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn news_supporter_protest_text(_this: usize, news: usize, body: u32, out: usize) {
    let mut text = [0u8; 500];
    if body == 0 {
        story_lang!(text.as_mut_ptr(), 0xa0bb3c); // "Supporter Protest"
        exe::text_set_string(out, text.as_ptr());
        return;
    }
    covered!("sx14_4 protest body");
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let (club, id, first, second, common) = (slot(0), slot(1), slot(2), slot(3), slot(4));
    let mut name = [0u8; 400];
    exe::database_format_name_from_ids(first, second, common, name.as_mut_ptr(), 0x190, 1, id);
    let club = club_at(club as i32 as isize);
    let g = club.gender_name() as i32;
    story_lang!(text.as_mut_ptr(), 0xa0ba88, g, g, 100, club.name_addr(), name.as_ptr());
    exe::text_set_string(out, text.as_ptr());
    exe::text_add_link(out, club.name_addr() as *const u8, 0x7d5, club);
    let manager = staff_at(id as i32 as isize);
    if exe::database_staff_matches_names(manager, first, second, common, 0usize) != 0 {
        exe::text_add_link(out, name.as_ptr(), 0x7db, manager);
    }
}

/// Writes the headline or body of the news that the FA rescheduled a match after an appeal (news 0x29).
///
/// `news_match_rescheduled_text(news, body, out)`: the headline "Match rescheduled after appeal" (0xa11660, after
/// reading slots 0..2); the body from slots 0 and 1 (the two clubs) and 4 (the nation, a byte): 0xa11574 with 100 twice,
/// the clubs' `.gender_name()`, the nationality (120 bytes) and the two names; the links to the first club, to the
/// nation's national team (`exe::database_get_national_team`, on the nationality) and to the second club (0x7d5).
/// Original: `news_match_rescheduled_text` (0x6aa910, manager_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn news_match_rescheduled_text(_this: usize, news: usize, body: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    if body == 0 {
        slot(0);
        slot(1);
        slot(2);
        story_lang!(NEWS_TEXT_BUFFER, 0xa11660); // "Match rescheduled after appeal"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        return;
    }
    covered!("sx14_4 rescheduled body");
    let (home, away) = (slot(0), slot(1));
    slot(2);
    let nation = manager_news_nation(slot(4) as i8 as i32 as u32);
    slot(5);
    let mut adjective = [0u8; 0x78];
    manager_news_adjective(nation, &mut adjective, 0x78);
    let (home, away) = (club_at(home as i32 as isize), club_at(away as i32 as isize));
    let (gh, ga) = (home.gender_name() as i32, away.gender_name() as i32);
    story_lang!(NEWS_TEXT_BUFFER, 0xa11574, 100, 100, gh, gh, ga, ga, adjective.as_ptr(), home.name_addr(), away.name_addr());
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    exe::text_add_link(out, home.name_addr() as *const u8, 0x7d5, home);
    exe::text_add_link(out, adjective.as_ptr(), 0x7d5, exe::database_get_national_team(nation));
    exe::text_add_link(out, away.name_addr() as *const u8, 0x7d5, away);
}

/// Writes the headline or body of the FA's reply to a referee complaint (request 1) or a postponement request
/// (request 2) (news 0x1789).
///
/// `news_fa_request_reply_text(news, body, out)`: slots 0 the club, 1 the request, 2 the outcome, 3 the nation, 4 the
/// referee's standing. The headline "FA reaction to request for match postponement" (request 2, 0xa11680) or "... to
/// complaint about referee" (0xa116b0). The body with the nationality (120 bytes, 100 as the genders), by the outcome:
/// 0xc 0xa11ea4, 4 0xa11dcc, 0xa 0xa11cb0; otherwise a referee complaint: outcome 0 0xa116d8, else standing below 5
/// 0xa11998, below 6 0xa11888, else 0xa117b0; a postponement: outcome 0 0xa11a64, 6 0xa11b18, else 0xa11bc4; any other
/// request "The <nationality> Football Association indicate that they will gladly give you sod all" (0xa11c64, C
/// sprintf). The link to the club (0x7d5).
/// Original: `news_fa_request_reply_text` (0x6aab70, manager_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn news_fa_request_reply_text(_this: usize, news: usize, body: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let club = club_at(slot(0) as i32 as isize);
    let request = slot(1) as i8;
    if body == 0 {
        let template = if request == 2 {
            0xa11680 // "FA reaction to request for match postponement"
        } else {
            0xa116b0 // "FA reaction to complaint about referee"
        };
        story_lang!(NEWS_TEXT_BUFFER, template);
    } else {
        covered!("sx14_4 FA reply body");
        let outcome = slot(2) as u8;
        let nation = manager_news_nation(slot(3));
        let standing = slot(4) as i32;
        let mut adjective = [0u8; 0x78];
        manager_news_adjective(nation, &mut adjective, 0x78);
        let template = match (outcome, request) {
            (0xc, _) => Some(0xa11ea4),
            (4, _) => Some(0xa11dcc),
            (0xa, _) => Some(0xa11cb0),
            (0, 1) => Some(0xa116d8),
            (_, 1) if standing < 5 => Some(0xa11998),
            (_, 1) if standing < 6 => Some(0xa11888),
            (_, 1) => Some(0xa117b0),
            (0, 2) => Some(0xa11a64),
            (6, 2) => Some(0xa11b18),
            (_, 2) => Some(0xa11bc4),
            _ => None,
        };
        match template {
            Some(t) => story_lang!(NEWS_TEXT_BUFFER, t, 100, 100, adjective.as_ptr()),
            None => story_crt!(NEWS_TEXT_BUFFER, 0xa11c64, adjective.as_ptr()), // "... will gladly give you sod all"
        }
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    exe::text_add_link(out, club.name_addr() as *const u8, 0x7d5, club);
}

/// Writes the headline or body of the FA's reaction to a complaint about a referee (news 0x2b).
///
/// `news_fa_referee_complaint_text(news, body, out)`: the headline "FA react to ref complaint" (0xa11fbc); the body
/// from slot 0 (the nation), 1 and 2 (the second names, `G_SECOND_NAME_TABLE`, the referee had and has) and 3 (the
/// complaining manager): with the nationality (120 bytes), 0xa12148 (100 twice) when the manager is the one of the
/// current screen (`G_SCREEN_RECORDS_MANAGER`), else 0xa11fd8 (100 three times), with the two names. No links.
/// Original: `news_fa_referee_complaint_text` (0x6aadb0, manager_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn news_fa_referee_complaint_text(_this: usize, news: usize, body: u32, out: usize) {
    if body == 0 {
        story_lang!(NEWS_TEXT_BUFFER, 0xa11fbc); // "FA react to ref complaint"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        return;
    }
    covered!("sx14_4 referee complaint body");
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let (nation, old, new, manager) = (slot(0), slot(1), slot(2), slot(3));
    let name = |id: u32| read_usize(G_SECOND_NAME_TABLE).wrapping_add((id as usize).wrapping_mul(0x3c));
    let (old, new) = (name(old), name(new));
    let manager = staff_at(manager as i32 as isize);
    let mut adjective = [0u8; 0x78];
    manager_news_adjective(manager_news_nation(nation), &mut adjective, 0x78);
    let current = read_usize(G_SCREEN_RECORDS_MANAGER + 0x300 * read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as isize as usize);
    if manager.addr() == current {
        story_lang!(NEWS_TEXT_BUFFER, 0xa12148, 100, 100, adjective.as_ptr(), old, new);
    } else {
        story_lang!(NEWS_TEXT_BUFFER, 0xa11fd8, 100, 100, 100, adjective.as_ptr(), old, new);
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
}

/// Writes the headline or body of the FA's decision on a player's ban appeal (news 0x178a).
///
/// `news_ban_appeal_result_text(news, body, out)`: slots 0..3 the player (id and name ids; the name by
/// `exe::database_format_staff_name`, 500 bytes, mode 1), 4 upheld, 5 the nation, 6 and 7 the games taken off the two
/// bans (−1 none). Headline: upheld with no games given "FA revoke <name>'s ban" (0xa127c0), upheld "FA reduce ..."
/// (0xa12790), else "FA dismiss ban appeal" (0xa12778). Body, with the nation's gender, 100, the nationality (120
/// bytes) and the name: upheld with the first count 1 0xa12c84, another count 0xa12b88 (with it); else with the second
/// count 1 0xa12ab4, another 0xa12994 (with −1, not the count); neither 0xa128c0; dismissed 0xa127f0. The link to the
/// player (0x7da) when the names still match him.
///
/// Defect of the original: the reduced second ban quotes −1 (the first count) instead of its own count.
/// Original: `news_ban_appeal_result_text` (0x6ac190, manager_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn news_ban_appeal_result_text(_this: usize, news: usize, body: u32, out: usize) {
    let s: [u32; 8] = core::array::from_fn(|k| exe::newsitem_get_slot(news, k as u32));
    exe::newsitem_get_slot(news, 8);
    let [id, first, second, common, upheld, nation, first_ban, second_ban] = s;
    let (upheld, first_ban, second_ban) = (upheld as u8 != 0, first_ban as i32, second_ban as i32);
    let nation = manager_news_nation(nation);
    let player = staff_at(id as i32 as isize);
    let mut name = [0u8; 500];
    exe::database_format_staff_name(player, name.as_mut_ptr() as usize, 0x1f4, 1);
    let n = name.as_ptr();
    if body != 0 {
        covered!("sx14_4 appeal body");
        let mut adjective = [0u8; 0x78];
        manager_news_adjective(nation, &mut adjective, 0x78);
        let a = adjective.as_ptr();
        let g = read_i8(nation + nation::GENDER_NAME) as i32;
        match (upheld, first_ban, second_ban) {
            (false, _, _) => story_lang!(NEWS_TEXT_BUFFER, 0xa127f0, g, g, 100, a, n),
            (true, 1, _) => story_lang!(NEWS_TEXT_BUFFER, 0xa12c84, g, g, 100, a, n),
            (true, -1, -1) => story_lang!(NEWS_TEXT_BUFFER, 0xa128c0, g, g, 100, a, n),
            (true, -1, 1) => story_lang!(NEWS_TEXT_BUFFER, 0xa12ab4, g, g, 100, a, n),
            (true, -1, _) => story_lang!(NEWS_TEXT_BUFFER, 0xa12994, g, g, 100, a, n, -1i32),
            (true, games, _) => story_lang!(NEWS_TEXT_BUFFER, 0xa12b88, g, g, 100, a, n, games),
        }
    } else if !upheld {
        story_lang!(NEWS_TEXT_BUFFER, 0xa12778); // "FA dismiss ban appeal"
    } else if first_ban == -1 && second_ban == -1 {
        story_lang!(NEWS_TEXT_BUFFER, 0xa127c0, 100, n); // "FA revoke <name>'s ban"
    } else {
        story_lang!(NEWS_TEXT_BUFFER, 0xa12790, 100, n); // "FA reduce <name>'s ban"
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    if exe::database_staff_matches_names(player, first, second, common, 0usize) != 0 {
        exe::text_add_link(out, n, 0x7da, player);
    }
}

/// The comparer of the board and FA news texts: the text side by side (`compare_text_writer`).
unsafe fn compare_manager_news_text(index: usize, name: &str, rust: unsafe extern "thiscall" fn(usize, usize, u32, usize), this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(index);
    compare_text_writer(out, || o(this, news, body, out), |t| rust(this, news, body, t), || format!("{}(news {:#x}, body {})", name, news, body));
}

/// Comparer for `news_job_application_reply_text`.
pub(crate) unsafe extern "thiscall" fn compare_news_job_application_reply_text(this: usize, news: usize, body: u32, out: usize) {
    compare_manager_news_text(IDX_NEWS_JOB_APPLICATION_REPLY_TEXT, "news_job_application_reply_text", news_job_application_reply_text, this, news, body, out);
}

/// Comparer for `news_board_interest_memo_text`.
pub(crate) unsafe extern "thiscall" fn compare_news_board_interest_memo_text(this: usize, news: usize, body: u32, out: usize) {
    compare_manager_news_text(IDX_NEWS_BOARD_INTEREST_MEMO_TEXT, "news_board_interest_memo_text", news_board_interest_memo_text, this, news, body, out);
}

/// Comparer for `news_fa_performance_assessment_text`.
pub(crate) unsafe extern "thiscall" fn compare_news_fa_performance_assessment_text(this: usize, news: usize, body: u32, out: usize) {
    compare_manager_news_text(IDX_NEWS_FA_PERFORMANCE_ASSESSMENT_TEXT, "news_fa_performance_assessment_text", news_fa_performance_assessment_text, this, news, body, out);
}

/// Comparer for `news_supporter_protest_text`.
pub(crate) unsafe extern "thiscall" fn compare_news_supporter_protest_text(this: usize, news: usize, body: u32, out: usize) {
    compare_manager_news_text(IDX_NEWS_SUPPORTER_PROTEST_TEXT, "news_supporter_protest_text", news_supporter_protest_text, this, news, body, out);
}

/// Comparer for `news_match_rescheduled_text`.
pub(crate) unsafe extern "thiscall" fn compare_news_match_rescheduled_text(this: usize, news: usize, body: u32, out: usize) {
    compare_manager_news_text(IDX_NEWS_MATCH_RESCHEDULED_TEXT, "news_match_rescheduled_text", news_match_rescheduled_text, this, news, body, out);
}

/// Comparer for `news_fa_request_reply_text`.
pub(crate) unsafe extern "thiscall" fn compare_news_fa_request_reply_text(this: usize, news: usize, body: u32, out: usize) {
    compare_manager_news_text(IDX_NEWS_FA_REQUEST_REPLY_TEXT, "news_fa_request_reply_text", news_fa_request_reply_text, this, news, body, out);
}

/// Comparer for `news_fa_referee_complaint_text`.
pub(crate) unsafe extern "thiscall" fn compare_news_fa_referee_complaint_text(this: usize, news: usize, body: u32, out: usize) {
    compare_manager_news_text(IDX_NEWS_FA_REFEREE_COMPLAINT_TEXT, "news_fa_referee_complaint_text", news_fa_referee_complaint_text, this, news, body, out);
}

/// Comparer for `news_ban_appeal_result_text`.
pub(crate) unsafe extern "thiscall" fn compare_news_ban_appeal_result_text(this: usize, news: usize, body: u32, out: usize) {
    compare_manager_news_text(IDX_NEWS_BAN_APPEAL_RESULT_TEXT, "news_ban_appeal_result_text", news_ban_appeal_result_text, this, news, body, out);
}

// ---------- batch 356: the news texts of a job offer and of the board's reaction to a release (manager_manager.cpp) ----------

/// The person's name from news slots `first`..`first + 2` (`exe::database_format_name_from_ids`, 400 bytes, `mode`).
unsafe fn manager_news_person_name(ids: [u32; 3], id: u32, mode: u32, buf: &mut [u8; 400]) {
    exe::database_format_name_from_ids(ids[0], ids[1], ids[2], buf.as_mut_ptr(), 0x190, mode, id);
}

/// Links the person's name (0x7da) when the news item's names still match him (`exe::database_staff_matches_names`).
unsafe fn manager_news_link_person(out: usize, name: &[u8; 400], id: u32, ids: [u32; 3]) {
    let p = staff_at(id as i32 as isize);
    if exe::database_staff_matches_names(p, ids[0], ids[1], ids[2], 0usize) != 0 {
        exe::text_add_link(out, name.as_ptr(), 0x7da, p);
    }
}

/// Writes the headline or body of the news that a club offered a staff member or a veteran player its manager's
/// position (news 0x1775, posted by `post_job_offer_news`).
///
/// `news_job_offer_text(news, body, out)`: slot 0 the person, 1..3 his name ids. Headline, with slot 5 (the club) and
/// the name in mode 5: "<club> offer <name> the position of manager" (0xa05ac4, the club's `.gender_name()` with its
/// short name); then the person's link (0x7da) and the club's (0x7d5, on its name). Body, with slots 4 (his club), 5
/// (the club offering) and 6 (his job) and the name in mode 1: a job 0xb, 0xf or 0xd (a player) 0xa05900, else
/// 0xa059e8, with the offering club's and his club's genders and names; then the person's link and the two clubs'.
/// Defect of the original: the headline pairs the club's full-name gender with its short name.
/// Original: `news_job_offer_text` (0x6a0690, manager_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn news_job_offer_text(_this: usize, news: usize, body: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let mut name = [0u8; 400];
    if body == 0 {
        let (id, ids) = (slot(0), [slot(1), slot(2), slot(3)]);
        let club = club_at(slot(5) as i32 as isize);
        manager_news_person_name(ids, id, 5, &mut name);
        let g = club.gender_name() as i32;
        story_lang!(NEWS_TEXT_BUFFER, 0xa05ac4, g, g, club.addr() + club::SHORT_NAME, name.as_ptr()); // "<club> offer <name> the position of manager"
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        manager_news_link_person(out, &name, id, ids);
        exe::text_add_link(out, club.name_addr() as *const u8, 0x7d5, club);
        return;
    }
    covered!("sx14_5 job offer body");
    let (id, ids) = (slot(0), [slot(1), slot(2), slot(3)]);
    let (from, to, job) = (club_at(slot(4) as i32 as isize), club_at(slot(5) as i32 as isize), slot(6));
    manager_news_person_name(ids, id, 1, &mut name);
    let template = if job == 0xb || job == 0xf || job == 0xd { 0xa05900 } else { 0xa059e8 };
    let (gf, gt) = (from.gender_name() as i32, to.gender_name() as i32);
    story_lang!(NEWS_TEXT_BUFFER, template, gt, gt, gf, gf, to.name_addr(), from.name_addr(), name.as_ptr());
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    manager_news_link_person(out, &name, id, ids);
    exe::text_add_link(out, from.name_addr() as *const u8, 0x7d5, from);
    exe::text_add_link(out, to.name_addr() as *const u8, 0x7d5, to);
}

/// Writes the headline or body of the board's reaction to a released player or a blocked free transfer (news 0x1778).
///
/// `news_board_release_reaction_text(news, body, out)`: slots 0 the player, 1..3 his name ids, 4 the club, 5 the
/// reaction flags. Headline (name in mode 5, 100 as the gender): 0x800 "Board block <name> departure" (0xa06020), 0x400
/// "Board shocked by release of <name>" (0xa05fe0), 1 "Board upset by release of <name>" (0xa05fa4), else "Board
/// surprised at <name> departure" (0xa05f64); the player's link (0x7da). Body (name in mode 1): 0x800 with 0x200
/// 0xa05eac, else 0xa05e00 (100, the club's gender and name, the player's name); 0x400 0xa05d18; 1 0xa05c84; 0x200
/// 0xa05bb4; else 0xa05b28 (the club's gender and name, the player's name); the player's link and the club's (0x7d5).
/// Original: `news_board_release_reaction_text` (0x6a0ad0, manager_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn news_board_release_reaction_text(_this: usize, news: usize, body: u32, out: usize) {
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    let mut name = [0u8; 400];
    let (id, ids) = (slot(0), [slot(1), slot(2), slot(3)]);
    if body == 0 {
        covered!("sx14_5 release reaction headline");
        let flags = slot(5);
        manager_news_person_name(ids, id, 5, &mut name);
        let template = if flags & 0x800 != 0 {
            0xa06020 // "Board block <name> departure"
        } else if flags & 0x400 != 0 {
            0xa05fe0 // "Board shocked by release of <name>"
        } else if flags & 1 != 0 {
            0xa05fa4 // "Board upset by release of <name>"
        } else {
            0xa05f64 // "Board surprised at <name> departure"
        };
        story_lang!(NEWS_TEXT_BUFFER, template, 100, name.as_ptr());
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        manager_news_link_person(out, &name, id, ids);
        return;
    }
    covered!("sx14_5 release reaction body");
    let (club, flags) = (club_at(slot(4) as i32 as isize), slot(5));
    manager_news_person_name(ids, id, 1, &mut name);
    let g = club.gender_name() as i32;
    let n = name.as_ptr();
    if flags & 0x800 != 0 {
        let template = if flags & 0x200 != 0 { 0xa05eac } else { 0xa05e00 };
        story_lang!(NEWS_TEXT_BUFFER, template, 100, g, g, club.name_addr(), n);
    } else {
        let template = if flags & 0x400 != 0 {
            0xa05d18
        } else if flags & 1 != 0 {
            0xa05c84
        } else if flags & 0x200 != 0 {
            0xa05bb4
        } else {
            0xa05b28
        };
        story_lang!(NEWS_TEXT_BUFFER, template, g, g, club.name_addr(), n);
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    manager_news_link_person(out, &name, id, ids);
    exe::text_add_link(out, club.name_addr() as *const u8, 0x7d5, club);
}

/// Comparer for `news_job_offer_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_news_job_offer_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_NEWS_JOB_OFFER_TEXT);
    compare_text_writer(out, || o(this, news, body, out), |t| news_job_offer_text(this, news, body, t),
                        || format!("news_job_offer_text(news {:#x}, body {})", news, body));
}

/// Comparer for `news_board_release_reaction_text`: the text side by side (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_news_board_release_reaction_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_NEWS_BOARD_RELEASE_REACTION_TEXT);
    compare_text_writer(out, || o(this, news, body, out), |t| news_board_release_reaction_text(this, news, body, t),
                        || format!("news_board_release_reaction_text(news {:#x}, body {})", news, body));
}

// --- sxB_1: the headline and body of a retirement news item (player_regen.cpp) ---

/// The slots of news item (4, 0xbba), a person's retirement, that its text writer reads. Slot 10 is not read.
struct RetirementSlots {
    /// Slot 0: the person's id; slots 1..3: his name ids.
    id: u32,
    names: [u32; 3],
    /// Slot 4: the reason (8 a recurring injury, 0x10 money, 0x20 immediate).
    reason: u8,
    /// Slot 5: the retirement was announced (not a shock) [inference].
    announced: u8,
    /// Slot 6: the club id (−1 none) and slot 7 the id of the nation he was capped by (−1 none).
    club: i32,
    nation: i32,
    /// Slot 8: his job at the club (the `staff::JOB_FOR_CLUB` codes), passed to the job name routines.
    job: u8,
    /// Slot 9: he is an international; slot 11: he stays in football; slot 12: his age; slot 13: he retires from a
    /// staff job; slot 14: that job is not his own [inference].
    international: bool,
    stays: bool,
    age: i8,
    staff_job: bool,
    other_job: bool,
}

impl RetirementSlots {
    unsafe fn read(news: usize) -> Self {
        let s = |k: u32| exe::newsitem_get_slot(news, k);
        RetirementSlots {
            id: s(0),
            names: [s(1), s(2), s(3)],
            reason: s(4) as u8,
            announced: s(5) as u8,
            club: s(6) as i32,
            nation: s(7) as i32,
            job: s(8) as u8,
            international: s(9) as u8 != 0,
            stays: s(11) != 0,
            age: s(12) as i8,
            staff_job: s(13) != 0,
            other_job: s(14) != 0,
        }
    }
    fn person(&self) -> Staff {
        unsafe { staff_at(self.id as i32 as isize) }
    }
}

/// The club (gender byte, name) and the nation (gender byte, name) of a retirement text; the nation's name is at +4.
unsafe fn retirement_club(id: i32) -> (i32, usize) {
    let c = club_at(id as isize);
    (c.gender_name() as i8 as i32, c.addr() + club::NAME)
}

unsafe fn retirement_nation(id: i32) -> (i32, usize) {
    let n = Nation(nation_by_id(id as usize));
    (n.gender_name() as i8 as i32, n.addr() + 4) // the nation's name
}

/// The body of a staff member's retirement (slot 13 set, slot 14 clear): with a club 0xa6e09c (the club and the job's
/// name, `database_get_job_name`), else with a nation the same template with the nation, else with a job 0xa6e04c
/// ("Ex <job>"), else 0xa6e000 with the job name of 0.
unsafe fn retirement_staff_body(r: &RetirementSlots, name: usize, gender: &mut i8) {
    let buf = NEWS_TEXT_BUFFER;
    if r.club != -1 || r.nation != -1 {
        let job = exe::database_get_job_name(r.job as u32, 0, 0, gender);
        let (g, place) = if r.club != -1 { retirement_club(r.club) } else { retirement_nation(r.nation) };
        let jg = *gender as i32;
        story_lang!(buf, 0xa6e09c, g, g, jg, jg, g, g, jg, jg, place, job, name, place, job);
    } else {
        let job = exe::database_get_job_name(r.job as u32, 0, 0, gender);
        let jg = *gender as i32;
        story_lang!(buf, if r.job != 0 { 0xa6e04c } else { 0xa6e000 }, jg, jg, job, name);
    }
}

/// The body of an international who stays in football (slots 9 and 11): capped by a nation and at a club, a coaching
/// job (`database_get_coaching_job_name`, the job not 0, 0x10 or 0xb) 0xa6df18, else by a draw (`exe::utils_random(2)`)
/// a coaching role 0xa6de5c or a management position 0xa6dd98; without a club, a job (not 0, 0x10, 0xb, 0xc, 0xf or
/// 0xd) 0xa6dcd8, else 0xa6dc18; without a nation, "Former International" with a job 0xa6db74, else 0xa6dad0.
unsafe fn retirement_international_stays_body(r: &RetirementSlots, name: usize, gender: &mut i8) {
    let buf = NEWS_TEXT_BUFFER;
    let plain_job = matches!(r.job, 0 | 0x10 | 0xb);
    if r.nation != -1 {
        let (ng, nation) = retirement_nation(r.nation);
        if r.club != -1 {
            if !plain_job {
                let job = database_get_coaching_job_name(r.job as u32, gender as *mut i8 as usize);
                let (cg, club) = retirement_club(r.club);
                let jg = *gender as i32;
                story_lang!(buf, 0xa6df18, ng, ng, jg, jg, cg, cg, nation, name, job, club);
            } else if exe::utils_random(2) != 0 {
                story_lang!(buf, 0xa6de5c, ng, ng, nation, name);
            } else {
                story_lang!(buf, 0xa6dd98, ng, ng, nation, name);
            }
        } else if !plain_job && !matches!(r.job, 0xc | 0xf | 0xd) {
            let job = database_get_coaching_job_name(r.job as u32, gender as *mut i8 as usize);
            let jg = *gender as i32;
            story_lang!(buf, 0xa6dcd8, ng, ng, jg, jg, nation, name, job);
        } else {
            story_lang!(buf, 0xa6dc18, ng, ng, nation, name);
        }
    } else if !plain_job {
        let job = database_get_coaching_job_name(r.job as u32, gender as *mut i8 as usize);
        let jg = *gender as i32;
        story_lang!(buf, 0xa6db74, jg, jg, name, job);
    } else {
        story_lang!(buf, 0xa6dad0, name);
    }
}

/// The body of an announced retirement (slot 5 set): a staff member's (`retirement_staff_body`); else one who stays in
/// football: an international (`retirement_international_stays_body`), or one with a club job
/// (`staff::JOB_FOR_CLUB` not 0 or 0x10) who keeps it 0xa6da38 (the coaching job's name), else 0xa6d9ac; else an
/// international capped by a nation, at a club 0xa6d900, without one 0xa6d870; else the plain text 0xa6e164.
unsafe fn retirement_announced_body(r: &RetirementSlots, name: usize, gender: &mut i8) {
    let buf = NEWS_TEXT_BUFFER;
    if r.staff_job && !r.other_job {
        retirement_staff_body(r, name, gender);
    } else if r.stays {
        if r.international {
            retirement_international_stays_body(r, name, gender);
        } else if !matches!(r.person().job_for_club(), 0 | 0x10) {
            let job = database_get_coaching_job_name(r.job as u32, gender as *mut i8 as usize);
            let jg = *gender as i32;
            story_lang!(buf, 0xa6da38, jg, jg, name, job);
        } else {
            story_lang!(buf, 0xa6d9ac, name);
        }
    } else if r.international && r.nation != -1 {
        let (ng, nation) = retirement_nation(r.nation);
        if r.club != -1 {
            let (cg, club) = retirement_club(r.club);
            story_lang!(buf, 0xa6d900, cg, cg, ng, ng, club, nation, name);
        } else {
            story_lang!(buf, 0xa6d870, ng, ng, nation, name);
        }
    } else {
        story_lang!(buf, 0xa6e164, name);
    }
}

/// The body of a sudden retirement (slot 5 clear): reason 0x10 he cannot support himself (age under 27, 0xa6d7d4) or
/// his family (0xa6d734); reason 0x20 with a job 10, 8, 6, 9, 1, 2, 3 or 4: the club must find a new one (0xa6d65c, the
/// job's name; without a club 0xa6d5f0); otherwise a staff member with a job (slot 13, the job not 0, 0x10 or 0xb): an
/// international capped by a nation, at a club by his club job (`staff::JOB_FOR_CLUB` 0xc manager 0xa6d288, 0xd
/// assistant 0xa6d374, 0xf coach 0xa6d468, other 0xa6d550), without a club (0xc and 0xd 0xa6d038, 0xf 0xa6d0fc, other
/// 0xa6d1b4); a former international by his club job (0xc 0xa6cd78, 0xd 0xa6ce34, 0xf 0xa6cef8, other 0xa6cfb0); not
/// an international, with a club 0xa6ccb0 (the club and the job's name), else 0xa6cbf8; anyone else: an international
/// capped by a nation 0xa6d550, a former international 0xa6cfb0, else 0xa6cb84.
unsafe fn retirement_sudden_body(r: &RetirementSlots, name: usize, gender: &mut i8) {
    let buf = NEWS_TEXT_BUFFER;
    let club_job = || r.person().job_for_club();
    // "<country> International ... has announced his immediate retirement"
    let capped = |nation: i32| {
        let (ng, n) = retirement_nation(nation);
        story_lang!(buf, 0xa6d550, ng, ng, n, name);
    };
    if r.reason == 0x10 {
        story_lang!(buf, if r.age < 0x1b { 0xa6d7d4 } else { 0xa6d734 }, name);
    } else if r.reason == 0x20 && matches!(r.job, 0xa | 8 | 6 | 9 | 1 | 2 | 3 | 4) {
        let job = exe::database_get_job_name(r.job as u32, 0, 0, gender);
        if r.club != -1 {
            let (cg, club) = retirement_club(r.club);
            let jg = *gender as i32;
            story_lang!(buf, 0xa6d65c, cg, cg, jg, jg, name, club, job);
        } else {
            story_lang!(buf, 0xa6d5f0, name);
        }
    } else if r.staff_job && !matches!(r.job, 0 | 0x10 | 0xb) {
        if r.international {
            if r.nation != -1 {
                if r.club != -1 {
                    let tpl = match club_job() {
                        0xc => 0xa6d288, // "... as <club> Manager."
                        0xd => 0xa6d374, // "... as <club> Assistant Manager."
                        0xf => 0xa6d468, // "... as <club> Coach."
                        _ => return capped(r.nation),
                    };
                    let (ng, nation) = retirement_nation(r.nation);
                    let (cg, club) = retirement_club(r.club);
                    story_lang!(buf, tpl, ng, ng, cg, cg, nation, name, club);
                } else {
                    story_lang!(buf, match club_job() {
                        0xc | 0xd => 0xa6d038,
                        0xf => 0xa6d0fc,
                        _ => 0xa6d1b4,
                    }, name);
                }
            } else {
                story_lang!(buf, match club_job() {
                    0xc => 0xa6cd78,
                    0xd => 0xa6ce34,
                    0xf => 0xa6cef8,
                    _ => 0xa6cfb0,
                }, name);
            }
        } else {
            let job = exe::database_get_job_name(r.job as u32, 0, 0, gender);
            let jg = *gender as i32;
            if r.club != -1 {
                let (cg, club) = retirement_club(r.club);
                story_lang!(buf, 0xa6ccb0, cg, cg, jg, jg, name, club, job);
            } else {
                story_lang!(buf, 0xa6cbf8, jg, jg, name, job);
            }
        }
    } else if r.international {
        if r.nation != -1 {
            capped(r.nation);
        } else {
            story_lang!(buf, 0xa6cfb0, name);
        }
    } else {
        story_lang!(buf, 0xa6cb84, name);
    }
}

/// The body of a retirement through a recurring injury (reason 8): an international capped by a nation, at club id 1
/// the plain text (the original compares the club id with 1, not −1), else with a club job (`staff::JOB_FOR_CLUB` not
/// 0, 0x10 or 0xb) 0xa6ca34 (the job's name) or 0xa6c958; a former international 0xa6c88c with the nation record
/// before the table (id −1, as the original); not an international, with a club job (`staff::CLUB_JOB`) 0xa6c7d4 with
/// the club of slot 6, else the plain text 0xa6c744.
unsafe fn retirement_injury_body(r: &RetirementSlots, name: usize, gender: &mut i8) {
    let buf = NEWS_TEXT_BUFFER;
    if r.international {
        if r.nation != -1 {
            if r.club == 1 {
                // the original's test (1 for −1) falls through to the plain text
                story_lang!(buf, 0xa6c744, name);
            } else {
                let (ng, nation) = retirement_nation(r.nation);
                let (cg, club) = retirement_club(r.club);
                if !matches!(r.person().job_for_club(), 0 | 0x10 | 0xb) {
                    let job = exe::database_get_job_name(r.job as u32, 0, 0, gender);
                    let jg = *gender as i32;
                    story_lang!(buf, 0xa6ca34, cg, cg, ng, ng, jg, jg, cg, cg, club, nation, name, job, club);
                } else {
                    story_lang!(buf, 0xa6c958, ng, ng, cg, cg, nation, club, name);
                }
            }
        } else {
            let (ng, nation) = retirement_nation(-1);
            story_lang!(buf, 0xa6c88c, ng, ng, nation, name);
        }
    } else if !r.person().club_job().is_null() {
        let (cg, club) = retirement_club(r.club);
        story_lang!(buf, 0xa6c7d4, cg, cg, club, name);
    } else {
        story_lang!(buf, 0xa6c744, name);
    }
}

/// Builds the headline or body text of the news that a person retires (news item (4, 0xbba)).
///
/// `player_regen_write_retirement_news_text(news, body, out)`: the slots in `RetirementSlots`. Headline: the short name
/// (`exe::database_format_name_from_ids`, 0x190 bytes, style 5): reason 8 "retires due to injury" 0xa6e1b8, else an
/// announced retirement "retires" 0xa6e224, else "Shock retirement of" 0xa6e1f0. Body (the full name, style 1): reason
/// 8 `retirement_injury_body`; otherwise the plain text 0xa6e164 is written first, then an announced retirement
/// `retirement_announced_body` or a sudden one `retirement_sudden_body` replaces it. The job names write their gender
/// into the byte that held slot 5 (12 for the body of a sudden or an injury retirement): the coaching job name only
/// writes it in language 4, so elsewhere the template gets that slot's byte. The text goes into the shared buffer
/// 0xde1f64 and the Text (`exe::text_set_string`); the name links to the person (0x7d7) when the name ids still match
/// (`exe::database_staff_matches_names`).
/// Original: `player_regen_write_retirement_news_text` (0x7a9650, player_regen.cpp, stdcall, ret 0xc). Defects of the
/// original: an injured international with a nation at club id 1 gets the plain text (the test compares with 1, not
/// −1); a former injured international reads the gender and name of the nation record before the table (id −1); the
/// club texts read club id −1's record when slot 6 is −1.
pub(crate) unsafe extern "stdcall" fn player_regen_write_retirement_news_text(news: usize, body: u32, out: usize) {
    let r = RetirementSlots::read(news);
    let mut name = [0u8; 0x190];
    let nm = name.as_ptr() as usize;
    let buf = NEWS_TEXT_BUFFER;
    if body == 0 {
        exe::database_format_name_from_ids(r.names[0], r.names[1], r.names[2], name.as_mut_ptr(), 0x190, 5, r.id);
        covered!("sxB_1 retirement headline");
        let tpl = if r.reason == 8 {
            0xa6e1b8 // "... retires due to injury"
        } else if r.announced != 0 {
            0xa6e224 // "... retires"
        } else {
            0xa6e1f0 // "Shock retirement of ..."
        };
        story_lang!(buf, tpl, nm);
    } else {
        exe::database_format_name_from_ids(r.names[0], r.names[1], r.names[2], name.as_mut_ptr(), 0x190, 1, r.id);
        covered!("sxB_1 retirement body");
        if r.reason == 8 {
            let mut gender = r.age; // the byte that held slot 12
            retirement_injury_body(&r, nm, &mut gender);
        } else {
            story_lang!(buf, 0xa6e164, nm);
            if r.announced != 0 {
                let mut gender = r.announced as i8; // the byte that held slot 5
                retirement_announced_body(&r, nm, &mut gender);
            } else {
                let mut gender = r.age;
                retirement_sudden_body(&r, nm, &mut gender);
            }
        }
    }
    exe::text_set_string(out, buf as *const u8);
    if exe::database_staff_matches_names(r.person(), r.names[0], r.names[1], r.names[2], 0usize) != 0 {
        exe::text_add_link(out, name.as_ptr(), 0x7d7, r.person());
    }
}

/// Comparer for `player_regen_write_retirement_news_text` (`compare_text_writer`).
pub(crate) unsafe extern "stdcall" fn compare_player_regen_write_retirement_news_text(news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "stdcall" fn(usize, u32, usize)>(IDX_PLAYER_REGEN_WRITE_RETIREMENT_NEWS_TEXT);
    compare_text_writer(out, || o(news, body, out), |t| player_regen_write_retirement_news_text(news, body, t),
        || format!("player_regen_write_retirement_news_text(body {}, reason {:#x})", body, exe::newsitem_get_slot(news, 4) as u8));
}

// --- sx09c_9: the text of the further ban news (discipline.cpp) ---

/// The templates of a further ban by points, yellow cards and yellow cards in successive matches: `[one match, N
/// matches, a ban in days]`.
const FURTHER_BAN_POINTS: [u32; 3] = [0x9c31e0, 0x9c3130, 0x9c1c40];
const FURTHER_BAN_YELLOWS: [u32; 3] = [0x9c2a98, 0x9c29e0, 0x9c18c0];
const FURTHER_BAN_SUCCESSIVE_YELLOWS: [u32; 3] = [0x9c2928, 0x9c285c, 0x9c1808];

/// The templates of a further ban for a match (a yellow card in it, a sending-off, misconduct): `[one match, N matches,
/// days]` × `[the club's win, defeat, draw]`.
const FURTHER_BAN_YELLOW_IN_MATCH: [[u32; 3]; 3] =
    [[0x9c303c, 0x9c2e40, 0x9c2c44], [0x9c2f34, 0x9c2d38, 0x9c2b3c], [0x9c1b4c, 0x9c1a58, 0x9c1964]];
const FURTHER_BAN_SENT_OFF: [[u32; 3]; 3] =
    [[0x9c2770, 0x9c2588, 0x9c239c], [0x9c2674, 0x9c2488, 0x9c229c], [0x9c1718, 0x9c1624, 0x9c1530]];
const FURTHER_BAN_MISCONDUCT: [[u32; 3]; 3] =
    [[0x9c21b0, 0x9c1fc8, 0x9c1ddc], [0x9c20b4, 0x9c1ec8, 0x9c1cdc], [0x9c1444, 0x9c1358, 0x9c126c]];

/// The template sentence of a further ban (the body without the appeal note) into `tp`: the count picks the row (1
/// one match, ≥ 0 N matches, below 0 days) and the kind the template (`FURTHER_BAN_*`: 0 points, 1 yellow cards, or
/// with number 1 a yellow card in a match, 2 a sending-off, 3 misconduct, 4 yellow cards in successive matches; a match
/// form by the club's result). The scope text (`Discipline::get_scope_text` of the four rule sets, appeal pending 0,
/// form 5 for one match, else 6) is only formatted for a ban in matches; a ban in days passes 0x64 first and, in place
/// of the scope's gender, the appeal byte (slot 0), with the scope buffer never written (the copy's is empty). Then
/// the clubs' short genders (match forms), the name, the count (N matches), the scope, and the number (plain forms)
/// or the club, the score and the opponent (match forms). Returns false when the kind has no template (the original
/// leaves the buffer unwritten).
unsafe fn further_ban_sentence(this: usize, b: &FurtherBan, np: usize, sp: usize, tp: usize) -> bool {
    let fmt = news_text_format();
    let scope_text: unsafe extern "thiscall" fn(usize, *const u8, usize, u32, u32, u32) -> i8 = core::mem::transmute(FN_DISCIPLINE_GET_SCOPE_TEXT);
    let mut scope = [0u8; 0x64];
    let scp = scope.as_mut_ptr() as usize;
    let row = if b.count < 0 { 2 } else if b.count == 1 { 0 } else { 1 };
    let mut a = BanArgs::new();
    if row == 2 {
        a.push(0x64);
        a.gender(b.appealed as i8);
    } else {
        a.gender(scope_text(this, b.rules.as_ptr(), scp, 0x64, 0, if row == 0 { 5 } else { 6 }));
    }
    let (g1, g2) = b.m.goals();
    let result = if g1 > g2 { 0 } else if g1 < g2 { 1 } else { 2 };
    let (template, match_form) = match b.kind {
        0 => (FURTHER_BAN_POINTS[row], false),
        1 if b.number == 1 => (FURTHER_BAN_YELLOW_IN_MATCH[row][result], true),
        1 => (FURTHER_BAN_YELLOWS[row], false),
        4 => (FURTHER_BAN_SUCCESSIVE_YELLOWS[row], false),
        2 => (FURTHER_BAN_SENT_OFF[row][result], true),
        3 => (FURTHER_BAN_MISCONDUCT[row][result], true),
        _ => return false,
    };
    let (c1, c2) = (Club(b.m.club()), Club(b.m.opponent()));
    if match_form {
        a.gender(c1.short_gender_name() as i8);
        a.gender(c2.short_gender_name() as i8);
    }
    a.push(np);
    if row == 1 {
        a.push(b.count as i32 as usize);
    }
    a.push(scp);
    if match_form {
        a.push(c1.addr() + club::SHORT_NAME);
        a.push(sp);
        a.push(c2.addr() + club::SHORT_NAME);
    } else {
        a.push(b.number as i32 as usize);
    }
    covered!("sx09c_9 further ban template");
    let v = a.v;
    fmt(tp, template as usize, v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], v[11], v[12]);
    true
}

/// The slots of a further ban news item (0x7d3) that its writer reads: 0 the appeal made, 2 the count (matches; below
/// 0 a ban in days), 3 the days, 6..9 the rule sets, 10 the kind, 11 the number, 12 the appeal pending; slots 1 and 13
/// are read and dropped, 4, 5 and 14..16 skipped; from slot 17 the person (`read_staff_name_ref_from_news`), then,
/// past the match flag (not read), the match record (`read_match_record_from_news`, always read).
struct FurtherBan {
    appealed: u8,
    count: i8,
    days: i16,
    rules: [u8; 4],
    kind: u8,
    number: i8,
    pending: u32,
    person: [u8; 0x18],
    m: BanMatch,
}

impl FurtherBan {
    unsafe fn read(news: usize) -> Self {
        let slot = |k: u32| exe::newsitem_get_slot(news, k);
        let appealed = slot(0) as u8;
        slot(1);
        let count = slot(2) as u8 as i8;
        let days = slot(3) as u16 as i16;
        let rules = [slot(6) as u8, slot(7) as u8, slot(8) as u8, slot(9) as u8];
        let kind = slot(10) as u8;
        let number = slot(11) as u8 as i8;
        let pending = slot(12);
        slot(13);
        let mut b = FurtherBan { appealed, count, days, rules, kind, number, pending, person: [0; 0x18], m: BanMatch([0; 0x20]) };
        b.person[0x10..].copy_from_slice(&BAN_DEFAULT_DATE);
        b.m.0[..8].copy_from_slice(&BAN_DEFAULT_DATE);
        let mut next: u8 = 17;
        exe::read_staff_name_ref_from_news(news, &mut next, b.person.as_mut_ptr());
        next = next.wrapping_add(1);
        exe::read_match_record_from_news(news, &mut next, b.m.0.as_mut_ptr());
        b
    }
    /// The person's name ids and staff id (four dwords of the name reference).
    unsafe fn ids(&self) -> (u32, u32, u32, u32) {
        let p = self.person.as_ptr() as usize;
        (read_u32(p), read_u32(p + 4), read_u32(p + 8), read_u32(p + 0xc))
    }
}

/// Writes the headline or the body of the news that a player got a further ban (news item 0x7d3).
///
/// `Discipline::write_further_ban_news_text(news, body, out)`: the slots in `FurtherBan`. With an appeal pending (slot
/// 12) the main ban writer writes it (`write_ban_news_text`). The person's link holds when his names still match
/// (`exe::database_staff_matches_names`, with the date of the name reference), the score's when the fixture still
/// matches (`exe::match_stats_fixture_entry_matches`). Headline (the name in mode 5, 0xc8 bytes): "banned for one
/// match" 0x9c1230, "for <n> matches" 0x9c11e4 or, in days, "for <length>" 0x9c1198 (`format_duration_text`, 0x1e
/// bytes), and the person's link (0x7d9). Body (the name in mode 1): the score "<more>-<fewer>" (0x9c116c), the
/// sentence of `further_ban_sentence`, "You have appealed..." (0x9b8f68) after a blank line when the appeal was made,
/// into the shared buffer (`FN_CRT_SPRINTF`, "%s\n\n%s" or "%s"); the links of the person, the two clubs' short names
/// (0x7d5, always: the match record is always read) and the score (0x7d3).
/// Original: `Discipline::write_further_ban_news_text` (0x55b8b0, discipline.cpp, thiscall, ret 0xc). Defects of the
/// original: a further ban in days formats the template with the scope buffer it never wrote (stack garbage) and the
/// appeal byte as the scope's gender; a kind above 4 hands over the template buffer it never wrote. The copy writes
/// an empty scope, or an empty sentence, and its comparer leaves the text out in those cases.
pub(crate) unsafe extern "thiscall" fn write_further_ban_news_text(this: usize, news: usize, body: u32, out: usize) {
    let b = FurtherBan::read(news);
    if b.pending != 0 {
        covered!("sx09c_9 further ban with an appeal pending");
        write_ban_news_text(this, news, body, out);
        return;
    }
    let fmt = news_text_format();
    let (first, second, common, id) = b.ids();
    let staff = staff_at(id as i32 as isize);
    let person_ok = exe::database_staff_matches_names(staff, first, second, common, b.person.as_ptr() as usize + 0x10) != 0;
    let m = &b.m;
    let fixture_ok = exe::match_stats_fixture_entry_matches(read_usize(G_MATCH_STATS), m.fixture() as i32, read_i32(m.at(0x11)),
        read_i32(m.at(0x15)), read_i32(m.at(0)), read_i32(m.at(2))) != 0;
    let mut name = [0u8; 0xc8];
    let np = name.as_ptr() as usize;
    if body == 0 {
        exe::database_format_name_from_ids(first, second, common, name.as_mut_ptr(), 0xc8, 5, id);
        covered!("sx09c_9 further ban headline");
        if b.count > -1 {
            if b.count == 1 {
                fmt(NEWS_TEXT_BUFFER, 0x9c1230, np); // "<name> banned for one match"
            } else {
                fmt(NEWS_TEXT_BUFFER, 0x9c11e4, np, b.count as i32); // "<name> banned for <n> matches"
            }
        } else {
            let mut length = [0u8; 0x20];
            format_duration_text(b.days as i32, length.as_mut_ptr() as usize, 0x1e, 0);
            fmt(NEWS_TEXT_BUFFER, 0x9c1198, np, length.as_ptr() as usize); // "<name> banned for <length>"
        }
        exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
        if person_ok {
            exe::text_add_link(out, name.as_ptr(), 0x7d9, staff);
        }
        return;
    }
    exe::database_format_name_from_ids(first, second, common, name.as_mut_ptr(), 0xc8, 1, id);
    covered!("sx09c_9 further ban body");
    let mut score = [0u8; 0xc];
    let sp = score.as_mut_ptr() as usize;
    let (g1, g2) = m.goals();
    fmt(sp, 0x9c116c, g1.max(g2) as i32, g1.min(g2) as i32); // "<more>-<fewer>"
    let mut text = [0u8; 0x3e8];
    let tp = text.as_mut_ptr() as usize;
    further_ban_sentence(this, &b, np, sp, tp);
    let crt_format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    if b.appealed != 0 {
        let mut appeal = [0u8; 0x1f4];
        fmt(appeal.as_mut_ptr() as usize, 0x9b8f68); // "You have appealed against this decision..."
        crt_format(NEWS_TEXT_BUFFER, 0x991948, tp, appeal.as_ptr() as usize); // "%s\n\n%s"
    } else {
        crt_format(NEWS_TEXT_BUFFER, 0x991944, tp); // "%s"
    }
    exe::text_set_string(out, NEWS_TEXT_BUFFER as *const u8);
    if person_ok {
        exe::text_add_link(out, name.as_ptr(), 0x7d9, staff);
    }
    let (c1, c2) = (Club(m.club()), Club(m.opponent()));
    exe::text_add_link(out, (c1.addr() + club::SHORT_NAME) as *const u8, 0x7d5, c1);
    exe::text_add_link(out, (c2.addr() + club::SHORT_NAME) as *const u8, 0x7d5, c2);
    if fixture_ok {
        exe::text_add_link(out, score.as_ptr(), 0x7d3, m.fixture() as usize);
    }
}

/// Comparer for `write_further_ban_news_text`: the text side by side (`compare_text_writer`). With an appeal pending
/// only the original runs (it calls the main ban writer, whose comparer checks it). The body of a ban in days or of a
/// kind above 4 is compared without its text (the original formats stack garbage there): only the links and the
/// generator.
pub(crate) unsafe extern "thiscall" fn compare_write_further_ban_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_FURTHER_BAN_NEWS_TEXT);
    let slot = |k: u32| exe::newsitem_get_slot(news, k);
    if slot(12) != 0 {
        o(this, news, body, out);
        return;
    }
    let what = || format!("write_further_ban_news_text(body {}, count {}, kind {})", body, slot(2) as u8 as i8, slot(10) as u8);
    if body == 0 || ((slot(2) as u8 as i8) >= 0 && slot(10) as u8 <= 4) {
        compare_text_writer(out, || o(this, news, body, out), |t| write_further_ban_news_text(this, news, body, t), what);
        return;
    }
    covered!("sx09c_9 further ban garbage text compared");
    let mut local = [0usize; 2];
    let lp = local.as_mut_ptr() as usize;
    let (_, _, same_rng, _, _) = crate::comparison::side_by_side(&crate::rng::STATE_REGIONS, || o(this, news, body, out),
        || crate::rng::without_counting(|| write_further_ban_news_text(this, news, body, lp)));
    let (mo, mr) = (text_contents(out).1, text_contents(lp).1);
    exe::drop_text(local.as_mut_ptr());
    SCOREBOARD.record(same_rng && mo == mr, || format!("{}: links original {:x?} rust {:x?}", what(), mo, mr));
}

// --- sxB_2: the media texts of a player who wants first team football and of a player's outburst (media.cpp) ---

/// The media is local when `nation` is the nation of the human manager on screen: his club's nation, or his own
/// nation without a club; never without a human.
unsafe fn media_is_local(nation: usize) -> bool {
    let human = Staff(read_usize(G_SCREEN_RECORDS_MANAGER + (read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300)));
    if human.is_null() {
        return false;
    }
    let job = human.club_job();
    if !job.is_null() { job.nation().addr() == nation } else { nation == human.nation().addr() }
}

/// The name of the media outlet a story quotes into `out`, returning its grammar mark: the pundit's name and mark
/// (`exe::punditlist_get_pundit_name`) when `pundit` is given; otherwise by the outlet type (1 national newspaper, 2
/// local newspaper, 3 national radio station, 4 local radio station, 5 magazine, 6 sports paper, other website), the
/// plain name when the media is local, else "<nationality> ..." with the adjective of `nation` (forms 0x16..0x1a,
/// `exe::nation_get_nationality_adjective`, 0x78 bytes); the mark is 1 for a magazine in language 8, else 0.
unsafe fn media_outlet_name(outlet: i32, pundit: Option<i32>, nation: usize, local: bool, out: usize) -> u8 {
    let mut mark = 0u8;
    if let Some(p) = pundit {
        exe::punditlist_get_pundit_name(read_usize(G_PUNDIT_LIST), outlet as u32, p as u32, out, &mut mark);
        return mark;
    }
    let (plain, form, foreign) = match outlet {
        1 => (0xa242cc, 0x16, 0xa24294), // national newspaper
        2 => (0xa24284, 0x17, 0xa24250), // local newspaper
        3 => (0xa24238, 0x18, 0xa24208), // national radio station
        4 => (0xa241f4, 0x18, 0xa241bc), // local radio station
        5 => (0xa241b0, 0x19, 0xa24184), // magazine
        6 => (0xa24174, 0x1a, 0xa24144), // sports paper
        _ => (0xa2413c, 0x1a, 0xa24110), // website
    };
    if local {
        story_lang!(out, plain);
    } else {
        let mut adjective = [0u8; 0x78];
        exe::nation_get_nationality_adjective(nation, adjective.as_mut_ptr() as usize, 0x78, form);
        story_lang!(out, foreign, 0x64, adjective.as_ptr());
    }
    if outlet == 5 { (exe::langlib_get_language() == 8) as u8 } else { 0 }
}

/// What the text writer of news item 0xbe8 (a player wants first team football) reads and prepares for both parts:
/// slots 0..3 the player (full and short names, 0x190), 4..7 the manager (short name), 8 the club, 9 the story flags,
/// 10 the variant, 11 the outlet type, 12 the pundit, 14 the player's position (`exe::write_position_name`, 200
/// bytes, its gender), 15 the case, 16 and 17 two ratings, 18 your reply, 19 the reassurance, 20 a promise made, 21
/// "surplus to requirements"; slot 13 is read and dropped. The outlet (`media_outlet_name`) uses the pundit when the
/// club, the outlet and the pundit are set, the club has a nation and the media is local.
struct WantsFirstTeam {
    player: NewsName,
    player_short: NewsName,
    manager: NewsName,
    club: Club,
    s: [i32; 22],
    position: [u8; 200],
    position_gender: u8,
    outlet: [u8; 0x1f4],
    outlet_gender: u8,
}

impl WantsFirstTeam {
    unsafe fn read(news: usize) -> Self {
        let s: [i32; 22] = core::array::from_fn(|k| exe::newsitem_get_slot(news, k as u32) as i32);
        let club = club_at(s[8] as isize);
        let player = NewsName::new(s[0] as u32, [s[1] as u32, s[2] as u32, s[3] as u32], 0x190, 1);
        let player_short = player.restyled(0x190, 5);
        let manager = NewsName::new(s[4] as u32, [s[5] as u32, s[6] as u32, s[7] as u32], 0x190, 5);
        let mut w = WantsFirstTeam { player, player_short, manager, club, s, position: [0; 200], position_gender: 0, outlet: [0; 0x1f4], outlet_gender: 0 };
        w.position_gender = exe::write_position_name(s[14] as u32, w.position.as_mut_ptr() as usize, 200, 1);
        let nation = club.nation().addr();
        let local = media_is_local(nation);
        let pundit = (s[8] != -1 && s[11] != -1 && s[12] != -1 && nation != 0 && local).then_some(s[12]);
        w.outlet_gender = media_outlet_name(s[11], pundit, nation, local, w.outlet.as_mut_ptr() as usize);
        w
    }
}

/// The story paragraph of case 0 into `para` (slot 9 bit 1, bit 4, else the variant of slot 10): the goalkeeper's
/// jersey competition (0xa58308), unease at the competitive atmosphere at the stadium (0xa581b0, the club's stadium
/// `club::STADIUM`), or restless as a squad player (variant 0 0xa57c24, 1 0xa57dd4, other 0xa57f98, with the position).
unsafe fn wants_first_team_story(w: &WantsFirstTeam, para: usize) {
    let c = w.club;
    let (cs, short) = club_short_name(c);
    let stadium = c.stadium();
    let (sg, ground) = (stadium.gender_name() as i8 as i32, stadium.addr() + stadium::NAME);
    let og = w.outlet_gender as i8 as i32;
    let pg = w.position_gender as i8 as i32;
    let (outlet, p, pos, ms) = (w.outlet.as_ptr(), w.player.ptr(), w.position.as_ptr(), w.manager.ptr());
    let flags = w.s[9] as u8;
    if flags & 1 != 0 {
        story_lang!(para, 0xa58308, og, og, cs, cs, outlet, p, short); // "... the first team goalkeeper's jersey ..."
    } else if flags & 4 != 0 {
        story_lang!(para, 0xa581b0, cs, cs, sg, sg, og, og, short, p, ground, outlet); // "... unease at the furiously competitive atmosphere ..."
    } else {
        match w.s[10] {
            0 => story_lang!(para, 0xa57c24, 0x64, sg, sg, cs, cs, og, og, p, ground, short, outlet, ms),
            1 => story_lang!(para, 0xa57dd4, og, og, cs, cs, pg, pg, sg, sg, outlet, short, pos, p, ground, ms),
            _ => story_lang!(para, 0xa57f98, og, og, cs, cs, pg, pg, sg, sg, cs, cs, outlet, short, pos, p, ground, short, ms, p),
        }
    }
}

/// Your reply (slot 18, 1..3) into `reply`, false when none was written: when the player is the human manager on
/// screen (the original compares the player, not the manager), "You have indicated that ..." (1 part of your plans
/// 0xa57adc, 2 surplus 0xa57bc8 or learn to handle the pressure 0xa57b3c by slot 21, 3 you ignored the story
/// 0xa56dd4); otherwise the manager's (1 0xa57928, 2 0xa57a60 or 0xa579b0, 3 the press officer 0xa56c58).
unsafe fn wants_first_team_reply(w: &WantsFirstTeam, reply: usize) -> bool {
    let human = read_usize(G_SCREEN_RECORDS_MANAGER + (read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300));
    let (p, ms) = (w.player.ptr(), w.manager.ptr());
    let surplus = w.s[21] != 0;
    if staff_at(w.s[0] as isize).addr() == human {
        match w.s[18] {
            1 => story_lang!(reply, 0xa57adc, 0x64, p),
            2 => story_lang!(reply, if surplus { 0xa57bc8 } else { 0xa57b3c }, p),
            3 => story_lang!(reply, 0xa56dd4), // "You have chosen to ignore this story"
            _ => return false,
        }
    } else {
        match w.s[18] {
            1 => story_lang!(reply, 0xa57928, 0x64, 0x64, ms, p),
            2 => story_lang!(reply, if surplus { 0xa57a60 } else { 0xa579b0 }, 0x64, 0x64, ms, p),
            3 => {
                let g = w.club.gender_name() as i8 as i32;
                story_lang!(reply, 0xa56c58, g, g, w.club.addr() + club::SHORT_NAME, ms); // the press officer
            }
            _ => return false,
        }
    }
    true
}

/// The body of news item 0xbe8 by the case (slot 15): 2 your empty promises (with a promise and a reassurance 1..3
/// dismissed 0xa586fc; a rating above 25 unconvinced by your sincerity 0xa58688; else 0xa585c8); 1 your reassurance
/// (0xa58520 first with a reassurance of 1 or 2, then by the second rating: below 21 0xa58490, above 34 0xa58414, else
/// 0xa58520); 0 the story (`wants_first_team_story`) and, with a reply, your reply (`wants_first_team_reply`) after a
/// blank line; other cases leave the text unwritten. Links: the club's short and long names, the player's two names
/// and the manager when the names match.
unsafe fn wants_first_team_body(w: &WantsFirstTeam, t: &mut MediaText) {
    let (lg, long) = club_long_name(w.club);
    let p = w.player.ptr();
    covered!("sxB_2 wants first team body");
    match w.s[15] {
        2 => {
            if w.s[20] != 0 && matches!(w.s[19], 1 | 2 | 3) {
                story_lang!(t.buf(), 0xa586fc, lg, lg, p, long); // "... angrily dismissed your empty promises ..."
            } else if w.s[16] > 0x19 {
                story_lang!(t.buf(), 0xa58688, p);
            } else {
                story_lang!(t.buf(), 0xa585c8, lg, lg, p, long);
            }
        }
        1 => {
            if matches!(w.s[19], 1 | 2) {
                story_lang!(t.buf(), 0xa58520, lg, lg, p, long); // overwritten below, as in the original
            }
            if w.s[17] < 0x15 {
                story_lang!(t.buf(), 0xa58490, p);
            } else if w.s[17] > 0x22 {
                story_lang!(t.buf(), 0xa58414, p);
            } else {
                story_lang!(t.buf(), 0xa58520, lg, lg, p, long);
            }
        }
        0 => {
            let mut para = [0u8; 0x1388];
            let mut reply = [0u8; 0x1388];
            wants_first_team_story(w, para.as_mut_ptr() as usize);
            if w.s[18] == 0 {
                story_crt!(t.buf(), 0x991944, para.as_ptr()); // "%s"
            } else if wants_first_team_reply(w, reply.as_mut_ptr() as usize) {
                story_crt!(t.buf(), 0x991948, para.as_ptr(), reply.as_ptr()); // "%s\n\n%s"
            } else {
                t.unset(); // the original joins its unwritten reply buffer
            }
        }
        _ => t.unset(),
    }
    t.set();
    t.link_club_short(w.club);
    t.link(long, 0x7d5, w.club.addr());
    if w.player.matches() {
        w.player.link(t);
        w.player_short.link(t);
    }
    if w.manager.matches() {
        w.manager.link(t);
    }
}

/// The headline of news item 0xbe8 (the player's short name, 0x190, style 5): case 0 "desperate to play" (variant
/// set) or "wants first team football", 1 "thanks his manager", 2 "unconvinced by his manager"; other cases leave it
/// unwritten. The name links to the player when the names match.
unsafe fn wants_first_team_headline(w: &WantsFirstTeam, t: &mut MediaText) {
    let short = w.player.restyled(0x190, 5);
    let tpl = match w.s[15] {
        0 if w.s[10] != 0 => 0xa57878, // "... desperate to play"
        0 => 0xa57838, // "... wants first team football"
        1 => 0xa578b0, // "... thanks his manager"
        2 => 0xa578e8, // "... unconvinced by his manager"
        _ => 0,
    };
    covered!("sxB_2 wants first team headline");
    if tpl != 0 {
        story_lang!(t.buf(), tpl, short.ptr());
    } else {
        t.unset();
    }
    t.set();
    if short.matches() {
        short.link(t);
    }
}

/// Writes the headline or body of news item 0xbe8, where a player wants first team football, with your reply and his
/// reaction (`WantsFirstTeam`, `wants_first_team_body`, `wants_first_team_headline`).
/// Original: `Media::write_wants_first_team_news_text` (0x75a940, media.cpp, thiscall, ret 0xc). Defects of the
/// original: a case other than 0..2, or case 0 with a reply other than 1..3, hands the Text a buffer it never wrote;
/// your reply compares the player, not the manager, with the human manager.
pub(crate) unsafe extern "thiscall" fn write_wants_first_team_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let w = WantsFirstTeam::read(news);
    let mut t = MediaText::new(out);
    if body != 0 {
        wants_first_team_body(&w, &mut t);
    } else {
        wants_first_team_headline(&w, &mut t);
    }
}

/// Comparer for `write_wants_first_team_news_text` (`compare_media_text_writer`, the case in slot 15).
pub(crate) unsafe extern "thiscall" fn compare_write_wants_first_team_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_WANTS_FIRST_TEAM_NEWS_TEXT);
    compare_media_text_writer("write_wants_first_team_news_text", news, body, 15, out, || o(this, news, body, out), |t| write_wants_first_team_news_text(this, news, body, t));
}

/// What the text writer of news item 0xbd9 (a player's outburst) reads and prepares: slots 0..3 the player, 4 the
/// club, 5 the captain, 6 the kind (0x52 the lack of service), 7 the media story, 8 the assistant manager's report, 10
/// your reply, 11..14 the assistant (id and names), 15 the match flag; with a match its record
/// (`read_match_record_from_news`, the slot index moving on) and one more slot; then the outlet type and the pundit
/// (slot 9 is skipped). The media nation is the club's, or, for the lack of service and a draw (`exe::utils_random(2)`)
/// when the player's nation has a reputation above 5000, the player's. The outlet uses the pundit when the club has a
/// nation, the outlet and the pundit are set and the media is local (for the media nation); the club's manager is
/// `club::MANAGER` (0 none).
struct Outburst {
    player: [u32; 4],
    club: Club,
    captain: u8,
    kind: i32,
    media: u32,
    assistant_report: u32,
    reply: u32,
    assistant: [i32; 4],
    has_match: bool,
    m: BanMatch,
    outlet: [u8; 0x1f4],
    outlet_gender: u8,
    manager: usize,
    human: usize,
}

impl Outburst {
    unsafe fn read(news: usize) -> Self {
        let slot = |k: u8| exe::newsitem_get_slot(news, k as u32);
        let player = [slot(0), slot(1), slot(2), slot(3)];
        let club_id = slot(4) as i32;
        let captain = slot(5) as u8;
        let kind = slot(6) as i32;
        let media = slot(7);
        let assistant_report = slot(8);
        let reply = slot(10);
        let assistant = [slot(11) as i32, slot(12) as i32, slot(13) as i32, slot(14) as i32];
        let has_match = slot(15) != 0;
        let mut m = BanMatch([0; 0x20]);
        m.0[..8].copy_from_slice(&BAN_DEFAULT_DATE);
        let mut next: u8 = 16;
        if has_match {
            exe::read_match_record_from_news(news, &mut next, m.0.as_mut_ptr());
            slot(next);
            next = next.wrapping_add(1);
        }
        let outlet_type = slot(next) as i32;
        let pundit = slot(next.wrapping_add(1)) as i32;
        let club = club_at(club_id as isize);
        let human = read_usize(G_SCREEN_RECORDS_MANAGER + (read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as i32 as usize).wrapping_mul(0x300));
        let mut nation = club.nation().addr();
        if kind == 0x52 && exe::utils_random(2) != 0 {
            let own = staff_at(player[0] as i32 as isize).nation();
            if own.reputation() > 0x1388 {
                nation = own.addr();
            }
        }
        let local = media_is_local(nation);
        let mut o = Outburst { player, club, captain, kind, media, assistant_report, reply, assistant, has_match, m, outlet: [0; 0x1f4], outlet_gender: 0, manager: 0, human };
        let pundit = (club.nation().addr() != 0 && outlet_type != -1 && pundit != -1 && local).then_some(pundit);
        o.outlet_gender = media_outlet_name(outlet_type, pundit, nation, local, o.outlet.as_mut_ptr() as usize);
        o.manager = club.manager().addr();
        o
    }
    unsafe fn name(&self, style: u32) -> NewsName {
        NewsName::new(self.player[0], [self.player[1], self.player[2], self.player[3]], 0x78, style)
    }
    /// The assistant reports and the human manages the club.
    fn report_to_human(&self) -> bool {
        self.assistant_report != 0 && self.human == self.manager
    }
}

/// The assistant manager's report on the player (slot 8 with an assistant id): as captain (strip him of the
/// captaincy) or not, his own words (slot 7: "Your assistant manager blames ...") or "Your assistant <name> believes
/// ...", with a match by the club's result (draw, win, defeat: the score and the opponent's long name), without one
/// "in the last match".
unsafe fn outburst_assistant_report(o: &Outburst, para: usize, p: usize, assistant: usize, score: usize) {
    let (g1, g2) = o.m.goals();
    let result = if g1 == g2 { 0 } else if g1 > g2 { 1 } else { 2 };
    let opponent = club_at(read_i32(o.m.at(0x15)) as isize);
    let (og, opp) = club_long_name(opponent);
    // [blames: draw, win, defeat, last match], [believes: draw, win, defeat, last match]
    let forms: [[usize; 4]; 2] = if o.captain != 0 {
        [[0xa27004, 0xa26f18, 0xa26e2c, 0xa26d84], [0xa26c6c, 0xa26b54, 0xa26a38, 0xa26954]]
    } else {
        [[0xa268a8, 0xa267fc, 0xa2674c, 0xa266d8], [0xa265fc, 0xa26520, 0xa26444, 0xa263a0]]
    };
    if o.media != 0 {
        if o.has_match {
            story_lang!(para, forms[0][result], 0x64, og, og, p, score, opp);
        } else {
            story_lang!(para, forms[0][3], 0x64, p);
        }
    } else if o.has_match {
        story_lang!(para, forms[1][result], og, og, assistant, p, score, opp);
    } else {
        story_lang!(para, forms[1][3], assistant, p);
    }
}

/// The body of news item 0xbd9 (the player's full name twice, 0x78, style 1; the score "%d-%d" of the match, more
/// first): the lack of service (with the media story 0xa271e0, else 0xa270f0); the assistant's report
/// (`outburst_assistant_report`, the assistant's full name, 0x190); else unhappy with his team-mates (captain: media
/// story 0xa262bc, else 0xa261d4; not captain 0xa260f8, else 0xa2601c). Then your reply, or his manager's when the
/// human does not manage the club (slot 10: 1 the player may have a point, 2 dealt with internally, other the empty
/// text 0xad9c64), after a blank line. Links: the player's two names when the names match, the assistant when set and
/// his names match, the club's short name, the club's nation (`exe::database_get_national_team`: its name, short name
/// and nationality adjectives of forms 0x16..0x1f), and with a match the score when the fixture matches and the
/// opponent's long name.
unsafe fn outburst_body(o: &Outburst, t: &mut MediaText) {
    let name = o.name(1);
    let name2 = o.name(1);
    let mut score = [0u8; 0x14];
    let sp = score.as_mut_ptr() as usize;
    if o.has_match {
        let (g1, g2) = o.m.goals();
        story_crt!(sp, 0x98c114, g1.max(g2) as i32, g1.min(g2) as i32); // "%d-%d"
    }
    let (cs, short) = club_short_name(o.club);
    let og = o.outlet_gender as i8 as i32;
    let (p, outlet) = (name.ptr(), o.outlet.as_ptr());
    let mut assistant = [0u8; 0x190];
    let mut para = [0u8; 0x1388];
    let pp = para.as_mut_ptr() as usize;
    let mut reply = [0u8; 0x1f4];
    covered!("sxB_2 outburst body");
    if o.kind == 0x52 {
        if o.media != 0 {
            story_lang!(pp, 0xa271e0, og, og, cs, cs, outlet, short, p, name2.ptr());
        } else {
            story_lang!(pp, 0xa270f0, cs, cs, og, og, short, p, outlet);
        }
    } else if o.assistant_report != 0 && o.assistant[0] > -1 {
        let [id, a, b, c] = o.assistant;
        exe::database_format_name_from_ids(a as u32, b as u32, c as u32, assistant.as_mut_ptr(), 0x190, 1, id as u32);
        outburst_assistant_report(o, pp, p, assistant.as_ptr() as usize, sp);
    } else {
        let tpl = match (o.captain != 0, o.media != 0) {
            (true, true) => 0xa262bc,
            (true, false) => 0xa261d4,
            (false, true) => 0xa260f8,
            (false, false) => 0xa2601c,
        };
        if o.media != 0 {
            story_lang!(pp, tpl, og, og, cs, cs, outlet, short, p);
        } else {
            story_lang!(pp, tpl, cs, cs, og, og, short, p, outlet);
        }
    }
    let rp = reply.as_mut_ptr() as usize;
    let mine = o.human == o.manager;
    match o.reply {
        1 => story_lang!(rp, if mine { 0xa25f7c } else { 0xa25eec }), // "... the player may have a point."
        2 => story_lang!(rp, if mine { 0xa25fc0 } else { 0xa25f28 }), // "... dealt with internally by the club."
        _ => story_crt!(rp, 0xad9c64),
    }
    story_crt!(t.buf(), 0x991948, pp, rp); // "%s\n\n%s"
    t.set();
    if name.matches() {
        name.link(t);
        name2.link(t);
    }
    if o.assistant[0] > -1 {
        let [id, a, b, c] = o.assistant;
        if exe::database_staff_matches_names(staff_at(id as isize), a as u32, b as u32, c as u32, 0usize) != 0 {
            t.link(assistant.as_ptr() as usize, 0x7d7, staff_at(id as isize).addr());
        }
    }
    t.link_club_short(o.club);
    let nation = o.club.nation();
    t.link(nation.addr() + 4, 0x7d5, exe::database_get_national_team(nation)); // the nation's name
    t.link(nation.addr() + nation::SHORT_NAME, 0x7d5, exe::database_get_national_team(nation));
    let mut adjective = [0u8; 0x78];
    for form in 0x16..=0x1f {
        exe::nation_get_nationality_adjective(nation, adjective.as_mut_ptr() as usize, 0x78, form);
        t.link(adjective.as_ptr() as usize, 0x7d5, exe::database_get_national_team(nation));
    }
    if o.has_match {
        let m = &o.m;
        if exe::match_stats_fixture_entry_matches(read_usize(G_MATCH_STATS), m.fixture() as i32, read_i32(m.at(0x11)),
            read_i32(m.at(0x15)), read_i32(m.at(0)), read_i32(m.at(2))) != 0 {
            t.link(sp, 0x7d3, m.fixture() as usize);
        }
        let opponent = club_at(read_i32(m.at(0x15)) as isize);
        t.link(opponent.addr() + club::NAME, 0x7d5, opponent.addr());
    }
}

/// The headline of news item 0xbd9 (the player's short name, 0x78, style 5): the lack of service "blasts lack of
/// service"; the assistant's report "Feedback from Assistant Manager"; a media story when not captain "blast at club";
/// else "disheartened". When the assistant reports to the human who manages the club, no link; otherwise, when the
/// player's names match, the player's and the club's short name's links.
unsafe fn outburst_headline(o: &Outburst, t: &mut MediaText) {
    let name = o.name(5);
    covered!("sxB_2 outburst headline");
    if o.kind == 0x52 {
        story_lang!(t.buf(), 0xa273d4, name.ptr()); // "... blasts lack of service"
    } else if o.assistant_report != 0 && o.assistant[0] > -1 {
        story_lang!(t.buf(), 0xa273b4); // "Feedback from Assistant Manager"
    } else if o.media != 0 && o.captain == 0 {
        story_lang!(t.buf(), 0xa27380, 0x64, name.ptr()); // "...{s} blast at club"
    } else {
        story_lang!(t.buf(), 0xa27350, name.ptr()); // "... disheartened"
    }
    t.set();
    if o.report_to_human() {
        return;
    }
    if name.matches() {
        name.link(t);
        t.link_club_short(o.club);
    }
}

/// Writes the headline or body of news item 0xbd9: a player's outburst at the club or his team-mates, or the assistant
/// manager's report on his bad attitude (`Outburst`, `outburst_body`, `outburst_headline`).
/// Original: `Media::write_player_outburst_news_text` (0x733fc0, media.cpp, thiscall, ret 0xc). Defect of the
/// original: with an assistant id but no assistant report, the body links the assistant's name buffer it never
/// wrote (the copy links an empty name).
pub(crate) unsafe extern "thiscall" fn write_player_outburst_news_text(_this: usize, news: usize, body: u32, out: usize) {
    let o = Outburst::read(news);
    let mut t = MediaText::new(out);
    if body != 0 {
        outburst_body(&o, &mut t);
    } else {
        outburst_headline(&o, &mut t);
    }
}

/// Comparer for `write_player_outburst_news_text` (`compare_media_text_writer`, the kind in slot 6).
pub(crate) unsafe extern "thiscall" fn compare_write_player_outburst_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_WRITE_PLAYER_OUTBURST_NEWS_TEXT);
    compare_media_text_writer("write_player_outburst_news_text", news, body, 6, out, || o(this, news, body, out), |t| write_player_outburst_news_text(this, news, body, t));
}

// --- sxB_4: the news texts of a job rumour, the FA's expectations and a job offer to the human (manager_manager.cpp) ---

/// Writes the headline or body of the rumour that a staff member is linked with or interested in a club's job (news
/// item (6, 0x1776)).
///
/// `news_job_rumour_text(news, body, out)`: slots 0..3 the person, 4 his job at his club (0 none), 5 his club, 6 the
/// club with the job, 7 the wording (a signed word). Headline (the short name, 0x190, style 5): "linked with <club>
/// job" 0xa058ac (the club's short gender and name); the person's link (0x7da) when his names match and the club's
/// long name (0x7d5). Body (the full name, style 1), with a job the job's name (`database_get_job_name`, its gender
/// written only in language 4: elsewhere the gender byte is the original's uninitialised stack byte, 0 in the copy)
/// and his club: wording 0 an approach (his own club: offered promotion 0xa05408, else approached 0xa0534c; without a
/// job: at his own club 0xa05408 with the job name of 0, else 0xa052d4), 1 considering taking over (0xa05548,
/// 0xa054b8), 2 linked with the manager's job (0xa05690, 0xa0561c), other interested in the manager's position
/// (0xa057d8, 0xa0574c). Links: the person (0x7da) when his names match, his club's long name when it is in the text
/// (`exe::crt_strstr`) and the club with the job's.
/// Original: `news_job_rumour_text` (0x69fef0, manager_manager.cpp, stdcall, ret 0xc). Defect of the original: outside
/// language 4 the job's gender byte is never written (uninitialised stack).
pub(crate) unsafe extern "stdcall" fn news_job_rumour_text(news: usize, body: u32, out: usize) {
    let buf = NEWS_TEXT_BUFFER;
    let s = |k: u32| exe::newsitem_get_slot(news, k);
    let mut name = [0u8; 0x190];
    let nm = name.as_ptr() as usize;
    if body == 0 {
        let (id, names) = (s(0), [s(1), s(2), s(3)]);
        let target = club_at(s(6) as i32 as isize);
        exe::database_format_name_from_ids(names[0], names[1], names[2], name.as_mut_ptr(), 0x190, 5, id);
        covered!("sxB_4 job rumour headline");
        let g = target.short_gender_name() as i8 as i32;
        story_lang!(buf, 0xa058ac, g, g, nm, target.addr() + club::SHORT_NAME); // "... linked with {}<club>{} job"
        exe::text_set_string(out, buf as *const u8);
        if exe::database_staff_matches_names(staff_at(id as i32 as isize), names[0], names[1], names[2], 0usize) != 0 {
            exe::text_add_link(out, name.as_ptr(), 0x7da, staff_at(id as i32 as isize));
        }
        exe::text_add_link(out, (target.addr() + club::NAME) as *const u8, 0x7d5, target);
        return;
    }
    let (id, names) = (s(0), [s(1), s(2), s(3)]);
    let job = s(4) as u8;
    let own = s(5) as i32;
    let target_id = s(6) as i32;
    let wording = s(7) as i16;
    exe::database_format_name_from_ids(names[0], names[1], names[2], name.as_mut_ptr(), 0x190, 1, id);
    covered!("sxB_4 job rumour body");
    let (current, target) = (club_at(own as isize), club_at(target_id as isize));
    let (cg, cur) = (current.gender_name() as i8 as i32, current.addr() + club::NAME);
    let (tg, tgt) = (target.gender_name() as i8 as i32, target.addr() + club::NAME);
    let mut gender: i8 = 0;
    // the four job forms: (with a job, without one), the job forms take his club, the job, the name and the club
    let pair = match wording {
        0 => None,
        1 => Some((0xa05548, 0xa054b8)), // "... considering taking over the {}<club>{} manager's position."
        2 => Some((0xa05690, 0xa0561c)), // "... has been linked with the {}<club>{} manager's job."
        _ => Some((0xa057d8, 0xa0574c)), // "... interested in taking the {}<club>{} manager's position."
    };
    match pair {
        Some((with_job, plain)) => {
            if job != 0 {
                let title = exe::database_get_job_name(job as u32, 0, 0, &mut gender);
                let jg = gender as i32;
                story_lang!(buf, with_job, cg, cg, jg, jg, tg, tg, cur, title, nm, tgt);
            } else {
                story_lang!(buf, plain, tg, tg, nm, tgt);
            }
        }
        None => {
            if own == target_id {
                let title = exe::database_get_job_name(job as u32, 0, 0, &mut gender);
                let jg = gender as i32;
                story_lang!(buf, 0xa05408, cg, cg, jg, jg, cur, title, nm); // "... offered promotion to the position of manager."
            } else if job != 0 {
                let title = exe::database_get_job_name(job as u32, 0, 0, &mut gender);
                let jg = gender as i32;
                story_lang!(buf, 0xa0534c, cg, cg, jg, jg, tg, tg, cur, title, nm, tgt); // "... approached by {}<club>{}."
            } else {
                story_lang!(buf, 0xa052d4, 0x64, 0x64, tg, tg, nm, tgt);
            }
        }
    }
    exe::text_set_string(out, buf as *const u8);
    if exe::database_staff_matches_names(staff_at(id as i32 as isize), names[0], names[1], names[2], 0usize) != 0 {
        exe::text_add_link(out, name.as_ptr(), 0x7da, staff_at(id as i32 as isize));
    }
    if exe::crt_strstr(buf, cur) != 0 {
        exe::text_add_link(out, cur as *const u8, 0x7d5, current);
    }
    exe::text_add_link(out, tgt as *const u8, 0x7d5, target);
}

/// Comparer for `news_job_rumour_text` (`compare_text_writer`).
pub(crate) unsafe extern "stdcall" fn compare_news_job_rumour_text(news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "stdcall" fn(usize, u32, usize)>(IDX_NEWS_JOB_RUMOUR_TEXT);
    compare_text_writer(out, || o(news, body, out), |t| news_job_rumour_text(news, body, t),
        || format!("news_job_rumour_text(body {}, wording {})", body, exe::newsitem_get_slot(news, 7) as i16));
}

/// The competition record of club competition `id` (`G_CLUB_COMP_TABLE`, 0x6b bytes each), no bounds check.
unsafe fn club_comp_at(id: i32) -> usize {
    read_usize(G_CLUB_COMP_TABLE).wrapping_add((id as usize).wrapping_mul(0x6b))
}

/// Writes the headline or body of the football association's expectations for its national team (news item
/// (6, 0x177e)).
///
/// `news_fa_expectations_text(news, body, out)`: slot 0 the national team, 1 the expectation (a signed word), 2 the
/// competition (−1 the friendlies). Headline: "Football Association announce expectations" (0xa0aaec). Body: the
/// nation's adjective (`exe::nation_get_nationality_adjective`, 0x1f4 bytes, form 9; only with a nation) and, by the
/// expectation: −4 qualify for the second phase (hope, 0xa0a6ec), −3 qualify from (hope, 0xa0a790), −2 qualify for
/// the competition its object names (slot 0x78 of the competition object in `G_COMP_OBJECT_TABLE`, when there is one
/// and it names one: 0xa0a820) or qualify from (expect, 0xa0a8b0), −1 win (expect, 0xa0a940), 0x14 the second round
/// (0xa0a654), 0x78 the quarter-finals (0xa0a5b8), 0x82 and 0x8c the semi-finals (0xa0a51c), 0x96 win (hope,
/// 0xa0a494); 0 and the others: without a competition the friendlies (groom the stars of the future 0xa0aa5c when
/// `exe::club_is_national_team`, else uphold the country's honour 0xa0a9c8), else perform well (0xa0a400). The
/// competition forms take its short gender and short name. Links: the adjective to the club (0x7d5) and the
/// competition's short name (0x7d0), always (competition −1 included).
/// Original: `news_fa_expectations_text` (0x6a4550, manager_manager.cpp, stdcall, ret 0xc). Defects of the original:
/// without a nation the adjective buffer is never written; the competition link reads competition −1's record.
pub(crate) unsafe extern "stdcall" fn news_fa_expectations_text(news: usize, body: u32, out: usize) {
    let mut text = [0u8; 0x1388];
    let tp = text.as_mut_ptr() as usize;
    let club = club_at(exe::newsitem_get_slot(news, 0) as i32 as isize);
    if body == 0 {
        covered!("sxB_4 FA expectations headline");
        story_lang!(tp, 0xa0aaec); // "Football Association announce expectations"
        exe::text_set_string(out, tp as *const u8);
        return;
    }
    let expectation = exe::newsitem_get_slot(news, 1) as i16;
    let comp_id = exe::newsitem_get_slot(news, 2) as i32;
    let mut adjective = [0u8; 0x1f4];
    let adj = adjective.as_mut_ptr() as usize;
    if club.nation().addr() != 0 {
        exe::nation_get_nationality_adjective(club.nation(), adj, 0x1f4, 9);
    }
    covered!("sxB_4 FA expectations body");
    let comp = club_comp_at(comp_id);
    let comp_text = |tpl: usize, c: usize| {
        let g = read_i8(c + competition::SHORT_GENDER_NAME) as i32;
        story_lang!(tp, tpl, 0x64, 0x64, g, g, adj, c + competition::SHORT_NAME);
    };
    match expectation {
        -4 => comp_text(0xa0a6ec, comp), // "... hope the team will qualify for the second phase of ..."
        -3 => comp_text(0xa0a790, comp), // "... hope the team will qualify from ..."
        -2 => {
            let object = read_usize(read_usize(G_COMP_OBJECT_TABLE) + comp_id as usize * 4);
            // slot 0x78 of the competition's object: the competition it qualifies for [inference]
            let target = if object != 0 {
                let f: unsafe extern "thiscall" fn(usize) -> usize = core::mem::transmute(read_usize(read_usize(object) + 0x78));
                f(object)
            } else {
                0
            };
            if target != 0 {
                comp_text(0xa0a820, target); // "... expect the team to qualify for ..."
            } else {
                comp_text(0xa0a8b0, comp); // "... expect the team to qualify from ..."
            }
        }
        -1 => comp_text(0xa0a940, comp), // "... expect the team to win ..."
        0x14 => comp_text(0xa0a654, comp), // "... the second round of ..."
        0x78 => comp_text(0xa0a5b8, comp), // "... the quarter-finals of ..."
        0x82 | 0x8c => comp_text(0xa0a51c, comp), // "... the semi-finals of ..."
        0x96 => comp_text(0xa0a494, comp), // "... hope the team will win ..."
        _ => {
            if comp_id == -1 {
                let tpl = if exe::club_is_national_team(club) != 0 { 0xa0aa5c } else { 0xa0a9c8 };
                story_lang!(tp, tpl, 0x64, 0x64, adj); // the friendlies
            } else {
                comp_text(0xa0a400, comp); // "... hope the team will perform well in ..."
            }
        }
    }
    exe::text_set_string(out, tp as *const u8);
    exe::text_add_link(out, adj as *const u8, 0x7d5, club);
    exe::text_add_link(out, (comp + competition::SHORT_NAME) as *const u8, 0x7d0, comp);
}

/// Comparer for `news_fa_expectations_text` (`compare_text_writer`).
pub(crate) unsafe extern "stdcall" fn compare_news_fa_expectations_text(news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "stdcall" fn(usize, u32, usize)>(IDX_NEWS_FA_EXPECTATIONS_TEXT);
    compare_text_writer(out, || o(news, body, out), |t| news_fa_expectations_text(news, body, t),
        || format!("news_fa_expectations_text(body {}, expectation {})", body, exe::newsitem_get_slot(news, 1) as i16));
}

/// The body of a national team's job offer (`news_job_offer_to_human_text`) into `tp`: the FA offers the manager's job
/// (`exe::club_is_national_team` false: `fa`) or the Under 21 team's (`u21`, with the club's long gender and name),
/// with the nation's adjective, or the club's long name in its place when the club has no nation.
unsafe fn job_offer_national(tp: usize, club: Club, adj: usize, fa: usize, u21: usize) {
    let long = club.addr() + club::NAME;
    let place = if club.nation().addr() != 0 { adj } else { long };
    if exe::club_is_national_team(club) == 0 {
        story_lang!(tp, fa, 0x64, 0x64, place);
    } else {
        let g = club.gender_name() as i8 as i32;
        story_lang!(tp, u21, 0x64, 0x64, g, g, place, long);
    }
}

/// Writes the headline or body of a club's or football association's offer of its manager's job to the human
/// (news item (6, 0x1774)).
///
/// `MANAGER_MANAGER::news_job_offer_to_human_text(news, body, out)`: slot 0 the club, 1 the state (0 offered, 1
/// accepted, other declined), 2 the transfer funds, 3 the expectation flags, 4 the funds wording. Headline: "<club>
/// offer you the position of manager" (0xa0b600, the short gender and name). Body: the nation's adjective
/// (`exe::nation_get_nationality_adjective`, 100 bytes, form 9, of the club's nation even when it is none). A national
/// team (`exe::database_is_national_team`): the FA's offer (`job_offer_national`: offered 0xa0b570 / 0xa0b4a8,
/// accepted 0xa0af8c / 0xa0aea0, declined 0xa0ad80 / 0xa0ac94). A club, offered: the board's expectations
/// (`build_board_expectation_text` through the exe, 0x1388 bytes) and the funds: above `reputation² × 0.05 + 500000`
/// the amount (`exe::cash_get_display_amount` and `exe::cash_format_money`, unit 4) with "a transfer fund of"
/// (0xa0b374, wording set) or "willing to make" (0xa0b228); above 50000 "a small amount" (0xa0b104); else none
/// (0xa0b040); accepted 0xa0ae34; declined 0xa0ac28. The club's long name links to the club (0x7d5) before the text
/// is set, in both parts.
/// Original: `MANAGER_MANAGER::news_job_offer_to_human_text` (0x6a5120, manager_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn news_job_offer_to_human_text(this: usize, news: usize, body: u32, out: usize) {
    let mut text = [0u8; 0x1388];
    let tp = text.as_mut_ptr() as usize;
    let club = club_at(exe::newsitem_get_slot(news, 0) as i32 as isize);
    let long = club.addr() + club::NAME;
    if body == 0 {
        covered!("sxB_4 job offer headline");
        let g = club.short_gender_name() as i8 as i32;
        story_lang!(tp, 0xa0b600, g, g, club.addr() + club::SHORT_NAME); // "{}<club>{} offer you the position of manager"
        exe::text_add_link(out, long as *const u8, 0x7d5, club);
        exe::text_set_string(out, tp as *const u8);
        return;
    }
    let state = exe::newsitem_get_slot(news, 1) as u8;
    let funds = exe::newsitem_get_slot(news, 2) as i32;
    let flags = exe::newsitem_get_slot(news, 3);
    let wording = exe::newsitem_get_slot(news, 4);
    let mut adjective = [0u8; 0x64];
    let adj = adjective.as_mut_ptr() as usize;
    exe::nation_get_nationality_adjective(club.nation(), adj, 0x64, 9);
    covered!("sxB_4 job offer body");
    let lg = club.gender_name() as i8 as i32;
    if exe::database_is_national_team(club) != 0 {
        let (fa, u21) = match state {
            0 => (0xa0b570, 0xa0b4a8),
            1 => (0xa0af8c, 0xa0aea0),
            _ => (0xa0ad80, 0xa0ac94),
        };
        job_offer_national(tp, club, adj, fa, u21);
    } else {
        match state {
            0 => {
                let mut expectations = [0u8; 0x1388];
                let ep = expectations.as_mut_ptr() as usize;
                let build: unsafe extern "thiscall" fn(usize, usize, u32, usize, u32) = core::mem::transmute(board_text_fns::BUILD_BOARD_EXPECTATION_TEXT);
                build(this, club.addr(), flags, ep, 0x1388);
                let rep = club.reputation() as i16 as i32;
                let threshold = (rep * rep) as f64 * read_f64(rdata::F64_0_05) + 500000.0;
                if threshold < funds as f64 {
                    let value = funds as u32;
                    let amount = exe::cash_get_display_amount(&value, 4);
                    let mut money = [0u8; 0x3e8];
                    exe::cash_format_money(money.as_mut_ptr() as usize, 0x3e8, amount, 4);
                    story_lang!(tp, if wording != 0 { 0xa0b374 } else { 0xa0b228 }, lg, lg, long, ep, money.as_ptr());
                } else {
                    story_lang!(tp, if funds > 0xc350 { 0xa0b104 } else { 0xa0b040 }, lg, lg, long, ep);
                }
            }
            1 => story_lang!(tp, 0xa0ae34, lg, lg, long), // "... You have accepted this job offer."
            _ => story_lang!(tp, 0xa0ac28, lg, lg, long), // "... You have declined this job offer."
        }
    }
    exe::text_add_link(out, long as *const u8, 0x7d5, club);
    exe::text_set_string(out, tp as *const u8);
}

/// Comparer for `news_job_offer_to_human_text` (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_news_job_offer_to_human_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_NEWS_JOB_OFFER_TO_HUMAN_TEXT);
    compare_text_writer(out, || o(this, news, body, out), |t| news_job_offer_to_human_text(this, news, body, t),
        || format!("news_job_offer_to_human_text(body {}, state {})", body, exe::newsitem_get_slot(news, 1) as u8));
}

// --- sxB_5: the news texts of the board's reply to a request and to an ultimatum (manager_manager.cpp) ---

/// The board's reply to request kind `request` (1 the stadium, 2 the training facilities, 3 transfer funds, 4 the
/// wage budget, 5 time to rebuild) by the reply code `reply`; `None` for kinds 6 and above (the placeholder texts).
/// Transfer funds: reply 2 refused, then "once the finances are corrected" (0xa109f8) when the value (slot 3) is
/// above 7250 and the flag (slot 4) is set, else "not prepared to invest more this season" (0xa10944) when the squad
/// investment (`board_record::SQUAD_INVESTMENT` of the club's board `record`, a double) is above 7500000, else "cannot afford" (0xa108c8); the
/// replies 4, 5, 7 and above 8 "cannot afford" with the flag, else "adequate resources" (0xa1066c).
unsafe fn board_request_reply_template(request: i8, reply: u8, value: i16, flag: u8, record: usize) -> Option<usize> {
    let funds_default = if flag != 0 { 0xa108c8 } else { 0xa1066c };
    Some(match request {
        1 => match reply {
            0 => 0xa1128c, // "... plans afoot to expand the stadium."
            1 => 0xa111dc,
            2 => 0xa11150,
            3 => 0xa1107c,
            6 => 0xa10fdc,
            7 => 0xa1135c, // "... the club doesn't own the stadium ..."
            _ => 0xa10f50,
        },
        2 => match reply {
            0 => 0xa10ed4, // "... investing in expanding the club's training facilities."
            1 => 0xa10e14,
            2 => 0xa10d74,
            3 => 0xa10c90,
            6 => 0xa10bfc,
            _ => 0xa10b74,
        },
        3 => match reply {
            0 => 0xa10af8, // "... extra transfer funds available to you immediately."
            1 | 3 => 0xa107fc,
            2 if value > 0x1c52 && flag != 0 => 0xa109f8,
            2 if read_f64(record + board_record::SQUAD_INVESTMENT) > read_f64(0x96d290) => 0xa10944, // 7500000.0
            2 => 0xa108c8,
            6 => 0xa1077c,
            8 => 0xa106e4,
            _ => funds_default,
        },
        4 => match reply {
            0 => 0xa105cc, // "... change the club's wage structure slightly ..."
            1 | 3 => 0xa104f8,
            2 => 0xa10430,
            6 => 0xa103a0,
            _ => 0xa102f8,
        },
        5 => match reply as i8 {
            0 => 0xa10024, // "... will give you time to turn the club around."
            4 => 0xa100bc,
            6 => 0xa10178,
            _ => 0xa10234,
        },
        _ => return None,
    })
}

/// Writes the headline or body of the board's reply to a request by the manager (news item (6, 0x1786)).
///
/// `MANAGER_MANAGER::news_board_request_reply_text(news, body, out)`: slot 0 the club, 1 the request kind, 2 the
/// reply, 3 a value (a signed word), 4 a flag. Headline: "Board reaction to request ..." by the kind (1 to expand the
/// stadium, 2 for youth investment, 3 for transfer funds, 4 for a higher wage budget, 5 for time to rebuild the squad,
/// 6 for player bonus payments; other kinds "for larger half time oranges", copied with strcpy). Body: reply 0xc
/// "dismissed, will inform you" (0xa114a4), 10 "dismissed, manage the team" (0xa113ec), else by the kind
/// (`board_request_reply_template`, with the club's long gender and name); kind 6 the developers' placeholder
/// (0xa0ff88) and other kinds another (0xa0fee4), both through `FN_CRT_SPRINTF` with the long name. The text goes into
/// the shared buffer (0xde1f64) and the club's long name links to the club (0x7d5).
/// Original: `MANAGER_MANAGER::news_board_request_reply_text` (0x6a9470, manager_manager.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn news_board_request_reply_text(this: usize, news: usize, body: u32, out: usize) {
    let buf = NEWS_TEXT_BUFFER;
    let club_id = exe::newsitem_get_slot(news, 0) as i32;
    let club = club_at(club_id as isize);
    let long = club.addr() + club::NAME;
    if body == 0 {
        let request = exe::newsitem_get_slot(news, 1) as i8;
        covered!("sxB_5 board request headline");
        let tpl = match request {
            1 => 0xa0feb8, // "Board reaction to request to expand stadium"
            2 => 0xa0fe88, // "... for youth investment"
            3 => 0xa0fe58, // "... for transfer funds"
            4 => 0xa0fe24, // "... for higher wage budget"
            5 => 0xa0fdf0, // "... for time to rebuild squad"
            6 => 0xa0fdbc, // "... for player bonus payments"
            _ => 0,
        };
        if tpl != 0 {
            story_lang!(buf, tpl);
        } else {
            news_strcpy(buf, 0xa0fd84); // "... for larger half time oranges"
        }
    } else {
        let request = exe::newsitem_get_slot(news, 1) as i8;
        let reply = exe::newsitem_get_slot(news, 2) as u8;
        let value = exe::newsitem_get_slot(news, 3) as i16;
        let flag = exe::newsitem_get_slot(news, 4) as u8;
        covered!("sxB_5 board request body");
        let lg = club.gender_name() as i8 as i32;
        let record = read_usize(this) + club_id as usize * 0x49; // the club's board record
        let tpl = match reply {
            0xc => Some(0xa114a4), // "... dismissed your request but ... will inform you immediately."
            10 => Some(0xa113ec), // "... your job is to manage the team ..."
            _ => board_request_reply_template(request, reply, value, flag, record),
        };
        match tpl {
            Some(t) => story_lang!(buf, t, lg, lg, long),
            None => story_crt!(buf, if request == 6 { 0xa0ff88 } else { 0xa0fee4 }, long), // the placeholders
        }
    }
    exe::text_set_string(out, buf as *const u8);
    exe::text_add_link(out, long as *const u8, 0x7d5, club);
}

/// Comparer for `news_board_request_reply_text` (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_news_board_request_reply_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_NEWS_BOARD_REQUEST_REPLY_TEXT);
    compare_text_writer(out, || o(this, news, body, out), |t| news_board_request_reply_text(this, news, body, t),
        || format!("news_board_request_reply_text(body {}, request {}, reply {})", body, exe::newsitem_get_slot(news, 1) as i8, exe::newsitem_get_slot(news, 2) as u8));
}

/// Writes the headline or body of the board's reply to a manager's ultimatum (news item (6, 0x178f)): a private
/// meeting or a terse fax, or the press rumour of the ultimatum.
///
/// `news_ultimatum_response_text(news, body, out)`: slots 0..3 the manager (id and names), 4 the club, 5 the demand (1
/// the stadium, 2 the training facilities, 3 transfer funds, other the wage budget), 6 the kind (1 the press rumour),
/// 7 the board's answer, 9 and 10 the supporters' mood for the stadium and the training facilities; slot 8 is read and
/// dropped. The manager's name (`exe::database_format_staff_name`, 0x1f4 bytes, style 1). Headline: the rumour "<club>
/// fans respond to speculation" (0xa12ef8, the short gender and name); otherwise "Board refuse to ..." for an answer of
/// 2, 3 or 4, else "Board agree to ..." (the stadium, the training facilities, else transfer funds). Body: the rumour
/// by the answer (2 he will leave if refused: 0xa13ad0, 0xa13c54, 0xa13e44, 0xa13ffc; else the supporters' view:
/// the stadium 0xa131f8 or 0xa13050 with the stadium's name by slot 9, the training facilities 0xa13398 or 0xa13520 by
/// slot 10, 0xa13738, 0xa13924), with the club's long name and the manager's name twice; otherwise the board: 4 too
/// inexperienced (0xa14e5c), 3 overlooked this time (0xa1499c, 0xa14af0, 0xa14c18, 0xa14d30), 2 clear your desk
/// (0xa1450c, 0xa14664, 0xa14764, 0xa14848), 1 a terse fax agreeing (0xa141c4, 0xa14280, 0xa14354, 0xa14438); any
/// other answer leaves the shared buffer as it was. Links (body): the manager (0x7da) when his names match and the
/// club's long name (0x7d5).
/// Original: `news_ultimatum_response_text` (0x6adb70, manager_manager.cpp, stdcall, ret 0xc). Defect of the
/// original: an unknown answer in the body sets the text of whatever the shared buffer held.
pub(crate) unsafe extern "stdcall" fn news_ultimatum_response_text(news: usize, body: u32, out: usize) {
    let buf = NEWS_TEXT_BUFFER;
    let s: [u32; 11] = core::array::from_fn(|k| exe::newsitem_get_slot(news, k as u32));
    let manager = staff_at(s[0] as i32 as isize);
    let club = club_at(s[4] as i32 as isize);
    let (demand, kind, answer) = (s[5] as i32, s[6] as i32, s[7] as i32);
    let name = [0u8; 0x1f4];
    let nm = name.as_ptr() as usize;
    exe::database_format_staff_name(manager, nm, 0x1f4, 1);
    // the four demands: stadium, training facilities, transfer funds, wages
    let by_demand = |t: [usize; 4]| match demand {
        1 => t[0],
        2 => t[1],
        3 => t[2],
        _ => t[3],
    };
    if body == 0 {
        covered!("sxB_5 ultimatum headline");
        if kind == 1 {
            let g = club.short_gender_name() as i8 as i32;
            story_lang!(buf, 0xa12ef8, g, g, club.addr() + club::SHORT_NAME); // "... fans respond to speculation"
        } else if matches!(answer, 2 | 3 | 4) {
            story_lang!(buf, by_demand([0xa12f38, 0xa12f5c, 0xa12f8c, 0xa12f8c])); // "Board refuse to ..."
        } else {
            story_lang!(buf, by_demand([0xa12fc4, 0xa12fe8, 0xa13018, 0xa13018])); // "Board agree to ..."
        }
        exe::text_set_string(out, buf as *const u8);
        return;
    }
    covered!("sxB_5 ultimatum body");
    let lg = club.gender_name() as i8 as i32;
    let long = club.addr() + club::NAME;
    if kind == 1 {
        if answer == 2 {
            story_lang!(buf, by_demand([0xa13ad0, 0xa13c54, 0xa13e44, 0xa13ffc]), lg, lg, 0x64, 0x64, long, nm, nm);
        } else if demand == 1 && s[9] == 0 {
            let stadium = club.stadium();
            let sg = stadium.gender_name() as i8 as i32;
            story_lang!(buf, 0xa13050, lg, lg, 0x64, 0x64, sg, sg, long, nm, nm, stadium.addr() + stadium::NAME);
        } else {
            let training = if s[10] != 0 { 0xa13398 } else { 0xa13520 };
            story_lang!(buf, by_demand([0xa131f8, training, 0xa13738, 0xa13924]), lg, lg, 0x64, 0x64, long, nm, nm);
        }
    } else {
        let tpl = match answer {
            4 => Some(0xa14e5c), // "... such demands are inappropriate from such an inexperienced manager ..."
            3 => Some(by_demand([0xa1499c, 0xa14af0, 0xa14c18, 0xa14d30])), // "... willing to overlook your outburst ..."
            2 => Some(by_demand([0xa1450c, 0xa14664, 0xa14764, 0xa14848])), // "... expect your desk to be cleared ..."
            1 => Some(by_demand([0xa141c4, 0xa14280, 0xa14354, 0xa14438])), // "A terse fax ..."
            _ => None, // the shared buffer as it was
        };
        if let Some(t) = tpl {
            story_lang!(buf, t, lg, lg, long);
        }
    }
    exe::text_set_string(out, buf as *const u8);
    if exe::database_staff_matches_names(manager, s[1], s[2], s[3], 0usize) != 0 {
        exe::text_add_link(out, name.as_ptr(), 0x7da, manager);
    }
    exe::text_add_link(out, long as *const u8, 0x7d5, club);
}

/// Comparer for `news_ultimatum_response_text` (`compare_text_writer`).
pub(crate) unsafe extern "stdcall" fn compare_news_ultimatum_response_text(news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "stdcall" fn(usize, u32, usize)>(IDX_NEWS_ULTIMATUM_RESPONSE_TEXT);
    compare_text_writer(out, || o(news, body, out), |t| news_ultimatum_response_text(news, body, t),
        || format!("news_ultimatum_response_text(body {}, demand {}, answer {})", body, exe::newsitem_get_slot(news, 5) as i32, exe::newsitem_get_slot(news, 7) as i32));
}

// --- sxB_6: the board's opinion of the chairman's favoured and disliked players and of the squad size (manager_manager.cpp) ---

/// The chairman's players the board names (`build_board_squad_opinion_text`): the disliked players to release and the
/// favoured ones, valuable members or signing targets; each list holds the staff records, at most three.
struct SquadOpinion {
    /// Favoured players at another club, reputation 4501.. within 750 of the club's and aged under 35.
    targets: Vec<Staff>,
    /// Favoured players at the club, under 36 and with a reputation above the club's − 750.
    valuable: Vec<Staff>,
    /// Disliked players at the club, below the club's reputation, not sold on, listed or leaving on a Bosman.
    disliked: Vec<Staff>,
}

/// A player of the chairman's list (`staff::JOB_FOR_CLUB` 0xb with a player sheet) and his club by his contract
/// (`exe::contract_manager_get_contract`, its answer stored in `G_CONTRACT_LOOKUP_RESULT` as the original does);
/// `None` when he is not such a player, `Some(0)` without a contract or a club.
unsafe fn squad_opinion_player_club(p: Staff) -> Option<usize> {
    if p.is_null() || p.player().is_null() || p.job_for_club() != 0xb {
        return None;
    }
    let contract = exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), p);
    write_usize(G_CONTRACT_LOOKUP_RESULT, contract);
    if contract == 0 {
        return Some(0);
    }
    Some(club_at(read_i32(contract + contract::CLUB) as isize).addr())
}

/// The chairman's disliked and favoured players (`exe::staff_get_disliked_staff`, `exe::staff_get_favoured_staff`)
/// sorted into the three lists of `SquadOpinion`.
unsafe fn squad_opinion_players(club: Club) -> SquadOpinion {
    let mut o = SquadOpinion { targets: Vec::new(), valuable: Vec::new(), disliked: Vec::new() };
    let mut list = [0usize; 0x226];
    let mut n: i8 = 0;
    let rep = club.reputation() as i16 as i32;
    exe::staff_get_disliked_staff(club.chairman(), list.as_mut_ptr() as usize, &mut n as *mut i8 as usize);
    for k in 0..n.max(0) as usize {
        let p = Staff(list[k]);
        if squad_opinion_player_club(p) != Some(club.addr()) {
            continue;
        }
        if (p.player().current_reputation() as i16 as i32) < rep
            && exe::transfer_manager_get_future_transfer(read_usize(G_TRANSFER_MANAGER), p, 0) == 0
            && exe::staff_is_transfer_listed_or_requested(p, club) == 0
            && exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), p, club) != 0
            && read_u8(exe::contract_manager_get_contract_for_club(read_usize(G_CONTRACT_MANAGER), p, club) + contract::LEAVING_ON_BOSMAN) == 0
        {
            o.disliked.push(p);
        }
    }
    exe::staff_get_favoured_staff(club.chairman(), list.as_mut_ptr() as usize, &mut n);
    for k in 0..n.max(0) as usize {
        let p = Staff(list[k]);
        let Some(at) = squad_opinion_player_club(p) else { continue };
        let pr = p.player().current_reputation() as i16 as i32;
        let age = p.age() as i8;
        if at != 0 && at == club.addr() && age < 0x24 && pr > rep - 0x2ee {
            o.valuable.push(p);
        } else if pr > 0x1194 && pr > rep - 0x2ee && pr < rep + 0x2ee && age < 0x23 {
            o.targets.push(p);
        }
    }
    o
}

/// The full names (`exe::database_format_staff_name`, 200 bytes, style 1) of up to three players.
unsafe fn squad_opinion_names(players: &[Staff]) -> [[u8; 0xc8]; 3] {
    let mut names = [[0u8; 0xc8]; 3];
    for (k, p) in players.iter().take(3).enumerate() {
        exe::database_format_staff_name(*p, names[k].as_mut_ptr() as usize, 0xc8, 1);
    }
    names
}

/// The sentences on the three lists (`[one, two, three]` names; another count leaves the sentence empty): the signing
/// targets ("would be a useful addition" 0xa02ee0, 0xa02f30, 0xa02fa0), the valuable members (one: "will achieve great
/// things" 0xa02d90 when he joined the club less than 30 days ago (`exe::date_days_since` of `staff::DATE_JOINED_CLUB`),
/// else "an invaluable member" 0xa02d44; 0xa02ddc, 0xa02e50), the disliked ("don't deserve ...": oversized squad and a
/// wealthy club "should be released immediately" 0xa02614 / 0xa02904 / 0xa02c40, oversized "concerns about a club of
/// our stature" 0xa02578 / 0xa02838 / 0xa02b60, few players "can understand your reluctance" 0xa024bc / 0xa02758 /
/// 0xa02a7c, else 0xa02474 / 0xa026e0 / 0xa029f0).
unsafe fn squad_opinion_sentence(out: usize, players: &[Staff], forms: [usize; 3]) {
    let names = squad_opinion_names(players);
    let [a, b, c] = [names[0].as_ptr(), names[1].as_ptr(), names[2].as_ptr()];
    match players.len() {
        1 => story_lang!(out, forms[0], a),
        2 => story_lang!(out, forms[1], a, b),
        3 => story_lang!(out, forms[2], a, b, c),
        _ => write_u8(out, 0),
    }
}

/// Writes the board's opinion of the chairman's favoured and disliked players and of the squad size into `out`, the
/// named players' staff ids into `ids` (when not null: the targets, the valuable members, the disliked) and returns how
/// many it named.
///
/// `MANAGER_MANAGER::build_board_squad_opinion_text(out, club, ids)`: nothing (an empty text, 0) without a club, a
/// chairman, a chairman's non-player sheet, or for a national team (`exe::database_is_national_team`). The squad size
/// (`exe::database_count_club_squad`): under 15 "few players"; "oversized" above 30 under reputation 2000 or above 45
/// under 3250; by the club's wealth band (`exe::finance_get_wealth_band` of `exe::financetable_get_club_finance`):
/// 0xfe "wealthy" (and oversized above 40 under 3500), 0xff "wealthy", any other band clears "oversized"; no finance,
/// not wealthy. The players (`squad_opinion_players`) and their sentences (`squad_opinion_sentence`), joined by the
/// number of sentences (1 to 3): wealthy, oversized and nobody to release "the club cannot sustain such a large squad"
/// (0xa02038, 0xa020fc, 0xa021dc; none 0xa01fe4; a wealthy club otherwise the plain forms); few players and nobody to release "requires a greater squad depth"
/// (0xa01c38, 0xa01cc8, 0xa01da0; none 0xa01be4); else the plain forms (0xa01960, 0xa019a8, 0xa01a34; none: an empty
/// text, 0). The three-sentence forms are overwritten by the two-sentence ones (the original falls through), so the
/// third sentence never shows.
/// Original: `MANAGER_MANAGER::build_board_squad_opinion_text` (0x693850, manager_manager.cpp, thiscall, ret 0xc).
/// Defect of the original: with three sentences the two-sentence form replaces the three-sentence one.
pub(crate) unsafe extern "thiscall" fn build_board_squad_opinion_text(_this: usize, out: usize, club: usize, ids: usize) -> u8 {
    let club = Club(club);
    let chairman = if club.is_null() { Staff(0) } else { club.chairman() };
    if club.is_null() || chairman.is_null() || chairman.non_player().is_null() || exe::database_is_national_team(club) != 0 {
        write_u8(out, 0);
        return 0;
    }
    covered!("sxB_6 squad opinion");
    let count = exe::database_count_club_squad(club, 0, 0) as i8;
    let rep = club.reputation() as i16;
    let few = count < 0xf;
    let mut oversized = !few && ((rep < 0x7d0 && count > 0x1e) || (rep < 0xcb2 && count > 0x2d));
    let finance = exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), club);
    let mut wealthy = false;
    if finance != 0 {
        match exe::finance_get_wealth_band(finance) {
            0xfe => {
                wealthy = true;
                if !oversized && rep < 0xdac && count > 0x28 {
                    oversized = true;
                }
            }
            0xff => wealthy = true,
            _ => oversized = false,
        }
    }
    let o = squad_opinion_players(club);
    if ids != 0 {
        for (k, p) in o.targets.iter().chain(o.valuable.iter()).chain(o.disliked.iter()).enumerate() {
            write_u32(ids + 4 * k, read_u32(p.addr())); // the staff id
        }
    }
    let mut targets = [0u8; 0x3e8];
    let mut valuable = [0u8; 0x3e8];
    let mut disliked = [0u8; 0x3e8];
    squad_opinion_sentence(targets.as_mut_ptr() as usize, &o.targets, [0xa02ee0, 0xa02f30, 0xa02fa0]);
    if o.valuable.len() == 1 && exe::date_days_since(G_CURRENT_DATE, read_u32(o.valuable[0].addr() + staff::DATE_JOINED_CLUB),
        read_u32(o.valuable[0].addr() + staff::DATE_JOINED_CLUB_LEAP_YEAR)) < 0x1e {
        squad_opinion_sentence(valuable.as_mut_ptr() as usize, &o.valuable, [0xa02d90, 0xa02ddc, 0xa02e50]);
    } else {
        squad_opinion_sentence(valuable.as_mut_ptr() as usize, &o.valuable, [0xa02d44, 0xa02ddc, 0xa02e50]);
    }
    let release = if oversized {
        if wealthy { [0xa02614, 0xa02904, 0xa02c40] } else { [0xa02578, 0xa02838, 0xa02b60] }
    } else if few {
        [0xa024bc, 0xa02758, 0xa02a7c]
    } else {
        [0xa02474, 0xa026e0, 0xa029f0]
    };
    squad_opinion_sentence(disliked.as_mut_ptr() as usize, &o.disliked, release);
    let mut parts: Vec<usize> = Vec::new();
    for (list, text) in [(o.targets.len(), targets.as_ptr()), (o.valuable.len(), valuable.as_ptr()), (o.disliked.len(), disliked.as_ptr())] {
        if list != 0 {
            parts.push(text as usize);
        }
    }
    // [one, two, three sentences, none]
    let plain = [0xa01960, 0xa019a8, 0xa01a34, 0];
    let forms: [usize; 4] = if wealthy {
        if oversized && o.disliked.is_empty() {
            [0xa02038, 0xa020fc, 0xa021dc, 0xa01fe4] // "... the club cannot sustain such a large squad ..."
        } else {
            plain
        }
    } else if few && o.disliked.is_empty() {
        [0xa01c38, 0xa01cc8, 0xa01da0, 0xa01be4] // "... the club requires a greater squad depth ..."
    } else {
        plain
    };
    let named = (o.targets.len() + o.valuable.len() + o.disliked.len()) as u8;
    match parts.len() {
        1 => story_lang!(out, forms[0], parts[0]),
        2 | 3 => {
            if parts.len() == 3 {
                story_lang!(out, forms[2], parts[0], parts[1], parts[2]);
            }
            story_lang!(out, forms[1], parts[0], parts[1]); // the original falls through from the three-sentence form
        }
        _ if forms[3] != 0 => story_lang!(out, forms[3]),
        _ => {
            write_u8(out, 0);
            return 0;
        }
    }
    named
}

/// Comparer for `build_board_squad_opinion_text`: the original into `out` and `ids`, the copy into a local buffer and
/// a local id list, side by side over `G_CONTRACT_LOOKUP_RESULT`; the text, the returned count and the ids it names
/// must match.
pub(crate) unsafe extern "thiscall" fn compare_build_board_squad_opinion_text(this: usize, out: usize, club: usize, ids: usize) -> u8 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize) -> u8>(IDX_BUILD_BOARD_SQUAD_OPINION_TEXT);
    let mut text = [0u8; 0x1388];
    let mut local_ids = [0u32; 15];
    let tp = text.as_mut_ptr() as usize;
    let lp = if ids != 0 { local_ids.as_mut_ptr() as usize } else { 0 };
    let (r, n, same, _, _) = crate::comparison::side_by_side_light(&[(G_CONTRACT_LOOKUP_RESULT, 4)], || o(this, out, club, ids),
        || build_board_squad_opinion_text(this, tp, club, lp));
    let cstr = |p: usize| core::ffi::CStr::from_ptr(p as *const core::ffi::c_char).to_bytes().to_vec();
    let (to, tr) = (cstr(out), cstr(tp));
    let k = (r as i8).max(0) as usize;
    let (io, ir): (Vec<u32>, Vec<u32>) = if ids != 0 { ((0..k).map(|i| read_u32(ids + 4 * i)).collect(), local_ids[..k.min(15)].to_vec()) } else { (Vec::new(), Vec::new()) };
    SCOREBOARD.record(same && r == n && to == tr && io == ir, || format!("build_board_squad_opinion_text: original {} {:?} {:?} rust {} {:?} {:?}", r, String::from_utf8_lossy(&to), io, n, String::from_utf8_lossy(&tr), ir));
    r
}

// ---------- cx01_1: the competition and cup constructors and the fixture's substitute rules (comp.cpp, Cup.cpp) ----------

/// The Comp base vtable.
const COMP_VTABLE: u32 = 0x9689e8;
/// The Cup vtable.
const CUP_VTABLE: u32 = 0x9693c8;

/// Builds the Comp base object: the Comp vtable, no statistics, stages, entrant book or second buffer (+0x10, +0x18),
/// no division above or below and no fixed stadium (−1), no prize fund, no stages and the current stage −1, every count
/// and code word 0 (+0x34 too), played by club sides, active (`ACTIVE` dword 1), 5 substitutes named and 3 substitutions
/// allowed, not closed, the discipline rule 0xff, the importance 20 and no squad flags. Returns the object.
/// Original: `Comp::Comp` (0x48c580, comp.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn new_comp(this: usize) -> usize {
    let comp = League(this);
    write_u32(this, COMP_VTABLE);
    write_u32(this + 0x18, 0); // the second owned buffer, freed by the destructor
    write_u16(this + 0x34, 0); // a code word [inference]
    comp.set_club_sides(1);
    comp.set_lower_division_id(usize::MAX);
    comp.set_upper_division_id(-1);
    comp.set_stage_id(0);
    comp.set_importance(0x14);
    comp.set_prize_fund(0);
    comp.set_season_closed(0);
    write_u32(this + 0x10, 0); // an owned pointer [inference]
    comp.set_comp_stats(0);
    comp.set_stages(0);
    comp.set_current_stage(usize::MAX);
    comp.set_stage_count(0);
    comp.set_active(1);
    comp.set_club_count(0);
    comp.set_squad_flags(0);
    comp.set_substitutes_named(5);
    comp.set_substitutions_allowed(3);
    comp.set_entrant_book(0);
    comp.set_entrant_capacity(0);
    comp.set_entrant_count(0);
    comp.set_entrants_are_qualifiers(0);
    comp.set_fixed_stadium_id(usize::MAX);
    comp.set_discipline_rule(0xff);
    this
}

/// Builds the Cup base object: the Comp base (`new_comp`), then the Cup vtable, the round being set up and the next
/// round to draw both 0 and the competition type cup (1). Returns the object.
/// Original: `Cup::Cup` (0x518640, Cup.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn new_cup(this: usize) -> usize {
    new_comp(this);
    let cup = Cup(this);
    write_u32(this, CUP_VTABLE);
    cup.set_current_round(0);
    cup.set_next_draw_round(0);
    cup.set_comp_type(1);
    this
}

/// Writes the competition's substitute rules into a fixture: a stage (`STAGE_INDEX` not 0xff) whose parent competition
/// (the object of its competition id in `G_COMP_OBJECT_TABLE`) exists defers to the parent's `SET_FIXTURE_SUBSTITUTES`;
/// otherwise the low nibble of the fixture's `SQUAD_RULES` word becomes the substitutes named and the next nibble the
/// substitutions allowed (each & 0xf), the other bits kept.
/// Original: `Comp::set_fixture_substitutes` (0x48f2d0, comp.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn comp_set_fixture_substitutes(this: usize, fixture: usize) {
    let comp = League(this);
    if comp.stage_index() != 0xff {
        let table = read_usize(G_COMP_OBJECT_TABLE);
        if table != 0 {
            let parent = read_usize(table + read_u32(comp.competition().addr()) as usize * 4);
            if parent != 0 {
                covered!("cx01_1 substitutes from the parent");
                let set: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(read_usize(read_usize(parent) + comp_vtable::SET_FIXTURE_SUBSTITUTES));
                set(parent, fixture);
                return;
            }
        }
    }
    covered!("cx01_1 substitutes of the competition");
    let fixture = Fixture(fixture);
    let named = (comp.substitutes_named() & 0xf) as u16;
    let allowed = (comp.substitutions_allowed() & 0xf) as u16;
    fixture.set_squad_rules((fixture.squad_rules() & 0xff00) | allowed << 4 | named);
}

/// Comparer for `new_comp`: the original and the copy build the object from the same bytes; the 0x53 bytes of the
/// Comp base and the return must match.
pub(crate) unsafe extern "thiscall" fn compare_new_comp(this: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_NEW_COMP);
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(&[(this, 0x53)], || o(this), || new_comp(this));
    SCOREBOARD.record(same && r == n, || format!("new_comp({:#x}): original {:x?} rust {:x?}", this, mo, mr));
    r
}

/// Comparer for `new_cup`: as `compare_new_comp`, over the 0xad bytes up to the Cup round fields.
pub(crate) unsafe extern "thiscall" fn compare_new_cup(this: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_NEW_CUP);
    let (r, n, same, mo, mr) = crate::comparison::side_by_side(&[(this, 0xad)], || o(this), || new_cup(this));
    SCOREBOARD.record(same && r == n, || format!("new_cup({:#x}): original {:x?} rust {:x?}", this, mo, mr));
    r
}

/// Comparer for `comp_set_fixture_substitutes`: the fixture's `SQUAD_RULES` word must match.
pub(crate) unsafe extern "thiscall" fn compare_comp_set_fixture_substitutes(this: usize, fixture: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize)>(IDX_COMP_SET_FIXTURE_SUBSTITUTES);
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(fixture + fixture::SQUAD_RULES, 2)], || o(this, fixture), || comp_set_fixture_substitutes(this, fixture));
    SCOREBOARD.record(same, || format!("comp_set_fixture_substitutes({:#x}, {:#x}): original {:x?} rust {:x?}", this, fixture, mo, mr));
}

// ---------- cx01_2: the competition news texts: a club's fate, the prize money and the TV rights (comp.cpp) ----------

/// Writes the news text of a club's fate in a competition into Text `text`.
///
/// `Comp::build_fate_news_text(club, outcome, _, _, fixture, next_stage, _, verdict, body, text)` (thiscall, ret 0x28;
/// the third, fourth and seventh arguments are not read). With a fixture (a cup tie) the text is the shared cup line:
/// with `body`, `comp_util_write_cup_tie_result_news(club, fixture, verdict, outcome, next_stage, text)`, otherwise
/// `comp_util_write_cup_win_or_defeat_news(club, fixture, outcome, text)`. Without one, by the `outcome` byte: 5 the
/// club wins the competition, 0 promotion, 1 reaches the play-offs, 2 drops into the play-offs, 3 relegated. The line
/// is printed into the global text buffer 0xde1f64 (`FN_LANGLIB_SPRINTF`) with the club's short name and gender (club
/// index `club`) and, in the body, the competition's long name and gender (in the headline of a title, its short name
/// and gender; the other headlines carry only the club); then `exe::text_set_string` and the links: the club (0x7d5)
/// and the competition name (0x7d0), except in the other headlines and, for the body of a title, when the competition
/// is a friendly one (`exe::friendly_is_friendly_competition`). Any other outcome writes "ERROR: No league fate yet for
/// <short name>" (crt sprintf) as the text.
/// Original: `Comp::build_fate_news_text` (0x48c6d0, comp.cpp, thiscall, ret 0x28).
pub(crate) unsafe extern "thiscall" fn comp_build_fate_news_text(this: usize, club: i32, outcome: u32, _a3: u32, _a4: u32, fixture: usize, next_stage: u32,
    _a7: u32, verdict: u32, body: u32, text: usize) {
    if fixture != 0 {
        if body != 0 {
            covered!("cx01_2 fate: cup tie result");
            exe::comp_util_write_cup_tie_result_news(club as u32, fixture as u32, verdict, outcome, next_stage, text);
        } else {
            covered!("cx01_2 fate: cup win or defeat");
            exe::comp_util_write_cup_win_or_defeat_news(club as u32, fixture as u32, outcome, text);
        }
        return;
    }
    let lang_sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let comp = League(this).competition();
    let c = club_at(club as isize);
    let cg = c.short_gender_name() as i8 as i32;
    let team = c.addr() + club::SHORT_NAME;
    let (long, kg) = (comp.name_addr(), comp.gender_name() as i8 as i32);
    // (body format, headline format)
    let formats = match outcome as u8 {
        5 => (0x98acec, 0x989da4), // wins the competition
        0 => (0x99b744, 0x99b710), // promotion
        1 => (0x99b698, 0x99b664), // reaches the play-offs
        2 => (0x99b5e8, 0x99b5b0), // drops into the play-offs
        3 => (0x99b540, 0x99b510), // relegated
        _ => {
            covered!("cx01_2 fate: no fate");
            let sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
            sprintf(0xde1f64, 0x99b4ec, comp.short_name_addr()); // "ERROR: No league fate yet for %s"
            exe::text_set_string(text, 0xde1f64 as *const u8);
            return;
        }
    };
    if body != 0 {
        covered!("cx01_2 fate: body");
        lang_sprintf(0xde1f64, formats.0, cg, cg, kg, kg, team, long);
        exe::text_set_string(text, 0xde1f64 as *const u8);
        exe::text_add_link(text, team as *const u8, 0x7d5, c);
        if outcome as u8 == 5 && exe::friendly_is_friendly_competition(read_usize(G_FRIENDLY), comp) != 0 {
            return;
        }
        exe::text_add_link(text, long as *const u8, 0x7d0, comp);
    } else if outcome as u8 == 5 {
        covered!("cx01_2 fate: title headline");
        let (short, sg) = (comp.short_name_addr(), comp.short_gender_name() as i8 as i32);
        lang_sprintf(0xde1f64, formats.1, cg, cg, sg, sg, team, short);
        exe::text_set_string(text, 0xde1f64 as *const u8);
        exe::text_add_link(text, team as *const u8, 0x7d5, c);
        exe::text_add_link(text, short as *const u8, 0x7d0, comp);
    } else {
        covered!("cx01_2 fate: headline");
        lang_sprintf(0xde1f64, formats.1, cg, cg, team);
        exe::text_set_string(text, 0xde1f64 as *const u8);
        exe::text_add_link(text, team as *const u8, 0x7d5, c);
    }
}

/// An amount of money as the news show it: `Cash::get_display_amount` (flags 6) formatted by `cash_format_money` into a
/// 30-byte buffer.
unsafe fn news_money_text(amount: u32) -> [u8; 0x1e] {
    let mut money = [0u8; 0x1e];
    exe::cash_format_money(money.as_mut_ptr() as usize, 0x1e, exe::cash_get_display_amount(&amount, 6), 6);
    money
}

/// Writes the prize money news (type 0x1a) into Text `out`.
///
/// `Comp::write_prize_money_news_text(news, body, out)` (thiscall, ret 0xc). The news slots: 1 the amount, 2 the club
/// index, 3 the final position (byte), 4 the round, 5 the opponent's club index, 6 whether the club won (byte), 7 the
/// kind (byte). The amount is shown through `news_money_text`. The headline (`body` 0) is the club and the amount
/// (format 0x99b844), with the club link (0x7d5). The body: with a final position above 0, the club, the amount, the
/// position as an ordinal (`exe::utils_format_ordinal(position, −1)`) and the competition's long name (0x99bc18);
/// otherwise with a round, the club, the amount and the competition, stage and round label in form 1
/// (`exe::comp_util_format_comp_stage_round_label`, 300 bytes, gendered by `exe::comp_util_get_label_gender`, 0x99bb78);
/// otherwise kind 1 (0x99bad8) or 2 (0x99ba2c) the club, the amount and the competition's long name; otherwise, with
/// an opponent (index above −1), the club, the amount, the opponent and the competition (0x99b95c when the club won,
/// else 0x99b88c), and with none nothing at all. Each line goes to the global text buffer 0xde1f64
/// (`FN_LANGLIB_SPRINTF`) with the genders first, then `exe::text_set_string` and the links: the club (0x7d5), the
/// opponent (0x7d5) and the competition name or the label (0x7d0, the competition).
/// Original: `Comp::write_prize_money_news_text` (0x48e590, comp.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn comp_write_prize_money_news_text(this: usize, news: usize, body: u32, out: usize) {
    let lang_sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let comp = League(this).competition();
    let amount = exe::newsitem_get_slot(news, 1);
    let c = club_at(exe::newsitem_get_slot(news, 2) as i32 as isize);
    let cg = c.short_gender_name() as i8 as i32;
    let team = c.addr() + club::SHORT_NAME;
    if body == 0 {
        covered!("cx01_2 prize money headline");
        let money = news_money_text(amount);
        lang_sprintf(0xde1f64, 0x99b844, cg, cg, team, money.as_ptr() as usize);
        exe::text_set_string(out, 0xde1f64 as *const u8);
        exe::text_add_link(out, team as *const u8, 0x7d5, c);
        return;
    }
    let position = exe::newsitem_get_slot(news, 3) as i8;
    let round = exe::newsitem_get_slot(news, 4);
    let opponent = exe::newsitem_get_slot(news, 5) as i32;
    let won = exe::newsitem_get_slot(news, 6) as i8;
    let kind = exe::newsitem_get_slot(news, 7) as i8;
    let money = news_money_text(amount);
    let (long, kg) = (comp.name_addr(), comp.gender_name() as i8 as i32);
    if position > 0 {
        covered!("cx01_2 prize money for a position");
        let ordinal = exe::utils_format_ordinal(position as i32, -1);
        lang_sprintf(0xde1f64, 0x99bc18, cg, cg, kg, kg, team, money.as_ptr() as usize, ordinal, long);
    } else if round as u16 != 0 {
        covered!("cx01_2 prize money for a round");
        let mut label = [0u8; 0x12c];
        exe::comp_util_format_comp_stage_round_label(comp, 0, round, 1, label.as_mut_ptr(), 0x12c);
        let lg = exe::comp_util_get_label_gender(comp.addr() as u32, 0, round, 1) as i8 as i32;
        lang_sprintf(0xde1f64, 0x99bb78, cg, cg, lg, lg, team, money.as_ptr() as usize, label.as_ptr() as usize);
        exe::text_set_string(out, 0xde1f64 as *const u8);
        exe::text_add_link(out, team as *const u8, 0x7d5, c);
        exe::text_add_link(out, label.as_ptr(), 0x7d0, comp);
        return;
    } else if kind == 1 || kind == 2 {
        covered!("cx01_2 prize money for a title or runners up");
        lang_sprintf(0xde1f64, if kind == 1 { 0x99bad8 } else { 0x99ba2c }, cg, cg, kg, kg, team, money.as_ptr() as usize, long);
    } else if opponent > -1 {
        covered!("cx01_2 prize money for a match");
        let o = club_at(opponent as isize);
        let og = o.short_gender_name() as i8 as i32;
        let rival = o.addr() + club::SHORT_NAME;
        lang_sprintf(0xde1f64, if won != 0 { 0x99b95c } else { 0x99b88c }, cg, cg, og, og, kg, kg, team, money.as_ptr() as usize, rival, long);
        exe::text_set_string(out, 0xde1f64 as *const u8);
        exe::text_add_link(out, team as *const u8, 0x7d5, c);
        exe::text_add_link(out, rival as *const u8, 0x7d5, o);
        exe::text_add_link(out, long as *const u8, 0x7d0, comp);
        return;
    } else {
        return;
    }
    exe::text_set_string(out, 0xde1f64 as *const u8);
    exe::text_add_link(out, team as *const u8, 0x7d5, c);
    exe::text_add_link(out, long as *const u8, 0x7d0, comp);
}

/// Writes the TV rights news (type 0x1f) into Text `out`.
///
/// `Comp::write_tv_rights_news_text(news, body, out)` (thiscall, ret 0xc). The news slots: 0 the club index, 2 the
/// amount, 3 the season year. The amount is shown through `news_money_text`. The headline (`body` 0) is the club and
/// the amount (format 0x99bcd4), with the club link (0x7d5). The body is the club, the amount, the competition's short
/// name and the season (`exe::key_nation_format_club_season(year, club, buffer, 20)`), format 0x99bd1c, with the club
/// (0x7d5) and the competition's short name (0x7d0) links. The lines go to the global text buffer 0xde1f64
/// (`FN_LANGLIB_SPRINTF`) with the genders first, then `exe::text_set_string`.
/// Original: `Comp::write_tv_rights_news_text` (0x48eb00, comp.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn comp_write_tv_rights_news_text(this: usize, news: usize, body: u32, out: usize) {
    let lang_sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let c = club_at(exe::newsitem_get_slot(news, 0) as i32 as isize);
    let amount = exe::newsitem_get_slot(news, 2);
    let cg = c.short_gender_name() as i8 as i32;
    let team = c.addr() + club::SHORT_NAME;
    if body == 0 {
        covered!("cx01_2 tv rights headline");
        let money = news_money_text(amount);
        lang_sprintf(0xde1f64, 0x99bcd4, cg, cg, team, money.as_ptr() as usize);
        exe::text_set_string(out, 0xde1f64 as *const u8);
        exe::text_add_link(out, team as *const u8, 0x7d5, c);
        return;
    }
    covered!("cx01_2 tv rights body");
    let year = exe::newsitem_get_slot(news, 3);
    let money = news_money_text(amount);
    let mut season = [0u8; 0x14];
    exe::key_nation_format_club_season(year, c, season.as_mut_ptr() as usize, 0x14);
    let comp = League(this).competition();
    let (short, sg) = (comp.short_name_addr(), comp.short_gender_name() as i8 as i32);
    lang_sprintf(0xde1f64, 0x99bd1c, cg, cg, sg, sg, team, money.as_ptr() as usize, short, season.as_ptr() as usize);
    exe::text_set_string(out, 0xde1f64 as *const u8);
    exe::text_add_link(out, team as *const u8, 0x7d5, c);
    exe::text_add_link(out, short as *const u8, 0x7d0, comp);
}

/// Comparer for `comp_build_fate_news_text`: the original into the real Text and the copy into a local one
/// (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_comp_build_fate_news_text(this: usize, club: i32, outcome: u32, a3: u32, a4: u32, fixture: usize, next_stage: u32,
    a7: u32, verdict: u32, body: u32, text: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, i32, u32, u32, u32, usize, u32, u32, u32, u32, usize)>(IDX_COMP_BUILD_FATE_NEWS_TEXT);
    compare_text_writer(text, || o(this, club, outcome, a3, a4, fixture, next_stage, a7, verdict, body, text),
        |t| comp_build_fate_news_text(this, club, outcome, a3, a4, fixture, next_stage, a7, verdict, body, t),
        || format!("comp_build_fate_news_text({:#x}, club {}, outcome {}, fixture {:#x}, body {})", this, club, outcome as u8, fixture, body));
}

/// Comparer for `comp_write_prize_money_news_text` (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_comp_write_prize_money_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_COMP_WRITE_PRIZE_MONEY_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, body, out), |t| comp_write_prize_money_news_text(this, news, body, t),
        || format!("comp_write_prize_money_news_text({:#x}, news {:#x}, body {})", this, news, body));
}

/// Comparer for `comp_write_tv_rights_news_text` (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_comp_write_tv_rights_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_COMP_WRITE_TV_RIGHTS_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, body, out), |t| comp_write_tv_rights_news_text(this, news, body, t),
        || format!("comp_write_tv_rights_news_text({:#x}, news {:#x}, body {})", this, news, body));
}

// ---------- cx01_3: the promotion and relegation override news and a club's progress in the statistics (comp.cpp) ----------

/// Posts the news (type 0x23) of a club relegated because of its parent club, or refused promotion, to the managers of
/// this competition's division and of the other competition's.
///
/// `Comp::send_promotion_relegation_override_news(other, club, parent, kind)` (thiscall, ret 0x10; SEH frame only for
/// the local news item). Without a club, the comp.cpp error box (line 0x897) and nothing else. Otherwise a local news
/// item 0x23 (`exe::new_newsitem`) with slot 0 this competition's id, 1 the club's id, 2 the parent club's id and 3 the
/// other competition record's id (−1 for none), 4 the kind (sign-extended byte: 1 relegated because of the parent
/// club, 2 not promoted); delivered to this competition's division managers (`exe::news_send_to_division_managers`)
/// and, with another competition, to its division's too.
/// Original: `Comp::send_promotion_relegation_override_news` (0x48ece0, comp.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn comp_send_promotion_relegation_override_news(this: usize, other: usize, club: usize, parent: usize, kind: u32) {
    if club == 0 {
        show_error_at(0x99b80c, 0x897); // "E:\dev\CM3\cm3 00-01\cm3\code\comp\comp.cpp"
        return;
    }
    covered!("cx01_3 override news");
    let comp = League(this).competition();
    let id_or_none = |p: usize| if p != 0 { read_u32(p) } else { u32::MAX };
    let mut n = [0u8; 0xe8];
    let p = n.as_mut_ptr() as usize;
    exe::new_newsitem(p, 0x23, 0);
    exe::newsitem_set_slot(p, 0, read_u32(comp.addr()));
    exe::newsitem_set_slot(p, 1, read_u32(club));
    exe::newsitem_set_slot(p, 2, id_or_none(parent));
    exe::newsitem_set_slot(p, 3, id_or_none(other));
    exe::newsitem_set_slot(p, 4, kind as u8 as i8 as i32 as u32);
    exe::news_send_to_division_managers(read_usize(G_NEWS), p, comp);
    if other != 0 {
        exe::news_send_to_division_managers(read_usize(G_NEWS), p, other);
    }
}

/// The competition record with id `id` (`G_CLUB_COMP_TABLE`, 0x6b bytes each).
unsafe fn competition_record(id: u32) -> Competition {
    Competition(read_usize(G_CLUB_COMP_TABLE).wrapping_add((id as usize).wrapping_mul(0x6b)))
}

/// Writes the promotion and relegation override news (type 0x23) into Text `out`.
///
/// `Comp::write_promotion_relegation_override_news_text(news, body, out)` (thiscall, ret 0xc). The news slots: 1 the
/// club index, 2 the parent club index, 3 the other competition's id, 4 the kind (byte). Kind 1, a reserve club
/// relegated because of its parent club: the body has the club, this competition's long name, the parent club and the
/// other competition's short name (format 0x99bf24), with links to the club and the parent club (0x7d5) and to both
/// competitions (0x7d0, the other one's record as the data); the headline has the club and this competition's short
/// name (0x99be0c), linked. Kind 2, a promotion refused: the body has the club and this competition's long name
/// (0x99be70), linked; the headline only the club (0x99bddc), linked. Any other kind writes nothing. The lines go to
/// the global text buffer 0xde1f64 (`FN_LANGLIB_SPRINTF`) with the genders first, then `exe::text_set_string`.
/// Defect of the original: in the kind 1 body this competition's long name goes with its short name's gender (+0x52).
/// Original: `Comp::write_promotion_relegation_override_news_text` (0x48ee40, comp.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn comp_write_promotion_relegation_override_news_text(this: usize, news: usize, body: u32, out: usize) {
    let lang_sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let kind = exe::newsitem_get_slot(news, 4) as u8;
    if kind != 1 && kind != 2 {
        return;
    }
    let comp = League(this).competition();
    let c = club_at(exe::newsitem_get_slot(news, 1) as i32 as isize);
    if body != 0 && kind == 1 {
        covered!("cx01_3 override text: reserve club relegated");
        let parent = club_at(exe::newsitem_get_slot(news, 2) as i32 as isize);
        let other = competition_record(exe::newsitem_get_slot(news, 3));
        let (team, rival) = (c.addr() + club::SHORT_NAME, parent.addr() + club::SHORT_NAME);
        let (cg, pg) = (c.short_gender_name() as i8 as i32, parent.short_gender_name() as i8 as i32);
        let kg = comp.short_gender_name() as i8 as i32; // the defect: the long name below goes with this gender
        let og = other.short_gender_name() as i8 as i32;
        lang_sprintf(0xde1f64, 0x99bf24, cg, cg, kg, kg, pg, pg, og, og, team, comp.name_addr(), rival, other.short_name_addr());
        exe::text_set_string(out, 0xde1f64 as *const u8);
        exe::text_add_link(out, team as *const u8, 0x7d5, c);
        exe::text_add_link(out, rival as *const u8, 0x7d5, parent);
        exe::text_add_link(out, comp.name_addr() as *const u8, 0x7d0, comp);
        exe::text_add_link(out, other.short_name_addr() as *const u8, 0x7d0, other);
        return;
    }
    let team = c.addr() + club::SHORT_NAME;
    let cg = c.short_gender_name() as i8 as i32;
    let name = match (body != 0, kind) {
        (true, _) => {
            covered!("cx01_3 override text: promotion refused");
            lang_sprintf(0xde1f64, 0x99be70, cg, cg, comp.gender_name() as i8 as i32, comp.gender_name() as i8 as i32, team, comp.name_addr());
            Some(comp.name_addr())
        }
        (false, 1) => {
            covered!("cx01_3 override text: relegated headline");
            let sg = comp.short_gender_name() as i8 as i32;
            lang_sprintf(0xde1f64, 0x99be0c, cg, cg, sg, sg, team, comp.short_name_addr());
            Some(comp.short_name_addr())
        }
        _ => {
            covered!("cx01_3 override text: not promoted headline");
            lang_sprintf(0xde1f64, 0x99bddc, cg, cg, team);
            None
        }
    };
    exe::text_set_string(out, 0xde1f64 as *const u8);
    exe::text_add_link(out, team as *const u8, 0x7d5, c);
    if let Some(name) = name {
        exe::text_add_link(out, name as *const u8, 0x7d0, comp);
    }
}

/// Stores a club's three stage codes in the competition statistics: a stage (`STAGE_INDEX` not 0xff) passes the call on
/// to its parent competition's `SET_CLUB_PROGRESS` (the object of its competition id in `G_COMP_OBJECT_TABLE`, not
/// checked for null); otherwise the club's entry in the statistics (`exe::comp_stats_find_club_entry`) gets the codes as
/// its current, best and worst positions. The second argument is not read.
/// Original: `Comp::set_club_progress` (0x48e380, comp.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn comp_set_club_progress(this: usize, club: usize, arg: u32, current: u32, best: u32, worst: u32) {
    let comp = League(this);
    if comp.stage_index() != 0xff {
        covered!("cx01_3 progress to the parent");
        let parent = read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_u32(comp.competition().addr()) as usize * 4);
        let set: unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32) = core::mem::transmute(read_usize(read_usize(parent) + comp_vtable::SET_CLUB_PROGRESS));
        set(parent, club, arg, current, best, worst);
        return;
    }
    covered!("cx01_3 progress in the statistics");
    let entry = CompStatsClub(exe::comp_stats_find_club_entry(comp.comp_stats(), club));
    entry.set_current_position(current as u8);
    entry.set_best_position(best as u8);
    entry.set_worst_position(worst as u8);
}

/// Comparer for `comp_send_promotion_relegation_override_news`: it delivers the news (cannot run twice); only the
/// original runs.
pub(crate) unsafe extern "thiscall" fn compare_comp_send_promotion_relegation_override_news(this: usize, other: usize, club: usize, parent: usize, kind: u32) {
    original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, u32)>(IDX_COMP_SEND_PROMOTION_RELEGATION_OVERRIDE_NEWS)(this, other, club, parent, kind)
}

/// Comparer for `comp_write_promotion_relegation_override_news_text` (`compare_text_writer`).
pub(crate) unsafe extern "thiscall" fn compare_comp_write_promotion_relegation_override_news_text(this: usize, news: usize, body: u32, out: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_COMP_WRITE_PROMOTION_RELEGATION_OVERRIDE_NEWS_TEXT);
    compare_text_writer(out, || o(this, news, body, out), |t| comp_write_promotion_relegation_override_news_text(this, news, body, t),
        || format!("comp_write_promotion_relegation_override_news_text({:#x}, news {:#x}, body {})", this, news, body));
}

/// Comparer for `comp_set_club_progress`: the three position bytes of the club's entry in the statistics of the
/// competition that keeps them (this one, or the parent for a stage) side by side; with no statistics or no entry,
/// only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_comp_set_club_progress(this: usize, club: usize, arg: u32, current: u32, best: u32, worst: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32, u32, u32)>(IDX_COMP_SET_CLUB_PROGRESS);
    let comp = League(this);
    let owner = if comp.stage_index() != 0xff {
        League(read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_u32(comp.competition().addr()) as usize * 4))
    } else {
        comp
    };
    let stats = if owner.is_null() { 0 } else { owner.comp_stats() };
    let entry = if stats != 0 { exe::comp_stats_find_club_entry(stats, club) } else { 0 };
    if entry == 0 {
        return o(this, club, arg, current, best, worst);
    }
    let (_, _, same, mo, mr) = crate::comparison::side_by_side(&[(entry + comp_stats_club::CURRENT_POSITION, 3)], || o(this, club, arg, current, best, worst),
        || comp_set_club_progress(this, club, arg, current, best, worst));
    SCOREBOARD.record(same, || format!("comp_set_club_progress({:#x}, club {:#x}, {}, {}, {}): original {:x?} rust {:x?}", this, club, current as u8, best as u8, worst as u8, mo, mr));
}

// ---------- cx01_4: a club still in contention, a competition's first date and a cup round's extra fixtures (comp.cpp, Cup.cpp) ----------

/// Tells whether a club is still in contention in a competition (1/0).
///
/// Never in contention (0) when there is no reserve competition object (`G_RESERVE_COMP`) or the competition is a
/// reserve or minor one (`exe::comp_is_reserve_or_minor_comp`), nor when there is no friendly object (`G_FRIENDLY`) or
/// the competition is a friendly one. A stage (`STAGE_INDEX` not 0xff) answers 1. Otherwise 0 when the club's entry in
/// the statistics has equal best and worst positions other than 0 (its place is decided); then the stages are searched
/// from the current one (`CURRENT_STAGE`, as a signed byte) back to the competition itself (−1): in a cup stage
/// (`COMP_TYPE` 1) a club in the team table (6-byte entries, `TEAM_COUNT`) answers 1; in a league stage (2) a club in
/// the table (`league_table_row::SIZE` rows, `CLUB_COUNT`) answers 0 when its status is decided (0xfe, 7, 6 or 5),
/// otherwise whether its best and worst possible positions still differ. A club found nowhere, or a current stage below
/// −1, answers 1.
/// Original: `Comp::is_club_still_in_contention` (0x48f150, comp.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn comp_is_club_still_in_contention(this: usize, club: usize) -> u32 {
    let comp = League(this);
    let reserve = read_usize(G_RESERVE_COMP);
    if reserve == 0 || exe::comp_is_reserve_or_minor_comp(reserve, comp.competition()) != 0 {
        return 0;
    }
    let friendly = read_usize(G_FRIENDLY);
    if friendly == 0 || exe::friendly_is_friendly_competition(friendly, comp.competition()) != 0 {
        return 0;
    }
    if comp.stage_index() != 0xff {
        return 1;
    }
    if comp.comp_stats() != 0 {
        let entry = CompStatsClub(exe::comp_stats_find_club_entry(comp.comp_stats(), club));
        if !entry.is_null() && entry.best_position() == entry.worst_position() && entry.best_position() != 0 {
            covered!("cx01_4 contention: place decided");
            return 0;
        }
    }
    let mut k = comp.current_stage() as u8 as i8;
    while k >= -1 {
        let stage = League(if k == -1 { this } else { read_usize(comp.stages() + k as isize as usize * 4) });
        let n = stage.club_count(); // the cup's TEAM_COUNT at the same offset
        match stage.comp_type() {
            1 => {
                let teams = Cup(stage.addr()).team_table();
                for i in 0..n.max(0) as usize {
                    if teams != 0 && read_usize(teams + 6 * i) == club {
                        covered!("cx01_4 contention: in a cup");
                        return 1;
                    }
                }
            }
            2 => {
                for i in 0..n.max(0) as usize {
                    let table = stage.table();
                    if table != 0 && read_usize(table + league_table_row::SIZE * i) == club {
                        covered!("cx01_4 contention: in a league");
                        let row = table + league_table_row::SIZE * i;
                        return match read_u8(row + league_table_row::STATUS) {
                            0xfe | 7 | 6 | 5 => 0,
                            _ => (read_u8(row + league_table_row::BEST_POSSIBLE_POSITION) != read_u8(row + league_table_row::WORST_POSSIBLE_POSITION)) as u32,
                        };
                    }
                }
            }
            _ => {}
        }
        k -= 1;
    }
    1
}

/// Writes into `out` (8 bytes) the date of the competition's first scheduled entry and returns `out`.
///
/// Asks the competition for its whole schedule (`comp_vtable::CREATE_SCHEDULE` with stage −1). With one, the first
/// entry's date: in a league-style schedule (the flag set by the call) the day word +0 and the year word +2, otherwise
/// the day word +3 and the signed year byte +5, each year relative to the competition's `YEAR`
/// (`exe::new_date`), copied over the default date (`exe::date_date_54a110`, `exe::date_operator_3d`); the schedule is
/// freed. Without one, the default date.
/// Original: `Comp::get_first_schedule_date` (0x48f340, comp.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn comp_get_first_schedule_date(this: usize, out: usize) -> usize {
    let comp = League(this);
    let mut date = [0u8; 8];
    exe::date_date_54a110(date.as_mut_ptr() as usize);
    let (mut rounds, mut extra, mut league) = (0i16, 0i16, 0i32);
    let schedule: unsafe extern "thiscall" fn(usize, i32, *mut i16, *mut i16, *mut i32) -> usize = core::mem::transmute(read_usize(read_usize(this) + comp_vtable::CREATE_SCHEDULE));
    let s = schedule(this, -1, &mut rounds, &mut extra, &mut league);
    if s != 0 {
        let (day, year) = if league != 0 {
            covered!("cx01_4 first date of a league schedule");
            (read_u16(s), read_u16(s + 2).wrapping_add(comp.year() as u16))
        } else {
            covered!("cx01_4 first date of a cup schedule");
            (read_u16(s + 3), (read_u8(s + 5) as i8 as i16 as u16).wrapping_add(comp.year() as u16))
        };
        let (mut first, mut scratch) = ([0u8; 8], [0u8; 8]);
        exe::new_date(first.as_mut_ptr() as usize, day as u32, year as u32);
        exe::date_operator_3d(date.as_mut_ptr() as usize, scratch.as_mut_ptr() as usize, first.as_ptr() as usize);
        exe::crt_free(s);
    }
    core::ptr::copy_nonoverlapping(date.as_ptr(), out as *mut u8, 8);
    out
}

/// The two fixtures that `label_round_extra_fixtures` labels (each with the value its `ROUND_NAME` gets), found
/// without writing; with `write`, labelled as they are found.
unsafe fn round_extra_fixtures(this: usize, round: i16, home: u32, away: u32, write: bool) -> [(usize, i16); 2] {
    let cup = Cup(this);
    let record = CupRound(cup.round_table() + round as isize as usize * 0x68);
    let comp_id = read_u32(League(this).competition().addr()) as i32;
    let (mut date, mut scratch, mut moved) = ([0u8; 8], [0u8; 8], [0u8; 8]);
    let d = date.as_mut_ptr() as usize;
    exe::new_date(d, record.day() as u16 as u32, (record.year_offset() as i8 as i16).wrapping_add(cup.year()) as u16 as u32);
    let earlier = exe::date_sub_weeks(d, &mut scratch, 2);
    exe::date_operator_3d(d, moved.as_mut_ptr() as usize, earlier);
    let mut found = [(0usize, 0i16); 2];
    for (k, step) in [3i16, 4].into_iter().enumerate() {
        let (mut year, mut day, mut slice) = (read_u16(d + 2), read_u16(d), 0u8);
        let f = find_next_fixture(read_usize(G_FIXTURE_MANAGER), &mut year, &mut day, &mut slice, 1, comp_id, round as i32, home as i32, away as i32, u32::MAX, u32::MAX, u32::MAX);
        if f == 0 {
            break;
        }
        let fixture = Fixture(f);
        let name = record.round_code().wrapping_add(step);
        found[k] = (f, name);
        if write {
            fixture.set_round_name(name);
        }
        if k == 0 {
            // the search goes on from the day after this fixture
            let mut on = [0u8; 8];
            exe::new_date(on.as_mut_ptr() as usize, fixture.day() as u32, fixture.year() as u32);
            exe::date_operator_3d(d, scratch.as_mut_ptr() as usize, on.as_ptr() as usize);
            let next = exe::date_add_days(d, moved.as_mut_ptr() as usize, 1);
            exe::date_operator_3d(d, scratch.as_mut_ptr() as usize, next);
        }
    }
    found
}

/// Labels a cup round's two extra fixtures between the same clubs: from two weeks before the round's date
/// (`CupRound` day and year offset, the cup's `YEAR`; `exe::date_sub_weeks`), the next fixture of this competition, this
/// round number and the two clubs (`find_next_fixture` forward from slice 0, the other filters −1) gets the round's code
/// + 3 as its `ROUND_NAME`; then, from the day after it, the next one gets the code + 4. The search stops at the first
/// one not found.
/// Original: `Cup::label_round_extra_fixtures` (0x522c70, Cup.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn cup_label_round_extra_fixtures(this: usize, round: u32, home: u32, away: u32) {
    covered!("cx01_4 cup round extra fixtures");
    round_extra_fixtures(this, round as i16, home, away, true);
}

/// Comparer for `comp_is_club_still_in_contention` (the value).
pub(crate) unsafe extern "thiscall" fn compare_comp_is_club_still_in_contention(this: usize, club: usize) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_COMP_IS_CLUB_STILL_IN_CONTENTION)(this, club);
    let n = comp_is_club_still_in_contention(this, club);
    SCOREBOARD.record(r == n, || format!("comp_is_club_still_in_contention({:#x}, club {:#x}): original {} rust {}", this, club, r, n));
    r
}

/// Comparer for `comp_get_first_schedule_date`: the original into `out` and the copy into a local date; the 8 bytes and
/// the return (the copy's own local) must match. A cup must not build its round table twice (the Cup.cpp box): there
/// only the original runs.
pub(crate) unsafe extern "thiscall" fn compare_comp_get_first_schedule_date(this: usize, out: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_COMP_GET_FIRST_SCHEDULE_DATE)(this, out);
    if League(this).comp_type() != 2 {
        return r;
    }
    let mut mine = [0u8; 8];
    let n = comp_get_first_schedule_date(this, mine.as_mut_ptr() as usize);
    let theirs = core::slice::from_raw_parts(out as *const u8, 8);
    SCOREBOARD.record(r == out && n == mine.as_ptr() as usize && theirs == mine, || format!("comp_get_first_schedule_date({:#x}): original {:x?} rust {:x?}", this, theirs, mine));
    r
}

/// Comparer for `cup_label_round_extra_fixtures`: the copy finds the fixtures without writing, then the original runs;
/// the fixtures it labelled must be the copy's, with the same names.
pub(crate) unsafe extern "thiscall" fn compare_cup_label_round_extra_fixtures(this: usize, round: u32, home: u32, away: u32) {
    let plan = round_extra_fixtures(this, round as i16, home, away, false);
    original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32)>(IDX_CUP_LABEL_ROUND_EXTRA_FIXTURES)(this, round, home, away);
    let ok = plan.iter().all(|&(f, name)| f == 0 || Fixture(f).round_name() == name);
    SCOREBOARD.record(ok, || format!("cup_label_round_extra_fixtures({:#x}, round {}, {}, {}): planned {:x?}, names {:x?}", this, round as i16, home as i32, away as i32,
        plan, plan.iter().map(|&(f, _)| if f != 0 { Fixture(f).round_name() } else { 0 }).collect::<Vec<_>>()));
}

// ---------- cx01_5: the grammatical gender of a stage, round or group name (comp_util.cpp) ----------

/// The stage, round and group name ids that have a gender in some language of `comp_util_get_stage_name_gender` (323,
/// from 0 to 1155; read from the original's switches for every language, style and id).
const STAGE_NAME_GENDER_IDS: [u16; 323] = [
    0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0xa, 0xb, 0xc, 0xd, 0xe, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1e, 0x1f, 0x20,
    0x21, 0x22, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x32, 0x33, 0x34, 0x35, 0x36, 0x3c, 0x3d, 0x3e, 0x3f, 0x40, 0x46, 0x47, 0x48,
    0x49, 0x4a, 0x50, 0x51, 0x52, 0x53, 0x54, 0x5a, 0x5b, 0x5c, 0x5d, 0x5e, 0x64, 0x65, 0x66, 0x67, 0x68, 0x6e, 0x6f, 0x70,
    0x71, 0x72, 0x78, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x8c, 0x8d, 0x8e, 0x8f, 0x90, 0x96,
    0x97, 0x98, 0x99, 0x9a, 0x9b, 0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8,
    0xbe, 0xbf, 0xc0, 0xc1, 0xc2, 0xc8, 0xc9, 0xca, 0xcb, 0xcc, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xdc, 0xdd, 0xde, 0xdf, 0xe0,
    0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xf0, 0xf3, 0xf4, 0xfa, 0xfd, 0xfe, 0x104, 0x107, 0x108, 0x10e, 0x111, 0x112, 0x118, 0x11b, 0x11c,
    0x122, 0x125, 0x126, 0x12c, 0x136, 0x137, 0x138, 0x139, 0x13a, 0x140, 0x143, 0x144, 0x14a, 0x14d, 0x14e, 0x154, 0x157, 0x158, 0x15e, 0x161,
    0x162, 0x168, 0x16b, 0x16c, 0x172, 0x175, 0x176, 0x3e8, 0x3e9, 0x3ea, 0x3eb, 0x3ec, 0x3ed, 0x3ee, 0x3ef, 0x3f0, 0x3f1, 0x3f2, 0x3f3, 0x3f4,
    0x3f5, 0x3f6, 0x3f7, 0x3f8, 0x3f9, 0x3fa, 0x3fb, 0x3fc, 0x3fd, 0x3fe, 0x3ff, 0x400, 0x401, 0x402, 0x403, 0x404, 0x405, 0x406, 0x407, 0x408,
    0x409, 0x40a, 0x40b, 0x40c, 0x40d, 0x40e, 0x40f, 0x410, 0x411, 0x412, 0x413, 0x414, 0x415, 0x416, 0x417, 0x418, 0x419, 0x41a, 0x41b, 0x41c,
    0x41d, 0x41e, 0x41f, 0x420, 0x421, 0x422, 0x423, 0x424, 0x425, 0x426, 0x427, 0x428, 0x429, 0x42a, 0x42b, 0x42c, 0x42d, 0x42e, 0x42f, 0x430,
    0x431, 0x432, 0x433, 0x434, 0x435, 0x436, 0x437, 0x438, 0x439, 0x43a, 0x43b, 0x43c, 0x43d, 0x43e, 0x43f, 0x440, 0x441, 0x442, 0x443, 0x444,
    0x445, 0x446, 0x447, 0x448, 0x449, 0x44a, 0x44b, 0x44c, 0x44d, 0x44e, 0x44f, 0x450, 0x451, 0x452, 0x453, 0x454, 0x455, 0x456, 0x457, 0x458,
    0x459, 0x45a, 0x45b, 0x45c, 0x45d, 0x45e, 0x45f, 0x460, 0x461, 0x462, 0x463, 0x464, 0x465, 0x466, 0x467, 0x468, 0x469, 0x46a, 0x46b, 0x46c,
    0x46d, 0x46e, 0x46f, 0x470, 0x471, 0x472, 0x473, 0x474, 0x475, 0x476, 0x477, 0x478, 0x479, 0x47a, 0x47b, 0x47c, 0x47d, 0x47e, 0x47f, 0x480,
    0x481, 0x482, 0x483,
];

/// The gender of each id of `STAGE_NAME_GENDER_IDS` (a digit; '-' = not in that table), one row per language and
/// style: languages 2, 3, 4, 5 and 9, each with any style and then with style 3.
const STAGE_NAME_GENDERS: [&str; 10] = [
    // language 2, style any
    concat!("-22522222222222222222222222222222222222222222222222222222222223222221111122222211111232233111111111132233222",
            "222222222222222222221111111113333333222221111111111111112222222222222222222222232222222222222221111100113312",
            "21131122222222222222222001100110111111111111111111322222132222231111222222222222221222222222222222111222222"),
    // language 2, style 3
    concat!("-33333233332333332333323333233332333323333233332333323333233333333333333333333333333333333333333333333333233",
            "332333323333233332221331331333333333222223333333333333332222222222222222222222222222222222222222221100113313",
            "311-1122222222222222222001111110111111111111111111111111111111111111111111222222221211111222222222111222222"),
    // language 3, style any
    concat!("033333233332333332333323333233332333323333233332333323333233333333333333333333333333333333322333333333333233",
            "332333323333233333332332332333333333333332330000003330003332222222222222222222202222222222222222222222222212",
            "22242222222222222222223002222221222222222222222244222222430000021111222222222222222000000222222224222222222"),
    // language 3, style 3
    concat!("033443244442444442444424444244442444424444244442444424444244444444444444444444444444444444422433444444444244",
            "442444443333233333332442332443443443444444440000004440004442222222222222222222202222222222222222222222224412",
            "222-2222222222222222223002222221222222222222222244222222430000021111222222222222222022222222222224222222222"),
    // language 4, style any
    concat!("-33413133411334111334113341133411334113341133411334113341133415334123333323334133333254355333333333353355133",
            "411334113341133413331111111111111111333413333333333333333411111111111111111111171111111111111113333311335535",
            "53331111111111111111115333311333111111111111111111111111111111111111111111111111111111111111111111311111111"),
    // language 4, style 3
    concat!("-33773777777777777777777777777777777777777777777777777777777775777777777773777777777757777777777777757777777",
            "777777777777777773331111111111111111377777777777777777773771111111111111111111171111111111111113333311335535",
            "53331111111111111111115333311333111111111111111111111111111111111111111111111111111111111111111111311111111"),
    // language 5, style any
    concat!("-2222122222222222222222-222222222222222222222222222222222222221222222222221222222222112222222222222212222222",
            "222222222222222222222222222221221221122222222222222222221221111111111111111111131111111111111111112222221121",
            "11122211111111111111111222211222111122222222222222111111211111212222111111111111111211111111111111222111111"),
    // language 5, style 3
    concat!("-4444324444244444244442-444244442444424444244442444424444244443444444444443444444444334444444444444434444244",
            "442444424444244442442332332331331331122224444444444444441221111111111111111111131111111111111111112222221121",
            "11122211111111111111111222211222111122222222222222111111211111212222111111111111111111111111111111222111111"),
    // language 9, style any
    concat!("-11110111111111111111111111111111111111111111111111111111111112111111111100111111111101111011111111101111111",
            "111111111111111111111111111110000001011111111111111111110110000000000000000000030000000000000001111100110010",
            "01111100000000000000000001111111000011111111111111001111100000001111000000000000001000000000000000111000000"),
    // language 9, style 3
    concat!("-33330333333333333333333333333333333333333333333333333333333332333333333323333333333323333333333333323333333",
            "333333333333333333331111111110000001333333333333333333333330000000000000000000030000000000000000001122112210",
            "011-1100000000000000000001111110000011111111111111111111111111111111111111000000001111111000000000111000000"),
];

/// The row of `STAGE_NAME_GENDERS` for the game's language and the style (`None`: a language without genders).
fn stage_name_gender_row(language: i32, style: u8) -> Option<&'static [u8]> {
    let k = match language {
        2 => 0,
        3 => 2,
        4 => 4,
        5 => 6,
        9 => 8,
        _ => return None,
    };
    Some(STAGE_NAME_GENDERS[k + (style == 3) as usize].as_bytes())
}

/// Returns the grammatical gender code of a stage, round or group name (`id`, as a signed word) in the game's language
/// (the dword at [`G_CONFIG`] + 8), with a separate table for style 3 (the plural style).
///
/// Languages 2, 3, 4, 5 and 9 have genders (`STAGE_NAME_GENDERS`, read from the original's twenty kilobytes of
/// switches); any other language answers 0 straight away. An id of the table answers its gender (0 included). Any
/// other id writes "Cannot find index %d" with the id into the global text buffer 0xde1f64 (crt sprintf) and answers
/// 0, except in language 2 with style 3 for an id above 1155, which answers 0 without the text.
/// Original: `comp_util_get_stage_name_gender` (0x4ba8f0, comp_util.cpp, cdecl).
pub(crate) unsafe extern "C" fn comp_util_get_stage_name_gender(id: u32, style: u32) -> u8 {
    let language = read_i32(read_usize(G_CONFIG) + 8); // the game's language code
    let style = style as u8;
    let Some(row) = stage_name_gender_row(language, style) else {
        return 0;
    };
    let id = id as u16 as i16;
    if id >= 0 {
        if let Ok(k) = STAGE_NAME_GENDER_IDS.binary_search(&(id as u16)) {
            if row[k] != b'-' {
                covered!("cx01_5 stage name gender");
                return row[k] - b'0';
            }
        }
    }
    if language == 2 && style == 3 && id > 0x483 {
        return 0;
    }
    covered!("cx01_5 stage name gender not found");
    let sprintf: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    sprintf(0xde1f64, 0x9a51b0, id as i32); // the global text buffer, "Cannot find index %d"
    0
}

/// Comparer for `comp_util_get_stage_name_gender`: side by side on the first 32 bytes of the global text buffer (the
/// "Cannot find index" text); the genders and the buffers must match.
pub(crate) unsafe extern "C" fn compare_comp_util_get_stage_name_gender(id: u32, style: u32) -> u8 {
    let o = original_fn::<unsafe extern "C" fn(u32, u32) -> u8>(IDX_COMP_UTIL_GET_STAGE_NAME_GENDER);
    let (r, n, same, mo, mr) = crate::comparison::side_by_side_light(&[(0xde1f64, 0x20)], || o(id, style), || comp_util_get_stage_name_gender(id, style));
    SCOREBOARD.record(same && r == n, || format!("comp_util_get_stage_name_gender({}, {}): original {} {:x?} rust {} {:x?}", id as u16 as i16, style as u8, r, mo, n, mr));
    r
}

// ---------- sx21b_1: a transfer offer: its weighted worth and the fee moved into clauses (transfer_offer.cpp) ----------

/// An offer's worth as the selling club weighs it: the fee, the clauses discounted by the chance that they will be paid,
/// the sell-on share by the player's expected growth, the exchange players, and the whole scaled down by how badly the
/// seller needs the money now when the fee comes in instalments.
///
/// `TRANSFER_OFFER::get_weighted_value(fee_only, no_exchange, valued, with_instalments, with_sell_on)`. The target is
/// `staff_at(offer.target_staff_id())`; the seller is the club of his contract (`contract_club_of`: none, or a type-5
/// contract, gives no club). With `offer.job_type()` 0xb and a club job, his club's view of the player: `now` =
/// `exe::match_man_judge_player_ability(club.manager(), target, club, 2, player.current_reputation())` and `future` =
/// the same with mode 1 and `now * 50`; otherwise both 0. With a seller, `with_instalments` and a positive
/// `offer.instalments()`, the seller's wealth band (`exe::finance_get_wealth_band`) sets the whole-offer factor and the
/// clause factor: band -2: 0.1 and 0.5; band -1: 0.3 and 0.75; band 0: 0.9 under 7 instalments, 0.7 up to 12, 0.4 from
/// 13 (clauses 1.0); band 1: 0.9 above 12 instalments; otherwise 1.0 and 1.0.
/// Unless `fee_only` (and only for a player): the appearance clause adds `amount * (1 - games * 0.005) * clause
/// factor`; the international clause, for a player under 28 with no caps whose `future * 65` beats his nation's
/// reputation, adds `amount * min(0.75, (1 - |age - 24| / 15) * (1 - games * 0.005) * (excess * 0.001333 + 0.3)) *
/// clause factor`; with `with_sell_on` and `now < future * 0.8`, the sell-on share adds `value * share * (future -
/// now) / 33 * clause factor / 100`. Each term is truncated (`_ftol`) as it is added.
/// Unless `no_exchange`, each exchange player adds his `staff::VALUE`, or with `valued` the contract manager's valuation
/// (`exe::contract_manager_calc_player_value(.., player, 0, 0, -1, 0)`). The result: the total times the whole-offer
/// factor, truncated.
/// Original: `TRANSFER_OFFER::get_weighted_value` (0x8e7b50, transfer_offer.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn transfer_offer_get_weighted_value(this: usize, fee_only: u32, no_exchange: u32, valued: u32, with_instalments: u32, with_sell_on: u32) -> i32 {
    let o = Offer(this);
    let target = staff_at(o.target_staff_id() as isize);
    let seller = Club(contract_club_of(target.addr()));
    let age = target.age() as i8;
    let mut total = o.fee() as i32;
    let (mut now, mut future) = (0i16, 0i16);
    let club = target.club_job();
    if o.job_type() == 0xb && club.addr() != 0 {
        now = exe::match_man_judge_player_ability(club.manager(), target, club, 2, target.player().current_reputation());
        future = exe::match_man_judge_player_ability(club.manager(), target, club, 1, (now as i32).wrapping_mul(50) as i16);
    }
    let (mut offer_factor, mut clause_factor) = (1.0f32, 1.0f64);
    let instalments = o.instalments() as i8;
    if seller.addr() != 0 && with_instalments != 0 && instalments > 0 {
        let band = exe::finance_get_wealth_band(exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), seller)) as i8;
        match band {
            -2 => {
                covered!("sx21b_1 the poorest seller");
                (offer_factor, clause_factor) = (0.1, 0.5); // sx21b_1: the poorest seller
            }
            -1 => (offer_factor, clause_factor) = (0.3, 0.75),
            0 => offer_factor = if instalments < 7 { 0.9 } else if instalments < 13 { 0.7 } else { 0.4 },
            1 => {
                if instalments > 12 {
                    offer_factor = 0.9;
                }
            }
            _ => {}
        }
    }
    if fee_only == 0 && target.player().addr() != 0 {
        let appearance = o.appearance_fee() as i32;
        if appearance > 0 {
            let games = o.appearance_games() as i8 as f64;
            total = total.wrapping_add(ftol((read_f64(rdata::F64_1) - games * read_f64(rdata::F64_0_005)) * appearance as f64 * clause_factor));
        }
        let international = o.international_fee() as i32;
        let excess = || (future as i32).wrapping_mul(65) - target.nation().reputation() as i32;
        if international > 0 && target.int_apps() == 0 && age < 0x1c && excess() > 0 {
            covered!("sx21b_1 international clause weighed");
            let excess = excess();
            let by_age = read_f64(rdata::F64_1) - ((age as i32 - 0x18) as f64).abs() * read_f64(rdata::F64_0_06666666667);
            let by_games = read_f64(rdata::F64_1) - (o.international_games() as i8) as f64 * read_f64(rdata::F64_0_005);
            let by_rating = excess as f64 * read_f64(0x96d250) + read_f64(rdata::F64_0_3); // 0.0013333 a point
            let mut chance = by_age * (by_games * by_rating);
            if chance > read_f64(rdata::F64_0_75) { // sx21b_1: the chance is capped at 0.75
                chance = read_f64(rdata::F64_0_75);
            }
            total = total.wrapping_add(ftol(international as f64 * chance * clause_factor));
        }
        let share = o.sell_on_percent() as i8;
        if share > 0 && with_sell_on != 0 && (now as f64) < future as f64 * read_f64(rdata::F64_0_8) {
            covered!("sx21b_1 sell-on share weighed");
            let stake = (target.value() as i32).wrapping_mul(share as i32) as f64;
            let growth = (future as i32 - now as i32) as f64 * read_f64(0x970450); // 1/33 a point
            total = total.wrapping_add(ftol(stake * growth * clause_factor * read_f64(rdata::F64_0_01)));
        }
    }
    let list = o.exchange_players();
    if list.addr() != 0 && no_exchange == 0 {
        list.set_cursor(list.head());
        loop {
            let d = exe::llist_get_next(list);
            if d == 0 {
                break;
            }
            let player = staff_at(read_i32(d) as isize);
            total = total.wrapping_add(if valued != 0 {
                exe::contract_manager_calc_player_value(read_usize(G_CONTRACT_MANAGER), player, 0usize, 0, -1, 0)
            } else {
                player.value() as i32
            });
        }
    }
    ftol(total as f64 * offer_factor as f64)
}

/// Comparer for `transfer_offer_get_weighted_value`: the value, `G_CONTRACT_LOOKUP_RESULT` and the random generator,
/// side by side.
pub(crate) unsafe extern "thiscall" fn compare_transfer_offer_get_weighted_value(this: usize, fee_only: u32, no_exchange: u32, valued: u32, with_instalments: u32, with_sell_on: u32) -> i32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, u32, u32) -> i32>(IDX_TRANSFER_OFFER_GET_WEIGHTED_VALUE);
    let mut regions = vec![(G_CONTRACT_LOOKUP_RESULT, 4usize)];
    regions.extend_from_slice(&crate::rng::STATE_REGIONS);
    let (r, c, equal, _, _) = crate::comparison::side_by_side(&regions, || o(this, fee_only, no_exchange, valued, with_instalments, with_sell_on),
        || transfer_offer_get_weighted_value(this, fee_only, no_exchange, valued, with_instalments, with_sell_on));
    SCOREBOARD.record(equal && r == c, || format!("transfer_offer_get_weighted_value(offer {:#x}, {}, {}, {}, {}, {}) original={} rust={}", this, fee_only, no_exchange, valued, with_instalments, with_sell_on, r, c));
    r
}

/// Moves part of a big fee into a clause or a sell-on share when the buying club cannot afford twice the fee and the
/// player still has growth ahead.
///
/// `TRANSFER_OFFER::restructure_fee_into_clauses(player, unused, club)`. Only for a player whose potential ability is
/// at least 25 above his current ability, and only when the offer has no sell-on share and no clauses yet, and the
/// club's transfer budget (`exe::finance_get_transfer_budget(.., 0, 0, 0, 1, 0)`, 64-bit) is at most twice the fee.
/// A club with a reputation under 15 (`club::REPUTATION`) facing a player whose current reputation in thousands
/// (toward zero) is more than 2 above it: the fee drops to 80% and the sell-on share becomes 20%. Otherwise, a capless
/// player above 4250 current reputation from a nation above 5000 reputation: an international clause of 30% of the fee
/// after 10 caps; or a player whose reputation in thousands is more than 3 below the club's: an appearance clause of
/// 30% after 20 games; either way the fee drops to 80%. Every amount is truncated (`_ftol`).
/// Original: `TRANSFER_OFFER::restructure_fee_into_clauses` (0x8e8330, transfer_offer.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn transfer_offer_restructure_fee_into_clauses(this: usize, player: usize, _unused: u32, club: usize) {
    let (o, p, club) = (Offer(this), Staff(player), Club(club));
    let sheet = p.player();
    if sheet.addr() == 0 || (sheet.potential_ability() as i32 - sheet.current_ability() as i32) < 0x19 {
        return;
    }
    if o.sell_on_percent() != 0 || o.international_fee() != 0 || o.appearance_fee() != 0 {
        return;
    }
    let fee = o.fee() as i32;
    let budget = exe::finance_get_transfer_budget(exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), club), 0, 0, 0usize, 1, 0);
    if budget > fee.wrapping_mul(2) as i64 {
        return;
    }
    let fee_f = fee as f64;
    let reputation = club.reputation();
    let rating_gap = (sheet.current_reputation() as i32 / 1000) - reputation as i32;
    if reputation < 0xf && rating_gap > 2 {
        covered!("sx21b_1 sell-on share instead of fee");
        o.set_fee(ftol(fee_f * read_f64(rdata::F64_0_8)) as usize);
        o.set_sell_on_percent(0x14); // sx21b_1: a 20% sell-on share
        return;
    }
    let nation = p.nation();
    if nation.addr() != 0 && nation.reputation() > 0x1388 && sheet.current_reputation() > 0x109a && p.int_apps() == 0 {
        covered!("sx21b_1 international clause instead of fee");
        o.set_international_fee(ftol(fee_f * read_f64(rdata::F64_0_3)) as usize);
        o.set_international_games(0xa);
    } else if rating_gap < -3 {
        covered!("sx21b_1 appearance clause instead of fee");
        o.set_appearance_fee(ftol(fee_f * read_f64(rdata::F64_0_3)) as usize);
        o.set_appearance_games(0x14); // sx21b_1: twenty games for the appearance clause
    } else {
        return;
    }
    o.set_fee(ftol(fee_f * read_f64(rdata::F64_0_8)) as usize);
}

/// Comparer for `transfer_offer_restructure_fee_into_clauses`: the 0x41-byte offer, side by side.
pub(crate) unsafe extern "thiscall" fn compare_transfer_offer_restructure_fee_into_clauses(this: usize, player: usize, unused: u32, club: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, usize)>(IDX_TRANSFER_OFFER_RESTRUCTURE_FEE_INTO_CLAUSES);
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&[(this, 0x41usize)], || o(this, player, unused, club),
        || transfer_offer_restructure_fee_into_clauses(this, player, unused, club));
    SCOREBOARD.record(equal, || format!("transfer_offer_restructure_fee_into_clauses(offer {:#x}, player {:#x}, club {:#x}) original={:x?} rust={:x?}", this, player, club, mo, mr));
}

// ---------- sx21b_2: a transfer offer: building a computer bid (TRANSFER_OFFER::build_bid, transfer_offer.cpp) ----------

/// `TRANSFER_MANAGER::find_highest_offer_for_player` (thiscall(player, club), ret 8; Rust, hooked).
const FN_TRANSFER_MANAGER_FIND_HIGHEST_OFFER_FOR_PLAYER: usize = 0x8cc930;
/// `TRANSFER_OFFER::restructure_fee_into_clauses` (thiscall(player, seller, club), ret 0xc; item sx21b_1).
const FN_TRANSFER_OFFER_RESTRUCTURE_FEE_INTO_CLAUSES: usize = 0x8e8330;

/// What `build_bid` keeps between its pieces (the original's locals).
struct Bid {
    o: Offer,
    player: Staff,
    club: Club,
    /// The shortlist slot the bid is for (may be 0).
    slot: usize,
    /// The price ceiling (-1: none); the wealth scaling rewrites it, and the last check reads the rewritten one.
    max_fee: i32,
    out: *mut usize,
    /// The player's contract (`exe::contract_manager_get_contract`).
    contract: usize,
    /// The club of the player's contract, without a type-5 contract.
    seller: Club,
    /// The asking price (or the release fee).
    asking: i32,
    /// A transfer-listed player of a human club: the most the seller is pushed down to (-1: none).
    asking_cap: i32,
    /// The asking price with the seller's terms minus without them; later the highest rival offer's worth.
    diff: i32,
    /// The buyer's valuation of the player (`exe::shortlist_manager_value_player_for_club`).
    valuation: i32,
    /// The seller in financial crisis was weighed (no rival offer check).
    crisis_weighed: bool,
    /// Clauses were set.
    clauses_set: bool,
}

/// Where a piece of `build_bid` leaves it.
enum BidEnd {
    /// The bid is made (the last checks run).
    Settle,
    /// No bid: the contract offer (`*out`) is freed and cleared, 0.
    Drop,
    /// No bid: 0, `*out` left as it is.
    Fail,
}

impl Bid {
    unsafe fn player_slot(&self) -> bool {
        self.slot != 0 && read_u8(self.slot) == 0xb
    }
    unsafe fn slot_type(&self) -> u8 {
        ShortlistSlot(self.slot).flags() & 0x1e
    }
}

/// `(utils_random(n) + add) * mul` in a byte, as the original's `inc al` / `imul cl`.
unsafe fn bid_draw(n: i32, add: u8, mul: u8) -> i8 {
    (exe::utils_random(n) as u8).wrapping_add(add).wrapping_mul(mul) as i8
}

/// A games clause worth `r` percent of the fee, grown by the games it waits for: `r * fee / (100 - games * 2/3)`.
unsafe fn bid_clause_amount(r: i32, fee: i32, games: i8) -> i32 {
    ftol(r as f64 * fee as f64 / (read_f64(rdata::F64_100) - games as f64 * read_f64(rdata::F64_0_6666666667)))
}

/// The player hears of the bid: a player above `utils_random(3000) + 4000` current reputation, for a slot type under
/// 8, whose contract's club is in the bidding club's division, with one chance in `chance`.
unsafe fn bid_player_aware(b: &Bid, chance: i32) -> u8 {
    let p = b.player;
    if p.player().addr() == 0 || b.slot == 0 || b.slot_type() >= 8 {
        return 0;
    }
    let mark = exe::utils_random(0xbb8) + 0xfa0;
    if p.player().current_reputation() as i32 <= mark {
        return 0;
    }
    if game_club_of_contract(game_get_contract_and_store(p.addr())).addr() == 0 {
        return 0;
    }
    if game_club_of_contract(game_get_contract_and_store(p.addr())).division().addr() != b.club.division().addr() {
        return 0;
    }
    covered!("sx21b_2 the player may hear of the bid");
    (exe::utils_random(chance) == 0) as u8 // sx21b_2: the player hears of the bid
}

/// A human club bidding again: the offer copies the club's last bid for the player, and its exchange players are
/// checked again (still the buyer's, not on loan, players, and in no other deal than this one).
unsafe fn bid_copy_human_offer(b: &mut Bid, existing: usize) {
    let o = b.o.addr();
    for k in [0usize, 4, 8, 0xc] {
        write_u32(o + k, read_u32(existing + k));
    }
    write_u8(o + offer::TERMS_STATE, read_u8(existing + offer::TERMS_STATE));
    write_u8(o + offer::JOB_TYPE, read_u8(existing + offer::JOB_TYPE));
    let mut tmp = [0u8; 8];
    exe::date_operator_3d(o + offer::DUE_DATE, tmp.as_mut_ptr() as usize, existing + offer::DUE_DATE);
    write_u8(o + offer::DUE_SLICE, read_u8(existing + offer::DUE_SLICE));
    for k in [offer::FEE, offer::SLOT_INDEX, offer::SERIAL, offer::NEGOTIATION_INDEX] {
        write_u32(o + k, read_u32(existing + k));
    }
    for k in [offer::OFFER_TYPE, offer::STATUS, offer::PLAYER_AWARE, offer::RESPONSE_ROUND, offer::PRE_CONTRACT] {
        write_u8(o + k, read_u8(existing + k));
    }
    write_u8(o + offer::COMPLETION_TIMING, (read_u8(o + offer::COMPLETION_TIMING) & 0xf0) | (read_u8(existing + offer::COMPLETION_TIMING) & 0xf));
    write_u32(o + offer::OFFER_KIND, (read_u32(o + offer::OFFER_KIND) & !0xf) | (read_u32(existing + offer::OFFER_KIND) & 0xf));
    for k in [offer::APPEARANCE_FEE, offer::INTERNATIONAL_FEE] {
        write_u32(o + k, read_u32(existing + k));
        write_u8(o + k + 4, read_u8(existing + k + 4));
    }
    write_u8(o + offer::SELL_ON_PERCENT, read_u8(existing + offer::SELL_ON_PERCENT));
    write_u8(o + offer::INSTALMENTS, read_u8(existing + offer::INSTALMENTS));
    covered!("sx21b_2 human club bids again");
    b.o.set_player_aware(bid_player_aware(b, 3));
    b.o.set_negotiation_index(usize::MAX);
    b.o.set_serial(usize::MAX);
    b.o.set_terms_state(0);
    b.o.set_status(0);
    b.o.set_response_round(0);
    write_u32(o + offer::OFFER_KIND, read_u32(o + offer::OFFER_KIND) & !0xf);
    b.o.set_completion_timing(b.o.completion_timing() & 0xf0);
    b.o.set_pre_contract(0);
    write_u32(o, 0); // the rival offer list
    if read_u32(o + offer::EXCHANGE_PLAYERS) != 0 {
        bid_rebuild_exchange_list(b, existing);
    }
}

/// The exchange players of the copied bid, again: a new list with those still the buyer's (`club` of the contract),
/// not on loan nor on a type-5 contract, in a player job (`job_for_club()` 0xb), and either in no other offer or in a
/// single exchange offer that is for this same target; each node is copied with its byte +4 cleared. An empty list is
/// freed.
unsafe fn bid_rebuild_exchange_list(b: &mut Bid, existing: usize) {
    let o = b.o.addr();
    let mut deals = [0u8; 0x10];
    let deals_list = deals.as_mut_ptr() as usize;
    exe::new_llist(deals_list);
    let fresh = exe::crt_operator_new(0xe);
    write_usize(o + offer::EXCHANGE_PLAYERS, if fresh != 0 { exe::new_llist(fresh) } else { 0 });
    let old = Llist(read_usize(existing + offer::EXCHANGE_PLAYERS));
    old.set_cursor(old.head());
    loop {
        let d = exe::llist_get_next(old);
        if d == 0 {
            break;
        }
        let pl = staff_at(read_i32(d) as isize);
        if game_club_of_contract(game_get_contract_and_store(pl.addr())).addr() != b.club.addr() {
            continue;
        }
        if exe::contract_manager_get_loan_contract(read_usize(G_CONTRACT_MANAGER), pl) != 0 {
            continue;
        }
        let c = Contract(game_get_contract_and_store(pl.addr()));
        if !c.is_null() && c.contract_type() & 0x3f == 5 {
            continue;
        }
        if pl.job_for_club() != 0xb {
            continue;
        }
        let tm = read_usize(G_TRANSFER_MANAGER);
        if exe::transfer_manager_get_offers_for_player(tm, pl, 0usize, 0) != 0 || exe::transfer_manager_get_exchange_offers_for_player(tm, pl, deals_list) != 0 {
            let dl = Llist(deals_list);
            if dl.count() != 1 {
                continue;
            }
            dl.set_cursor(dl.head());
            let e = exe::llist_get_next(dl);
            let other = read_usize(exe::transfer_manager_get_offer_slot(tm, read_i32(e)));
            if read_u32(other + offer::TARGET_STAFF_ID) != read_u32(b.player.addr()) {
                continue;
            }
        }
        covered!("sx21b_2 exchange player kept");
        let mut node = [0u8; 7];
        core::ptr::copy_nonoverlapping(d as *const u8, node.as_mut_ptr(), 7);
        node[4] = 0;
        exe::llist_add_tail(read_usize(o + offer::EXCHANGE_PLAYERS), node.as_mut_ptr() as usize, 7);
    }
    let list = read_usize(o + offer::EXCHANGE_PLAYERS);
    if read_u16(list) == 0 {
        if list != 0 {
            exe::drop_llist(list);
            exe::crt_operator_delete(list);
        }
        write_usize(o + offer::EXCHANGE_PLAYERS, 0);
    }
    exe::drop_llist(deals_list);
}

/// A computer club takes a player at the end of his contract: a new contract offer (`STAFF_CONTRACT`, 0x50 bytes, into
/// `*out`) through `exe::contract_manager_offer_contract(player, club, contract, -1, 1.0, 2)`. Without `out`: no bid.
/// Refused: the contract offer is freed (but `*out` keeps the freed pointer: a defect of the original) and no bid.
unsafe fn bid_pre_contract(b: &mut Bid) -> BidEnd {
    if b.out.is_null() {
        return BidEnd::Fail;
    }
    let sc = exe::crt_operator_new(0x50);
    let sc = if sc != 0 { exe::new_staff_contract(sc) } else { 0 };
    *b.out = sc;
    if exe::contract_manager_offer_contract(read_usize(G_CONTRACT_MANAGER), b.player, b.club.addr() as u32, sc as u32, -1, 1.0, 2) == 0 {
        if *b.out != 0 {
            exe::crt_operator_delete(*b.out);
        }
        return BidEnd::Fail;
    }
    covered!("sx21b_2 pre-contract offered");
    b.o.set_pre_contract(1);
    BidEnd::Settle
}

/// The asking price, the asking cap and the difference of the seller's terms, for a player slot: a human seller's
/// asking price (`exe::contract_manager_get_human_asking_price`), and when he is transfer-listed the cap
/// `max(asking / 3, asking - 1500000)`; any other seller's asking price with and without his terms
/// (`exe::contract_manager_calc_asking_price(.., 0, 1, 1|0)`). Not a player slot: 0. An active release clause below the
/// asking price replaces it (and marks the offer kind 1).
unsafe fn bid_asking_price(b: &mut Bid) -> BidEnd {
    let mut asking = 0;
    if b.player_slot() {
        if b.player.player().addr() == 0 {
            return BidEnd::Fail;
        }
        let cm = read_usize(G_CONTRACT_MANAGER);
        if b.seller.addr() != 0 && exe::human_manager_is_human_club(b.seller, 0, 1, 0, 0) != 0 {
            asking = exe::contract_manager_get_human_asking_price(cm, b.seller, b.club, b.player);
            b.asking = asking;
            if exe::staff_is_transfer_listed(b.player, 0usize) != 0 {
                covered!("sx21b_2 listed by a human seller");
                b.asking_cap = core::cmp::max(asking / 3, asking.wrapping_sub(0x16e360)); // sx21b_2: a third, or 1.5 million off
            }
        } else {
            asking = exe::contract_manager_calc_asking_price(cm, b.seller, b.club, b.player, 0, 1, 1);
            b.asking = asking;
            b.diff = asking.wrapping_sub(exe::contract_manager_calc_asking_price(cm, b.seller, b.club, b.player, 0, 1, 0));
        }
    } else {
        b.asking = 0;
    }
    let c = b.contract;
    if c != 0 && exe::staff_contract_has_active_release_clause(c) != 0 && asking > Contract(c).release_fee() as i32 {
        covered!("sx21b_2 release clause below the asking price");
        b.asking = Contract(c).release_fee() as i32;
        let kind = b.o.offer_kind() as u32;
        write_u32(b.o.addr() + offer::OFFER_KIND, (kind & 0xffff_fff1) | 1);
    }
    BidEnd::Settle
}

/// The buyer's valuation (`exe::shortlist_manager_value_player_for_club(club, player, slot, &_, -1, 1)`, player slots
/// only), cut for a seller in financial crisis (`finance::CRISIS_STATE` 1): to the asking price when it is below both
/// (the valuation and the player's worth: `exe::contract_manager_calc_player_value` for a human seller, `staff::VALUE`
/// otherwise), else to that worth when the valuation reaches it.
unsafe fn bid_valuation(b: &mut Bid) {
    b.valuation = 0;
    if !b.player_slot() {
        return;
    }
    let sm = read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SHORTLIST_MANAGER);
    let mut scratch = 0i32;
    b.valuation = exe::shortlist_manager_value_player_for_club(sm, b.club, b.player, b.slot, &mut scratch, -1, 1);
    let seller = b.seller;
    if seller.addr() == 0 {
        return;
    }
    let ft = read_usize(G_FINANCE_TABLE);
    if exe::financetable_get_club_finance(ft, seller) == 0 || Finance(exe::financetable_get_club_finance(ft, seller)).crisis_state() != 1 {
        return;
    }
    covered!("sx21b_2 seller in crisis");
    let cm = read_usize(G_CONTRACT_MANAGER);
    let worth = || exe::contract_manager_calc_player_value(cm, b.player, seller, 0, -1, 0);
    if exe::human_manager_is_human_club(seller, 0, 1, 0, 0) != 0 {
        let w = worth();
        let least = if b.valuation < w { b.valuation } else { worth() };
        if b.asking < least {
            b.valuation = b.asking;
        } else if b.valuation >= worth() {
            b.valuation = worth();
        }
    } else {
        let value = b.player.value() as i32;
        let least = if b.valuation < value { b.valuation } else { value };
        if b.asking < least {
            b.valuation = b.asking;
        } else if b.valuation >= value {
            b.valuation = value;
        }
    }
    b.crisis_weighed = true;
}

/// A rich buyer and a poor seller spread a big fee (above `utils_random(1000000)`): the factor starts at 2.0 (0.75 for
/// an English or Scottish buyer), times the buyer's band (-2: 2.5, -1: 1.5, 0: 0.8, 1: 0.4, 2: 0.1) and the seller's
/// (-2: 0.1, -1: 0.4, 0: 0.8, 1: 1.5, 2: 2.5); above 3.0: 24 instalments and the valuation, the fee and the ceiling
/// times 5/3; above 2.4: 18 and 10/7; above 1.6: 12 and 1.25; above 1.0: 6 and 10/9.
unsafe fn bid_spread_fee(b: &mut Bid) {
    if b.seller.addr() == 0 || b.o.fee() as i32 <= exe::utils_random(0xf4240) {
        return;
    }
    let nation = read_u32(b.club.nation().addr());
    covered!("sx21b_2 big fee spread");
    let mut factor: f64 = if nation == read_u32(KEY_NATION_ENGLAND) || nation == read_u32(KEY_NATION_SCOTLAND) { 0.75 } else { 2.0 }; // sx21b_2: British buyers spread less
    let ft = read_usize(G_FINANCE_TABLE);
    let buyer_band = exe::finance_get_wealth_band(exe::financetable_get_club_finance(ft, b.club)) as i8;
    let k = match buyer_band {
        -2 => Some(rdata::F64_2_5),
        -1 => Some(rdata::F64_1_5),
        0 => Some(rdata::F64_0_8),
        1 => Some(rdata::F64_0_4),
        2 => Some(rdata::F64_0_1),
        _ => None,
    };
    if let Some(k) = k {
        factor *= read_f64(k);
    }
    let seller_band = exe::finance_get_wealth_band(exe::financetable_get_club_finance(ft, b.seller)) as i8;
    let k = match seller_band {
        -2 => Some(rdata::F64_0_1),
        -1 => Some(rdata::F64_0_4),
        0 => Some(rdata::F64_0_8),
        1 => Some(rdata::F64_1_5),
        2 => Some(rdata::F64_2_5),
        _ => None,
    };
    if let Some(k) = k {
        factor *= read_f64(k);
    }
    let (instalments, scale) = if factor > read_f64(rdata::F64_3) {
        covered!("sx21b_2 24 instalments");
        (0x18, rdata::F64_1_666666667) // sx21b_2: 24 instalments
    } else if factor > read_f64(0x970448) { // 2.4
        (0x12, 0x970440) // 18 instalments, 10/7
    } else if factor > read_f64(rdata::F64_1_6) {
        (0xc, rdata::F64_1_25)
    } else if factor > read_f64(rdata::F64_1) {
        (6, rdata::F64_1_111111111)
    } else {
        return;
    };
    b.o.set_instalments(instalments);
    let s = read_f64(scale);
    b.valuation = ftol(b.valuation as f64 * s);
    b.o.set_fee(ftol(b.o.fee() as i32 as f64 * s) as usize);
    b.max_fee = ftol(b.max_fee as f64 * s);
}

/// The international clause of a capped-to-be player: a nation above 5000 reputation, fewer than 5 caps, and either a
/// home reputation that makes him a candidate (`nation reputation < home reputation * 10/13`) or a national team job;
/// under `utils_random(4) + 25` years: one cap and 5 to 10% of the fee for an uncapped player one time in 5, else 10
/// caps and 5 to 15%.
unsafe fn bid_international_clause(b: &mut Bid) {
    let p = b.player;
    let nation = p.nation();
    let reputation = nation.reputation();
    if reputation <= 0x1388 || p.int_apps() >= 5 {
        return;
    }
    if !((reputation as f64) < p.player().home_reputation() as f64 * read_f64(0x970438)) { // 10/13
        let job = p.national_job();
        if job.addr() == 0 || exe::club_is_national_team(job) == 0 {
            return;
        }
    }
    if p.age() as i8 as i32 >= exe::utils_random(4) + 0x19 {
        return;
    }
    b.clauses_set = true;
    let fee = b.o.fee() as i32;
    if p.int_apps() == 0 && exe::utils_random(5) == 0 {
        covered!("sx21b_2 one-cap clause");
        let r = exe::utils_random(6) + 5;
        b.o.set_international_fee(ftol(r as f64 * fee as f64 * read_f64(rdata::F64_0_01)) as usize);
        b.o.set_international_games(1);
    } else {
        let r = exe::utils_random(0xb) + 5;
        b.o.set_international_fee(ftol(r as f64 * fee as f64 * read_f64(rdata::F64_0_01)) as usize);
        b.o.set_international_games(0xa); // sx21b_2: ten caps
    }
}

/// The clauses of a bid cut down to the ceiling while the asking price stays within reach: the international clause;
/// an appearance clause when the international one is below `utils_random(fee / 8)`, for a slot of type 0xa, one time
/// in 2; a sell-on share (5 to 25%, the lower of two draws) when both clauses are below another such draw, for a slot
/// of type 0xa or a player under `28 - utils_random(20)`; with none of the three, an appearance clause when a draw on
/// the slot's price beats one on 67% of its valuation.
unsafe fn bid_clauses_within_reach(b: &mut Bid) {
    bid_international_clause(b);
    let fee = b.o.fee() as i32;
    if (b.o.international_fee() as i32) < exe::utils_random(fee / 8) && b.slot_type() == 0xa && exe::utils_random(2) != 0 {
        covered!("sx21b_2 appearance clause within reach");
        b.clauses_set = true;
        let games = bid_draw(5, 1, 10);
        b.o.set_appearance_games(games as u8);
        let r = exe::utils_random(0xb) + 5;
        b.o.set_appearance_fee(bid_clause_amount(r, fee, games) as usize);
    }
    let clauses = (b.o.appearance_fee() as i32).wrapping_add(b.o.international_fee() as i32);
    if clauses < exe::utils_random(fee / 8) && (b.slot_type() == 0xa || (b.player.age() as i8 as i32) < 0x1c - exe::utils_random(0x14)) {
        covered!("sx21b_2 sell-on share within reach");
        b.clauses_set = true;
        let first = bid_draw(5, 1, 5);
        let second = bid_draw(5, 1, 5);
        b.o.set_sell_on_percent(core::cmp::min(first, second) as u8);
    }
    if b.o.international_fee() != 0 || b.o.appearance_fee() != 0 || b.o.sell_on_percent() != 0 {
        return;
    }
    let s = ShortlistSlot(b.slot);
    let on_valuation = exe::utils_random(ftol(s.valuation() as f64 * read_f64(rdata::F64_0_67)));
    if exe::utils_random(s.price()) > on_valuation {
        covered!("sx21b_2 appearance clause on the slot's price");
        b.clauses_set = true;
        let games = bid_draw(5, 1, 10);
        b.o.set_appearance_games(games as u8);
        let r = exe::utils_random(0xb) + 5;
        b.o.set_appearance_fee(bid_clause_amount(r, fee, games) as usize);
    }
}

/// The share picked from two draws: the higher when 75% of the asking price is below `against`, else the lower.
unsafe fn bid_pick_share(b: &Bid, first: i8, second: i8, against: f64) -> (i8, bool) {
    let higher = b.asking as f64 * read_f64(rdata::F64_0_75) < against;
    (if higher { core::cmp::max(first, second) } else { core::cmp::min(first, second) }, higher)
}

/// The appearance clause cut to `games * 30000 + asking`, or to `clause * diff / max(asking, 10000)` when lower.
unsafe fn bid_cap_appearance(b: &Bid) {
    let floor = core::cmp::max(b.asking, 0x2710);
    let games = b.o.appearance_games() as i8 as i32;
    let by_games = games.wrapping_mul(30000).wrapping_add(b.asking);
    let by_terms = (b.o.appearance_fee() as i32).wrapping_mul(b.diff) / floor;
    b.o.set_appearance_fee(core::cmp::min(by_games, by_terms) as usize);
}

/// The asking price out of reach of the ceiling (1.4 times the ceiling below it, or 1.2 times with the seller's terms
/// mattering): for a player slot of type 0xa, of type 8 for a player under 28, or with terms that matter, the bid
/// becomes the ceiling with clauses: a candidate international (as in `bid_international_clause`, without the age
/// draw): an international clause of the larger of 75% of the fee and 85% of the terms' difference, an appearance
/// clause after 30 to 50 games (5 to 15%) and a sell-on share (0 to 25%); an uncapped player otherwise: an appearance
/// clause after 10 to 50 games (10 to 20%) and a share (0 to 25%); any other player: an appearance clause after 30 to
/// 50 games (5 to 15%) and a share (5 to 25%). The share is the higher draw when 75% of the asking price is below the
/// terms' difference (then the appearance clause is capped, `bid_cap_appearance`, except for the last case).
/// Defect of the original: in the candidate international's case the difference is read as a double over the two
/// dwords of the difference and the asking price (a stale stack offset), not as the difference.
unsafe fn bid_clauses_out_of_reach(b: &mut Bid) -> BidEnd {
    if !b.player_slot() {
        return BidEnd::Fail;
    }
    let t = b.slot_type();
    if !(t == 0xa || (t == 8 && (b.player.age() as i8) < 0x1c) || b.diff != 0) {
        return BidEnd::Fail;
    }
    b.clauses_set = true;
    let p = b.player;
    let fee = b.o.fee() as i32;
    let reputation = p.nation().reputation();
    if reputation > 0x1388 && p.int_apps() == 0 {
        let job = p.national_job();
        let candidate = (reputation as f64) < p.player().home_reputation() as f64 * read_f64(0x970438)
            || (job.addr() != 0 && exe::club_is_national_team(job) != 0);
        if candidate {
            covered!("sx21b_2 out of reach: candidate international");
            let by_fee = fee as f64 * read_f64(rdata::F64_0_75);
            let by_terms = b.diff as f64 * read_f64(rdata::F64_0_85);
            b.o.set_international_fee(ftol(if by_fee > by_terms { by_fee } else { by_terms }) as usize);
            b.o.set_international_games(0xa);
            let games = bid_draw(3, 3, 10);
            b.o.set_appearance_games(games as u8);
            let r = exe::utils_random(0xb) + 5;
            b.o.set_appearance_fee(bid_clause_amount(r, fee, games) as usize);
            let first = exe::utils_random(6).wrapping_mul(5) as i8;
            let second = exe::utils_random(6).wrapping_mul(5) as i8;
            let stale = f64::from_bits(((b.asking as u32 as u64) << 32) | b.diff as u32 as u64);
            let (share, higher) = bid_pick_share(b, first, second, stale);
            b.o.set_sell_on_percent(share as u8);
            if higher {
                bid_cap_appearance(b);
            }
        } else {
            covered!("sx21b_2 out of reach: uncapped player");
            let games = bid_draw(5, 1, 10);
            b.o.set_appearance_games(games as u8);
            let r = exe::utils_random(0xb) + 0xa;
            b.o.set_appearance_fee(bid_clause_amount(r, fee, games) as usize);
            let first = exe::utils_random(6).wrapping_mul(5) as i8;
            let second = exe::utils_random(6).wrapping_mul(5) as i8;
            let (share, higher) = bid_pick_share(b, first, second, b.diff as f64);
            b.o.set_sell_on_percent(share as u8); // sx21b_2: the uncapped player's share
            if higher {
                bid_cap_appearance(b);
            }
        }
    } else {
        covered!("sx21b_2 out of reach: other player");
        let games = bid_draw(3, 3, 10);
        b.o.set_appearance_games(games as u8);
        let r = exe::utils_random(0xb) + 5;
        b.o.set_appearance_fee(bid_clause_amount(r, fee, games) as usize);
        let first = bid_draw(5, 1, 5);
        let second = bid_draw(5, 1, 5);
        let (share, _) = bid_pick_share(b, first, second, b.diff as f64);
        b.o.set_sell_on_percent(share as u8);
    }
    BidEnd::Settle
}

/// The fee against the ceiling: a ceiling below the fee (not -1) wins. With an asking cap, the fee is the lower of the
/// cap and the fee, without instalments, and at most the ceiling. Otherwise the fee is the ceiling and the clauses
/// make up for it: out of reach (`bid_clauses_out_of_reach`) when 1.4 times the ceiling is below the asking price or
/// 1.2 times is below it with terms that matter; within reach (`bid_clauses_within_reach`) from a ceiling of 100000
/// with 1.2 times still below the asking price, for a player slot and a player with a nation.
unsafe fn bid_fee_under_ceiling(b: &mut Bid) -> BidEnd {
    let ceiling = b.max_fee;
    if ceiling <= -1 || ceiling >= b.o.fee() as i32 {
        return BidEnd::Settle;
    }
    if b.asking_cap > -1 {
        covered!("sx21b_2 asking cap under the ceiling");
        b.o.set_fee(core::cmp::min(b.asking_cap, b.o.fee() as i32) as usize);
        b.o.set_instalments(0);
        if b.o.fee() as i32 > ceiling {
            b.o.set_fee(ceiling as usize);
        }
        return BidEnd::Settle;
    }
    let asking = b.asking as f64;
    b.o.set_fee(ceiling as usize);
    if ceiling as f64 * read_f64(rdata::F64_1_4) < asking {
        return bid_clauses_out_of_reach(b);
    }
    let near = ceiling as f64 * read_f64(rdata::F64_1_2);
    if near < asking && b.diff != 0 {
        return bid_clauses_out_of_reach(b);
    }
    if ceiling < 0x186a0 || !(near < asking) || !b.player_slot() || b.player.nation().addr() == 0 {
        return BidEnd::Settle;
    }
    covered!("sx21b_2 clauses within reach");
    bid_clauses_within_reach(b);
    BidEnd::Settle
}

/// The fee against the buyer's valuation and the highest rival bid (`find_highest_offer_for_player`, refused, and only
/// without the crisis weighing: its total worth; otherwise -1). A fee up to 1.25 times the valuation must stay above
/// 1.2 times the rival bid, or there is no bid. A valuation below 75% of the fee (and at least 40%), with no clauses
/// yet, for a player slot of type 0xa or of type 8 under 28, sets clauses and gives no bid (the next round bids with
/// them). Otherwise a valuation below the fee becomes the fee, raised toward the ceiling by the slot's price ratio
/// (with a games clause one time in 2, `bid_appearance_by_ratio`, else half of it on the fee) and at most the asking
/// price; a fee below 1.2 times the rival bid rises to it, unless that passes the valuation (no bid).
unsafe fn bid_settle_fee(b: &mut Bid) -> BidEnd {
    let tm = read_usize(G_TRANSFER_MANAGER);
    let highest: unsafe extern "thiscall" fn(usize, usize, usize) -> usize = core::mem::transmute(FN_TRANSFER_MANAGER_FIND_HIGHEST_OFFER_FOR_PLAYER);
    let h = highest(tm, b.player.addr(), b.club.addr());
    b.diff = if h != 0 && Offer(h).status() == 2 && !b.crisis_weighed { exe::transfer_offer_get_total_value(h, 0, 0, 0, 1) } else { -1 };
    let fee = b.o.fee() as i32;
    let (f, v) = (fee as f64, b.valuation as f64);
    if b.valuation <= fee && !(f * read_f64(rdata::F64_0_8) > v) {
        return if b.diff as f64 * read_f64(rdata::F64_1_2) <= f { BidEnd::Settle } else { BidEnd::Drop };
    }
    if !(f * read_f64(rdata::F64_0_75) < v) && !b.clauses_set && b.player_slot() {
        if f * read_f64(rdata::F64_0_4) > v {
            return BidEnd::Drop;
        }
        let t = b.slot_type();
        if !(t == 0xa || (t == 8 && (b.player.age() as i8) < 0x1c)) {
            return BidEnd::Drop;
        }
        bid_clauses_for_next_round(b, fee);
        return BidEnd::Fail;
    }
    if b.valuation < fee {
        let s = ShortlistSlot(b.slot);
        if fee < b.max_fee && b.slot != 0 && s.valuation() != 0 && !b.clauses_set && read_u8(b.slot) == 0xb {
            let q = s.price() as f64 / s.valuation() as f64;
            let mut ratio = q as f32;
            if q < read_f64(rdata::F64_0_05) {
                ratio = 0.05;
            }
            if ratio as f64 > read_f64(rdata::F64_0_75) {
                ratio = 0.75;
            }
            let room = b.max_fee.wrapping_sub(b.o.fee() as i32);
            if exe::utils_random(2) != 0 {
                bid_appearance_by_ratio(b, ratio, room);
            } else {
                covered!("sx21b_2 half the room on the fee");
                b.valuation = b.valuation.wrapping_add(ftol(room as f64 * ratio as f64 * read_f32(rdata::F32_0_5) as f64));
            }
            if b.valuation > b.asking {
                b.valuation = b.asking;
            }
        }
        b.o.set_fee(b.valuation as usize);
        return BidEnd::Settle;
    }
    let rival = b.diff as f64 * read_f64(rdata::F64_1_2);
    if f < rival {
        covered!("sx21b_2 fee raised over the rival bid");
        b.o.set_fee(ftol(rival) as usize);
        if b.o.fee() as i32 > b.valuation {
            return BidEnd::Drop;
        }
    }
    BidEnd::Settle
}

/// The games clause from the slot's price ratio: `10 / ratio * 0.1` games in tens, between 20 and 100 and then in
/// tens between 10 and 50; the amount is the room to the ceiling times the ratio, at most `games * 30000`.
unsafe fn bid_appearance_by_ratio(b: &mut Bid, ratio: f32, room: i32) {
    covered!("sx21b_2 appearance clause by the price ratio");
    let g = ftol(read_f32(rdata::F32_10) as f64 / ratio as f64 * read_f32(rdata::F32_0_1000000015) as f64) as i8 as i32 * 10;
    let g = g.clamp(0x14, 0x64) as u8 as i8 as i32;
    let games = ((g / 10) * 10).clamp(0xa, 0x32);
    b.o.set_appearance_games(games as u8);
    let amount = room as f64 * ratio as f64;
    let cap = games.wrapping_mul(30000) as f32;
    b.o.set_appearance_fee(ftol(if amount < cap as f64 { amount } else { cap as f64 }) as usize);
}

/// Clauses for a fee well above the valuation (set before giving up on this round): a candidate international: 75% of
/// the fee after 10 caps, an appearance clause after 30 to 70 games (5 to 15%) and a share (0 to 25%, the lower of two
/// draws); an uncapped player: an appearance clause after 10 to 50 games (10 to 20%) and a share (0 to 25%); any other
/// player: an appearance clause after 30 to 50 games (5 to 15%) and a share (5 to 25%).
unsafe fn bid_clauses_for_next_round(b: &mut Bid, fee: i32) {
    let p = b.player;
    let reputation = p.nation().reputation();
    let (games, r, first, second);
    if reputation > 0x1388 && p.int_apps() == 0 {
        let job = p.national_job();
        if (reputation as f64) < p.player().home_reputation() as f64 * read_f64(0x970438) || (job.addr() != 0 && exe::club_is_national_team(job) != 0) {
            covered!("sx21b_2 next round: international clause");
            b.o.set_international_fee(ftol(fee as f64 * read_f64(rdata::F64_0_75)) as usize);
            b.o.set_international_games(0xa);
            games = bid_draw(5, 3, 10);
            b.o.set_appearance_games(games as u8);
            r = exe::utils_random(0xb) + 5;
        } else {
            games = bid_draw(5, 1, 10);
            b.o.set_appearance_games(games as u8);
            r = exe::utils_random(0xb) + 0xa;
        }
        b.o.set_appearance_fee(bid_clause_amount(r, fee, games) as usize);
        first = exe::utils_random(6).wrapping_mul(5) as i8;
        second = exe::utils_random(6).wrapping_mul(5) as i8;
    } else {
        covered!("sx21b_2 next round: other player");
        games = bid_draw(3, 3, 10);
        b.o.set_appearance_games(games as u8);
        r = exe::utils_random(0xb) + 5;
        b.o.set_appearance_fee(bid_clause_amount(r, fee, games) as usize);
        first = bid_draw(5, 1, 5);
        second = bid_draw(5, 1, 5);
    }
    b.o.set_sell_on_percent(core::cmp::min(first, second) as u8);
}

/// The money: the buyer's transfer budget must cover the fee (or no bid). An active release clause below 1.05 times
/// the fee settles it: no clauses and the release fee. Otherwise, for no slot or a player slot,
/// `restructure_fee_into_clauses(player, seller, club)`.
unsafe fn bid_afford(b: &mut Bid) -> BidEnd {
    let fin = exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), b.club);
    if exe::finance_get_transfer_budget(fin, b.player.addr() as u32, 0, 0usize, 1, 0) < b.o.fee() as i32 as i64 {
        covered!("sx21b_2 the buyer cannot afford it");
        return BidEnd::Fail;
    }
    let c = b.contract;
    if c != 0 && exe::staff_contract_has_active_release_clause(c) != 0 {
        if (Contract(c).release_fee() as i32 as f64) < b.o.fee() as i32 as f64 * read_f64(rdata::F64_1_05) {
            covered!("sx21b_2 the release fee is paid");
            b.o.set_appearance_fee(0);
            b.o.set_international_fee(0);
            b.o.set_sell_on_percent(0);
            b.o.set_fee(Contract(c).release_fee());
        }
    } else if b.slot == 0 || read_u8(b.slot) == 0xb {
        let restructure: unsafe extern "thiscall" fn(usize, usize, usize, usize) = core::mem::transmute(FN_TRANSFER_OFFER_RESTRUCTURE_FEE_INTO_CLAUSES);
        restructure(b.o.addr(), b.player.addr(), b.seller.addr(), b.club.addr());
    }
    BidEnd::Settle
}

/// The last checks of a bid: the ceiling (5000 for a ceiling under 5000 and a player with a value); when the move
/// happens (`offer::COMPLETION_TIMING`: 3 at the contract's end for a pre-contract, 5 with a compensation fee when the
/// FIFA protected period does not apply); `exe::transfer_manager_can_sign_player` (a refusal other than 9: no bid);
/// the timing 0 for a signable player without a contract offer, otherwise 1 for timing 0 and 4 for timing 3; no club
/// of the contract makes it a pre-contract, which pays the compensation fee unless the timing is 5.
unsafe fn bid_finish(b: &mut Bid) -> u32 {
    let ceiling = b.max_fee;
    if ceiling != -1 {
        let limit = if ceiling < 0x1388 && b.player.value() as i32 > 0 { 0x1388 } else { ceiling };
        if limit > -1 && b.o.fee() as i32 > limit {
            return bid_drop(b);
        }
    }
    let mut date = [read_u32(G_CURRENT_DATE), read_u32(G_CURRENT_DATE + 4)];
    let date_addr = date.as_mut_ptr() as usize;
    let out = b.out;
    let tm = read_usize(G_TRANSFER_MANAGER);
    let has_offer = !out.is_null() && *out != 0;
    let player_job = || exe::database_is_player_job(b.player.job_for_club() as i8) != 0;
    if has_offer && player_job() && b.contract != 0 {
        covered!("sx21b_2 pre-contract timing");
        b.o.set_completion_timing((b.o.completion_timing() & 0xf3) | 3);
        let mut tmp = [0u8; 8];
        exe::date_operator_3d(date_addr, tmp.as_mut_ptr() as usize, b.contract + contract::CONTRACT_EXPIRES);
        if exe::staff_contract_check_fifa_protected_period(b.contract, b.club, 0usize, 0usize) == 0 {
            b.o.set_fee(exe::transfer_manager_calc_compensation_fee(tm, b.player, b.club, 0) as usize);
            b.o.set_completion_timing((b.o.completion_timing() & 0xf5) | 5);
        }
    }
    let seller = contract_club_of(b.player.addr());
    let mut refusal = 0u16;
    let ok = exe::transfer_manager_can_sign_player(tm, b.club, date_addr, b.player, seller, 1, &mut refusal);
    if ok == 0 && refusal != 9 {
        covered!("sx21b_2 the club cannot sign him");
        if !out.is_null() {
            if *out != 0 {
                exe::crt_operator_delete(*out);
            }
            *out = 0;
        }
        return 0;
    }
    let has_offer = !out.is_null() && *out != 0;
    if !has_offer && player_job() && ok != 0 {
        b.o.set_completion_timing(b.o.completion_timing() & 0xf0);
    } else if player_job() {
        let t = b.o.completion_timing();
        if t & 0xf == 0 {
            b.o.set_completion_timing((t & 0xf1) | 1);
        } else if t & 0xf == 3 {
            b.o.set_completion_timing((t & 0xf4) | 4);
        }
    }
    if contract_club_of(b.player.addr()) == 0 {
        covered!("sx21b_2 no club: pre-contract");
        b.o.set_pre_contract(1);
    }
    if b.o.pre_contract() != 0 && b.o.completion_timing() & 0xf != 5 {
        b.o.set_fee(exe::transfer_manager_calc_compensation_fee(tm, b.player, b.club, 1) as usize);
    }
    1
}

/// No bid: the contract offer (`*out`) is freed and cleared; 0.
unsafe fn bid_drop(b: &mut Bid) -> u32 {
    if !b.out.is_null() {
        if *b.out != 0 {
            exe::crt_operator_delete(*b.out);
        }
        *b.out = 0;
    }
    0
}

/// Fills an offer for a player from a buying club: the fee from the asking price, the valuation and the ceiling, the
/// clauses, the instalments, and the contract offer of a pre-contract; 1 when the bid stands.
///
/// `TRANSFER_OFFER::build_bid(player, club, slot, max_fee, pre_contract, out)`. Without a player or a club: the
/// transfer_offer.cpp line 0x154 box and 0. The offer starts empty (`bid_player_aware` with one chance in 20; the
/// buyer and target ids, `pre_contract`, the slot's job or 0xb, no lists, clauses of 10 games, no fee; `*out` = 0).
/// A human buyer (`exe::human_manager_is_human_club`): his last transfer bid for the player
/// (`exe::transfer_manager_find_club_offer_for_player`), unless a pre-contract, is copied (`bid_copy_human_offer`);
/// without one the fee is the player's value, at most the transfer budget. A computer buyer: a compensation deal
/// (`exe::shortlist_manager_is_compensation_deal`) or a player free to leave at the end of his contract
/// (`player_club_uses_bosman`) becomes a pre-contract (`bid_pre_contract`) unless a contract of a type other than 1,
/// 3 or 5 holds a player slot without a deal; otherwise the fee is worked out: `bid_asking_price`, `bid_valuation`,
/// `bid_spread_fee`, `bid_fee_under_ceiling`, `bid_settle_fee` and `bid_afford`. Every bid ends in `bid_finish`.
/// Defects of the original: a refused pre-contract leaves `*out` pointing at the freed contract offer; the candidate
/// international's share reads a stale stack double (`bid_clauses_out_of_reach`).
/// Original: `TRANSFER_OFFER::build_bid` (0x8e5d60, transfer_offer.cpp, thiscall, ret 0x18).
pub(crate) unsafe extern "thiscall" fn transfer_offer_build_bid(this: usize, player: usize, club: usize, slot: usize, max_fee: i32, pre_contract: u8, out: *mut usize) -> u32 {
    if player == 0 || club == 0 {
        show_error_at(0xa9e318, 0x154);
        return 0;
    }
    let mut b = Bid {
        o: Offer(this), player: Staff(player), club: Club(club), slot, max_fee, out, contract: 0, seller: Club(0),
        asking: 0, asking_cap: -1, diff: 0, valuation: 0, crisis_weighed: false, clauses_set: false,
    };
    let o = b.o;
    o.set_player_aware(bid_player_aware(&b, 0x14));
    write_u32(this, 0); // the rival offer list
    write_u32(this + offer::EXCHANGE_PLAYERS, 0);
    o.set_buyer_club_id(read_usize(club));
    o.set_target_staff_id(read_usize(player));
    b.contract = game_get_contract_and_store(player);
    o.set_pre_contract(pre_contract);
    o.set_job_type(if slot != 0 { read_u8(slot) } else { 0xb });
    o.set_negotiation_index(usize::MAX);
    o.set_serial(usize::MAX);
    write_u32(this + offer::OFFER_KIND, read_u32(this + offer::OFFER_KIND) & !0xf);
    o.set_offer_type(0);
    o.set_appearance_fee(0);
    o.set_appearance_games(0xa);
    o.set_international_fee(0);
    o.set_international_games(0xa);
    o.set_sell_on_percent(0);
    o.set_instalments(0);
    o.set_status(0);
    o.set_terms_state(0);
    o.set_response_round(0);
    o.set_completion_timing(o.completion_timing() & 0xf0);
    o.set_fee(0);
    if !out.is_null() {
        *out = 0;
    }
    let end = if exe::human_manager_is_human_club(b.club, 0, 1, 0, 0) != 0 {
        let existing = exe::transfer_manager_find_club_offer_for_player(read_usize(G_TRANSFER_MANAGER), b.player, b.club, 1);
        if existing != 0 && Offer(existing).offer_type() == 0 && o.pre_contract() == 0 {
            bid_copy_human_offer(&mut b, existing);
        } else {
            covered!("sx21b_2 human club bids the value");
            o.set_fee(b.player.value());
            let fin = exe::financetable_get_club_finance(read_usize(G_FINANCE_TABLE), b.club);
            let budget = exe::finance_get_transfer_budget(fin, player as u32, 0, 0usize, 1, 0) as i32;
            if o.fee() as i32 > budget {
                o.set_fee(budget as usize);
            }
        }
        BidEnd::Settle
    } else {
        bid_by_computer(&mut b)
    };
    match end {
        BidEnd::Settle => bid_finish(&mut b),
        BidEnd::Drop => bid_drop(&mut b),
        BidEnd::Fail => 0,
    }
}

/// A computer club's bid: the pre-contract or the worked-out fee (see `transfer_offer_build_bid`).
unsafe fn bid_by_computer(b: &mut Bid) -> BidEnd {
    let sm = read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SHORTLIST_MANAGER);
    let mut compensation = 0i32;
    let deal = exe::shortlist_manager_is_compensation_deal(sm, b.slot, b.contract, b.club, &mut compensation);
    let free = deal == 0 || exe::transfer_manager_player_club_uses_bosman(read_usize(G_TRANSFER_MANAGER), b.player) != 0;
    if b.slot != 0 && free {
        let c = Contract(b.contract);
        let held = !c.is_null() && read_u8(b.slot) == 0xb && !matches!(c.contract_type() & 0x3f, 1 | 3 | 5);
        if !(held && deal == 0) {
            return bid_pre_contract(b);
        }
    }
    b.seller = Club(contract_club_of(b.player.addr()));
    if let BidEnd::Fail = bid_asking_price(b) {
        return BidEnd::Fail;
    }
    bid_valuation(b);
    b.o.set_fee(b.asking as usize);
    bid_spread_fee(b);
    match bid_fee_under_ceiling(b) {
        BidEnd::Settle => {}
        end => return end,
    }
    match bid_settle_fee(b) {
        BidEnd::Settle => {}
        end => return end,
    }
    bid_afford(b)
}

/// Comparer for `transfer_offer_build_bid`: side by side over the 0x41-byte offer, `*out`, `G_CONTRACT_LOOKUP_RESULT`
/// and the random generator. When the original allocated (an exchange list kept, or a contract offer in `*out`), the
/// copy cannot run again: only the original.
pub(crate) unsafe extern "thiscall" fn compare_transfer_offer_build_bid(this: usize, player: usize, club: usize, slot: usize, max_fee: i32, pre_contract: u8, out: *mut usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, usize, usize, i32, u8, *mut usize) -> u32>(IDX_TRANSFER_OFFER_BUILD_BID);
    let mut regions = vec![(this, 0x41usize), (G_CONTRACT_LOOKUP_RESULT, 4)];
    regions.extend_from_slice(&crate::rng::STATE_REGIONS);
    if !out.is_null() {
        regions.push((out as usize, 4));
    }
    let before = crate::comparison::MemorySnapshot::read(&regions);
    let r = o(this, player, club, slot, max_fee, pre_contract, out);
    if read_u32(this + offer::EXCHANGE_PLAYERS) != 0 || (!out.is_null() && *out != 0) {
        return r;
    }
    let after = crate::comparison::MemorySnapshot::read(&regions);
    before.write_back();
    let c = crate::rng::pause_trace(|| transfer_offer_build_bid(this, player, club, slot, max_fee, pre_contract, out));
    let mine = crate::comparison::MemorySnapshot::read(&regions);
    after.write_back();
    let equal = after == mine;
    SCOREBOARD.record(equal && r == c, || format!("transfer_offer_build_bid(offer {:#x}, player {:#x}, club {:#x}, slot {:#x}, max {}, pre {}) original={} {:x?} rust={} {:x?}",
        this, player, club, slot, max_fee, pre_contract, r, after, c, mine));
    r
}

// ---------- sx21b_3: the virtual players of a viewed club: removing them, their id block and moving them (virtual_staff.cpp) ----------

/// `Staff::operator=` (thiscall(source), the whole 0x6e-byte person record, the dates through `Date::operator=`).
const FN_STAFF_ASSIGN: usize = 0x5335f0;

/// The viewed club slot of the human manager whose screens are open: 16 (the spare slot) without one, otherwise the
/// low word of `G_STAFF_COUNT` minus the manager's id minus 1 (as a signed word).
pub(crate) unsafe fn current_viewed_club_slot() -> i16 {
    let manager = read_usize((G_SCREEN_RECORDS_MANAGER as isize + read_i16(G_SCREEN_MANAGER_CURRENT_SLOT) as isize * 0x300) as usize);
    if manager == 0 {
        0x10
    } else {
        read_u16(G_STAFF_COUNT).wrapping_sub(read_u16(manager)).wrapping_sub(1) as i16
    }
}

/// Clears the current human manager's viewed club slot and takes every virtual player out of a club.
///
/// `VIRTUAL_STAFF::remove_virtual_players(club, unused)`: the slot of `current_viewed_club_slot` in `VIEWED_CLUBS` is
/// cleared; then `drop_club_virtual_players(club)` (each squad person with a staff id at or above `G_STAFF_COUNT` taken
/// out of the team selection twice and his slot emptied).
/// Original: `VIRTUAL_STAFF::remove_virtual_players` (0x90d860, virtual_staff.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn remove_virtual_players(this: usize, club: usize, _unused: u32) {
    let slot = current_viewed_club_slot() as isize;
    write_u32((this as isize + virtual_fixture_fns::VIEWED_CLUBS as isize + slot * 4) as usize, 0); // sx21b_3: the slot is freed
    covered!("sx21b_3 virtual players removed");
    drop_club_virtual_players(Club(club));
}

/// Comparer for `remove_virtual_players`: side by side over the 17 viewed club slots and the club's 50 squad slots
/// (the team selection, taken out by the original first, is left as the original leaves it).
pub(crate) unsafe extern "thiscall" fn compare_remove_virtual_players(this: usize, club: usize, unused: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32)>(IDX_REMOVE_VIRTUAL_PLAYERS);
    let regions = [(this + virtual_fixture_fns::VIEWED_CLUBS, 0x44usize), (club + club::SQUAD, 200)];
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, club, unused), || remove_virtual_players(this, club, unused));
    SCOREBOARD.record(equal, || format!("remove_virtual_players(club {:#x}): differences in {:?}", club, first_differences(&mo, &mr)));
}

/// The first staff and player ids of the block of 25 virtual records of a fixture side or of a viewed club slot.
///
/// `VIRTUAL_STAFF::get_id_block(slot, is_fixture, is_home, &staff_id, &player_id)`, from `G_STAFF_COUNT` and
/// `G_PLAYER_DATA_COUNT`, with `slot` read as a signed word. A fixture's home side: slot × 50, or 800 for slot -2 and
/// 850 for -3; its away side: slot × 50 + 25, or 825 and 875; other negative slots leave the ids as they are. A viewed
/// club slot: (slot + 36) × 25; a negative one shows the virtual_staff.cpp line 0x5e6 box.
/// Original: `VIRTUAL_STAFF::get_id_block` (0x90e760, virtual_staff.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn get_id_block(_this: usize, slot: u32, is_fixture: u32, is_home: u32, staff_id: *mut u32, player_id: *mut u32) {
    let slot = slot as i16;
    let offset = if is_fixture != 0 {
        let away = if is_home != 0 { 0 } else { 0x19 };
        if slot >= 0 {
            covered!("sx21b_3 fixture block");
            (slot as i32).wrapping_mul(50) + away // sx21b_3: 50 records a fixture
        } else if slot == -2 {
            if is_home != 0 { 0x320 } else { 0x339 }
        } else if slot == -3 {
            if is_home != 0 { 0x352 } else { 0x36b }
        } else {
            return;
        }
    } else {
        if slot < 0 {
            show_error_at(virtual_fixture_fns::VIRTUAL_STAFF_CPP, 0x5e6);
            return;
        }
        covered!("sx21b_3 viewed club block");
        (slot as i32 + 0x24).wrapping_mul(25)
    };
    *staff_id = read_u32(G_STAFF_COUNT).wrapping_add(offset as u32);
    *player_id = read_u32(G_PLAYER_DATA_COUNT).wrapping_add(offset as u32);
}

/// Comparer for `get_id_block`: the two ids side by side (a viewed club's negative slot, which shows the box: only the
/// original).
pub(crate) unsafe extern "thiscall" fn compare_get_id_block(this: usize, slot: u32, is_fixture: u32, is_home: u32, staff_id: *mut u32, player_id: *mut u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, u32, u32, u32, *mut u32, *mut u32)>(IDX_GET_ID_BLOCK);
    if is_fixture == 0 && (slot as i16) < 0 {
        return o(this, slot, is_fixture, is_home, staff_id, player_id);
    }
    let regions = [(staff_id as usize, 4usize), (player_id as usize, 4)];
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, slot, is_fixture, is_home, staff_id, player_id),
        || get_id_block(this, slot, is_fixture, is_home, staff_id, player_id));
    SCOREBOARD.record(equal, || format!("get_id_block(slot {:#x}, fixture {}, home {}) original={:x?} rust={:x?}", slot, is_fixture, is_home, mo, mr));
}

/// Moves a club's virtual players into the block of records that starts at the given ids, unless they already sit in
/// that block.
///
/// `VIRTUAL_STAFF::relocate_virtual_players(club, staff_id, player_id)`. Over the club's 50 squad slots, each virtual
/// player (staff id at or above `G_STAFF_COUNT`): one whose id is under `staff_id + 25` ends the move at once (the
/// block is already in place). Otherwise he leaves the team selection (twice), his person record is copied
/// (`Staff::operator=`) into the record of `staff_id` (which gets that id), his 0x46-byte player sheet into the sheet of
/// `player_id` (which gets that id and becomes the record's `staff::PLAYER`), the squad slot points to the new record,
/// and both ids move on by one.
/// Original: `VIRTUAL_STAFF::relocate_virtual_players` (0x90e9a0, virtual_staff.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn relocate_virtual_players(_this: usize, club: usize, staff_id: u32, player_id: u32) {
    let club = Club(club);
    let assign: unsafe extern "thiscall" fn(usize, usize) -> usize = core::mem::transmute(FN_STAFF_ASSIGN);
    let (mut staff_id, mut player_id) = (staff_id as i32, player_id);
    for i in 0..50 {
        let s = club.squad(i);
        if s == 0 || read_i32(s) < read_i32(G_STAFF_COUNT) {
            continue;
        }
        if read_i32(s).wrapping_sub(staff_id) < 0x19 { // sx21b_3: already in the block
            return;
        }
        covered!("sx21b_3 virtual player moved");
        exe::tactics_remove_player_from_selection(read_usize(G_TACTICS), club, s, 1, 1);
        exe::tactics_remove_player_from_selection(read_usize(G_TACTICS), club, club.squad(i), 0, 1);
        let record = read_usize(G_STAFF_TABLE).wrapping_add((staff_id as usize).wrapping_mul(staff::SIZE));
        assign(record, club.squad(i));
        write_i32(record, staff_id);
        club.set_squad(i, record);
        let sheet = read_usize(G_PLAYER_DATA_TABLE).wrapping_add((player_id as usize).wrapping_mul(0x46));
        core::ptr::copy_nonoverlapping(read_usize(record + staff::PLAYER) as *const u8, sheet as *mut u8, 0x46);
        write_u32(sheet, player_id);
        staff_id = staff_id.wrapping_add(1);
        write_usize(record + staff::PLAYER, sheet);
        player_id = player_id.wrapping_add(1);
    }
}

/// Comparer for `relocate_virtual_players`: side by side over the club's squad slots and the staff and player records
/// of the block, as many as the club has virtual players (the team selection is left as the original leaves it).
pub(crate) unsafe extern "thiscall" fn compare_relocate_virtual_players(this: usize, club: usize, staff_id: u32, player_id: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize, u32, u32)>(IDX_RELOCATE_VIRTUAL_PLAYERS);
    let n = (0..50).filter(|&i| {
        let s = Club(club).squad(i);
        s != 0 && read_i32(s) >= read_i32(G_STAFF_COUNT)
    }).count();
    let regions = [
        (club + club::SQUAD, 200usize),
        (read_usize(G_STAFF_TABLE) + staff_id as usize * staff::SIZE, n * staff::SIZE),
        (read_usize(G_PLAYER_DATA_TABLE) + player_id as usize * 0x46, n * 0x46),
    ];
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this, club, staff_id, player_id),
        || relocate_virtual_players(this, club, staff_id, player_id));
    SCOREBOARD.record(equal, || format!("relocate_virtual_players(club {:#x}, staff {}, player {}): differences in {:?}", club, staff_id, player_id, first_differences(&mo, &mr)));
}

// ---------- sx21b_4: building the virtual staff manager, the training manager and a training schedule (virtual_staff.cpp, training_manager.cpp) ----------

/// `TRAINING_MANAGER::load_training_dat` (thiscall(path), ret 4; item sx21b_6).
const FN_TRAINING_MANAGER_LOAD_TRAINING_DAT: usize = 0x8b10d0;
/// `TRAINING_MANAGER::init_player_entries` (thiscall, Rust).
const FN_TRAINING_MANAGER_INIT_PLAYER_ENTRIES: usize = 0x8b3c50;
/// `TRAINING_MANAGER::set_default_schedules` (thiscall, Rust).
const FN_TRAINING_MANAGER_SET_DEFAULT_SCHEDULES: usize = 0x8b3d40;
/// `TRAINING_SCHEDULE::~TRAINING_SCHEDULE` (thiscall), the vector destructor's element destructor.
const FN_TRAINING_SCHEDULE_DESTRUCTOR: usize = 0x5a53c0;
/// The schedule file header's initializer (thiscall, at schedule +0x18): magic word 0x1011, byte 0xff, two zero
/// dwords and 0x21.
const FN_TRAINING_FILE_HEADER_INIT: usize = 0x8bba10;

/// The fewest players of each of the 8 position groups (`get_player_position_group` numbering) a side needs, as the
/// virtual staff constructor writes them at the start of the object: a club or main national squad (`MIN_BY_GROUP`),
/// a B national squad (+8) and a club outside the selected leagues (`MIN_BY_GROUP_LOWER_CLUB`).
const VIRTUAL_STAFF_GROUP_MINIMUMS: [u8; 0x18] = [
    4, 4, 4, 8, 4, 8, 4, 8, // sx21b_4: four of each line and eight centre players
    6, 4, 4, 0xc, 4, 8, 4, 8,
    2, 2, 2, 4, 2, 4, 2, 4,
];

/// The CD search at the start of a subsystem constructor: each CD drive (`GetLogicalDriveStringsA`, `GetDriveTypeA`
/// = 5) is looked at for "<root>cm0102.exe" (`file_find_first`) until one has it, with the "Insert CD" box (OK) in
/// between. A no-CD exe patched in the routine (as `cm0102-1080`: the drive type's `jne` at `drive_type_jump` made
/// `nop`, the found test at `found_test` made `xor`) is honoured by reading those bytes.
pub(crate) unsafe fn wait_for_game_cd(drive_type_jump: usize, found_test: usize) {
    let drives: unsafe extern "system" fn(u32, *mut u8) -> u32 = core::mem::transmute(read_usize(0x9670f8));
    let kind: unsafe extern "system" fn(usize) -> u32 = core::mem::transmute(read_usize(0x967100));
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let text: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let any_drive = read_u8(drive_type_jump) == 0x90;
    let always_found = read_u8(found_test) != 0x85;
    loop {
        // simplification: the buffer starts zeroed (as check_game_cd)
        let mut list = [0u8; 0x100];
        if drives(200, list.as_mut_ptr()) != 0 && list[0] != 0 {
            let mut i = 0usize;
            loop {
                let root = list.as_ptr() as usize + i;
                let t = kind(root);
                if any_drive || t == 5 {
                    let (mut name, mut found) = ([0u8; 0x104], [0u8; 0x114]);
                    format(name.as_mut_ptr() as usize, 0x987e00, root, 0x63u32, 0x6du32, 0x30u32, 0x31u32, 0x30u32, 0x32u32, 0x2eu32, 0x65u32, 0x78u32, 0x65u32);
                    if exe::file_find_first(name.as_ptr() as usize, found.as_mut_ptr() as usize, 0) == 0 || always_found {
                        return;
                    }
                    exe::file_find_close(found.as_mut_ptr() as usize);
                }
                // simplification: the original steps with a signed byte (only past 32 drives would it differ)
                i += 4;
                if list[i] == 0 {
                    break;
                }
            }
        }
        let (mut title, mut message) = ([0u8; 0x100], [0u8; 0x100]);
        text(title.as_mut_ptr() as usize, 0x987df4); // "Insert CD"
        text(message.as_mut_ptr() as usize, 0x987dc4); // "Please insert the CM01/02 CD and click on OK"
        exe::gui_show_message_box(title.as_ptr() as usize, message.as_ptr() as usize, 1);
    }
}

/// Builds the virtual staff manager: the empty fixture list, the CD check, the position group minimums and no viewed
/// clubs.
///
/// `VIRTUAL_STAFF::VIRTUAL_STAFF()`: `FIXTURE_LIST` built (`exe::new_llist`); `wait_for_game_cd`; the 24 bytes of
/// `VIRTUAL_STAFF_GROUP_MINIMUMS` at `MIN_BY_GROUP`; the 17 `VIEWED_CLUBS` slots cleared. Returns `this`.
/// Original: `VIRTUAL_STAFF::VIRTUAL_STAFF` (0x90d140, virtual_staff.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn construct_virtual_staff(this: usize) -> usize {
    exe::new_llist(this + virtual_fixture_fns::FIXTURE_LIST);
    wait_for_game_cd(0x90d1a6, 0x90d1e9);
    covered!("sx21b_4 virtual staff built");
    core::ptr::copy_nonoverlapping(VIRTUAL_STAFF_GROUP_MINIMUMS.as_ptr(), (this + virtual_squad_fns::MIN_BY_GROUP) as *mut u8, 0x18);
    core::ptr::write_bytes((this + virtual_fixture_fns::VIEWED_CLUBS) as *mut u8, 0, 0x44);
    this
}

/// Comparer for `construct_virtual_staff`: the original builds the game's object; the copy builds a scratch one (its
/// empty list destroyed after), and the 0x6a bytes are compared.
pub(crate) unsafe extern "thiscall" fn compare_construct_virtual_staff(this: usize) -> usize {
    let r = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_CONSTRUCT_VIRTUAL_STAFF)(this);
    let mut scratch = [0u8; 0x6a];
    let s = scratch.as_mut_ptr() as usize;
    construct_virtual_staff(s);
    let (a, b) = (core::slice::from_raw_parts(this as *const u8, 0x6a), &scratch[..]);
    let equal = a == b;
    SCOREBOARD.record(equal, || format!("construct_virtual_staff: original {:02x?} rust {:02x?}", a, b));
    exe::drop_llist(s + virtual_fixture_fns::FIXTURE_LIST);
    r
}

/// Builds the training manager: its 167 schedules, the CD check, and either the saved training.dat or a new game's
/// training (player entries, empty coach assignments, default schedules).
///
/// `TRAINING_MANAGER::TRAINING_MANAGER(path)`: the 0xa7 schedules of 0x9b bytes built (`exe::crt_vector_constructor_iterator`
/// with `TRAINING_SCHEDULE::TRAINING_SCHEDULE` and its destructor); `wait_for_game_cd`; `POSITION_TRAINING_ITEMS`,
/// `POSITION_TRAINING_COUNT` and the dword at +0x6529 cleared. With a `path` whose training.dat loads
/// (`load_training_dat`), that is all; otherwise `init_player_entries`, the 0x60 nine-byte coach slots of
/// `COACH_ASSIGNMENTS` emptied (coach id -1, the dword at +4 and the byte at +8 cleared), `set_default_schedules` and
/// `WEEK_COUNTER` 0. Returns `this`.
/// Original: `TRAINING_MANAGER::TRAINING_MANAGER` (0x8b0ec0, training_manager.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn construct_training_manager(this: usize, path: usize) -> usize {
    use training_manager_fields as tm;
    exe::crt_vector_constructor_iterator(this, 0x9b, 0xa7, FN_TRAINING_SCHEDULE_TRAINING_SCHEDULE, FN_TRAINING_SCHEDULE_DESTRUCTOR);
    wait_for_game_cd(0x8b0f34, 0x8b0f76);
    write_u32(this + tm::POSITION_TRAINING_ITEMS, 0);
    write_u32(this + tm::POSITION_TRAINING_COUNT, 0);
    write_u32(this + 0x6529, 0); // unnamed dword after the position training count
    if path != 0 {
        let load: unsafe extern "thiscall" fn(usize, usize) -> u32 = core::mem::transmute(FN_TRAINING_MANAGER_LOAD_TRAINING_DAT);
        if load(this, path) != 0 {
            return this;
        }
    }
    covered!("sx21b_4 new game training");
    let init: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_TRAINING_MANAGER_INIT_PLAYER_ENTRIES);
    init(this);
    training_manager_clear_coach_slots(this + tm::COACH_ASSIGNMENTS);
    let defaults: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_TRAINING_MANAGER_SET_DEFAULT_SCHEDULES);
    defaults(this);
    write_u16(this + tm::WEEK_COUNTER, 0);
    this
}

/// The 0x60 nine-byte coach slots of `COACH_ASSIGNMENTS` (at `slots`) emptied: coach id -1, the dword at +4 and the byte at +8 0.
unsafe fn training_manager_clear_coach_slots(slots: usize) {
    for k in 0..0x60 {
        let slot = slots + k * 9;
        write_i32(slot, -1); // sx21b_4: no coach
        write_u32(slot + 4, 0);
        write_u8(slot + 8, 0);
    }
}

/// Comparer for `construct_training_manager`: it allocates (the player entries) and loads files, so only the original
/// runs; in a new game (no `path`) the plan is checked: the coach slots, the week counter and the cleared dwords.
pub(crate) unsafe extern "thiscall" fn compare_construct_training_manager(this: usize, path: usize) -> usize {
    use training_manager_fields as tm;
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_CONSTRUCT_TRAINING_MANAGER)(this, path);
    if path == 0 {
        let size = 0x60 * 9;
        let mut plan = vec![0u8; size];
        training_manager_clear_coach_slots(plan.as_mut_ptr() as usize);
        let game = core::slice::from_raw_parts((this + tm::COACH_ASSIGNMENTS) as *const u8, size);
        let rest = read_u32(this + tm::POSITION_TRAINING_ITEMS) == 0 && read_u32(this + tm::POSITION_TRAINING_COUNT) == 0 && read_u32(this + 0x6529) == 0 && read_u16(this + tm::WEEK_COUNTER) == 0;
        SCOREBOARD.record(game == &plan[..] && rest, || format!("construct_training_manager: coach slots original {:02x?} plan {:02x?}, cleared fields {}", &game[..18], &plan[..18], rest));
    }
    r
}

/// Builds a training schedule record: the file header (magic 0x200cb, version 1) and cleared flags.
///
/// `TRAINING_SCHEDULE::TRAINING_SCHEDULE()`: the file header's start at +0x18 initialized (0x8bba10); +0x2e and the
/// word at +0x16 cleared; the dword at +0x97 0; the header magic at +0x29 0x200cb, the version byte at +0x2d 1 and the
/// dword at +0x93 1. Returns `this`.
/// Original: `TRAINING_SCHEDULE::TRAINING_SCHEDULE` (0x8b4e10, training_manager.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn construct_training_schedule(this: usize) -> usize {
    let header: unsafe extern "thiscall" fn(usize) -> usize = core::mem::transmute(FN_TRAINING_FILE_HEADER_INIT);
    header(this + 0x18);
    write_u8(this + 0x2e, 0);
    write_u16(this + 0x16, 0);
    write_u32(this + 0x97, 0);
    write_u32(this + 0x29, 0x200cb); // sx21b_4: the schedule file magic
    write_u8(this + 0x2d, 1);
    write_u32(this + 0x93, 1);
    this
}

/// Comparer for `construct_training_schedule`: the 0x9b-byte record side by side.
pub(crate) unsafe extern "thiscall" fn compare_construct_training_schedule(this: usize) -> usize {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> usize>(IDX_CONSTRUCT_TRAINING_SCHEDULE);
    let (r, c, equal, mo, mr) = crate::comparison::side_by_side(&[(this, 0x9busize)], || o(this), || construct_training_schedule(this));
    SCOREBOARD.record(equal && r == c, || format!("construct_training_schedule({:#x}): differences in {:?}", this, first_differences(&mo, &mr)));
    r
}

// ---------- sx21b_10: the game's file paths: a folder by its key and a full path (utils.cpp) ----------

/// The shared buffer `utils_build_file_path` returns.
const G_FILE_PATH_BUFFER: usize = 0xde279c;
/// The game's command line (searched for "-ignoreenv").
const G_COMMAND_LINE: usize = 0xae2c98;
/// `utils_get_folder_for_key` (cdecl; this item).
const FN_UTILS_GET_FOLDER_FOR_KEY: usize = 0x90bc50;
/// `utils_copy_path_limited` (cdecl; this item).
const FN_UTILS_COPY_PATH_LIMITED: usize = 0x90cf20;
/// The C runtime's `getenv` (cdecl).
const FN_CRT_GETENV: usize = 0x947480;

/// The default folder of each folder key when the environment does not give one: the data folder for SI_DATA,
/// CM3_DATA and CM3_TACTICS, the game folder (empty) for CM3_TEMP, CM3_DEBUG and CM3_PREFS, and its own folder for the
/// others.
const FOLDER_KEYS: [(usize, usize); 12] = [
    (0x9c3718, 0x9c3824), // SI_DATA: "data"
    (0x9b5348, 0x9c3824), // CM3_DATA: "data"
    (0x987da0, 0xad9c64), // CM3_TEMP: ""
    (0x9b8df0, 0xad9c64), // CM3_DEBUG: ""
    (0x9cd36c, 0xad9c64), // CM3_PREFS: ""
    (0x9ccae4, 0x9c3824), // CM3_TACTICS: "data"
    (0xad4180, 0x9898f4), // CM3_TRAINING: "training"
    (0x9cedb8, 0xad4178), // CM3_HISTORY: "history"
    (0x9899e0, 0x9c3840), // CM3_PICTURES: "pictures"
    (0x9c382c, 0x9c3838), // CM3_SOUNDS: "sounds"
    (0xad416c, 0xad4164), // CM3_HELP: "help"
    (0xa80204, 0xad415c), // CM3_QSTART: "qstart"
];

/// The folder of a folder key (CM3_DATA, CM3_TEMP...): the environment variable of that name (`getenv`), unless the
/// command line has "-ignoreenv", and otherwise its default (`FOLDER_KEYS`, compared without case); an unknown key: 0.
/// Original: `utils_get_folder_for_key` (0x90bc50, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_get_folder_for_key(key: usize) -> usize {
    if exe::crt_strstr(G_COMMAND_LINE, 0xad4190usize) == 0 { // "-ignoreenv"
        let getenv: unsafe extern "C" fn(usize) -> usize = core::mem::transmute(FN_CRT_GETENV);
        let from_env = getenv(key);
        if from_env != 0 {
            return from_env;
        }
    }
    for &(name, folder) in FOLDER_KEYS.iter() {
        if exe::crt_stricmp(key, name) == 0 {
            covered!("sx21b_10 default folder");
            return folder; // sx21b_10: the key's default folder
        }
    }
    0
}

/// Comparer for `utils_get_folder_for_key`: the folder (a pointer to the environment or to a fixed text).
pub(crate) unsafe extern "C" fn compare_utils_get_folder_for_key(key: usize) -> usize {
    let r = original_fn::<unsafe extern "C" fn(usize) -> usize>(IDX_UTILS_GET_FOLDER_FOR_KEY)(key);
    let c = utils_get_folder_for_key(key);
    SCOREBOARD.record(r == c, || format!("utils_get_folder_for_key original={:#x} rust={:#x}", r, c));
    r
}

/// Builds the full path of a file in a folder key's folder into the shared buffer and returns it.
///
/// `utils_build_file_path(key, name)`: the buffer (`G_FILE_PATH_BUFFER`) emptied; the folder
/// (`utils_get_folder_for_key`), when not empty, and a backslash; then the name as `utils_copy_path_limited` gives it.
/// Original: `utils_build_file_path` (0x90bde0, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_build_file_path(key: usize, name: usize) -> usize {
    write_u8(G_FILE_PATH_BUFFER, 0);
    let folder_of: unsafe extern "C" fn(usize) -> usize = core::mem::transmute(FN_UTILS_GET_FOLDER_FOR_KEY);
    let folder = folder_of(key);
    let mut copy = [0u8; 0x100];
    let limited: unsafe extern "C" fn(usize, usize) = core::mem::transmute(FN_UTILS_COPY_PATH_LIMITED);
    limited(name, copy.as_mut_ptr() as usize);
    if folder != 0 && read_u8(folder) != 0 {
        covered!("sx21b_10 path with a folder");
        match_screens_c_strcpy(G_FILE_PATH_BUFFER as *mut u8, folder as *const u8);
        match_screens_c_strcat(G_FILE_PATH_BUFFER as *mut u8, 0x9c3730 as *const u8); // sx21b_10: "\"
    }
    match_screens_c_strcat(G_FILE_PATH_BUFFER as *mut u8, copy.as_ptr());
    G_FILE_PATH_BUFFER
}

/// Comparer for `utils_build_file_path`: the shared buffer (0x104 bytes) side by side.
pub(crate) unsafe extern "C" fn compare_utils_build_file_path(key: usize, name: usize) -> usize {
    let o = original_fn::<unsafe extern "C" fn(usize, usize) -> usize>(IDX_UTILS_BUILD_FILE_PATH);
    let (r, c, equal, mo, mr) = crate::comparison::side_by_side(&[(G_FILE_PATH_BUFFER, 0x104usize)], || o(key, name), || utils_build_file_path(key, name));
    SCOREBOARD.record(equal && r == c, || format!("utils_build_file_path: differences in {:?}", first_differences(&mo, &mr)));
    r
}

/// Copies a path into a 256-byte buffer: whole when shorter than 256; otherwise without its spaces, and when even that
/// reaches 255 characters, cut there with the path's last 8 characters at the end (+0xf7).
/// Original: `utils_copy_path_limited` (0x90cf20, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_copy_path_limited(path: usize, out: usize) {
    let n = network_strlen(path);
    if n < 0x100 {
        match_screens_c_strcpy(out as *mut u8, path as *const u8);
        return;
    }
    covered!("sx21b_10 long path");
    let mut k = 0usize;
    let mut i = 0usize;
    loop {
        let c = read_u8(path + i);
        if c == 0 {
            break;
        }
        i += 1;
        if c == b' ' {
            continue;
        }
        if k == 0xff { // sx21b_10: the buffer is full
            write_u8(out + k, 0);
            exe::at_9466d0(out + 0xf7, (path + n - 8) as *const u8, 8);
            write_u8(out + 0xff, 0);
            return;
        }
        write_u8(out + k, c);
        k += 1;
    }
    write_u8(out + k, 0);
}

/// Comparer for `utils_copy_path_limited`: the 256-byte buffer side by side.
pub(crate) unsafe extern "C" fn compare_utils_copy_path_limited(path: usize, out: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize)>(IDX_UTILS_COPY_PATH_LIMITED);
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&[(out, 0x100usize)], || o(path, out), || utils_copy_path_limited(path, out));
    SCOREBOARD.record(equal, || format!("utils_copy_path_limited: differences in {:?}", first_differences(&mo, &mr)));
}

// ---------- sx21b_11: numbers in texts: ordinals, numbers in words and a line break (utils.cpp) ----------

/// The shared buffer `utils_format_ordinal` returns (0x64 bytes, up to the random table's end pointer).
const G_ORDINAL_BUFFER: usize = 0xde2734;

/// The words for zero to twenty, lower case and capitalised (the language file translates them).
const NUMBER_WORDS: [[usize; 21]; 2] = [
    [0xad4374, 0xad4370, 0xad436c, 0xad4364, 0xad435c, 0xad4354, 0xad4350, 0xad4348, 0xad4340, 0xad4338, 0xad4334,
     0xad432c, 0xad4324, 0xad4318, 0xad430c, 0xad4304, 0xad42fc, 0xad42f0, 0xad42e4, 0xad42d8, 0xad42d0],
    [0xad42c8, 0xad42c4, 0xad42c0, 0xad42b8, 0xad42b0, 0xad42a8, 0xad42a4, 0xad429c, 0xad4294, 0xad428c, 0xad4288,
     0xad4280, 0xad4278, 0xad426c, 0xad4260, 0xad4258, 0xad4250, 0xad4244, 0xad4238, 0xad422c, 0xad4224],
];

/// Formats a number as an ordinal in the shared buffer and returns it.
///
/// `utils_format_ordinal(n, gender)`: 0 shows the box (line 0x3c6) and gives "". In French (language 2): 1 gives "1er"
/// ("1re" for gender 2), other numbers "%dème" (plain "%d" for gender 1). Languages 4, 7, 9 and 0xb with gender 1, and
/// 0xa and 0xb with gender 3, give plain digits. Otherwise the translated English suffix: "th" from 10 to 20 (of each
/// hundred), else "st", "nd" or "rd" for a last digit 1, 2 or 3 and "th" for the rest.
/// Original: `utils_format_ordinal` (0x90c310, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_format_ordinal(n: u32, gender: u8) -> usize {
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    let text: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
    let language: unsafe extern "C" fn() -> i32 = core::mem::transmute(FN_LANGLIB_GET_LANGUAGE);
    let buf = G_ORDINAL_BUFFER;
    if n < 1 {
        show_error_at(0xad4134, 0x3c6);
        match_screens_c_strcpy(buf as *mut u8, 0xad9c64 as *const u8);
        return buf;
    }
    if language() == 2 {
        covered!("sx21b_11 French ordinal");
        match (gender, n) {
            (1, 1) => { format(buf, 0xad4210); } // "1er"
            (1, _) => { format(buf, 0x98806c, n); } // "%d"
            (2, 1) => { format(buf, 0xad421c); } // "1re"
            (_, 1) => { format(buf, 0xad4210); }
            _ => { format(buf, 0xad4214, n); } // "%dème"
        }
        return buf;
    }
    let lang = language();
    if (matches!(lang, 4 | 9 | 7 | 0xb) && gender == 1) || (matches!(lang, 0xa | 0xb) && gender == 3) {
        format(buf, 0x98806c, n); // "%d"
        return buf;
    }
    covered!("sx21b_11 English ordinal");
    let (hundreds, last) = (n % 100, n % 10);
    let suffix = if hundreds > 9 && hundreds < 0x15 {
        0xad41d0 // "th": 10 to 20
    } else {
        match last {
            1 => 0xad4200, // sx21b_11: "st"
            2 => 0xad41f0, // "nd"
            3 => 0xad41e0, // "rd"
            _ => 0xad41d0, // "th"
        }
    };
    text(buf, suffix, n);
    buf
}

/// Comparer for `utils_format_ordinal`: the shared buffer side by side (0 shows the box: only the original).
pub(crate) unsafe extern "C" fn compare_utils_format_ordinal(n: u32, gender: u8) -> usize {
    let o = original_fn::<unsafe extern "C" fn(u32, u8) -> usize>(IDX_UTILS_FORMAT_ORDINAL);
    if n < 1 {
        return o(n, gender);
    }
    let (r, c, equal, mo, mr) = crate::comparison::side_by_side(&[(G_ORDINAL_BUFFER, 0x64usize)], || o(n, gender), || utils_format_ordinal(n, gender));
    SCOREBOARD.record(equal && r == c, || format!("utils_format_ordinal({}, {}): differences in {:?}", n, gender, first_differences(&mo, &mr)));
    r
}

/// Writes a number from zero to twenty as a word (lower case or capitalised, translated) and any other as digits; 1.
/// No buffer (line 0x45d) or a size under 50 (line 0x464): the box and 0.
/// Original: `utils_number_to_words` (0x90c520, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_number_to_words(n: u32, buffer: usize, size: i16, lower: u32) -> u32 {
    if buffer == 0 {
        show_error_at(0xad4134, 0x45d);
        return 0;
    }
    if size < 0x32 {
        show_error_at(0xad4134, 0x464);
        return 0;
    }
    if n <= 0x14 { // sx21b_11: words up to twenty
        covered!("sx21b_11 number in words");
        let text: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_LANGLIB_SPRINTF);
        text(buffer, NUMBER_WORDS[(lower == 0) as usize][n as usize]);
    } else {
        let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
        format(buffer, 0x98806c, n); // "%d"
    }
    1
}

/// Comparer for `utils_number_to_words`: the text (up to 0x100 bytes of the buffer) and the value side by side (the box
/// cases: only the original).
pub(crate) unsafe extern "C" fn compare_utils_number_to_words(n: u32, buffer: usize, size: i16, lower: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32, usize, i16, u32) -> u32>(IDX_UTILS_NUMBER_TO_WORDS);
    if buffer == 0 || size < 0x32 {
        return o(n, buffer, size, lower);
    }
    let (r, c, equal, mo, mr) = crate::comparison::side_by_side(&[(buffer, (size as usize).min(0x100))], || o(n, buffer, size, lower), || utils_number_to_words(n, buffer, size, lower));
    SCOREBOARD.record(equal && r == c, || format!("utils_number_to_words({}, lower {}): differences in {:?}", n, lower, first_differences(&mo, &mr)));
    r
}

/// Replaces the space nearest the middle of a text with a line break: from the middle (half the length) it looks one
/// step left (when `left`, above position 0) and one step right (when `right`, before the end) at a time; 1 when it
/// broke the line, 0 for no text, an empty one or no space.
/// Original: `utils_break_line_near_middle` (0x90cb20, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_break_line_near_middle(text: usize, left: u32, right: u32) -> u32 {
    if text == 0 {
        return 0;
    }
    let n = network_strlen(text) as i32;
    if n == 0 {
        return 0;
    }
    let (mut l, mut r) = (n / 2, n / 2);
    while l > 0 || r < n {
        if left != 0 && l > 0 && read_u8(text + l as usize) == b' ' {
            covered!("sx21b_11 line broken to the left");
            write_u8(text + l as usize, b'\n');
            return 1;
        }
        if right != 0 && r < n && read_u8(text + r as usize) == b' ' {
            covered!("sx21b_11 line broken to the right");
            write_u8(text + r as usize, b'\n'); // sx21b_11: the break to the right
            return 1;
        }
        l -= 1;
        r += 1;
    }
    0
}

/// Comparer for `utils_break_line_near_middle`: the text and the value side by side.
pub(crate) unsafe extern "C" fn compare_utils_break_line_near_middle(text: usize, left: u32, right: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize, u32, u32) -> u32>(IDX_UTILS_BREAK_LINE_NEAR_MIDDLE);
    if text == 0 {
        return o(text, left, right);
    }
    let n = network_strlen(text) + 1;
    let (r, c, equal, mo, mr) = crate::comparison::side_by_side(&[(text, n)], || o(text, left, right), || utils_break_line_near_middle(text, left, right));
    SCOREBOARD.record(equal && r == c, || format!("utils_break_line_near_middle(left {}, right {}): original {} rust {}, differences in {:?}", left, right, r, c, first_differences(&mo, &mr)));
    r
}

// ---------- sx21b_12: the game's start: the random seed, the config file lines and trimming a text (utils.cpp) ----------

/// The random table's first entry and its end (the cursor is kept between them).
const RANDOM_TABLE_START: u32 = 0xaa2454;
const RANDOM_TABLE_END: u32 = 0xad4130;
/// The text the seed is logged into.
const G_SEED_TEXT: usize = 0xde1f64;

/// Seeds the random generator with the given value (or the time, for 0), logs the seed and picks a random start in the
/// random table.
///
/// `utils_seed_random(seed)`: `srand(seed)`; "Random Number seed: %d" into `G_SEED_TEXT`; the cursor (0xde1f60) at
/// the table start plus `rand() % 0xc738` entries of 4 bytes; the end (0xde2798) at the table's end; the offset
/// (0xde1f5c) `rand() % 0xffff`; a cursor outside the table goes back to its start. Returns the cursor as drawn.
/// Original: `utils_seed_random` (0x90d0a0, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_seed_random(seed: u32) -> u32 {
    let mut seed = seed;
    if seed == 0 {
        seed = exe::at_946ebb(core::ptr::null_mut()) as u32; // time(0)
    }
    exe::crt_srand(seed);
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    format(G_SEED_TEXT, 0xad437c, seed); // "Random Number seed: %d"
    covered!("sx21b_12 random seeded");
    let cursor = RANDOM_TABLE_START.wrapping_add(((exe::crt_rand() % 0xc738) as u32).wrapping_mul(4)); // sx21b_12: 0xc738 entries
    write_u32(0xde1f60, cursor);
    write_u32(0xde2798, RANDOM_TABLE_END);
    write_u32(0xde1f5c, (exe::crt_rand() % 0xffff) as u32);
    if !(RANDOM_TABLE_START..=RANDOM_TABLE_END).contains(&cursor) {
        write_u32(0xde1f60, RANDOM_TABLE_START);
    }
    cursor
}

/// Comparer for `utils_seed_random`: the random state (with the CRT's seed), the table end and the logged text, side
/// by side.
pub(crate) unsafe extern "C" fn compare_utils_seed_random(seed: u32) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(u32) -> u32>(IDX_UTILS_SEED_RANDOM);
    let mut regions = vec![(0xde2798usize, 4usize), (G_SEED_TEXT, 0x30)];
    regions.extend_from_slice(&crate::rng::STATE_REGIONS);
    let (r, c, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(seed), || utils_seed_random(seed));
    SCOREBOARD.record(equal && r == c, || format!("utils_seed_random({}): differences in {:?}", seed, first_differences(&mo, &mr)));
    r
}

/// Reads the next non-empty line of a config file into a buffer; 1 when a line was read.
///
/// `utils_read_config_line(file, buffer)`, a character at a time (`fgetc`, 0xff ends the file): tabs, carriage returns
/// and spaces before the first character are skipped (later they are kept); a newline ends a line that has something
/// (an empty one is skipped); a hash skips the rest of its line, newline included (a line with text before the hash
/// goes on with the next line). At the end of the file the line ends there; 0 when nothing was read.
/// Original: `utils_read_config_line` (0x90cba0, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_read_config_line(file: usize, buffer: usize) -> u32 {
    let mut n = 0usize;
    let mut c = exe::at_9469e0(file) as u8;
    while c != 0xff {
        match c {
            9 | 0xd | b' ' => {
                if n != 0 {
                    write_u8(buffer + n, c);
                    n += 1;
                }
            }
            b'\n' => {
                if n != 0 {
                    covered!("sx21b_12 config line read");
                    write_u8(buffer + n, 0);
                    return 1;
                }
            }
            b'#' => {
                while c != b'\n' && c != 0xff { // sx21b_12: a comment runs to the end of the line
                    c = exe::at_9469e0(file) as u8;
                }
            }
            _ => {
                write_u8(buffer + n, c);
                n += 1;
            }
        }
        c = exe::at_9469e0(file) as u8;
    }
    write_u8(buffer + n, 0);
    (n != 0) as u32
}

/// Comparer for `utils_read_config_line`: reading moves the file on, so only the original runs.
pub(crate) unsafe extern "C" fn compare_utils_read_config_line(file: usize, buffer: usize) -> u32 {
    original_fn::<unsafe extern "C" fn(usize, usize) -> u32>(IDX_UTILS_READ_CONFIG_LINE)(file, buffer)
}

/// Removes the control characters (below 0x20) from the start and the end of a text, in place; no text: the box (line
/// 0x18f).
/// Original: `utils_trim_control_chars` (0x90bb70, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_trim_control_chars(text: usize) {
    if text == 0 {
        show_error_at(0xad4134, 0x18f);
        return;
    }
    let mut n = network_strlen(text);
    if n == 0 {
        return;
    }
    while read_u8(text) < 0x20 {
        covered!("sx21b_12 leading control character");
        let rest = network_strlen(text + 1) + 1;
        core::ptr::copy(((text + 1) as *const u8), text as *mut u8, rest);
        n -= 1;
        if n == 0 {
            return;
        }
    }
    while n != 0 && read_u8(text + n - 1) < 0x20 { // sx21b_12: trailing control characters
        write_u8(text + n - 1, 0);
        n -= 1;
    }
}

/// Comparer for `utils_trim_control_chars`: the text side by side (no text shows the box: only the original).
pub(crate) unsafe extern "C" fn compare_utils_trim_control_chars(text: usize) {
    let o = original_fn::<unsafe extern "C" fn(usize)>(IDX_UTILS_TRIM_CONTROL_CHARS);
    if text == 0 {
        return o(text);
    }
    let n = network_strlen(text) + 1;
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&[(text, n)], || o(text), || utils_trim_control_chars(text));
    SCOREBOARD.record(equal, || format!("utils_trim_control_chars: differences in {:?}", first_differences(&mo, &mr)));
}

// ---------- sx21b_13: files and folders: a file exists, a folder exists, the user's folder (utils.cpp) ----------

/// The C runtime's `_access`, `_stat` and `_getcwd` (cdecl).
const FN_CRT_ACCESS: usize = 0x9478d8;
const FN_CRT_STAT: usize = 0x9475b5;
const FN_CRT_GETCWD: usize = 0x946da0;

/// Whether a file exists: `_access(path, 0)` is 0.
/// Original: `utils_file_exists` (0x90c120, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_file_exists(path: usize) -> u32 {
    let access: unsafe extern "C" fn(usize, u32) -> i32 = core::mem::transmute(FN_CRT_ACCESS);
    (access(path, 0) == 0) as u32 // sx21b_13: mode 0, existence only
}

/// Comparer for `utils_file_exists`: the value.
pub(crate) unsafe extern "C" fn compare_utils_file_exists(path: usize) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(usize) -> u32>(IDX_UTILS_FILE_EXISTS)(path);
    let c = utils_file_exists(path);
    SCOREBOARD.record(r == c, || format!("utils_file_exists original={} rust={}", r, c));
    r
}

/// Whether a path names an existing folder: 1 when `_stat` finds it with the folder bit (0x4000 of the mode). A copy
/// of the path (`malloc` of its length plus 1) loses a final backslash, and gets one after a bare drive letter ("C:").
/// No path (line 0x29d) or an empty one (line 0x2a4): the box and 0. Defect of the original: the backslash after a
/// drive letter is written one byte past the copy's block.
/// Original: `utils_is_directory` (0x90bf90, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_is_directory(path: usize) -> u32 {
    if path == 0 {
        show_error_at(0xad4134, 0x29d);
        return 0;
    }
    let n = network_strlen(path);
    if n == 0 {
        show_error_at(0xad4134, 0x2a4);
        return 0;
    }
    let copy = exe::crt_malloc(n as u32 + 1);
    match_screens_c_strcpy(copy as *mut u8, path as *const u8);
    let len = network_strlen(copy);
    if read_u8(copy.wrapping_add(len).wrapping_sub(1)) == b'\\' {
        write_u8(copy.wrapping_add(len).wrapping_sub(1), 0);
    }
    let len = network_strlen(copy);
    if read_u8(copy.wrapping_add(len).wrapping_sub(1)) == b':' {
        covered!("sx21b_13 drive letter");
        match_screens_c_strcat(copy as *mut u8, 0x9c3730 as *const u8); // "\"
    }
    let mut st = [0u8; 0x40];
    let stat: unsafe extern "C" fn(usize, *mut u8) -> i32 = core::mem::transmute(FN_CRT_STAT);
    let r = stat(copy, st.as_mut_ptr());
    exe::crt_free(copy);
    if r == -1 {
        return 0;
    }
    (u16::from_le_bytes([st[6], st[7]]) & 0x4000 != 0) as u32 // sx21b_13: the folder bit of the mode
}

/// Comparer for `utils_is_directory`: the value (no path or an empty one shows the box: only the original).
pub(crate) unsafe extern "C" fn compare_utils_is_directory(path: usize) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(usize) -> u32>(IDX_UTILS_IS_DIRECTORY)(path);
    if path != 0 && read_u8(path) != 0 {
        let c = utils_is_directory(path);
        SCOREBOARD.record(r == c, || format!("utils_is_directory original={} rust={}", r, c));
    }
    r
}

/// Builds a folder path under the current folder and creates the folder when it does not exist; 1, or 0 with the box
/// (line 0x28c, "unable to create directory") when it cannot be created.
///
/// `utils_get_user_folder(name, out)`: `_getcwd` (0x104 bytes) and `_makepath(out, 0, cwd, name, 0)`; an existing
/// folder (`utils_is_directory`) or one `_mkdir` creates gives 1.
/// Original: `utils_get_user_folder` (0x90bea0, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_get_user_folder(name: usize, out: usize) -> u32 {
    let mut cwd = [0u8; 0x104];
    let getcwd: unsafe extern "C" fn(*mut u8, u32) -> usize = core::mem::transmute(FN_CRT_GETCWD);
    getcwd(cwd.as_mut_ptr(), 0x104);
    exe::crt_makepath(out as *mut u8, 0usize, cwd.as_ptr() as usize, name, 0usize);
    let is_directory: unsafe extern "C" fn(usize) -> u32 = core::mem::transmute(FN_UTILS_IS_DIRECTORY);
    if is_directory(out) != 0 {
        covered!("sx21b_13 user folder exists");
        return 1;
    }
    if exe::at_945bd2(out) == 0 { // _mkdir
        return 1;
    }
    let mut message = [0u8; 0x100];
    let format: unsafe extern "C" fn(usize, usize, ...) -> i32 = core::mem::transmute(FN_CRT_SPRINTF);
    format(message.as_mut_ptr() as usize, 0xad419c, name);
    show_error_at(0xad4134, 0x28c);
    0
}

/// Comparer for `utils_get_user_folder`: the original first (it may create the folder); when it gave 1, the copy runs
/// from the same buffer and the path (0x104 bytes) and the value are compared.
pub(crate) unsafe extern "C" fn compare_utils_get_user_folder(name: usize, out: usize) -> u32 {
    let o = original_fn::<unsafe extern "C" fn(usize, usize) -> u32>(IDX_UTILS_GET_USER_FOLDER);
    let regions = [(out, 0x104usize)];
    let before = crate::comparison::MemorySnapshot::read(&regions);
    let r = o(name, out);
    if r != 1 {
        return r;
    }
    let after = crate::comparison::MemorySnapshot::read(&regions);
    before.write_back();
    let c = utils_get_user_folder(name, out);
    let mine = crate::comparison::MemorySnapshot::read(&regions);
    after.write_back();
    SCOREBOARD.record(after == mine && r == c, || format!("utils_get_user_folder: original {} rust {}, differences in {:?}", r, c, first_differences(&after, &mine)));
    r
}

// ---------- sx21b_14: utilities: swapping two buffers, copying a file and the version string (utils.cpp) ----------

/// The game version text "3.9.68" (for the asserts and the error boxes).
const VERSION_STRING: usize = 0xad4394;

/// Swaps `count` bytes between two buffers; a null first (line 0x16b) or second (line 0x172) buffer shows the box.
/// Original: `utils_swap_bytes` (0x90ba90, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_swap_bytes(a: usize, b: usize, count: u32) {
    if a == 0 {
        show_error_at(0xad4134, 0x16b);
        return;
    }
    if b == 0 {
        show_error_at(0xad4134, 0x172);
        return;
    }
    covered!("sx21b_14 bytes swapped");
    for k in 0..count as usize { // sx21b_14: every byte
        let (x, y) = (read_u8(a + k), read_u8(b + k));
        write_u8(a + k, y);
        write_u8(b + k, x);
    }
}

/// Comparer for `utils_swap_bytes`: both buffers side by side (a null one shows the box: only the original).
pub(crate) unsafe extern "C" fn compare_utils_swap_bytes(a: usize, b: usize, count: u32) {
    let o = original_fn::<unsafe extern "C" fn(usize, usize, u32)>(IDX_UTILS_SWAP_BYTES);
    if a == 0 || b == 0 || count == 0 {
        return o(a, b, count);
    }
    let regions = [(a, count as usize), (b, count as usize)];
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(a, b, count), || utils_swap_bytes(a, b, count));
    SCOREBOARD.record(equal, || format!("utils_swap_bytes({} bytes): differences in {:?}", count, first_differences(&mo, &mr)));
}

/// Copies a file to a new path through a heap buffer; 1 when copied, 0 when either file does not open.
///
/// `utils_copy_file(from, to)`: `fopen` "rb" and "wb"; the size from `fseek`/`ftell`; a buffer of that size, halved
/// down to 256 bytes while `malloc` fails; then blocks read (`fread`) and written (`fwrite`) until the size is copied;
/// the buffer freed, both files closed. Defect of the original: a file that reads short of its size loops for ever.
/// Original: `utils_copy_file` (0x90cc50, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_copy_file(from: usize, to: usize) -> u32 {
    let source = exe::crt_fopen(from, 0x98f928); // "rb"
    if source == 0 {
        return 0;
    }
    let target = exe::crt_fopen(to, 0x9a7f28); // "wb"
    if target == 0 {
        exe::crt_fclose(source);
        return 0;
    }
    exe::crt_fseek(source, 0, 2);
    let size = exe::crt_ftell(source) as u32;
    exe::crt_fseek(source, 0, 0);
    let mut block = size;
    let mut buffer = exe::crt_malloc(block);
    while buffer == 0 {
        block >>= 1;
        if block < 0x100 {
            block = 0x100; // sx21b_14: at least 256 bytes
        }
        buffer = exe::crt_malloc(block);
    }
    covered!("sx21b_14 file copied");
    let mut left = size;
    while left != 0 {
        let got = exe::crt_fread(buffer, 1, block, source);
        exe::crt_fwrite(buffer, 1, got, target);
        left = left.wrapping_sub(got);
    }
    exe::crt_free(buffer);
    exe::crt_fclose(target);
    exe::crt_fclose(source);
    1
}

/// Comparer for `utils_copy_file`: it writes a file, so only the original runs.
pub(crate) unsafe extern "C" fn compare_utils_copy_file(from: usize, to: usize) -> u32 {
    original_fn::<unsafe extern "C" fn(usize, usize) -> u32>(IDX_UTILS_COPY_FILE)(from, to)
}

/// The game version text, "3.9.68", for the asserts and the error boxes.
/// Original: `utils_get_version_string` (0x90d130, utils.cpp, cdecl).
pub(crate) unsafe extern "C" fn utils_get_version_string() -> usize {
    covered!("sx21b_14 version asked");
    VERSION_STRING // sx21b_14: "3.9.68"
}

/// Comparer for `utils_get_version_string`: the pointer.
pub(crate) unsafe extern "C" fn compare_utils_get_version_string() -> usize {
    let r = original_fn::<unsafe extern "C" fn() -> usize>(IDX_UTILS_GET_VERSION_STRING)();
    let c = utils_get_version_string();
    SCOREBOARD.record(r == c, || format!("utils_get_version_string original={:#x} rust={:#x}", r, c));
    r
}
