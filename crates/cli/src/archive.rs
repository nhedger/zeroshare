//! A share's files, concatenated into one stream and described by an encrypted manifest.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use tempfile::TempDir;
use walkdir::WalkDir;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub files: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// The file's path in the share, separated by `/`.
    pub path: String,
    pub size: u64,
}

impl Manifest {
    /// Returns the size of all files together.
    pub fn size(&self) -> Result<u64> {
        self.files
            .iter()
            .try_fold(0_u64, |total, file| total.checked_add(file.size))
            .context("the share's manifest is invalid")
    }
}

/// Reads the files of a share one after another.
#[derive(Debug)]
pub struct Reader {
    files: std::vec::IntoIter<(PathBuf, u64)>,
    current: Option<(PathBuf, io::Take<File>)>,
}

impl Reader {
    /// Lists the files under `paths`, without following symbolic links inside folders.
    pub fn open(paths: &[PathBuf]) -> Result<(Manifest, Self)> {
        let mut entries = Vec::new();
        let mut sources = Vec::new();
        let mut names = HashSet::new();

        for root in paths {
            let root = fs::canonicalize(root).with_context(|| format!("could not open {}", root.display()))?;
            let parent = root.parent().context("can't share the root folder")?;
            for item in WalkDir::new(&root).sort_by_file_name() {
                let item = item?;
                if item.file_type().is_dir() {
                    continue;
                }
                if !item.file_type().is_file() {
                    eprintln!("Skipping {}: not a regular file", item.path().display());
                    continue;
                }
                let path = share_path(item.path().strip_prefix(parent)?)?;
                ensure!(
                    names.insert(path.clone()),
                    "two of the files would both be named {path}"
                );
                let size = item.metadata()?.len();
                entries.push(Entry { path, size });
                sources.push((item.into_path(), size));
            }
        }
        ensure!(!entries.is_empty(), "there are no files to share");

        let reader = Self {
            files: sources.into_iter(),
            current: None,
        };
        Ok((Manifest { files: entries }, reader))
    }
}

impl Read for Reader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        loop {
            if let Some((path, file)) = &mut self.current {
                let read = file.read(buffer)?;
                if read > 0 {
                    return Ok(read);
                }
                if file.limit() > 0 || file.get_mut().read(&mut [0])? > 0 {
                    return Err(io::Error::other(format!(
                        "{} changed while it was being read",
                        path.display()
                    )));
                }
            }
            let Some((path, size)) = self.files.next() else {
                return Ok(0);
            };
            let file = File::open(&path)?.take(size);
            self.current = Some((path, file));
        }
    }
}

/// Writes the files of a share to a temporary folder, and moves them into place at the end.
#[derive(Debug)]
pub struct Writer {
    staging: TempDir,
    output: PathBuf,
    /// The files still to write, last first.
    pending: Vec<(PathBuf, u64)>,
    current: Option<(File, u64)>,
    /// The share's top-level files and folders.
    roots: Vec<PathBuf>,
}

impl Writer {
    pub fn create(manifest: &Manifest, output: &Path) -> Result<Self> {
        let mut pending = Vec::with_capacity(manifest.files.len());
        let mut roots: Vec<PathBuf> = Vec::new();
        for file in &manifest.files {
            let path = local_path(&file.path)?;
            let root = PathBuf::from(
                path.components()
                    .next()
                    .context("the share has an unnamed file")?
                    .as_os_str(),
            );
            if !roots.contains(&root) {
                ensure_absent(&output.join(&root))?;
                roots.push(root);
            }
            pending.push((path, file.size));
        }
        pending.reverse();

        fs::create_dir_all(output).with_context(|| format!("could not create {}", output.display()))?;
        let staging = tempfile::Builder::new().prefix(".zeroshare-").tempdir_in(output)?;

        Ok(Self {
            staging,
            output: output.to_owned(),
            pending,
            current: None,
            roots,
        })
    }

    /// Moves the finished files into place and returns the share's top-level paths.
    pub fn finish(mut self) -> Result<Vec<PathBuf>> {
        self.advance()?;
        ensure!(
            self.current.is_none() && self.pending.is_empty(),
            "the share ended early"
        );

        let mut saved = Vec::with_capacity(self.roots.len());
        for root in &self.roots {
            let target = self.output.join(root);
            ensure_absent(&target)?;
            fs::rename(self.staging.path().join(root), &target)?;
            saved.push(target);
        }

        Ok(saved)
    }

    /// Opens files until one has bytes left to write, creating the empty ones on the way.
    fn advance(&mut self) -> io::Result<()> {
        while self.current.as_ref().is_none_or(|(_, left)| *left == 0) {
            self.current = None;
            let Some((path, size)) = self.pending.pop() else {
                return Ok(());
            };
            let path = self.staging.path().join(path);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            self.current = Some((File::create_new(path)?, size));
        }

        Ok(())
    }
}

impl Write for Writer {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        self.advance()?;
        let (file, left) = self
            .current
            .as_mut()
            .ok_or_else(|| io::Error::other("the share is longer than its manifest says"))?;
        let length = usize::try_from(*left).unwrap_or(usize::MAX).min(buffer.len());
        let written = file.write(&buffer[..length])?;
        *left -= written as u64;

        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn ensure_absent(path: &Path) -> Result<()> {
    if fs::symlink_metadata(path).is_ok() {
        bail!(
            "{} already exists; move it or choose another folder with --output",
            crate::printable(&path.to_string_lossy())
        );
    }

    Ok(())
}

fn share_path(path: &Path) -> Result<String> {
    let parts: Option<Vec<&str>> = path.iter().map(|part| part.to_str()).collect();

    Ok(parts
        .with_context(|| format!("{} isn't valid Unicode", path.display()))?
        .join("/"))
}

/// Converts a path from a manifest, refusing any that could leave the output folder.
fn local_path(path: &str) -> Result<PathBuf> {
    let local = PathBuf::from(path);
    let is_plain = !path.is_empty()
        && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
        && local.components().all(|part| matches!(part, Component::Normal(_)));
    ensure!(
        is_plain,
        "the share has an unsafe file path: {}",
        crate::printable(path)
    );

    Ok(local)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_and_folders_survive_the_round_trip() {
        let (source, target) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        fs::create_dir_all(source.path().join("docs/deep")).unwrap();
        fs::write(source.path().join("docs/a.txt"), "alpha").unwrap();
        fs::write(source.path().join("docs/deep/empty"), "").unwrap();
        fs::write(source.path().join("last-empty"), "").unwrap();

        let paths = [source.path().join("docs"), source.path().join("last-empty")];
        let (manifest, mut reader) = Reader::open(&paths).unwrap();
        let mut writer = Writer::create(&manifest, target.path()).unwrap();
        assert_eq!(io::copy(&mut reader, &mut writer).unwrap(), manifest.size().unwrap());
        writer.finish().unwrap();

        assert_eq!(fs::read_to_string(target.path().join("docs/a.txt")).unwrap(), "alpha");
        assert_eq!(fs::read_to_string(target.path().join("docs/deep/empty")).unwrap(), "");
        assert!(target.path().join("last-empty").exists());
        assert_eq!(
            fs::read_dir(target.path()).unwrap().count(),
            2,
            "the temporary folder is gone"
        );
    }

    #[test]
    fn unsafe_paths_are_refused() {
        for path in ["", "/etc/passwd", "../up", "a/../../up", "a//b", "./a", "a/"] {
            assert!(local_path(path).is_err(), "{path:?}");
        }
    }

    #[test]
    fn existing_files_are_never_overwritten() {
        let target = tempfile::tempdir().unwrap();
        fs::write(target.path().join("a"), "mine").unwrap();
        let manifest = Manifest {
            files: vec![Entry {
                path: "a".into(),
                size: 1,
            }],
        };

        assert!(Writer::create(&manifest, target.path()).is_err());
    }

    #[test]
    fn a_file_that_changes_while_being_read_is_an_error() {
        let source = tempfile::tempdir().unwrap();
        let path = source.path().join("log");
        fs::write(&path, "one").unwrap();
        let (_, mut reader) = Reader::open(std::slice::from_ref(&path)).unwrap();
        fs::write(&path, "one two").unwrap();

        assert!(io::copy(&mut reader, &mut io::sink()).is_err());
    }
}
