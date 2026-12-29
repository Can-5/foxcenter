use foxcenter_core::{Change, Dotfiles, Source};
use std::{
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};

struct Bench {
    folder: PathBuf,
    dotfiles: Dotfiles,
}

impl Bench {
    fn new(name: &str) -> Self {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("dotfiles")
            .join(name);
        let _ = fs::remove_dir_all(&folder);
        for inner in ["home", "depo"] {
            fs::create_dir_all(folder.join(inner)).unwrap();
        }
        let dotfiles = Dotfiles::new(folder.join("home"), &folder.join("home/.local/state/foxcenter"));
        Self { folder, dotfiles }
    }

    fn write(&self, path: &str, text: &str) {
        let file = self.folder.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    fn read(&self, path: &str) -> Option<String> {
        fs::read_to_string(self.folder.join(path)).ok()
    }

    fn repository(&self) -> PathBuf {
        self.folder.join("depo")
    }

    fn apply(&self) -> usize {
        let scan = self.dotfiles.scan(&self.repository()).unwrap();
        self.dotfiles
            .apply(&self.repository(), "depo", &scan.files)
            .unwrap()
    }
}

#[test]
fn files_come_and_the_old_ones_return() {
    let bench = Bench::new("cycle");
    bench.write("depo/.bashrc", "yeni");
    bench.write("depo/.config/nvim/init.lua", "ayar");
    bench.write("depo/.vimrc", "aynı");
    bench.write("home/.bashrc", "eski");
    bench.write("home/.vimrc", "aynı");
    let scan = bench.dotfiles.scan(&bench.repository()).unwrap();
    let changes: Vec<_> = scan
        .files
        .iter()
        .map(|file| (file.path.to_str().unwrap(), file.change))
        .collect();
    assert_eq!(
        changes,
        [
            (".bashrc", Change::Replaces),
            (".config/nvim/init.lua", Change::New),
            (".vimrc", Change::Same)
        ]
    );
    assert_eq!(
        bench.read("home/.bashrc").unwrap(),
        "eski",
        "a scan changed something"
    );
    assert_eq!(bench.apply(), 2);
    assert_eq!(bench.read("home/.bashrc").unwrap(), "yeni");
    assert!(
        bench
            .dotfiles
            .apply(&bench.repository(), "depo", &scan.files)
            .is_err(),
        "applied twice"
    );
    assert!(bench.dotfiles.undo().unwrap().is_empty());
    assert_eq!(bench.read("home/.bashrc").unwrap(), "eski");
    assert_eq!(bench.read("home/.config/nvim/init.lua"), None);
    assert_eq!(bench.read("home/.vimrc").unwrap(), "aynı");
    assert!(bench.dotfiles.undo().is_err());
}

#[test]
fn edits_made_afterwards_survive_undo() {
    let bench = Bench::new("edited");
    bench.write("depo/.bashrc", "yeni");
    bench.write("home/.bashrc", "eski");
    bench.apply();
    bench.write("home/.bashrc", "elle değişti");
    assert_eq!(bench.dotfiles.undo().unwrap(), [Path::new(".bashrc")]);
    assert_eq!(bench.read("home/.bashrc").unwrap(), "elle değişti");
    assert_eq!(
        fs::read_to_string(bench.dotfiles.old_files().join(".bashrc")).unwrap(),
        "eski"
    );
}

#[test]
fn keys_and_the_repository_itself_are_left_out() {
    let bench = Bench::new("never");
    for file in [
        ".git/config",
        ".ssh/authorized_keys",
        ".gnupg/x",
        ".gitignore",
        "README.md",
        "install.sh",
    ] {
        bench.write(&format!("depo/{file}"), "x");
    }
    bench.write("depo/.local/state/foxcenter/kurulumlar.json", "{}");
    let scan = bench.dotfiles.scan(&bench.repository()).unwrap();
    assert!(scan.files.is_empty(), "{:?}", scan.files);
    assert_eq!(scan.skipped.len(), 3, "{:?}", scan.skipped);
}

#[test]
fn links_cannot_lead_a_write_out_of_the_home_folder() {
    let bench = Bench::new("links");
    fs::create_dir_all(bench.folder.join("disari")).unwrap();
    symlink(bench.folder.join("disari"), bench.folder.join("home/.config")).unwrap();
    bench.write("disari/hedef", "dokunma");
    symlink(
        bench.folder.join("disari/hedef"),
        bench.folder.join("home/.bashrc"),
    )
    .unwrap();
    bench.write("depo/.config/hedef", "saldırı");
    bench.write("depo/.bashrc", "saldırı");
    symlink("/etc/passwd", bench.folder.join("depo/.netrc")).unwrap();
    let scan = bench.dotfiles.scan(&bench.repository()).unwrap();
    assert!(scan.files.is_empty());
    assert_eq!(scan.skipped.len(), 3);
    assert_eq!(bench.read("disari/hedef").unwrap(), "dokunma");
}

#[test]
fn an_edited_record_cannot_name_files_elsewhere() {
    let bench = Bench::new("record");
    bench.write("disari", "dokunma");
    bench.write(
        "home/.local/state/foxcenter/dotfiles/kayit.json",
        r#"{"depo":"x","dosyalar":["../disari"]}"#,
    );
    assert!(bench.dotfiles.undo().is_err());
    assert_eq!(bench.read("disari").unwrap(), "dokunma");
}

#[test]
fn only_https_and_local_folders_are_sources() {
    let bench = Bench::new("source");
    let source = |text: &str| bench.dotfiles.source(text);
    let Source::Clone(cmd) = source("https://github.com/a/b").unwrap() else {
        panic!("not cloned")
    };
    assert!(
        cmd.to_string()
            .starts_with("git clone --depth=1 --no-recurse-submodules -- https://github.com/a/b ")
    );
    assert!(matches!(
        source(bench.repository().to_str().unwrap()),
        Ok(Source::Folder(_))
    ));
    for wrong in [
        "--upload-pack=x",
        "ext::sh -c x",
        "http://a/b",
        "git://a/b",
        "/yok",
        "",
        "https://me:pw@a/b",
    ] {
        assert!(source(wrong).is_err(), "{wrong}");
    }
}
