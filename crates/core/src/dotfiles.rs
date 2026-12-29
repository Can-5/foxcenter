//! Copies settings from a git repository into the home folder, and brings the old ones back.
use crate::{Cmd, Error, records::write_whole};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs, io,
    path::{Component, Path, PathBuf},
};

/// Keys and the folders that hold them are never taken from a repository, nor FoxCenter's own files.
const NEVER: [&str; 6] = [
    ".git",
    ".github",
    ".ssh",
    ".gnupg",
    ".local/state/foxcenter",
    ".local/share/foxcenter",
];
const NOT_SETTINGS: [&str; 4] = [".gitignore", ".gitmodules", ".gitattributes", ".DS_Store"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    New,
    /// Replaces a file that is there; the old one is kept.
    Replaces,
    Same,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DotFile {
    /// Seen from the home folder.
    pub path: PathBuf,
    pub change: Change,
}

#[derive(Debug, Default)]
pub struct Scan {
    pub files: Vec<DotFile>,
    /// Files left out, with the reason.
    pub skipped: Vec<(PathBuf, &'static str)>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Kept {
    depo: String,
    dosyalar: BTreeSet<PathBuf>,
}

/// `state` holds a copy of what was written (`yeni`) and of what was there before (`eski`).
#[derive(Debug, Clone)]
pub struct Dotfiles {
    home: PathBuf,
    state: PathBuf,
}

impl Dotfiles {
    /// `state` is FoxCenter's own state folder.
    pub fn new(home: PathBuf, state: &Path) -> Self {
        Self {
            home,
            state: state.join("dotfiles"),
        }
    }

    /// A folder of this computer, or the command that fetches the repository into [`Dotfiles::checkout`].
    pub fn source(&self, repository: &str) -> Result<Source, Error> {
        let wrong = |why: &str| Err(Error::Dotfiles(why.into()));
        if repository.chars().any(char::is_control) || repository.starts_with('-') {
            return wrong("Depo adresi geçersiz.");
        }
        if let Some(rest) = repository.strip_prefix("https://") {
            if rest.split('/').next().is_some_and(|host| host.contains('@')) {
                return wrong("Adrese parola veya kullanıcı adı yazmayın; git kendisi sorar.");
            }
            let target = self.checkout().to_string_lossy().into_owned();
            let args = [
                "clone",
                "--depth=1",
                "--no-recurse-submodules",
                "--",
                repository,
                &target,
            ];
            return Ok(Source::Clone(Cmd::new("git", &args)));
        }
        let folder = match repository.strip_prefix("~/") {
            Some(rest) => self.home.join(rest),
            None => PathBuf::from(repository),
        };
        match folder.canonicalize() {
            Ok(folder) if folder.is_dir() => Ok(Source::Folder(folder)),
            _ => wrong("Depo https:// ile başlayan bir adres veya bu bilgisayarda bir klasör olmalı."),
        }
    }

    pub fn checkout(&self) -> PathBuf {
        self.state.join("depo")
    }

    /// Makes room for a fresh clone.
    pub fn clear_checkout(&self) -> Result<(), Error> {
        match fs::remove_dir_all(self.checkout()) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(failed(&self.checkout(), &error)),
            _ => fs::create_dir_all(&self.state).map_err(|error| failed(&self.state, &error)),
        }
    }

    /// Compares the repository with the home folder. Changes nothing.
    pub fn scan(&self, repository: &Path) -> Result<Scan, Error> {
        let mut scan = Scan::default();
        self.scan_folder(repository, Path::new(""), &mut scan)?;
        scan.files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(scan)
    }

    fn scan_folder(&self, repository: &Path, inner: &Path, scan: &mut Scan) -> Result<(), Error> {
        let folder = repository.join(inner);
        for entry in fs::read_dir(&folder).map_err(|error| failed(&folder, &error))? {
            let entry = entry.map_err(|error| failed(&folder, &error))?;
            let path = inner.join(entry.file_name());
            let Some(name) = path.to_str() else {
                scan.skipped.push((path, "adı okunamıyor"));
                continue;
            };
            // Settings start with a dot; the rest is the repository's own (README, install scripts).
            if inner.as_os_str().is_empty() && !name.starts_with('.') || NOT_SETTINGS.contains(&name) {
                continue;
            }
            if NEVER.contains(&name) {
                if name != ".git" && name != ".github" {
                    scan.skipped.push((path, "güvenlik nedeniyle aktarılmaz"));
                }
                continue;
            }
            let kind = entry.file_type().map_err(|error| failed(&path, &error))?;
            if name.chars().any(char::is_control) {
                scan.skipped.push((path, "adında denetim karakteri var"));
            } else if kind.is_dir() {
                self.scan_folder(repository, &path, scan)?;
            } else if !kind.is_file() {
                scan.skipped.push((path, "sembolik bağ veya özel dosya"));
            } else {
                match self.compare(&repository.join(&path), &path)? {
                    Ok(change) => scan.files.push(DotFile { path, change }),
                    Err(why) => scan.skipped.push((path, why)),
                }
            }
        }
        Ok(())
    }

    /// The outer error is a failure, the inner one a reason to leave the file out.
    fn compare(&self, from: &Path, path: &Path) -> Result<Result<Change, &'static str>, Error> {
        if let Some(why) = self.unsafe_target(path) {
            return Ok(Err(why));
        }
        let target = self.home.join(path);
        if !target.exists() {
            return Ok(Ok(Change::New));
        }
        let read = |file: &Path| fs::read(file).map_err(|error| failed(file, &error));
        Ok(Ok(if read(from)? == read(&target)? {
            Change::Same
        } else {
            Change::Replaces
        }))
    }

    /// A link on the way could lead a write out of the home folder.
    fn unsafe_target(&self, path: &Path) -> Option<&'static str> {
        if !path.components().all(|part| matches!(part, Component::Normal(_))) {
            return Some("yolu geçersiz");
        }
        let mut target = self.home.clone();
        let mut parts = path.components().peekable();
        while let Some(part) = parts.next() {
            target.push(part);
            let Ok(there) = fs::symlink_metadata(&target) else {
                return None;
            };
            if there.is_symlink() {
                return Some("ev klasörünüzde bu yolda sembolik bağ var");
            }
            if there.is_dir() != parts.peek().is_some() {
                return Some("ev klasörünüzde aynı adda başka türde bir şey var");
            }
        }
        None
    }

    /// Writes the files. Every replaced file is copied away before the first one is touched.
    pub fn apply(&self, repository: &Path, name: &str, files: &[DotFile]) -> Result<usize, Error> {
        if self.is_applied()? {
            return Err(Error::Dotfiles(
                "Daha önce aktarılmış dotfiles var. Önce geri alın: foxcenter geri-al dotfiles".into(),
            ));
        }
        for folder in ["eski", "yeni"] {
            match fs::remove_dir_all(self.state.join(folder)) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => {
                    return Err(failed(&self.state, &error));
                }
                _ => {}
            }
        }
        let files: Vec<_> = files.iter().filter(|file| file.change != Change::Same).collect();
        for file in &files {
            if file.change == Change::Replaces {
                copy(
                    &self.home.join(&file.path),
                    &self.state.join("eski").join(&file.path),
                )?;
            }
            copy(
                &repository.join(&file.path),
                &self.state.join("yeni").join(&file.path),
            )?;
        }
        let kept = Kept {
            depo: name.into(),
            dosyalar: files.iter().map(|file| file.path.clone()).collect(),
        };
        self.save(&kept)?;
        for file in &files {
            if self.unsafe_target(&file.path).is_some() {
                return Err(Error::Dotfiles(format!(
                    "{} bu sırada değişti, durduruldu.",
                    file.path.display()
                )));
            }
            copy(
                &self.state.join("yeni").join(&file.path),
                &self.home.join(&file.path),
            )?;
        }
        Ok(files.len())
    }

    pub fn is_applied(&self) -> Result<bool, Error> {
        Ok(self.load()?.is_some())
    }

    /// Files that undo would bring back or remove.
    pub fn applied_files(&self) -> Result<Vec<PathBuf>, Error> {
        Ok(self
            .load()?
            .map(|kept| kept.dosyalar.into_iter().collect())
            .unwrap_or_default())
    }

    /// Restores the old files. One that was edited since then stays, and is returned.
    pub fn undo(&self) -> Result<Vec<PathBuf>, Error> {
        let Some(mut kept) = self.load()? else {
            return Err(Error::NotOurs("dotfiles".into()));
        };
        let mut edited = Vec::new();
        for path in std::mem::take(&mut kept.dosyalar) {
            let (target, old) = (self.home.join(&path), self.state.join("eski").join(&path));
            let now = fs::read(&target).ok();
            let unsafe_now = self.unsafe_target(&path).is_some();
            if unsafe_now || (now.is_some() && now != fs::read(self.state.join("yeni").join(&path)).ok()) {
                edited.push(path);
            } else if old.exists() {
                copy(&old, &target)?;
            } else if now.is_some() {
                fs::remove_file(&target).map_err(|error| failed(&target, &error))?;
            }
        }
        // The old versions of edited files stay in `eski`, for the user to look at.
        let list = self.state.join("kayit.json");
        fs::remove_file(&list).map_err(|error| failed(&list, &error))?;
        Ok(edited)
    }

    pub fn old_files(&self) -> PathBuf {
        self.state.join("eski")
    }

    fn load(&self) -> Result<Option<Kept>, Error> {
        let file = self.state.join("kayit.json");
        let text = match fs::read_to_string(&file) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(failed(&file, &error)),
        };
        let kept: Kept = serde_json::from_str(&text).map_err(|error| failed(&file, &error.into()))?;
        let good = |path: &PathBuf| path.components().all(|part| matches!(part, Component::Normal(_)));
        if !kept.dosyalar.iter().all(good) {
            return Err(Error::Dotfiles(format!(
                "Kayıtta geçersiz yol var: {}",
                file.display()
            )));
        }
        Ok(Some(kept))
    }

    fn save(&self, kept: &Kept) -> Result<(), Error> {
        let file = self.state.join("kayit.json");
        serde_json::to_vec_pretty(kept)
            .map_err(io::Error::from)
            .and_then(|bytes| write_whole(&file, &bytes))
            .map_err(|error| failed(&file, &error))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Source {
    Folder(PathBuf),
    /// Goes to the network, so it has to be approved first.
    Clone(Cmd),
}

/// Content and permissions.
fn copy(from: &Path, to: &Path) -> Result<(), Error> {
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder).map_err(|error| failed(folder, &error))?;
    }
    fs::copy(from, to).map(drop).map_err(|error| failed(to, &error))
}

fn failed(path: &Path, error: &io::Error) -> Error {
    Error::Dotfiles(format!("Dosya işlenemedi: {} ({error})", path.display()))
}
