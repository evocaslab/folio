//! folio-load: read `overview.yaml` and the files it names. The only crate that touches the file system.
//!
//! Reads are bounded ([`MAX_FILE_BYTES`]) and paths named by the spec must stay inside the spec's folder. Included
//! fragments are read with their manifest; a source whose hash no longer matches the manifest fails the load
//! (a stale fragment), and so does a font file whose hash differs.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read as _;
use std::path::{Component, Path, PathBuf};

use folio_core::{Fragment, Input, Manifest, SourceError, Spec, split_sections};
use sha2::{Digest as _, Sha256};

/// Name of the spec file inside a page folder.
pub const SPEC_FILE: &str = "overview.yaml";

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

/// Load a page folder: `overview.yaml`, its Markdown sources and its token CSS.
///
/// # Errors
///
/// A [`LoadError`] for a missing, oversized or malformed file, or a path that leaves the folder.
pub fn load(dir: &Path) -> Result<Input, LoadError> {
    let spec_path = dir.join(SPEC_FILE);
    let spec_text = read_text(&spec_path)?;
    let spec: Spec = serde_saphyr::from_str(&spec_text).map_err(|e| LoadError::Parse {
        path: spec_path.clone(),
        message: e.to_string(),
    })?;

    let mut sources = BTreeMap::new();
    for (lang, name) in &spec.sources {
        let path = inside(dir, name)?;
        let md = read_text(&path)?;
        let split = split_sections(&md).map_err(|source| LoadError::Split {
            path: path.clone(),
            source,
        })?;
        sources.insert(lang.clone(), split);
    }
    let theme_css = read_text(&inside(dir, &spec.theme)?)?;
    let mut fragments = BTreeMap::new();
    for id in spec.included_fragments() {
        let frag = load_fragment(dir, &id)?;
        fragments.insert(id, frag);
    }
    Ok(Input {
        spec,
        sources,
        theme_css,
        fragments,
    })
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
    let json_path = dir.join(format!("{id}.fragment.json"));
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
    let html = read_text(&dir.join(format!("{id}.fragment.html")))?;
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
    spec.sources
        .values()
        .map(|name| Ok((name.clone(), read_text(&inside(dir, name)?)?)))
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

/// Join `name` to `dir`, refusing absolute paths and `..`.
fn inside(dir: &Path, name: &str) -> Result<PathBuf, LoadError> {
    let rel = Path::new(name);
    let clean = rel.components().all(|c| matches!(c, Component::Normal(_)));
    if rel.is_absolute() || !clean {
        return Err(LoadError::PathEscapes(name.to_owned()));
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
    fn rejects_parent_and_absolute_paths() {
        assert!(inside(Path::new("/x"), "../a").is_err());
        assert!(inside(Path::new("/x"), "/etc/passwd").is_err());
        assert!(inside(Path::new("/x"), "a/b.md").is_ok());
    }

    #[test]
    fn sha256_of_abc() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn fragment_ids_with_paths_fail() {
        assert!(matches!(
            load_fragment(Path::new("/x"), "../brand"),
            Err(LoadError::BadFragmentId(_))
        ));
    }
}
