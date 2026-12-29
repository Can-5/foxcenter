use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Sistem,
    Acik,
    Koyu,
    /// An installed GTK theme.
    Gtk,
}

impl Theme {
    pub const ALL: [(Self, &str); 4] = [
        (Self::Sistem, "Sistem"),
        (Self::Acik, "Açık"),
        (Self::Koyu, "Koyu"),
        (Self::Gtk, "Kurulu GTK teması"),
    ];
}

/// Name in the file, name on the screen, background and text on it.
pub struct Accent {
    pub id: &'static str,
    pub name: &'static str,
    pub back: &'static str,
    pub front: &'static str,
}

/// The first one leaves the choice to the system.
pub const ACCENTS: [Accent; 7] = [
    Accent {
        id: "sistem",
        name: "Sistem",
        back: "",
        front: "",
    },
    Accent {
        id: "tilki",
        name: "Tilki turuncusu",
        back: "#f26a1b",
        front: "#1c2540",
    },
    Accent {
        id: "mavi",
        name: "Mavi",
        back: "#3584e4",
        front: "#ffffff",
    },
    Accent {
        id: "yesil",
        name: "Yeşil",
        back: "#2f7d4f",
        front: "#ffffff",
    },
    Accent {
        id: "mor",
        name: "Mor",
        back: "#8f4fbf",
        front: "#ffffff",
    },
    Accent {
        id: "kirmizi",
        name: "Kırmızı",
        back: "#c8323c",
        front: "#ffffff",
    },
    Accent {
        id: "gri",
        name: "Gri",
        back: "#5e6b7a",
        front: "#ffffff",
    },
];

/// Kept in `~/.config/foxcenter/ayarlar.json`. Unknown or missing values become the defaults.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub tema: Theme,
    pub gtk_temasi: String,
    pub vurgu: String,
    /// Shows everything and changes nothing.
    pub deneme: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            tema: Theme::Sistem,
            gtk_temasi: String::new(),
            vurgu: ACCENTS[0].id.into(),
            deneme: false,
        }
    }
}

impl Settings {
    /// A broken file is no reason to stay closed: the defaults are used and the reason is returned.
    pub fn load(file: &Path) -> (Self, Option<String>) {
        match fs::read_to_string(file) {
            Ok(text) => match serde_json::from_str(&text) {
                Ok(settings) => (settings, None),
                Err(error) => (
                    Self::default(),
                    Some(format!(
                        "Ayar dosyası okunamadı, varsayılanlar kullanılıyor: {error}"
                    )),
                ),
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => (Self::default(), None),
            Err(error) => (Self::default(), Some(format!("Ayar dosyası okunamadı: {error}"))),
        }
    }

    pub fn save(&self, file: &Path) -> io::Result<()> {
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        let beside = file.with_extension("yeni");
        fs::write(&beside, serde_json::to_vec_pretty(self)?)?;
        fs::rename(&beside, file)
    }

    pub fn accent(&self) -> &'static Accent {
        ACCENTS
            .iter()
            .find(|accent| accent.id == self.vurgu)
            .unwrap_or(&ACCENTS[0])
    }
}

/// Installed themes that style GTK 4, by name.
pub fn gtk_themes(folders: &[PathBuf]) -> Vec<(String, PathBuf)> {
    let mut found: Vec<(String, PathBuf)> = folders
        .iter()
        .filter_map(|folder| fs::read_dir(folder).ok())
        .flatten()
        .flatten()
        .filter(|theme| theme.path().join("gtk-4.0/gtk.css").is_file())
        .filter_map(|theme| {
            Some((
                theme.file_name().into_string().ok()?,
                theme.path().join("gtk-4.0"),
            ))
        })
        .collect();
    // The user's own folder is listed first and wins over a system theme of the same name.
    found.sort_by_key(|(name, _)| name.to_lowercase());
    found.dedup_by(|b, a| a.0 == b.0);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("foxcenter-gui-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn settings_survive_a_restart_and_a_broken_file() {
        let file = folder("settings").join("ayarlar.json");
        assert_eq!(Settings::load(&file), (Settings::default(), None));
        let mine = Settings {
            tema: Theme::Koyu,
            vurgu: "tilki".into(),
            deneme: true,
            ..Settings::default()
        };
        mine.save(&file).unwrap();
        assert_eq!(Settings::load(&file), (mine, None));
        fs::write(&file, "{").unwrap();
        let (settings, trouble) = Settings::load(&file);
        assert!(settings == Settings::default() && trouble.is_some());
        fs::write(&file, r#"{"vurgu":"yok","yeni_ayar":1}"#).unwrap();
        assert_eq!(Settings::load(&file).0.accent().id, "sistem");
    }

    #[test]
    fn only_themes_for_gtk_4_are_listed_once() {
        let folder = folder("themes");
        for theme in [
            "ev/Kar/gtk-4.0",
            "sistem/Kar/gtk-4.0",
            "sistem/buz/gtk-4.0",
            "sistem/Eski/gtk-3.0",
        ] {
            fs::create_dir_all(folder.join(theme)).unwrap();
            fs::write(folder.join(theme).join("gtk.css"), "").unwrap();
        }
        let themes = gtk_themes(&[folder.join("ev"), folder.join("sistem")]);
        let names: Vec<_> = themes.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["buz", "Kar"]);
        assert!(themes[1].1.starts_with(folder.join("ev")));
    }

    /// Text on a button has to be readable in every accent colour (WCAG, 3:1 for bold text and controls).
    #[test]
    fn accents_are_readable() {
        let light = |hex: &str| {
            let part = |at: usize| {
                let value = f64::from(u8::from_str_radix(&hex[at..at + 2], 16).unwrap()) / 255.0;
                if value <= 0.04045 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * part(1) + 0.7152 * part(3) + 0.0722 * part(5)
        };
        for accent in &ACCENTS[1..] {
            let (a, b) = (light(accent.back), light(accent.front));
            let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            assert!(contrast >= 3.0, "{}: {contrast:.2}", accent.name);
        }
    }
}
