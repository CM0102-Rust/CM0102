use super::*;

// Unaligned memory access for the game's records, one function per type (stage 4 of the reorganisation:
// they replace the copies each batch item used to carry).

pub unsafe fn read_f64(a: u32) -> f64 {
    core::ptr::read_unaligned(a as *const f64)
}

pub unsafe fn read_i16(a: u32) -> i16 {
    core::ptr::read_unaligned(a as *const i16)
}

pub unsafe fn read_i16_as_i32(a: u32) -> i32 {
    core::ptr::read_unaligned(a as *const i16) as i32
}

pub unsafe fn read_i32(a: u32) -> i32 {
    core::ptr::read_unaligned(a as *const i32)
}

pub unsafe fn read_i8(a: u32) -> i8 {
    core::ptr::read_unaligned(a as *const i8)
}

pub unsafe fn read_i8_as_i32(a: u32) -> i32 {
    core::ptr::read_unaligned(a as *const i8) as i32
}

pub unsafe fn read_u16(a: u32) -> u16 {
    core::ptr::read_unaligned(a as *const u16)
}

pub unsafe fn read_u32(a: u32) -> u32 {
    core::ptr::read_unaligned(a as *const u32)
}

pub unsafe fn read_u8(a: u32) -> u8 {
    core::ptr::read_unaligned(a as *const u8)
}

pub unsafe fn read_usize(a: u32) -> u32 {
    core::ptr::read_unaligned(a as *const u32)
}

pub unsafe fn write_f64(a: u32, v: f64) {
    core::ptr::write_unaligned(a as *mut f64, v);
}

pub unsafe fn write_i16(a: u32, v: i16) {
    core::ptr::write_unaligned(a as *mut i16, v);
}

pub unsafe fn write_i8(a: u32, v: i8) {
    core::ptr::write_unaligned(a as *mut i8, v);
}

pub unsafe fn write_u16(a: u32, v: u16) {
    core::ptr::write_unaligned(a as *mut u16, v);
}

pub unsafe fn write_u16_at(o: u32, d: u32, v: u16) {
    core::ptr::write_unaligned((o + d) as *mut u16, v);
}

pub unsafe fn write_u32(a: u32, v: u32) {
    core::ptr::write_unaligned(a as *mut u32, v);
}

pub unsafe fn write_u32_at(o: u32, d: u32, v: u32) {
    core::ptr::write_unaligned((o + d) as *mut u32, v);
}

pub unsafe fn write_u8(a: u32, v: u8) {
    core::ptr::write_unaligned(a as *mut u8, v);
}

pub unsafe fn write_u8_at(o: u32, d: u32, v: u8) {
    core::ptr::write_unaligned((o + d) as *mut u8, v);
}

pub unsafe fn write_usize(a: u32, v: u32) {
    core::ptr::write_unaligned(a as *mut u32, v);
}

pub unsafe fn read_f32(a: u32) -> f32 {
    core::ptr::read_unaligned(a as *const f32)
}

pub unsafe fn write_i32(a: u32, v: i32) {
    core::ptr::write_unaligned(a as *mut i32, v);
}

#[inline(always)]
pub unsafe fn write_f32(a: u32, v: f32) {
    core::ptr::write_unaligned(a as *mut f32, v);
}

#[inline(always)]
pub unsafe fn read_i64(a: u32) -> i64 {
    core::ptr::read_unaligned(a as *const i64)
}

#[inline(always)]
pub unsafe fn write_i64(a: u32, v: i64) {
    core::ptr::write_unaligned(a as *mut i64, v);
}

#[inline(always)]
pub unsafe fn read_u64(a: u32) -> u64 {
    core::ptr::read_unaligned(a as *const u64)
}

#[inline(always)]
pub unsafe fn write_u64(a: u32, v: u64) {
    core::ptr::write_unaligned(a as *mut u64, v);
}

/// The club at index `i` of the game's club table (`G_CLUB_TABLE`, `club::SIZE` bytes each). No bounds check and
/// 32-bit wrapping, like the original's inline arithmetic.
///
/// Index −1 ("no club" in the news slots and offers) gives `NO_CLUB`, a zeroed record, instead of the 0x245 bytes
/// before the table: in the original that memory is the heap block before it and reads as harmless values, while in
/// the standalone exe the table can start a memory region and the page before it is unmapped (the crashes of the offer
/// and completed-transfer news, 18/12/2026).
#[inline(always)]
pub unsafe fn club_at(i: i32) -> Club {
    if i == -1 {
        return Club(no_club());
    }
    Club(read_usize(G_CLUB_TABLE).wrapping_add((i as u32).wrapping_mul(club::SIZE)))
}

/// The zeroed club record behind index −1 (see `club_at`).
pub fn no_club() -> u32 {
    static mut NO_CLUB: [u8; 0x248] = [0; 0x248];
    unsafe { core::ptr::addr_of_mut!(NO_CLUB) as u32 }
}

/// The person with id `id` in the game's person table (`G_STAFF_TABLE`, `staff::SIZE` bytes each). No bounds check
/// and 32-bit wrapping, like the original's inline arithmetic.
#[inline(always)]
pub unsafe fn staff_at(id: i32) -> Staff {
    Staff(read_usize(G_STAFF_TABLE).wrapping_add((id as u32).wrapping_mul(staff::SIZE)))
}

/// The two dwords of a double, for the routines with an argument list (`sprintf`, `langlib_sprintf`): the low one, then
/// `high_word`. They read the list as dwords; in the 64-bit build a double given whole would take one place of it, not two.
pub(crate) fn low_word(x: f64) -> u32 {
    x.to_bits() as u32
}

/// See `low_word`.
pub(crate) fn high_word(x: f64) -> u32 {
    (x.to_bits() >> 32) as u32
}
