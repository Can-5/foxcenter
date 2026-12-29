//! The real program, only with commands that change nothing.
use std::process::{Command, Output, Stdio};

fn foxcenter(home: &std::path::Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_foxcenter"))
        .args(args)
        .env("HOME", home)
        .env_remove("XDG_STATE_HOME")
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

#[test]
fn dry_run_writes_no_file_and_ends_well() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("home");
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    for args in [
        &["kur", "ripgrep", "--dry-run", "--dagitim", "debian"][..],
        &["geri-al", "ripgrep", "--dry-run", "--dagitim", "ubuntu"],
        &["mağaza", "--dil", "rust", "--dry-run"],
        &["doğrula"],
        &["--yardım"],
        &[],
    ] {
        let output = foxcenter(&home, args);
        assert_eq!(output.status.code(), Some(0), "{args:?}");
        assert!(!output.stdout.contains(&0x1b), "colour in a pipe: {args:?}");
    }
    assert_eq!(std::fs::read_dir(&home).unwrap().count(), 0);
}

#[test]
fn wrong_use_and_failure_have_codes_of_their_own() {
    let home = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    assert_eq!(foxcenter(home, &["uçur"]).status.code(), Some(2));
    assert_eq!(
        foxcenter(home, &["kur", "yok", "--dry-run"]).status.code(),
        Some(1)
    );
    assert_eq!(foxcenter(home, &["doğrula", "/yok"]).status.code(), Some(1));
}

#[test]
fn output_that_cannot_be_written_is_a_failure() {
    let full = std::fs::File::options().write(true).open("/dev/full").unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_foxcenter"))
        .arg("mağaza")
        .stdout(full)
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(1));
}
