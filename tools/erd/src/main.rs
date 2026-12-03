//! The `erd` binary: entity-relationship diagrams of the types in the toolkit's libraries. It
//! reads each crate's source (no compiling, so it runs on stable Rust), takes every public struct,
//! enum, trait and type alias, and draws arrows for what a field or variant holds, what a type
//! implements, what a trait extends and what converts into what, all within the same crate. The
//! API docs publish the pictures next to rustdoc's pages (`task doc`).

mod discover;
mod dot;
mod error;
mod link;
mod model;
mod page;
mod render;
mod scan;
mod types;

#[cfg(test)]
mod tests;

use clap::Parser;
use error::Error;
use render::Format;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

/// Draw the types of every library crate below the given folders.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// A library crate, or a folder to search for them (`crates`).
    #[arg(required = true)]
    paths: Vec<PathBuf>,

    /// Where the diagrams and `index.html` go.
    #[arg(long, short, default_value = "target/doc/erd")]
    out: PathBuf,

    /// What to write. `svg` and `png` need Graphviz (`dot`).
    #[arg(long, short, value_enum, default_value = "svg")]
    format: Format,

    /// Also draw the types that are not `pub`.
    #[arg(long)]
    all: bool,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("erd: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Draws every library found under the paths and writes the page that lists them.
fn run(cli: Cli) -> Result<(), Error> {
    fs::create_dir_all(&cli.out).map_err(|source| Error::io(&cli.out, source))?;

    let mut entries = Vec::new();

    for root in &cli.paths {
        for library in discover::libraries(root)? {
            let krate = scan::scan_crate(&library.dir, &library.name, cli.all)?;

            if krate.nodes.is_empty() {
                eprintln!("erd: {} has no types to draw, skipped", krate.name);
                continue;
            }

            let links = link::link(&krate);

            for warning in &links.warnings {
                eprintln!("erd: {}: {warning}", krate.name);
            }

            let text = dot::render(&krate, &links);
            let picture = render::write(&cli.out, &krate.name, &text, cli.format)?;

            entries.push(page::Entry {
                name: krate.name.clone(),
                file: file_name(&picture),
                type_count: krate.nodes.len(),
                arrow_count: links.edges.len(),
            });
        }
    }

    if cli.format == Format::Svg {
        page::write_index(&cli.out, &entries)?;
    }

    println!("erd: drew {} crates into {}", entries.len(), cli.out.display());
    Ok(())
}

/// The last part of a path, as text.
fn file_name(path: &std::path::Path) -> String {
    path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default()
}
