//! Text made safe for the shell.

/// Wraps `s` in single quotes for `sh`, so it is one word and cannot inject commands.
pub fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests;
