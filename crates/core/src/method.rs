use serde::{Deserialize, Serialize};
use std::fmt;

/// A package manager FoxCenter can drive. The order is the order of preference: what the distribution looks
/// after, then what runs in a sandbox, then what builds or runs code of its own while installing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Method {
    Apt,
    Dnf,
    Pacman,
    Flatpak,
    Cargo,
    Npm,
    Pipx,
}

impl Method {
    pub const ALL: [Self; 7] = [
        Self::Apt,
        Self::Dnf,
        Self::Pacman,
        Self::Flatpak,
        Self::Cargo,
        Self::Npm,
        Self::Pipx,
    ];

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|method| method.name() == text)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Apt => "apt",
            Self::Dnf => "dnf",
            Self::Pacman => "pacman",
            Self::Flatpak => "flatpak",
            Self::Cargo => "cargo",
            Self::Npm => "npm",
            Self::Pipx => "pipx",
        }
    }

    /// Third-party registries, where the catalog has to fix the version.
    pub fn is_pinned(self) -> bool {
        matches!(self, Self::Cargo | Self::Npm | Self::Pipx)
    }

    /// Whether `name` can be handed to this manager. No name may start like an option, hold a space or a
    /// character with a meaning of its own, or end in `-` or `+`, which apt reads as an order.
    pub(crate) fn accepts(self, name: &str) -> bool {
        let word = |text: &str, extra: &str| {
            let good = |c: char| c.is_ascii_alphanumeric() || extra.contains(c);
            text.len() <= 100
                && text.chars().all(good)
                && text.starts_with(|c: char| c.is_ascii_alphanumeric())
                && text.ends_with(|c: char| c.is_ascii_alphanumeric())
        };
        match self {
            Self::Apt | Self::Dnf | Self::Pacman => word(name, "-_."),
            Self::Cargo | Self::Pipx => word(name, "-_"),
            Self::Flatpak => word(name, "-_.") && name.split('.').count() >= 3 && !name.contains(".."),
            Self::Npm => match name.strip_prefix('@') {
                Some(scoped) => scoped
                    .split_once('/')
                    .is_some_and(|(scope, name)| word(scope, "-_.") && word(name, "-_.")),
                None => word(name, "-_."),
            },
        }
    }
}

impl fmt::Display for Method {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.name())
    }
}
