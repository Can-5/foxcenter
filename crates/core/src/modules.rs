use crate::{Catalog, Distro, Hardware, Item, Step, steps::STEPS};

/// A set of offers for one purpose. Nothing in it is done without the user choosing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Module {
    pub id: &'static str,
    pub title: &'static str,
    pub about: &'static str,
}

pub enum Offer<'a> {
    Item(&'a Item),
    Step(Step),
}

const DEVELOPER: [&str; 8] = ["git", "docker", "podman", "rustup", "uv", "pyenv", "fnm", "nvm"];

impl Module {
    pub const DOTFILES: &'static str = "dotfiles";
    pub const ALL: [Self; 5] = [
        Self {
            id: "gizlilik",
            title: "Gizlilik ve güvenlik",
            about: "Güvenlik duvarı, güvenli DNS ve telemetri kapatma",
        },
        Self {
            id: "gelistirici",
            title: "Geliştirici ortamı",
            about: "Git, kapsayıcılar ve dil sürümü yöneticileri",
        },
        Self {
            id: "suruculer",
            title: "Sürücüler",
            about: "Bu bilgisayarın donanımına göre öneriler",
        },
        Self {
            id: "uygulamalar",
            title: "Uygulamalar",
            about: "Flathub'dan masaüstü uygulamaları",
        },
        Self {
            id: Self::DOTFILES,
            title: "Dotfiles",
            about: "Kabuk ve editör ayarlarınızı bir git deposundan aktarır",
        },
    ];

    pub fn find(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|module| module.id == id)
    }

    /// What the module offers on this kind of computer. Dotfiles need a repository first; see [`crate::Dotfiles`].
    pub fn offers<'a>(&self, catalog: &'a Catalog, distro: &Distro, hardware: &Hardware) -> Vec<Offer<'a>> {
        let items = |fits: &dyn Fn(&Item) -> bool| {
            catalog
                .items()
                .iter()
                .filter(|item| item.supports(distro) && fits(item))
                .map(Offer::Item)
                .collect()
        };
        match self.id {
            "gizlilik" => STEPS.into_iter().map(Offer::Step).collect(),
            "gelistirici" => DEVELOPER
                .iter()
                .filter_map(|id| catalog.get(id).ok())
                .filter(|item| item.supports(distro))
                .map(Offer::Item)
                .collect(),
            "suruculer" => items(&|item| item.kategori == "suruculer" && item.fits(hardware)),
            "uygulamalar" => items(&|item| item.kategori == "uygulamalar"),
            _ => vec![],
        }
    }
}
