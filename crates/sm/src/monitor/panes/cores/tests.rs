//! Tests for the layout of the core graphs.

use super::*;

#[test]
fn no_cores_make_no_grid() {
    assert!(CoreGrid::fit(140, 60, 0).is_none());
}

#[test]
fn a_short_pane_falls_back_to_bars() {
    assert!(CoreGrid::fit(138, 10, 14).is_none());
}

#[test]
fn a_tall_pane_gives_every_core_a_graph_under_its_header() {
    let grid = CoreGrid::fit(138, 56, 14).expect("room for graphs");
    assert_eq!(grid.columns, 4);
    assert_eq!(grid.row_count, 4);
    assert!(grid.cell_height >= LEAST_CELL_HEIGHT);
}

#[test]
fn the_whole_machine_graph_keeps_its_rows() {
    for height in 10..80 {
        if let Some(grid) = CoreGrid::fit(138, height, 14) {
            assert!(height >= grid.height() + 1 + LEAST_MAIN_ROWS, "{height} rows");
        }
    }
}
