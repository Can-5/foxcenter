use crate::{Error, Method};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io, path::PathBuf};

/// What FoxCenter did, so that undo touches nothing else.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Record {
    Package {
        yontem: Method,
        paket: String,
    },
    /// A step of a module. Its undo commands are in the program, not in this file.
    Step {
        adim: String,
    },
}

#[derive(Debug, Clone)]
pub struct Records {
    file: PathBuf,
}

impl Records {
    pub fn at(file: PathBuf) -> Self {
        Self { file }
    }

    /// A missing file means that nothing is installed yet. A broken one is an error, never an empty list.
    pub fn load(&self) -> Result<BTreeMap<String, Record>, Error> {
        let text = match fs::read_to_string(&self.file) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
            Err(error) => return Err(self.error("okunamadı", &error)),
        };
        serde_json::from_str(&text).map_err(|error| self.error("bozuk", &error))
    }

    pub(crate) fn insert(&self, id: &str, record: Record) -> Result<(), Error> {
        let mut all = self.load()?;
        all.insert(id.into(), record);
        self.save(&all)
    }

    pub(crate) fn remove(&self, id: &str) -> Result<(), Error> {
        let mut all = self.load()?;
        all.remove(id);
        self.save(&all)
    }

    fn save(&self, all: &BTreeMap<String, Record>) -> Result<(), Error> {
        serde_json::to_string_pretty(all)
            .map_err(io::Error::from)
            .and_then(|text| write_whole(&self.file, (text + "\n").as_bytes()))
            .map_err(|error| self.error("yazılamadı", &error))
    }

    fn error(&self, what: &str, error: &dyn std::fmt::Display) -> Error {
        Error::Records(format!("Kurulum kaydı {what}: {} ({error})", self.file.display()))
    }
}

/// Writes beside the file and renames, so a crash leaves the old or the new text, never half of one.
pub(crate) fn write_whole(file: &std::path::Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut beside = file.as_os_str().to_owned();
    beside.push(".yeni");
    fs::write(&beside, bytes)?;
    fs::rename(&beside, file)
}
