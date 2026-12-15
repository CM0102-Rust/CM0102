use super::*;

/// bytes at VA 0x9cf0d8 in cm0102.exe (.data starts 0x987000; the lowest fixed key in chaves_uso.csv is 0x9cf178 (KEY_COLOUR_BLACK), whose initial bytes  (string in .data)
pub(crate) const HOST_COUNTRY_CPP: usize = 0x9cf0d8;
/// bytes at VA 0x9cf10c in cm0102.exe (.data starts 0x987000; the lowest fixed key in chaves_uso.csv is 0x9cf178 (KEY_COLOUR_BLACK), whose initial bytes  (string in .data)
pub(crate) const HOST_COUNTRY_TMP: usize = 0x9cf10c;

/// The reference dates of the host decisions (Date::set `exe::date_set`: day of the month, month from 0, year 1997, no
/// weekday): their day of the year goes into +0x1f of the entries of the following loop.
pub(crate) const HOST_DECISION_DATES: [[u32; 4]; 7] = [
    [0xa, 0x6, 0x7cd, 0xffffffff], // cqo3: 10 July, the World Cup
    [0x14, 0x6, 0x7cd, 0xffffffff],
    [0x14, 0x6, 0x7cd, 0xffffffff],
    [0x14, 0x6, 0x7cd, 0xffffffff],
    [0x14, 0x6, 0x7cd, 0xffffffff],
    [0x14, 0x6, 0x7cd, 0xffffffff],
    [0x14, 0x8, 0x7cd, 0xffffffff],
];

/// The entry loops of a competition: (start in the table, entries, the competition [global], first year, year step,
/// interval `+0x21`).
///
/// In order: the World Cup ([`0x9cf79c`], 1998..2026 every 4), the European Championship ([`0x9cf7a4`], 2000..2028),
/// the African Nations Cup ([`0x9cf7ac`], 2000..2014 every 2), the Olympics ([`0x9cf7a0`], 2000..2028), the Copa
/// América ([`0x9cf7a8`], 1999..2009 every 2), [`0x9cf95c`] (1999..2004, year by year) and the Asian Cup ([`0x9cf790`],
/// 2000..2016) [inference: the names from the community addresses, `docs/ENDERECOS_COMUNIDADE.md`].
pub(crate) const HOST_COUNTRY_LOOPS: [(u16, u8, u32, u16, u16, u8); 7] = [
    (0x0, 8, KEY_CLUB_COMP_FIFA_WORLD_CUP as u32, 1998, 4, 0x20),
    (0x110, 8, KEY_CLUB_COMP_EUROPEAN_FOOTBALL_CHAMPIONSHIP as u32, 2000, 4, 0x20), // cqo3: a Eurocopa
    (0x220, 8, KEY_CLUB_COMP_AFRICAN_CUP_OF_NATIONS as u32, 2000, 2, 0x10), // cqo3: a Copa Africana
    (0x330, 8, KEY_CLUB_COMP_FOOTBALL_TOURNAMENT_OF_THE_OLYMPIC_GAMES as u32, 2000, 4, 0x20),
    (0x462, 6, KEY_CLUB_COMP_COPA_AMERICA as u32, 1999, 2, 0xc), // cqo3: the Copa América
    (0x5fa, 6, KEY_CLUB_COMP_INTER_AMERICAN_CUP as u32, 1999, 1, 0x6), // cqo3: the annual editions
    (0x6c6, 5, KEY_CLUB_COMP_ASIAN_CUP as u32, 2000, 4, 0x14),
];

/// The writes of the default table, in the original routine's order (generated from the disassembly of
/// 0x5f999a..0x5fa640): (offset, type, value).
///
/// Type 0 = dword of the global `valor` (a nation or competition), 1 = dword `valor` (−1 = no host), 2 = byte (the
/// +0x1e of each entry: 0/1 the chosen bid, −1 voting open, −2 closed, −3 the fixed default host), 3 = word 0 (year 0
/// and day 0 of the entries without an edition), 4 = the date `HOST_DECISION_DATES[valor]`, 5 = the loop
/// `HOST_COUNTRY_LOOPS[valor]`.
pub(crate) const HOST_COUNTRY_TABLE: [(u16, u8, u32); 281] = [
    (0x0, 4, 0x0), (0x0, 5, 0x0), (0x6, 0, KEY_NATION_FRANCE as u32), (0xa, 1, 0xffffffff), (0xe, 0, KEY_NATION_SPAIN as u32), (0x12, 1, 0xffffffff),
    (0x16, 0, KEY_NATION_PORTUGAL as u32), (0x1a, 1, 0xffffffff), (0x1e, 2, 0x0), (0x28, 0, KEY_NATION_SOUTH_KOREA as u32), (0x2c, 0, KEY_NATION_JAPAN as u32), (0x30, 0, KEY_NATION_ENGLAND as u32),
    (0x34, 1, 0xffffffff), (0x38, 0, KEY_NATION_ITALY as u32), (0x3c, 1, 0xffffffff), (0x40, 2, 0x0), (0x4a, 0, KEY_NATION_GERMANY as u32), (0x4e, 1, 0xffffffff),
    (0x52, 0, KEY_NATION_ENGLAND as u32), (0x56, 1, 0xffffffff), (0x5a, 0, KEY_NATION_ARGENTINA as u32), (0x5e, 1, 0xffffffff), (0x62, 2, 0x0), (0x6c, 0, KEY_NATION_BRAZIL as u32),
    (0x70, 1, 0xffffffff), (0x74, 0, KEY_NATION_ARGENTINA as u32), (0x78, 1, 0xffffffff), (0x7c, 0, KEY_NATION_SOUTH_AFRICA as u32), (0x80, 1, 0xffffffff), (0x84, 2, 0xfe),
    (0x8e, 0, KEY_NATION_SWEDEN as u32), (0x92, 0, KEY_NATION_NORWAY as u32), (0x96, 0, KEY_NATION_SPAIN as u32), (0x9a, 1, 0xffffffff), (0x9e, 0, KEY_NATION_SWITZERLAND as u32), (0xa2, 1, 0xffffffff),
    (0xa6, 2, 0xfe), (0xb0, 0, KEY_NATION_MEXICO as u32), (0xb4, 1, 0xffffffff), (0xb8, 0, KEY_NATION_URUGUAY as u32), (0xbc, 1, 0xffffffff), (0xc0, 0, KEY_NATION_CANADA as u32),
    (0xc4, 1, 0xffffffff), (0xc8, 2, 0xfe), (0xd2, 0, KEY_NATION_ITALY as u32), (0xd6, 1, 0xffffffff), (0xda, 0, KEY_NATION_GERMANY as u32), (0xde, 1, 0xffffffff),
    (0xe2, 0, KEY_NATION_ENGLAND as u32), (0xe6, 1, 0xffffffff), (0xea, 2, 0xfe), (0xf4, 0, KEY_NATION_BRAZIL as u32), (0xf8, 1, 0xffffffff), (0xfc, 0, KEY_NATION_ARGENTINA as u32),
    (0x100, 1, 0xffffffff), (0x104, 0, KEY_NATION_UNITED_STATES as u32), (0x108, 1, 0xffffffff), (0x10c, 2, 0xfe), (0x0, 4, 0x1), (0x0, 5, 0x1),
    (0x116, 0, KEY_NATION_HOLLAND as u32), (0x11a, 0, KEY_NATION_BELGIUM as u32), (0x11e, 0, KEY_NATION_ITALY as u32), (0x122, 1, 0xffffffff), (0x126, 0, KEY_NATION_NORWAY as u32), (0x12a, 1, 0xffffffff),
    (0x12e, 2, 0x0), (0x138, 0, KEY_NATION_HUNGARY as u32), (0x13c, 0, KEY_NATION_AUSTRIA as u32), (0x140, 0, KEY_NATION_PORTUGAL as u32), (0x144, 1, 0xffffffff), (0x148, 0, KEY_NATION_SPAIN as u32),
    (0x14c, 1, 0xffffffff), (0x150, 2, 0x1), (0x15a, 0, KEY_NATION_SCOTLAND as u32), (0x15e, 0, KEY_NATION_WALES as u32), (0x162, 0, KEY_NATION_SWEDEN as u32), (0x166, 1, 0xffffffff),
    (0x16a, 0, KEY_NATION_SWITZERLAND as u32), (0x16e, 1, 0xffffffff), (0x172, 2, 0xfe), (0x17c, 0, KEY_NATION_FRANCE as u32), (0x180, 1, 0xffffffff), (0x184, 0, KEY_NATION_NORWAY as u32),
    (0x188, 1, 0xffffffff), (0x18c, 0, KEY_NATION_DENMARK as u32), (0x190, 1, 0xffffffff), (0x194, 2, 0xfe), (0x19e, 0, KEY_NATION_REPUBLIC_OF_IRELAND as u32), (0x1a2, 1, 0xffffffff),
    (0x1a6, 0, KEY_NATION_SWITZERLAND as u32), (0x1aa, 1, 0xffffffff), (0x1ae, 0, KEY_NATION_YUGOSLAVIA as u32), (0x1b2, 1, 0xffffffff), (0x1b6, 2, 0xfe), (0x1c0, 0, KEY_NATION_SWITZERLAND as u32),
    (0x1c4, 1, 0xffffffff), (0x1c8, 0, KEY_NATION_BELGIUM as u32), (0x1cc, 1, 0xffffffff), (0x1d0, 0, KEY_NATION_HOLLAND as u32), (0x1d4, 1, 0xffffffff), (0x1d8, 2, 0xfe),
    (0x1e2, 0, KEY_NATION_ITALY as u32), (0x1e6, 1, 0xffffffff), (0x1ea, 0, KEY_NATION_GERMANY as u32), (0x1ee, 1, 0xffffffff), (0x1f2, 0, KEY_NATION_ENGLAND as u32), (0x1f6, 1, 0xffffffff),
    (0x1fa, 2, 0xfe), (0x204, 0, KEY_NATION_GREECE as u32), (0x208, 1, 0xffffffff), (0x20c, 0, KEY_NATION_SPAIN as u32), (0x210, 1, 0xffffffff), (0x214, 0, KEY_NATION_FRANCE as u32),
    (0x218, 1, 0xffffffff), (0x21c, 2, 0xfe), (0x0, 4, 0x2), (0x0, 5, 0x2), (0x226, 0, KEY_NATION_GHANA as u32), (0x22a, 0, KEY_NATION_NIGERIA as u32),
    (0x23e, 2, 0xfd), (0x248, 0, KEY_NATION_EGYPT as u32), (0x24c, 1, 0xffffffff), (0x260, 2, 0xfd), (0x26a, 0, KEY_NATION_SUDAN as u32), (0x26e, 1, 0xffffffff),
    (0x282, 2, 0xfd), (0x28c, 0, KEY_NATION_TUNISIA as u32), (0x290, 1, 0xffffffff), (0x2a4, 2, 0xfd), (0x2ae, 0, KEY_NATION_CAMEROON as u32), (0x2b2, 1, 0xffffffff),
    (0x2c6, 2, 0xfd), (0x2d0, 0, KEY_NATION_NIGERIA as u32), (0x2d4, 1, 0xffffffff), (0x2e8, 2, 0xfd), (0x2f2, 0, KEY_NATION_MOROCCO as u32), (0x2f6, 1, 0xffffffff),
    (0x30a, 2, 0xfd), (0x314, 0, KEY_NATION_ALGERIA as u32), (0x318, 1, 0xffffffff), (0x32c, 2, 0xfd), (0x0, 4, 0x3), (0x0, 5, 0x3),
    (0x336, 0, KEY_NATION_AUSTRALIA as u32), (0x33a, 1, 0xffffffff), (0x34e, 2, 0xfd), (0x358, 0, KEY_NATION_GREECE as u32), (0x35c, 1, 0xffffffff), (0x370, 2, 0xfd),
    (0x37a, 0, KEY_NATION_GERMANY as u32), (0x37e, 1, 0xffffffff), (0x392, 2, 0xfd), (0x39c, 0, KEY_NATION_ITALY as u32), (0x3a0, 1, 0xffffffff), (0x3b4, 2, 0xfd),
    (0x3be, 0, KEY_NATION_JAPAN as u32), (0x3c2, 1, 0xffffffff), (0x3d6, 2, 0xfd), (0x3e0, 0, KEY_NATION_MEXICO as u32), (0x3e4, 1, 0xffffffff), (0x3f8, 2, 0xfd),
    (0x402, 0, KEY_NATION_CANADA as u32), (0x406, 1, 0xffffffff), (0x41a, 2, 0xfd), (0x424, 0, KEY_NATION_SPAIN as u32), (0x428, 1, 0xffffffff), (0x43c, 2, 0xfd),
    (0x440, 0, KEY_CLUB_COMP_WORLD_CLUB_CUP as u32), (0x444, 3, 0x0), (0x45f, 3, 0x0), (0x461, 2, 0x0), (0x446, 0, KEY_NATION_JAPAN as u32), (0x44a, 1, 0xffffffff),
    (0x45e, 2, 0xfd), (0x0, 4, 0x4), (0x0, 5, 0x4), (0x468, 0, KEY_NATION_PARAGUAY as u32), (0x46c, 1, 0xffffffff), (0x480, 2, 0xfd),
    (0x48a, 0, KEY_NATION_COLOMBIA as u32), (0x48e, 1, 0xffffffff), (0x4a2, 2, 0xfd), (0x4ac, 0, KEY_NATION_PERU as u32), (0x4b0, 1, 0xffffffff), (0x4c4, 2, 0xfd),
    (0x4ce, 0, KEY_NATION_VENEZUELA as u32), (0x4d2, 1, 0xffffffff), (0x4e6, 2, 0xfd), (0x4f0, 0, KEY_NATION_ARGENTINA as u32), (0x4f4, 1, 0xffffffff), (0x508, 2, 0xfd),
    (0x512, 0, KEY_NATION_BRAZIL as u32), (0x516, 1, 0xffffffff), (0x52a, 2, 0xfd), (0x52e, 0, KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE as u32), (0x532, 3, 0x0), (0x54d, 3, 0x0),
    (0x54f, 2, 0x0), (0x534, 0, KEY_NATION_SCOTLAND as u32), (0x538, 1, 0xffffffff), (0x54c, 2, 0xfd), (0x550, 0, KEY_CLUB_COMP_UEFA_CUP as u32), (0x554, 3, 0x0),
    (0x56f, 3, 0x0), (0x571, 2, 0x0), (0x556, 0, KEY_NATION_DENMARK as u32), (0x55a, 1, 0xffffffff), (0x56e, 2, 0xfd), (0x572, 0, KEY_CLUB_COMP_EUROPEAN_CUP_WINNERS_CUP as u32),
    (0x576, 3, 0x0), (0x591, 3, 0x0), (0x593, 2, 0x0), (0x578, 0, KEY_NATION_FRANCE as u32), (0x57c, 1, 0xffffffff), (0x590, 2, 0xfd),
    (0x594, 0, KEY_CLUB_COMP_FIFA_CLUB_WORLD_CHAMPIONSHIP as u32), (0x598, 3, 0x0), (0x5b3, 3, 0x0), (0x5b5, 2, 0x0), (0x59a, 0, KEY_NATION_SPAIN as u32), (0x59e, 1, 0xffffffff),
    (0x5b2, 2, 0xfd), (0x5b6, 0, KEY_CLUB_COMP_OCEANIA_CLUB_CHAMPIONSHIP as u32), (0x5ba, 3, 0x0), (0x5d5, 3, 0x0), (0x5d7, 2, 0x0), (0x5bc, 0, KEY_NATION_AUSTRALIA as u32),
    (0x5c0, 1, 0xffffffff), (0x5d4, 2, 0xfd), (0x5d8, 0, KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION as u32), (0x5dc, 3, 0x0), (0x5f7, 3, 0x0), (0x5f9, 2, 0x0),
    (0x5de, 0, KEY_NATION_AUSTRALIA as u32), (0x5e2, 0, KEY_NATION_NEW_ZEALAND as u32), (0x5f6, 2, 0xfd), (0x0, 4, 0x5), (0x0, 5, 0x5), (0x600, 0, KEY_NATION_PARAGUAY as u32),
    (0x604, 1, 0xffffffff), (0x618, 2, 0xfd), (0x622, 0, KEY_NATION_UNITED_STATES as u32), (0x626, 1, 0xffffffff), (0x63a, 2, 0xfd), (0x644, 0, KEY_NATION_ARGENTINA as u32),
    (0x648, 1, 0xffffffff), (0x65c, 2, 0xfd), (0x666, 0, KEY_NATION_MEXICO as u32), (0x66a, 1, 0xffffffff), (0x67e, 2, 0xfd), (0x688, 0, KEY_NATION_URUGUAY as u32),
    (0x68c, 1, 0xffffffff), (0x6a0, 2, 0xfd), (0x6aa, 0, KEY_NATION_BRAZIL as u32), (0x6ae, 1, 0xffffffff), (0x6c2, 2, 0xfd), (0x0, 4, 0x6),
    (0x0, 5, 0x6), (0x6cc, 0, KEY_NATION_LEBANON as u32), (0x6d0, 1, 0xffffffff), (0x6e4, 2, 0xfd), (0x6ee, 0, KEY_NATION_SINGAPORE as u32), (0x6f2, 1, 0xffffffff),
    (0x706, 2, 0xfd), (0x710, 0, KEY_NATION_JAPAN as u32), (0x714, 1, 0xffffffff), (0x728, 2, 0xfd), (0x732, 0, KEY_NATION_CHINA as u32), (0x736, 1, 0xffffffff),
    (0x74a, 2, 0xfd), (0x754, 0, KEY_NATION_SOUTH_KOREA as u32), (0x758, 1, 0xffffffff), (0x76c, 2, 0xfd), (0x770, 0, KEY_CLUB_COMP_CONFEDERATIONS_CUP as u32), (0x774, 3, 0x0),
    (0x78f, 3, 0x0), (0x791, 2, 0x0), (0x776, 0, KEY_NATION_SOUTH_KOREA as u32), (0x77a, 1, 0xffffffff), (0x78e, 2, 0xfd),
];

/// the default host table: 57 entries (World Cup 1998 to 2026 every 4 years, European Championship and Olympics 2000 to
/// 2028, African Cup 2000 to 2014 every 2 years, Copa América 1999 to 2009, Asian Cup 2000 to 2016 and one-off
/// editions), each with up to three bids of two nations, the chosen one (or open/closed voting, or a fixed host) and
/// the decision day (10 July for the World Cup, 20 July or 20 September for the others [inference: the month counts
/// from 0]) plus a random −35 to +34 days
/// Original: `HostCountry::init_default_table` (0x5f9970, host_country.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn init_default_table(this: usize) {
    let mut d = crate::date::Data { day: 40, year: 1972, is_leap_year: 1 };
    for &(off, t, v) in HOST_COUNTRY_TABLE.iter() {
        let e = read_usize(this) + off as usize;
        match t {
            0 => write_u32(e, read_usize(v as usize) as u32),
            1 => write_u32(e, v),
            2 => *(e as *mut u8) = v as u8,
            3 => write_u16(e, v as u16),
            4 => {
                let a = HOST_DECISION_DATES[v as usize];
                exe::date_set((&mut d) as *mut crate::date::Data as usize, a[0], a[1], a[2], (a[3]) as u32 as i32);
            }
            _ => {
                let (ini, n, g, ano, step_towards, intervalo) = HOST_COUNTRY_LOOPS[v as usize];
                let mut e = read_usize(this) + ini as usize;
                let mut y = ano;
                for _ in 0..n {
                    write_u16(e + 4, y);
                    write_u32(e, read_usize(g as usize) as u32);
                    write_u16(e + host_entry::DECISION_DAY, d.day as u16);
                    write_u8(e + host_entry::EDITION_INTERVAL, intervalo);
                    e += 0x22;
                    y = y.wrapping_add(step_towards);
                }
            }
        }
    }
    let n = read_u16(this + 4) as i16;
    let mut k: i16 = 0;
    while k < n {
        let o = (k as i32 * 0x22) as usize;
        let p = read_usize(this) + o + host_entry::DECISION_DAY;
        covered!("cqo_3 day draw");
        let r = exe::utils_random((0x46) as u32 as i32); // cqo3: the random draw of the decision day
        write_u16(p, read_u16(p).wrapping_add((r - 0x23) as u16));
        let e = read_usize(this) + o;
        if read_u8(e + host_entry::CHOSEN_BID) != 0xfd && (read_usize(e + host_entry::CO_HOST + 8) as u32 != u32::MAX || read_usize(e + host_entry::CO_HOST + 0x10) as u32 != u32::MAX) {
            show_error_at(HOST_COUNTRY_CPP, 0x226);
            write_u32(read_usize(this) + o + host_entry::CO_HOST + 8, u32::MAX);
            write_u32(read_usize(this) + o + host_entry::CO_HOST + 0x10, u32::MAX);
        }
        k += 1;
    }
}

/// `HostCountry::post_host_news(list)`: posts the news of changed hosts. Called by the hosts calendar
/// `host_country_daily_update`; SEH frame only for the local news, no destructor.
///
/// For each entry of the list (cursor reset, `llist::CURSOR`; `exe::llist_get_next`), except the chosen bid
/// (`host_entry::CHOSEN_BID`, or the fixed default) of the edition 8 years ahead (`G_CURRENT_DATE_YEAR` + 8), the
/// Olympics (`KEY_CLUB_COMP_FOOTBALL_TOURNAMENT_OF_THE_OLYMPIC_GAMES`) and the 2006 World Cup in Germany
/// (`KEY_CLUB_COMP_FIFA_WORLD_CUP`, 0x7d6, `KEY_NATION_GERMANY`): with voting open (−1), news 4 (the bids: competition,
/// year and the six nations); otherwise news 5 (the chosen bid: competition, year and its two hosts, the first one in
/// the fixed default), built by `exe::new_newsitem`/`exe::newsitem_set_slot` and delivered to the managers of the
/// competition's continent (table `G_CLUB_COMP_TABLE`, 0x6b bytes, `competition::CONTINENT`;
/// `exe::news_send_to_continent_managers`) or to everyone (`exe::news_send_to_all_managers`).
/// Original: `HostCountry::post_host_news` (0x5faec0, host_country.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn post_host_news(_this: usize, list: usize) {
    covered!("cqo_3 hosts news");
    write_u32(list + llist::CURSOR, read_usize(list + 2) as u32);
    let mut it = exe::llist_get_next(list);
    while it != 0 {
        let e = read_usize(it);
        let k = read_i8(e + host_entry::CHOSEN_BID);
        let skip = ((k > 0 || k == -3) && read_u16(G_CURRENT_DATE_YEAR) as u32 == (read_u16(e + 4) as u32).wrapping_sub(8))
            || read_usize(e) == read_usize(KEY_CLUB_COMP_FOOTBALL_TOURNAMENT_OF_THE_OLYMPIC_GAMES)
            || (read_usize(e) == read_usize(KEY_CLUB_COMP_FIFA_WORLD_CUP) && read_u16(e + 4) == 0x7d6 && read_usize(e + 6) == read_usize(KEY_NATION_GERMANY));
        if !skip {
            // the local news (0xe8 bytes, as in the other copies)
            let mut n = [0u8; 0xe8];
            let p = n.as_mut_ptr() as usize;
            if k == -1 {
                exe::new_newsitem(p, 4, 0);
                exe::newsitem_set_slot(p, (0) as u32 as i8, read_usize(read_usize(it)) as u32);
                exe::newsitem_set_slot(p, (1) as u32 as i8, read_u16(read_usize(it) + 4) as u32);
                for (i, off) in [6usize, 0xa, 0xe, 0x12, 0x16, 0x1a].iter().enumerate() {
                    exe::newsitem_set_slot(p, (2 + i as u32) as u32 as i8, read_usize(read_usize(it) + off) as u32);
                }
            } else {
                exe::new_newsitem(p, 5, 0);
                let mut b = read_i8(read_usize(it) + host_entry::CHOSEN_BID);
                if b == -3 {
                    b = 0;
                }
                exe::newsitem_set_slot(p, (0) as u32 as i8, read_usize(read_usize(it)) as u32);
                exe::newsitem_set_slot(p, (1) as u32 as i8, read_u16(read_usize(it) + 4) as u32);
                let o = (b as i32 * 8) as usize;
                exe::newsitem_set_slot(p, (2) as u32 as i8, read_usize(read_usize(it).wrapping_add(o) + 6) as u32);
                exe::newsitem_set_slot(p, (3) as u32 as i8, read_usize(read_usize(it).wrapping_add(o) + host_entry::CO_HOST) as u32);
            }
            let id = read_usize(read_usize(it));
            let c = read_usize(read_usize(G_CLUB_COMP_TABLE).wrapping_add(id.wrapping_mul(0x6b)) + competition::CONTINENT);
            if c != 0 {
                exe::news_send_to_continent_managers(read_usize(G_NEWS), p, c);
            } else {
                exe::news_send_to_all_managers(read_usize(G_NEWS), p);
            }
        }
        it = exe::llist_get_next(list);
    }
}

// simplification: delivers news items (allocates); original only. The copy takes the branch.

/// `HostCountry::load_temp_file`: reads HostCountry.tmp. Called by the constructor 0x5f97c0.
///
/// Reads HostCountry.tmp from the CM3_TEMP folder (`exe::utils_build_file_path`, fopen `exe::crt_fopen` "rb"): the count (word, +4) and the
/// 0x22-byte entries into a new block ([this], `exe::crt_malloc`); if the read fails, the error box (lines 0x448/0x452/0x45c),
/// closes the file (`exe::crt_fclose`) and, if the block exists, frees it (`exe::crt_free`). Returns 1 with everything read, 0 without
/// the file (a new game builds the default table) or on error.
/// Original: `HostCountry::load_temp_file` (0x5fb160, host_country.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn load_temp_file(this: usize) -> u32 {
    let f = exe::crt_fopen(exe::utils_build_file_path(0x987da0, HOST_COUNTRY_TMP), 0x98f928);
    if f == 0 {
        covered!("cqo_3 without the file");
        return 0;
    }
    if exe::crt_fread(this + 4, 2, 1, f) != 1 {
        show_error_at(HOST_COUNTRY_CPP, 0x448);
        exe::crt_fclose(f);
        return 0;
    }
    let n = read_u16(this + 4) as i16 as i32;
    let b = exe::crt_malloc((n * 0x22) as u32);
    write_u32(this, b as u32);
    if b == 0 {
        show_error_at(HOST_COUNTRY_CPP, 0x452);
        exe::crt_fclose(f);
        return 0;
    }
    let n = read_u16(this + 4) as i16 as i32 as u32;
    if exe::crt_fread(b, 0x22, n, f) != read_u16(this + 4) as i16 as i32 as u32 {
        show_error_at(HOST_COUNTRY_CPP, 0x45c);
        exe::crt_fclose(f);
        exe::crt_free(read_usize(this));
        return 0;
    }
    exe::crt_fclose(f);
    1
}

// simplification: opens the file and allocates; original only. The copy takes the branches.

/// Writes the host and second host of entry `e` for bid `k` (the default when `k` < 0); returns how many are valid (≠
/// −1).
///
/// The entries are 0x22-byte records: +0 competition id, +4 year, +6 the default host and the second one (+0xa), +6 + 8
/// × k the bids k = 0..2 (host and second host), +0x1e the chosen one (0..2; −3 the fixed default, −1 voting open, −2
/// voting still closed), +0x1f the day of the year of the decisions, +0x21 the interval in years.
pub(crate) unsafe fn host_pair(e: usize, k: i8, a: *mut u32, b: *mut u32) -> u8 {
    let off = if k >= 0 { k as i32 * 8 } else { 0 } as usize;
    *a = read_u32(e + 6 + off);
    let second = read_u32(e + host_entry::CO_HOST + off);
    *b = second;
    (*a != u32::MAX) as u8 + (second != u32::MAX) as u8
}

/// `HostCountry::find_hosts`: the host (and the second host, for co-hosted editions) of competition `comp` in year
/// `year` (short).
///
/// The first entry of the competition with that year (or year 0) that already has the chosen bid (its two hosts), the
/// fixed default or open voting (the default host), or, with `default`, voting still closed (the default). Writes both
/// and returns how many are valid; with no entry, 0 without writing.
/// Original: `HostCountry::find_hosts` (0x5fa730, host_country.cpp, thiscall, ret 0x14).
pub(crate) unsafe extern "thiscall" fn find_hosts(this: usize, comp: u32, year: u32, a: *mut u32, b: *mut u32, default: u32) -> u32 {
    let n = read_u16(this + 4) as i16;
    let mut e = read_u32(this) as usize;
    let mut i = 0i16;
    while i < n {
        if read_u32(e) == comp {
            let ae = read_u16(e + 4);
            if ae == year as u16 || ae == 0 {
                let k = read_i8(e + host_entry::CHOSEN_BID);
                if k > -1 {
                    return host_pair(e, k, a, b) as u32;
                }
                if k == -3 || k == -1 || default != 0 {
                    covered!("cqj_3 default host");
                    return host_pair(e, -1, a, b) as u32; // cqj3: the default venue
                }
            }
        }
        e += 0x22;
        i += 1;
    }
    // simplification: the original returns al = 0 with the high bytes of eax (the entry pointer); the caller reads al
    0
}

/// `HostCountry::find_next_hosts`: the hosts of the next already decided edition of competition `comp`.
///
/// The first entry of it with the chosen bid (the two hosts) or with the fixed default (the default). Writes both and
/// returns how many are valid; with no entry, 0 without writing.
/// Original: `HostCountry::find_next_hosts` (0x5fa7d0, host_country.cpp, thiscall, ret 0xc).
pub(crate) unsafe extern "thiscall" fn find_next_hosts(this: usize, comp: u32, a: *mut u32, b: *mut u32) -> u32 {
    let n = read_u16(this + 4) as i16;
    let mut e = read_u32(this) as usize;
    let mut i = 0i16;
    while i < n {
        if read_u32(e) == comp {
            let k = read_i8(e + host_entry::CHOSEN_BID);
            if k > -1 {
                return host_pair(e, k, a, b) as u32;
            }
            if k == -3 {
                return host_pair(e, -1, a, b) as u32;
            }
        }
        e += 0x22;
        i += 1;
    }
    // simplification: the original returns al = 0 with the high bytes of eax (the entry pointer); the caller reads al
    0
}

/// Search key compare: year (+4) then day (+0x1f), unsigned.
pub(crate) fn compare_year_day(e: usize, year: u16, day: u16) -> i32 {
    unsafe {
        let ae = read_u16(e + 4);
        if ae != year {
            ae as i32 - year as i32
        } else {
            read_u16(e + host_entry::DECISION_DAY) as i32 - day as i32
        }
    }
}

/// First entry with the key's year and day (bsearch, then back to the first equal), or 0.
pub(crate) unsafe fn first_entry_for_date(start: usize, n: i16, year: u16, day: u16) -> usize {
    let mut key = [0u8; 0x22];
    key[4..6].copy_from_slice(&year.to_le_bytes());
    key[0x1f..0x21].copy_from_slice(&day.to_le_bytes());
    let mut p = exe::crt_bsearch((key.as_ptr()) as usize, start, (n as i32) as u32, 0x22, 0x5fb3f0);
    if p == 0 {
        return 0;
    }
    while p > start && compare_year_day(p - 0x22, year, day) == 0 {
        p -= 0x22;
    }
    p
}

/// the hosting rule: each edition (World Cup, European Championship and the others in the table) has a decision date in
/// the year; 8 years ahead the bidding opens (news with the bids); 5 years ahead the host is drawn among the 3 bids
/// (news); on 1 January past editions jump to the next one (the competition's interval, e.g. 4 years) with the bidding
/// closed; outside 2001, on 1 July, the European finals hosts
/// Original: `HostCountry::daily_update` (0x5fa850, host_country.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn host_country_daily_update(this: usize, today: usize) {
    let data: unsafe extern "thiscall" fn(*mut [u16; 4], u32, u32, u32, u32) -> *const [u16; 4] = core::mem::transmute(FN_DATE_DATE_549F70);
    let n = read_u16(this + 4) as i16;
    let start = read_u32(this) as usize;
    let end = start.wrapping_add((n as i32 * 0x22 - 0x22) as usize);
    let mut list = [0u8; 0x10];
    let l = list.as_mut_ptr() as usize;
    exe::new_llist(l);
    let year = read_u16(today + 2);
    let day = read_u16(today);
    if year != 0x7d1 {
        let mut d = [0u16; 4];
        let r = *data(&mut d, 1, 6, year as u32, u32::MAX);
        if r[1] == year && r[0] == day {
            exe::hostcountry_pick_european_final_hosts(this);
        }
    }
    let mut p = first_entry_for_date(start, n, year.wrapping_add(8), day);
    if p != 0 {
        while p <= end && compare_year_day(p, year.wrapping_add(8), day) == 0 {
            let k = (p + host_entry::CHOSEN_BID) as *mut u8;
            if *k == 0xfe {
                *k = 0xff; // cqj3: voting opens
            }
            if *k == 0xff {
                covered!("cqj_3 voting open");
                exe::llist_add_tail(l, (&p) as *const usize as usize, 4);
            }
            p += 0x22;
        }
    }
    let mut p = first_entry_for_date(start, n, year.wrapping_add(5), day);
    if p != 0 {
        while p <= end && compare_year_day(p, year.wrapping_add(5), day) == 0 {
            exe::llist_add_tail(l, (&p) as *const usize as usize, 4);
            let k = (p + host_entry::CHOSEN_BID) as *mut u8;
            if *k == 0xff || *k == 0xfe {
                covered!("cqj_3 host drawn");
                *k = exe::utils_random(3) as u8; // cqj3: a candidatura vencedora
            }
            p += 0x22;
        }
    }
    if day == 0 {
        let mut i = 0i16;
        while i < read_u16(this + 4) as i16 {
            let e = (read_u32(this) as usize).wrapping_add(i as i32 as usize * 0x22);
            let ae = read_u16(e + 4);
            if ae < year && ae != 0 {
                covered!("cqj_3 next edition");
                write_u16(e + 4, ae.wrapping_add(read_i8(e + host_entry::EDITION_INTERVAL) as i16 as u16)); // cqj3: o intervalo
                if read_u8(e + host_entry::CHOSEN_BID) != 0xfd {
                    write_u8(e + host_entry::CHOSEN_BID, 0xfe);
                }
            }
            i += 1;
        }
        exe::crt_qsort(read_u32(this) as usize, (read_u16(this + 4) as i16 as i32) as u32, 0x22, 0x5fb3f0);
    }
    exe::hostcountry_post_host_news(this, l);
    exe::drop_llist(l);
}

/// writes CM3_TEMP\HostCountry.tmp: the count (+4, u16) and 0x22 bytes per host from [+0], without checking the writes;
/// on open error the "Error" box
/// Original: `HostCountry::save_temp_file` (0x5fb320, host_country.cpp, thiscall).
pub(crate) unsafe extern "thiscall" fn save_temp_file(this: usize) {
    covered!("cpx_6 save host countries");
    let f = open_temp_file_for_write(HOST_COUNTRY_TMP);
    if f == 0 {
        show_error_at(HOST_COUNTRY_CPP, 0x475);
        return;
    }
    crt_fwrite(this + 4, 2, 1, f);
    crt_fwrite(read_usize(this), 0x22, read_i16(this + 4) as i32 as u32, f); // cpx6: os anfitriões
    uefa_seeding_crt_fclose(f);
}

/// Rule: the Oceania Club Championship's host alternates between Australia and New Zealand every edition.
///
/// `HostCountry::alternate_oceania_club_champ_host()` on the host table (`this`: +0 the 0x22-byte entries, +4 their
/// count, a signed word): each entry of the Oceania Club Championship (`host_entry::COMP` equal to
/// [`KEY_CLUB_COMP_OCEANIA_CLUB_CHAMPIONSHIP`]) gets New Zealand ([`KEY_NATION_NEW_ZEALAND`]) as its default host
/// (`host_entry::HOST`) when it was Australia ([`KEY_NATION_AUSTRALIA`]), and Australia otherwise (any other value,
/// −1 too). The keys are read again for each entry, as in the original.
/// Original: `HostCountry::alternate_oceania_club_champ_host` (0x5face0, host_country.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn alternate_oceania_club_champ_host(this: usize) {
    let entries = read_usize(this);
    let count = read_i16(this + 4) as i32;
    for k in 0..count.max(0) as usize {
        let e = entries + k * HOST_ENTRY_SIZE;
        if read_u32(e + host_entry::COMP) == read_u32(KEY_CLUB_COMP_OCEANIA_CLUB_CHAMPIONSHIP) {
            covered!("mwg_11 oceania host alternated");
            let australia = read_u32(KEY_NATION_AUSTRALIA);
            let host = if read_u32(e + host_entry::HOST) == australia { read_u32(KEY_NATION_NEW_ZEALAND) } else { australia }; // mwg11: Australia, then New Zealand
            write_u32(e + host_entry::HOST, host);
        }
    }
}

/// Comparer for `alternate_oceania_club_champ_host`: side by side over the host table's entries.
pub(crate) unsafe extern "thiscall" fn compare_alternate_oceania_club_champ_host(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_ALTERNATE_OCEANIA_CLUB_CHAMP_HOST);
    let count = read_i16(this + 4).max(0) as usize;
    let regions = [(read_usize(this), count * HOST_ENTRY_SIZE)];
    let (_, _, equal, mo, mr) = crate::comparison::side_by_side(&regions, || o(this), || alternate_oceania_club_champ_host(this));
    SCOREBOARD.record(equal, || format!("alternate_oceania_club_champ_host({} entries) original={:x?} rust={:x?}", count, mo, mr));
}

/// The size of a host table entry (`host_entry`).
pub(crate) const HOST_ENTRY_SIZE: usize = 0x22;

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
        show_error_box(HOST_COUNTRY_CPP, 0x50); // host_country.cpp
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
    let (table, n) = (read_usize(this), read_i16(this + 4) as i32);
    let unsorted = if table == 0 { None } else {
        (1..n.max(0) as usize).find(|&k| exe::host_country_compare_entries(table + (k - 1) * HOST_ENTRY_SIZE, table + k * HOST_ENTRY_SIZE) > 0)
    };
    SCOREBOARD.record(r == this && table != 0 && n > 0 && unsorted.is_none(),
        || format!("new_host_country: table {:#x}, {} entries, first out of order {:?}", table, n, unsorted));
    r
}

/// Picks the hosts of the three European club finals: up to 50 European nations (`nation::CONTINENT` equal to
/// [`KEY_CONTINENT_EUROPE`]) with state of development 1, league standard above 7 and a national stadium of more than
/// 40000 seats (`stadium::CAPACITY`), each once; fewer than 3: the box at line 0x3b5 and nothing more. The candidates
/// are shuffled (each position k swapped with a random one, `exe::utils_random`(n)) and the first three go, in table
/// order, as the default host (`host_entry::HOST`) of the entries of the Champions League, the UEFA Cup and the Cup
/// Winners' Cup.
/// Original: `HostCountry::pick_european_final_hosts` (0x5fad20, host_country.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn pick_european_final_hosts(this: usize) {
    let mut candidates = [0usize; 50];
    let mut n = 0i8;
    let europe = read_usize(KEY_CONTINENT_EUROPE);
    let mut i = 0i32;
    while i < read_i32(G_NATION_COUNT) && n < 50 {
        let nation = Nation(read_usize(G_NATION_TABLE) + i as usize * nation::SIZE);
        let continent = nation.continent();
        let stadium = nation.national_stadium();
        if continent != 0 && read_usize(continent) == europe && (nation.state_of_development() as i8) == 1
            && (nation.league_standard() as i8) > 7 && stadium != 0 && read_i32(stadium + stadium::CAPACITY) > 40000 // cx05_18: a big enough stadium
            && !candidates[..n as usize].contains(&nation.addr()) {
            candidates[n as usize] = nation.addr();
            n += 1;
        }
        i += 1;
    }
    if n < 3 {
        return show_error_at(HOST_COUNTRY_CPP, 0x3b5);
    }
    covered!("cx05_18 european finals hosts");
    for k in 0..n as usize {
        let r = exe::utils_random(n as i32) as i8 as isize as usize;
        candidates.swap(k, r);
    }
    let finals = [KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE, KEY_CLUB_COMP_UEFA_CUP, KEY_CLUB_COMP_EUROPEAN_CUP_WINNERS_CUP];
    let mut next = 0usize;
    for e in host_entries(this) {
        if next < 3 && finals.iter().any(|&key| read_u32(e + host_entry::COMP) == read_u32(key)) {
            write_u32(e + host_entry::HOST, read_u32(candidates[next])); // cx05_18: the nation's id as the host
            next += 1;
        }
    }
}

/// Comparer for `pick_european_final_hosts`: it draws at random (the hosts and the generator cannot be compared twice),
/// so only the original runs; then the plan: the three finals' hosts are distinct European nations.
pub(crate) unsafe extern "thiscall" fn compare_pick_european_final_hosts(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_PICK_EUROPEAN_FINAL_HOSTS);
    o(this);
    let finals = [KEY_CLUB_COMP_UEFA_EUROPEAN_CHAMPIONS_LEAGUE, KEY_CLUB_COMP_UEFA_CUP, KEY_CLUB_COMP_EUROPEAN_CUP_WINNERS_CUP];
    let hosts: Vec<u32> = host_entries(this).filter(|&e| finals.iter().any(|&key| read_u32(e + host_entry::COMP) == read_u32(key))).take(3).map(|e| read_u32(e + host_entry::HOST)).collect();
    let europe = read_usize(KEY_CONTINENT_EUROPE);
    let european = hosts.iter().all(|&h| {
        let c = Nation(read_usize(G_NATION_TABLE) + h as usize * nation::SIZE).continent();
        c != 0 && read_usize(c) == europe
    });
    let distinct = hosts.len() < 2 || (hosts[0] != hosts[1] && hosts.get(2).map_or(true, |&h| h != hosts[0] && h != hosts[1]));
    SCOREBOARD.record(european && distinct, || format!("pick_european_final_hosts({:#x}): hosts {:?}", this, hosts));
}

/// The order of the host table (qsort and bsearch): by year (`host_entry::YEAR`, unsigned word), then by decision day
/// (`host_entry::DECISION_DAY`, unsigned word); the difference.
/// Original: `host_country_compare_entries` (0x5fb3f0, host_country.cpp, cdecl).
pub(crate) unsafe extern "C" fn host_country_compare_entries(a: usize, b: usize) -> i32 {
    let (ya, yb) = (read_u16(a + host_entry::YEAR), read_u16(b + host_entry::YEAR));
    if ya != yb {
        return ya as i32 - yb as i32; // cx05_18: the year first
    }
    read_u16(a + host_entry::DECISION_DAY) as i32 - read_u16(b + host_entry::DECISION_DAY) as i32
}

/// Comparer for `host_country_compare_entries`: both run (pure) and return the same.
pub(crate) unsafe extern "C" fn compare_host_country_compare_entries(a: usize, b: usize) -> i32 {
    let r = original_fn::<unsafe extern "C" fn(usize, usize) -> i32>(IDX_HOST_COUNTRY_COMPARE_ENTRIES)(a, b);
    let n = host_country_compare_entries(a, b);
    SCOREBOARD.record(r == n, || format!("host_country_compare_entries({:#x}, {:#x}) original={} rust={}", a, b, r, n));
    r
}

/// The entries of the host table (`this`: +0 the entries of `HOST_ENTRY_SIZE`, +4 their count, a signed word).
pub(crate) unsafe fn host_entries(this: usize) -> impl Iterator<Item = usize> {
    let (entries, count) = (read_usize(this), read_i16(this + 4).max(0) as usize);
    (0..count).map(move |k| entries + k * HOST_ENTRY_SIZE)
}

/// Draws again the hosts of the yearly world competitions: up to 20 nations of league standard 13 or more that are
/// not England, not Spain and not of Oceania (`nation::CONTINENT` the record of [`KEY_CONTINENT_OCEANIA`]); none: the
/// box at line 0x34f and nothing more. Then each entry of the host table: the Club World Championship and the
/// Confederations Cup get a random candidate as their default host (`host_entry::HOST`, the nation's id); the World
/// Cup Oceania section swaps its host between Australia and New Zealand (Australia becomes New Zealand, anything else
/// Australia).
/// Original: `HostCountry::redraw_world_club_and_confed_hosts` (0x5fab70, host_country.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn redraw_world_club_and_confed_hosts(this: usize) {
    let mut candidates = [0usize; 20];
    let mut n = 0i8;
    let oceania = read_usize(G_CONTINENT_TABLE).wrapping_add(read_usize(KEY_CONTINENT_OCEANIA).wrapping_mul(0xc6));
    let mut i = 0i32;
    while i < read_i32(G_NATION_COUNT) && n < 0x14 {
        let nation = Nation(read_usize(G_NATION_TABLE) + i as usize * nation::SIZE);
        let id = read_u32(nation.addr());
        if (nation.league_standard() as i8) >= 0xd // cx05_19: the strong leagues
            && id != read_u32(KEY_NATION_ENGLAND) && id != read_u32(KEY_NATION_SPAIN) && nation.continent() != oceania {
            candidates[n as usize] = nation.addr();
            n += 1;
        }
        i += 1;
    }
    if n < 1 {
        return show_error_at(0x9cf0d8, 0x34f);
    }
    covered!("cx05_19 world hosts redrawn");
    let (entries, count) = (read_usize(this), read_i16(this + 4) as i32);
    let mut k = 0i32;
    while k < count {
        let e = entries + k as usize * HOST_ENTRY_SIZE;
        let comp = read_u32(e + host_entry::COMP);
        if comp == read_u32(KEY_CLUB_COMP_FIFA_CLUB_WORLD_CHAMPIONSHIP) || comp == read_u32(KEY_CLUB_COMP_CONFEDERATIONS_CUP) {
            let r = exe::utils_random(n as i32) as usize;
            write_u32(e + host_entry::HOST, read_u32(candidates[r])); // cx05_19: a random strong nation
        } else if comp == read_u32(KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION) {
            let australia = read_u32(KEY_NATION_AUSTRALIA);
            let host = if read_u32(e + host_entry::HOST) == australia { read_u32(KEY_NATION_NEW_ZEALAND) } else { australia };
            write_u32(e + host_entry::HOST, host);
        }
        k += 1;
    }
}

/// Comparer for `redraw_world_club_and_confed_hosts`: it draws at random, so only the original runs; then the plan:
/// the Oceania section's host is Australia or New Zealand.
pub(crate) unsafe extern "thiscall" fn compare_redraw_world_club_and_confed_hosts(this: usize) {
    let o = original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_REDRAW_WORLD_CLUB_AND_CONFED_HOSTS);
    o(this);
    let (entries, count) = (read_usize(this), read_i16(this + 4).max(0) as usize);
    let section = read_u32(KEY_CLUB_COMP_WORLD_CUP_OCEANIA_QUALIFYING_SECTION);
    let pair = [read_u32(KEY_NATION_AUSTRALIA), read_u32(KEY_NATION_NEW_ZEALAND)];
    let ok = (0..count).map(|k| entries + k * HOST_ENTRY_SIZE).filter(|&e| read_u32(e + host_entry::COMP) == section).all(|e| pair.contains(&read_u32(e + host_entry::HOST)));
    SCOREBOARD.record(ok, || format!("redraw_world_club_and_confed_hosts({:#x}): the Oceania section host is not Australia or New Zealand", this));
}
