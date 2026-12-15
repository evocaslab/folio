//! folio: build one self-contained overview page from a folder with `overview.yaml`.

use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context as _, Result, bail};
use clap::{Parser, Subcommand};
use folio_core::{Finding, rules};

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
    /// Check a page folder: the spec contract and the page rules (ids, links, network, size, deny list, current
    /// output). Exit 1 when anything is found.
    Check {
        /// Folder with `overview.yaml` and the files it names.
        dir: PathBuf,
        /// `text`: one `code path: message` line per finding; `json`: one `{code, path, message}` object per line.
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
    /// Print the JSON Schema of `overview.yaml` to stdout (committed as `schema/overview.schema.json`).
    Schema,
    /// Translation units of a schema-2 page (English source, `i18n/<lang>/*.yaml`).
    I18n {
        #[command(subcommand)]
        command: i18n_cmd::I18nCommand,
    },
    /// Print a plain-text page for AI agents: commands, flags, exit codes, JSON shapes.
    AgentHelp,
}

mod i18n_cmd;

/// Version of every JSON object folio prints (`check --format json` lines, `i18n todo --json` entries); bumped on a
/// breaking change of their shape.
pub const JSON_SCHEMA_VERSION: u32 = 1;

/// The `folio agent-help` page.
const AGENT_HELP: &str = include_str!("agent_help.txt");

/// Output format of `folio check`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
enum Format {
    /// Human-readable lines.
    Text,
    /// JSON Lines, one finding per line (read by dossier).
    Json,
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
        Command::Check { dir, format } => Ok(check(dir, *format)),
        Command::Schema => {
            let _ = write!(std::io::stdout(), "{}", folio_core::json_schema());
            Ok(ExitCode::SUCCESS)
        }
        Command::I18n { command } => i18n_cmd::run(command),
        Command::AgentHelp => {
            let _ = write!(std::io::stdout(), "{AGENT_HELP}");
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// Every finding of `folio check` for `dir`: a load or render failure is one `load` finding, not an error exit, so
/// the JSON stream is always complete.
fn findings(dir: &std::path::Path) -> Vec<Finding> {
    let load = |e: &dyn std::fmt::Display| vec![Finding::new(rules::LOAD, dir.display().to_string(), e.to_string())];
    let (input, i18n) = match folio_load::load_page(dir) {
        Ok(page) => (page.input, page.i18n),
        Err(folio_load::LoadError::Fields { findings, .. }) => return findings,
        Err(e) => return load(&format!("{:#}", anyhow::Error::from(e))),
    };
    let mut out = match folio_load::source_texts(dir, &input.spec) {
        Ok(texts) => {
            let mut found = i18n;
            found.extend(folio_core::deny_findings(&input.spec, &texts));
            found.extend(folio_core::item_findings(&input.spec, &texts));
            found
        }
        Err(e) => return load(&format!("{:#}", anyhow::Error::from(e))),
    };
    if let Err(contract) = folio_core::validate(&input) {
        // the page rules need a valid spec to render; the contract findings come first
        let mut all = contract;
        all.append(&mut out);
        return all;
    }
    let (html, linking) = match folio_render::render_report(&input) {
        Ok(done) => done,
        Err(e) => return load(&format!("rendering the page: {e}")),
    };
    out.extend(linking);
    out.extend(folio_core::page_findings(OUTPUT, &html, &input.spec));
    match folio_load::read_page(&dir.join(OUTPUT)) {
        Ok(Some(committed)) if committed == html => {}
        Ok(Some(_)) => out.push(Finding::new(
            rules::OUTPUT_STALE,
            OUTPUT,
            "differs from what its sources build (run `folio build`)",
        )),
        Ok(None) => out.push(Finding::new(
            rules::OUTPUT_STALE,
            OUTPUT,
            "is missing (run `folio build`)",
        )),
        Err(e) => out.push(Finding::new(
            rules::LOAD,
            OUTPUT,
            format!("{:#}", anyhow::Error::from(e)),
        )),
    }
    out
}

fn check(dir: &std::path::Path, format: Format) -> ExitCode {
    let found = findings(dir);
    let mut stdout = std::io::stdout();
    for f in &found {
        let line = match format {
            Format::Text => f.to_string(),
            // the json! value cannot fail to print, unlike to_string of a Serialize type
            Format::Json => {
                let mut v = serde_json::json!({
                    "schema_version": JSON_SCHEMA_VERSION,
                    "code": f.code,
                    "path": f.path,
                    "message": f.message,
                });
                if f.warning {
                    v["warning"] = serde_json::Value::Bool(true);
                }
                v.to_string()
            }
        };
        let _ = writeln!(stdout, "{line}");
    }
    let errors = found.iter().filter(|f| !f.warning).count();
    if format == Format::Text {
        if errors == 0 {
            let warned = found.len();
            let note = if warned == 0 {
                String::new()
            } else {
                format!(" ({warned} warning(s))")
            };
            let _ = writeln!(stdout, "ok: {} passes every check{note}", dir.display());
        } else {
            let _ = writeln!(std::io::stderr(), "{errors} finding(s) in {}", dir.display());
        }
    }
    if errors == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn build(dir: &std::path::Path, check: bool) -> Result<ExitCode> {
    let print = |findings: &[Finding]| -> Result<()> {
        let mut err = std::io::stderr();
        for f in findings {
            let _ = writeln!(err, "{f}");
        }
        bail!("{} finding(s) in {}", findings.len(), dir.display());
    };
    let input = match folio_load::load(dir) {
        Err(folio_load::LoadError::Fields { findings, .. }) => return print(&findings).map(|()| ExitCode::FAILURE),
        loaded => loaded.with_context(|| format!("loading {}", dir.display()))?,
    };
    if let Err(findings) = folio_core::validate(&input) {
        print(&findings)?;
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
