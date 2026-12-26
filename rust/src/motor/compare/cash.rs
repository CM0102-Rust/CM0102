use super::*;

// The comparers of the routines in ../cash.rs.

/// Comparer for `swap_bytes_16_array`.
pub(crate) unsafe extern "C" fn compare_swap_bytes_16_array(p: u32, count: u32) {
    let o = original_fn::<unsafe extern "C" fn(u32, u32)>(IDX_SWAP_BYTES_16_ARRAY as u32);
    if p == 0 || count == 0 || count > 0x1000 {
        return o(p, count);
    }
    let (_, _, igual, _, _) = crate::comparison::side_by_side(&[(p as usize as u32, (2 * count as u32) as usize as u32)], || o(p, count), || swap_bytes_16_array(p, count));
    SCOREBOARD.record(igual, || format!("swap_bytes_16_array({:x}, {})", p, count));
}

/// Comparador: lado a lado no vetor.
pub(crate) unsafe extern "C" fn compare_swap_bytes_32_array(p: u32, count: u32) {
    let o = original_fn::<unsafe extern "C" fn(u32, u32)>(IDX_SWAP_BYTES_32_ARRAY as u32);
    if p == 0 || count == 0 || count > 0x1000 {
        return o(p, count);
    }
    let (_, _, igual, _, _) = crate::comparison::side_by_side(&[(p as usize as u32, (4 * count as u32) as usize as u32)], || o(p, count), || swap_bytes_32_array(p, count));
    SCOREBOARD.record(igual, || format!("swap_bytes_32_array({:x}, {})", p, count));
}
