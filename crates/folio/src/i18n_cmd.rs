//! `folio i18n`: the translation units of a schema-2 page (see `folio_core::i18n`).

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context as _, Result, bail};
use clap::Subcommand;
use folio_core::i18n::{self, Todo};
use folio_core::{SCHEMA, SCHEMA_I18N, SOURCE_LANG, Spec, Text};
use folio_load::{Doc, i18n_docs, read_spec, read_units, write_units};
use serde::Deserialize;

#[derive(Debug, Subcommand)]
pub enum I18nCommand {
    /// Turn a schema-1 page (a text map per language, one Markdown file per language) into schema 2: write the units
    /// of every other language from the parallel texts and rewrite `overview.yaml` with English only. Comments in
    /// the spec are not kept; the other Markdown files are left for you to delete.
    Import {
        /// Page folder.
        dir: PathBuf,
    },
    /// Re-key the units after the English changed: a unit follows its paragraph when blocks move inside a section,
    /// units whose text is gone are dropped. Stale units stay stale until translated again.
    Update {
        /// Page folder.
        dir: PathBuf,
    },
    /// List the texts of a language whose unit is stale or missing.
    Todo {
        /// Page folder.
        dir: PathBuf,
        /// Language code.
        #[arg(long)]
        lang: String,
        /// Print a JSON array of `{doc, id, en, old?}`; add `text` to each entry and pass it to `set --from`.
        #[arg(long)]
        json: bool,
    },
    /// Write translations from a JSON array of `{doc, id, text}` (the `todo --json` output with `text` added).
    Set {
        /// Page folder.
        dir: PathBuf,
        /// Language code.
        #[arg(long)]
        lang: String,
        /// The JSON file.
        #[arg(long)]
        from: PathBuf,
    },
}

/// One entry of the `set --from` file.
#[derive(Debug, Deserialize)]
struct Answer {
    doc: String,
    id: String,
    text: String,
}

pub fn run(cmd: &I18nCommand) -> Result<ExitCode> {
    match cmd {
        I18nCommand::Import { dir } => import(dir),
        I18nCommand::Update { dir } => update(dir),
        I18nCommand::Todo { dir, lang, json } => todo(dir, lang, *json),
        I18nCommand::Set { dir, lang, from } => set(dir, lang, from),
    }
}

/// The spec of a schema-2 page and its unit documents.
fn schema2(dir: &Path) -> Result<(Spec, Vec<Doc>)> {
    let spec = read_spec(dir).with_context(|| format!("loading {}", dir.display()))?;
    if spec.schema != SCHEMA_I18N {
        bail!(
            "{} is schema {}; translation units need schema {SCHEMA_I18N} (`folio i18n import`)",
            dir.display(),
            spec.schema
        );
    }
    let docs = i18n_docs(dir, &spec)?;
    Ok((spec, docs))
}

/// The other (translated) language codes of `spec`.
fn targets(spec: &Spec) -> Vec<String> {
    spec.languages
        .iter()
        .filter(|l| l.code != SOURCE_LANG)
        .map(|l| l.code.clone())
        .collect()
}

fn check_lang(spec: &Spec, lang: &str) -> Result<()> {
    if !targets(spec).iter().any(|l| l == lang) {
        bail!(
            "{lang} is not a translated language of this page ({})",
            targets(spec).join(", ")
        );
    }
    Ok(())
}

fn import(dir: &Path) -> Result<ExitCode> {
    let mut spec = read_spec(dir).with_context(|| format!("loading {}", dir.display()))?;
    if spec.schema != SCHEMA {
        bail!("{} is schema {}, not {SCHEMA}", dir.display(), spec.schema);
    }
    let Some(en_name) = spec.sources.get(SOURCE_LANG).cloned() else {
        bail!("the spec has no English source to translate from");
    };
    let blocks = i18n::md_blocks(&folio_load::read_source(dir, &en_name)?);
    let doc = folio_load::md_doc(&en_name);
    let spec_en = i18n::spec_sources(&spec, SOURCE_LANG);
    // a features file is English only, and schema 1 shows it in every language: that is no translation to import
    spec.features_mut(&mut |feat| {
        for item in &mut feat.items {
            item.name.retain(|k, _| k == SOURCE_LANG);
            item.summary.retain(|k, _| k == SOURCE_LANG);
        }
        Ok::<(), folio_load::LoadError>(())
    })?;
    let mut out = std::io::stdout();
    for lang in targets(&spec) {
        let units = i18n::import(&spec_en, &i18n::spec_sources(&spec, &lang));
        let missing = spec_en.len() - units.len();
        write_units(dir, &lang, i18n::SPEC_DOC, &units)?;
        let _ = writeln!(out, "{lang}: {} spec unit(s), {missing} missing", units.len());
        let Some(name) = spec.sources.get(&lang) else {
            continue;
        };
        let other = i18n::md_blocks(&folio_load::read_source(dir, name)?);
        let units = i18n::import(&blocks, &other);
        let extra: Vec<&str> = other
            .iter()
            .filter(|o| !blocks.iter().any(|b| b.id == o.id))
            .map(|o| o.id.as_str())
            .collect();
        write_units(dir, &lang, &doc, &units)?;
        let _ = writeln!(
            out,
            "{lang}: {} block unit(s) from {name}, {} missing, {} without an English block {extra:?}; delete {name}",
            units.len(),
            blocks.len() - units.len(),
            extra.len()
        );
    }
    i18n::english_only(&mut spec);
    spec.schema = SCHEMA_I18N;
    spec.sources = Text::english(en_name);
    folio_load::write_spec(dir, &spec)?;
    let _ = writeln!(
        out,
        "wrote {} (schema {SCHEMA_I18N}, English only)",
        dir.join(folio_load::SPEC_FILE).display()
    );
    Ok(ExitCode::SUCCESS)
}

fn update(dir: &Path) -> Result<ExitCode> {
    let (spec, docs) = schema2(dir)?;
    let mut out = std::io::stdout();
    for lang in targets(&spec) {
        for doc in &docs {
            let file = read_units(dir, &lang, &doc.name)?;
            let (units, dropped) = i18n::update(&doc.sources, &file.units);
            let open = i18n::todo(&doc.name, &doc.sources, &units).len();
            write_units(dir, &lang, &doc.name, &units)?;
            let _ = writeln!(
                out,
                "{}: {} unit(s), {dropped} dropped, {open} to translate",
                file.path,
                units.len()
            );
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn todo(dir: &Path, lang: &str, json: bool) -> Result<ExitCode> {
    let (spec, docs) = schema2(dir)?;
    check_lang(&spec, lang)?;
    let mut all: Vec<Todo> = Vec::new();
    for doc in &docs {
        let file = read_units(dir, lang, &doc.name)?;
        all.extend(i18n::todo(&doc.name, &doc.sources, &file.units));
    }
    let mut out = std::io::stdout();
    if json {
        let mut entries = Vec::with_capacity(all.len());
        for t in &all {
            let mut v = serde_json::to_value(t)?;
            if let Some(map) = v.as_object_mut() {
                map.insert("schema_version".to_owned(), super::JSON_SCHEMA_VERSION.into());
            }
            entries.push(v);
        }
        let _ = writeln!(out, "{}", serde_json::to_string_pretty(&entries)?);
    } else {
        for t in &all {
            let first = t.en.lines().next().unwrap_or_default();
            let _ = writeln!(out, "{} {}: {first}", t.doc, t.id);
        }
        let _ = writeln!(out, "{} text(s) to translate into {lang}", all.len());
    }
    Ok(ExitCode::SUCCESS)
}

fn set(dir: &Path, lang: &str, from: &Path) -> Result<ExitCode> {
    let (spec, docs) = schema2(dir)?;
    check_lang(&spec, lang)?;
    let raw = folio_load::read_page(from)?.with_context(|| format!("{} does not exist", from.display()))?;
    let answers: Vec<Answer> = serde_json::from_str(&raw).with_context(|| format!("parsing {}", from.display()))?;
    let mut by_doc: BTreeMap<&str, Vec<(String, String)>> = BTreeMap::new();
    for a in &answers {
        by_doc
            .entry(a.doc.as_str())
            .or_default()
            .push((a.id.clone(), a.text.clone()));
    }
    let mut out = std::io::stdout();
    for (name, pairs) in by_doc {
        let Some(doc) = docs.iter().find(|d| d.name == name) else {
            bail!("{name} is not a unit document of this page");
        };
        let file = read_units(dir, lang, name)?;
        let units = i18n::set(&doc.sources, &file.units, &pairs).map_err(anyhow::Error::msg)?;
        write_units(dir, lang, name, &units)?;
        let _ = writeln!(out, "{}: set {} unit(s)", file.path, pairs.len());
    }
    Ok(ExitCode::SUCCESS)
}
