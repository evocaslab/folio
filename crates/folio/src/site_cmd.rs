//! `folio build --site` and `folio check --site`: the site folder of a spec with a `site:` key.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;

use anyhow::{Context as _, Result, bail};
use folio_core::rules::{self, SITE_FILES};
use folio_core::{Finding, Input, Spec};

/// What the sources build: the files by name and the glossary findings of the render.
fn render(input: &Input) -> Result<(BTreeMap<String, String>, Vec<Finding>), String> {
    folio_render::render_site(input).map_err(|e| format!("rendering the site: {e}"))
}

/// The rules over a set of site files `(name, text)`: the page rules of `index.html` and the site rules.
fn rules_over(spec: &Spec, files: &[(String, String)]) -> Vec<Finding> {
    let mut out = Vec::new();
    if let Some((_, index)) = files.iter().find(|(n, _)| n == "index.html") {
        out.extend(folio_core::page_findings("index.html", index, spec));
    }
    out.extend(folio_core::site_findings(spec, files));
    out
}

/// The files of the site folder `dir` as found on disk, a `load` finding for each that cannot be read, and whether
/// that means the folder could not be checked (it is missing, or reading in it failed).
fn on_disk(dir: &Path) -> (Vec<(String, String)>, Vec<Finding>, bool) {
    let mut files = Vec::new();
    let mut found = Vec::new();
    let mut not_run = false;
    for name in SITE_FILES {
        match folio_load::inside(dir, name).and_then(|path| folio_load::read_page(&path)) {
            Ok(Some(text)) => files.push((name.to_owned(), text)),
            Ok(None) => {}
            Err(e) => {
                not_run |= super::unreadable(&e, &[dir]);
                found.push(Finding::new(rules::LOAD, name, format!("{:#}", anyhow::Error::from(e))));
            }
        }
    }
    (files, found, not_run)
}

/// `folio check --site <out>`: the findings of the files in `out` (not of a fresh render, so a changed file is seen),
/// and `output-stale` for each file that differs from what the sources build. The second value is true when `out`
/// could not be read.
pub fn check_findings(input: &Input, out: &Path) -> (Vec<Finding>, bool) {
    if input.spec.site.is_none() {
        return (
            vec![Finding::new(rules::LOAD, "site", "the spec has no site: key")],
            false,
        );
    }
    let (fresh, mut found) = match render(input) {
        Ok(done) => done,
        Err(e) => return (vec![Finding::new(rules::LOAD, out.display().to_string(), e)], false),
    };
    let (files, mut unread, not_run) = on_disk(out);
    found.append(&mut unread);
    found.extend(rules_over(&input.spec, &files));
    for (name, text) in &fresh {
        match files.iter().find(|(n, _)| n == name) {
            Some((_, disk)) if disk != text => found.push(Finding::new(
                rules::OUTPUT_STALE,
                name.as_str(),
                "differs from what its sources build (run `folio build --site`)",
            )),
            _ => {}
        }
    }
    (found, not_run)
}

/// `folio build --site <out>`: write the files, or with `check` only compare them. Refuses to write a site that
/// breaks its own rules.
pub fn build(dir: &Path, input: &Input, out: &Path, check: bool) -> Result<ExitCode> {
    if input.spec.site.is_none() {
        bail!("the spec in {} has no site: key", dir.display());
    }
    let (fresh, mut found) = render(input).map_err(anyhow::Error::msg)?;
    let list: Vec<(String, String)> = fresh.iter().map(|(n, t)| (n.clone(), t.clone())).collect();
    found.extend(rules_over(&input.spec, &list));
    let mut stderr = std::io::stderr();
    let errors = found.iter().filter(|f| !f.warning).count();
    for f in &found {
        let _ = writeln!(stderr, "{f}");
    }
    if errors > 0 {
        bail!("{errors} finding(s) in the site of {}; nothing written", dir.display());
    }
    let mut stdout = std::io::stdout();
    if check {
        let (disk, unread, not_run) = on_disk(out);
        // a site that was never built is stale; one that is there and cannot be read was not checked
        if not_run && !matches!(out.try_exists(), Ok(false)) {
            for f in &unread {
                let _ = writeln!(stderr, "{f}");
            }
            let _ = writeln!(stderr, "could not check {}", out.display());
            return Ok(ExitCode::from(super::NOT_RUN));
        }
        let stale: Vec<&str> = fresh
            .iter()
            .filter(|(name, text)| disk.iter().find(|(n, _)| n == *name).is_none_or(|(_, d)| d != *text))
            .map(|(name, _)| name.as_str())
            .collect();
        if stale.is_empty() {
            let _ = writeln!(stdout, "ok: {} is current", out.display());
            return Ok(ExitCode::SUCCESS);
        }
        let _ = writeln!(
            stderr,
            "stale: {} differs from its sources in {} (run `folio build --site`)",
            out.display(),
            stale.join(", ")
        );
        return Ok(ExitCode::FAILURE);
    }
    folio_load::create_folder(out).with_context(|| format!("creating {}", out.display()))?;
    for (name, text) in &fresh {
        let path = folio_load::inside(out, name)?;
        folio_load::write_file(&path, text.as_bytes()).with_context(|| format!("writing {}", path.display()))?;
    }
    let _ = writeln!(stdout, "wrote {} files to {}", fresh.len(), out.display());
    Ok(ExitCode::SUCCESS)
}
