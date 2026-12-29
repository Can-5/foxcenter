use foxcenter_core::{testing::FakeRunner, *};
use std::path::PathBuf;

const YES: Approval = Approval {
    command: true,
    root: true,
};

fn shown(plan: &Plan) -> String {
    plan.cmds
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n")
}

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
        Engine::new(
            &self.runner,
            distro,
            Records::at(self.file.clone()),
            mode,
            "/home/fox".into(),
        )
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
    assert_eq!(shown(&plan), "sudo apt-get install --yes --no-remove -- fd-find");
    assert!(plan.needs_root());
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
    assert_eq!(shown(&plan), "cargo install --locked --version 10.5.2 -- fd-find");
    assert!(!plan.needs_root());
    assert!(plan.warnings[0].contains("derleme kodu"));
}

#[test]
fn falls_back_to_cargo_and_says_why() {
    let bench = Bench::new("fallback");
    let plan = bench
        .engine(Mode::Real)
        .plan_install(bench.item("eza"), None)
        .unwrap();
    assert_eq!(plan.method(), Some(Method::Cargo));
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
    bench.runner.installed.borrow_mut().clear();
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
            root: false,
        },
        Approval {
            command: false,
            root: true,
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
    bench.runner.installed.borrow_mut().insert("apt:ripgrep".into());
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
            .contains("yapılamadı")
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
            .contains("geri alınamadı")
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
fn each_distro_uses_its_own_manager() {
    for (family, runner, install, undo) in [
        (
            "fedora",
            FakeRunner::fedora(),
            "sudo dnf install --assumeyes -- ripgrep",
            "sudo dnf remove --assumeyes --no-autoremove -- ripgrep",
        ),
        (
            "arch",
            FakeRunner::arch(),
            "sudo pacman -S --noconfirm --needed -- ripgrep",
            "sudo pacman -R --noconfirm -- ripgrep",
        ),
    ] {
        let mut bench = Bench::new(family);
        (bench.family, bench.runner) = (family, runner);
        let plan = bench
            .engine(Mode::Real)
            .plan_install(bench.item("ripgrep"), None)
            .unwrap();
        assert!(
            plan.effects[0].contains("ripgrep") && plan.warnings.is_empty(),
            "{plan:?}"
        );
        assert_eq!(bench.install("ripgrep"), Ok(Outcome::Done));
        assert_eq!(bench.undo("ripgrep"), Ok(Outcome::Done));
        assert_eq!(bench.runner.ran(), [install, undo]);
    }
}

#[test]
fn dnf_table_is_read_without_its_extra_lines() {
    let mut bench = Bench::new("dnf_table");
    (bench.family, bench.runner) = ("fedora", FakeRunner::fedora());
    let plan = bench
        .engine(Mode::DryRun)
        .plan_install(bench.item("jq"), None)
        .unwrap();
    assert_eq!(plan.effects, ["2 paket kurulur veya yükseltilir: jq, libfox"]);
}

#[test]
fn an_unsupported_distro_is_told_which_ones_are() {
    let mut bench = Bench::new("suse");
    bench.family = "suse";
    let error = bench
        .engine(Mode::DryRun)
        .plan_install(bench.item("jq"), None)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("Desteklenenler: debian, ubuntu, fedora, arch"),
        "{error}"
    );
}

#[test]
fn user_level_managers_never_ask_for_root() {
    for (name, id, wanted) in [
        (
            "npm",
            "claude-code",
            "npm install --global --prefix /home/fox/.local --no-fund --no-audit -- @anthropic-ai/claude-code@",
        ),
        ("pipx", "mcp-fetch", "pipx install mcp-server-fetch=="),
        (
            "flatpak",
            "gimp",
            "flatpak install --user --noninteractive -- flathub org.gimp.GIMP",
        ),
    ] {
        let bench = Bench::new(name);
        let plan = bench
            .engine(Mode::Real)
            .plan_install(bench.item(id), None)
            .unwrap();
        assert!(!plan.needs_root());
        assert!(shown(&plan).contains(wanted), "{}", shown(&plan));
        assert_eq!(bench.install(id), Ok(Outcome::Done), "{id}");
        assert_eq!(bench.undo(id), Ok(Outcome::Done), "{id}");
        assert!(bench.runner.installed.borrow().is_empty());
    }
}

#[test]
fn flathub_is_added_once_and_in_sight() {
    let bench = Bench::new("flathub");
    bench.install("gimp").unwrap();
    bench.install("vlc").unwrap();
    let ran = bench.runner.ran();
    assert_eq!(ran.len(), 3);
    assert!(ran[0].contains("remote-add --user --if-not-exists -- flathub https://dl.flathub.org/"));
}

#[test]
fn a_window_asks_with_pkexec() {
    let bench = Bench::new("pkexec");
    let plan = bench
        .engine(Mode::Real)
        .with_pkexec()
        .plan_install(bench.item("ripgrep"), None)
        .unwrap();
    assert!(plan.needs_root() && shown(&plan).starts_with("pkexec apt-get install"));
}

#[test]
fn a_home_folder_with_a_space_is_quoted_when_shown() {
    let cmd = Cmd::new("npm", &["--prefix", "/home/a b/it's"]);
    assert_eq!(cmd.to_string(), r"npm --prefix '/home/a b/it'\''s'");
}

fn step(id: &str) -> Step {
    Step::find(id).unwrap()
}

impl Bench {
    fn do_step(&self, id: &str) -> Result<Outcome, Error> {
        let engine = self.engine(Mode::Real);
        engine.apply(&engine.plan_step(step(id))?, YES)
    }
}

#[test]
fn firewall_goes_up_and_down_again() {
    let bench = Bench::new("firewall");
    assert_eq!(bench.do_step("guvenlik-duvari"), Ok(Outcome::Done));
    assert_eq!(
        bench.runner.ran(),
        [
            "sudo apt-get install --yes --no-remove -- ufw",
            "sudo systemctl enable --now ufw",
            "sudo ufw default deny incoming",
            "sudo ufw --force enable"
        ]
    );
    let again = Error::AlreadyDone {
        name: "guvenlik-duvari".into(),
        ours: true,
    };
    assert_eq!(bench.do_step("guvenlik-duvari"), Err(again));
    assert_eq!(bench.undo("guvenlik-duvari"), Ok(Outcome::Done));
    assert_eq!(
        bench.engine(Mode::Real).step_state(step("guvenlik-duvari")),
        Ok(StepState::Ready)
    );
}

#[test]
fn firewall_is_not_touched_over_ssh() {
    let mut bench = Bench::new("ssh");
    bench
        .runner
        .variables
        .insert("SSH_CONNECTION", "10.0.0.2 5 10.0.0.1 22");
    assert!(
        bench
            .do_step("guvenlik-duvari")
            .unwrap_err()
            .to_string()
            .contains("SSH")
    );
    assert!(bench.runner.ran().is_empty());
}

#[test]
fn a_firewall_that_somebody_else_raised_is_not_ours_to_undo() {
    let bench = Bench::new("other_firewall");
    bench.runner.active.borrow_mut().insert("firewalld".into());
    let done = Error::AlreadyDone {
        name: "guvenlik-duvari".into(),
        ours: false,
    };
    assert_eq!(bench.do_step("guvenlik-duvari"), Err(done));
    assert_eq!(
        bench.undo("guvenlik-duvari"),
        Err(Error::NotOurs("guvenlik-duvari".into()))
    );
}

#[test]
fn dns_shows_the_whole_file_and_takes_it_back() {
    let bench = Bench::new("dns");
    let plan = bench.engine(Mode::Real).plan_step(step("guvenli-dns")).unwrap();
    let shown = plan.effects.join("\n");
    for line in plan.cmds[1].input.as_ref().unwrap().lines().skip(1) {
        assert!(shown.contains(line), "not shown: {line}");
    }
    assert_eq!(bench.do_step("guvenli-dns"), Ok(Outcome::Done));
    assert_eq!(bench.undo("guvenli-dns"), Ok(Outcome::Done));
    assert!(bench.runner.files.borrow().is_empty());
    bench.runner.active.borrow_mut().clear();
    assert!(
        bench
            .do_step("guvenli-dns")
            .unwrap_err()
            .to_string()
            .contains("systemd-resolved çalışmıyor")
    );
}

#[test]
fn telemetry_steps_fit_their_systems() {
    let mut bench = Bench::new("telemetry");
    assert!(matches!(
        bench.engine(Mode::Real).step_state(step("telemetri-dnf")),
        Ok(StepState::NotHere(_))
    ));
    assert_eq!(
        bench.engine(Mode::Real).step_state(step("telemetri-paket")),
        Ok(StepState::Done)
    );
    bench
        .runner
        .installed
        .borrow_mut()
        .insert("apt:popularity-contest".into());
    assert_eq!(bench.do_step("telemetri-paket"), Ok(Outcome::Done));
    assert_eq!(bench.undo("telemetri-paket"), Ok(Outcome::Done));
    bench
        .runner
        .gnome_reports
        .borrow_mut()
        .insert("report-technical-problems".into());
    assert_eq!(bench.do_step("telemetri-gnome"), Ok(Outcome::Done));
    assert!(
        bench
            .runner
            .ran()
            .last()
            .unwrap()
            .starts_with("gsettings set org.gnome.desktop.privacy")
    );
    (bench.family, bench.runner) = ("fedora", FakeRunner::fedora());
    assert_eq!(bench.do_step("telemetri-dnf"), Ok(Outcome::Done));
    assert_eq!(bench.undo("telemetri-dnf"), Ok(Outcome::Done));
}

#[test]
fn a_step_stops_at_its_first_failure() {
    let mut bench = Bench::new("step_fails");
    bench.runner.fails = true;
    assert!(bench.do_step("guvenlik-duvari").is_err());
    assert_eq!(bench.runner.ran().len(), 1);
    assert!(bench.engine(Mode::Real).records().load().unwrap().is_empty());
}

#[test]
fn every_offer_of_every_module_can_be_planned_everywhere() {
    let bench = Bench::new("modules");
    for family in Distro::FAMILIES {
        let distro = Distro::named(family).unwrap();
        let engine = Engine::new(
            &bench.runner,
            distro.clone(),
            Records::at(bench.file.clone()),
            Mode::Simulated,
            "/home/fox".into(),
        );
        for module in Module::ALL {
            for offer in module.offers(&bench.catalog, &distro, &Hardware::default()) {
                match offer {
                    Offer::Item(item) => drop(engine.plan_install(item, None).unwrap()),
                    Offer::Step(step) if matches!(engine.step_state(step), Ok(StepState::Ready)) => {
                        engine.plan_step(step).unwrap();
                        engine.plan_undo(step.id, None).unwrap();
                    }
                    Offer::Step(_) => {}
                }
            }
        }
    }
    assert!(bench.runner.asked.borrow().is_empty());
}

#[test]
fn records_of_version_0_1_are_still_read() {
    let bench = Bench::new("old_record");
    std::fs::create_dir_all(bench.file.parent().unwrap()).unwrap();
    std::fs::write(&bench.file, r#"{"ripgrep":{"yontem":"apt","paket":"ripgrep"}}"#).unwrap();
    bench.runner.installed.borrow_mut().insert("apt:ripgrep".into());
    assert_eq!(bench.undo("ripgrep"), Ok(Outcome::Done));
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
            .contains("geçersiz bir ad")
    );
    assert!(bench.runner.ran().is_empty());
}
