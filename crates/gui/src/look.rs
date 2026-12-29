//! Puts the chosen theme on. It touches this program only, never the desktop's settings.
use crate::settings::{Settings, Theme, gtk_themes};
use adw::prelude::*;
use gtk::{gdk, gio};
use std::path::PathBuf;

const OWN: &str = "
.dil-nokta { min-width: 10px; min-height: 10px; border-radius: 99px; }
.komut { font-family: monospace; font-size: 0.95em; }
.gunluk { font-family: monospace; font-size: 0.9em; padding: 12px; }
";

/// Colours GitHub users know the languages by; the rest stays grey.
const LANGUAGES: [(&str, &str); 11] = [
    ("Rust", "#dea584"),
    ("Go", "#00add8"),
    ("Python", "#3572a5"),
    ("TypeScript", "#3178c6"),
    ("JavaScript", "#c9b01a"),
    ("C", "#777777"),
    ("C++", "#f34b7d"),
    ("Shell", "#62a83a"),
    ("Vim Script", "#199f4b"),
    ("Haskell", "#7a68a6"),
    ("Emacs Lisp", "#a55ec9"),
];

/// A class name for the dot beside a language.
pub fn language_class(language: &str) -> String {
    let index = LANGUAGES.iter().position(|(name, _)| *name == language);
    format!("dil-{}", index.map_or("diger".into(), |index| index.to_string()))
}

pub struct Look {
    display: gdk::Display,
    accent: gtk::CssProvider,
    theme: std::cell::RefCell<Option<gtk::CssProvider>>,
}

impl Look {
    pub fn new(display: &gdk::Display) -> Self {
        let own = gtk::CssProvider::new();
        let dots: String = LANGUAGES
            .iter()
            .enumerate()
            .map(|(index, (_, color))| format!(".dil-{index} {{ background: {color}; }}\n"))
            .collect();
        own.load_from_string(&format!("{OWN}.dil-diger {{ background: #8a94a3; }}\n{dots}"));
        gtk::style_context_add_provider_for_display(display, &own, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        let accent = gtk::CssProvider::new();
        gtk::style_context_add_provider_for_display(display, &accent, gtk::STYLE_PROVIDER_PRIORITY_USER + 1);
        Self {
            display: display.clone(),
            accent,
            theme: Default::default(),
        }
    }

    pub fn apply(&self, settings: &Settings) {
        let accent = settings.accent();
        self.accent.load_from_string(&if accent.back.is_empty() {
            String::new()
        } else {
            // The text colour is mixed towards the page's own, so links stay readable in light and dark.
            format!(
                "@define-color accent_bg_color {back};\n@define-color accent_fg_color {front};\n\
                 @define-color accent_color mix({back}, @window_fg_color, 0.35);",
                back = accent.back,
                front = accent.front
            )
        });
        let theme = match settings.tema {
            Theme::Gtk => Some(settings.gtk_temasi.clone()),
            Theme::Sistem => system_theme(),
            _ => None,
        };
        // A dark theme on libadwaita's light colours would leave light patches.
        let dark_theme = theme
            .as_ref()
            .is_some_and(|name| name.to_lowercase().contains("dark"));
        adw::StyleManager::default().set_color_scheme(match settings.tema {
            Theme::Acik => adw::ColorScheme::ForceLight,
            Theme::Koyu => adw::ColorScheme::ForceDark,
            _ if dark_theme => adw::ColorScheme::ForceDark,
            _ => adw::ColorScheme::Default,
        });
        let file = theme.and_then(|name| {
            let folder = gtk_themes(&theme_folders())
                .into_iter()
                .find(|(theme, _)| *theme == name)?
                .1;
            let dark = adw::StyleManager::default().is_dark();
            let wanted = folder.join(if dark { "gtk-dark.css" } else { "gtk.css" });
            Some(if wanted.is_file() {
                wanted
            } else {
                folder.join("gtk.css")
            })
        });
        if let Some(old) = self.theme.take() {
            gtk::style_context_remove_provider_for_display(&self.display, &old);
        }
        if let Some(file) = file {
            let provider = gtk::CssProvider::new();
            provider.load_from_path(&file);
            let priority = gtk::STYLE_PROVIDER_PRIORITY_USER;
            gtk::style_context_add_provider_for_display(&self.display, &provider, priority);
            self.theme.replace(Some(provider));
        }
    }
}

/// The desktop's GTK theme, if it was changed from the one that comes with GNOME.
fn system_theme() -> Option<String> {
    let schema = gio::SettingsSchemaSource::default()?.lookup("org.gnome.desktop.interface", true)?;
    if !schema.has_key("gtk-theme") {
        return None;
    }
    let name = gio::Settings::new("org.gnome.desktop.interface")
        .string("gtk-theme")
        .to_string();
    (!name.is_empty() && !name.starts_with("Adwaita") && name != "Default").then_some(name)
}

/// The user's folders first.
pub fn theme_folders() -> Vec<PathBuf> {
    let mut folders = vec![
        gtk::glib::user_data_dir().join("themes"),
        gtk::glib::home_dir().join(".themes"),
    ];
    folders.extend(
        gtk::glib::system_data_dirs()
            .into_iter()
            .map(|folder| folder.join("themes")),
    );
    folders.push("/run/host/usr/share/themes".into());
    folders
}
