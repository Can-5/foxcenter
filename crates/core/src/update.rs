//! A newer catalog from the network. It counts only with a valid signature of the project's key.
use crate::{Catalog, Cmd, Error, records::write_whole};
use minisign_verify::{PublicKey, Signature};
use serde::Deserialize;
use std::{fs, path::PathBuf};

const KEY: &str = include_str!("../../../catalog.pub");
const ADDRESS: &str = "https://can-5.github.io/foxcenter/katalog.json";
/// The number of the built-in catalog; `tools/sign-catalog.sh` raises it.
const BUILT_IN: &str = include_str!("../../../catalog.version");
const LARGEST: &str = "4000000";

#[derive(Deserialize)]
struct Bundle {
    surum: u64,
    ogeler: Vec<serde_json::Value>,
}

#[derive(Debug, Clone)]
pub struct Updates {
    folder: PathBuf,
    key: String,
}

impl Updates {
    /// `folder` is FoxCenter's own state folder.
    pub fn new(folder: PathBuf) -> Self {
        // The last line of a minisign key file is the key.
        Self {
            folder,
            key: KEY.trim().lines().last().unwrap_or_default().into(),
        }
    }

    #[cfg(feature = "testing")]
    pub fn with_key(folder: PathBuf, key: &str) -> Self {
        Self {
            folder,
            key: key.into(),
        }
    }

    pub fn built_in_version() -> u64 {
        BUILT_IN.trim().parse().unwrap_or(0)
    }

    /// The commands that fetch the catalog and its signature, for the user to approve.
    pub fn commands(&self) -> Vec<Cmd> {
        [("katalog.json", ""), ("katalog.json.minisig", ".minisig")]
            .map(|(name, ending)| {
                let target = self.folder.join("inen").join(name).to_string_lossy().into_owned();
                let address = format!("{ADDRESS}{ending}");
                let args = [
                    "--proto",
                    "=https",
                    "--fail",
                    "--silent",
                    "--show-error",
                    "--location",
                ];
                let limits = ["--max-time", "60", "--max-filesize", LARGEST];
                let rest = ["--create-dirs", "--output", &target, "--", &address];
                Cmd::new("curl", &[&args[..], &limits, &rest].concat())
            })
            .into()
    }

    /// Checks what the commands fetched and puts it into use. Returns its number and size.
    pub fn accept(&self) -> Result<(u64, usize), Error> {
        let read = |name: &str| {
            let file = self.folder.join("inen").join(name);
            fs::read_to_string(&file)
                .map_err(|error| wrong(&format!("{} okunamadı: {error}", file.display())))
        };
        let (text, signature) = (read("katalog.json")?, read("katalog.json.minisig")?);
        let (number, catalog) = self.verify(&text, &signature)?;
        if number <= self.current_version() {
            return Err(Error::Update(format!(
                "Katalog zaten güncel (sürüm {}).",
                self.current_version()
            )));
        }
        // The signature goes first: a crash in between leaves a pair that does not match, which is ignored.
        for (name, text) in [("katalog.json.minisig", &signature), ("katalog.json", &text)] {
            write_whole(&self.folder.join(name), text.as_bytes())
                .map_err(|error| wrong(&error.to_string()))?;
        }
        let _ = fs::remove_dir_all(self.folder.join("inen"));
        Ok((number, catalog.items().len()))
    }

    pub fn current_version(&self) -> u64 {
        self.newer()
            .map_or(Self::built_in_version(), |(number, _)| number)
    }

    /// The fetched catalog if it is newer than the built-in one and still carries a valid signature.
    pub fn load(&self) -> Result<Catalog, Vec<crate::CatalogProblem>> {
        self.newer()
            .map_or_else(Catalog::built_in, |(_, catalog)| Ok(catalog))
    }

    fn newer(&self) -> Option<(u64, Catalog)> {
        let text = fs::read_to_string(self.folder.join("katalog.json")).ok()?;
        let signature = fs::read_to_string(self.folder.join("katalog.json.minisig")).ok()?;
        self.verify(&text, &signature)
            .ok()
            .filter(|(number, _)| *number > Self::built_in_version())
    }

    fn verify(&self, text: &str, signature: &str) -> Result<(u64, Catalog), Error> {
        let forged = |_| wrong("imza geçerli değil. Katalog kullanılmadı.");
        let key = PublicKey::from_base64(&self.key).map_err(forged)?;
        key.verify(
            text.as_bytes(),
            &Signature::decode(signature).map_err(forged)?,
            false,
        )
        .map_err(forged)?;
        let bundle: Bundle = serde_json::from_str(text).map_err(|error| wrong(&error.to_string()))?;
        let catalog = Catalog::from_items(bundle.ogeler).map_err(|problems| {
            wrong(&format!(
                "bu sürümün tanımadığı öğeler var, FoxCenter'ı güncelleyin.\n{}",
                problems[0]
            ))
        })?;
        Ok((bundle.surum, catalog))
    }

    /// Back to the built-in catalog.
    pub fn forget(&self) -> Result<(), Error> {
        for name in ["katalog.json", "katalog.json.minisig"] {
            match fs::remove_file(self.folder.join(name)) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    return Err(wrong(&error.to_string()));
                }
                _ => {}
            }
        }
        Ok(())
    }
}

fn wrong(why: &str) -> Error {
    Error::Update(format!("Katalog güncellenemedi: {why}"))
}
