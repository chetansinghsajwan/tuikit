//! Tests for the layout of the graph grid.

use super::*;

#[test]
fn no_cells_make_no_grid() {
    assert!(Grid::fit(140, 60, 0).is_none());
}

#[test]
fn too_little_height_makes_no_grid() {
    assert!(Grid::fit(138, 6, 14).is_none());
}

#[test]
fn a_tall_area_gives_every_cell_a_graph_under_its_header() {
    let grid = Grid::fit(138, 52, 14).expect("room for graphs");
    assert_eq!(grid.columns, 4);
    assert_eq!(grid.row_count, 4);
    assert!(grid.cell_height >= LEAST_CELL_HEIGHT);
}

#[test]
fn the_grid_never_takes_more_than_the_height_it_was_given() {
    for height in 0..80 {
        if let Some(grid) = Grid::fit(138, height, 14) {
            assert!(grid.height() <= height, "{height} rows");
        }
    }
}

#[test]
fn a_narrow_area_still_has_the_least_columns() {
    let grid = Grid::fit(10, 40, 4).expect("room");
    assert_eq!(grid.columns, LEAST_COLUMNS);
}
