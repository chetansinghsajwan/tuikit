//! The `erd` binary: entity-relationship diagrams of the types in the toolkit's libraries. It
//! reads each crate's source (no compiling, so it runs on stable Rust), takes every public struct,
//! enum, trait and type alias, and draws arrows for what a field or variant holds, what a type
//! implements, what a trait extends and what converts into what, all within the same crate. The
//! API docs publish the pictures next to rustdoc's pages (`task doc`).

mod discover;
mod dot;
mod error;
mod front;
mod link;
mod model;
mod page;
mod render;
mod scan;
mod style;
mod types;

#[cfg(test)]
mod tests;

use clap::Parser;
use error::Error;
use model::Kind;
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

    /// Also write the front page of the docs here: every crate grouped as libraries, panels and
    /// tools, with links to its API and its diagram.
    #[arg(long)]
    front_page: Option<PathBuf>,

    /// What to write. `html` is the interactive page; `svg` and `png` need Graphviz (`dot`).
    #[arg(long, short, value_enum, default_value = "html")]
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

/// Draws every library found under the paths and writes the page that lists them. Every crate is
/// read first, so a crate's types can point at the types of the crates it depends on.
fn run(cli: Cli) -> Result<(), Error> {
    fs::create_dir_all(&cli.out).map_err(|source| Error::io(&cli.out, source))?;

    let mut libraries = Vec::new();

    for root in &cli.paths {
        libraries.extend(discover::libraries(root)?);
    }

    let crates = libraries
        .iter()
        .map(|library| {
            let dependencies = discover::dependency_lib_names(library, &libraries);
            scan::scan_crate(library, dependencies, cli.all)
        })
        .collect::<Result<Vec<_>, _>>()?;

    let links = link::link_all(&crates);
    let mut entries = Vec::new();

    for (krate, links) in crates.iter().zip(&links) {
        if krate.nodes.is_empty() {
            eprintln!("erd: {} has no types to draw, skipped", krate.name);
            continue;
        }

        for warning in &links.warnings {
            eprintln!("erd: {}: {warning}", krate.name);
        }

        let diagram = if cli.format == Format::Html {
            page::Diagram::Interactive(dot::render_interactive(krate, links))
        } else {
            let text = dot::render(krate, links);
            let picture = render::write(&cli.out, &krate.name, &text, cli.format)?;
            page::Diagram::File(file_name(&picture))
        };

        let functions = krate.nodes.iter().filter(|node| node.kind == Kind::Functions);

        entries.push(page::Entry {
            name: krate.name.clone(),
            category: krate.category,
            diagram,
            function_count: functions.clone().map(|node| node.members.len()).sum(),
            type_count: krate.nodes.len() - functions.count(),
            arrow_count: links.edges.len(),
        });
    }

    if matches!(cli.format, Format::Svg | Format::Html) {
        page::write_index(&cli.out, &entries)?;
    }

    if let Some(front_page) = &cli.front_page {
        let drawn = entries.iter().map(|entry| entry.name.clone()).collect();
        front::write(front_page, &crates, &drawn)?;
    }

    println!("erd: drew {} crates into {}", entries.len(), cli.out.display());
    Ok(())
}

/// The last part of a path, as text.
fn file_name(path: &std::path::Path) -> String {
    path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default()
}
