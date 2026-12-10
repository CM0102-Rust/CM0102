// ---------- fz_d_1: the game's entry and its day loop (game.cpp); for the standalone exe, never detoured ----------

/// The display's idle callback slot (an unaligned dword); the day loop puts `game_match_day_step_callback` (0x5d61b0) in it.
pub(crate) const G_DISPLAY_IDLE_CALLBACK: usize = 0xdd6956;
/// Set to 1 (an unaligned dword) when the intro pictures are over, just before the front end; written only by the day
/// loop and read nowhere in the exe [inference].
pub(crate) const G_INTRO_SHOWN: usize = 0xca71c9;
/// Texts of the intro (.rdata).
pub(crate) const TEXT_LOGO_RGN: usize = 0x9cd298; // "logo.rgn"
pub(crate) const TEXT_EIDOS_RGN: usize = 0x9cd28c; // "eidos.rgn"
pub(crate) const TEXT_SAVECHIP_RGN: usize = 0x9cd27c; // "savechip.rgn"
pub(crate) const TEXT_KIO_RGN: usize = 0x9cd274; // "kio.rgn"
pub(crate) const TEXT_INTRO1_WAV: usize = 0x9cd268; // "intro1.wav"
/// The human manager object's +8: while above 0 the day loop keeps opening the manager status screens and running the
/// screen loop before the day (the "Add Manager" menu entry also waits for it to be 0) [inference].
pub(crate) const HUMAN_MANAGER_PENDING_SCREENS: usize = 0x8;
/// Floating-point constants of the day loop the shared `rdata` module does not name (read from the exe's .rdata).
pub(crate) mod day_loop_rdata {
    pub(crate) const F64_400: usize = 0x96af48; // f64 = 400.0
}

/// `game_run()`: the whole game. Seeds the random generator with 0 (`utils_seed_random`), runs the day loop
/// (`game_main_day_loop`, which only comes back when the front end is left without a game) and returns 0.
///
/// Not detoured: its first bytes hold a relative call (push 0; call 0x90d0a0), which a detour cannot move, and it is on
/// the stack for the whole game. The copy is for the standalone exe.
/// Original: `game_run` (0x5cc6b0, game.cpp, cdecl).
#[allow(dead_code)]
pub(crate) unsafe extern "C" fn game_run() -> u32 {
    utils_seed_random(0);
    game_main_day_loop();
    0
}

/// One intro picture centred on the screen: `(screen width − width) / 2` and `(screen height − height) / 2` (signed,
/// halves cut towards 0), drawn (`exe::gui_restore_screen_image`) and faded in (`exe::graphics_fade_rect` with 70).
/// Returns the rectangle (left, top, right, bottom), right = left + width − 1 and bottom = top + height − 1.
unsafe fn intro_picture_show(picture: usize) -> (i32, i32, i32, i32) {
    let (width, height) = (read_i32(picture), read_i32(picture + 4));
    let x = (read_i32(SCREEN_WIDTH) - width) / 2;
    let y = (read_i32(SCREEN_HEIGHT) - height) / 2;
    let (right, bottom) = (width + x - 1, height + y - 1);
    exe::gui_restore_screen_image(x, y, picture);
    exe::graphics_fade_rect(x, y, right, bottom, 0x46);
    (x, y, right, bottom)
}

/// The fade-out of an intro picture's rectangle (`exe::graphics_fade_rect` with −50).
unsafe fn intro_picture_fade_out(r: (i32, i32, i32, i32)) {
    exe::graphics_fade_rect(r.0, r.1, r.2, r.3, -0x32);
}

/// An intro picture of SI_DATA (`exe::gui_load_rgn_picture` of `exe::utils_build_file_path`), 0 when it fails.
unsafe fn intro_picture_load(name: usize) -> usize {
    exe::gui_load_rgn_picture(exe::utils_build_file_path(font_files::SI_DATA, name), 0usize)
}

/// A sound of CM3_SOUNDS played on the sound player (`exe::soundplayer_play_file` with 2 and 0): its slot.
unsafe fn intro_sound_play(name: usize) -> u8 {
    exe::soundplayer_play_file(read_usize(SOUND_PLAYER), 2, exe::utils_build_file_path(config_fns::TEXT_CM3_SOUNDS, name), 0) as u8
}

/// Whether the sound player's slot is still playing (`exe::soundplayer_is_slot_playing`). The original pushes the slot
/// as a dword whose high bytes are stack residue; the copy passes the byte alone.
unsafe fn intro_sound_playing(slot: u8) -> bool {
    exe::soundplayer_is_slot_playing(read_usize(SOUND_PLAYER), slot as u32) != 0
}

/// The intro before the front end: the pictures logo.rgn, then eidos.rgn (19 times in 20, `exe::utils_random(20)`
/// nonzero) or savechip.rgn, then kio.rgn. A picture that fails to load ends the intro at once (the ones already loaded
/// are not freed). With a sound player (`SOUND_PLAYER`): intro1.wav plays to the end first (Windows messages pumped;
/// a mouse click, `G_MOUSE_LEFT_BUTTON_DOWN`, stops the sounds, frees the three pictures and a null one and ends the
/// intro), then intro2.wav starts. The logo shows while intro2.wav plays (no sound player or intro2.wav not playing:
/// 1.5 s by `exe::utils_get_time_ms`); a click there stops the sounds and jumps to kio.rgn after fading the logo out.
/// Otherwise the logo fades out, the sounds stop, the second picture shows 1.5 s (a click only shortens it) and fades
/// out. kio.rgn shows 2.5 s; a click fades it out and frees the pictures (and a null one); otherwise it fades out and
/// the logo, the second picture (when there is one) and kio are freed.
unsafe fn game_intro() {
    let logo = intro_picture_load(TEXT_LOGO_RGN);
    if logo == 0 {
        return;
    }
    let second = intro_picture_load(if exe::utils_random(20) != 0 { TEXT_EIDOS_RGN } else { TEXT_SAVECHIP_RGN });
    if second == 0 {
        return;
    }
    let kio = intro_picture_load(TEXT_KIO_RGN);
    if kio == 0 {
        return;
    }
    let mut music: Option<u8> = None;
    if read_usize(SOUND_PLAYER) != 0 {
        let first = intro_sound_play(TEXT_INTRO1_WAV);
        while intro_sound_playing(first) {
            exe::pump_messages();
            if read_u32(G_MOUSE_LEFT_BUTTON_DOWN) != 0 {
                exe::soundplayer_stop_all(read_usize(SOUND_PLAYER));
                for picture in [logo, second, kio, 0] {
                    exe::gui_free_image(picture);
                }
                return;
            }
        }
        let slot = intro_sound_play(config_fns::TEXT_INTRO2_WAV);
        if intro_sound_playing(slot) {
            music = Some(slot);
        }
    }
    let logo_rect = intro_picture_show(logo);
    let start = if music.is_none() { exe::utils_get_time_ms() } else { 0 }; // the original reads the clock only without intro2.wav
    let mut clicked = false;
    loop {
        let going = match music {
            Some(slot) => intro_sound_playing(slot),
            None => exe::utils_get_time_ms().wrapping_sub(start) < 1500,
        };
        if !going {
            break;
        }
        exe::pump_messages();
        if read_u32(G_MOUSE_LEFT_BUTTON_DOWN) != 0 {
            if read_usize(SOUND_PLAYER) != 0 {
                exe::soundplayer_stop_all(read_usize(SOUND_PLAYER));
            }
            clicked = true;
            break;
        }
    }
    if !clicked {
        intro_picture_fade_out(logo_rect);
        if read_usize(SOUND_PLAYER) != 0 {
            exe::soundplayer_stop_all(read_usize(SOUND_PLAYER));
        }
        let second_rect = intro_picture_show(second);
        let start = exe::utils_get_time_ms();
        while exe::utils_get_time_ms().wrapping_sub(start) < 1500 {
            exe::pump_messages();
            if read_u32(G_MOUSE_LEFT_BUTTON_DOWN) != 0 {
                break;
            }
        }
        intro_picture_fade_out(second_rect);
    } else {
        intro_picture_fade_out(logo_rect);
    }
    let kio_rect = intro_picture_show(kio);
    let start = exe::utils_get_time_ms();
    while exe::utils_get_time_ms().wrapping_sub(start) < 2500 {
        exe::pump_messages();
        if read_u32(G_MOUSE_LEFT_BUTTON_DOWN) != 0 {
            intro_picture_fade_out(kio_rect);
            for picture in [logo, second, kio, 0] {
                exe::gui_free_image(picture);
            }
            return;
        }
    }
    intro_picture_fade_out(kio_rect);
    exe::gui_free_image(logo);
    if second != 0 {
        exe::gui_free_image(second);
    }
    exe::gui_free_image(kio);
}

/// The competition object of a competition record (`G_COMP_OBJECT_TABLE` by the record's id), 0 for none.
unsafe fn comp_object_of_record(record: usize) -> usize {
    read_usize(read_usize(G_COMP_OBJECT_TABLE) + read_i32(record) as usize * 4)
}

/// After a new game: each human manager (the last 16 rows of the staff table, `staff::CLASSIFICATION` 1) with a club
/// whose division has a competition object gets the division's fixture list news (`exe::league_send_fixture_list_news`
/// with 0) when no row of its table has a game played (`league_table_row::PLAYED`), once per competition (a local
/// LLIST of the competition ids, 4 bytes each).
unsafe fn game_new_game_fixture_news() {
    let mut list = [0u8; 0xe];
    let list = list.as_mut_ptr() as usize;
    exe::new_llist(list);
    let mut i = read_i32(G_STAFF_COUNT) - 0x10;
    while i < read_i32(G_STAFF_COUNT) {
        let p = staff_at(i as isize).addr();
        i += 1;
        if read_u8(p + staff::CLASSIFICATION) != 1 {
            continue;
        }
        let club = read_usize(p + staff::CLUB_JOB);
        if club == 0 {
            continue;
        }
        let division = read_usize(club + club::DIVISION);
        if division == 0 {
            continue;
        }
        let comp = comp_object_of_record(division);
        if comp == 0 {
            continue;
        }
        let rows = read_i16(comp + league::CLUB_COUNT);
        let unplayed = (0..rows.max(0) as usize)
            .all(|c| read_u8(read_usize(comp + league::TABLE) + c * league_table_row::SIZE + league_table_row::PLAYED) == 0);
        llist_restart(Llist(list));
        let mut seen = false;
        loop {
            let e = exe::llist_get_next(list);
            if e == 0 {
                break;
            }
            if read_i32(e) == read_i32(read_usize(comp + league::COMPETITION)) {
                seen = true;
                break;
            }
        }
        if seen || !unplayed {
            continue;
        }
        covered!("fz_d_1 new game fixture news");
        exe::league_send_fixture_list_news(comp, 0usize);
        exe::llist_add_tail(list, read_usize(comp + league::COMPETITION), 4);
    }
    exe::drop_llist(list);
}

/// On Mondays (`exe::date_get_weekday` 1) each club in a league (`club::DIVISION` with a competition object and its
/// `league::COMP_STATS`, not a national team) moves its reputation by its league position: with the club's entry
/// (`exe::comp_stats_find_club_entry`), n = `league::CLUB_COUNT` nonzero, best and worst positions different, current
/// and final positions different and more than 6 matches played: f = 400 − played × 300 / (2n − 2), at least 100;
/// `club::REPUTATION` × (1 + (final − current) / (n × f)), cut to an integer (bytes read unsigned).
unsafe fn game_weekly_reputation_by_position() {
    let table = read_usize(G_CLUB_TABLE);
    let end = table + read_i32(G_CLUB_COUNT) as usize * club::SIZE;
    let mut club = table;
    while club < end {
        let c = club;
        club += club::SIZE;
        let division = read_usize(c + club::DIVISION);
        if division == 0 || read_i32(division) == -1 || exe::database_is_national_team(c) != 0 {
            continue;
        }
        let comp = comp_object_of_record(division);
        if comp == 0 || read_usize(comp + league::COMP_STATS) == 0 {
            continue;
        }
        let e = exe::comp_stats_find_club_entry(read_usize(comp + league::COMP_STATS), c);
        let n = read_i16(comp_object_of_record(division) + league::CLUB_COUNT);
        if e == 0 || n == 0 {
            continue;
        }
        if read_u8(e + comp_stats_club::BEST_POSITION) == read_u8(e + comp_stats_club::WORST_POSITION)
            || read_u8(e + comp_stats_club::CURRENT_POSITION) == read_u8(e + comp_stats_club::FINAL_POSITION)
            || read_u8(e + comp_stats_club::MATCHES_PLAYED) <= 6
        {
            continue;
        }
        covered!("fz_d_1 weekly reputation by position");
        let played = read_u8(e + comp_stats_club::MATCHES_PLAYED) as f64;
        let n = n as i32;
        let mut f = read_f64(day_loop_rdata::F64_400) - played * read_f64(rdata::F64_300) / (2 * n - 2) as f64;
        if f < read_f64(rdata::F64_100) {
            f = read_f64(rdata::F64_100);
        }
        let moved = (read_u8(e + comp_stats_club::FINAL_POSITION) as i32 - read_u8(e + comp_stats_club::CURRENT_POSITION) as i32) as f64;
        let factor = moved / (n as f64 * f) + read_f64(rdata::F64_1);
        write_i16(c + club::REPUTATION, ftol_x87(read_i16(c + club::REPUTATION) as f64 * factor) as i16); // fz_d_1: reputation by position
    }
}

/// Every 7th day of the year (day % 7 = 0), for each club (not a national team, with a nation on a continent): the
/// club state bytes +4 (the board's mood by the league position) and +5 (unsettled key players), the players' "wants
/// out" grievance (0x10000000) and the board confidence.
///
/// - Byte +4: the club needs a division with a competition object, or a `club::REPUTATION` of at least 4500 (else the
///   club is skipped whole). With a division, its `league::COMP_STATS` and the club's entry with more than 8 matches:
///   f = 22 / n (n = `league::CLUB_COUNT`; 1 when n ≤ 0); when the division's `competition::REPUTATION` r is at least
///   10 and the club's reputation R above 500 r, f = ((1 + 0.0002 × ((R − 500 r) + (R − 5000))) × f)^1.5 (the game's
///   pow); the byte = (final − current position) × f, cut to an integer (signed bytes); clubs in the top 2, or in the
///   top 4 of a division whose `league_vtable::HAS_AUTOMATIC_PROMOTION` answers nonzero, get at least −1. The entry's
///   winning and losing runs are kept for the squad pass. Otherwise the byte is 0.
/// - Byte +5 = 0, then for each squad member (`club::SQUAD`, 50 slots) with a player sheet and an id below the staff
///   count, his contract (`exe::contract_manager_get_contract`): with grievances, and a first team status (squad status
///   high nibble 1, 2 or 3) or `player_sheet::WORLD_REPUTATION` above 4750 or `contract::HAPPINESS` above 65, whose
///   contract club (looked up again, in `G_CONTRACT_LOOKUP_RESULT`) is his `staff::CLUB_JOB`: +1 when his contract
///   flags (`exe::staff_contract_get_flags`) are not 4 or his professionalism is below 10.
/// - With a manager (`club::MANAGER`) and a contract: when the manager has been there over 100 days and the player over
///   30 (`exe::date_days_since` of `staff::DATE_JOINED_CLUB`), the losing run is above 1, the byte +4 below −2, the player
///   first team, not favoured by the manager (`exe::staff_is_favoured_by`), loyalty below 18, loyalty − losing run below
///   5 and ambition + losing run above 15, and he has no "wants out" yet: it is set (`exe::staff_contract_apply_event_flags`).
/// - A player with "wants out": with a winning run, it clears (`exe::staff_contract_clear_grievances`) when loyalty +
///   run is above 15, the run above 2, the byte +4 above 0 or `exe::utils_random(loyalty)` above 5; otherwise (and with
///   no winning run) the board confidence drops by 5 (`manager_manager_adjust_board_confidence`).
///
/// Defect of the original: the winning and losing runs are not cleared between clubs: a club without a qualifying entry
/// uses the runs of the last club that had one (0 at the start of the day).
unsafe fn game_weekly_club_unrest() {
    let (mut winning, mut losing) = (0i32, 0i32);
    for i in 0..read_i32(G_CLUB_COUNT).max(0) as usize {
        let c = read_usize(G_CLUB_TABLE) + i * club::SIZE;
        let state = read_usize(G_CLUB_STATE_TABLE) + i * 6;
        if exe::database_is_national_team(c) != 0 {
            continue;
        }
        let nation = read_usize(c + club::NATION);
        if nation == 0 || read_usize(nation + nation::CONTINENT) == 0 {
            continue;
        }
        let division = read_usize(c + club::DIVISION);
        let comp = if division != 0 { comp_object_of_record(division) } else { 0 };
        if comp == 0 && read_i16(c + club::REPUTATION) < 0x1194 {
            continue;
        }
        let mut mood = 0i8;
        let stats = if comp != 0 { read_usize(comp + league::COMP_STATS) } else { 0 };
        let e = if stats != 0 { exe::comp_stats_find_club_entry(stats, c) } else { 0 };
        if e != 0 && read_u8(e + comp_stats_club::MATCHES_PLAYED) > 8 {
            let current = read_i8(e + comp_stats_club::CURRENT_POSITION);
            let last = read_i8(e + comp_stats_club::FINAL_POSITION);
            losing = read_i32(e + comp_stats_club::LOSING_RUN);
            winning = read_i32(e + comp_stats_club::WINNING_RUN);
            let n = read_i16(comp_object_of_record(division) + league::CLUB_COUNT);
            let mut f = if n > 0 { read_f64(board_week_rdata::F64_22) / n as f64 } else { read_f64(rdata::F64_1) };
            let r = read_i16(division + competition::REPUTATION) as i32;
            let rep = read_i16(c + club::REPUTATION) as i32;
            if r >= 10 && rep > r * 500 {
                let x = ((rep - r * 500) + (rep - 5000)) as f64 * read_f64(rdata::F64_0_0002) + read_f64(rdata::F64_1);
                f = game_pow(x * f, read_f64(rdata::F64_1_5));
            }
            mood = ftol_x87((last as i32 - current as i32) as f64 * f) as i8;
            let promotion = || {
                let o = comp_object_of_record(division);
                let m: unsafe extern "thiscall" fn(usize) -> u32 = core::mem::transmute(read_usize(read_usize(o) + league_vtable::HAS_AUTOMATIC_PROMOTION));
                m(o) != 0
            };
            if (current < 3 || (promotion() && current < 5)) && mood < -1 {
                mood = -1; // fz_d_1: top clubs at least -1
            }
        }
        write_i8(state + 4, mood);
        write_u8(state + 5, 0);
        for k in 0..50 {
            let p = read_usize(c + club::SQUAD + k * 4);
            if p == 0 || read_usize(p + staff::PLAYER) == 0 || read_i32(p) >= read_i32(G_STAFF_COUNT) {
                continue;
            }
            let contract = exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), p);
            let first_team = |ct: usize| matches!(read_u8(ct + contract::SQUAD_STATUS) & 0xf0, 0x10 | 0x20 | 0x30);
            if contract != 0 && read_u32(contract + contract::GRIEVANCES) != 0
                && (first_team(contract) || read_i16(read_usize(p + staff::PLAYER) + player_sheet::WORLD_REPUTATION) > 0x128e
                    || read_i8(contract + contract::HAPPINESS) > 0x41)
            {
                let again = exe::contract_manager_get_contract(read_usize(G_CONTRACT_MANAGER), p);
                write_usize(G_CONTRACT_LOOKUP_RESULT, again);
                let contract_club = if again != 0 { read_usize(G_CLUB_TABLE) + read_i32(again + contract::CLUB) as usize * club::SIZE } else { 0 };
                if read_usize(p + staff::CLUB_JOB) == contract_club
                    && (exe::staff_contract_get_flags(contract) != 4 || read_i8(p + staff::PROFESSIONALISM) < 10)
                {
                    write_u8(state + 5, read_u8(state + 5).wrapping_add(1)); // fz_d_1: an unsettled key player
                }
            }
            let manager = read_usize(c + club::MANAGER);
            let own_state = read_usize(G_CLUB_STATE_TABLE) + read_i32(c) as usize * 6;
            if manager != 0 {
                if contract == 0 {
                    continue;
                }
                let since = |s: usize| exe::date_days_since(G_CURRENT_DATE, read_u32(s + staff::DATE_JOINED_CLUB), read_u32(s + staff::DATE_JOINED_CLUB_LEAP_YEAR));
                if since(manager) > 100 && losing > 1 && read_u32(contract + contract::GRIEVANCES) & 0x1000_0000 == 0 && since(p) > 30
                    && read_i8(own_state + 4) < -2 && first_team(contract) && exe::staff_is_favoured_by(p, manager) == 0
                    && read_i8(p + staff::LOYALTY) < 0x12 && read_i8(p + staff::LOYALTY) as i32 - losing < 5
                    && read_i8(p + staff::AMBITION) as i32 + losing > 0xf
                {
                    covered!("fz_d_1 player wants out");
                    exe::staff_contract_apply_event_flags(contract, 0x1000_0000, 0);
                }
            }
            if contract == 0 || read_u32(contract + contract::GRIEVANCES) & 0x1000_0000 == 0 {
                continue;
            }
            let loyalty = read_i8(p + staff::LOYALTY) as i32;
            if winning != 0 && (loyalty + winning > 0xf || winning > 2 || read_i8(own_state + 4) > 0 || exe::utils_random(loyalty) > 5) {
                exe::staff_contract_clear_grievances(contract, 0x1000_0000);
            } else {
                covered!("fz_d_1 board confidence down");
                manager_manager_adjust_board_confidence(read_usize(G_MANAGER_MANAGER), c, -5i32 as u32);
            }
        }
    }
}

/// The FIFA transfer rules (`G_FIFA_TRANSFER_RULES_FEATURE_ENABLED`, not yet `G_FIFA_TRANSFER_RULES_IN_FORCE`): once
/// the game date is after `G_TRANSFER_RULE_CHANGE_DATE` (`exe::date_operator_3e`) they come into force
/// (`G_MAX_CONTRACT_LENGTH_YEARS` = 5, `exe::news_post_transfer_system_change(1)`); exactly 25 days before it
/// (`exe::date_sub_days`, `exe::date_operator_3d_3d`), the warning news (`news_post_transfer_system_change(0)`).
unsafe fn game_day_transfer_rules() {
    if read_u8(G_FIFA_TRANSFER_RULES_FEATURE_ENABLED) == 0 {
        return;
    }
    if read_u8(G_FIFA_TRANSFER_RULES_IN_FORCE) == 0
        && exe::date_operator_3e(G_CURRENT_DATE, read_u32(G_TRANSFER_RULE_CHANGE_DATE), read_u32(G_TRANSFER_RULE_CHANGE_DATE + 4)) != 0
    {
        write_u8(G_FIFA_TRANSFER_RULES_IN_FORCE, 1);
        write_u8(G_MAX_CONTRACT_LENGTH_YEARS, 5);
        exe::news_post_transfer_system_change(1);
        return;
    }
    if read_u8(G_FIFA_TRANSFER_RULES_IN_FORCE) != 0 {
        return;
    }
    let mut before = [0u16; 4];
    let d = exe::date_sub_days(G_TRANSFER_RULE_CHANGE_DATE, before.as_mut_ptr() as usize, 0x19);
    if exe::date_operator_3d_3d(G_CURRENT_DATE, read_u32(d), read_u32(d + 4)) != 0 {
        exe::news_post_transfer_system_change(0);
    }
}

/// The third slice of a day, in the original's order: the notes' reminders, the Monday reputation pass, the weekly
/// club unrest pass, the weather, injuries, discipline, the UEFA seeding, the awards, the competitions' day
/// (`game_update_comps_for_date(1)`), every person's day, the squad morale, the host countries, the season pass, the
/// nation coefficients, the national teams, every 30th day of the year the shortlists' position lists rebuilt (always
/// sorted), the finances, the retirements and the regen queue, the training week, on a regen day the new retirements,
/// the clubs sorted by reputation, the referees freed, the simulated matches, the managers, the stadiums, the AWOL
/// list, the hearings, the fines, the squad relationships, the missed training, the fog of war (with the attribute
/// masking on) and the FIFA transfer rules.
unsafe fn game_day_world_slice() {
    let today = G_CURRENT_DATE;
    notes_post_due_reminders(read_usize(G_NOTES));
    if exe::date_get_weekday(today) as i16 == 1 {
        game_weekly_reputation_by_position();
    }
    if read_i16(today) % 7 == 0 {
        game_weekly_club_unrest();
    }
    update_city_weather(read_usize(G_WEATHER));
    injury_daily_update(read_usize(G_INJURY));
    discipline_daily_update(read_usize(G_DISCIPLINE), today);
    exe::uefaseeding_update_season(read_usize(G_UEFA_SEEDING), 1);
    award_manager_process_date(read_usize(G_AWARD_MANAGER), today);
    game_update_comps_for_date(1);
    game_daily_staff_update();
    game_spread_squad_morale_by_leadership();
    host_country_daily_update(read_usize(G_HOST_COUNTRY), today);
    game_season_update_pass();
    game_update_nation_coefficients();
    national_teams_daily_update(read_usize(G_NATIONAL_TEAMS), today);
    let shortlists = || read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SHORTLIST_MANAGER);
    if read_i16(today) % 30 == 0 {
        build_position_lists(shortlists(), 0);
    }
    sort_position_lists(shortlists());
    finance_daily_update(read_usize(G_FINANCE_TABLE), today);
    let regen = read_usize(G_PLAYER_REGEN);
    process_retirements(regen);
    process_regen_queue(regen);
    advance_week_counter(read_usize(G_TRAINING_MANAGER), today as *const i16);
    if is_player_regen_day(read_u16(today) as u32) as u8 != 0 {
        find_new_retirements(read_usize(G_PLAYER_REGEN));
    }
    exe::database_sort_clubs_by_reputation(0);
    clear_busy_flags(read_usize(G_OFFICIALS_MANAGER));
    simulated_stats_play_daily_matches(read_usize(G_SIMULATED_STATS));
    daily_update(read_usize(G_MANAGER_MANAGER));
    stadium_daily_update(read_usize(G_STADIUM), today);
    awol_daily_update(read_usize(G_AWOL));
    process_hearings(read_usize(G_DISPUTE));
    fine_daily_update(read_usize(G_FINE));
    game_update_squad_relationships();
    game_check_players_missing_training();
    if read_u8(G_ATTRIBUTE_MASKING_ENABLED) != 0 && read_usize(G_FOG_OF_WAR) != 0 {
        fog_of_war_daily_update(read_usize(G_FOG_OF_WAR));
    }
    game_day_transfer_rules();
}

/// The computer clubs' transfer day (first slice, `G_COMPUTER_BIDS_ENABLED`): a start `exe::utils_random(2)`, then each
/// club in reputation order (`G_CLUB_REPUTATION_ORDER`) with a nation: its shortlist record (`shortlist_manager_fields::
/// CLUB_SHORTLISTS`, 9 bytes per club id) counts a day (`club_shortlist::DAYS`, up to 200); the shortlist is redone
/// (`update_club_shortlist`) when no slot has a bid (`exe::shortlist_manager_count_slots_with_bids` with −1) and the
/// record is `club_shortlist::ACTIVE` 2, or else when the days are above 30 + `utils_random(70)` and `utils_random(5)`
/// is 0. Then the club bids (`make_club_bids`): in a nation without a selected league (`nation::LEAGUE_SELECTED` 0)
/// when its reputation is above 6250 or (start + id) % 7 = 0; in a selected one when its division is not the "lower
/// division" key (`KEY_CLUB_COMP_A_LOWER_DIVISION`) or (start + id) % 7 = 0. Then the media's transfer interest and the
/// story log's expiry.
unsafe fn game_day_computer_bids() {
    let shortlists = read_usize(read_usize(G_TRANSFER_MANAGER) + transfer_manager_fields::SHORTLIST_MANAGER);
    let start = exe::utils_random(2);
    let mut i = 0i32;
    while i < read_i32(G_CLUB_COUNT) {
        let id = read_i32(read_usize(G_CLUB_REPUTATION_ORDER) + i as usize * 4);
        i += 1;
        let c = read_usize(G_CLUB_TABLE) + id as usize * club::SIZE;
        if read_usize(c + club::NATION) == 0 {
            continue;
        }
        let record = read_usize(shortlists + shortlist_manager_fields::CLUB_SHORTLISTS) + id as usize * 9;
        if read_u8(record + club_shortlist::DAYS) < 200 {
            write_u8(record + club_shortlist::DAYS, read_u8(record + club_shortlist::DAYS) + 1);
        }
        if exe::shortlist_manager_count_slots_with_bids(shortlists, c, u32::MAX) == 0 && read_u8(record + club_shortlist::ACTIVE) == 2 {
            update_club_shortlist(shortlists, c);
        } else if read_u8(record + club_shortlist::DAYS) as i32 > exe::utils_random(0x46) + 0x1e && exe::utils_random(5) == 0 {
            update_club_shortlist(shortlists, c);
        }
        let turn = (start + id) % 7 == 0;
        let bids = if read_u8(read_usize(c + club::NATION) + nation::LEAGUE_SELECTED) == 0 {
            read_i16(c + club::REPUTATION) > 0x186a || turn
        } else {
            let division = read_usize(c + club::DIVISION);
            (division != 0 && read_i32(division) != read_i32(KEY_CLUB_COMP_A_LOWER_DIVISION)) || turn
        };
        if bids {
            make_club_bids(shortlists, c); // fz_d_1: the club bids today
        }
    }
    process_transfer_interest(read_usize(G_MEDIA));
    expire_story_log(read_usize(G_MEDIA));
}

/// `game_main_day_loop()`: the intro, the front end and then the game, day slice after day slice, for ever.
///
/// The display's idle callback becomes `game_match_day_step_callback`; the Windows messages are pumped; the intro
/// pictures and sounds (`game_intro`); `G_INTRO_SHOWN` = 1 and the front end (`setup_run_front_end`): 0 (no game)
/// frees the game data (`exe::free_game_data(1)`) and returns. Then a local date takes the game date and, after a new
/// game (`G_NEW_GAME_SETUP_DONE_FLAG`), the human managers get their first fixture lists (`game_new_game_fixture_news`).
/// Each slice (`G_CURRENT_DAY_SLICE` 0..2):
///
/// - a new year sets the fixtures' year (`exe::fixture_manager_set_year`);
/// - while the human manager object's `HUMAN_MANAGER_PENDING_SCREENS` is above 0: each screen manager slot with records
///   (`G_SCREEN_MANAGER_SLOT_RECORD_COUNTS`, 16 words) becomes the current slot and opens the manager status screen, then
///   the screen loop (`exe::screenmanager_monitor`);
/// - the slice's match day (`set_up_the_day` on a new 0x38-byte object, `G_MATCH_DAY`; a failed allocation leaves 0 and
///   the calls go on with it), the day's match picked (`pick_day_match`), played (`play_the_day`), every competition's
///   day (`comp_vtable::UPDATE_FOR_DATE` with the date and 0), the staff records' day, the match picked again, the day
///   ended and freed; `G_MATCH_DAY` = 0;
/// - unless this date and slice were already processed (`G_LAST_PROCESSED_DATE` and the phase byte
///   `start_date_fns::G_GAME_PHASE`, the case of a loaded game): every person's age (`staff::AGE` from
///   `exe::database_get_staff_age`), the transfer and contract managers' day, on the third slice the world's day
///   (`game_day_world_slice`), the club records' news, the scouts' day, then the last processed date = the game date
///   and the phase = the slice;
/// - the human managers' turn (`game_run_human_turn` with the local date) as long as it answers 1;
/// - the slice moves on; after the third, slice 0 and the date one day on (`exe::date_add_days`);
/// - on slice 0 with `G_COMPUTER_BIDS_ENABLED`, the computer clubs' transfer day (`game_day_computer_bids`);
/// - the long date text into `BACKGROUND_TEXT` (`exe::date_get_long_date_string` with 2000 and the slice), sent as the
///   network status (`exe::screenmanager_send_network_status_message` with −1, 0, −1), and the Windows messages.
///
/// Not detoured: it runs from the game's start to its end (the exit is elsewhere, through `exit`), so a copy installed
/// by the DLL would hold the whole game inside one detoured call (all of it on the simulation's private stack, with
/// the clock buckets of `simulation.rs` keyed by the DLL's return address) and no comparer can run it twice. The copy is
/// for the standalone exe.
/// Original: `game_main_day_loop` (0x5cccd0, game.cpp, cdecl).
#[allow(dead_code)]
pub(crate) unsafe extern "C" fn game_main_day_loop() {
    let mut next_turn = [0u16; 4];
    exe::date_date_54a110(next_turn.as_mut_ptr() as usize);
    let mut last_year = 0u16;
    write_u32(G_DISPLAY_IDLE_CALLBACK, 0x5d61b0); // game_match_day_step_callback
    exe::pump_messages();
    game_intro();
    write_u32(G_INTRO_SHOWN, 1);
    if setup_run_front_end() == 0 {
        exe::free_game_data(1);
        return;
    }
    let mut scratch = [0u16; 4];
    exe::date_operator_3d(next_turn.as_mut_ptr() as usize, scratch.as_mut_ptr() as usize, G_CURRENT_DATE);
    if read_u32(G_NEW_GAME_SETUP_DONE_FLAG) != 0 {
        game_new_game_fixture_news();
    }
    loop {
        let year = read_u16(G_CURRENT_DATE_YEAR);
        if year != last_year {
            exe::fixture_manager_set_year(read_usize(G_FIXTURE_MANAGER), year as u32);
            last_year = read_u16(G_CURRENT_DATE_YEAR);
        }
        while read_usize(G_HUMAN_MANAGER) != 0 && read_i32(read_usize(G_HUMAN_MANAGER) + HUMAN_MANAGER_PENDING_SCREENS) > 0 {
            for slot in 0..0x10i16 {
                if read_i16(G_SCREEN_MANAGER_SLOT_RECORD_COUNTS + slot as usize * 2) > 0 {
                    write_i16(G_SCREEN_MANAGER_CURRENT_SLOT, slot);
                    exe::setup_open_manager_status_screen();
                }
            }
            exe::screenmanager_monitor(G_SCREEN_MANAGER);
        }
        let day = exe::crt_operator_new(0x38);
        let day = if day != 0 { set_up_the_day(day, G_CURRENT_DATE, read_u8(G_CURRENT_DAY_SLICE) as u32) } else { 0 };
        write_usize(G_MATCH_DAY, day);
        pick_day_match(day);
        play_the_day(read_usize(G_MATCH_DAY));
        let mut k = 0i32;
        while k < read_i32(G_COMP_OBJECT_COUNT) {
            let comp = read_usize(read_usize(G_COMP_OBJECT_TABLE) + k as usize * 4);
            k += 1;
            if comp != 0 {
                let update: unsafe extern "thiscall" fn(usize, usize, u32) -> u32 = core::mem::transmute(read_usize(read_usize(comp) + comp_vtable::UPDATE_FOR_DATE));
                update(comp, G_CURRENT_DATE, 0);
            }
        }
        staff_records_daily_update(read_usize(G_STAFF_RECORDS), G_CURRENT_DATE);
        pick_day_match(read_usize(G_MATCH_DAY));
        let day = read_usize(G_MATCH_DAY);
        if day != 0 {
            end_day(day);
            exe::crt_operator_delete(day);
        }
        let done = read_u16(G_LAST_PROCESSED_DATE + 2) == read_u16(G_CURRENT_DATE_YEAR) && read_u16(G_LAST_PROCESSED_DATE) == read_u16(G_CURRENT_DATE)
            && read_u8(G_CURRENT_DAY_SLICE) == read_u8(start_date_fns::G_GAME_PHASE);
        write_usize(G_MATCH_DAY, 0);
        if !done {
            let mut i = 0i32;
            while i < read_i32(G_STAFF_COUNT) {
                let p = staff_at(i as isize);
                p.set_age(exe::database_get_staff_age(p, G_CURRENT_DATE as *const u16) as i16);
                i += 1;
            }
            transfer_manager_daily_update(read_usize(G_TRANSFER_MANAGER), G_CURRENT_DATE, read_u8(G_CURRENT_DAY_SLICE) as u32);
            contract_manager_daily_update(read_usize(G_CONTRACT_MANAGER), G_CURRENT_DATE, read_u8(G_CURRENT_DAY_SLICE) as u32, 1);
            if read_u8(G_CURRENT_DAY_SLICE) == 2 {
                game_day_world_slice();
            }
            send_record_news(read_usize(G_CLUB_RECORDS));
            scout_manager_daily_update(read_usize(G_SCOUT_MANAGER));
            exe::date_operator_3d(G_LAST_PROCESSED_DATE, scratch.as_mut_ptr() as usize, G_CURRENT_DATE);
            write_u8(start_date_fns::G_GAME_PHASE, read_u8(G_CURRENT_DAY_SLICE));
        }
        while game_run_human_turn(next_turn.as_mut_ptr() as usize) as u8 != 0 {}
        let slice = read_u8(G_CURRENT_DAY_SLICE).wrapping_add(1);
        write_u8(G_CURRENT_DAY_SLICE, slice);
        if slice > 2 {
            write_u8(G_CURRENT_DAY_SLICE, 0);
            let (mut out, mut tmp) = ([0u16; 4], [0u16; 4]);
            let next = exe::date_add_days(G_CURRENT_DATE, out.as_mut_ptr() as usize, 1);
            exe::date_operator_3d(G_CURRENT_DATE, tmp.as_mut_ptr() as usize, next);
        }
        if read_u32(G_COMPUTER_BIDS_ENABLED) != 0 && read_u8(G_CURRENT_DAY_SLICE) == 0 {
            game_day_computer_bids();
        }
        exe::date_get_long_date_string(G_CURRENT_DATE, BACKGROUND_TEXT, 0x7d0, read_u8(G_CURRENT_DAY_SLICE) as u32);
        exe::screenmanager_send_network_status_message(G_SCREEN_MANAGER, BACKGROUND_TEXT, -1, 0, -1);
        exe::pump_messages();
    }
}
