//! folio-load: read `overview.yaml` and the files it names. The only crate that touches the file system.
//!
//! Reads are bounded ([`MAX_FILE_BYTES`]) and paths named by the spec must stay inside the spec's folder. Included
//! fragments are read with their manifest; a source whose hash no longer matches the manifest fails the load
//! (a stale fragment), and so does a font file whose hash differs.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read as _, Write as _};
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use folio_core::i18n::{self, Unit, UnitFile};
use folio_core::{
    CatalogueError, FEATURES_SCHEMA, Feature, FeatureStatus, Finding, Fragment, Input, Language, Manifest, Mark,
    MdSource, SCHEMA_I18N, SOURCE_LANG, SourceError, Spec, Term, Text, parse_catalogue, split_sections,
};
use sha2::{Digest as _, Sha256};

mod chart_data;

/// Name of the spec file inside a page folder.
pub const SPEC_FILE: &str = "overview.yaml";
/// The built page inside a page folder.
pub const OUTPUT_FILE: &str = "overview.html";

/// Largest file folio reads (4 MiB): sources are text documents, anything bigger is a mistake.
pub const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

/// Why a page folder could not be loaded.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// A file could not be read.
    #[error("reading {path}")]
    Read {
        /// The file.
        path: PathBuf,
        /// The cause.
        #[source]
        source: std::io::Error,
    },
    /// A file is larger than [`MAX_FILE_BYTES`].
    #[error("{path} is larger than {limit} bytes")]
    TooLarge {
        /// The file.
        path: PathBuf,
        /// The limit.
        limit: u64,
    },
    /// A file is not valid UTF-8.
    #[error("{path} is not valid UTF-8")]
    NotUtf8 {
        /// The file.
        path: PathBuf,
    },
    /// The spec does not parse or has an unknown key.
    #[error("parsing {path}: {message}")]
    Parse {
        /// The file.
        path: PathBuf,
        /// The parser's message.
        message: String,
    },
    /// The spec misses required keys or has unknown ones: every one of them.
    #[error("parsing {path}: {}", field_list(findings))]
    Fields {
        /// The file.
        path: PathBuf,
        /// One `contract` finding per key.
        findings: Vec<Finding>,
    },
    /// A file could not be written.
    #[error("writing {path}")]
    Write {
        /// The file.
        path: PathBuf,
        /// The cause.
        #[source]
        source: std::io::Error,
    },
    /// `folio init` was pointed at a folder that already holds something.
    #[error("{path} is not empty: folio init writes only into a new or empty folder")]
    NotEmpty {
        /// The folder.
        path: PathBuf,
    },
    /// A schema-2 spec must name exactly one source, the English one.
    #[error("schema 2: sources must be the one English Markdown file (`sources: OVERVIEW.md`)")]
    Schema2Sources,
    /// A path named in the spec leaves the page folder.
    #[error("path {0:?} must be relative and stay inside the page folder")]
    PathEscapes(String),
    /// A fragment id is not a plain name (`a-z`, `0-9`, `-`).
    #[error("fragment id {0:?} must be lower-case letters, digits and dashes")]
    BadFragmentId(String),
    /// A fragment's source changed after the fragment was built.
    #[error("stale fragment {id}: {path} changed since it was built (run the tool that wrote the fragment again)")]
    StaleFragment {
        /// The fragment id.
        id: String,
        /// The source path as the manifest names it.
        path: String,
    },
    /// A font file does not match the hash its fragment lists.
    #[error("fragment {id}: font {file} does not match its sha256 in the manifest")]
    FontMismatch {
        /// The fragment id.
        id: String,
        /// The font file as the manifest names it.
        file: String,
    },
    /// A features file has another schema number than folio reads.
    #[error(
        "{path}: features schema {found}, folio reads schema {}",
        folio_core::FEATURES_SCHEMA
    )]
    FeaturesSchema {
        /// The file.
        path: PathBuf,
        /// The schema number in it.
        found: u32,
    },
    /// A rule export is not one folio reads.
    #[error("{path}")]
    Catalogue {
        /// The file.
        path: PathBuf,
        /// What is wrong with it.
        #[source]
        source: CatalogueError,
    },
    /// A Markdown source does not split into sections.
    #[error("splitting {path}")]
    Split {
        /// The file.
        path: PathBuf,
        /// The cause.
        #[source]
        source: SourceError,
    },
}

fn field_list(findings: &[Finding]) -> String {
    findings
        .iter()
        .map(|f| format!("{} {}", f.path, f.message))
        .collect::<Vec<_>>()
        .join("; ")
}

/// A loaded page with the findings of its translation units.
#[derive(Debug, Clone)]
pub struct Page {
    /// The page, every text in every language.
    pub input: Input,
    /// Schema 2: stale, missing and orphan units (see [`folio_core::i18n`]); empty for schema 1.
    pub i18n: Vec<Finding>,
}

/// One unit document of a schema-2 page: its name and the English texts to translate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Doc {
    /// `spec`, or the stem of the Markdown source.
    pub name: String,
    /// The English texts, keyed.
    pub sources: Vec<i18n::Source>,
}

/// Load a page folder: `overview.yaml`, its Markdown sources and its token CSS.
///
/// # Errors
///
/// A [`LoadError`] for a missing, oversized or malformed file, or a path that leaves the folder.
pub fn load(dir: &Path) -> Result<Input, LoadError> {
    load_page(dir).map(|p| p.input)
}

/// Read and parse `overview.yaml`.
///
/// # Errors
///
/// A [`LoadError`] for a missing, oversized or malformed spec.
pub fn read_spec(dir: &Path) -> Result<Spec, LoadError> {
    let spec_path = inside(dir, SPEC_FILE)?;
    let spec_text = read_text(&spec_path)?;
    // the typed parse stops at its first error; name every missing and unknown key first. A file that is not even
    // YAML falls through to the typed parse, which reports it.
    if let Ok(doc) = serde_saphyr::from_str::<serde_json::Value>(&spec_text) {
        let findings = folio_core::field_findings(&doc);
        if !findings.is_empty() {
            return Err(LoadError::Fields {
                path: spec_path,
                findings,
            });
        }
    }
    let mut spec: Spec = serde_saphyr::from_str(&spec_text).map_err(|e| LoadError::Parse {
        path: spec_path.clone(),
        message: e.to_string(),
    })?;
    let langs: Vec<String> = match spec.schema {
        SCHEMA_I18N => vec![SOURCE_LANG.to_owned()],
        _ => spec.languages.iter().map(|l| l.code.clone()).collect(),
    };
    spec.features_mut(&mut |feat| {
        feat.items = read_features(dir, &feat.from, &langs)?;
        Ok(())
    })?;
    let mut number = 0;
    spec.diagrams_mut(&mut |d| {
        d.loaded = read_text(&inside(dir, &d.svg)?)?;
        Ok::<(), LoadError>(())
    })?;
    spec.charts_mut(&mut |chart| {
        number += 1;
        chart.number = number;
        if let Some(data) = &chart.data {
            chart.loaded = chart_data::read(dir, &data.from)?;
        }
        Ok(())
    })?;
    spec.rules_mut(&mut |rules| {
        let path = inside(dir, &rules.from)?;
        let catalogue = parse_catalogue(&read_text(&path)?).map_err(|source| LoadError::Catalogue { path, source })?;
        rules.catalogue = Some(Box::new(catalogue));
        Ok::<(), LoadError>(())
    })?;
    let english_only = spec.schema == SCHEMA_I18N;
    spec.glossaries_mut(&mut |g| {
        g.items = read_glossary(dir, &g.from, english_only)?;
        Ok(())
    })?;
    Ok(spec)
}

/// A glossary file: `terms:` and nothing else.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct GlossaryFile {
    terms: Vec<Term>,
}

/// Read the glossary file `name`. In schema 2 (`english_only`) only the English of each term and definition is kept:
/// the units translate them.
fn read_glossary(dir: &Path, name: &str, english_only: bool) -> Result<Vec<Term>, LoadError> {
    let path = inside(dir, name)?;
    let text = read_text(&path)?;
    let file: GlossaryFile = serde_saphyr::from_str(&text).map_err(|e| LoadError::Parse {
        path: path.clone(),
        message: e.to_string(),
    })?;
    let mut terms = file.terms;
    if english_only {
        for t in &mut terms {
            t.name.retain(|k, _| k == SOURCE_LANG);
            t.def.retain(|k, _| k == SOURCE_LANG);
        }
    }
    Ok(terms)
}

/// A features file: the JSON of HQ's `docs-features list --json` (its `schema` is checked before). Keys folio does
/// not show are ignored.
#[derive(serde::Deserialize)]
struct FeaturesFile {
    #[serde(default)]
    features: Vec<FeatureEntry>,
}

#[derive(serde::Deserialize)]
struct FeatureEntry {
    id: String,
    name: String,
    summary: String,
    status: FeatureStatus,
}

/// Read the features file `name`, its English texts set in each of `langs` (only English for schema 2, where the
/// units translate them; every language for schema 1, which has no units).
fn read_features(dir: &Path, name: &str, langs: &[String]) -> Result<Vec<Feature>, LoadError> {
    let path = inside(dir, name)?;
    let text = read_text(&path)?;
    let parse = |message: String| LoadError::Parse {
        path: path.clone(),
        message,
    };
    let head: serde_json::Value = serde_json::from_str(&text).map_err(|e| parse(e.to_string()))?;
    let found = head.get("schema").and_then(serde_json::Value::as_u64).unwrap_or(0);
    if found != u64::from(FEATURES_SCHEMA) {
        return Err(LoadError::FeaturesSchema {
            path,
            found: u32::try_from(found).unwrap_or(u32::MAX),
        });
    }
    let file: FeaturesFile = serde_json::from_value(head).map_err(|e| parse(e.to_string()))?;
    let every = |s: &str| -> Text { langs.iter().map(|l| (l.clone(), s.to_owned())).collect() };
    Ok(file
        .features
        .into_iter()
        .map(|e| Feature {
            name: every(&e.name),
            summary: every(&e.summary),
            id: e.id,
            status: e.status,
        })
        .collect())
}

/// Write `spec` as `overview.yaml` (comments of the old file are not kept).
///
/// # Errors
///
/// A [`LoadError`] when the spec cannot be serialized or written.
pub fn write_spec(dir: &Path, spec: &Spec) -> Result<(), LoadError> {
    let path = inside(dir, SPEC_FILE)?;
    let text = serde_saphyr::to_string(spec).map_err(|e| LoadError::Parse {
        path: path.clone(),
        message: e.to_string(),
    })?;
    write_file(&path, text.as_bytes()).map_err(|source| LoadError::Write { path, source })
}

/// Write `bytes` to `path` through a new file beside it and a rename, so a write that fails or is stopped leaves the
/// old file whole. An existing file keeps its permissions; a read-only one is not replaced.
///
/// # Errors
///
/// The I/O error of the step that failed; the temporary file is removed then.
pub fn write_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    // a link stays a link: the file it names is the one replaced
    let real = match path.canonicalize() {
        Ok(real) => real,
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        // a link to a file that is not there yet is written through
        Err(_) if path.is_symlink() => return std::fs::write(path, bytes),
        Err(_) => path.to_path_buf(),
    };
    let path = real.as_path();
    let Some(file_name) = path.file_name() else {
        return Err(std::io::ErrorKind::InvalidInput.into());
    };
    let old = path.metadata().ok().as_ref().map(std::fs::Metadata::permissions);
    if old.as_ref().is_some_and(std::fs::Permissions::readonly) {
        let message = "the file is read-only: make it writable";
        return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, message));
    }
    let mut name = std::ffi::OsString::from(".");
    name.push(file_name);
    name.push(format!(".{}.tmp", std::process::id()));
    let tmp = path.with_file_name(name);
    let file = File::options()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| refused_by_folder(&tmp, e))?;
    let done = fill(file, bytes, old).and_then(|()| std::fs::rename(&tmp, path));
    if done.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    done
}

/// Create `dir` and its parents.
///
/// # Errors
///
/// The I/O error; a refusal names the folder that refused and what to do.
pub fn create_folder(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir).map_err(|e| refused_by_folder(dir, e))
}

/// A permission error for the new entry `path`, said with the folder that refused it; other errors pass unchanged.
fn refused_by_folder(path: &Path, error: std::io::Error) -> std::io::Error {
    if error.kind() != std::io::ErrorKind::PermissionDenied {
        return error;
    }
    let folder = path
        .ancestors()
        .skip(1)
        .find(|p| p.is_dir())
        .unwrap_or_else(|| Path::new("."));
    let message = format!(
        "cannot write in the folder {}: make it writable or choose another folder",
        folder.display()
    );
    std::io::Error::new(error.kind(), message)
}

/// The content of [`write_file`]'s temporary file, on disk and closed before the rename.
fn fill(mut file: File, bytes: &[u8], permissions: Option<std::fs::Permissions>) -> std::io::Result<()> {
    file.write_all(bytes)?;
    if let Some(permissions) = permissions {
        file.set_permissions(permissions)?;
    }
    file.sync_all()
}

/// Write the files of a new page folder (`folio init`): `files` are `(relative path, content)`. The folder is created
/// when missing; it must not hold anything yet. Returns the paths written, in order.
///
/// # Errors
///
/// [`LoadError::NotEmpty`] when the folder has an entry, [`LoadError::Write`] when a file or folder cannot be made.
pub fn write_new_folder(dir: &Path, files: &[(String, String)]) -> Result<Vec<PathBuf>, LoadError> {
    let io = |path: &Path| {
        let path = path.to_path_buf();
        move |source| LoadError::Write { path, source }
    };
    if dir.exists() {
        let mut entries = std::fs::read_dir(dir).map_err(io(dir))?;
        if entries.next().is_some() {
            return Err(LoadError::NotEmpty {
                path: dir.to_path_buf(),
            });
        }
    } else {
        create_folder(dir).map_err(io(dir))?;
    }
    let mut written = Vec::new();
    for (name, content) in files {
        let path = inside(dir, name)?;
        if let Some(parent) = path.parent() {
            create_folder(parent).map_err(io(parent))?;
        }
        std::fs::write(&path, content)
            .map_err(|e| refused_by_folder(&path, e))
            .map_err(io(&path))?;
        written.push(path);
    }
    Ok(written)
}

/// [`load`], and for schema 2 the other languages filled from the i18n units, with their findings.
///
/// # Errors
///
/// A [`LoadError`] for a missing, oversized or malformed file, or a path that leaves the folder.
pub fn load_page(dir: &Path) -> Result<Page, LoadError> {
    let mut spec = read_spec(dir)?;
    let (sources, found) = if spec.schema == SCHEMA_I18N {
        resolve(dir, &mut spec)?
    } else {
        let mut sources = BTreeMap::new();
        for (lang, name) in &*spec.sources {
            let path = inside(dir, name)?;
            sources.insert(lang.clone(), split(&path, &read_text(&path)?)?);
        }
        (sources, Vec::new())
    };
    let theme_css = match &spec.theme {
        Some(name) => read_text(&inside(dir, name)?)?,
        None => folio_core::DEFAULT_THEME.to_owned(),
    };
    let mut fragments = BTreeMap::new();
    for id in spec.included_fragments() {
        let frag = load_fragment(dir, &id)?;
        fragments.insert(id, frag);
    }
    Ok(Page {
        input: Input {
            spec,
            sources,
            theme_css,
            fragments,
            mark: provenance(dir)?,
        },
        i18n: found,
    })
}

fn split(path: &Path, md: &str) -> Result<MdSource, LoadError> {
    split_sections(md).map_err(|source| LoadError::Split {
        path: path.to_path_buf(),
        source,
    })
}

/// The English Markdown file of a schema-2 spec.
fn english_md(spec: &Spec) -> Result<&str, LoadError> {
    match (spec.sources.get(SOURCE_LANG), spec.sources.len()) {
        (Some(name), 1) => Ok(name),
        _ => Err(LoadError::Schema2Sources),
    }
}

/// The unit documents of a schema-2 page: the spec's texts, then the English Markdown's blocks.
///
/// # Errors
///
/// A [`LoadError`] for a spec without exactly one English source, or a source that cannot be read.
pub fn i18n_docs(dir: &Path, spec: &Spec) -> Result<Vec<Doc>, LoadError> {
    let name = english_md(spec)?;
    let md = read_text(&inside(dir, name)?)?;
    Ok(vec![
        Doc {
            name: i18n::SPEC_DOC.to_owned(),
            sources: i18n::spec_sources(spec, SOURCE_LANG),
        },
        Doc {
            name: md_doc(name),
            sources: i18n::md_blocks(&md),
        },
    ])
}

/// The text of `name`, a file the spec names (bounded read, inside the page folder).
///
/// # Errors
///
/// A [`LoadError`] for a path that leaves the folder or a file that cannot be read.
pub fn read_source(dir: &Path, name: &str) -> Result<String, LoadError> {
    read_text(&inside(dir, name)?)
}

/// Unit document name of a Markdown source: its file stem, or `<stem>-md` where the stem is the spec's own
/// document name, so the two do not share a file.
#[must_use]
pub fn md_doc(name: &str) -> String {
    let stem = Path::new(name)
        .file_stem()
        .map_or_else(|| name.to_owned(), |s| s.to_string_lossy().into_owned());
    // any case: some file systems do not tell `Spec.yaml` from `spec.yaml`
    if stem.eq_ignore_ascii_case(i18n::SPEC_DOC) {
        format!("{stem}-md")
    } else {
        stem
    }
}

/// Path of a unit file relative to the page folder: `i18n/<lang>/<doc>.yaml`.
#[must_use]
pub fn unit_path(lang: &str, doc: &str) -> String {
    format!("{}/{lang}/{doc}.yaml", i18n::I18N_DIR)
}

/// The units of `doc` in `lang`; none when the file does not exist yet.
///
/// # Errors
///
/// A [`LoadError`] for a unit file that cannot be read or parsed, or a language code that is not a plain name.
pub fn read_units(dir: &Path, lang: &str, doc: &str) -> Result<UnitFile, LoadError> {
    let rel = unit_path(lang, doc);
    let path = inside(dir, &rel)?;
    let units = match read_page(&path)? {
        None => Vec::new(),
        Some(text) => i18n::parse_units(&text).map_err(|e| LoadError::Parse {
            path: path.clone(),
            message: e.to_string(),
        })?,
    };
    Ok(UnitFile { path: rel, units })
}

/// Write the units of `doc` in `lang`, creating the folder; no units removes the file.
///
/// # Errors
///
/// A [`LoadError`] when the file cannot be written.
pub fn write_units(dir: &Path, lang: &str, doc: &str, units: &[Unit]) -> Result<(), LoadError> {
    let path = inside(dir, &unit_path(lang, doc))?;
    let io = |source| LoadError::Write {
        path: path.clone(),
        source,
    };
    if units.is_empty() {
        return match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(io(e)),
            _ => Ok(()),
        };
    }
    let text = serde_saphyr::to_string(&units).map_err(|e| LoadError::Parse {
        path: path.clone(),
        message: e.to_string(),
    })?;
    if let Some(parent) = path.parent() {
        create_folder(parent).map_err(io)?;
    }
    write_file(&path, text.as_bytes()).map_err(io)
}

/// Fill every language but English from the units: the spec's texts in place, the Markdown rebuilt block by block.
fn resolve(dir: &Path, spec: &mut Spec) -> Result<(BTreeMap<String, MdSource>, Vec<Finding>), LoadError> {
    let name = english_md(spec)?.to_owned();
    let en_path = inside(dir, &name)?;
    let en_md = read_text(&en_path)?;
    let blocks = i18n::md_blocks(&en_md);
    let doc = md_doc(&name);
    let spec_src = i18n::spec_sources(spec, SOURCE_LANG);
    let mut sources = BTreeMap::from([(SOURCE_LANG.to_owned(), split(&en_path, &en_md)?)]);
    let mut found = Vec::new();
    let langs: Vec<Language> = spec
        .languages
        .iter()
        .filter(|l| l.code != SOURCE_LANG)
        .cloned()
        .collect();
    for l in &langs {
        let file = read_units(dir, &l.code, i18n::SPEC_DOC)?;
        let (texts, f) = i18n::translate(&spec_src, &file, l.status, &l.code);
        i18n::fill_spec(spec, &l.code, &texts);
        found.extend(f);
        let file = read_units(dir, &l.code, &doc)?;
        let (texts, f) = i18n::translate(&blocks, &file, l.status, &l.code);
        found.extend(f);
        let md = i18n::md_rebuild_marked(&blocks, &texts, &i18n::fallback_ids(&blocks, &file));
        sources.insert(l.code.clone(), split(&dir.join(&file.path), &md)?);
    }
    Ok((sources, found))
}

/// Read `<id>.fragment.json` and `<id>.fragment.html`, check the source and font hashes, read the tokens CSS.
///
/// # Errors
///
/// A [`LoadError`] for a bad id, an unreadable or malformed file, a stale source or a font hash mismatch.
pub fn load_fragment(dir: &Path, id: &str) -> Result<Fragment, LoadError> {
    let plain = !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !plain {
        return Err(LoadError::BadFragmentId(id.to_owned()));
    }
    let json_path = inside(dir, &format!("{id}.fragment.json"))?;
    let manifest: Manifest = serde_json::from_str(&read_text(&json_path)?).map_err(|e| LoadError::Parse {
        path: json_path.clone(),
        message: e.to_string(),
    })?;
    for src in &manifest.sources {
        let bytes = read_bytes(&inside(dir, &src.path)?)?;
        if sha256_hex(&bytes) != src.sha256 {
            return Err(LoadError::StaleFragment {
                id: id.to_owned(),
                path: src.path.clone(),
            });
        }
    }
    let mut fonts = BTreeMap::new();
    for font in &manifest.fonts {
        let bytes = read_bytes(&inside(dir, &font.file)?)?;
        if sha256_hex(&bytes) != font.sha256 {
            return Err(LoadError::FontMismatch {
                id: id.to_owned(),
                file: font.file.clone(),
            });
        }
        fonts.insert(font.sha256.clone(), bytes);
    }
    let style_css = match &manifest.style_file {
        Some(name) => read_text(&inside(dir, name)?)?,
        None => String::new(),
    };
    let html = read_text(&inside(dir, &format!("{id}.fragment.html"))?)?;
    Ok(Fragment {
        manifest,
        html,
        style_css,
        fonts,
    })
}

/// The Markdown sources of `spec` as written, `(file name as the spec names it, text)` in language order, for the
/// line-based rules of `folio check`.
///
/// # Errors
///
/// A [`LoadError`] for a path that leaves the folder or a file that cannot be read.
pub fn source_texts(dir: &Path, spec: &Spec) -> Result<Vec<(String, String)>, LoadError> {
    let mut out: Vec<(String, String)> = spec
        .sources
        .values()
        .map(|name| Ok((name.clone(), read_text(&inside(dir, name)?)?)))
        .collect::<Result<_, LoadError>>()?;
    if let Some(g) = spec.glossary() {
        out.push((g.from.clone(), read_text(&inside(dir, &g.from)?)?));
    }
    if spec.schema == SCHEMA_I18N {
        // the unit files as written, so a line number points into the file to fix
        let docs = [i18n::SPEC_DOC.to_owned(), md_doc(english_md(spec)?)];
        for l in spec.languages.iter().filter(|l| l.code != SOURCE_LANG) {
            for doc in &docs {
                let rel = unit_path(&l.code, doc);
                if let Some(text) = read_page(&inside(dir, &rel)?)? {
                    out.push((rel, text));
                }
            }
        }
    }
    Ok(out)
}

/// The other files of `spec` as written (rule and feature exports, diagram drawings, chart data), for the deny list
/// of `folio check` only: they are not prose, so a `D-1` or `Q-1` in them is no item reference.
///
/// # Errors
///
/// A [`LoadError`] for a path that leaves the folder or a file that cannot be read.
pub fn rule_texts(dir: &Path, spec: &Spec) -> Result<Vec<(String, String)>, LoadError> {
    let mut names = Vec::new();
    let mut copy = spec.clone();
    copy.rules_mut(&mut |r| {
        names.push(r.from.clone());
        Ok::<(), LoadError>(())
    })?;
    copy.features_mut(&mut |f| {
        names.push(f.from.clone());
        Ok::<(), LoadError>(())
    })?;
    copy.diagrams_mut(&mut |d| {
        names.push(d.svg.clone());
        Ok::<(), LoadError>(())
    })?;
    copy.charts_mut(&mut |chart| {
        names.extend(chart.data.as_ref().map(|data| data.from.clone()));
        Ok::<(), LoadError>(())
    })?;
    names
        .into_iter()
        .map(|name| {
            let text = read_text(&inside(dir, &name)?)?;
            Ok((name, text))
        })
        .collect()
}

/// The committed page at `path` (bounded read), or `None` when there is no such file.
///
/// # Errors
///
/// A [`LoadError`] for a file that exists but cannot be read, is too large or is not UTF-8.
pub fn read_page(path: &Path) -> Result<Option<String>, LoadError> {
    match read_text(path) {
        Ok(text) => Ok(Some(text)),
        Err(LoadError::Read { source, .. }) if source.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// The provenance of the page in `dir` for its version mark: the spec's path and hash and, when `dir` is in a git
/// work tree, the origin repository and the last commit of the folder's sources. The built page is not a source, so
/// committing it does not change the answer. Reads the local repository only.
fn provenance(dir: &Path) -> Result<Mark, LoadError> {
    let spec_sha256 = sha256_hex(&read_bytes(&inside(dir, SPEC_FILE)?)?);
    let mut mark = Mark {
        // relative to the page folder: a published page does not show the source's folder layout
        spec: SPEC_FILE.to_owned(),
        spec_sha256,
        ..Mark::default()
    };
    if git(dir, &["rev-parse", "--show-prefix"]).is_none() {
        return Ok(mark);
    }
    mark.repo = git(dir, &["config", "--get", "remote.origin.url"]).and_then(|url| repo_name(&url));
    let not_output = format!(":(exclude){OUTPUT_FILE}");
    let paths = ["--", ".", not_output.as_str()];
    mark.commit = last_commit(dir, &paths);
    // Status can run clean/process commands while comparing tracked files. Inspect names only
    // (including config includes) and fail closed if git cannot enumerate them.
    if let Some(keys) = git(
        dir,
        &[
            "config",
            "--null",
            "--show-scope",
            "--name-only",
            "--list",
            "--includes",
        ],
    ) && !repo_sets_filter(&keys)
    {
        let args = [&["status", "--porcelain", "--ignore-submodules=all"][..], &paths].concat();
        mark.dirty = git(dir, &args).is_some_and(|s| !s.is_empty());
    }
    Ok(mark)
}

/// Whether the repository's own configuration names a filter, in the `scope NUL name NUL` pairs of
/// `git config --show-scope`. The reader's global and system filters (git-lfs, say) are their own.
fn repo_sets_filter(pairs: &str) -> bool {
    let fields: Vec<&str> = pairs.split('\0').collect();
    fields
        .as_chunks::<2>()
        .0
        .iter()
        .any(|[scope, name]| matches!(*scope, "local" | "worktree") && name.starts_with("filter."))
}

/// The last commit that changed `paths`, or `None` when there is none or the history cannot tell. A shallow clone
/// hides the parents of the commits where its history is cut, so such a commit seems to add every file: it is not
/// recorded, as it may not have changed the sources at all.
fn last_commit(dir: &Path, paths: &[&str]) -> Option<String> {
    let found = git(dir, &[&["log", "-1", "--format=%H %P"][..], paths].concat())?;
    let mut hashes = found.split_whitespace();
    let commit = hashes.next()?;
    // without a parent it is the first commit of the repository, unless the clone is shallow
    let known =
        hashes.next().is_some() || git(dir, &["rev-parse", "--is-shallow-repository"]).as_deref() == Some("false");
    known.then(|| commit.to_owned())
}

/// The trimmed stdout of `git <args>` in `dir`, or `None` when git is missing or fails.
fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let dir = if dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        dir
    };
    let out = Command::new("git")
        // `status` and `log` would otherwise run the programs a page folder's own git config names
        .args(["-c", "core.fsmonitor=false", "-c", "log.showSignature=false", "-C"])
        .arg(dir)
        .args(args)
        // a caller's git hook must not point these commands at its own repository
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// `host/path` of a remote URL, without scheme, user, password, port or `.git`; `None` for a local path, so the page
/// never carries one.
fn repo_name(url: &str) -> Option<String> {
    let (host, path) = if let Some((scheme, rest)) = url.split_once("://") {
        if !matches!(scheme, "https" | "http" | "ssh" | "git") {
            return None;
        }
        let (authority, path) = rest.split_once('/')?;
        let host = authority.rsplit('@').next()?;
        (host.split(':').next()?, path)
    } else {
        // scp form, `user@host:path`
        let (authority, path) = url.split_once(':')?;
        if authority.contains(['/', '\\']) || authority.starts_with('.') {
            return None;
        }
        let (_, host) = authority.split_once('@')?;
        (host, path)
    };
    if path.contains('@') || host.contains('@') {
        return None;
    }
    let path = path.split(['?', '#']).next()?.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    (!host.is_empty() && !path.is_empty()).then(|| format!("{host}/{path}"))
}

/// Lower-case hex SHA-256 of `bytes`.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in &digest {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// Resolve a page-relative path without accepting symlinks, even dangling ones.
/// Missing components are allowed for new files and translation directories.
///
/// # Errors
///
/// Returns a path or I/O error if the existing prefix cannot be verified.
pub fn inside(dir: &Path, name: &str) -> Result<PathBuf, LoadError> {
    let rel = Path::new(name);
    let escape = || LoadError::PathEscapes(name.to_owned());
    if !rel.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(escape());
    }
    let mut path = if dir.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        dir.to_path_buf()
    };
    let io = |path: &Path, source| LoadError::Read {
        path: path.to_path_buf(),
        source,
    };
    let root = path.canonicalize().map_err(|e| io(&path, e))?;
    for component in rel.components() {
        path.push(component);
        match path.symlink_metadata() {
            Ok(meta) if meta.is_symlink() => return Err(escape()),
            Ok(_) => {
                if !path.canonicalize().map_err(|e| io(&path, e))?.starts_with(&root) {
                    return Err(escape());
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
            Err(e) => return Err(io(&path, e)),
        }
    }
    Ok(dir.join(rel))
}

/// Read a UTF-8 file of at most [`MAX_FILE_BYTES`].
fn read_text(path: &Path) -> Result<String, LoadError> {
    String::from_utf8(read_bytes(path)?).map_err(|_| LoadError::NotUtf8 {
        path: path.to_path_buf(),
    })
}

/// Read a file of at most [`MAX_FILE_BYTES`].
fn read_bytes(path: &Path) -> Result<Vec<u8>, LoadError> {
    let io = |source| LoadError::Read {
        path: path.to_path_buf(),
        source,
    };
    let file = File::open(path).map_err(io)?;
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes).map_err(io)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(LoadError::TooLarge {
            path: path.to_path_buf(),
            limit: MAX_FILE_BYTES,
        });
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_repositorys_own_filters_count() {
        assert!(repo_sets_filter("global\0user.name\0local\0filter.x.clean\0"));
        assert!(repo_sets_filter("worktree\0filter.x.process\0"));
        assert!(!repo_sets_filter(
            "global\0filter.lfs.clean\0system\0filter.lfs.smudge\0local\0core.bare\0"
        ));
    }

    #[test]
    fn rejects_parent_and_absolute_paths() {
        for bad in ["../a", "/etc/passwd", "missing/../../etc/passwd"] {
            let res = inside(Path::new("."), bad);
            assert!(matches!(res, Err(LoadError::PathEscapes(_))), "{bad}: {res:?}");
        }
        assert!(inside(Path::new("."), "a/b.md").is_ok());
    }

    #[test]
    fn write_file_replaces_the_file_and_leaves_no_temporary() {
        let dir = std::env::temp_dir().join(format!("folio-write-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("overview.yaml");
        std::fs::write(&path, "old").unwrap();
        // a second name for the old content: a write in place would change it too
        std::fs::hard_link(&path, dir.join("kept")).unwrap();
        write_file(&path, b"new").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
        assert_eq!(std::fs::read_to_string(dir.join("kept")).unwrap(), "old");
        // a rename onto a folder fails after the temporary file was written
        std::fs::create_dir(dir.join("folder")).unwrap();
        assert!(write_file(&dir.join("folder"), b"x").is_err());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 3);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn write_file_does_not_replace_a_read_only_file() {
        let dir = std::env::temp_dir().join(format!("folio-locked-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("overview.yaml");
        std::fs::write(&path, "old").unwrap();
        let writable = std::fs::metadata(&path).unwrap().permissions();
        let mut locked = writable.clone();
        locked.set_readonly(true);
        std::fs::set_permissions(&path, locked).unwrap();
        let refused = write_file(&path, b"new").unwrap_err();
        // Windows does not remove a read-only file, so the mode goes back before the folder is removed.
        std::fs::set_permissions(&path, writable).unwrap();
        assert_eq!(refused.kind(), std::io::ErrorKind::PermissionDenied);
        assert!(refused.to_string().contains("read-only"), "{refused}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "old");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn write_file_through_a_link_replaces_the_linked_file() {
        let dir = std::env::temp_dir().join(format!("folio-link-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (real, link) = (dir.join("real.yaml"), dir.join("overview.yaml"));
        std::fs::write(&real, "old").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        write_file(&link, b"new").unwrap();
        assert!(link.symlink_metadata().unwrap().is_symlink());
        assert_eq!(std::fs::read_to_string(&real).unwrap(), "new");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_is_not_writable_is_named() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = std::env::temp_dir().join(format!("folio-readonly-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o500)).unwrap();
        let said = write_file(&dir.join("overview.html"), b"x").unwrap_err().to_string();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(
            said.contains("cannot write in the folder") && said.contains("folio-readonly"),
            "{said}"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_file_that_is_not_utf8_is_refused() {
        let dir = std::env::temp_dir().join(format!("folio-not-utf8-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("overview.yaml");
        std::fs::write(&path, b"name: zorblat \xff\n").unwrap();
        let res = read_text(&path);
        assert!(
            matches!(&res, Err(LoadError::NotUtf8 { path: named }) if *named == path),
            "{res:?}"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn sha256_of_abc() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn repo_names_drop_scheme_credentials_and_local_paths() {
        for (url, want) in [
            ("https://github.com/o/r.git", Some("github.com/o/r")),
            // omma:ignore rust-secret-literal a made-up URL: the test proves credentials are dropped
            ("https://user:secret@host:8443/o/r", Some("host/o/r")),
            ("git@github.com:o/r.git", Some("github.com/o/r")),
            ("ssh://git@github.com:22/o/r.git", Some("github.com/o/r")),
            ("https://user:part/rest@host/repo", None),
            ("/srv/user@host:private", None),
            (".user@host:private", None),
            ("git@host:private@path", None),
            ("/srv/repos/r.git", None),
            ("../r", None),
            ("file:///srv/r.git", None),
        ] {
            assert_eq!(repo_name(url).as_deref(), want, "{url}");
        }
    }

    #[test]
    fn fragment_ids_with_paths_fail() {
        assert!(matches!(
            load_fragment(Path::new("/x"), "../brand"),
            Err(LoadError::BadFragmentId(_))
        ));
    }

    #[test]
    fn a_source_named_spec_has_its_own_unit_file() {
        for name in ["spec.md", "docs/spec.md", "Spec.md"] {
            assert!(!md_doc(name).eq_ignore_ascii_case(i18n::SPEC_DOC), "{name}");
        }
        assert_eq!(md_doc("docs/overview.md"), "overview");
    }
}
