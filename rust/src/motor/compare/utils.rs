use super::*;

// The comparers of the routines in ../utils.rs.

/// Comparer for `utils_clear_temp_folder`.
pub(crate) unsafe extern "C" fn compare_utils_clear_temp_folder(default: u32) {
    original_fn::<unsafe extern "C" fn(u32)>(IDX_UTILS_CLEAR_TEMP_FOLDER as u32)(default)
}
