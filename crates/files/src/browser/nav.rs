//! Movement: the cursor keys and folding.

use super::*;

impl Browser {
    /// Runs one of this domain's commands by id.
    pub(super) fn run_nav_command(&mut self, id: &str) -> Outcome {
        if !ui::core::run_nav(&mut self.table, id) && id == "tree.collapse" {
            self.left();
        }
        Outcome::None
    }
}
