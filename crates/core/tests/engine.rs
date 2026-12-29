use foxcenter_core::{testing::FakeRunner, *};
use std::path::PathBuf;

const YES: Approval = Approval {
    command: true,
    sudo: true,
};

/// An engine on a pretend computer, with its records in a folder of its own.
struct Bench {
    runner: FakeRunner,
    family: &'static str,
    file: PathBuf,
    catalog: Catalog,
}

impl Bench {
    fn new(name: &str) -> Self {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = std::fs::remove_dir_all(&folder);
        Self {
            runner: FakeRunner::debian(),
            family: "debian",
            file: folder.join("kurulumlar.json"),
            catalog: Catalog::built_in().unwrap(),
        }
    }

    fn engine(&self, mode: Mode) -> Engine<'_> {
        let distro = Distro {
            family: self.family.into(),
            name: self.family.into(),
        };
        Engine::new(&self.runner, distro, Records::at(self.file.clone()), mode)
    }

    fn item(&self, id: &str) -> &Item {
        self.catalog.get(id).unwrap()
    }

    fn install(&self, id: &str) -> Result<Outcome, Error> {
        let engine = self.engine(Mode::Real);
        engine.apply(&engine.plan_install(self.item(id), None)?, YES)
    }

    fn undo(&self, id: &str) -> Result<Outcome, Error> {
        let engine = self.engine(Mode::Real);
        engine.apply(&engine.plan_undo(id, None)?, YES)
    }
}

#[test]
fn apt_comes_first_and_shows_what_it_brings() {
    let bench = Bench::new("apt_first");
    let plan = bench
        .engine(Mode::Real)
        .plan_install(bench.item("fd"), None)
        .unwrap();
    assert_eq!(
        plan.cmd.to_string(),
        "sudo apt-get install --yes --no-remove -- fd-find"
    );
    assert!(plan.needs_sudo());
    assert_eq!(
        plan.effects,
        ["2 paket kurulur veya yükseltilir: libfox1, fd-find"]
    );
    assert_eq!(plan.program.as_deref(), Some("fdfind"));
}

#[test]
fn cargo_is_pinned_warned_about_and_needs_no_sudo() {
    let bench = Bench::new("cargo");
    let plan = bench
        .engine(Mode::Real)
        .plan_install(bench.item("fd"), Some(Method::Cargo))
        .unwrap();
    assert_eq!(
        plan.cmd.to_string(),
        "cargo install --locked --version 10.5.2 -- fd-find"
    );
    assert!(!plan.needs_sudo());
    assert!(plan.warnings[0].contains("derleme kodu"));
}

#[test]
fn falls_back_to_cargo_and_says_why() {
    let bench = Bench::new("fallback");
    let plan = bench
        .engine(Mode::Real)
        .plan_install(bench.item("eza"), None)
        .unwrap();
    assert_eq!(plan.method, Method::Cargo);
    assert!(plan.warnings[0].contains("\"eza\" paket listesinde yok"));
}

#[test]
fn a_wanted_method_is_never_replaced_by_another() {
    let bench = Bench::new("wanted");
    let error = bench
        .engine(Mode::Real)
        .plan_install(bench.item("eza"), Some(Method::Apt))
        .unwrap_err();
    assert!(error.to_string().contains("apt-get update"));
}

#[test]
fn dry_run_changes_nothing() {
    let bench = Bench::new("dry_run");
    for mode in [Mode::DryRun, Mode::Simulated] {
        let engine = bench.engine(mode);
        let plan = engine.plan_install(bench.item("ripgrep"), None).unwrap();
        // Even a full approval must not matter.
        assert_eq!(engine.apply(&plan, YES), Ok(Outcome::NothingChanged));
    }
    assert!(bench.runner.ran().is_empty());
    assert!(!bench.file.parent().unwrap().exists());
}

#[test]
fn dry_run_of_undo_changes_nothing() {
    let bench = Bench::new("dry_undo");
    bench.install("ripgrep").unwrap();
    let before = std::fs::read(&bench.file).unwrap();
    let engine = bench.engine(Mode::DryRun);
    let plan = engine.plan_undo("ripgrep", None).unwrap();
    assert_eq!(engine.apply(&plan, YES), Ok(Outcome::NothingChanged));
    assert_eq!(bench.runner.ran().len(), 1);
    // Gone by other means: a dry run must leave the record alone too.
    bench.runner.apt_installed.borrow_mut().clear();
    engine.plan_undo("ripgrep", None).unwrap_err();
    assert_eq!(std::fs::read(&bench.file).unwrap(), before);
}

#[test]
fn simulation_does_not_look_at_this_computer() {
    let mut bench = Bench::new("simulated");
    bench.runner = FakeRunner::default();
    let engine = bench.engine(Mode::Simulated);
    engine.plan_install(bench.item("jq"), None).unwrap();
    engine.plan_undo("jq", Some(bench.item("jq"))).unwrap();
    assert!(bench.runner.asked.borrow().is_empty());
}

#[test]
fn nothing_runs_without_both_approvals() {
    let bench = Bench::new("approval");
    let engine = bench.engine(Mode::Real);
    let plan = engine.plan_install(bench.item("ripgrep"), None).unwrap();
    for approval in [
        Approval::default(),
        Approval {
            command: true,
            sudo: false,
        },
        Approval {
            command: false,
            sudo: true,
        },
    ] {
        assert_eq!(engine.apply(&plan, approval), Err(Error::NotApproved));
    }
    assert!(bench.runner.ran().is_empty() && !bench.file.exists());
}

#[test]
fn install_then_undo_leaves_nothing_behind() {
    for (name, id, undo) in [
        ("cycle_apt", "ripgrep", "sudo apt-get remove --yes -- ripgrep"),
        ("cycle_cargo", "eza", "cargo uninstall -- eza"),
    ] {
        let bench = Bench::new(name);
        assert_eq!(bench.install(id), Ok(Outcome::Done));
        assert_eq!(
            bench.install(id),
            Err(Error::AlreadyInstalled {
                name: id.into(),
                ours: true
            })
        );
        assert_eq!(bench.undo(id), Ok(Outcome::Done));
        assert_eq!(bench.runner.ran()[1], undo);
        assert_eq!(bench.undo(id), Err(Error::NotOurs(id.into())));
    }
}

#[test]
fn packages_from_before_are_left_alone() {
    let bench = Bench::new("before");
    bench.runner.apt_installed.borrow_mut().insert("ripgrep".into());
    assert_eq!(
        bench.install("ripgrep"),
        Err(Error::AlreadyInstalled {
            name: "ripgrep".into(),
            ours: false
        })
    );
    assert_eq!(bench.undo("ripgrep"), Err(Error::NotOurs("ripgrep".into())));
    assert!(bench.runner.ran().is_empty());
}

#[test]
fn a_failed_install_leaves_no_record() {
    let mut bench = Bench::new("failed");
    bench.runner.fails = true;
    assert!(
        bench
            .install("ripgrep")
            .unwrap_err()
            .to_string()
            .contains("kurulamadı")
    );
    assert!(bench.engine(Mode::Real).records().load().unwrap().is_empty());
}

#[test]
fn a_package_that_arrived_with_an_error_can_still_be_undone() {
    let mut bench = Bench::new("late");
    bench.runner.fails_late = true;
    assert!(
        bench
            .install("ripgrep")
            .unwrap_err()
            .to_string()
            .contains("geri-al ripgrep")
    );
    bench.runner.fails_late = false;
    assert_eq!(bench.undo("ripgrep"), Ok(Outcome::Done));
}

#[test]
fn a_failed_undo_keeps_the_record() {
    let mut bench = Bench::new("failed_undo");
    bench.install("ripgrep").unwrap();
    bench.runner.fails = true;
    assert!(
        bench
            .undo("ripgrep")
            .unwrap_err()
            .to_string()
            .contains("kaldırılamadı")
    );
    assert!(
        bench
            .engine(Mode::Real)
            .records()
            .load()
            .unwrap()
            .contains_key("ripgrep")
    );
}

#[test]
fn root_may_look_but_not_install() {
    let mut bench = Bench::new("root");
    bench.runner.root = true;
    assert_eq!(bench.install("ripgrep"), Err(Error::RunsAsRoot));
    assert!(
        bench
            .engine(Mode::DryRun)
            .plan_install(bench.item("ripgrep"), None)
            .is_ok()
    );
}

#[test]
fn missing_sudo_is_said_before_anything_happens() {
    let mut bench = Bench::new("no_sudo");
    bench.runner.programs.remove("sudo");
    assert_eq!(
        bench.install("ripgrep"),
        Err(Error::MissingProgram("sudo".into()))
    );
}

#[test]
fn other_distros_get_cargo_but_never_apt() {
    let mut bench = Bench::new("fedora");
    bench.family = "fedora";
    let engine = bench.engine(Mode::DryRun);
    assert_eq!(
        engine.plan_install(bench.item("ripgrep"), None).unwrap().method,
        Method::Cargo
    );
    let error = engine
        .plan_install(bench.item("jq"), None)
        .unwrap_err()
        .to_string();
    assert!(error.contains("Desteklenenler: debian, ubuntu"), "{error}");
}

#[test]
fn a_broken_or_edited_record_stops_everything() {
    let bench = Bench::new("broken_record");
    std::fs::create_dir_all(bench.file.parent().unwrap()).unwrap();
    std::fs::write(&bench.file, "{ bozuk").unwrap();
    assert!(
        bench
            .install("ripgrep")
            .unwrap_err()
            .to_string()
            .contains("Kurulum kaydı bozuk")
    );
    std::fs::write(&bench.file, r#"{"ripgrep":{"yontem":"apt","paket":"--purge"}}"#).unwrap();
    assert!(
        bench
            .undo("ripgrep")
            .unwrap_err()
            .to_string()
            .contains("geçersiz paket adı")
    );
    assert!(bench.runner.ran().is_empty());
}
