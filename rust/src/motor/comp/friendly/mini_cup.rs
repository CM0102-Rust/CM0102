use super::*;

/// Writes the mini cup's own data into its temporary file: the start date (8 bytes) and the tie rules word (2 bytes).
/// Returns the last fwrite's result.
/// Original: `MiniCup::save_extra_data` (0x7664c0, mini_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn mini_cup_save_extra_data(this: usize, file: usize) -> u32 {
    covered!("cx05_14 mini cup saved");
    exe::crt_fwrite(this + 0xb2, 8, 1, file); // cx05_14: the mini cup's start date
    exe::crt_fwrite(this + 0xba, 2, 1, file) // the tie rules word
}

pub(crate) unsafe extern "thiscall" fn compare_mini_cup_save_extra_data(this: usize, file: usize) -> u32 {
    original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_MINI_CUP_SAVE_EXTRA_DATA)(this, file)
}

/// Reads the mini cup's own data from its temporary file: the start date (8 bytes at +0xb2) and the tie rules word (2
/// bytes at +0xba); a short read shows the box (lines 0x13b and 0x143) and ends the game (`fatal_error_at`). Returns 1.
/// Original: `MiniCup::load_extra_data` (0x766380, mini_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn mini_cup_load_extra_data(this: usize, file: usize) -> u32 {
    if exe::crt_fread(this + 0xb2, 8, 1, file) != 1 { // cx05_15: the mini cup's start date
        fatal_error_at(0xa5ab00, 0x13b);
    }
    if exe::crt_fread(this + 0xba, 2, 1, file) != 1 {
        fatal_error_at(0xa5ab00, 0x143);
    }
    covered!("cx05_15 mini cup loaded");
    1
}

pub(crate) unsafe extern "thiscall" fn compare_mini_cup_load_extra_data(this: usize, file: usize) -> u32 {
    let o = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> u32>(IDX_MINI_CUP_LOAD_EXTRA_DATA);
    compare_cup_extra_data_load("mini_cup_load_extra_data", this, file, &[(0xb2, 0xa)], || o(this, file), || mini_cup_load_extra_data(this, file))
}

/// Builds a mini cup from the saved game: Cup::Cup (`exe::new_cup`), the start date (+0xb2) constructed
/// (`exe::date_date_54a110`), the mini cup's vtable 0x96d8ac, the competition record and the cup's state read from its
/// temporary file (`exe::cup_load_from_disk`(this, 1); the result is not read). Returns this.
/// Original: `MiniCup::MiniCup` (0x765e30, mini_cup.cpp, thiscall, ret 4).
pub(crate) unsafe extern "thiscall" fn load_mini_cup(this: usize, record: usize) -> usize {
    let this = League(this);
    exe::new_cup(this);
    exe::date_date_54a110(this.addr() + 0xb2); // the start date
    write_usize(this.addr(), 0x96d8ac); // the mini cup's vtable
    write_usize(this.addr() + league::COMPETITION, record); // cx05_16: the mini cup's competition record
    covered!("cx05_16 mini cup loaded");
    exe::cup_load_from_disk(this, 1);
    this.addr()
}

/// Comparers of the two loaders: they read the temporary file and allocate (they cannot run twice); only the original
/// runs, then the plan: this, the vtable and the record.
pub(crate) unsafe extern "thiscall" fn compare_load_mini_cup(this: usize, record: usize) -> usize {
    let this = League(this);
    let r = original_fn::<unsafe extern "thiscall" fn(usize, usize) -> usize>(IDX_LOAD_MINI_CUP)(this.addr(), record);
    let ok = r == this.addr() && read_usize(this.addr()) == 0x96d8ac && this.competition().addr() == record;
    SCOREBOARD.record(ok, || format!("load_mini_cup({:#x}): vtable {:#x}", this.addr(), read_usize(this.addr())));
    r
}
