use super::*;

// The comparers of the routines in ../area.rs.

/// Comparer for `area_layout`.
pub(crate) unsafe extern "thiscall" fn compare_area_layout(area: u32) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32)>(IDX_AREA_LAYOUT as u32);
    let marks = read_u32(area + area_fields::FLAGS);
    let columns = read_u8(area + area_fields::COLUMN_COUNT);
    let rows = read_u8(area + area_fields::ROW_COUNT);
    if marks & area_fields_flags::GRID_ONLY == 0 && columns != 0 && (columns > 30 || (rows != 0 && rows > 30)) || too_long_a_popup(area) {
        return o(area);
    }
    let mut reg = vec![(area, 0xbf1), (G_ACTIVE_AREA_SCROLLBAR, 4)];
    let owner = read_i16(area + area_fields::OWNER_ITEM);
    if owner != -1 {
        reg.push((area_item_at(read_usize(area + area_fields::ITEMS), owner) + guio::POPUP_AREA_INDEX, 2));
    }
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(&reg, || o(area), || area_layout(area));
    SCOREBOARD.record(igual, || format!("area_layout {:#x}: differences em {:?}", area, first_differences(&mo, &mr)));
}

/// Comparer for `init`.
pub(crate) unsafe extern "thiscall" fn compare_init(
    area: u32, areas: u32, items: u32, index: u32, x1: i32, y1: i32, x2: i32, y2: i32, columns: u32,
    weights_columns: u32, rows: u32, weights_rows: u32, marks: u32, colour: u32, owner: u32,
) {
    let o = original_fn::<unsafe extern "thiscall" fn(u32, u32, u32, u32, i32, i32, i32, i32, u32, u32, u32, u32, u32, u32, u32)>(IDX_INIT as u32);
    let reg = [(area, 0xbcb + 0xff)];
    let (_, _, igual, mo, mr) = crate::comparison::side_by_side(
        &reg,
        || o(area, areas, items, index, x1, y1, x2, y2, columns, weights_columns, cap_area_rows(rows), weights_rows, marks, colour, owner),
        || init(area, areas, items, index, x1, y1, x2, y2, columns, weights_columns, rows, weights_rows, marks, colour, owner),
    );
    SCOREBOARD.record(igual, || format!("init {:#x}: differences em {:?}", area, first_differences(&mo, &mr)));
}

/// Comparer for `draw`.
pub(crate) unsafe extern "thiscall" fn compare_draw(area: u32, redraw: u32) {
    original_fn::<unsafe extern "thiscall" fn(u32, u32)>(IDX_DRAW as u32)(area, redraw)
}
