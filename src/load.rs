//! Reading a document and the documents it references into a library.

use std::collections::HashMap;
use std::path::Path;

/// Why a document could not be loaded.
#[derive(Debug)]
pub enum LoadError {
    /// A file could not be read.
    Read {
        /// The document that could not be read.
        path: utul::DocumentPath,
        /// Why the read failed.
        source: std::io::Error,
    },
    /// A document was not written in a form utul reads.
    Parse {
        /// The document that did not parse.
        path: utul::DocumentPath,
        /// What utul said about it.
        source: Box<nojson::JsonParseError>,
    },
    /// A document did not check, or did not belong to the library.
    Document {
        /// The document that failed the check.
        path: utul::DocumentPath,
        /// What utul said about it.
        error: Box<utul::DocumentError>,
    },
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Read { path, source } => {
                write!(f, "cannot read `{}`: {source}", path.as_str())
            }
            Self::Parse { path, source } => write!(f, "`{}`: {source}", path.as_str()),
            Self::Document { path, error } => write!(f, "`{}`: {error}", path.as_str()),
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read { source, .. } => Some(source),
            Self::Parse { source, .. } => Some(source),
            Self::Document { error, .. } => Some(error),
        }
    }
}

/// Reads `path` and every document its `@path` references reach, and
/// returns the library holding them all.
///
/// `path` is both the path the root document is known by in the library and
/// the file it is read from, relative to the current directory; it is a
/// `DocumentPath`, so the root is a relative path without `.` or `..`. An
/// `@path` reference is joined to the directory of the document that writes
/// it, and read from the same place.
///
/// A document is checked as it is added to the library, so a document that
/// returns from here has passed `Document::check`. A document that fails
/// fails the whole load, naming the file it was read from.
pub fn load(path: &utul::DocumentPath) -> Result<utul::Library, LoadError> {
    let root = read_document(path, path.clone())?;

    // `Library::add` checks a document as it adds it, and the check wants
    // every document it names already in the library. So the documents are
    // read first into a map by path, then added in dependency order: a
    // document after every document it names. A cycle among them is left to
    // `Library::add` to report, as `Missing` at the point it is met.
    let mut pending: HashMap<utul::DocumentPath, utul::Document> = HashMap::new();
    let mut queue = vec![path.clone()];
    pending.insert(path.clone(), root);
    while let Some(at) = queue.pop() {
        let named: Vec<utul::DocumentPath> = pending[&at]
            .external_paths()
            .filter(|named| !pending.contains_key(*named))
            .cloned()
            .collect();
        for named in named {
            let document = read_document(&named, named.clone())?;
            pending.insert(named.clone(), document);
            queue.push(named);
        }
    }

    let mut library = utul::Library::new();
    let mut remaining: Vec<utul::DocumentPath> = pending.keys().cloned().collect();
    while !remaining.is_empty() {
        // A document is added once every document it names is in the
        // library. When none is ready, the first remaining one names one
        // that will never be added: a cycle, which `Library::add` reports.
        let ready = remaining.iter().position(|at| {
            pending[at]
                .external_paths()
                .all(|named| library.get(named).is_some())
        });
        let at = ready.unwrap_or(0);
        let at = remaining.remove(at);
        let document = pending.remove(&at).expect("pending holds it");
        library.add(document).map_err(|error| LoadError::Document {
            path: at,
            error: Box::new(error),
        })?;
    }

    Ok(library)
}

/// Reads and parses the document at the file `path` names, known to the
/// library as `path`.
fn read_document(
    path: &utul::DocumentPath,
    at: utul::DocumentPath,
) -> Result<utul::Document, LoadError> {
    let file = Path::new(path.as_str());
    let text = std::fs::read_to_string(file).map_err(|source| LoadError::Read {
        path: path.clone(),
        source,
    })?;
    utul::Document::parse(at, &text).map_err(|source| LoadError::Parse {
        path: path.clone(),
        source: Box::new(source),
    })
}
