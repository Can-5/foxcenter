//! A pretend computer. It answers the package managers' queries and writes down every command that would run.
use crate::{Cmd, Reply, Runner};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    io,
    path::Path,
};

#[derive(Default)]
pub struct FakeRunner {
    pub programs: BTreeSet<&'static str>,
    /// What apt and pacman have in their lists.
    pub offers: BTreeSet<&'static str>,
    /// `method:package`, such as `apt:ripgrep`.
    pub installed: RefCell<BTreeSet<String>>,
    pub files: RefCell<BTreeMap<String, String>>,
    pub variables: BTreeMap<&'static str, &'static str>,
    /// Names of active services.
    pub active: RefCell<BTreeSet<String>>,
    pub gnome_reports: RefCell<BTreeSet<String>>,
    pub flathub: RefCell<bool>,
    pub root: bool,
    /// Commands start and then fail without doing anything.
    pub fails: bool,
    /// The package arrives, and the command still reports an error.
    pub fails_late: bool,
    /// Commands that change the computer.
    pub ran: RefCell<Vec<String>>,
    pub asked: RefCell<Vec<String>>,
}

const OFFERS: [&str; 7] = [
    "ripgrep",
    "fd-find",
    "jq",
    "git",
    "ufw",
    "popularity-contest",
    "rustup",
];

impl FakeRunner {
    pub fn debian() -> Self {
        Self {
            programs: [
                "sudo",
                "pkexec",
                "apt-get",
                "cargo",
                "npm",
                "pipx",
                "flatpak",
                "systemctl",
                "gsettings",
                "git",
                "curl",
            ]
            .into(),
            offers: OFFERS.into(),
            active: RefCell::new(["systemd-resolved".to_owned()].into()),
            ..Self::default()
        }
    }

    pub fn fedora() -> Self {
        let mut fake = Self::debian();
        fake.programs.remove("apt-get");
        fake.programs.insert("dnf");
        fake
    }

    pub fn arch() -> Self {
        let mut fake = Self::debian();
        fake.programs.remove("apt-get");
        fake.programs.insert("pacman");
        fake
    }

    pub fn ran(&self) -> Vec<String> {
        self.ran.borrow().clone()
    }

    fn is_installed(&self, method: &str, package: &str) -> bool {
        self.installed.borrow().contains(&format!("{method}:{package}"))
    }

    fn list(&self, method: &str) -> Vec<String> {
        let start = format!("{method}:");
        self.installed
            .borrow()
            .iter()
            .filter_map(|name| Some(name.strip_prefix(&start)?.to_owned()))
            .collect()
    }
}

impl Runner for FakeRunner {
    fn has(&self, program: &str) -> bool {
        self.programs.contains(program)
    }

    fn is_root(&self) -> bool {
        self.root
    }

    fn read(&self, file: &Path) -> Option<String> {
        self.files.borrow().get(file.to_str()?).cloned()
    }

    fn env(&self, name: &str) -> Option<String> {
        self.variables.get(name).map(|&value| value.into())
    }

    fn query(&self, cmd: &Cmd) -> io::Result<Reply> {
        self.asked.borrow_mut().push(cmd.to_string());
        let package = cmd.args.last().map(String::as_str).unwrap_or_default();
        let reply = |ok, out: String| {
            Ok(Reply {
                ok,
                out,
                err: String::new(),
            })
        };
        let args: Vec<&str> = cmd.args.iter().map(String::as_str).collect();
        let dry = args.contains(&"--simulate") || args.contains(&"--assumeno");
        match (cmd.program.as_str(), args[0]) {
            ("apt-cache", "policy") if self.offers.contains(package) => reply(
                true,
                format!("{package}:\n  Installed: (none)\n  Candidate: 1.0-1\n"),
            ),
            ("apt-cache", "policy") => reply(true, String::new()),
            ("dpkg-query", _) if self.is_installed("apt", package) => {
                reply(true, "install ok installed".into())
            }
            ("dpkg-query", _) => reply(false, String::new()),
            ("apt-get", "install") if dry => reply(
                true,
                format!("Inst libfox1 (1.0 Fox)\nInst {package} (1.0-1 Fox)\nConf {package} (1.0-1)\n"),
            ),
            ("apt-get", "remove") if dry => reply(true, format!("Remv {package} [1.0-1]\n")),
            ("rpm", "--query") => reply(self.is_installed("dnf", package), String::new()),
            ("dnf", "--cacheonly") if dry => {
                let title = if args[1] == "install" {
                    "Installing"
                } else {
                    "Removing"
                };
                reply(
                    false,
                    format!(
                        "Package Arch Version Repository Size\n{title}:\n {package} x86_64 0:1-1 fedora 1 KiB\n   \
                         replacing old\n{title} dependencies:\n libfox x86_64 0:1-1 fedora 1 KiB\n\n\
                         Transaction Summary:\n {title}: 2 packages\nOperation aborted by the user.\n"
                    ),
                )
            }
            ("pacman", "-Si") => reply(self.offers.contains(package), String::new()),
            ("pacman", "-Q") => reply(self.is_installed("pacman", package), String::new()),
            ("pacman", "-Sp" | "-Rp") => reply(true, format!("{package}\n")),
            ("flatpak", "remotes") => {
                reply(true, if *self.flathub.borrow() { "flathub\n" } else { "" }.into())
            }
            ("flatpak", "list") => reply(true, self.list("flatpak").join("\n")),
            ("cargo", "install") if package == "--list" => {
                let list = self.list("cargo");
                reply(
                    true,
                    list.iter()
                        .map(|name| format!("{name} v1.0.0:\n    {name}\n"))
                        .collect(),
                )
            }
            ("pipx", "list") => reply(
                true,
                self.list("pipx")
                    .iter()
                    .map(|name| format!("{name} 1.0\n"))
                    .collect(),
            ),
            ("npm", "ls") => {
                let list: Vec<_> = self
                    .list("npm")
                    .iter()
                    .map(|name| format!("\"{name}\":{{}}"))
                    .collect();
                reply(
                    !list.is_empty(),
                    format!("{{\"dependencies\":{{{}}}}}", list.join(",")),
                )
            }
            ("systemctl", "is-active") => {
                let on = self.active.borrow().contains(package);
                reply(on, if on { "active\n" } else { "inactive\n" }.into())
            }
            ("gsettings", "get") => reply(
                true,
                format!("{}\n", self.gnome_reports.borrow().contains(package)),
            ),
            _ => panic!("a query that might change something: {cmd}"),
        }
    }

    fn run(&self, cmd: &Cmd) -> io::Result<bool> {
        self.ran.borrow_mut().push(cmd.to_string());
        if self.fails {
            return Ok(false);
        }
        let mut words: Vec<&str> = cmd.args.iter().map(String::as_str).collect();
        let program = if matches!(cmd.program.as_str(), "sudo" | "pkexec") {
            words.remove(0)
        } else {
            cmd.program.as_str()
        };
        let last = *words.last().unwrap_or(&"");
        let ufw = "/etc/ufw/ufw.conf".to_owned();
        match program {
            "flatpak" if words[0] == "remote-add" => *self.flathub.borrow_mut() = true,
            "dnf" if words[0] == "config-manager" => {
                let text = if words[1] == "setopt" {
                    "[fedora]\ncountme=0\n"
                } else {
                    ""
                };
                let file = "/etc/dnf/repos.override.d/99-config_manager.repo".to_owned();
                self.files.borrow_mut().insert(file, text.into());
            }
            "apt-get" | "dnf" | "pacman" | "flatpak" | "cargo" | "npm" | "pipx" => {
                let method = program.trim_end_matches("-get");
                let bare = match last.rfind('@').filter(|&at| at > 0) {
                    Some(at) => &last[..at],
                    None => last.split("==").next().unwrap_or(last),
                };
                let name = format!("{method}:{bare}");
                if matches!(words[0], "install" | "-S") {
                    self.installed.borrow_mut().insert(name);
                } else {
                    self.installed.borrow_mut().remove(&name);
                }
            }
            "ufw" if last == "enable" => {
                self.files.borrow_mut().insert(ufw, "ENABLED=yes\n".into());
            }
            "ufw" if last == "disable" => {
                self.files.borrow_mut().insert(ufw, "ENABLED=no\n".into());
            }
            "tee" => {
                self.files
                    .borrow_mut()
                    .insert(last.into(), cmd.input.clone().unwrap_or_default());
            }
            "rm" => {
                self.files.borrow_mut().remove(last);
            }
            "systemctl" if words[0] == "enable" => {
                self.active.borrow_mut().insert(last.into());
            }
            "systemctl" if words[0] == "disable" => {
                self.active.borrow_mut().remove(last);
            }
            "gsettings" => {
                let key = words[2].to_owned();
                if words[0] == "set" {
                    self.gnome_reports.borrow_mut().remove(&key);
                } else {
                    self.gnome_reports.borrow_mut().insert(key);
                }
            }
            _ => {}
        }
        Ok(!self.fails_late)
    }
}
