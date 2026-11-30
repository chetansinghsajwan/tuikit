//! Movement along the rows of a list, shared by every tool: the `Navigable` trait and the `nav.*`
//! commands that run on it.

/// Movement along the rows of a list. The app runner gives an app that offers it the shared
/// `nav.*` commands (and their keys) without the app declaring them.
pub trait Navigable {
    /// Moves the cursor by `delta` rows, stopping at the first and the last.
    fn move_by(&mut self, delta: isize);

    /// How many rows a page move covers.
    fn page_row_count(&self) -> usize;

    /// Moves to the first row.
    fn move_to_top(&mut self);

    /// Moves to the last row.
    fn move_to_bottom(&mut self);

    /// How many rows `nav.up_step` and `nav.down_step` move.
    fn step_size(&self) -> usize {
        5
    }
}

/// Carries out the shared movement `id` (a `nav.*` command) on `nav`; false when `id` is not one. The
/// runner runs it on the app's `Navigable`; a panel with its own command dispatch (hosted by an
/// editor) runs it on its `Table`, so no panel repeats the movement.
pub fn run_nav(nav: &mut dyn Navigable, id: &str) -> bool {
    let page = nav.page_row_count().max(1) as isize;
    let step = nav.step_size().max(1) as isize;
    match id {
        "nav.up" => nav.move_by(-1),
        "nav.down" => nav.move_by(1),
        "nav.up_step" => nav.move_by(-step),
        "nav.down_step" => nav.move_by(step),
        "nav.page_up" => nav.move_by(-page),
        "nav.page_down" => nav.move_by(page),
        "nav.top" => nav.move_to_top(),
        "nav.bottom" => nav.move_to_bottom(),
        _ => return false,
    }
    true
}
