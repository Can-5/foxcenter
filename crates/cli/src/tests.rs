//! Whole commands on a pretend computer: what is shown, asked, run and returned.
use crate::{app::*, ui::Ui};
use foxcenter_core::{Distro, Hardware, testing::FakeRunner};
use std::path::PathBuf;

struct Bench {
    runner: FakeRunner,
    file: PathBuf,
}

struct Seen {
    code: u8,
    out: String,
    err: String,
}

impl Bench {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("foxcenter-test-{}-{name}", std::process::id()));
        Self {
            runner: FakeRunner::debian(),
            file: folder.join("kurulumlar.json"),
        }
    }

    fn run(&self, line: &str, answers: &str) -> Seen {
        self.run_with(line, answers, false)
    }

    fn run_with(&self, line: &str, answers: &str, color: bool) -> Seen {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let ui = Ui {
            input: &mut answers.as_bytes(),
            out: &mut out,
            err: &mut err,
            color,
            interactive: true,
        };
        let distro = Distro::named("debian").unwrap();
        let mut app = App {
            ui,
            runner: &self.runner,
            distro,
            hardware: Hardware::default(),
            home: self.file.with_file_name("ev"),
            state: self.file.parent().unwrap().into(),
        };
        let code = app.run(line.split_whitespace().map(Into::into));
        Seen {
            code,
            out: String::from_utf8(out).unwrap(),
            err: String::from_utf8(err).unwrap(),
        }
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.file.parent().unwrap());
    }
}

#[test]
fn store_filters_and_names_the_primary_language() {
    let bench = Bench::new("store");
    let seen = bench.run("mağaza --dil rust", "");
    assert_eq!(seen.code, OK);
    assert!(seen.out.contains("ripgrep") && !seen.out.contains("lazygit"));
    assert!(seen.out.contains("birincil dil: Rust") && !seen.out.contains("birincil dil: Go"));
    let both = bench.run("mağaza --dil rust,go", "");
    assert!(both.out.contains("ripgrep") && both.out.contains("lazygit"));
}

#[test]
fn unknown_language_lists_the_known_ones() {
    let seen = Bench::new("language").run("mağaza --dil cobol", "");
    assert_eq!(seen.code, FAILED);
    assert!(
        seen.err.contains("cobol") && seen.err.contains("Rust ("),
        "{}",
        seen.err
    );
}

#[test]
fn the_command_is_shown_before_the_question_and_sudo_is_asked_apart() {
    let bench = Bench::new("order");
    let seen = bench.run("kur ripgrep", "e\ne\n");
    assert_eq!(seen.code, OK, "{}{}", seen.out, seen.err);
    let place = |text| {
        seen.out
            .find(text)
            .unwrap_or_else(|| panic!("missing: {text}\n{}", seen.out))
    };
    assert!(place("Komut:") < place("çalıştırılsın mı?"));
    assert!(place("çalıştırılsın mı?") < place("sudo kullanılsın mı?"));
    assert!(place("sudo kullanılsın mı?") < place("ripgrep kuruldu."));
    assert!(seen.out.contains("Çalıştırmak için: rg"));
    assert_eq!(
        bench.runner.ran(),
        ["sudo apt-get install --yes --no-remove -- ripgrep"]
    );
}

#[test]
fn anything_but_yes_means_no() {
    let bench = Bench::new("no");
    for answers in ["", "\n", "h\n", "E tabii\n", "e\n", "e\nh\n", "e\n\n"] {
        let seen = bench.run("kur ripgrep", answers);
        assert_eq!(seen.code, DECLINED, "{answers:?}");
        assert!(seen.out.contains("hiçbir şey yapılmadı"));
    }
    assert!(bench.runner.ran().is_empty());
}

#[test]
fn cargo_asks_once_and_not_for_sudo() {
    let bench = Bench::new("cargo");
    let seen = bench.run("kur ripgrep --kaynak cargo", "evet\n");
    assert_eq!(seen.code, OK);
    assert!(!seen.out.contains("sudo"));
    assert_eq!(
        bench.runner.ran(),
        ["cargo install --locked --version 16.0.0 -- ripgrep"]
    );
}

#[test]
fn dry_run_works_with_every_command_and_changes_nothing() {
    let bench = Bench::new("dry");
    let lines = [
        "mağaza --dry-run",
        "mağaza --dil go --dry-run",
        "kur ripgrep --dry-run",
        "kur eza --dry-run",
        "kur jq --dry-run --dagitim ubuntu",
        "geri-al ripgrep --dry-run --dagitim ubuntu",
        "geri-al --dry-run",
        "doğrula --dry-run",
        "kur gimp --dry-run",
        "kur jq --dry-run --dagitim arch",
        "kur jq --dry-run --dagitim fedora",
        "modul --dry-run",
        "katalog güncelle --dry-run",
        "katalog sıfırla --dry-run",
        "modul dotfiles --depo https://example.org/x --dry-run",
    ];
    for line in lines {
        let seen = bench.run(line, "e\ne\ne\n");
        assert_eq!(seen.code, OK, "{line}: {}", seen.err);
        assert!(!seen.out.contains("[e/H]"), "{line} asks for something");
    }
    assert!(bench.runner.ran().is_empty());
    assert!(!bench.file.exists());
}

#[test]
fn undo_shows_asks_and_removes() {
    let bench = Bench::new("undo");
    bench.run("kur ripgrep", "e\ne\n");
    assert!(bench.run("geri-al", "").out.contains("ripgrep (apt)"));
    assert_eq!(bench.run("geri-al ripgrep", "h\n").code, DECLINED);
    let seen = bench.run("geri-al ripgrep", "e\ne\n");
    assert_eq!(seen.code, OK);
    assert!(seen.out.contains("1 paket kaldırılır: ripgrep") && seen.out.contains("ripgrep kaldırıldı."));
    assert!(bench.run("geri-al", "").out.contains("değişiklik yok"));
}

#[test]
fn colour_comes_and_goes() {
    let bench = Bench::new("colour");
    assert!(bench.run_with("mağaza", "", true).out.contains("\x1b["));
    assert!(!bench.run_with("mağaza", "", false).out.contains('\x1b'));
}

#[test]
fn menu_stays_open_after_every_action_until_told_to_close() {
    let bench = Bench::new("menu");
    // list, search, filter, nonsense, dry run on, install, an unknown item, dry run off, install for real,
    // undo, a module left alone, leave
    let seen = bench.run(
        "",
        "1\n2\narama\n3\ngo\n9\n7\n4\nripgrep\n4\nyok\n7\n4\nripgrep\ne\ne\n5\nripgrep\ne\ne\n6\ngizlilik\n\n0\n",
    );
    assert_eq!(seen.code, OK);
    assert_eq!(seen.out.matches("Seçiminiz:").count(), 12, "{}", seen.out);
    assert_eq!(bench.runner.ran().len(), 2);
    assert!(seen.err.contains("Katalogda \"yok\" yok"));
}

#[test]
fn a_held_enter_key_does_not_redraw_the_menu() {
    let seen = Bench::new("enter").run("", "\n\n\n0\n");
    assert_eq!(seen.out.matches("Çıkış").count(), 1);
    assert_eq!(seen.code, OK);
}

#[test]
fn menu_ends_when_the_input_ends() {
    for answers in ["", "2\n", "3\n", "4\n", "5\n", "6\n"] {
        assert_eq!(Bench::new("eof").run("", answers).code, OK);
    }
}

#[test]
fn a_module_offers_and_the_user_picks() {
    let bench = Bench::new("module");
    assert_eq!(bench.run("modul gizlilik", "\n").code, DECLINED);
    assert_eq!(bench.run("modul gizlilik", "9\n").code, FAILED);
    assert!(bench.runner.ran().is_empty());
    let seen = bench.run("modul gizlilik", "1\ne\ne\n");
    assert_eq!(seen.code, OK, "{}{}", seen.out, seen.err);
    assert!(seen.out.contains("Komut:   sudo ufw --force enable"));
    assert!(bench.run("geri-al", "").out.contains("guvenlik-duvari ("));
    assert_eq!(bench.run("geri-al guvenlik-duvari", "e\ne\n").code, OK);
    assert_eq!(bench.run("modul oyun", "").code, FAILED);
}

#[test]
fn refusing_one_pick_leaves_the_others_open() {
    let bench = Bench::new("picks");
    let seen = bench.run("modul gelistirici", "1,1,2\nh\ne\ne\n");
    assert_eq!(seen.code, DECLINED, "{}{}", seen.out, seen.err);
    assert_eq!(
        bench.runner.ran(),
        ["sudo apt-get install --yes --no-remove -- rustup"]
    );
}

#[test]
fn drivers_without_matching_hardware_are_not_offered() {
    let seen = Bench::new("drivers").run("modul suruculer", "");
    assert!(seen.out.contains("öneri yok") && seen.code == OK);
}

#[test]
fn dotfiles_are_shown_copied_and_taken_back() {
    let bench = Bench::new("dotfiles");
    let folder = bench.file.parent().unwrap().to_owned();
    std::fs::create_dir_all(folder.join("depo")).unwrap();
    std::fs::create_dir_all(folder.join("ev")).unwrap();
    std::fs::write(folder.join("depo/.bashrc"), "yeni").unwrap();
    std::fs::write(folder.join("ev/.bashrc"), "eski").unwrap();
    let read = || std::fs::read_to_string(folder.join("ev/.bashrc")).unwrap();
    let line = format!("modul dotfiles --depo {}", folder.join("depo").display());
    assert_eq!(bench.run(&format!("{line} --dry-run"), "e\n").code, OK);
    assert_eq!(bench.run(&line, "h\n").code, DECLINED);
    assert_eq!(read(), "eski");
    let seen = bench.run(&line, "e\n");
    assert!(
        seen.out.contains(".bashrc (değişir, eskisi saklanır)"),
        "{}{}",
        seen.out,
        seen.err
    );
    assert_eq!(read(), "yeni");
    assert!(bench.run("geri-al", "").out.contains("dotfiles"));
    assert_eq!(bench.run("geri-al dotfiles --dry-run", "").code, OK);
    assert_eq!(read(), "yeni");
    assert_eq!(bench.run("geri-al dotfiles", "e\n").code, OK);
    assert_eq!(read(), "eski");
}

#[test]
fn the_network_waits_for_a_yes() {
    let bench = Bench::new("network");
    assert_eq!(
        bench
            .run("modul dotfiles --depo https://example.org/x", "h\n")
            .code,
        DECLINED
    );
    assert_eq!(bench.run("katalog güncelle", "h\n").code, DECLINED);
    assert!(bench.runner.ran().is_empty());
}
