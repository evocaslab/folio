//! folio: build one self-contained overview page from a folder with `overview.yaml`.

use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context as _, Result, bail};
use clap::{Parser, Subcommand};
use folio_core::{Finding, Mark, rules, utc_time};
use folio_load::OUTPUT_FILE as OUTPUT;

#[derive(Debug, Parser)]
#[command(name = "folio", bin_name = "folio", version = VERSION, about = "Build a self-contained overview page")]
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
        /// Write nothing; exit 1 when the committed page is stale, 2 when an input cannot be read.
        #[arg(long)]
        check: bool,
        /// Leave the build time out of the page, so the same sources give the same bytes. Setting
        /// `SOURCE_DATE_EPOCH` does the same.
        #[arg(long)]
        reproducible: bool,
        /// Build the site instead (the spec needs a `site:` key): `index.html`, `404.html`, `site.css`, `site.js`,
        /// `favicon.svg`, `llms.txt` and `sitemap.xml` in this folder, with no inline style or script.
        #[arg(long, value_name = "OUT")]
        site: Option<PathBuf>,
    },
    /// Check a page folder: the spec contract and the page rules (ids, links, network, size, deny list, current
    /// output). Exit 1 when anything is found, 2 when an input cannot be read.
    Check {
        /// Folder with `overview.yaml` and the files it names.
        dir: PathBuf,
        /// `text`: one `code path: message` line per finding; `json`: one `{code, path, message}` object per line.
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
        /// Check the site folder `OUT` as well: the files on disk against the site rules, and each against what the
        /// sources build. The committed `overview.html` is not compared then.
        #[arg(long, value_name = "OUT")]
        site: Option<PathBuf>,
        /// Compare the page's reader view with this baseline (written by `folio reader --write`) and run nothing
        /// else; `dir` may then also be a page file. Exit 1 with a line diff when the reading text changed.
        #[arg(long, value_name = "BASELINE", conflicts_with = "site")]
        reader: Option<PathBuf>,
    },
    /// Print the reader view of a page: headings, text and links in reading order, per language (`[en]`, `[uk]`;
    /// `[-]` is text outside a language section). `--write` saves a baseline for `check --reader`.
    Reader {
        /// The page file, or a folder with `overview.html`.
        page: PathBuf,
        /// Write the baseline (a SHA-256 and a length per language) here, and the lines next to it as
        /// `<baseline>.txt`, used to show a diff.
        #[arg(long, value_name = "BASELINE")]
        write: Option<PathBuf>,
    },
    /// Write a passing page folder: `overview.yaml` with the four standard tabs, `OVERVIEW.md` sections 1 to 3, one
    /// example decision and question; build it, then run `build --check` and `check` on it. Refuses a folder that
    /// is not empty.
    Init {
        /// The new folder (created when missing).
        dir: PathBuf,
        /// Content languages (`en`, `uk`, `ru`), comma separated; the first is the page default.
        #[arg(long, value_delimiter = ',', default_value = "en")]
        lang: Vec<String>,
        /// Product name; the folder's name when absent.
        #[arg(long)]
        name: Option<String>,
    },
    /// Print the JSON Schema of `overview.yaml` to stdout (committed as `schema/overview.schema.json`); with
    /// `--markdown` the spec reference (committed as `docs/spec.md`).
    Schema {
        /// Print the reference page (every key, block kind with an example, icons, theme tokens) instead.
        #[arg(long)]
        markdown: bool,
    },
    /// Translation units of a schema-2 page (English source, `i18n/<lang>/*.yaml`).
    I18n {
        #[command(subcommand)]
        command: i18n_cmd::I18nCommand,
    },
    /// Print a plain-text page for AI agents: commands, flags, exit codes, JSON shapes.
    AgentHelp,
}

mod i18n_cmd;
mod site_cmd;

/// Version of every JSON object folio prints (`check --format json` lines, `i18n todo --json` entries); bumped on a
/// breaking change of their shape.
pub const JSON_SCHEMA_VERSION: u32 = 1;

/// `--version`: the Cargo version, the checkout `build.rs` found and the package name.
const VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    " (",
    env!("FOLIO_BUILD"),
    ", package ",
    env!("CARGO_PKG_NAME"),
    ")"
);

/// Exit code of a checking command that could not read an input, so it did not judge it (findings are exit 1; bad
/// usage, which clap reports, is 2 as well).
const NOT_RUN: u8 = 2;

/// Whether `err` means an input could not be read: a `requested` path (named on the command line, or the spec of the
/// page folder) is missing, or a file is there and reading it failed. A missing file that only the spec names is a
/// fault of the page, so a finding.
fn unreadable(err: &folio_load::LoadError, requested: &[&std::path::Path]) -> bool {
    match err {
        folio_load::LoadError::Read { path, source } => {
            source.kind() != std::io::ErrorKind::NotFound || requested.contains(&path.as_path())
        }
        _ => false,
    }
}

/// Whether the failure of `command` is a "could not check" (exit [`NOT_RUN`]).
fn not_run(command: &Command, err: &anyhow::Error) -> bool {
    match command {
        // a changed text is not an error: every error here is a page or a baseline that could not be used
        Command::Check { reader: Some(_), .. } => true,
        Command::Build { dir, check: true, .. } => err
            .downcast_ref::<folio_load::LoadError>()
            .is_some_and(|e| unreadable(e, &[dir, &dir.join(folio_load::SPEC_FILE)])),
        _ => false,
    }
}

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

/// The whole command; the long-form binary (`src/bin/`) calls it too.
pub fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(code) => code,
        Err(err) => {
            let _ = writeln!(std::io::stderr(), "folio: {err:#}");
            if not_run(&cli.command, &err) {
                ExitCode::from(NOT_RUN)
            } else {
                ExitCode::FAILURE
            }
        }
    }
}

fn run(cli: &Cli) -> Result<ExitCode> {
    match &cli.command {
        Command::Build {
            dir,
            check,
            reproducible,
            site,
        } => build(
            dir,
            *check,
            *reproducible || std::env::var_os("SOURCE_DATE_EPOCH").is_some(),
            site.as_deref(),
        ),
        Command::Check {
            dir,
            reader: Some(baseline),
            ..
        } => reader_check(dir, baseline),
        Command::Check { dir, format, site, .. } => Ok(check(dir, *format, site.as_deref())),
        Command::Reader { page, write } => reader(page, write.as_deref()),
        Command::Init { dir, lang, name } => init(dir, lang, name.as_deref()),
        Command::Schema { markdown } => {
            let text = if *markdown {
                folio_core::reference_markdown(&folio_core::icons::ICON_NAMES)
            } else {
                folio_core::json_schema()
            };
            let _ = write!(std::io::stdout(), "{text}");
            Ok(ExitCode::SUCCESS)
        }
        Command::I18n { command } => i18n_cmd::run(command),
        Command::AgentHelp => {
            let _ = write!(std::io::stdout(), "{AGENT_HELP}");
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// The reader view of the page at `path` (a page file, or a folder with the built page).
fn page_view(path: &std::path::Path) -> Result<folio_core::reader::ReaderView> {
    let file = if path.is_dir() {
        folio_load::inside(path, OUTPUT)?
    } else {
        path.to_path_buf()
    };
    let html = folio_load::read_page(&file)?.with_context(|| format!("{} does not exist", file.display()))?;
    Ok(folio_core::reader::reader_view(&html))
}

/// The file with the saved lines next to a baseline: `<baseline>.txt`.
fn lines_file(baseline: &std::path::Path) -> PathBuf {
    let mut name = baseline.as_os_str().to_owned();
    name.push(".txt");
    PathBuf::from(name)
}

/// `folio reader`: print the view; with `--write` also save the baseline and its lines.
fn reader(page: &std::path::Path, write: Option<&std::path::Path>) -> Result<ExitCode> {
    let view = page_view(page)?;
    let text = folio_core::reader::render_view(&view);
    if let Some(baseline) = write {
        let json = serde_json::to_string_pretty(&folio_core::reader::Baseline::of(&view))?;
        folio_load::write_file(baseline, format!("{json}\n").as_bytes())
            .with_context(|| format!("writing {}", baseline.display()))?;
        let lines = lines_file(baseline);
        folio_load::write_file(&lines, text.as_bytes()).with_context(|| format!("writing {}", lines.display()))?;
        let _ = writeln!(
            std::io::stderr(),
            "wrote {} and {}",
            baseline.display(),
            lines.display()
        );
    }
    let _ = write!(std::io::stdout(), "{text}");
    Ok(ExitCode::SUCCESS)
}

/// `folio check --reader`: exit 1 with a diff when the reading text differs from the baseline; an error is exit 2.
fn reader_check(page: &std::path::Path, baseline: &std::path::Path) -> Result<ExitCode> {
    let view = page_view(page)?;
    let text = folio_load::read_page(baseline)?.with_context(|| format!("{} does not exist", baseline.display()))?;
    let saved: folio_core::reader::Baseline =
        serde_json::from_str(&text).with_context(|| format!("parsing {}", baseline.display()))?;
    let old = folio_load::read_page(&lines_file(baseline))?
        .as_deref()
        .map(folio_core::reader::parse_view);
    let diff = folio_core::reader::compare(&saved, &view, old.as_ref());
    let mut stdout = std::io::stdout();
    if diff.is_empty() {
        let _ = writeln!(stdout, "ok: the reader view matches {}", baseline.display());
        return Ok(ExitCode::SUCCESS);
    }
    for line in &diff {
        let _ = writeln!(stdout, "{line}");
    }
    let _ = writeln!(
        std::io::stderr(),
        "the reading text differs from {}",
        baseline.display()
    );
    Ok(ExitCode::FAILURE)
}

/// `folio init`: write the scaffold, build it, then print what `build --check` and `check` say.
fn init(dir: &std::path::Path, langs: &[String], name: Option<&str>) -> Result<ExitCode> {
    let name = match name {
        Some(n) => n.to_owned(),
        None => std::path::absolute(dir)
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "Overview".to_owned()),
    };
    let files = folio_core::scaffold(&name, langs).map_err(|e| anyhow::anyhow!(e))?;
    let written = folio_load::write_new_folder(dir, &files)?;
    let mut stdout = std::io::stdout();
    for path in &written {
        let _ = writeln!(stdout, "wrote {}", path.display());
    }
    if build(dir, false, true, None)? != ExitCode::SUCCESS || build(dir, true, true, None)? != ExitCode::SUCCESS {
        return Ok(ExitCode::FAILURE);
    }
    Ok(check(dir, Format::Text, None))
}

/// Every finding of `folio check` for `dir`: a load or render failure is one `load` finding, not an error exit, so
/// the JSON stream is always complete. The second value is true when an input could not be read (see [`unreadable`]).
fn findings(dir: &std::path::Path, site: Option<&std::path::Path>) -> (Vec<Finding>, bool) {
    let load = |e: &dyn std::fmt::Display| vec![Finding::new(rules::LOAD, dir.display().to_string(), e.to_string())];
    let spec_path = dir.join(folio_load::SPEC_FILE);
    let failed = |e: folio_load::LoadError| {
        let not_run = unreadable(&e, &[dir, &spec_path]);
        (load(&format!("{:#}", anyhow::Error::from(e))), not_run)
    };
    let (mut input, i18n) = match folio_load::load_page(dir) {
        Ok(page) => (page.input, page.i18n),
        Err(folio_load::LoadError::Fields { findings, .. }) => return (findings, false),
        Err(e) => return failed(e),
    };
    let read = folio_load::source_texts(dir, &input.spec)
        .and_then(|texts| folio_load::rule_texts(dir, &input.spec).map(|rules| (texts, rules)));
    let mut out = match read {
        Ok((texts, rules)) => {
            let mut found = i18n;
            found.extend(folio_core::deny_findings(
                &input.spec,
                &[texts.as_slice(), &rules].concat(),
            ));
            found.extend(folio_core::item_findings(&input.spec, &texts));
            // the tab order is a rule of overview pages, not of a docs site
            if site.is_none() {
                found.extend(folio_core::tab_findings(&input.spec));
            }
            found
        }
        Err(e) => return failed(e),
    };
    if let Err(contract) = folio_core::validate(&input) {
        // the page rules need a valid spec to render; the contract findings come first
        let mut all = contract;
        all.append(&mut out);
        return (all, false);
    }
    if let Some(site_dir) = site {
        let (found, not_run) = site_cmd::check_findings(&input, site_dir);
        out.extend(found);
        let theme = input.spec.theme.as_deref().unwrap_or("theme");
        out.extend(folio_core::theme_findings(theme, &input.theme_css));
        return (out, not_run);
    }
    let committed = folio_load::inside(dir, OUTPUT).and_then(|path| folio_load::read_page(&path));
    let mark = committed
        .as_ref()
        .ok()
        .and_then(Option::as_deref)
        .and_then(Mark::from_page);
    if let Some(mark) = &mark {
        input.mark.carry_provenance(mark);
    }
    let (html, linking) = match folio_render::render_report(&input) {
        Ok(done) => done,
        Err(e) => return (load(&format!("rendering the page: {e}")), false),
    };
    out.extend(linking);
    out.extend(folio_core::page_findings(OUTPUT, &html, &input.spec));
    let theme = input.spec.theme.as_deref().unwrap_or("theme");
    out.extend(folio_core::theme_findings(theme, &input.theme_css));
    let mut not_run = false;
    match committed {
        Ok(Some(committed)) if committed == html => {}
        Ok(Some(_)) => out.push(Finding::new(
            rules::OUTPUT_STALE,
            OUTPUT,
            format!(
                "differs from what its sources build (run `folio build`){}",
                mark_difference(mark.as_ref(), &input.mark.spec_sha256)
            ),
        )),
        Ok(None) => out.push(Finding::new(
            rules::OUTPUT_STALE,
            OUTPUT,
            "is missing (run `folio build`)",
        )),
        Err(e) => {
            not_run = unreadable(&e, &[]);
            out.push(Finding::new(
                rules::LOAD,
                OUTPUT,
                format!("{:#}", anyhow::Error::from(e)),
            ));
        }
    }
    (out, not_run)
}

/// What the committed page's version mark says against this folio and these sources; empty when it agrees.
fn mark_difference(mark: Option<&Mark>, spec_sha256: &str) -> String {
    let Some(mark) = mark else {
        return format!("; it has no {} version mark", folio_core::MARK_SCHEMA);
    };
    let mut said = Vec::new();
    for (name, committed, now) in [
        ("folio", mark.folio.as_str(), folio_render::VERSION),
        ("ui", mark.ui.as_str(), folio_render::ui_tag()),
        ("spec sha256", mark.spec_sha256.as_str(), spec_sha256),
    ] {
        if committed != now {
            said.push(format!("{name} {committed}, now {now}"));
        }
    }
    if said.is_empty() {
        String::new()
    } else {
        format!("; its version mark says {}", said.join("; "))
    }
}

/// The version mark of the committed page as one phrase for the `ok` line of `folio check`.
fn mark_summary(dir: &std::path::Path) -> Option<String> {
    let path = folio_load::inside(dir, OUTPUT).ok()?;
    let page = folio_load::read_page(&path).ok()??;
    let mark = Mark::from_page(&page)?;
    let commit = mark.commit.as_deref().map_or("no commit", |c| c.get(..12).unwrap_or(c));
    let dirty = if mark.dirty { " (modified)" } else { "" };
    let built = mark.built.as_deref().unwrap_or("time not recorded");
    Some(format!(
        "built by folio {}, ui {}, {commit}{dirty}, {built}",
        mark.folio, mark.ui
    ))
}

fn check(dir: &std::path::Path, format: Format, site: Option<&std::path::Path>) -> ExitCode {
    let (found, not_run) = findings(dir, site);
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
        if not_run {
            let _ = writeln!(std::io::stderr(), "could not check {}", dir.display());
        } else if errors == 0 {
            let warned = found.len();
            let note = if warned == 0 {
                String::new()
            } else {
                format!(" ({warned} warning(s))")
            };
            let _ = writeln!(stdout, "ok: {} passes every check{note}", dir.display());
            if let Some(summary) = mark_summary(dir).filter(|_| site.is_none()) {
                let _ = writeln!(stdout, "{summary}");
            }
        } else {
            let _ = writeln!(std::io::stderr(), "{errors} finding(s) in {}", dir.display());
        }
    }
    if not_run {
        ExitCode::from(NOT_RUN)
    } else if errors == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn build(dir: &std::path::Path, check: bool, reproducible: bool, site: Option<&std::path::Path>) -> Result<ExitCode> {
    let print = |findings: &[Finding]| -> Result<()> {
        let mut err = std::io::stderr();
        for f in findings {
            let _ = writeln!(err, "{f}");
        }
        bail!("{} finding(s) in {}", findings.len(), dir.display());
    };
    let mut input = match folio_load::load(dir) {
        Err(folio_load::LoadError::Fields { findings, .. }) => return print(&findings).map(|()| ExitCode::FAILURE),
        loaded => loaded.with_context(|| format!("loading {}", dir.display()))?,
    };
    if let Err(findings) = folio_core::validate(&input) {
        print(&findings)?;
    }
    if let Some(site_dir) = site {
        return site_cmd::build(dir, &input, site_dir, check);
    }
    let out = folio_load::inside(dir, OUTPUT)?;
    let current = if check {
        folio_load::read_page(&out)?.unwrap_or_default()
    } else {
        String::new()
    };
    if check {
        if let Some(mark) = Mark::from_page(&current) {
            input.mark.carry_provenance(&mark);
        }
    } else if !reproducible {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .context("the clock is before 1970")?;
        input.mark.built = Some(utc_time(now.as_secs()));
    }
    if reproducible {
        input.mark.built = None;
    }
    let html = folio_render::render(&input).context("rendering the page")?;
    let mut stdout = std::io::stdout();
    if check {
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
    folio_load::write_file(&out, html.as_bytes()).with_context(|| format!("writing {}", out.display()))?;
    let _ = writeln!(stdout, "wrote {} ({} KB)", out.display(), html.len() / 1024);
    Ok(ExitCode::SUCCESS)
}
