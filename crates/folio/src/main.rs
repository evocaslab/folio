//! folio: build one self-contained overview page from a folder with `overview.yaml`.

use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context as _, Result, bail};
use clap::{Parser, Subcommand};

/// Output file name inside the page folder.
const OUTPUT: &str = "overview.html";

#[derive(Debug, Parser)]
#[command(name = "folio", version = concat!(env!("CARGO_PKG_VERSION"), " (", env!("FOLIO_BUILD"), ")"), about = "Build a self-contained overview page")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Build `<dir>/overview.html` from `<dir>/overview.yaml`.
    Build {
        /// Folder with `overview.yaml` and the files it names.
        dir: PathBuf,
        /// Write nothing; exit 1 when the committed page is stale.
        #[arg(long)]
        check: bool,
    },
    /// Print the JSON Schema of `overview.yaml` to stdout (committed as `schema/overview.schema.json`).
    Schema,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(code) => code,
        Err(err) => {
            let _ = writeln!(std::io::stderr(), "folio: {err:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: &Cli) -> Result<ExitCode> {
    match &cli.command {
        Command::Build { dir, check } => build(dir, *check),
        Command::Schema => {
            let _ = write!(std::io::stdout(), "{}", folio_core::json_schema());
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn build(dir: &std::path::Path, check: bool) -> Result<ExitCode> {
    let input = folio_load::load(dir).with_context(|| format!("loading {}", dir.display()))?;
    if let Err(findings) = folio_core::validate(&input) {
        let mut err = std::io::stderr();
        for f in &findings {
            let _ = writeln!(err, "{f}");
        }
        bail!("{} finding(s) in {}", findings.len(), dir.display());
    }
    let html = folio_render::render(&input).context("rendering the page")?;
    let out = dir.join(OUTPUT);
    let mut stdout = std::io::stdout();
    if check {
        let current = std::fs::read_to_string(&out).unwrap_or_default();
        if current == html {
            let _ = writeln!(stdout, "ok: {} is current", out.display());
            return Ok(ExitCode::SUCCESS);
        }
        let _ = writeln!(
            std::io::stderr(),
            "stale: {} differs from its sources (run `folio build`)",
            out.display()
        );
        return Ok(ExitCode::FAILURE);
    }
    std::fs::write(&out, &html).with_context(|| format!("writing {}", out.display()))?;
    let _ = writeln!(stdout, "wrote {} ({} KB)", out.display(), html.len() / 1024);
    Ok(ExitCode::SUCCESS)
}
