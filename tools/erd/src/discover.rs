//! Finding the library crates below a folder, so the task passes `crates` and does not list them.

use crate::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

/// A library crate: the folder holding its `Cargo.toml` and the name to draw it under.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Library {
    pub(crate) name: String,

    pub(crate) dir: PathBuf,
}

/// The libraries at or below `root`: every folder with a `Cargo.toml` and a `src/lib.rs`.
pub(crate) fn libraries(root: &Path) -> Result<Vec<Library>, Error> {
    let mut found = Vec::new();
    visit(root, &mut found)?;
    Ok(found)
}

/// Adds `dir` if it is a library, then looks in the folders below it.
fn visit(dir: &Path, found: &mut Vec<Library>) -> Result<(), Error> {
    let manifest = dir.join("Cargo.toml");

    if manifest.is_file() && dir.join("src").join("lib.rs").is_file() {
        let text = fs::read_to_string(&manifest).map_err(|source| Error::io(&manifest, source))?;
        let fallback = dir.file_name().map(|name| name.to_string_lossy().to_string());
        let name = package_name(&text).or(fallback).unwrap_or_default();
        found.push(Library { name, dir: dir.to_path_buf() });
    }

    let mut children: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|source| Error::io(dir, source))?
        .map(|entry| entry.map(|entry| entry.path()).map_err(|source| Error::io(dir, source)))
        .collect::<Result<_, _>>()?;
    children.sort();

    for child in children {
        let name = child.file_name().and_then(|name| name.to_str()).unwrap_or_default();
        let skipped = name.starts_with('.') || matches!(name, "src" | "target" | "tests");

        if child.is_dir() && !skipped {
            visit(&child, found)?;
        }
    }

    Ok(())
}

/// The package name in a manifest without the `tuikit-` every package has: `tuikit-ui` is `ui`.
fn package_name(manifest: &str) -> Option<String> {
    let mut in_package = false;

    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            in_package = line == "[package]";
        } else if in_package && let Some(rest) = line.strip_prefix("name") {
            let name = rest.trim_start().strip_prefix('=')?.trim().trim_matches('"');
            return Some(name.strip_prefix("tuikit-").unwrap_or(name).to_string());
        }
    }

    None
}
