//! folio-load: read `overview.yaml` and the files it names. The only crate that touches the file system.
//!
//! Reads are bounded ([`MAX_FILE_BYTES`]) and paths named by the spec must stay inside the spec's folder.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read as _;
use std::path::{Component, Path, PathBuf};

use folio_core::{Input, SourceError, Spec, split_sections};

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
    let tokens_css = read_text(&inside(dir, &spec.tokens)?)?;
    Ok(Input {
        spec,
        sources,
        tokens_css,
    })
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
    String::from_utf8(bytes).map_err(|_| LoadError::NotUtf8 {
        path: path.to_path_buf(),
    })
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
}
