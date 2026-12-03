//! Finding the library crates below a folder, so the task passes `crates` and does not list them.

use crate::error::Error;
use crate::model::Category;
use std::fs;
use std::path::{Path, PathBuf};

/// A library crate: where it is, and the names it goes by.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Library {
    /// The name to draw it under: the package name without `tuikit-`.
    pub(crate) name: String,

    /// The package name in `Cargo.toml` (`tuikit-ui`), which other crates list as a dependency.
    pub(crate) package: String,

    /// The name code uses to reach it (`ui`): `[lib] name`, else the package name with `_`.
    pub(crate) lib_name: String,

    pub(crate) dir: PathBuf,

    pub(crate) category: Category,

    /// The packages it depends on.
    pub(crate) dependencies: Vec<String>,
}

/// The libraries at or below `root`: every folder with a `Cargo.toml` and a `src/lib.rs`.
pub(crate) fn libraries(root: &Path) -> Result<Vec<Library>, Error> {
    let mut found = Vec::new();
    visit(root, &mut found)?;
    Ok(found)
}

/// The `lib_name` of each library of `all` that `library` depends on.
pub(crate) fn dependency_lib_names(library: &Library, all: &[Library]) -> Vec<String> {
    all.iter()
        .filter(|other| library.dependencies.contains(&other.package))
        .map(|other| other.lib_name.clone())
        .collect()
}

/// Adds `dir` if it is a library, then looks in the folders below it.
fn visit(dir: &Path, found: &mut Vec<Library>) -> Result<(), Error> {
    let manifest = dir.join("Cargo.toml");

    if manifest.is_file() && dir.join("src").join("lib.rs").is_file() {
        found.push(read_library(dir, &manifest)?);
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

/// The names and dependencies a library's `Cargo.toml` gives it.
fn read_library(dir: &Path, manifest: &Path) -> Result<Library, Error> {
    let text = fs::read_to_string(manifest).map_err(|source| Error::io(manifest, source))?;
    let table: toml::Table =
        text.parse().map_err(|source| Error::Manifest { path: manifest.to_path_buf(), source })?;

    let fallback = dir.file_name().map(|name| name.to_string_lossy().to_string());
    let package = table
        .get("package")
        .and_then(|package| package.get("name"))
        .and_then(toml::Value::as_str)
        .map(str::to_string)
        .or(fallback)
        .unwrap_or_default();

    let lib_name = table
        .get("lib")
        .and_then(|lib| lib.get("name"))
        .and_then(toml::Value::as_str)
        .map_or_else(|| package.replace('-', "_"), str::to_string);

    let dependencies = table
        .get("dependencies")
        .and_then(toml::Value::as_table)
        .map(|dependencies| dependencies.keys().cloned().collect())
        .unwrap_or_default();

    let name = package.strip_prefix("tuikit-").unwrap_or(&package).to_string();

    Ok(Library {
        name,
        package,
        lib_name,
        dir: dir.to_path_buf(),
        category: category_of(dir),
        dependencies,
    })
}

/// The group a crate belongs to, from where it sits: below `tools` it is a tool, below `panels` a
/// panel, anywhere else a library.
pub(crate) fn category_of(dir: &Path) -> Category {
    let below = |name: &str| dir.components().any(|part| part.as_os_str() == name);

    if below("tools") {
        Category::Tool
    } else if below("panels") {
        Category::Panel
    } else {
        Category::Library
    }
}
