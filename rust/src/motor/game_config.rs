use super::*;

/// `is_font_allowed_for_language(language, name)`: 1 when the allowed fonts table has no entry for the language, or
/// when one of the language's entries names the font `name` (exact text); otherwise 0.
/// Original: `is_font_allowed_for_language` (0x5d8b80, game_config.cpp, cdecl).
pub(crate) unsafe extern "C" fn is_font_allowed_for_language(language: i32, name: u32) -> u32 {
    if !language_has_font_rules(language) {
        return 1;
    }
    let e = |k: u32| allowed_fonts::TABLE + k * allowed_fonts::ENTRY;
    (0..allowed_fonts::COUNT).any(|k| read_i32(e(k)) == language && guio_same_c_string(e(k) + allowed_fonts::NAME, name)) as u32
}

/// `Config::Config(source)`, the copy constructor the Game Settings box uses: keeps `source` at
/// `config_offsets::SOURCE`, copies the options, language, currency and auto save interval, the data folder (0x103
/// bytes, `strncpy`), the save name (`config::SAVE_NAME`, 0xff bytes), the saved flag, the font index and the font name
/// (0xff bytes), each text cut by a terminator at its end. Returns `this`.
/// Original: `Config::Config` (0x5d7ad0, game_config.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn config_construct_copy(this: u32, source: u32) -> u32 {
    use config_offsets as c;
    write_usize(this + c::SOURCE, source);
    write_u32(this + c::OPTIONS, read_u32(source + c::OPTIONS));
    write_u32(this + c::LANGUAGE, read_u32(source + c::LANGUAGE));
    write_u8(this + c::CURRENCY, read_u8(source + c::CURRENCY));
    write_u16(this + c::AUTO_SAVE_DAYS, read_u16(source + c::AUTO_SAVE_DAYS));
    exe::at_9466d0(this + c::DATA_FOLDER, (source + c::DATA_FOLDER) as *const u8, 0x103); // strncpy
    write_u8(this + config_offsets::DATA_FOLDER + 0x103, 0); // the data folder's last byte
    exe::at_9466d0(this + config::SAVE_NAME, (source + config::SAVE_NAME) as *const u8, 0xff);
    write_u8(this + config::SAVE_NAME + 0xff, 0); // the save name's last byte
    write_u32(this + c::SAVED, read_u32(source + c::SAVED));
    write_u32(this + c::FONT_INDEX, read_u32(source + c::FONT_INDEX));
    exe::at_9466d0(this + c::FONT_NAME, (source + c::FONT_NAME) as *const u8, 0xff);
    write_u8(this + config_offsets::FONT_NAME + 0xff, 0); // the font name's last byte
    this
}

/// `Config::set_option(value)`: sets one option bit, clearing the other bits of its group in the option word
/// (`config_option_group`: 1/2/4, 8/0x10 windowed or full screen, 0x20/0x40 backgrounds, 0x80/0x100 sound on or off,
/// 0x200/0x400/0x800, 0x1000/0x2000 auto save, 0x4000/0x8000, 0x10000/0x20000, 0x40000/0x80000/0x100000,
/// 0x200000/0x400000/0x800000, 0x1000000/0x2000000/0x4000000 printing, 0x20000000/0x40000000); the sound group then
/// starts or stops the sound player (`config_switch_sound`). Any other value: the game_config.cpp line 0x255 "Error" box
/// (`show_error_box`) and 0. Returns 1.
/// Original: `Config::set_option` (0x5d7c60, game_config.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn config_set_option(this: u32, value: u32) -> u32 {
    let Some(group) = config_option_group(value) else {
        show_error_box(config_fns::GAME_CONFIG_CPP, 0x255);
        return 0;
    };
    let options = read_u32(this + config_offsets::OPTIONS) & !group | value;
    write_u32(this + config_offsets::OPTIONS, options);
    if group == 0x180 {
        config_switch_sound(this, options, true);
    }
    1
}

/// `Config::set_language(language)`: a language the language library does not have (`exe::langlib_is_language_available`)
/// returns 0. Otherwise the Config takes the language and its default currency (`Config::set_default_currency`); when
/// the current font (`FONT_INDEX`) is not allowed for the language, the first allowed font of the first 20 (−2 when
/// none) becomes the font (`config_switch_font`); then the language's texts are loaded (`LANGLIB_LOAD_LANGUAGE`(language,
/// 1)) and the screen redrawn (`exe::screenmanager_redraw_screen`(1, 1)). Returns 1.
/// Original: `Config::set_language` (0x5d8020, game_config.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn config_set_language(this: u32, language: i32) -> u32 {
    if exe::langlib_is_language_available(language as u32) == 0 {
        return 0;
    }
    write_i32(this + config_offsets::LANGUAGE, language);
    let currency: unsafe extern "thiscall" fn(u32) -> u32 = core::mem::transmute(config_fns::SET_DEFAULT_CURRENCY as usize);
    currency(this);
    let mut name = [0u8; 100];
    config_font_name(read_i32(this + config_offsets::FONT_INDEX), name.as_mut_ptr() as u32, 100);
    if is_font_allowed_for_language(language, name.as_ptr() as u32) == 0 {
        covered!("sx11_3 language changes the font");
        config_switch_font(this, config_first_allowed_font(language));
    }
    let load: unsafe extern "C" fn(i32, u32) = core::mem::transmute(config_fns::LANGLIB_LOAD_LANGUAGE as usize);
    load(read_i32(this + config_offsets::LANGUAGE), 1);
    exe::screenmanager_redraw_screen(G_SCREEN_MANAGER, 1, 1);
    1
}

/// `Config::set_currency(currency)`: a currency 0..25 goes to `CURRENCY` and returns 1; another value shows the
/// game_config.cpp line 0x293 "Error" box and returns 0.
/// Original: `Config::set_currency` (0x5d8270, game_config.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn config_set_currency(this: u32, currency: u32) -> u32 {
    let c = currency as u8 as i8;
    if !(0..0x1a).contains(&c) {
        show_error_box(config_fns::GAME_CONFIG_CPP, 0x293);
        return 0;
    }
    write_u8(this + config_offsets::CURRENCY, c as u8);
    1
}

/// `Config::set_default_currency()`: `CURRENCY` becomes the default currency of the Config's language
/// (`default_currency_of`). Returns 1.
/// Original: `Config::set_default_currency` (0x5d8310, game_config.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn config_set_default_currency(this: u32) -> u32 {
    write_u8(this + config_offsets::CURRENCY, default_currency_of(read_i32(this + config_offsets::LANGUAGE)));
    1
}

/// `Config::set_auto_save_interval(days)`: 7 to 365 days go to `AUTO_SAVE_DAYS` and return 1; another value shows the
/// game_config.cpp line 0x2d5 "Error" box and returns 0.
/// Original: `Config::set_auto_save_interval` (0x5d83e0, game_config.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn config_set_auto_save_interval(this: u32, days: u32) -> u32 {
    let d = days as u16 as i16;
    if !(7..=0x16d).contains(&d) {
        show_error_box(config_fns::GAME_CONFIG_CPP, 0x2d5);
        return 0;
    }
    write_i16(this + config_offsets::AUTO_SAVE_DAYS, d);
    1
}

/// `Config::get_font_index()`: the font index (`FONT_INDEX`).
/// Original: `Config::get_font_index` (0x5d8b40, game_config.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn config_get_font_index(this: u32) -> u32 {
    read_u32(this + config_offsets::FONT_INDEX)
}

/// `Config::set_font(index)`: the font index and its file name (0x100 bytes) in the Config. Returns what the name
/// routine returns.
/// Original: `Config::set_font` (0x5d8b50, game_config.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn config_set_font(this: u32, index: i32) -> u32 {
    write_i32(this + config_offsets::FONT_INDEX, index);
    config_font_name(index, this + config_offsets::FONT_NAME, 0x100)
}

/// Comparer for `config_construct_copy`: side by side over the new object.
pub(crate) unsafe extern "thiscall" fn compare_config_construct_copy(this: u32, source: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_CONFIG_CONSTRUCT_COPY as u32);
    compare_config_side_by_side("Config::Config (copy)", this, &[], || o(this, source), || config_construct_copy(this, source))
}

/// Comparer for `config_set_option`: side by side over the Config, except the sound group (it creates, plays or frees
/// the sound player) and a value that is not an option (the error box), which run only in the original.
pub(crate) unsafe extern "thiscall" fn compare_config_set_option(this: u32, value: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_CONFIG_SET_OPTION as u32);
    match config_option_group(value) {
        Some(g) if g != 0x180 => compare_config_side_by_side(&format!("Config::set_option({:#x})", value), this, &[], || o(this, value), || config_set_option(this, value)),
        _ => o(this, value),
    }
}

/// Comparer for `config_set_language`: it loads the language's texts and redraws the screen, so only the original runs;
/// then the plan: the language, its default currency, and a font allowed for it (or −2).
pub(crate) unsafe extern "thiscall" fn compare_config_set_language(this: u32, language: i32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32, i32) -> u32>(IDX_CONFIG_SET_LANGUAGE as u32)(this, language);
    if r != 0 {
        let mut name = [0u8; 0x100];
        let font = read_i32(this + config_offsets::FONT_INDEX);
        config_font_name(font, name.as_mut_ptr() as u32, 0x100);
        let ok = read_i32(this + config_offsets::LANGUAGE) == language
            && read_u8(this + config_offsets::CURRENCY) == default_currency_of(language)
            && (font == -2 || is_font_allowed_for_language(language, name.as_ptr() as u32) != 0);
        SCOREBOARD.record(ok, || format!("Config::set_language({}): language {}, currency {}, font {}", language,
            read_i32(this + config_offsets::LANGUAGE), read_u8(this + config_offsets::CURRENCY), font));
    }
    r
}

/// Comparer for `config_set_currency`: side by side over the Config; an invalid currency (the error box) only in the
/// original.
pub(crate) unsafe extern "thiscall" fn compare_config_set_currency(this: u32, currency: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_CONFIG_SET_CURRENCY as u32);
    if !(0..0x1a).contains(&(currency as u8 as i8)) {
        return o(this, currency);
    }
    compare_config_side_by_side(&format!("Config::set_currency({})", currency as u8 as i8), this, &[], || o(this, currency), || config_set_currency(this, currency))
}

/// Comparer for `config_set_default_currency`: side by side over the Config.
pub(crate) unsafe extern "thiscall" fn compare_config_set_default_currency(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_CONFIG_SET_DEFAULT_CURRENCY as u32);
    compare_config_side_by_side("Config::set_default_currency", this, &[], || o(this), || config_set_default_currency(this))
}

/// Comparer for `config_set_auto_save_interval`: side by side over the Config; an invalid interval (the error box) only
/// in the original.
pub(crate) unsafe extern "thiscall" fn compare_config_set_auto_save_interval(this: u32, days: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32) -> u32>(IDX_CONFIG_SET_AUTO_SAVE_INTERVAL as u32);
    if !(7..=0x16d).contains(&(days as u16 as i16)) {
        return o(this, days);
    }
    compare_config_side_by_side(&format!("Config::set_auto_save_interval({})", days as u16 as i16), this, &[], || o(this, days), || config_set_auto_save_interval(this, days))
}

/// Comparer for `config_get_font_index`.
pub(crate) unsafe extern "thiscall" fn compare_config_get_font_index(this: u32) -> u32 {
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_CONFIG_GET_FONT_INDEX as u32)(this);
    let n = config_get_font_index(this);
    SCOREBOARD.record(r == n, || format!("Config::get_font_index original={} rust={}", r as i32, n as i32));
    r
}

/// Comparer for `config_set_font`: side by side over the Config (the returned pointer is not compared).
pub(crate) unsafe extern "thiscall" fn compare_config_set_font(this: u32, index: i32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, i32) -> u32>(IDX_CONFIG_SET_FONT as u32);
    let mut kept = 0u32;
    compare_config_side_by_side(&format!("Config::set_font({})", index), this, &[], || { kept = o(this, index); 0u8 }, || { config_set_font(this, index); 0u8 });
    kept
}

/// Comparer for `is_font_allowed_for_language`.
pub(crate) unsafe extern "C" fn compare_is_font_allowed_for_language(language: i32, name: u32) -> u32 {
    let r = original_fn::<unsafe extern "C" fn(i32, u32) -> u32>(IDX_IS_FONT_ALLOWED_FOR_LANGUAGE as u32)(language, name);
    let n = is_font_allowed_for_language(language, name);
    SCOREBOARD.record(r == n, || format!("is_font_allowed_for_language({}, {:?}) original={} rust={}", language,
        (0..100).map(|k| read_u8(name + k)).take_while(|&b| b != 0).map(|b| b as char).collect::<String>(), r, n));
    r
}

/// `Config::Config()`, the live settings at the program start (`game_init_from_command_line`):
///
/// - no source; the default options (`Config::set_defaults`);
/// - the language library from CM3_DATA\language.ldb; failing: the game_config.cpp line 0x83 "Error" box and the fatal
///   exit (−1);
/// - the library's language and its default currency; the allowed fonts table (`config_read_allowed_fonts`) and the
///   language's first allowed font (−2 the default one);
/// - auto save every 30 days, the user folder (`UTILS_GET_USER_FOLDER`) as data folder, no save name, not saved;
/// - game.cfg (`config_read_game_cfg`): read, the Config is saved (`SAVED` = 1); unreadable, the file is deleted;
/// - the command line: "-windowed" sets option 0x10, "-nosound" 0x100 (through `Config::set_option`), "-defaultfont"
///   the font −2;
/// - the display (800 × 600, full screen by option bit 8); failing: the fatal exit (0);
/// - sound on (option 0x80): the sound player (`config_start_sound`, without the intro);
/// - the background system and its pictures off by option bit 0x20.
///
/// Returns `this`.
/// Original: `Config::Config` (0x5d72c0, game_config.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn config_construct(this: u32) -> u32 {
    use config_offsets as c;
    write_usize(this + c::SOURCE, 0);
    let defaults: unsafe extern "thiscall" fn(u32) -> u32 = core::mem::transmute(config_life_fns::SET_DEFAULTS as usize);
    defaults(this);
    let setup: unsafe extern "C" fn(u32, u32) -> u32 = core::mem::transmute(config_life_fns::LANGLIB_SETUP as usize);
    if setup(exe::utils_build_file_path(config_life_fns::TEXT_CM3_DATA, config_life_fns::TEXT_LANGUAGE_LDB), 1) == 0 {
        show_error_box(config_fns::GAME_CONFIG_CPP, 0x83);
        config_fatal_exit(-1);
    }
    write_i32(this + c::LANGUAGE, exe::langlib_get_language());
    config_default_currency_now(this);
    config_read_allowed_fonts();
    write_i32(this + c::FONT_INDEX, config_first_allowed_font(read_i32(this + c::LANGUAGE)));
    write_u16(this + c::AUTO_SAVE_DAYS, 0x1e);
    let folder: unsafe extern "C" fn(u32, u32) -> u32 = core::mem::transmute(config_life_fns::UTILS_GET_USER_FOLDER as usize);
    folder(config_life_fns::TEXT_DEFAULT_FOLDER, this + c::DATA_FOLDER);
    write_u8(this + config::SAVE_NAME, 0);
    write_u32(this + c::SAVED, 0);
    match config_read_game_cfg(this) {
        Some(true) => write_u32(this + c::SAVED, 1),
        Some(false) => {
            covered!("sx11_4 game.cfg deleted");
            exe::crt_remove(exe::utils_build_file_path(config_life_fns::TEXT_CM3_PREFS, config_life_fns::TEXT_GAME_CFG) as *const u8);
        }
        None => {}
    }
    let switch = |text: u32| exe::crt_strstr(config_fns::G_COMMAND_LINE, text) != 0;
    if switch(config_life_fns::TEXT_WINDOWED) {
        exe::config_set_option(this, 0x10);
    }
    if switch(config_life_fns::TEXT_NOSOUND) {
        exe::config_set_option(this, 0x100);
    }
    if switch(config_life_fns::TEXT_DEFAULTFONT) {
        write_i32(this + c::FONT_INDEX, -2);
    }
    if config_open_display(OpenDisplayAt::Construct, read_i32(this + c::FONT_INDEX), read_u32(this + c::OPTIONS) >> 3 & 1) == 0 {
        config_fatal_exit(0);
    }
    if read_u8(this + c::OPTIONS) & 0x80 != 0 {
        config_start_sound(this, false);
    }
    config_call0(config_life_fns::SETUP_BACKGROUND_SYSTEM);
    config_call1(config_life_fns::BACKGROUND_SET_PICTURES_DISABLED, read_u32(this + c::OPTIONS) >> 5 & 1);
    this
}

/// `Config::apply_and_save()`: a working copy copies its fields back to its source (`config_copy_back`) and applies the
/// source (through `Config::apply_and_save`), returning its answer. The live Config applies itself:
///
/// - a language other than the library's: its texts (`LANGLIB_LOAD_LANGUAGE`(language, 1)) and a redraw; other than the
///   database names' (with the nation table loaded): the names (`DATABASE_LOAD_LANGUAGE_NAMES`(language, 0)) and a
///   redraw;
/// - a currency other than the current one: `CASH_SET_CURRENCY`;
/// - the display (`config_apply_display`);
/// - the sound (`config_switch_sound`, without the intro);
/// - the background pictures: bit 0x20 with them on turns them off; otherwise bit 0x40 with them off turns them on;
/// - game.cfg (`config_write_game_cfg`), whose answer it returns.
/// Original: `Config::apply_and_save` (0x5d8480, game_config.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn config_apply_and_save(this: u32) -> u32 {
    use config_offsets as c;
    let source = read_usize(this + c::SOURCE);
    if source != 0 {
        config_copy_back(this, source);
        let apply: unsafe extern "thiscall" fn(u32) -> u32 = core::mem::transmute(config_life_fns::APPLY_AND_SAVE as usize);
        return apply(source);
    }
    let language = read_i32(this + c::LANGUAGE);
    if exe::langlib_get_language() != language {
        let load: unsafe extern "C" fn(i32, u32) = core::mem::transmute(config_fns::LANGLIB_LOAD_LANGUAGE as usize);
        load(language, 1);
        exe::screenmanager_redraw_screen(G_SCREEN_MANAGER, 1, 1);
    }
    let language = read_i32(this + c::LANGUAGE);
    if config_call0(config_life_fns::DATABASE_GET_LANGUAGE) as i32 != language && read_usize(G_NATION_TABLE) != 0 {
        let names: unsafe extern "C" fn(i32, u32) = core::mem::transmute(config_life_fns::DATABASE_LOAD_LANGUAGE_NAMES as usize);
        names(language, 0);
        exe::screenmanager_redraw_screen(G_SCREEN_MANAGER, 1, 1);
    }
    let currency = read_u8(this + c::CURRENCY);
    if config_call0(config_life_fns::CASH_GET_CURRENCY) as u8 != currency {
        config_call1(config_life_fns::CASH_SET_CURRENCY, currency as u32);
    }
    config_apply_display(this);
    config_switch_sound(this, read_u32(this + c::OPTIONS), false);
    if read_u8(this + c::OPTIONS) & 0x20 != 0 && config_call0(config_life_fns::BACKGROUND_PICTURES_DISABLED) == 0 {
        config_call1(config_life_fns::BACKGROUND_SET_PICTURES_DISABLED, 1);
    } else if read_u8(this + c::OPTIONS) & 0x40 != 0 && config_call0(config_life_fns::BACKGROUND_PICTURES_DISABLED) != 0 {
        config_call1(config_life_fns::BACKGROUND_SET_PICTURES_DISABLED, 0);
    }
    config_write_game_cfg(this)
}

/// Comparer for `config_construct`: it opens the display, the sound and the files, so only the original runs; then the
/// plan: no source, the library's language, a currency 0..25, a font −2 or below the font count, and a sound player
/// exactly when the sound option is on.
pub(crate) unsafe extern "thiscall" fn compare_config_construct(this: u32) -> u32 {
    use config_offsets as c;
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_CONFIG_CONSTRUCT as u32)(this);
    let count: unsafe extern "C" fn() -> i32 = core::mem::transmute(config_fns::FONT_GET_COUNT as usize);
    let font = read_i32(this + c::FONT_INDEX);
    let ok = r == this && read_usize(this + c::SOURCE) == 0 && read_i32(this + c::LANGUAGE) == exe::langlib_get_language()
        && (0..0x1a).contains(&(read_u8(this + c::CURRENCY) as i8)) && (font == -2 || font == -1 || (0..count()).contains(&font)) /* -1: no TrueType font (the test game, batch 359) */
        && (read_usize(SOUND_PLAYER) != 0) == (read_u8(this + c::OPTIONS) & 0x80 != 0);
    SCOREBOARD.record(ok, || format!("Config::Config: options {:#x}, language {}, currency {}, font {}, sound player {:#x}",
        read_u32(this + c::OPTIONS), read_i32(this + c::LANGUAGE), read_u8(this + c::CURRENCY), font, read_usize(SOUND_PLAYER)));
    r
}

/// Comparer for `config_apply_and_save`: it changes the display, the sound and the language and writes game.cfg, so
/// only the original runs; then the plan: a copy left its fields in the source; a live Config that answered 1 is saved
/// and game.cfg holds exactly the copy's list of fields (`config_game_cfg_fields`).
pub(crate) unsafe extern "thiscall" fn compare_config_apply_and_save(this: u32) -> u32 {
    use config_offsets as c;
    let source = read_usize(this + c::SOURCE);
    let r = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_CONFIG_APPLY_AND_SAVE as u32)(this);
    if source != 0 {
        let same = |o: u32, n: u32| (0..n).all(|k| read_u8(source + o + k) == read_u8(this + o + k));
        let ok = same(c::OPTIONS, 0xb) && guio_same_c_string(source + c::DATA_FOLDER, this + c::DATA_FOLDER)
            && guio_same_c_string(source + config::SAVE_NAME, this + config::SAVE_NAME) && same(c::FONT_INDEX, 4)
            && guio_same_c_string(source + c::FONT_NAME, this + c::FONT_NAME);
        SCOREBOARD.record(ok, || "Config::apply_and_save (copy): the source does not hold the copy's fields".to_string());
        return r;
    }
    if r == 1 {
        let path = exe::utils_build_file_path(config_life_fns::TEXT_CM3_PREFS, config_life_fns::TEXT_GAME_CFG);
        let path = String::from_utf8_lossy(&c_string_bytes(path)).into_owned();
        let magic = config_life_fns::GAME_CFG_MAGIC;
        let mut plan = Vec::new();
        for (p, n, _) in config_game_cfg_fields(this, &magic as *const u32 as u32) {
            plan.extend((0..n as u32).map(|k| read_u8(p + k)));
        }
        let file = std::fs::read(&path).unwrap_or_default();
        SCOREBOARD.record(file == plan && read_u32(this + c::SAVED) == 1, || format!("Config::apply_and_save: {} has {} bytes, plan {} (first difference at {:?})",
            path, file.len(), plan.len(), file.iter().zip(&plan).position(|(a, b)| a != b)));
    }
    r
}

/// `Config::~Config()`: a copy (with a source) does nothing; the live Config frees the background configuration tables,
/// stops, destroys and frees the sound player, shuts the display down and the language library.
/// Original: `Config::~Config` (0x5d7b70, game_config.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn config_destruct(this: u32) {
    if read_usize(this + config_offsets::SOURCE) != 0 {
        return;
    }
    config_call0(config_life_fns::BACKGROUND_FREE_CONFIG_TABLES);
    if read_usize(SOUND_PLAYER) != 0 {
        exe::soundplayer_stop_all(read_usize(SOUND_PLAYER));
        config_free_sound_player();
        write_usize(SOUND_PLAYER, 0);
    }
    config_call0(config_life_fns::GRAPHICS_SHUTDOWN);
    config_call0(config_life_fns::LANGLIB_SHUTDOWN);
}

/// `Config::set_defaults()`: the option word becomes 0x212552a9, then by the machine (`OS_GET_CPU_SPEED_CLASS` 0 fast
/// .. 2 slow, `OS_GET_TOTAL_PHYSICAL_MEMORY_MB`): option 1 when the speed class is not 2 and the memory is at least 63
/// MB, otherwise 2; speed 0: 0x20000 and 0x40000; otherwise 0x10000 and, speed 2, 0x80000, else 0x40000; then 0x1000000
/// with a printer installed, otherwise 0x2000000 (all through `Config::set_option`). Returns 1.
/// Original: `Config::set_defaults` (0x5d7bc0, game_config.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn config_set_defaults(this: u32) -> u32 {
    let speed = config_call0(config_life_fns::OS_GET_CPU_SPEED_CLASS) as u8;
    let memory = config_call0(config_life_fns::OS_GET_TOTAL_PHYSICAL_MEMORY_MB) as i32;
    write_u32(this + config_offsets::OPTIONS, config_life_fns::DEFAULT_OPTIONS);
    exe::config_set_option(this, if speed != 2 && memory >= 0x3f { 1 } else { 2 });
    if speed == 0 {
        exe::config_set_option(this, 0x20000);
        exe::config_set_option(this, 0x40000);
    } else {
        exe::config_set_option(this, 0x10000);
        exe::config_set_option(this, if speed == 2 { 0x80000 } else { 0x40000 });
    }
    let printer: unsafe extern "thiscall" fn(u32) -> u8 = core::mem::transmute(config_life_fns::PRINTER_IS_INSTALLED as usize);
    exe::config_set_option(this, if printer(config_life_fns::G_PRINTER) != 0 { 0x100_0000 } else { 0x200_0000 });
    1
}

/// Comparer for `config_destruct`: it shuts the display and the language down, so only the original runs; a live Config
/// leaves no sound player.
pub(crate) unsafe extern "thiscall" fn compare_config_destruct(this: u32) {
    let live = read_usize(this + config_offsets::SOURCE) == 0;
    original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_CONFIG_DESTRUCT as u32)(this);
    if live {
        SCOREBOARD.record(read_usize(SOUND_PLAYER) == 0, || format!("Config::~Config: sound player {:#x} left", read_usize(SOUND_PLAYER)));
    }
}

/// Comparer for `config_set_defaults`: side by side over the Config (the options it sets are not the sound's).
pub(crate) unsafe extern "thiscall" fn compare_config_set_defaults(this: u32) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(u32) -> u32>(IDX_CONFIG_SET_DEFAULTS as u32);
    compare_config_side_by_side("Config::set_defaults", this, &[], || o(this), || config_set_defaults(this))
}

/// The font file name of font `index` into `out` (`size` bytes).
pub(crate) unsafe fn config_font_name(index: i32, out: u32, size: u32) -> u32 {
    let f: unsafe extern "C" fn(i32, u32, u32) -> u32 = core::mem::transmute(config_fns::FONT_GET_NAME as usize);
    f(index, out, size)
}

/// Whether the allowed fonts table has an entry for the language.
pub(crate) unsafe fn language_has_font_rules(language: i32) -> bool {
    (0..allowed_fonts::COUNT).any(|k| read_i32(allowed_fonts::TABLE + k * allowed_fonts::ENTRY) == language)
}

/// The first of the first 20 fonts the language allows, −2 (the default font) when the language has no font rules or
/// none of them is allowed. The original repeats this loop inline in `Config::Config` (twice) and `set_language`.
pub(crate) unsafe fn config_first_allowed_font(language: i32) -> i32 {
    if !language_has_font_rules(language) {
        return -2;
    }
    let count: unsafe extern "C" fn() -> i32 = core::mem::transmute(config_fns::FONT_GET_COUNT as usize);
    let n = count().min(20);
    let mut name = [0u8; 100];
    for k in 0..n {
        config_font_name(k, name.as_mut_ptr() as u32, 100);
        if is_font_allowed_for_language(language, name.as_ptr() as u32) != 0 {
            return k;
        }
    }
    -2
}

/// The font that the Config gets when its font is not allowed: index, name (0x100 bytes) and the display's font.
pub(crate) unsafe fn config_switch_font(this: u32, index: i32) {
    write_i32(this + config_offsets::FONT_INDEX, index);
    config_font_name(index, this + config_offsets::FONT_NAME, 0x100);
    let select: unsafe extern "C" fn(i32) = core::mem::transmute(config_fns::FONT_SELECT as usize);
    select(index);
}

/// Destroys and frees the sound player, if there is one, and clears `SOUND_PLAYER`.
pub(crate) unsafe fn config_free_sound_player() {
    let p = read_usize(SOUND_PLAYER);
    if p != 0 {
        let d: unsafe extern "thiscall" fn(u32) = core::mem::transmute(config_fns::SOUND_PLAYER_DESTRUCT as usize);
        d(p);
        exe::crt_operator_delete(p);
        write_usize(SOUND_PLAYER, 0);
    }
}

/// Creates the sound player (`operator new` 0x30, `SoundPlayer::SoundPlayer`, into `SOUND_PLAYER`). With a DirectSound
/// device, `play_intro` plays intro2.wav (CM3_SOUNDS, slot 2); without one, the "Error" box, the option back to 0x100
/// (sound off, through `Config::set_option`) and the player destroyed and freed.
pub(crate) unsafe fn config_start_sound(this: u32, play_intro: bool) {
    let p = exe::crt_operator_new(0x30);
    let p = if p != 0 {
        let c: unsafe extern "thiscall" fn(u32) -> u32 = core::mem::transmute(config_fns::SOUND_PLAYER_CONSTRUCT as usize);
        c(p)
    } else {
        0
    };
    write_usize(SOUND_PLAYER, p);
    if p != 0 && read_usize(p + config_fns::SOUND_PLAYER_DEVICE) != 0 {
        if play_intro {
            covered!("sx11_3 sound on");
            let path = exe::utils_build_file_path(config_fns::TEXT_CM3_SOUNDS, config_fns::TEXT_INTRO2_WAV);
            exe::soundplayer_play_file(read_usize(SOUND_PLAYER), 2, path, 0);
        }
        return;
    }
    exe::gui_show_message_box(config_fns::TEXT_ERROR, config_fns::TEXT_NO_SOUND, 0);
    exe::config_set_option(this, 0x100);
    config_free_sound_player();
}

/// The sound player of the option bits `options` just set: sound on (bit 0x80) without a player starts one
/// (`config_start_sound`); sound off (bit 0x100) with a player stops it (`exe::soundplayer_stop_all`), destroys it and
/// frees it.
pub(crate) unsafe fn config_switch_sound(this: u32, options: u32, play_intro: bool) {
    if options & 0x80 != 0 && read_usize(SOUND_PLAYER) == 0 {
        config_start_sound(this, play_intro);
    } else if options & 0x100 != 0 && read_usize(SOUND_PLAYER) != 0 {
        covered!("sx11_3 sound off");
        exe::soundplayer_stop_all(read_usize(SOUND_PLAYER));
        config_free_sound_player();
        write_usize(SOUND_PLAYER, 0);
    }
}

/// The bit group of option `value` (the bits `config_set_option` clears before setting `value`), None for a value
/// that is not an option.
pub(crate) fn config_option_group(value: u32) -> Option<u32> {
    Some(match value {
        1 | 2 | 4 => 0x7,
        8 | 0x10 => 0x18,
        0x20 | 0x40 => 0x60,
        0x80 | 0x100 => 0x180,
        0x200 | 0x400 | 0x800 => 0xe00,
        0x1000 | 0x2000 => 0x3000,
        0x4000 | 0x8000 => 0xc000,
        0x10000 | 0x20000 => 0x30000,
        0x40000 | 0x80000 | 0x100000 => 0x1c_0000,
        0x200000 | 0x400000 | 0x800000 => 0xe0_0000,
        0x100_0000 | 0x200_0000 | 0x400_0000 => 0x700_0000,
        0x2000_0000 | 0x4000_0000 => 0x6000_0000,
        _ => return None,
    })
}

/// The default currency of a language: 1 → 0x18, 2..5, 7 and 9 → 7, 6 → 6, 8 → 0x10, 10 → 0x15, 11 → 0xf, 12 → 0x19,
/// any other (0 included) → 0.
pub(crate) fn default_currency_of(language: i32) -> u8 {
    match language {
        1 => 0x18,
        2..=5 | 7 | 9 => 7,
        6 => 6,
        8 => 0x10,
        10 => 0x15,
        11 => 0xf,
        12 => 0x19,
        _ => 0,
    }
}

/// Side by side over a Config object (and what `extra` adds), with the routine's name in the message.
pub(crate) unsafe fn compare_config_side_by_side<R: PartialEq + core::fmt::Debug>(name: &str, this: u32, extra: &[(u32, u32)], o: impl FnOnce() -> R, n: impl FnOnce() -> R) -> R {
    let mut regions = vec![(this, config_offsets::SIZE)];
    regions.extend_from_slice(extra);
    let (r, c, equal, mo, mr) = crate::comparison::side_by_side(&regions, o, n);
    SCOREBOARD.record(equal && r == c, || format!("{}: original={:?} rust={:?} differences at {:?}", name, r, c, first_differences(&mo, &mr)));
    r
}

/// A cdecl routine of the exe with no argument.
pub(crate) unsafe fn config_call0(f: u32) -> u32 {
    let g: unsafe extern "C" fn() -> u32 = core::mem::transmute(f as usize);
    g()
}

/// A cdecl routine of the exe with one argument.
pub(crate) unsafe fn config_call1(f: u32, a: u32) -> u32 {
    let g: unsafe extern "C" fn(u32) -> u32 = core::mem::transmute(f as usize);
    g(a)
}

/// `Config::set_default_currency` through the exe (its detour).
pub(crate) unsafe fn config_default_currency_now(this: u32) {
    let f: unsafe extern "thiscall" fn(u32) -> u32 = core::mem::transmute(config_fns::SET_DEFAULT_CURRENCY as usize);
    f(this);
}

/// The `push` immediates of the width and height of each `graphics_init_display` call of game_config.cpp (800 × 600; the
/// 1080 exe patches them to 1920 × 1080): the construction's and the two of `config_apply_and_save`.
pub(crate) const CONSTRUCT_WIDTH_AT: u32 = 0x5d79f3;
pub(crate) const CONSTRUCT_HEIGHT_AT: u32 = 0x5d79ee;
pub(crate) const APPLY_WIDTH_AT: u32 = 0x5d864b;
pub(crate) const APPLY_HEIGHT_AT: u32 = 0x5d8646;
pub(crate) const APPLY_AGAIN_WIDTH_AT: u32 = 0x5d868b;
pub(crate) const APPLY_AGAIN_HEIGHT_AT: u32 = 0x5d8686;

/// Which `graphics_init_display` call of game_config.cpp: the construction's, `config_apply_and_save`'s first or its
/// second (the other mode after a refusal).
#[derive(Clone, Copy)]
pub(crate) enum OpenDisplayAt {
    Construct,
    Apply,
    ApplyAgain,
}

/// Opens the display: the width and height pushed at that call (read from the running exe: 800 × 600, or 1920 × 1080
/// in the 1080 exe), mode 2, the font, full screen or not, the window title.
pub(crate) unsafe fn config_open_display(at: OpenDisplayAt, font: i32, full_screen: u32) -> u32 {
    let f: unsafe extern "C" fn(u32, u32, u32, i32, u32, u32) -> u32 = core::mem::transmute(config_life_fns::GRAPHICS_INIT_DISPLAY as usize);
    let (w, h) = match at {
        OpenDisplayAt::Construct => (exe_immediate(CONSTRUCT_WIDTH_AT as *const i32), exe_immediate(CONSTRUCT_HEIGHT_AT as *const i32)),
        OpenDisplayAt::Apply => (exe_immediate(APPLY_WIDTH_AT as *const i32), exe_immediate(APPLY_HEIGHT_AT as *const i32)),
        OpenDisplayAt::ApplyAgain => (exe_immediate(APPLY_AGAIN_WIDTH_AT as *const i32), exe_immediate(APPLY_AGAIN_HEIGHT_AT as *const i32)),
    };
    f(w as u32, h as u32, 2, font, full_screen, config_life_fns::TEXT_TITLE)
}

/// The fatal exit of game_config.cpp: `game_fatal_cleanup`, the shared empty routine 0x5a8f60 and `exit(code)`.
pub(crate) unsafe fn config_fatal_exit(code: i32) {
    exe::game_fatal_cleanup();
    exe::shared_noop_ret0_5a8f60();
    exe::crt_exit(code);
}

/// The allowed fonts table from allowed_fonts.txt ("r"): every entry unused (language −1), then each line, trimmed
/// (`exe::utils_trim_control_chars`), that reads as "%d, %s" fills the next entry (language and font name), up to 10.
/// The original never closes the file.
pub(crate) unsafe fn config_read_allowed_fonts() {
    for k in 0..allowed_fonts::COUNT {
        write_i32(allowed_fonts::TABLE + k * allowed_fonts::ENTRY, -1);
    }
    let f = exe::crt_fopen(config_life_fns::TEXT_ALLOWED_FONTS_TXT, config_life_fns::TEXT_MODE_R);
    if f == 0 {
        return;
    }
    let sscanf: unsafe extern "C" fn(*const u8, u32, ...) -> i32 = core::mem::transmute(config_life_fns::CRT_SSCANF as usize);
    let (mut line, mut name, mut language) = ([0u8; 100], [0u8; 100], 0i32);
    let mut entry = 0u32;
    while exe::at_94700c(line.as_mut_ptr() as u32, 100, f) != 0 && entry < allowed_fonts::COUNT {
        exe::utils_trim_control_chars(line.as_mut_ptr());
        if sscanf(line.as_ptr(), config_life_fns::TEXT_FONT_LINE, &mut language as *mut i32, name.as_mut_ptr()) == 2 {
            let e = allowed_fonts::TABLE + entry * allowed_fonts::ENTRY;
            write_i32(e, language);
            copy_c_string(e + allowed_fonts::NAME, name.as_ptr() as u32);
            entry += 1;
        }
    }
    // the original leaves the file open (DEFEITOS: a handle lost per program start)
}

/// Reads game.cfg (CM3_PREFS, "rb") into the Config: magic 0x1553117c, options, language (taken, with its texts, the
/// database names and the default currency, when the library has it), currency (taken and made current when 0..25),
/// auto save interval, data folder (read and ignored, as in the portable copy: Lucas, 15/12/2026), font index and font
/// name; a font name that is not the index's own makes the index the language's first allowed font (the name stays).
/// Returns whether everything was read; a short or foreign file is deleted by the caller. None when the file does not
/// open.
pub(crate) unsafe fn config_read_game_cfg(this: u32) -> Option<bool> {
    use config_offsets as c;
    let mut path = [0u8; 0x104];
    copy_c_string(path.as_mut_ptr() as u32, exe::utils_build_file_path(config_life_fns::TEXT_CM3_PREFS, config_life_fns::TEXT_GAME_CFG));
    let f = exe::crt_fopen(path.as_ptr() as u32, config_life_fns::TEXT_MODE_RB);
    if f == 0 {
        return None;
    }
    let read = |p: u32, n: u32| exe::crt_fread(p, n, 1, f) == 1;
    let ok = 'read: {
        let mut magic = 0u32;
        if !read(&mut magic as *mut u32 as u32, 4) || magic != config_life_fns::GAME_CFG_MAGIC {
            break 'read false;
        }
        let mut language = 0i32;
        if !read(this + c::OPTIONS, 4) || !read(&mut language as *mut i32 as u32, 4) {
            break 'read false;
        }
        if exe::langlib_is_language_available(language as u32) != 0 {
            write_i32(this + c::LANGUAGE, language);
            let load: unsafe extern "C" fn(i32, u32) = core::mem::transmute(config_fns::LANGLIB_LOAD_LANGUAGE as usize);
            load(language, 0);
            let names: unsafe extern "C" fn(i32, u32) = core::mem::transmute(config_life_fns::DATABASE_LOAD_LANGUAGE_NAMES as usize);
            names(read_i32(this + c::LANGUAGE), 0);
            config_default_currency_now(this);
        }
        let mut currency = 0u8;
        if !read(&mut currency as *mut u8 as u32, 1) {
            break 'read false;
        }
        if (0..0x1a).contains(&(currency as i8)) {
            write_u8(this + c::CURRENCY, currency);
            config_call1(config_life_fns::CASH_SET_CURRENCY, currency as u32);
        }
        let mut folder = [0u8; 0x104];
        if !read(this + c::AUTO_SAVE_DAYS, 2) || !read(folder.as_mut_ptr() as u32, 0x104) {
            break 'read false;
        }
        // correction decided by Lucas on 15/12/2026 (the Rust version behaves as the portable copy): the saved data folder
        // is read and ignored, so the saves stay in the game's folder; the original took it when it was an existing
        // folder (cm0102-1080 jumps over that test, 0x5d771e)
        let _ = folder;
        if !read(this + c::FONT_INDEX, 4) || !read(this + c::FONT_NAME, 0x100) {
            break 'read false;
        }
        let mut name = [0u8; 0x100];
        config_font_name(read_i32(this + c::FONT_INDEX), name.as_mut_ptr() as u32, 0x100);
        if !guio_same_c_string(this + c::FONT_NAME, name.as_ptr() as u32) {
            covered!("sx11_4 game.cfg font replaced");
            write_i32(this + c::FONT_INDEX, config_first_allowed_font(read_i32(this + c::LANGUAGE)));
        }
        true
    };
    exe::crt_fclose(f);
    Some(ok)
}

/// The fields `Config::apply_and_save` copies from a working copy to its source (the three texts with `strcpy`).
pub(crate) unsafe fn config_copy_back(this: u32, source: u32) {
    use config_offsets as c;
    write_u32(source + c::OPTIONS, read_u32(this + c::OPTIONS));
    write_u32(source + c::LANGUAGE, read_u32(this + c::LANGUAGE));
    write_u8(source + c::CURRENCY, read_u8(this + c::CURRENCY));
    write_u16(source + c::AUTO_SAVE_DAYS, read_u16(this + c::AUTO_SAVE_DAYS));
    copy_c_string(source + c::DATA_FOLDER, this + c::DATA_FOLDER);
    copy_c_string(source + config::SAVE_NAME, this + config::SAVE_NAME);
    write_u32(source + c::SAVED, read_u32(this + c::SAVED));
    write_u32(source + c::FONT_INDEX, read_u32(this + c::FONT_INDEX));
    copy_c_string(source + c::FONT_NAME, this + c::FONT_NAME);
}

/// The display after a settings change: a font other than the display's (`G_FONT_MODE`) or a screen mode other than
/// the option's (bit 8 full screen against `GRAPHICS_IS_FULL_SCREEN`, bit 0x10 windowed) opens it again; failing, the
/// other mode is tried (`Config::set_option` 0x10 or 8); failing again, the game_config.cpp line 0x337 "Error" box and
/// the fatal exit (−1).
pub(crate) unsafe fn config_apply_display(this: u32) {
    use config_offsets as c;
    let font_changed = read_i32(G_FONT_MODE) != read_i32(this + c::FONT_INDEX);
    let mode_changed = (read_u8(this + c::OPTIONS) & 8 != 0 && config_call0(config_life_fns::GRAPHICS_IS_FULL_SCREEN) == 0)
        || (read_u8(this + c::OPTIONS) & 0x10 != 0 && config_call0(config_life_fns::GRAPHICS_IS_FULL_SCREEN) != 0);
    if !font_changed && !mode_changed {
        return;
    }
    let full = read_u32(this + c::OPTIONS) & 8;
    if config_open_display(OpenDisplayAt::Apply, read_i32(this + c::FONT_INDEX), full) != 0 {
        return;
    }
    covered!("sx11_4 display mode refused");
    exe::config_set_option(this, if full != 0 { 0x10 } else { 8 });
    if config_open_display(OpenDisplayAt::ApplyAgain, read_i32(this + c::FONT_INDEX), (full == 0) as u32) == 0 {
        show_error_box(config_fns::GAME_CONFIG_CPP, 0x337);
        config_fatal_exit(-1);
    }
}

/// The fields of game.cfg in the order they are written, each (address, size, the game_config.cpp line of its error
/// box): the magic (at `magic`), options, language, currency, auto save interval, data folder, font index and name.
pub(crate) unsafe fn config_game_cfg_fields(this: u32, magic: u32) -> [(u32, u32, u32); 8] {
    use config_offsets as c;
    [(magic, 4, 0x38c), (this + c::OPTIONS, 4, 0x394), (this + c::LANGUAGE, 4, 0x39c), (this + c::CURRENCY, 1, 0x3a4),
        (this + c::AUTO_SAVE_DAYS, 2, 0x3ac), (this + c::DATA_FOLDER, 0x104, 0x3b4), (this + c::FONT_INDEX, 4, 0x3bc),
        (this + c::FONT_NAME, 0x100, 0x3c4)]
}

/// Writes game.cfg (CM3_PREFS, "wb"): magic, options, language, currency, auto save interval, data folder (0x104), font
/// index and font name (0x100). Not opened: the line 0x384 "Error" box and 0; a short write: the line of that field
/// (0x38c .. 0x3c4) "Error" box, the file closed and 0. Written: `SAVED` = 1 and 1.
pub(crate) unsafe fn config_write_game_cfg(this: u32) -> u32 {
    use config_offsets as c;
    let f = exe::crt_fopen(exe::utils_build_file_path(config_life_fns::TEXT_CM3_PREFS, config_life_fns::TEXT_GAME_CFG), config_life_fns::TEXT_MODE_WB);
    if f == 0 {
        show_error_box(config_fns::GAME_CONFIG_CPP, 0x384);
        return 0;
    }
    let magic = config_life_fns::GAME_CFG_MAGIC;
    for (p, n, line) in config_game_cfg_fields(this, &magic as *const u32 as u32) {
        if exe::crt_fwrite(p, n, 1, f) != 1 {
            show_error_box(config_fns::GAME_CONFIG_CPP, line);
            exe::crt_fclose(f);
            return 0;
        }
    }
    exe::crt_fclose(f);
    write_u32(this + c::SAVED, 1);
    1
}
