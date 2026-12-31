//! FoxCenter in a window. Everything it does lives in `foxcenter-core`; this shows it and asks.

mod look;
mod settings;
mod sheet;
mod window;
mod work;

use adw::prelude::*;
use gtk::{gio, glib};

pub const ID: &str = "io.github.can5.foxcenter";
/// A distribution can ship the window under its own name, set while building.
pub const NAME: &str = match option_env!("FOXCENTER_NAME") {
    Some(name) => name,
    None => "FoxCenter",
};

fn main() -> glib::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dry_run = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => false,
        ["--dry-run"] => true,
        ["--version" | "-V" | "--sürüm"] => {
            println!("foxcenter-gui {}", env!("CARGO_PKG_VERSION"));
            return glib::ExitCode::SUCCESS;
        }
        ["--help" | "-h" | "--yardım"] => {
            println!(
                "Kullanım: foxcenter-gui [--dry-run]\n\n--dry-run  Komutları gösterir, hiçbirini çalıştırmaz"
            );
            return glib::ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("Hata: Bilinmeyen seçenek. Yardım için: foxcenter-gui --yardım");
            return glib::ExitCode::from(2);
        }
    };
    let app = adw::Application::builder()
        .application_id(ID)
        .flags(gio::ApplicationFlags::default())
        .build();
    app.connect_activate(move |app| {
        if let Some(window) = app.active_window() {
            return window.present();
        }
        let window = window::Window::new(app, work::Place::detect(), dry_run);
        window.window.present();
        // The window lives as long as the application, and with it everything its buttons need.
        app.connect_shutdown(move |_| drop(window.clone()));
    });
    app.run_with_args::<&str>(&[])
}

#[cfg(test)]
mod tests {
    use super::*;
    use foxcenter_core::{Distro, Mode};
    use settings::{ACCENTS, Settings, Theme};

    /// Needs a display: tools/gui.sh runs it under Xvfb.
    #[gtk::test]
    fn the_window_filters_and_survives_every_page_and_theme() {
        adw::init().expect("no display");
        let app = adw::Application::builder()
            .application_id("io.github.can5.foxcenter.deneme")
            .build();
        app.register(gio::Cancellable::NONE).expect("no session bus");
        let home = std::env::temp_dir().join(format!("foxcenter-gui-window-{}", std::process::id()));
        let place = work::Place {
            distro: Distro::named("debian").expect("known"),
            hardware: Default::default(),
            home: home.clone(),
            state: home.join("durum"),
            config: home.join("ayar"),
            mode: Mode::DryRun,
        };
        let window = window::Window::new(&app, place, true);
        window.window.present();
        let rust = window.visit(0, "", &["Rust"]);
        assert!(rust.contains("ripgrep") && !rust.contains("lazygit"));
        assert!(window.visit(0, "", &["Rust", "Go"]).contains("lazygit"));
        assert!(window.visit(0, "goruntuleme", &[]).contains("bat"));
        assert!(window.visit(0, "yokböyleşey", &[]).contains("Uyan öğe yok"));
        for index in 0..window.page_count() {
            window.visit(i32::try_from(index).expect("few"), "", &[]);
        }
        assert!(window.visit(11, "", &[]).contains("Henüz bir şey yapılmadı"));
        for (tema, _) in Theme::ALL {
            for accent in &ACCENTS {
                let settings = Settings {
                    tema,
                    vurgu: accent.id.into(),
                    gtk_temasi: "yok".into(),
                    deneme: true,
                };
                window.try_settings(settings);
            }
        }
        window.window.close();
        let _ = std::fs::remove_dir_all(home);
    }
}
