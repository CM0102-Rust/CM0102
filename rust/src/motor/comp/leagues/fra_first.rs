use super::*;

/// Allocates a marker competition (0xa3 bytes, Comp::Comp, vtable, +0x42 = 1, id record of global g at +4, +0x50 =
/// 0xff); 0 without memory.
pub(crate) unsafe fn new_marker_comp(vtabela: usize, g: usize) -> usize {
    let c = League(exe::crt_operator_new(0xa3));
    if c.is_null() {
        return 0;
    }
    exe::new_comp(c);
    write_usize(c.addr(), vtabela);
    c.set_club_sides(1);
    write_usize(c.addr() + 4, comp_record_of_key(g));
    c.set_discipline_rule(0xff);
    c.addr()
}

/// Builds the French first division: discipline `discipline_rule::FRANCE`; two placeholder competitions (the CFA and
/// the lower division) with no matches of their own; in a new career, clubs of the CFA and of the lower division move
/// to the generic division; then the rules, the table, the fixtures, the order, the statistics and the predicted
/// positions; at last it builds the CFA (4 groups of 18) and the lower division (2 groups of 20), which leave their
/// matches in the calendar, and frees both objects. Returns this.
///
/// Convention: thiscall, ret 8, `fra_first.cpp`, 988 bytes, SEH frame only for the operator new calls.
/// `FraFirst::FraFirst(year, record)`: the base (League::League `exe::new_league`: mov ecx -> thiscall, ret 0), the
/// vtable `0x96aa24`, the year (`.set_year()`, word), the record (`league::COMPETITION`) and discipline
/// `discipline_rule::FRANCE` (`.set_discipline_rule()`); at `fra_first::CFA_MARKER` and `fra_first::LOWER_MARKER` the
/// placeholder competitions of the CFA (vtable `0x96a994`, id `KEY_CLUB_COMP_FRENCH_CFA`) and of the lower division
/// (`0x96a904`, id `KEY_CLUB_COMP_FRENCH_LOWER_DIVISION`).
///
/// It tries to load from the temporary file (League::load_from_temp_file `exe::league_load_from_temp_file`: push 1; mov
/// ecx -> thiscall, ret 4): if loaded, done. Otherwise, the new league: each club (the first `G_CLUB_COUNT` − 2 ×
/// `G_NATION_COUNT` of `G_CLUB_TABLE`, `club::SIZE` bytes; the count recomputed on every pass) whose competition
/// (`club::DIVISION`) is the CFA moves to the generic division (record with id `KEY_CLUB_COMP_A_LOWER_DIVISION`) with
/// the CFA as reserve competition (`+0x60`) [inference: the B sides of the professional clubs]; a lower-division club
/// moves to the generic division with no reserve (`+0x60` = 0).
///
/// Then stage `stage_index::MAIN` (`.set_stage_index()`), current stage −1 (`.set_current_stage()`), no stages
/// (`.set_stage_count()`, `.set_stages()`); the rules (`exe::frafirst_set_up_rules`), the table
/// (`exe::frafirst_create_table`), the fixtures (League::create_fixtures `exe::league_create_fixtures`), the order
/// (League::sort_table `exe::league_sort_table`: push 0 -> thiscall, ret 4), the statistics (operator new of `0x5ce`
/// and Comp_Stats::Comp_Stats `exe::new_comp_stats`: push league; mov ecx, new -> thiscall, ret 4) at
/// `.set_comp_stats()` and the predicted positions (`exe::league_set_predicted_positions`: mov ecx -> thiscall, ret 0);
/// each step that fails shows the box of its line (`0x65`, `0x6c`, `0x73`, `0x7c`, `0x83`) and ends.
///
/// Finally, the two background leagues: the CFA (operator new of `0xee`; FraCfa::FraCfa `exe::new_fracfa`: push year;
/// mov ecx -> thiscall, ret 4) and the lower division (`exe::new_fralower`, the same), which leave their matches in the
/// game calendar, and are destroyed (virtual 0 with 1: push 1; mov ecx -> thiscall, ret 4).
/// Original: `FraFirst::FraFirst` (0x5bb160, fra_first.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn construct_fra_first(this: usize, year: u32, record: usize) -> usize {
    let this = League(this);
    exe::new_league(this);
    write_usize(this.addr(), 0x96aa24);
    this.set_year((year as u16) as i16);
    write_usize(this.addr() + league::COMPETITION, record);
    this.set_discipline_rule(discipline_rule::FRANCE); // cqq6: the discipline of the French first division
    let m = new_marker_comp(0x96a994, KEY_CLUB_COMP_FRENCH_CFA);
    write_usize(this.addr() + fra_first::CFA_MARKER, m);
    let m = new_marker_comp(0x96a904, KEY_CLUB_COMP_FRENCH_LOWER_DIVISION);
    write_usize(this.addr() + fra_first::LOWER_MARKER, m);
    if exe::league_load_from_temp_file(this, 1) != 0 {
        return this.addr();
    }
    covered!("cqq_6 new french first division");
    let n = || (read_usize(G_CLUB_COUNT) as i32).wrapping_sub((read_usize(G_NATION_COUNT) as i32).wrapping_mul(2));
    if n() > 0 {
        let mut p = read_usize(G_CLUB_TABLE) + club::DIVISION;
        let mut i: i32 = 0;
        loop {
            let comp = read_usize(p);
            if comp != 0 {
                if read_usize(comp) == read_usize(KEY_CLUB_COMP_FRENCH_CFA) {
                    write_usize(p + 9, comp); // cqq6: the CFA becomes the reserve competition
                    write_usize(p, comp_record_of_key(KEY_CLUB_COMP_A_LOWER_DIVISION));
                } else if read_usize(comp) == read_usize(KEY_CLUB_COMP_FRENCH_LOWER_DIVISION) {
                    write_usize(p + 9, 0); // cqq6: the lower division is left without reserves
                    write_usize(p, comp_record_of_key(KEY_CLUB_COMP_A_LOWER_DIVISION));
                }
            }
            i += 1;
            p += club::SIZE;
            if i >= n() {
                break;
            }
        }
    }
    this.set_stage_index(stage_index::MAIN);
    this.set_current_stage(0xffff_ffff);
    this.set_stage_count(0);
    this.set_stages(0);
    if exe::frafirst_set_up_rules(this) == 0 {
        show_error_at(0x9ccb5c, 0x65);
        return this.addr();
    }
    if exe::frafirst_create_table(this) == 0 {
        show_error_at(0x9ccb5c, 0x6c);
        return this.addr();
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(0x9ccb5c, 0x73);
        return this.addr();
    }
    if exe::league_sort_table(this, (0) as u32 as usize) == 0 {
        show_error_at(0x9ccb5c, 0x7c);
        return this.addr();
    }
    let e = exe::crt_operator_new(0x5ce);
    let s = if e != 0 { exe::new_comp_stats(e, this) } else { 0 };
    this.set_comp_stats(s);
    if s == 0 {
        show_error_at(0x9ccb5c, 0x83);
        return this.addr();
    }
    exe::league_set_predicted_positions(this);
    let year = (this.year() as u16) as u32;
    let a = exe::crt_operator_new(0xee);
    let ligas_cfa = if a != 0 { exe::new_fracfa(a, year) } else { 0 };
    let b = exe::crt_operator_new(0xee);
    let ligas_baixo = if b != 0 { exe::new_fralower(b, year) } else { 0 };
    for l in [ligas_cfa, ligas_baixo] {
        if l != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(l)));
            destroy(l, 1);
        }
    }
    this.addr()
}

/// Shared body of the two set_up_fixed_fixtures (thiscall, ret 0, SEH frame only for the vector constructor): allocates
/// the fixed fixtures vector at +0xea, sets each fixture from the table by club names and drops the vector if any club
/// was not found.
///
/// The fixed fixtures vector (operator new `exe::crt_operator_new` of n × 16 + 4: push; add esp, 4 -> cdecl; the count n in the first
/// dword and each fixture through the constructor 0x645800, with the destructor 0x5a53c0 for the exception: `eh vector
/// constructor iterator` `exe::crt_vector_constructor_iterator`, push 0x5a53c0; push 0x645800; push n; push 0x10; push vector -> stdcall, ret 0x14)
/// goes at +0xea; when out of memory, the error box for line `linha` of source file `arquivo` and the end.
///
/// Then each fixture of `tabela`, in order, in its place in the vector (fixed_fixture_set_by_club_names `exe::fixed_fixture_set_by_club_names`: push
/// the 6th (away, via the map); push the 5th (home); push year; push month (0 = January); push day; push league; mov
/// ecx, [+0xea] + 16 × k -> thiscall, ret 0x18: the date and the clubs found by name, −1 at +8/+0xc if not found).
///
/// Finally, if any of the n fixtures was left with a club not found (+8 or +0xc = −1), the vector is destroyed (`eh
/// vector destructor iterator` `exe::crt_vector_destructor_iterator`: push 0x5a53c0; push count; push 0x10; push vector -> stdcall, ret 0x10;
/// operator delete `exe::crt_operator_delete` of the block: push; add esp, 4 -> cdecl) and +0xea = 0: the league goes back to the
/// randomly drawn calendar.
pub(crate) unsafe fn set_up_fixed_fixtures_body(this: League, table: &[(u8, u8, u16, u32, u32)], file: usize, row: u32) {
    let n = league_match_count(this);
    let block = exe::crt_operator_new((n as u32).wrapping_mul(16).wrapping_add(4));
    let array = if block != 0 {
        write_usize(block, n as usize);
        exe::crt_vector_constructor_iterator(block + 4, 0x10, n as u32, 0x645800, 0x5a53c0);
        block + 4
    } else {
        0
    };
    this.set_fixed_fixtures(array);
    if array == 0 {
        show_error_at(file, row);
        return;
    }
    for (k, &(day, mes, year, home, away)) in table.iter().enumerate() {
        exe::fixed_fixture_set_by_club_names(this.fixed_fixtures() + k * 0x10, this, day as u32, mes as u32, year as u32, home, away); // cqn6: each fixed match
    }
    covered!("cqn_6 fixed calendar");
    let n = league_match_count(this);
    if n <= 0 {
        return;
    }
    let v = this.fixed_fixtures();
    for i in 0..n as usize {
        let f = v + i * 0x10;
        if read_usize(f + 8) == 0xffff_ffff || read_usize(f + fixed_fixture::AWAY_CLUB_ID) == 0xffff_ffff { // cqn6: a club not found drops the list
            if v != 0 {
                exe::crt_vector_destructor_iterator(v, 0x10, read_usize(v - 4) as u32, 0x5a53c0);
                exe::crt_operator_delete(v - 4);
            }
            this.set_fixed_fixtures(0);
            return;
        }
    }
}

/// Comparer: runs only the original and checks +0xea is either 0 or n fixtures with both clubs found.
pub(crate) unsafe fn fra_first_compare_fixed_fixtures(name: &str, this: League, original: impl FnOnce()) {
    original();
    let v = this.fixed_fixtures();
    let n = league_match_count(this);
    let ok = v == 0 || (read_usize(v - 4) as i32 == n && (0..n.max(0) as usize).all(|i| read_usize(v + i * 0x10 + 8) != 0xffff_ffff && read_usize(v + i * 0x10 + fixed_fixture::AWAY_CLUB_ID) != 0xffff_ffff));
    SCOREBOARD.record(ok, || format!("{}({:#x}): a list of the games fixed (+0xea = {:#x}) away of the expected", name, this.addr(), v));
}

/// the add_result stub of competitions that play no matches: returns 1
/// Original: `stub_return_one_ret8` (0x5bb540, fra_first.cpp, thiscall, ret 8).
pub(crate) unsafe extern "thiscall" fn stub_return_one_ret8(_this: usize, _a: u32, _b: u32) -> u32 {
    1 // cqn6: the stub returns 1
}

/// the default of competition slot 25 and ruling body slot 6: returns 1
/// Original: `stub_return_one_ret4` (0x5bb550, fra_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn stub_return_one_ret4(_this: usize, _a: u32) -> u32 {
    1
}

/// The fixed matches (day, month with 0 = January, year, the 5th argument (home, by the map), the 6th (away)), with the
/// names in the exe's `.rdata`.
///
/// In the original routine's order (extracted from the disassembly and checked: the vector positions go in steps of
/// 16).
pub(crate) const C1A_FIXTURES: [(u8, u8, u16, u32, u32); 306] = [
    (2, 8, 2001, 0x9ea540, 0x9ea54c), // Albinoleffe × Carrarese
    (2, 8, 2001, 0x9ea530, 0x9ea538), // Alzano × Arezzo
    (2, 8, 2001, 0x9ea520, 0x9ea528), // Cesena × Livorno
    (2, 8, 2001, 0x9ea50c, 0x9ea518), // Lumezzane × Lecco
    (2, 8, 2001, 0x9ea4fc, 0x9ea504), // Pisa × Treviso
    (2, 8, 2001, 0x9ea4e4, 0x9ea4f0), // Reggiana × Triestina
    (2, 8, 2001, 0x9ea4d4, 0x9ea4dc), // Spal × Padova
    (2, 8, 2001, 0x9ea4c4, 0x9ea4cc), // Spezia × Monza
    (2, 8, 2001, 0x9ea4b0, 0x9ea4b8), // Varese × Lucchese
    (9, 8, 2001, 0x9ea538, 0x9ea4fc), // Arezzo × Pisa
    (9, 8, 2001, 0x9ea54c, 0x9ea4d4), // Carrarese × Spal
    (9, 8, 2001, 0x9ea518, 0x9ea540), // Lecco × Albinoleffe
    (9, 8, 2001, 0x9ea528, 0x9ea4b0), // Livorno × Varese
    (9, 8, 2001, 0x9ea4b8, 0x9ea50c), // Lucchese × Lumezzane
    (9, 8, 2001, 0x9ea4cc, 0x9ea520), // Monza × Cesena
    (9, 8, 2001, 0x9ea4dc, 0x9ea4e4), // Padova × Reggiana
    (9, 8, 2001, 0x9ea504, 0x9ea4c4), // Treviso × Spezia
    (9, 8, 2001, 0x9ea4f0, 0x9ea530), // Triestina × Alzano
    (16, 8, 2001, 0x9ea540, 0x9ea4f0), // Albinoleffe × Triestina
    (16, 8, 2001, 0x9ea530, 0x9ea4c4), // Alzano × Spezia
    (16, 8, 2001, 0x9ea538, 0x9ea528), // Arezzo × Livorno
    (16, 8, 2001, 0x9ea54c, 0x9ea4dc), // Carrarese × Padova
    (16, 8, 2001, 0x9ea520, 0x9ea4e4), // Cesena × Reggiana
    (16, 8, 2001, 0x9ea50c, 0x9ea4cc), // Lumezzane × Monza
    (16, 8, 2001, 0x9ea4fc, 0x9ea4b8), // Pisa × Lucchese
    (16, 8, 2001, 0x9ea4d4, 0x9ea518), // Spal × Lecco
    (16, 8, 2001, 0x9ea4b0, 0x9ea504), // Varese × Treviso
    (23, 8, 2001, 0x9ea518, 0x9ea520), // Lecco × Cesena
    (23, 8, 2001, 0x9ea528, 0x9ea4d4), // Livorno × Spal
    (23, 8, 2001, 0x9ea4b8, 0x9ea54c), // Lucchese × Carrarese
    (23, 8, 2001, 0x9ea4cc, 0x9ea4fc), // Monza × Pisa
    (23, 8, 2001, 0x9ea4dc, 0x9ea540), // Padova × Albinoleffe
    (23, 8, 2001, 0x9ea4e4, 0x9ea530), // Reggiana × Alzano
    (23, 8, 2001, 0x9ea4c4, 0x9ea4b0), // Spezia × Varese
    (23, 8, 2001, 0x9ea504, 0x9ea50c), // Treviso × Lumezzane
    (23, 8, 2001, 0x9ea4f0, 0x9ea538), // Triestina × Arezzo
    (30, 8, 2001, 0x9ea540, 0x9ea4e4), // Albinoleffe × Reggiana
    (30, 8, 2001, 0x9ea530, 0x9ea4cc), // Alzano × Monza
    (30, 8, 2001, 0x9ea538, 0x9ea4dc), // Arezzo × Padova
    (30, 8, 2001, 0x9ea54c, 0x9ea528), // Carrarese × Livorno
    (30, 8, 2001, 0x9ea520, 0x9ea504), // Cesena × Treviso
    (30, 8, 2001, 0x9ea518, 0x9ea4f0), // Lecco × Triestina
    (30, 8, 2001, 0x9ea4fc, 0x9ea4c4), // Pisa × Spezia
    (30, 8, 2001, 0x9ea4d4, 0x9ea4b8), // Spal × Lucchese
    (30, 8, 2001, 0x9ea4b0, 0x9ea50c), // Varese × Lumezzane
    (7, 9, 2001, 0x9ea530, 0x9ea4b0), // Alzano × Varese
    (7, 9, 2001, 0x9ea4b8, 0x9ea518), // Lucchese × Lecco
    (7, 9, 2001, 0x9ea50c, 0x9ea520), // Lumezzane × Cesena
    (7, 9, 2001, 0x9ea4cc, 0x9ea538), // Monza × Arezzo
    (7, 9, 2001, 0x9ea4dc, 0x9ea4f0), // Padova × Triestina
    (7, 9, 2001, 0x9ea4fc, 0x9ea540), // Pisa × Albinoleffe
    (7, 9, 2001, 0x9ea4e4, 0x9ea528), // Reggiana × Livorno
    (7, 9, 2001, 0x9ea4c4, 0x9ea54c), // Spezia × Carrarese
    (7, 9, 2001, 0x9ea504, 0x9ea4d4), // Treviso × Spal
    (14, 9, 2001, 0x9ea540, 0x9ea4b8), // Albinoleffe × Lucchese
    (14, 9, 2001, 0x9ea538, 0x9ea4b0), // Arezzo × Varese
    (14, 9, 2001, 0x9ea54c, 0x9ea4e4), // Carrarese × Reggiana
    (14, 9, 2001, 0x9ea520, 0x9ea4c4), // Cesena × Spezia
    (14, 9, 2001, 0x9ea518, 0x9ea530), // Lecco × Alzano
    (14, 9, 2001, 0x9ea528, 0x9ea4fc), // Livorno × Pisa
    (14, 9, 2001, 0x9ea4dc, 0x9ea504), // Padova × Treviso
    (14, 9, 2001, 0x9ea4d4, 0x9ea4cc), // Spal × Monza
    (14, 9, 2001, 0x9ea4f0, 0x9ea50c), // Triestina × Lumezzane
    (21, 9, 2001, 0x9ea520, 0x9ea538), // Cesena × Arezzo
    (21, 9, 2001, 0x9ea50c, 0x9ea540), // Lumezzane × Albinoleffe
    (21, 9, 2001, 0x9ea4cc, 0x9ea4dc), // Monza × Padova
    (21, 9, 2001, 0x9ea4fc, 0x9ea530), // Pisa × Alzano
    (21, 9, 2001, 0x9ea4e4, 0x9ea4b8), // Reggiana × Lucchese
    (21, 9, 2001, 0x9ea4c4, 0x9ea518), // Spezia × Lecco
    (21, 9, 2001, 0x9ea504, 0x9ea54c), // Treviso × Carrarese
    (21, 9, 2001, 0x9ea4f0, 0x9ea528), // Triestina × Livorno
    (21, 9, 2001, 0x9ea4b0, 0x9ea4d4), // Varese × Spal
    (28, 9, 2001, 0x9ea540, 0x9ea504), // Albinoleffe × Treviso
    (28, 9, 2001, 0x9ea530, 0x9ea520), // Alzano × Cesena
    (28, 9, 2001, 0x9ea538, 0x9ea50c), // Arezzo × Lumezzane
    (28, 9, 2001, 0x9ea54c, 0x9ea4cc), // Carrarese × Monza
    (28, 9, 2001, 0x9ea518, 0x9ea4e4), // Lecco × Reggiana
    (28, 9, 2001, 0x9ea528, 0x9ea4dc), // Livorno × Padova
    (28, 9, 2001, 0x9ea4b8, 0x9ea4f0), // Lucchese × Triestina
    (28, 9, 2001, 0x9ea4d4, 0x9ea4c4), // Spal × Spezia
    (28, 9, 2001, 0x9ea4b0, 0x9ea4fc), // Varese × Pisa
    (4, 10, 2001, 0x9ea520, 0x9ea4b0), // Cesena × Varese
    (4, 10, 2001, 0x9ea528, 0x9ea4b8), // Livorno × Lucchese
    (4, 10, 2001, 0x9ea50c, 0x9ea4fc), // Lumezzane × Pisa
    (4, 10, 2001, 0x9ea4cc, 0x9ea540), // Monza × Albinoleffe
    (4, 10, 2001, 0x9ea4dc, 0x9ea518), // Padova × Lecco
    (4, 10, 2001, 0x9ea4e4, 0x9ea4d4), // Reggiana × Spal
    (4, 10, 2001, 0x9ea4c4, 0x9ea538), // Spezia × Arezzo
    (4, 10, 2001, 0x9ea504, 0x9ea530), // Treviso × Alzano
    (4, 10, 2001, 0x9ea4f0, 0x9ea54c), // Triestina × Carrarese
    (11, 10, 2001, 0x9ea540, 0x9ea528), // Albinoleffe × Livorno
    (11, 10, 2001, 0x9ea530, 0x9ea50c), // Alzano × Lumezzane
    (11, 10, 2001, 0x9ea538, 0x9ea504), // Arezzo × Treviso
    (11, 10, 2001, 0x9ea518, 0x9ea54c), // Lecco × Carrarese
    (11, 10, 2001, 0x9ea4b8, 0x9ea4dc), // Lucchese × Padova
    (11, 10, 2001, 0x9ea4fc, 0x9ea520), // Pisa × Cesena
    (11, 10, 2001, 0x9ea4d4, 0x9ea4f0), // Spal × Triestina
    (11, 10, 2001, 0x9ea4c4, 0x9ea4e4), // Spezia × Reggiana
    (11, 10, 2001, 0x9ea4b0, 0x9ea4cc), // Varese × Monza
    (18, 10, 2001, 0x9ea540, 0x9ea4d4), // Albinoleffe × Spal
    (18, 10, 2001, 0x9ea54c, 0x9ea4fc), // Carrarese × Pisa
    (18, 10, 2001, 0x9ea528, 0x9ea518), // Livorno × Lecco
    (18, 10, 2001, 0x9ea4b8, 0x9ea538), // Lucchese × Arezzo
    (18, 10, 2001, 0x9ea50c, 0x9ea4c4), // Lumezzane × Spezia
    (18, 10, 2001, 0x9ea4dc, 0x9ea530), // Padova × Alzano
    (18, 10, 2001, 0x9ea4e4, 0x9ea4b0), // Reggiana × Varese
    (18, 10, 2001, 0x9ea504, 0x9ea4cc), // Treviso × Monza
    (18, 10, 2001, 0x9ea4f0, 0x9ea520), // Triestina × Cesena
    (25, 10, 2001, 0x9ea530, 0x9ea540), // Alzano × Albinoleffe
    (25, 10, 2001, 0x9ea538, 0x9ea4e4), // Arezzo × Reggiana
    (25, 10, 2001, 0x9ea520, 0x9ea4dc), // Cesena × Padova
    (25, 10, 2001, 0x9ea50c, 0x9ea54c), // Lumezzane × Carrarese
    (25, 10, 2001, 0x9ea4cc, 0x9ea4b8), // Monza × Lucchese
    (25, 10, 2001, 0x9ea4fc, 0x9ea4d4), // Pisa × Spal
    (25, 10, 2001, 0x9ea4c4, 0x9ea528), // Spezia × Livorno
    (25, 10, 2001, 0x9ea504, 0x9ea4f0), // Treviso × Triestina
    (25, 10, 2001, 0x9ea4b0, 0x9ea518), // Varese × Lecco
    (2, 11, 2001, 0x9ea540, 0x9ea4b0), // Albinoleffe × Varese
    (2, 11, 2001, 0x9ea54c, 0x9ea530), // Carrarese × Alzano
    (2, 11, 2001, 0x9ea518, 0x9ea538), // Lecco × Arezzo
    (2, 11, 2001, 0x9ea528, 0x9ea4cc), // Livorno × Monza
    (2, 11, 2001, 0x9ea4b8, 0x9ea504), // Lucchese × Treviso
    (2, 11, 2001, 0x9ea4dc, 0x9ea4fc), // Padova × Pisa
    (2, 11, 2001, 0x9ea4e4, 0x9ea50c), // Reggiana × Lumezzane
    (2, 11, 2001, 0x9ea4d4, 0x9ea520), // Spal × Cesena
    (2, 11, 2001, 0x9ea4f0, 0x9ea4c4), // Triestina × Spezia
    (9, 11, 2001, 0x9ea530, 0x9ea4d4), // Alzano × Spal
    (9, 11, 2001, 0x9ea538, 0x9ea540), // Arezzo × Albinoleffe
    (9, 11, 2001, 0x9ea520, 0x9ea54c), // Cesena × Carrarese
    (9, 11, 2001, 0x9ea50c, 0x9ea528), // Lumezzane × Livorno
    (9, 11, 2001, 0x9ea4cc, 0x9ea518), // Monza × Lecco
    (9, 11, 2001, 0x9ea4fc, 0x9ea4f0), // Pisa × Triestina
    (9, 11, 2001, 0x9ea4c4, 0x9ea4b8), // Spezia × Lucchese
    (9, 11, 2001, 0x9ea504, 0x9ea4e4), // Treviso × Reggiana
    (9, 11, 2001, 0x9ea4b0, 0x9ea4dc), // Varese × Padova
    (16, 11, 2001, 0x9ea540, 0x9ea520), // Albinoleffe × Cesena
    (16, 11, 2001, 0x9ea54c, 0x9ea538), // Carrarese × Arezzo
    (16, 11, 2001, 0x9ea518, 0x9ea4fc), // Lecco × Pisa
    (16, 11, 2001, 0x9ea528, 0x9ea504), // Livorno × Treviso
    (16, 11, 2001, 0x9ea4b8, 0x9ea530), // Lucchese × Alzano
    (16, 11, 2001, 0x9ea4dc, 0x9ea4c4), // Padova × Spezia
    (16, 11, 2001, 0x9ea4e4, 0x9ea4cc), // Reggiana × Monza
    (16, 11, 2001, 0x9ea4d4, 0x9ea50c), // Spal × Lumezzane
    (16, 11, 2001, 0x9ea4f0, 0x9ea4b0), // Triestina × Varese
    (23, 11, 2001, 0x9ea530, 0x9ea528), // Alzano × Livorno
    (23, 11, 2001, 0x9ea538, 0x9ea4d4), // Arezzo × Spal
    (23, 11, 2001, 0x9ea520, 0x9ea4b8), // Cesena × Lucchese
    (23, 11, 2001, 0x9ea50c, 0x9ea4dc), // Lumezzane × Padova
    (23, 11, 2001, 0x9ea4cc, 0x9ea4f0), // Monza × Triestina
    (23, 11, 2001, 0x9ea4fc, 0x9ea4e4), // Pisa × Reggiana
    (23, 11, 2001, 0x9ea4c4, 0x9ea540), // Spezia × Albinoleffe
    (23, 11, 2001, 0x9ea504, 0x9ea518), // Treviso × Lecco
    (23, 11, 2001, 0x9ea4b0, 0x9ea54c), // Varese × Carrarese
    (6, 0, 2002, 0x9ea54c, 0x9ea540), // Carrarese × Albinoleffe
    (6, 0, 2002, 0x9ea538, 0x9ea530), // Arezzo × Alzano
    (6, 0, 2002, 0x9ea528, 0x9ea520), // Livorno × Cesena
    (6, 0, 2002, 0x9ea518, 0x9ea50c), // Lecco × Lumezzane
    (6, 0, 2002, 0x9ea504, 0x9ea4fc), // Treviso × Pisa
    (6, 0, 2002, 0x9ea4f0, 0x9ea4e4), // Triestina × Reggiana
    (6, 0, 2002, 0x9ea4dc, 0x9ea4d4), // Padova × Spal
    (6, 0, 2002, 0x9ea4cc, 0x9ea4c4), // Monza × Spezia
    (6, 0, 2002, 0x9ea4b8, 0x9ea4b0), // Lucchese × Varese
    (13, 0, 2002, 0x9ea4fc, 0x9ea538), // Pisa × Arezzo
    (13, 0, 2002, 0x9ea4d4, 0x9ea54c), // Spal × Carrarese
    (13, 0, 2002, 0x9ea540, 0x9ea518), // Albinoleffe × Lecco
    (13, 0, 2002, 0x9ea4b0, 0x9ea528), // Varese × Livorno
    (13, 0, 2002, 0x9ea50c, 0x9ea4b8), // Lumezzane × Lucchese
    (13, 0, 2002, 0x9ea520, 0x9ea4cc), // Cesena × Monza
    (13, 0, 2002, 0x9ea4e4, 0x9ea4dc), // Reggiana × Padova
    (13, 0, 2002, 0x9ea4c4, 0x9ea504), // Spezia × Treviso
    (13, 0, 2002, 0x9ea530, 0x9ea4f0), // Alzano × Triestina
    (20, 0, 2002, 0x9ea4f0, 0x9ea540), // Triestina × Albinoleffe
    (20, 0, 2002, 0x9ea4c4, 0x9ea530), // Spezia × Alzano
    (20, 0, 2002, 0x9ea528, 0x9ea538), // Livorno × Arezzo
    (20, 0, 2002, 0x9ea4dc, 0x9ea54c), // Padova × Carrarese
    (20, 0, 2002, 0x9ea4e4, 0x9ea520), // Reggiana × Cesena
    (20, 0, 2002, 0x9ea4cc, 0x9ea50c), // Monza × Lumezzane
    (20, 0, 2002, 0x9ea4b8, 0x9ea4fc), // Lucchese × Pisa
    (20, 0, 2002, 0x9ea518, 0x9ea4d4), // Lecco × Spal
    (20, 0, 2002, 0x9ea504, 0x9ea4b0), // Treviso × Varese
    (27, 0, 2002, 0x9ea520, 0x9ea518), // Cesena × Lecco
    (27, 0, 2002, 0x9ea4d4, 0x9ea528), // Spal × Livorno
    (27, 0, 2002, 0x9ea54c, 0x9ea4b8), // Carrarese × Lucchese
    (27, 0, 2002, 0x9ea4fc, 0x9ea4cc), // Pisa × Monza
    (27, 0, 2002, 0x9ea540, 0x9ea4dc), // Albinoleffe × Padova
    (27, 0, 2002, 0x9ea530, 0x9ea4e4), // Alzano × Reggiana
    (27, 0, 2002, 0x9ea4b0, 0x9ea4c4), // Varese × Spezia
    (27, 0, 2002, 0x9ea50c, 0x9ea504), // Lumezzane × Treviso
    (27, 0, 2002, 0x9ea538, 0x9ea4f0), // Arezzo × Triestina
    (3, 1, 2002, 0x9ea4e4, 0x9ea540), // Reggiana × Albinoleffe
    (3, 1, 2002, 0x9ea4cc, 0x9ea530), // Monza × Alzano
    (3, 1, 2002, 0x9ea4dc, 0x9ea538), // Padova × Arezzo
    (3, 1, 2002, 0x9ea528, 0x9ea54c), // Livorno × Carrarese
    (3, 1, 2002, 0x9ea504, 0x9ea520), // Treviso × Cesena
    (3, 1, 2002, 0x9ea4f0, 0x9ea518), // Triestina × Lecco
    (3, 1, 2002, 0x9ea4c4, 0x9ea4fc), // Spezia × Pisa
    (3, 1, 2002, 0x9ea4b8, 0x9ea4d4), // Lucchese × Spal
    (3, 1, 2002, 0x9ea50c, 0x9ea4b0), // Lumezzane × Varese
    (10, 1, 2002, 0x9ea4b0, 0x9ea530), // Varese × Alzano
    (10, 1, 2002, 0x9ea518, 0x9ea4b8), // Lecco × Lucchese
    (10, 1, 2002, 0x9ea520, 0x9ea50c), // Cesena × Lumezzane
    (10, 1, 2002, 0x9ea538, 0x9ea4cc), // Arezzo × Monza
    (10, 1, 2002, 0x9ea4f0, 0x9ea4dc), // Triestina × Padova
    (10, 1, 2002, 0x9ea540, 0x9ea4fc), // Albinoleffe × Pisa
    (10, 1, 2002, 0x9ea528, 0x9ea4e4), // Livorno × Reggiana
    (10, 1, 2002, 0x9ea54c, 0x9ea4c4), // Carrarese × Spezia
    (10, 1, 2002, 0x9ea4d4, 0x9ea504), // Spal × Treviso
    (17, 1, 2002, 0x9ea4b8, 0x9ea540), // Lucchese × Albinoleffe
    (17, 1, 2002, 0x9ea4b0, 0x9ea538), // Varese × Arezzo
    (17, 1, 2002, 0x9ea4e4, 0x9ea54c), // Reggiana × Carrarese
    (17, 1, 2002, 0x9ea4c4, 0x9ea520), // Spezia × Cesena
    (17, 1, 2002, 0x9ea530, 0x9ea518), // Alzano × Lecco
    (17, 1, 2002, 0x9ea4fc, 0x9ea528), // Pisa × Livorno
    (17, 1, 2002, 0x9ea504, 0x9ea4dc), // Treviso × Padova
    (17, 1, 2002, 0x9ea4cc, 0x9ea4d4), // Monza × Spal
    (17, 1, 2002, 0x9ea50c, 0x9ea4f0), // Lumezzane × Triestina
    (3, 2, 2002, 0x9ea538, 0x9ea520), // Arezzo × Cesena
    (3, 2, 2002, 0x9ea540, 0x9ea50c), // Albinoleffe × Lumezzane
    (3, 2, 2002, 0x9ea4dc, 0x9ea4cc), // Padova × Monza
    (3, 2, 2002, 0x9ea530, 0x9ea4fc), // Alzano × Pisa
    (3, 2, 2002, 0x9ea4b8, 0x9ea4e4), // Lucchese × Reggiana
    (3, 2, 2002, 0x9ea518, 0x9ea4c4), // Lecco × Spezia
    (3, 2, 2002, 0x9ea54c, 0x9ea504), // Carrarese × Treviso
    (3, 2, 2002, 0x9ea528, 0x9ea4f0), // Livorno × Triestina
    (3, 2, 2002, 0x9ea4d4, 0x9ea4b0), // Spal × Varese
    (10, 2, 2002, 0x9ea504, 0x9ea540), // Treviso × Albinoleffe
    (10, 2, 2002, 0x9ea520, 0x9ea530), // Cesena × Alzano
    (10, 2, 2002, 0x9ea50c, 0x9ea538), // Lumezzane × Arezzo
    (10, 2, 2002, 0x9ea4cc, 0x9ea54c), // Monza × Carrarese
    (10, 2, 2002, 0x9ea4e4, 0x9ea518), // Reggiana × Lecco
    (10, 2, 2002, 0x9ea4dc, 0x9ea528), // Padova × Livorno
    (10, 2, 2002, 0x9ea4f0, 0x9ea4b8), // Triestina × Lucchese
    (10, 2, 2002, 0x9ea4c4, 0x9ea4d4), // Spezia × Spal
    (10, 2, 2002, 0x9ea4fc, 0x9ea4b0), // Pisa × Varese
    (17, 2, 2002, 0x9ea4b0, 0x9ea520), // Varese × Cesena
    (17, 2, 2002, 0x9ea4b8, 0x9ea528), // Lucchese × Livorno
    (17, 2, 2002, 0x9ea4fc, 0x9ea50c), // Pisa × Lumezzane
    (17, 2, 2002, 0x9ea540, 0x9ea4cc), // Albinoleffe × Monza
    (17, 2, 2002, 0x9ea518, 0x9ea4dc), // Lecco × Padova
    (17, 2, 2002, 0x9ea4d4, 0x9ea4e4), // Spal × Reggiana
    (17, 2, 2002, 0x9ea538, 0x9ea4c4), // Arezzo × Spezia
    (17, 2, 2002, 0x9ea530, 0x9ea504), // Alzano × Treviso
    (17, 2, 2002, 0x9ea54c, 0x9ea4f0), // Carrarese × Triestina
    (24, 2, 2002, 0x9ea528, 0x9ea540), // Livorno × Albinoleffe
    (24, 2, 2002, 0x9ea50c, 0x9ea530), // Lumezzane × Alzano
    (24, 2, 2002, 0x9ea504, 0x9ea538), // Treviso × Arezzo
    (24, 2, 2002, 0x9ea54c, 0x9ea518), // Carrarese × Lecco
    (24, 2, 2002, 0x9ea4dc, 0x9ea4b8), // Padova × Lucchese
    (24, 2, 2002, 0x9ea520, 0x9ea4fc), // Cesena × Pisa
    (24, 2, 2002, 0x9ea4f0, 0x9ea4d4), // Triestina × Spal
    (24, 2, 2002, 0x9ea4e4, 0x9ea4c4), // Reggiana × Spezia
    (24, 2, 2002, 0x9ea4cc, 0x9ea4b0), // Monza × Varese
    (30, 2, 2002, 0x9ea4d4, 0x9ea540), // Spal × Albinoleffe
    (30, 2, 2002, 0x9ea4fc, 0x9ea54c), // Pisa × Carrarese
    (30, 2, 2002, 0x9ea518, 0x9ea528), // Lecco × Livorno
    (30, 2, 2002, 0x9ea538, 0x9ea4b8), // Arezzo × Lucchese
    (30, 2, 2002, 0x9ea4c4, 0x9ea50c), // Spezia × Lumezzane
    (30, 2, 2002, 0x9ea530, 0x9ea4dc), // Alzano × Padova
    (30, 2, 2002, 0x9ea4b0, 0x9ea4e4), // Varese × Reggiana
    (30, 2, 2002, 0x9ea4cc, 0x9ea504), // Monza × Treviso
    (30, 2, 2002, 0x9ea520, 0x9ea4f0), // Cesena × Triestina
    (7, 3, 2002, 0x9ea540, 0x9ea530), // Albinoleffe × Alzano
    (7, 3, 2002, 0x9ea4e4, 0x9ea538), // Reggiana × Arezzo
    (7, 3, 2002, 0x9ea4dc, 0x9ea520), // Padova × Cesena
    (7, 3, 2002, 0x9ea54c, 0x9ea50c), // Carrarese × Lumezzane
    (7, 3, 2002, 0x9ea4b8, 0x9ea4cc), // Lucchese × Monza
    (7, 3, 2002, 0x9ea4d4, 0x9ea4fc), // Spal × Pisa
    (7, 3, 2002, 0x9ea528, 0x9ea4c4), // Livorno × Spezia
    (7, 3, 2002, 0x9ea4f0, 0x9ea504), // Triestina × Treviso
    (7, 3, 2002, 0x9ea518, 0x9ea4b0), // Lecco × Varese
    (14, 3, 2002, 0x9ea4b0, 0x9ea540), // Varese × Albinoleffe
    (14, 3, 2002, 0x9ea530, 0x9ea54c), // Alzano × Carrarese
    (14, 3, 2002, 0x9ea538, 0x9ea518), // Arezzo × Lecco
    (14, 3, 2002, 0x9ea4cc, 0x9ea528), // Monza × Livorno
    (14, 3, 2002, 0x9ea504, 0x9ea4b8), // Treviso × Lucchese
    (14, 3, 2002, 0x9ea4fc, 0x9ea4dc), // Pisa × Padova
    (14, 3, 2002, 0x9ea50c, 0x9ea4e4), // Lumezzane × Reggiana
    (14, 3, 2002, 0x9ea520, 0x9ea4d4), // Cesena × Spal
    (14, 3, 2002, 0x9ea4c4, 0x9ea4f0), // Spezia × Triestina
    (21, 3, 2002, 0x9ea4d4, 0x9ea530), // Spal × Alzano
    (21, 3, 2002, 0x9ea540, 0x9ea538), // Albinoleffe × Arezzo
    (21, 3, 2002, 0x9ea54c, 0x9ea520), // Carrarese × Cesena
    (21, 3, 2002, 0x9ea528, 0x9ea50c), // Livorno × Lumezzane
    (21, 3, 2002, 0x9ea518, 0x9ea4cc), // Lecco × Monza
    (21, 3, 2002, 0x9ea4f0, 0x9ea4fc), // Triestina × Pisa
    (21, 3, 2002, 0x9ea4b8, 0x9ea4c4), // Lucchese × Spezia
    (21, 3, 2002, 0x9ea4e4, 0x9ea504), // Reggiana × Treviso
    (21, 3, 2002, 0x9ea4dc, 0x9ea4b0), // Padova × Varese
    (28, 3, 2002, 0x9ea520, 0x9ea540), // Cesena × Albinoleffe
    (28, 3, 2002, 0x9ea538, 0x9ea54c), // Arezzo × Carrarese
    (28, 3, 2002, 0x9ea4fc, 0x9ea518), // Pisa × Lecco
    (28, 3, 2002, 0x9ea504, 0x9ea528), // Treviso × Livorno
    (28, 3, 2002, 0x9ea530, 0x9ea4b8), // Alzano × Lucchese
    (28, 3, 2002, 0x9ea4c4, 0x9ea4dc), // Spezia × Padova
    (28, 3, 2002, 0x9ea4cc, 0x9ea4e4), // Monza × Reggiana
    (28, 3, 2002, 0x9ea50c, 0x9ea4d4), // Lumezzane × Spal
    (28, 3, 2002, 0x9ea4b0, 0x9ea4f0), // Varese × Triestina
    (5, 4, 2002, 0x9ea528, 0x9ea530), // Livorno × Alzano
    (5, 4, 2002, 0x9ea4d4, 0x9ea538), // Spal × Arezzo
    (5, 4, 2002, 0x9ea4b8, 0x9ea520), // Lucchese × Cesena
    (5, 4, 2002, 0x9ea4dc, 0x9ea50c), // Padova × Lumezzane
    (5, 4, 2002, 0x9ea4f0, 0x9ea4cc), // Triestina × Monza
    (5, 4, 2002, 0x9ea4e4, 0x9ea4fc), // Reggiana × Pisa
    (5, 4, 2002, 0x9ea540, 0x9ea4c4), // Albinoleffe × Spezia
    (5, 4, 2002, 0x9ea518, 0x9ea504), // Lecco × Treviso
    (5, 4, 2002, 0x9ea54c, 0x9ea4b0), // Carrarese × Varese
];

pub(crate) const SERIE_C1B_FIXTURES: [(u8, u8, u16, u32, u32); 306] = [
    (2, 8, 2001, 0x9ea638, 0x9ea640), // Ascoli × Castel di Sangro
    (2, 8, 2001, 0x9ea620, 0x9ea62c), // Avellino × L'Aquila
    (2, 8, 2001, 0x9ea60c, 0x9ea614), // Catania × Benevento
    (2, 8, 2001, 0x9ea5f8, 0x9ea604), // Giulianova × Chieti
    (2, 8, 2001, 0x9ea5e0, 0x9ea5ec), // Lodigiani × Lanciano
    (2, 8, 2001, 0x9ea5d0, 0x9ea5d8), // Pescara × Fermana
    (2, 8, 2001, 0x9ea5bc, 0x9ea5c4), // Sora × Nocerina
    (2, 8, 2001, 0x9ea5a8, 0x9ea5b0), // Taranto × Vis Pesaro
    (2, 8, 2001, 0x9ea594, 0x9ea5a0), // Viterbese × Torres
    (9, 8, 2001, 0x9ea614, 0x9ea594), // Benevento × Viterbese
    (9, 8, 2001, 0x9ea640, 0x9ea5f8), // Castel di Sangro × Giulianova
    (9, 8, 2001, 0x9ea604, 0x9ea5d0), // Chieti × Pescara
    (9, 8, 2001, 0x9ea5d8, 0x9ea5e0), // Fermana × Lodigiani
    (9, 8, 2001, 0x9ea62c, 0x9ea5bc), // L'Aquila × Sora
    (9, 8, 2001, 0x9ea5ec, 0x9ea5a8), // Lanciano × Taranto
    (9, 8, 2001, 0x9ea5c4, 0x9ea620), // Nocerina × Avellino
    (9, 8, 2001, 0x9ea5a0, 0x9ea60c), // Torres × Catania
    (9, 8, 2001, 0x9ea5b0, 0x9ea638), // Vis Pesaro × Ascoli
    (16, 8, 2001, 0x9ea638, 0x9ea604), // Ascoli × Chieti
    (16, 8, 2001, 0x9ea620, 0x9ea5a0), // Avellino × Torres
    (16, 8, 2001, 0x9ea60c, 0x9ea5ec), // Catania × Lanciano
    (16, 8, 2001, 0x9ea5f8, 0x9ea594), // Giulianova × Viterbese
    (16, 8, 2001, 0x9ea5e0, 0x9ea614), // Lodigiani × Benevento
    (16, 8, 2001, 0x9ea5d0, 0x9ea62c), // Pescara × L'Aquila
    (16, 8, 2001, 0x9ea5bc, 0x9ea5d8), // Sora × Fermana
    (16, 8, 2001, 0x9ea5a8, 0x9ea640), // Taranto × Castel di Sangro
    (16, 8, 2001, 0x9ea5b0, 0x9ea5c4), // Vis Pesaro × Nocerina
    (23, 8, 2001, 0x9ea614, 0x9ea5d0), // Benevento × Pescara
    (23, 8, 2001, 0x9ea640, 0x9ea620), // Castel di Sangro × Avellino
    (23, 8, 2001, 0x9ea604, 0x9ea5a8), // Chieti × Taranto
    (23, 8, 2001, 0x9ea5d8, 0x9ea60c), // Fermana × Catania
    (23, 8, 2001, 0x9ea62c, 0x9ea5f8), // L'Aquila × Giulianova
    (23, 8, 2001, 0x9ea5ec, 0x9ea638), // Lanciano × Ascoli
    (23, 8, 2001, 0x9ea5c4, 0x9ea5e0), // Nocerina × Lodigiani
    (23, 8, 2001, 0x9ea5a0, 0x9ea5b0), // Torres × Vis Pesaro
    (23, 8, 2001, 0x9ea594, 0x9ea5bc), // Viterbese × Sora
    (30, 8, 2001, 0x9ea638, 0x9ea5a0), // Ascoli × Torres
    (30, 8, 2001, 0x9ea620, 0x9ea5ec), // Avellino × Lanciano
    (30, 8, 2001, 0x9ea640, 0x9ea604), // Castel di Sangro × Chieti
    (30, 8, 2001, 0x9ea5f8, 0x9ea5c4), // Giulianova × Nocerina
    (30, 8, 2001, 0x9ea5e0, 0x9ea594), // Lodigiani × Viterbese
    (30, 8, 2001, 0x9ea5d0, 0x9ea60c), // Pescara × Catania
    (30, 8, 2001, 0x9ea5bc, 0x9ea614), // Sora × Benevento
    (30, 8, 2001, 0x9ea5a8, 0x9ea5d8), // Taranto × Fermana
    (30, 8, 2001, 0x9ea5b0, 0x9ea62c), // Vis Pesaro × L'Aquila
    (7, 9, 2001, 0x9ea620, 0x9ea5bc), // Avellino × Sora
    (7, 9, 2001, 0x9ea614, 0x9ea5f8), // Benevento × Giulianova
    (7, 9, 2001, 0x9ea60c, 0x9ea5e0), // Catania × Lodigiani
    (7, 9, 2001, 0x9ea604, 0x9ea5c4), // Chieti × Nocerina
    (7, 9, 2001, 0x9ea5d8, 0x9ea5b0), // Fermana × Vis Pesaro
    (7, 9, 2001, 0x9ea62c, 0x9ea638), // L'Aquila × Ascoli
    (7, 9, 2001, 0x9ea5ec, 0x9ea640), // Lanciano × Castel di Sangro
    (7, 9, 2001, 0x9ea5a0, 0x9ea5a8), // Torres × Taranto
    (7, 9, 2001, 0x9ea594, 0x9ea5d0), // Viterbese × Pescara
    (14, 9, 2001, 0x9ea638, 0x9ea614), // Ascoli × Benevento
    (14, 9, 2001, 0x9ea640, 0x9ea5a0), // Castel di Sangro × Torres
    (14, 9, 2001, 0x9ea5f8, 0x9ea5d8), // Giulianova × Fermana
    (14, 9, 2001, 0x9ea5ec, 0x9ea604), // Lanciano × Chieti
    (14, 9, 2001, 0x9ea5e0, 0x9ea5d0), // Lodigiani × Pescara
    (14, 9, 2001, 0x9ea5c4, 0x9ea594), // Nocerina × Viterbese
    (14, 9, 2001, 0x9ea5bc, 0x9ea60c), // Sora × Catania
    (14, 9, 2001, 0x9ea5a8, 0x9ea62c), // Taranto × L'Aquila
    (14, 9, 2001, 0x9ea5b0, 0x9ea620), // Vis Pesaro × Avellino
    (21, 9, 2001, 0x9ea620, 0x9ea604), // Avellino × Chieti
    (21, 9, 2001, 0x9ea614, 0x9ea5c4), // Benevento × Nocerina
    (21, 9, 2001, 0x9ea60c, 0x9ea5b0), // Catania × Vis Pesaro
    (21, 9, 2001, 0x9ea5d8, 0x9ea640), // Fermana × Castel di Sangro
    (21, 9, 2001, 0x9ea62c, 0x9ea5e0), // L'Aquila × Lodigiani
    (21, 9, 2001, 0x9ea5d0, 0x9ea5f8), // Pescara × Giulianova
    (21, 9, 2001, 0x9ea5a0, 0x9ea5ec), // Torres × Lanciano
    (21, 9, 2001, 0x9ea5bc, 0x9ea638), // Sora × Ascoli
    (21, 9, 2001, 0x9ea594, 0x9ea5a8), // Viterbese × Taranto
    (28, 9, 2001, 0x9ea638, 0x9ea620), // Ascoli × Avellino
    (28, 9, 2001, 0x9ea640, 0x9ea5e0), // Castel di Sangro × Lodigiani
    (28, 9, 2001, 0x9ea604, 0x9ea5b0), // Chieti × Vis Pesaro
    (28, 9, 2001, 0x9ea5f8, 0x9ea5bc), // Giulianova × Sora
    (28, 9, 2001, 0x9ea5ec, 0x9ea62c), // Lanciano × L'Aquila
    (28, 9, 2001, 0x9ea5c4, 0x9ea5d0), // Nocerina × Pescara
    (28, 9, 2001, 0x9ea5a0, 0x9ea614), // Torres × Benevento
    (28, 9, 2001, 0x9ea5a8, 0x9ea60c), // Taranto × Catania
    (28, 9, 2001, 0x9ea594, 0x9ea5d8), // Viterbese × Fermana
    (4, 10, 2001, 0x9ea620, 0x9ea5a8), // Avellino × Taranto
    (4, 10, 2001, 0x9ea614, 0x9ea640), // Benevento × Castel di Sangro
    (4, 10, 2001, 0x9ea60c, 0x9ea594), // Catania × Viterbese
    (4, 10, 2001, 0x9ea5d8, 0x9ea5c4), // Fermana × Nocerina
    (4, 10, 2001, 0x9ea62c, 0x9ea604), // L'Aquila × Chieti
    (4, 10, 2001, 0x9ea5e0, 0x9ea5f8), // Lodigiani × Giulianova
    (4, 10, 2001, 0x9ea5d0, 0x9ea638), // Pescara × Ascoli
    (4, 10, 2001, 0x9ea5bc, 0x9ea5a0), // Sora × Torres
    (4, 10, 2001, 0x9ea5b0, 0x9ea5ec), // Vis Pesaro × Lanciano
    (11, 10, 2001, 0x9ea638, 0x9ea5a8), // Ascoli × Taranto
    (11, 10, 2001, 0x9ea614, 0x9ea5d8), // Benevento × Fermana
    (11, 10, 2001, 0x9ea640, 0x9ea5b0), // Castel di Sangro × Vis Pesaro
    (11, 10, 2001, 0x9ea604, 0x9ea5e0), // Chieti × Lodigiani
    (11, 10, 2001, 0x9ea5f8, 0x9ea60c), // Giulianova × Catania
    (11, 10, 2001, 0x9ea5c4, 0x9ea5ec), // Nocerina × Lanciano
    (11, 10, 2001, 0x9ea5d0, 0x9ea5bc), // Pescara × Sora
    (11, 10, 2001, 0x9ea5a0, 0x9ea62c), // Torres × L'Aquila
    (11, 10, 2001, 0x9ea594, 0x9ea620), // Viterbese × Avellino
    (18, 10, 2001, 0x9ea620, 0x9ea614), // Avellino × Benevento
    (18, 10, 2001, 0x9ea60c, 0x9ea5c4), // Catania × Nocerina
    (18, 10, 2001, 0x9ea604, 0x9ea5a0), // Chieti × Torres
    (18, 10, 2001, 0x9ea5d8, 0x9ea638), // Fermana × Ascoli
    (18, 10, 2001, 0x9ea62c, 0x9ea640), // L'Aquila × Castel di Sangro
    (18, 10, 2001, 0x9ea5ec, 0x9ea5d0), // Lanciano × Pescara
    (18, 10, 2001, 0x9ea5e0, 0x9ea5bc), // Lodigiani × Sora
    (18, 10, 2001, 0x9ea5a8, 0x9ea5f8), // Taranto × Giulianova
    (18, 10, 2001, 0x9ea5b0, 0x9ea594), // Vis Pesaro × Viterbese
    (25, 10, 2001, 0x9ea614, 0x9ea5a8), // Benevento × Taranto
    (25, 10, 2001, 0x9ea60c, 0x9ea638), // Catania × Ascoli
    (25, 10, 2001, 0x9ea5d8, 0x9ea604), // Fermana × Chieti
    (25, 10, 2001, 0x9ea5f8, 0x9ea5a0), // Giulianova × Torres
    (25, 10, 2001, 0x9ea5e0, 0x9ea5b0), // Lodigiani × Vis Pesaro
    (25, 10, 2001, 0x9ea5c4, 0x9ea62c), // Nocerina × L'Aquila
    (25, 10, 2001, 0x9ea5d0, 0x9ea620), // Pescara × Avellino
    (25, 10, 2001, 0x9ea5bc, 0x9ea5ec), // Sora × Lanciano
    (25, 10, 2001, 0x9ea594, 0x9ea640), // Viterbese × Castel di Sangro
    (2, 11, 2001, 0x9ea638, 0x9ea5c4), // Ascoli × Nocerina
    (2, 11, 2001, 0x9ea620, 0x9ea5d8), // Avellino × Fermana
    (2, 11, 2001, 0x9ea640, 0x9ea5bc), // Castel di Sangro × Sora
    (2, 11, 2001, 0x9ea604, 0x9ea60c), // Chieti × Catania
    (2, 11, 2001, 0x9ea62c, 0x9ea594), // L'Aquila × Viterbese
    (2, 11, 2001, 0x9ea5ec, 0x9ea614), // Lanciano × Benevento
    (2, 11, 2001, 0x9ea5a0, 0x9ea5e0), // Torres × Lodigiani
    (2, 11, 2001, 0x9ea5a8, 0x9ea5d0), // Taranto × Pescara
    (2, 11, 2001, 0x9ea5b0, 0x9ea5f8), // Vis Pesaro × Giulianova
    (9, 11, 2001, 0x9ea614, 0x9ea5b0), // Benevento × Vis Pesaro
    (9, 11, 2001, 0x9ea60c, 0x9ea62c), // Catania × L'Aquila
    (9, 11, 2001, 0x9ea5d8, 0x9ea5a0), // Fermana × Torres
    (9, 11, 2001, 0x9ea5f8, 0x9ea620), // Giulianova × Avellino
    (9, 11, 2001, 0x9ea5e0, 0x9ea638), // Lodigiani × Ascoli
    (9, 11, 2001, 0x9ea5c4, 0x9ea5a8), // Nocerina × Taranto
    (9, 11, 2001, 0x9ea5d0, 0x9ea640), // Pescara × Castel di Sangro
    (9, 11, 2001, 0x9ea5bc, 0x9ea604), // Sora × Chieti
    (9, 11, 2001, 0x9ea594, 0x9ea5ec), // Viterbese × Lanciano
    (16, 11, 2001, 0x9ea638, 0x9ea5f8), // Ascoli × Giulianova
    (16, 11, 2001, 0x9ea620, 0x9ea5e0), // Avellino × Lodigiani
    (16, 11, 2001, 0x9ea640, 0x9ea60c), // Castel di Sangro × Catania
    (16, 11, 2001, 0x9ea604, 0x9ea594), // Chieti × Viterbese
    (16, 11, 2001, 0x9ea62c, 0x9ea614), // L'Aquila × Benevento
    (16, 11, 2001, 0x9ea5ec, 0x9ea5d8), // Lanciano × Fermana
    (16, 11, 2001, 0x9ea5a0, 0x9ea5c4), // Torres × Nocerina
    (16, 11, 2001, 0x9ea5a8, 0x9ea5bc), // Taranto × Sora
    (16, 11, 2001, 0x9ea5b0, 0x9ea5d0), // Vis Pesaro × Pescara
    (23, 11, 2001, 0x9ea614, 0x9ea604), // Benevento × Chieti
    (23, 11, 2001, 0x9ea60c, 0x9ea620), // Catania × Avellino
    (23, 11, 2001, 0x9ea5d8, 0x9ea62c), // Fermana × L'Aquila
    (23, 11, 2001, 0x9ea5f8, 0x9ea5ec), // Giulianova × Lanciano
    (23, 11, 2001, 0x9ea5e0, 0x9ea5a8), // Lodigiani × Taranto
    (23, 11, 2001, 0x9ea5c4, 0x9ea640), // Nocerina × Castel di Sangro
    (23, 11, 2001, 0x9ea5d0, 0x9ea5a0), // Pescara × Torres
    (23, 11, 2001, 0x9ea5bc, 0x9ea5b0), // Sora × Vis Pesaro
    (23, 11, 2001, 0x9ea594, 0x9ea638), // Viterbese × Ascoli
    (6, 0, 2002, 0x9ea640, 0x9ea638), // Castel di Sangro × Ascoli
    (6, 0, 2002, 0x9ea62c, 0x9ea620), // L'Aquila × Avellino
    (6, 0, 2002, 0x9ea614, 0x9ea60c), // Benevento × Catania
    (6, 0, 2002, 0x9ea604, 0x9ea5f8), // Chieti × Giulianova
    (6, 0, 2002, 0x9ea5ec, 0x9ea5e0), // Lanciano × Lodigiani
    (6, 0, 2002, 0x9ea5d8, 0x9ea5d0), // Fermana × Pescara
    (6, 0, 2002, 0x9ea5c4, 0x9ea5bc), // Nocerina × Sora
    (6, 0, 2002, 0x9ea5b0, 0x9ea5a8), // Vis Pesaro × Taranto
    (6, 0, 2002, 0x9ea5a0, 0x9ea594), // Torres × Viterbese
    (13, 0, 2002, 0x9ea594, 0x9ea614), // Viterbese × Benevento
    (13, 0, 2002, 0x9ea5f8, 0x9ea640), // Giulianova × Castel di Sangro
    (13, 0, 2002, 0x9ea5d0, 0x9ea604), // Pescara × Chieti
    (13, 0, 2002, 0x9ea5e0, 0x9ea5d8), // Lodigiani × Fermana
    (13, 0, 2002, 0x9ea5bc, 0x9ea62c), // Sora × L'Aquila
    (13, 0, 2002, 0x9ea5a8, 0x9ea5ec), // Taranto × Lanciano
    (13, 0, 2002, 0x9ea620, 0x9ea5c4), // Avellino × Nocerina
    (13, 0, 2002, 0x9ea60c, 0x9ea5a0), // Catania × Torres
    (13, 0, 2002, 0x9ea638, 0x9ea5b0), // Ascoli × Vis Pesaro
    (20, 0, 2002, 0x9ea604, 0x9ea638), // Chieti × Ascoli
    (20, 0, 2002, 0x9ea5a0, 0x9ea620), // Torres × Avellino
    (20, 0, 2002, 0x9ea5ec, 0x9ea60c), // Lanciano × Catania
    (20, 0, 2002, 0x9ea594, 0x9ea5f8), // Viterbese × Giulianova
    (20, 0, 2002, 0x9ea614, 0x9ea5e0), // Benevento × Lodigiani
    (20, 0, 2002, 0x9ea62c, 0x9ea5d0), // L'Aquila × Pescara
    (20, 0, 2002, 0x9ea5d8, 0x9ea5bc), // Fermana × Sora
    (20, 0, 2002, 0x9ea640, 0x9ea5a8), // Castel di Sangro × Taranto
    (20, 0, 2002, 0x9ea5c4, 0x9ea5b0), // Nocerina × Vis Pesaro
    (27, 0, 2002, 0x9ea5d0, 0x9ea614), // Pescara × Benevento
    (27, 0, 2002, 0x9ea620, 0x9ea640), // Avellino × Castel di Sangro
    (27, 0, 2002, 0x9ea5a8, 0x9ea604), // Taranto × Chieti
    (27, 0, 2002, 0x9ea60c, 0x9ea5d8), // Catania × Fermana
    (27, 0, 2002, 0x9ea5f8, 0x9ea62c), // Giulianova × L'Aquila
    (27, 0, 2002, 0x9ea638, 0x9ea5ec), // Ascoli × Lanciano
    (27, 0, 2002, 0x9ea5e0, 0x9ea5c4), // Lodigiani × Nocerina
    (27, 0, 2002, 0x9ea5b0, 0x9ea5a0), // Vis Pesaro × Torres
    (27, 0, 2002, 0x9ea5bc, 0x9ea594), // Sora × Viterbese
    (3, 1, 2002, 0x9ea5a0, 0x9ea638), // Torres × Ascoli
    (3, 1, 2002, 0x9ea5ec, 0x9ea620), // Lanciano × Avellino
    (3, 1, 2002, 0x9ea604, 0x9ea640), // Chieti × Castel di Sangro
    (3, 1, 2002, 0x9ea5c4, 0x9ea5f8), // Nocerina × Giulianova
    (3, 1, 2002, 0x9ea594, 0x9ea5e0), // Viterbese × Lodigiani
    (3, 1, 2002, 0x9ea60c, 0x9ea5d0), // Catania × Pescara
    (3, 1, 2002, 0x9ea614, 0x9ea5bc), // Benevento × Sora
    (3, 1, 2002, 0x9ea5d8, 0x9ea5a8), // Fermana × Taranto
    (3, 1, 2002, 0x9ea62c, 0x9ea5b0), // L'Aquila × Vis Pesaro
    (10, 1, 2002, 0x9ea5bc, 0x9ea620), // Sora × Avellino
    (10, 1, 2002, 0x9ea5f8, 0x9ea614), // Giulianova × Benevento
    (10, 1, 2002, 0x9ea5e0, 0x9ea60c), // Lodigiani × Catania
    (10, 1, 2002, 0x9ea5c4, 0x9ea604), // Nocerina × Chieti
    (10, 1, 2002, 0x9ea5b0, 0x9ea5d8), // Vis Pesaro × Fermana
    (10, 1, 2002, 0x9ea638, 0x9ea62c), // Ascoli × L'Aquila
    (10, 1, 2002, 0x9ea640, 0x9ea5ec), // Castel di Sangro × Lanciano
    (10, 1, 2002, 0x9ea5a8, 0x9ea5a0), // Taranto × Torres
    (10, 1, 2002, 0x9ea5d0, 0x9ea594), // Pescara × Viterbese
    (17, 1, 2002, 0x9ea614, 0x9ea638), // Benevento × Ascoli
    (17, 1, 2002, 0x9ea5a0, 0x9ea640), // Torres × Castel di Sangro
    (17, 1, 2002, 0x9ea5d8, 0x9ea5f8), // Fermana × Giulianova
    (17, 1, 2002, 0x9ea604, 0x9ea5ec), // Chieti × Lanciano
    (17, 1, 2002, 0x9ea5d0, 0x9ea5e0), // Pescara × Lodigiani
    (17, 1, 2002, 0x9ea594, 0x9ea5c4), // Viterbese × Nocerina
    (17, 1, 2002, 0x9ea60c, 0x9ea5bc), // Catania × Sora
    (17, 1, 2002, 0x9ea62c, 0x9ea5a8), // L'Aquila × Taranto
    (17, 1, 2002, 0x9ea620, 0x9ea5b0), // Avellino × Vis Pesaro
    (3, 2, 2002, 0x9ea604, 0x9ea620), // Chieti × Avellino
    (3, 2, 2002, 0x9ea5c4, 0x9ea614), // Nocerina × Benevento
    (3, 2, 2002, 0x9ea5b0, 0x9ea60c), // Vis Pesaro × Catania
    (3, 2, 2002, 0x9ea640, 0x9ea5d8), // Castel di Sangro × Fermana
    (3, 2, 2002, 0x9ea5e0, 0x9ea62c), // Lodigiani × L'Aquila
    (3, 2, 2002, 0x9ea5f8, 0x9ea5d0), // Giulianova × Pescara
    (3, 2, 2002, 0x9ea5ec, 0x9ea5a0), // Lanciano × Torres
    (3, 2, 2002, 0x9ea638, 0x9ea5bc), // Ascoli × Sora
    (3, 2, 2002, 0x9ea5a8, 0x9ea594), // Taranto × Viterbese
    (10, 2, 2002, 0x9ea620, 0x9ea638), // Avellino × Ascoli
    (10, 2, 2002, 0x9ea5e0, 0x9ea640), // Lodigiani × Castel di Sangro
    (10, 2, 2002, 0x9ea5b0, 0x9ea604), // Vis Pesaro × Chieti
    (10, 2, 2002, 0x9ea5bc, 0x9ea5f8), // Sora × Giulianova
    (10, 2, 2002, 0x9ea62c, 0x9ea5ec), // L'Aquila × Lanciano
    (10, 2, 2002, 0x9ea5d0, 0x9ea5c4), // Pescara × Nocerina
    (10, 2, 2002, 0x9ea614, 0x9ea5a0), // Benevento × Torres
    (10, 2, 2002, 0x9ea60c, 0x9ea5a8), // Catania × Taranto
    (10, 2, 2002, 0x9ea5d8, 0x9ea594), // Fermana × Viterbese
    (17, 2, 2002, 0x9ea5a8, 0x9ea620), // Taranto × Avellino
    (17, 2, 2002, 0x9ea640, 0x9ea614), // Castel di Sangro × Benevento
    (17, 2, 2002, 0x9ea594, 0x9ea60c), // Viterbese × Catania
    (17, 2, 2002, 0x9ea5c4, 0x9ea5d8), // Nocerina × Fermana
    (17, 2, 2002, 0x9ea604, 0x9ea62c), // Chieti × L'Aquila
    (17, 2, 2002, 0x9ea5f8, 0x9ea5e0), // Giulianova × Lodigiani
    (17, 2, 2002, 0x9ea638, 0x9ea5d0), // Ascoli × Pescara
    (17, 2, 2002, 0x9ea5a0, 0x9ea5bc), // Torres × Sora
    (17, 2, 2002, 0x9ea5ec, 0x9ea5b0), // Lanciano × Vis Pesaro
    (24, 2, 2002, 0x9ea5a8, 0x9ea638), // Taranto × Ascoli
    (24, 2, 2002, 0x9ea5d8, 0x9ea614), // Fermana × Benevento
    (24, 2, 2002, 0x9ea5b0, 0x9ea640), // Vis Pesaro × Castel di Sangro
    (24, 2, 2002, 0x9ea5e0, 0x9ea604), // Lodigiani × Chieti
    (24, 2, 2002, 0x9ea60c, 0x9ea5f8), // Catania × Giulianova
    (24, 2, 2002, 0x9ea5ec, 0x9ea5c4), // Lanciano × Nocerina
    (24, 2, 2002, 0x9ea5bc, 0x9ea5d0), // Sora × Pescara
    (24, 2, 2002, 0x9ea62c, 0x9ea5a0), // L'Aquila × Torres
    (24, 2, 2002, 0x9ea620, 0x9ea594), // Avellino × Viterbese
    (30, 2, 2002, 0x9ea614, 0x9ea620), // Benevento × Avellino
    (30, 2, 2002, 0x9ea5c4, 0x9ea60c), // Nocerina × Catania
    (30, 2, 2002, 0x9ea5a0, 0x9ea604), // Torres × Chieti
    (30, 2, 2002, 0x9ea638, 0x9ea5d8), // Ascoli × Fermana
    (30, 2, 2002, 0x9ea640, 0x9ea62c), // Castel di Sangro × L'Aquila
    (30, 2, 2002, 0x9ea5d0, 0x9ea5ec), // Pescara × Lanciano
    (30, 2, 2002, 0x9ea5bc, 0x9ea5e0), // Sora × Lodigiani
    (30, 2, 2002, 0x9ea5f8, 0x9ea5a8), // Giulianova × Taranto
    (30, 2, 2002, 0x9ea594, 0x9ea5b0), // Viterbese × Vis Pesaro
    (7, 3, 2002, 0x9ea5a8, 0x9ea614), // Taranto × Benevento
    (7, 3, 2002, 0x9ea638, 0x9ea60c), // Ascoli × Catania
    (7, 3, 2002, 0x9ea604, 0x9ea5d8), // Chieti × Fermana
    (7, 3, 2002, 0x9ea5a0, 0x9ea5f8), // Torres × Giulianova
    (7, 3, 2002, 0x9ea5b0, 0x9ea5e0), // Vis Pesaro × Lodigiani
    (7, 3, 2002, 0x9ea62c, 0x9ea5c4), // L'Aquila × Nocerina
    (7, 3, 2002, 0x9ea620, 0x9ea5d0), // Avellino × Pescara
    (7, 3, 2002, 0x9ea5ec, 0x9ea5bc), // Lanciano × Sora
    (7, 3, 2002, 0x9ea640, 0x9ea594), // Castel di Sangro × Viterbese
    (14, 3, 2002, 0x9ea5c4, 0x9ea638), // Nocerina × Ascoli
    (14, 3, 2002, 0x9ea5d8, 0x9ea620), // Fermana × Avellino
    (14, 3, 2002, 0x9ea5bc, 0x9ea640), // Sora × Castel di Sangro
    (14, 3, 2002, 0x9ea60c, 0x9ea604), // Catania × Chieti
    (14, 3, 2002, 0x9ea594, 0x9ea62c), // Viterbese × L'Aquila
    (14, 3, 2002, 0x9ea614, 0x9ea5ec), // Benevento × Lanciano
    (14, 3, 2002, 0x9ea5e0, 0x9ea5a0), // Lodigiani × Torres
    (14, 3, 2002, 0x9ea5d0, 0x9ea5a8), // Pescara × Taranto
    (14, 3, 2002, 0x9ea5f8, 0x9ea5b0), // Giulianova × Vis Pesaro
    (21, 3, 2002, 0x9ea5b0, 0x9ea614), // Vis Pesaro × Benevento
    (21, 3, 2002, 0x9ea62c, 0x9ea60c), // L'Aquila × Catania
    (21, 3, 2002, 0x9ea5a0, 0x9ea5d8), // Torres × Fermana
    (21, 3, 2002, 0x9ea620, 0x9ea5f8), // Avellino × Giulianova
    (21, 3, 2002, 0x9ea638, 0x9ea5e0), // Ascoli × Lodigiani
    (21, 3, 2002, 0x9ea5a8, 0x9ea5c4), // Taranto × Nocerina
    (21, 3, 2002, 0x9ea640, 0x9ea5d0), // Castel di Sangro × Pescara
    (21, 3, 2002, 0x9ea604, 0x9ea5bc), // Chieti × Sora
    (21, 3, 2002, 0x9ea5ec, 0x9ea594), // Lanciano × Viterbese
    (28, 3, 2002, 0x9ea5f8, 0x9ea638), // Giulianova × Ascoli
    (28, 3, 2002, 0x9ea5e0, 0x9ea620), // Lodigiani × Avellino
    (28, 3, 2002, 0x9ea60c, 0x9ea640), // Catania × Castel di Sangro
    (28, 3, 2002, 0x9ea594, 0x9ea604), // Viterbese × Chieti
    (28, 3, 2002, 0x9ea614, 0x9ea62c), // Benevento × L'Aquila
    (28, 3, 2002, 0x9ea5d8, 0x9ea5ec), // Fermana × Lanciano
    (28, 3, 2002, 0x9ea5c4, 0x9ea5a0), // Nocerina × Torres
    (28, 3, 2002, 0x9ea5bc, 0x9ea5a8), // Sora × Taranto
    (28, 3, 2002, 0x9ea5d0, 0x9ea5b0), // Pescara × Vis Pesaro
    (5, 4, 2002, 0x9ea604, 0x9ea614), // Chieti × Benevento
    (5, 4, 2002, 0x9ea620, 0x9ea60c), // Avellino × Catania
    (5, 4, 2002, 0x9ea62c, 0x9ea5d8), // L'Aquila × Fermana
    (5, 4, 2002, 0x9ea5ec, 0x9ea5f8), // Lanciano × Giulianova
    (5, 4, 2002, 0x9ea5a8, 0x9ea5e0), // Taranto × Lodigiani
    (5, 4, 2002, 0x9ea640, 0x9ea5c4), // Castel di Sangro × Nocerina
    (5, 4, 2002, 0x9ea5a0, 0x9ea5d0), // Torres × Pescara
    (5, 4, 2002, 0x9ea5b0, 0x9ea5bc), // Vis Pesaro × Sora
    (5, 4, 2002, 0x9ea638, 0x9ea594), // Ascoli × Viterbese
];

/// In the rehearsal (the comparer) the copy writes the rules and does not call virtual +0x3c (the round table, which
/// allocates).
pub(crate) static FRA_FIRST_RULES_DRY_RUN: AtomicBool = AtomicBool::new(false);

/// Writes the (offset, size, value) rules into the league and builds the round table via vtable +0x3c into +0xba
/// (skipped in dry run); returns 1.
pub(crate) unsafe fn fra_first_apply_league_rules(this: League, written: &[(usize, u8, u32)]) -> u32 {
    for &(d, t, v) in written {
        match t {
            1 => *((this.addr() + d) as *mut u8) = v as u8,
            2 => write_u16(this.addr() + d, v as u16),
            _ => write_u32(this.addr() + d, v),
        }
    }
    if !FRA_FIRST_RULES_DRY_RUN.load(Relaxed) {
        let rounds: unsafe extern "thiscall" fn(usize, u32, usize, usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(this.addr()) + comp_vtable::CREATE_SCHEDULE));
        let t = rounds(this.addr(), 0xffff_ffff, this.addr() + league::ROUND_COUNT, this.addr() + league::STAGE_ID, 0);
        this.set_round_dates(t);
    }
    1
}

/// League year (+0x40) is 2001.
pub(crate) unsafe fn is_2001_season(this: League) -> bool {
    (this.year() as u16) == 0x7d1
}

/// The rules common to the three French divisions.
///
/// 1 point for a draw (`+0xc3`), category 2 for the matches (`+0xc4`), national clubs (`+0x42` = 1), tie-breakers 1, 2
/// and 3 (`+0xc5`..`+0xc7`), no play-off (`+0xbf` = `+0xc0` = 0), the rule bits `+0xd9` = 0x83 (the league has a
/// champion, the top places are promotion places and the round order is split in half) and 3 substitutions (`+0x4a`).
pub(crate) fn common_rules() -> Vec<(usize, u8, u32)> {
    vec![(0xc3, 1, 1), (0xc4, 1, 2), (0x42, 1, 1), (0xc5, 1, 1), (0xc6, 1, 2), (0xc7, 1, 3), (0xbf, 1, 0), (0xc0, 1, 0), (0xd9, 2, 0x83), (0x4a, 1, 3)]
}

/// the top division: 2 rounds, 3 points for a win and 1 for a draw; nobody goes up; 2 go down in the 2001 season (18
/// clubs, the league grows to 20) and 3 afterwards; tie-breaks 1, 2 and 3 [codes]; 5 substitutes and 3 substitutions;
/// round order split in halves (+0xd9 = 0x83)
/// Original: `FraFirst::set_up_rules` (0x5bc410, fra_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fra_first_set_up_rules(this: usize) -> u32 {
    covered!("cqj_5 first division rules");
    fra_first_apply_league_rules(League(this), &fra_first_first_division_rules(this))
}

/// Rule writes of the French first division (relegation 2 in 2001, else 3).
pub(crate) unsafe fn fra_first_first_division_rules(this: usize) -> Vec<(usize, u8, u32)> {
    let mut v = common_rules();
    v.extend_from_slice(&[(0x3c, 2, 2), (0xc2, 1, 3), (0xab, 2, 0), (0xdb, 2, 0), (0xbe, 1, 0)]);
    let caem = if is_2001_season(League(this)) { 2 } else { 3 }; // cqj5: the first relegates 2 in 2001
    v.extend_from_slice(&[(0xc1, 1, caem), (0x49, 1, 5), (0x1c, 4, 0xffff_ffff), (0x52, 1, 2), (0x20, 4, read_usize(KEY_CLUB_COMP_FRENCH_SECOND_DIVISION) as u32)]);
    v
}

/// Rule writes of the French second division (promotion/relegation by season).
pub(crate) unsafe fn fra_first_second_division_rules(this: usize) -> Vec<(usize, u8, u32)> {
    let mut v = common_rules();
    v.extend_from_slice(&[(0x3c, 2, 2), (0xc2, 1, 3)]); // cqj5: the second gives 3 points per win
    let (sobem, caem) = if is_2001_season(League(this)) { (4, 2) } else { (3, 3) };
    v.extend_from_slice(&[(0xbe, 1, sobem), (0xc1, 1, caem), (0x1c, 4, read_usize(KEY_CLUB_COMP_FRENCH_FIRST_DIVISION) as u32), (0x52, 1, 2), (0x20, 4, read_usize(KEY_CLUB_COMP_FRENCH_NATIONAL) as u32), (0x49, 1, 5)]);
    v
}

/// Rule writes of the French National (third division).
pub(crate) unsafe fn national_division_rules(this: usize) -> Vec<(usize, u8, u32)> {
    let mut v = common_rules();
    v.extend_from_slice(&[(0x3c, 2, 2), (0xc2, 1, 3)]); // cqj5: o National joga 2 turnos
    let sobem = if is_2001_season(League(this)) { 4 } else { 3 };
    v.extend_from_slice(&[(0xbe, 1, sobem), (0xc1, 1, 4), (0x1c, 4, read_usize(KEY_CLUB_COMP_FRENCH_SECOND_DIVISION) as u32), (0x49, 1, 3), (0x20, 4, 0xffff_ffff), (0xa7, 2, 0xffff)]);
    v
}

/// Comparer for the three: original runs fully, then the copy in dry run on the restored range +0x1c..+0xec; the
/// written fields and the return must match.
pub(crate) unsafe fn fra_first_compare_league_rules(name: &str, this: League, written: Vec<(usize, u8, u32)>, original: impl FnOnce() -> u32, copy: impl FnOnce() -> u32) -> u32 {
    let band = [(this.addr() + league::UPPER_DIVISION_ID, 0xd0)];
    let before = crate::comparison::MemorySnapshot::read(&band);
    let r = original();
    let mo = crate::comparison::MemorySnapshot::read(&band);
    before.write_back();
    FRA_FIRST_RULES_DRY_RUN.store(true, Relaxed);
    let rr = crate::rng::pause_trace(copy);
    FRA_FIRST_RULES_DRY_RUN.store(false, Relaxed);
    let mr = crate::comparison::MemorySnapshot::read(&band);
    mo.write_back();
    let field = |m: &crate::comparison::MemorySnapshot, d: usize, t: u8| -> u32 {
        let b = &m.0[0].1[d - 0x1c..];
        match t {
            1 => b[0] as u32,
            2 => u16::from_le_bytes([b[0], b[1]]) as u32,
            _ => u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        }
    };
    let difs: Vec<(usize, u32, u32)> = written.iter().filter(|e| field(&mo, e.0, e.1) != field(&mr, e.0, e.1)).map(|e| (e.0, field(&mo, e.0, e.1), field(&mr, e.0, e.1))).collect();
    SCOREBOARD.record(difs.is_empty() && r == rr, || format!("{}({:#x}) original={} rust={} (offset, original, rust)={:x?}", name, this.addr(), r, rr, difs));
    r
}

/// The common body, with +0x3e already written: allocates the league table and fills rows with the division's clubs in
/// database order; returns whether it filled.
///
/// The table (malloc `exe::crt_malloc` of +0x3e × 0x3b; out of memory: the box of source file `arquivo` at line `linha` and
/// None); the clubs of [0xae23b4] (0x245 bytes, [0xae235c] of them) whose competition (+0x57, the id in its +0) is that
/// of global `g`, in database order, each in the next row (League::init_table_row `init_table_row`: thiscall(league, row, club,
/// 0, 0), ret 0x10), until full.
pub(crate) unsafe fn fra_first_fill_league_table(this: League, file: usize, row: u32, g: usize) -> Option<bool> {
    let t = exe::crt_malloc((this.club_count() as i32 as u32).wrapping_mul(0x3b));
    this.set_table(t);
    if t == 0 {
        show_error_at(file, row);
        return None;
    }
    let mut k: u8 = 0;
    let mut i: i16 = 0;
    let mut club = read_usize(G_CLUB_TABLE);
    while (i as i32) < read_usize(G_CLUB_COUNT) as i32 {
        let comp = read_usize(club + club::DIVISION);
        if comp != 0 && read_usize(comp) == read_usize(g) {
            let row = k; // cqj6: row k receives the k-th club of the division
            // simplification: the original pushes the row in eax with the high bits of the competition id; 0x687430 only reads
            // o byte.
            exe::league_init_table_row(this, row as u32, club, 0, 0);
            k = k.wrapping_add(1);
            if k as i8 as i16 == this.club_count() {
                break;
            }
        }
        i = i.wrapping_add(1);
        club = club.wrapping_add(club::SIZE);
    }
    Some(k as i8 as i16 == this.club_count())
}

/// Creates the French top-division table: 18 clubs in the 2001 season and 20 afterwards; prize fund of 200,000 per
/// place; TV pays 6,000,000 to each club.
///
/// `FraFirst::create_table()`: 18 clubs in the 2001 season (`.year()` = `0x7d1`) and 20 afterwards
/// (`KEY_CLUB_COMP_FRENCH_FIRST_DIVISION`), `.set_games_per_club()` = −1; once filled, the fund by the 200,000 share
/// and the TV money of 6,000,000 to each club; returns 1 (0 if it could not fill). Source `0x9ccb5c`, line `0x1d3`.
/// Original: `FraFirst::create_table` (0x5bc2b0, fra_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fra_first_create_table(this: usize) -> u32 {
    let this = League(this);
    let n: i16 = if (this.year() as u16) == 0x7d1 { 0x12 } else { 0x14 };
    this.set_club_count(n);
    this.set_games_per_club(0xffffu16 as i16);
    if fra_first_fill_league_table(this, 0x9ccb5c, 0x1d3, KEY_CLUB_COMP_FRENCH_FIRST_DIVISION) != Some(true) {
        return 0;
    }
    covered!("cqj_6 first division fixtures");
    set_prize_fund(this, 0x30d40);
    eng_prm_pay_tv_rights(this.addr(), 0x5b8d80, 0); // cqj6: the first division TV money
    1
}

/// The comparer of the three routines: the original allocates the table and pays the TV money (with a news item), so
/// only it runs; checked against a plan made beforehand.
///
/// The plan: the division's clubs in database order (up to `n`). Afterwards: +0x3e = `n`, the return value = 1 if the
/// plan filled up, the rows with the plan's clubs in order and, when full, +0xe1 and +0x28 as the routine writes them
/// (`cota`: the share fund and 1; None: 0 and 2).
pub(crate) unsafe fn fra_first_compare_league_table(name: &str, this: League, n: i16, g: usize, quota: Option<i32>, original: impl FnOnce() -> u32) -> u32 {
    let mut plan: Vec<usize> = Vec::new();
    let mut i: i32 = 0;
    while i < read_usize(G_CLUB_COUNT) as i32 && (plan.len() as i16) < n {
        let club = Club(read_usize(G_CLUB_TABLE) + (i as usize) * club::SIZE);
        let comp = club.division().addr();
        if comp != 0 && read_usize(comp) == read_usize(g) {
            plan.push(club.addr());
        }
        i += 1;
    }
    let r = original();
    let t = this.table();
    let mut same = r == (plan.len() as i16 == n) as u32 && this.club_count() == n && t != 0;
    let mut found: Vec<usize> = Vec::new();
    if same {
        found = (0..plan.len()).map(|k| read_usize(t + k * 0x3b)).collect();
        same = found == plan;
        if r == 1 {
            let e1 = this.prize_mode();
            let f = this.prize_fund();
            same = same
                && match quota {
                    Some(c) => {
                        e1 == 1 && f == exe::league_calc_prize_fund(this, c)
                    }
                    None => e1 == 2 && f == 0,
                };
        }
    }
    SCOREBOARD.record(same, || format!("{}({:#x}) original={} plan={:x?} table={:x?}", name, this.addr(), r, plan, found));
    r
}

/// the French first division schedule: in 2001/02, 34 rounds (18 clubs) from 31 July to 20 May; from 2002/03, 38 rounds
/// (20 clubs), with four extra dates in January and March (8 and 22 January, 4 and 18 March); nearly all with two
/// matches in TV slots (days 6, 4 or 1, slots 1 and 2); main stage only
/// Original: `FraFirst::create_schedule` (0x5bb690, fra_first.cpp, thiscall, ret 0x10).
pub(crate) unsafe extern "thiscall" fn fra_first_create_schedule(this: usize, stage: u32, rounds: *mut i16, extra: *mut i16, league: *mut i32) -> usize {
    let this = League(this);
    if stage as u8 != 0xff {
        return 0;
    }
    let year = this.year() as u16;
    let n: i16 = if year == 0x7d1 { 0x22 } else { 0x26 }; // cqo6: 34 rodadas em 2001, 38 depois
    if !league.is_null() {
        *league = 1;
    }
    *rounds = n;
    *extra = 0;
    let t = exe::crt_malloc((n as i32 * 0x41) as u32);
    if t == 0 {
        show_error_at(0x9ccb5c, 0xd1);
        return 0;
    }
    covered!("cqo_6 french first division calendar");
    let mut i: i16 = 0;
    for (so_38, r) in FRENCH_FIRST_DIVISION_ROUNDS.iter() {
        if *so_38 && n != 0x26 {
            continue;
        }
        ita_ser_a_set_league_rounds(t, year as u32, i as i32, core::slice::from_ref(r));
        i += 1;
    }
    if i != n {
        show_error_at(0x9ccb5c, 0x1b2);
    }
    t
}

/// The CFA and National exchange: the top CFA clubs go up to National (six in the 2001 turnover, four later) and the
/// clubs relegated from National go back to the CFA.
///
/// National is the competition object of [`KEY_CLUB_COMP_FRENCH_NATIONAL`] (`G_COMP_OBJECT_TABLE`). A list of
/// `G_CLUB_COUNT` × 4 bytes (`exe::crt_malloc`; out of memory, the box of fra_first.cpp line 0x28e and it returns)
/// takes, in club table order, every club with a division, a nation and a reserve division (`club::RESERVE_DIVISION`)
/// whose division has the id of [`KEY_CLUB_COMP_A_LOWER_DIVISION`] and whose reserve division has the id of
/// [`KEY_CLUB_COMP_FRENCH_CFA`] (the CFA clubs; the count is a word). With none, the list is freed and it returns.
/// Otherwise the list is sorted by reputation and shuffled in fours (`exe::comp_util_sort_and_shuffle_top_clubs`(list,
/// n, 4), cdecl) and its first clubs (6 when `.year()` is 2001, otherwise 4; not checked against the count, a defect of
/// the original when the CFA has fewer clubs [inference]) go up to National (League::move_club_to_division
/// `exe::league_move_club_to_division`, thiscall(this, club, National's competition record, 1), ret 0xc).
///
/// Then every National table row (`.club_count()`, a signed word; League::get_table_row `exe::league_get_table_row`)
/// with `league_table_row::STATUS` 3 sends its club down to the lower division (League::relegate_club_to_division
/// 0x6831a0, thiscall(this, club, the record of [`KEY_CLUB_COMP_A_LOWER_DIVISION`], 1), ret 0xc) with the CFA record
/// as its reserve division (`club::RESERVE_DIVISION`). The list is freed.
/// Original: `FraFirst::exchange_cfa_national_clubs` (0x5bc780, fra_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fra_first_exchange_cfa_national_clubs(this: usize) {
    let this = League(this);
    let national = League(comp_by_global(KEY_CLUB_COMP_FRENCH_NATIONAL));
    let list = exe::crt_malloc((read_i32(G_CLUB_COUNT) as u32).wrapping_mul(4));
    if list == 0 {
        show_error_at(0x9ccb5c, 0x28e);
        return;
    }
    let mut n = 0i16;
    let mut k = 0i32;
    while k < read_i32(G_CLUB_COUNT) {
        let c = Club(read_usize(G_CLUB_TABLE) + k as usize * club::SIZE);
        let (d, r) = (c.division().addr(), c.reserve_division().addr());
        if d != 0 && c.nation().addr() != 0 && r != 0 && read_u32(d) == read_u32(KEY_CLUB_COMP_A_LOWER_DIVISION) && read_u32(r) == read_u32(KEY_CLUB_COMP_FRENCH_CFA) {
            write_usize(list + n as usize * 4, c.addr());
            n = n.wrapping_add(1);
        }
        k += 1;
    }
    if n == 0 {
        exe::crt_free(list);
        return;
    }
    covered!("mwf_15 cfa up to national");
    exe::comp_util_sort_and_shuffle_top_clubs(list, n as u16 as u32, 4); // mwf15: the CFA clubs by reputation, shuffled in fours
    let up: i8 = if this.year() == 0x7d1 { 6 } else { 4 }; // six up in 2001, four later
    for t in 0..up.max(0) as usize {
        exe::league_move_club_to_division(this, read_usize(list + t * 4), comp_record_of_key(KEY_CLUB_COMP_FRENCH_NATIONAL), 1);
    }
    let mut i = 0i32;
    while i < national.club_count() as i32 {
        if read_u8(exe::league_get_table_row(national, i) + league_table_row::STATUS) == 3 {
            exe::league_relegate_club_to_division(this, read_usize(exe::league_get_table_row(national, i)), comp_record_of_key(KEY_CLUB_COMP_A_LOWER_DIVISION), 1);
            let cfa = comp_record_of_key(KEY_CLUB_COMP_FRENCH_CFA);
            write_usize(read_usize(exe::league_get_table_row(national, i)) + club::RESERVE_DIVISION, cfa);
        }
        i += 1;
    }
    exe::crt_free(list);
}

/// Comparer for `fra_first_exchange_cfa_national_clubs`: only the original runs (it draws, moves clubs and sends
/// news); afterwards every club in a National row marked relegated (status 3) must be in the lower division with the
/// CFA as its reserve division.
pub(crate) unsafe extern "thiscall" fn compare_fra_first_exchange_cfa_national_clubs(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_FRA_FIRST_EXCHANGE_CFA_NATIONAL_CLUBS)(this);
    let national = League(comp_by_global(KEY_CLUB_COMP_FRENCH_NATIONAL));
    let (lower, cfa) = (comp_record_of_key(KEY_CLUB_COMP_A_LOWER_DIVISION), comp_record_of_key(KEY_CLUB_COMP_FRENCH_CFA));
    let wrong: Vec<usize> = (0..national.club_count().max(0) as i32)
        .map(|i| exe::league_get_table_row(national, i))
        .filter(|&row| read_u8(row + league_table_row::STATUS) == 3)
        .map(|row| read_usize(row))
        .filter(|&c| read_usize(c + club::DIVISION) != lower || read_usize(c + club::RESERVE_DIVISION) != cfa)
        .collect();
    SCOREBOARD.record(wrong.is_empty(), || format!("fra_first_exchange_cfa_national_clubs({:#x}) relegated clubs not in the CFA: {:x?}", this, wrong));
}

/// The French season turnover, led by the First Division: promotion and relegation, the CFA and National exchange,
/// then the First Division rebuilt (next year, rules, 18 clubs, fixtures, order); the division tier of the National
/// clubs capped; the Second Division and National turned over; then the predicted positions, the board expectations
/// and the referee renewal; finally a CFA and a lower league object are built for the new year and destroyed at once.
///
/// `league::SEASON_CLOSED` = 0; the chain (virtual `league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN`,
/// thiscall(this, 0), ret 4); FraFirst::exchange_cfa_national_clubs (0x5bc780, thiscall, ret 0); the table freed
/// (League::free_table `exe::league_free_table`, thiscall(this, 0), ret 4); `.round_dates()` freed and zeroed; with
/// statistics, Comp_Stats::archive_season_and_reset (`exe::comp_stats_archive_season_and_reset`, thiscall(stats, 1), ret
/// 4); the year up by one (the stages are not touched). Then, each with its own box (fra_first.cpp, lines 0x245, 0x24c,
/// 0x252 and 0x259) when it returns 0: the rules (virtual `comp_vtable::SET_UP_RULES`), the table
/// (FraFirst::create_table 0x5bc2b0), the fixtures (League::create_fixtures `exe::league_create_fixtures`) and the order
/// (League::sort_table `exe::league_sort_table`, thiscall(this, 0), ret 4).
///
/// Then League::limit_club_division_tier (`exe::league_limit_club_division_tier`, thiscall(National, 1, 3, −3, 1), ret
/// 0x10) on National ([`KEY_CLUB_COMP_FRENCH_NATIONAL`]); the turnovers (virtual `comp_vtable::START_NEW_SEASON`) of the
/// Second Division ([`KEY_CLUB_COMP_FRENCH_SECOND_DIVISION`]) and of National, neither checked for null; the predicted
/// positions (virtual `comp_vtable::SET_PREDICTED_POSITIONS`) and `set_expectations_and_renew_officials`. Finally a FraCfa
/// (`exe::crt_operator_new` of 0xee; FraCfa::FraCfa `FN_FRACFA_FRACFA`, thiscall(p, year), ret 4) and a FraLower (0xee;
/// FraLower::FraLower `FN_FRALOWER_FRALOWER`) for the new `.year()`, each destroyed right away (virtual 0 with 1) when
/// it was built. Returns the referee renewal's eax (simplification: the original returns the eax of its last call; the
/// turnover's caller does not read it). After a box the copy returns 0.
/// Original: `FraFirst::start_new_season` (0x5bc4d0, fra_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn fra_first_start_new_season(this: usize) -> u32 {
    let this = League(this);
    this.set_season_closed(0);
    let chain: unsafe extern "thiscall" fn(usize, u32) -> u32 = core::mem::transmute(read_usize(read_usize(this.addr()) + league_vtable::PROCESS_PROMOTION_RELEGATION_CHAIN));
    chain(this.addr(), 0);
    exe::frafirst_exchange_cfa_national_clubs(this); // the CFA and National exchange
    exe::league_free_table(this, 0);
    let l = this.round_dates();
    if l != 0 {
        exe::crt_free(l);
        this.set_round_dates(0);
    }
    let stats = this.comp_stats();
    if stats != 0 {
        exe::comp_stats_archive_season_and_reset(stats, 1);
    }
    let a = this.year();
    this.set_year(a.wrapping_add(1)); // mwf15: the year of the French First Division
    covered!("mwf_15 french rollover");
    if bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_UP_RULES) == 0 {
        show_error_at(0x9ccb5c, 0x245);
        return 0;
    }
    if exe::frafirst_create_table(this) == 0 {
        show_error_at(0x9ccb5c, 0x24c);
        return 0;
    }
    if exe::league_create_fixtures(this) == 0 {
        show_error_at(0x9ccb5c, 0x252);
        return 0;
    }
    if exe::league_sort_table(this, 0) == 0 {
        show_error_at(0x9ccb5c, 0x259);
        return 0;
    }
    exe::league_limit_club_division_tier(comp_by_global(KEY_CLUB_COMP_FRENCH_NATIONAL), 1, 3, -3, 1);
    bra_nat_first_call_virtual_no_args(comp_by_global(KEY_CLUB_COMP_FRENCH_SECOND_DIVISION), comp_vtable::START_NEW_SEASON);
    bra_nat_first_call_virtual_no_args(comp_by_global(KEY_CLUB_COMP_FRENCH_NATIONAL), comp_vtable::START_NEW_SEASON);
    bra_nat_first_call_virtual_no_args(this.addr(), comp_vtable::SET_PREDICTED_POSITIONS);
    let r = set_expectations_and_renew_officials(this);
    let build = |ctor: usize| -> usize {
        let p = exe::crt_operator_new(0xee);
        if p == 0 {
            return 0;
        }
        let construct: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(ctor);
        construct(p, this.year() as u16 as u32)
    };
    let cfa = build(FN_FRACFA_FRACFA);
    let lower = build(FN_FRALOWER_FRALOWER);
    for o in [cfa, lower] {
        if o != 0 {
            let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(o)));
            destroy(o, 1);
        }
    }
    r
}

/// Comparer for `fra_first_start_new_season`: only the original runs (it moves clubs and rebuilds the French leagues);
/// the year must go up by one.
pub(crate) unsafe extern "thiscall" fn compare_fra_first_start_new_season(this: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize) -> u32>(IDX_FRA_FIRST_START_NEW_SEASON);
    compare_state_league_new_season("fra_first_start_new_season", League(this), || o(this))
}

/// A competition record of the club competition table by the id held in a key (`G_CLUB_COMP_TABLE` +
/// [key] × 0x6b).
pub(crate) unsafe fn comp_record_of_key(key: usize) -> usize {
    read_usize(G_CLUB_COMP_TABLE) + read_u32(key) as usize * 0x6b
}

/// Destroys the CFA placeholder comp of the French First Division (`drop_placeholder_comp` with the vtable 0x96a994).
/// Original: `FraCfaStubComp::~FraCfaStubComp` (0x5bb580, fra_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_fra_cfa_stub_comp(this: usize) {
    drop_placeholder_comp(this, 0x96a994);
}

/// The scalar deleting destructor of the CFA placeholder comp (`delete_through`).
/// Original: `FraCfaStubComp::scalar_deleting_destructor` (0x5bb560, fra_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_fra_cfa_stub_comp(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x5bb580)
}

/// Destroys the lower division placeholder comp of the French First Division (`drop_placeholder_comp` with the vtable
/// 0x96a904).
/// Original: `FraLowerStubComp::~FraLowerStubComp` (0x5bb5b0, fra_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_fra_lower_stub_comp(this: usize) {
    drop_placeholder_comp(this, 0x96a904);
}

/// The scalar deleting destructor of the lower division placeholder comp (`delete_through`).
/// Original: `FraLowerStubComp::scalar_deleting_destructor` (0x5bb590, fra_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_fra_lower_stub_comp(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x5bb5b0)
}

/// Destroys the French First Division: the vtable 0x96aa24 back, the table freed (`exe::league_free_table` with 0),
/// the round dates freed and cleared, the statistics destroyed, then the CFA placeholder comp (`cfa_marker`) and the
/// lower division placeholder comp (`lower_marker`) destroyed through their virtual slot 0 with 1 (both pointers left
/// as they are), then League::~League (`exe::drop_league`).
/// Original: `FraFirst::~FraFirst` (0x5bb5e0, fra_first.cpp, thiscall, ret 0).
pub(crate) unsafe extern "thiscall" fn drop_fra_first(this: usize) {
    let l = League(this);
    write_usize(this, 0x96aa24);
    exe::league_free_table(l, 0);
    if l.round_dates() != 0 {
        exe::crt_free(l.round_dates());
        l.set_round_dates(0);
    }
    delete_comp_stats(l.comp_stats());
    let first = FraFirst(this);
    delete_owned_comp(first.cfa_marker());
    delete_owned_comp(first.lower_marker());
    exe::drop_league(l);
}

/// The scalar deleting destructor of the French First Division (`delete_through`).
/// Original: `FraFirst::scalar_deleting_destructor` (0x5bb5c0, fra_first.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn delete_fra_first(this: usize, flags: u32) -> usize {
    delete_through(this, flags, 0x5bb5e0)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_fra_cfa_stub_comp(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_FRA_CFA_STUB_COMP)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_fra_cfa_stub_comp(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_FRA_CFA_STUB_COMP)(this, flags)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_fra_lower_stub_comp(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_FRA_LOWER_STUB_COMP)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_fra_lower_stub_comp(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_FRA_LOWER_STUB_COMP)(this, flags)
}

pub(crate) unsafe extern "thiscall" fn compare_drop_fra_first(this: usize) {
    original_fn::<unsafe extern "thiscall" fn(usize)>(IDX_DROP_FRA_FIRST)(this)
}

pub(crate) unsafe extern "thiscall" fn compare_delete_fra_first(this: usize, flags: u32) -> usize {
    original_fn::<unsafe extern "thiscall" fn(usize, u32) -> usize>(IDX_DELETE_FRA_FIRST)(this, flags)
}

/// Destroys an owned competition through its scalar deleting destructor (virtual slot 0) with 1, when there is one.
pub(crate) unsafe fn delete_owned_comp(comp: usize) {
    if comp != 0 {
        let destroy: unsafe extern "thiscall" fn(usize, u32) -> usize = core::mem::transmute(read_usize(read_usize(comp) + comp_vtable::SCALAR_DELETING_DESTRUCTOR));
        destroy(comp, 1);
    }
}

/// Destroys a placeholder comp: its vtable back, then Comp::~Comp (0x48c650, through its detour).
pub(crate) unsafe fn drop_placeholder_comp(this: usize, vtable: usize) {
    write_usize(this, vtable);
    let base: unsafe extern "thiscall" fn(usize) = core::mem::transmute(FN_COMP_DESTRUCTOR_COMP); // Comp::~Comp
    base(this);
}
