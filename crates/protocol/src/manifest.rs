use std::collections::HashSet;

use serde::{Deserialize, Serialize};

/// The files in a share. Only clients see it: the server stores it encrypted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    /// The files, in the order that the content concatenates them.
    pub files: Vec<ManifestEntry>,
}

/// One file in a [`Manifest`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestEntry {
    /// The file's path in the share, separated by `/`.
    pub path: String,
    /// The file's size in bytes.
    pub size: u64,
}

impl Manifest {
    /// Returns the size of all files together.
    ///
    /// # Errors
    ///
    /// Fails when the sizes overflow, which no real share's do.
    pub fn size(&self) -> Result<u64, InvalidManifestError> {
        self.files
            .iter()
            .try_fold(0_u64, |total, file| total.checked_add(file.size))
            .ok_or(InvalidManifestError::TooLarge)
    }

    /// Checks that the files have distinct paths, none of which could leave the output folder.
    ///
    /// # Errors
    ///
    /// Fails when there are no files, or on the first unsafe or repeated path.
    pub fn validate(&self) -> Result<(), InvalidManifestError> {
        if self.files.is_empty() {
            return Err(InvalidManifestError::Empty);
        }
        let mut seen = HashSet::with_capacity(self.files.len());
        for file in &self.files {
            if file.path.contains('\0') || file.path.split('/').any(|part| matches!(part, "" | "." | "..")) {
                return Err(InvalidManifestError::UnsafePath(file.path.clone()));
            }
            if !seen.insert(&file.path) {
                return Err(InvalidManifestError::RepeatedPath(file.path.clone()));
            }
        }

        Ok(())
    }
}

/// A manifest that clients must refuse.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum InvalidManifestError {
    /// There are no files.
    #[error("there are no files to share")]
    Empty,
    /// The sizes don't add up to a possible size.
    #[error("the share's manifest has impossible sizes")]
    TooLarge,
    /// A path could write outside of the output folder.
    #[error("the share has an unsafe file path: {0:?}")]
    UnsafePath(String),
    /// Two files have the same path.
    #[error("two of the files would both be named {0:?}")]
    RepeatedPath(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(paths: &[&str]) -> Manifest {
        let files = paths
            .iter()
            .map(|&path| ManifestEntry {
                path: path.into(),
                size: 1,
            })
            .collect();
        Manifest { files }
    }

    #[test]
    fn unsafe_and_repeated_paths_are_refused() {
        assert_eq!(manifest(&["a", "b/c..d"]).validate(), Ok(()));
        assert_eq!(manifest(&[]).validate(), Err(InvalidManifestError::Empty));
        assert_eq!(
            manifest(&["a", "a"]).validate(),
            Err(InvalidManifestError::RepeatedPath("a".into()))
        );
        for path in ["", "/etc/passwd", "../up", "a/../../up", "a//b", "./a", "a/", "a\0b"] {
            assert_eq!(
                manifest(&[path]).validate(),
                Err(InvalidManifestError::UnsafePath(path.into()))
            );
        }
    }
}
