//! Tests for the room the core graphs get.

use super::*;

#[test]
fn a_short_pane_falls_back_to_bars() {
    assert!(core_grid(138, 10, 14).is_none());
}

#[test]
fn the_whole_machine_graph_keeps_its_rows() {
    for height in 10..80 {
        if let Some(grid) = core_grid(138, height, 14) {
            assert!(height >= grid.height() + ROWS_ABOVE, "{height} rows");
        }
    }
}
