use std::{fs, path::Path};

/// The Linux distribution, as far as installing cares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Distro {
    /// A name used in the catalog's `dagitimlar`: "debian", "ubuntu", ...
    pub family: String,
    pub name: String,
}

impl Distro {
    pub const APT: [&str; 2] = ["debian", "ubuntu"];

    pub fn named(family: &str) -> Option<Self> {
        let name = match family {
            "debian" => "Debian",
            "ubuntu" => "Ubuntu",
            _ => return None,
        };
        Some(Self {
            family: family.into(),
            name: name.into(),
        })
    }

    pub fn detect(os_release: &Path) -> Self {
        Self::parse(&fs::read_to_string(os_release).unwrap_or_default())
    }

    /// Derivatives count as what they build on: Linux Mint says `ID_LIKE="ubuntu debian"`.
    pub fn parse(os_release: &str) -> Self {
        let field = |key: &str| {
            os_release.lines().find_map(|line| {
                let value = line.strip_prefix(key)?.strip_prefix('=')?;
                Some(value.trim().trim_matches(['"', '\'']).to_owned())
            })
        };
        let id = field("ID").unwrap_or_default();
        let like = field("ID_LIKE").unwrap_or_default();
        let family = std::iter::once(id.as_str())
            .chain(like.split_whitespace())
            .find(|name| ["debian", "ubuntu", "fedora", "arch"].contains(name))
            .unwrap_or(&id)
            .to_owned();
        let name = field("PRETTY_NAME").filter(|name| !name.is_empty() && !name.contains(char::is_control));
        Self {
            family,
            name: name.unwrap_or_else(|| "bilinmeyen dağıtım".into()),
        }
    }

    pub fn has_apt(&self) -> bool {
        Self::APT.contains(&self.family.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_known_and_derived_distros() {
        let family = |text| Distro::parse(text).family;
        assert_eq!(
            family("PRETTY_NAME=\"Debian GNU/Linux 13 (trixie)\"\nID=debian\n"),
            "debian"
        );
        assert_eq!(family("ID=ubuntu\nID_LIKE=debian\n"), "ubuntu");
        assert_eq!(family("ID=linuxmint\nID_LIKE=\"ubuntu debian\"\n"), "ubuntu");
        assert_eq!(family("ID=fedora\n"), "fedora");
        assert!(!Distro::parse("ID=fedora\n").has_apt());
    }

    #[test]
    fn survives_an_empty_file() {
        assert_eq!(Distro::parse("").name, "bilinmeyen dağıtım");
    }
}
