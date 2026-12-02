//! `mdexport file.md [-o out.pdf] [options]`: a Markdown file (or `-` for stdin) as a PDF.
//!
//! Options: `--base dir` (where images are looked for), `--paper a4|letter`, `--margin cm`, `--font name`,
//! `--mono name`, `--size pt`, `--no-justify`, `--no-numbers`; `--typst` prints the Typst markup, `--fonts`
//! lists the usable font families, `--defaults` shows the settings as `key=value` lines.

use clap::Parser;
use mdexport::{Export, Settings};
use std::path::PathBuf;
use std::process::ExitCode;

/// Markdown to PDF through Typst. The options override the saved settings (`--defaults` shows
/// them).
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// The Markdown file to export, or `-` for standard input.
    #[arg(required_unless_present_any = ["fonts", "defaults"])]
    input: Option<PathBuf>,

    /// Where the PDF goes (default: the input with a `.pdf` extension, or `out.pdf` for stdin).
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,

    /// Print the Typst markup instead of writing a PDF.
    #[arg(long)]
    typst: bool,

    /// The folder images are looked for in (default: the input's folder).
    #[arg(long, value_name = "DIR")]
    base: Option<PathBuf>,

    /// The paper size: `a4` or `letter`.
    #[arg(long)]
    paper: Option<String>,

    /// The page margin in centimeters.
    #[arg(long, value_name = "CM")]
    margin: Option<f32>,

    /// The text font family.
    #[arg(long, value_name = "NAME")]
    font: Option<String>,

    /// The monospace font family, for code.
    #[arg(long, value_name = "NAME")]
    mono: Option<String>,

    /// The text size in points.
    #[arg(long, value_name = "PT")]
    size: Option<f32>,

    /// Leave the text ragged on the right instead of justified.
    #[arg(long)]
    no_justify: bool,

    /// Leave the page numbers out.
    #[arg(long)]
    no_numbers: bool,

    /// List the usable font families and exit.
    #[arg(long, conflicts_with = "defaults")]
    fonts: bool,

    /// Show the settings as `key=value` lines and exit.
    #[arg(long)]
    defaults: bool,
}

impl Cli {
    /// The saved settings with the options given on the command line laid over them.
    fn settings(&self) -> Settings {
        let mut settings = Settings::load().unwrap_or_else(|e| {
            eprintln!("mdexport: {e}");
            Settings::default()
        });

        if let Some(paper) = &self.paper {
            settings.paper = paper.clone();
        }
        if let Some(margin) = self.margin {
            settings.margin_cm = margin;
        }
        if let Some(font) = &self.font {
            settings.font = font.clone();
        }
        if let Some(mono) = &self.mono {
            settings.mono = mono.clone();
        }
        if let Some(size) = self.size {
            settings.size_pt = size;
        }
        if self.no_justify {
            settings.justify = false;
        }
        if self.no_numbers {
            settings.page_numbers = false;
        }

        settings
    }
}

/// Reads the command line over the saved settings, then writes the PDF (or the Typst markup, the
/// font list or the defaults when asked) and sets the exit code.
fn main() -> ExitCode {
    let cli = Cli::parse();
    let s = cli.settings();

    if cli.fonts {
        for f in mdexport::font_families() {
            println!("{f}");
        }
        return ExitCode::SUCCESS;
    }
    if cli.defaults {
        print!("{}", s.lines());
        return ExitCode::SUCCESS;
    }

    let Some(input) = cli.input else {
        return ExitCode::from(2);
    };
    let (output, base_dir, typst) = (cli.output, cli.base, cli.typst);

    let stdin = input.as_os_str() == "-";
    let read = if stdin {
        std::io::read_to_string(std::io::stdin())
    } else {
        std::fs::read_to_string(&input)
    };
    let text = match read {
        Ok(t) => t,
        Err(e) => {
            eprintln!("mdexport: {}: {e}", input.display());
            return ExitCode::FAILURE;
        }
    };
    let base = base_dir.or_else(|| {
        input
            .parent()
            .map(|p| if p.as_os_str().is_empty() { PathBuf::from(".") } else { p.to_path_buf() })
    });
    if typst {
        print!("{}", mdexport::typst_source_with(&text, base.as_deref(), &s));
        return ExitCode::SUCCESS;
    }
    let out = output.unwrap_or_else(|| {
        if stdin { PathBuf::from("out.pdf") } else { input.with_extension("pdf") }
    });
    match mdexport::to_pdf(&text, &Export { base, settings: s })
        .and_then(|pdf| std::fs::write(&out, pdf).map_err(|e| e.to_string()))
    {
        Ok(()) => {
            println!("{}", out.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("mdexport: {e}");
            ExitCode::FAILURE
        }
    }
}
