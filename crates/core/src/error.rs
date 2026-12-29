use std::fmt;

/// Every message is meant for the user: what went wrong, then what to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    UnknownItem(String),
    /// No way of installing fits this computer; the text says why.
    NoMethod(String),
    /// Something is already there that FoxCenter did not install.
    AlreadyInstalled {
        name: String,
        ours: bool,
    },
    NotOurs(String),
    RunsAsRoot,
    MissingProgram(String),
    NotApproved,
    /// A query or an action of a package manager failed.
    Manager(String),
    Records(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownItem(id) => {
                write!(f, "Katalogda \"{id}\" yok. Listeyi görmek için: foxcenter mağaza")
            }
            Self::NoMethod(why) | Self::Manager(why) | Self::Records(why) => f.write_str(why),
            Self::AlreadyInstalled { name, ours: true } => {
                write!(f, "{name} zaten kurulu. Kaldırmak için: foxcenter geri-al {name}")
            }
            Self::AlreadyInstalled { name, ours: false } => {
                write!(f, "{name} zaten kurulu, FoxCenter'dan önce kurulmuş. Hiçbir şey yapılmadı.")
            }
            Self::NotOurs(name) => write!(
                f,
                "{name} FoxCenter ile kurulmamış. geri-al yalnızca FoxCenter'ın kurduğunu kaldırır."
            ),
            Self::RunsAsRoot => f.write_str(
                "FoxCenter root olarak kurulum yapmaz. Normal kullanıcınızla çalıştırın; gerekirse sudo ayrıca sorulur.",
            ),
            Self::MissingProgram(name) => write!(f, "Bu iş için \"{name}\" gerekli ama sistemde bulunamadı."),
            Self::NotApproved => f.write_str("Onay verilmedi, hiçbir şey yapılmadı."),
        }
    }
}

impl std::error::Error for Error {}
