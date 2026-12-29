use serde::{Deserialize, Serialize};
use std::fmt;

/// A package manager FoxCenter can drive. The order is the order of preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Method {
    Apt,
    Cargo,
}

impl Method {
    pub const ALL: [Self; 2] = [Self::Apt, Self::Cargo];

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|method| method.to_string() == text)
    }
}

impl fmt::Display for Method {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Apt => "apt",
            Self::Cargo => "cargo",
        })
    }
}
