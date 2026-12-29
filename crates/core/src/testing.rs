//! A pretend computer. It answers the package managers' queries and writes down every command that would run.
use crate::{Cmd, Reply, Runner};
use std::{cell::RefCell, collections::BTreeSet, io};

#[derive(Default)]
pub struct FakeRunner {
    pub programs: BTreeSet<&'static str>,
    pub apt_offers: BTreeSet<&'static str>,
    pub apt_installed: RefCell<BTreeSet<String>>,
    pub cargo_installed: RefCell<BTreeSet<String>>,
    pub root: bool,
    /// Commands start and then fail without doing anything.
    pub fails: bool,
    /// The package arrives, and the command still reports an error.
    pub fails_late: bool,
    /// Commands that change the computer.
    pub ran: RefCell<Vec<String>>,
    pub asked: RefCell<Vec<String>>,
}

impl FakeRunner {
    pub fn debian() -> Self {
        Self {
            programs: ["sudo", "apt-get", "cargo"].into(),
            apt_offers: ["ripgrep", "fd-find", "jq"].into(),
            ..Self::default()
        }
    }

    pub fn ran(&self) -> Vec<String> {
        self.ran.borrow().clone()
    }
}

impl Runner for FakeRunner {
    fn has(&self, program: &str) -> bool {
        self.programs.contains(program)
    }

    fn is_root(&self) -> bool {
        self.root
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
        match (cmd.program.as_str(), cmd.args[0].as_str()) {
            ("apt-cache", "policy") if self.apt_offers.contains(package) => reply(
                true,
                format!("{package}:\n  Installed: (none)\n  Candidate: 1.0-1\n"),
            ),
            ("apt-cache", "policy") => reply(true, String::new()),
            ("dpkg-query", _) if self.apt_installed.borrow().contains(package) => {
                reply(true, "install ok installed".into())
            }
            ("dpkg-query", _) => reply(false, String::new()),
            ("apt-get", "install") if cmd.args[1] == "--simulate" => reply(
                true,
                format!("Inst libfox1 (1.0 Fox)\nInst {package} (1.0-1 Fox)\nConf {package} (1.0-1 Fox)\n"),
            ),
            ("apt-get", "remove") if cmd.args[1] == "--simulate" => {
                reply(true, format!("Remv {package} [1.0-1]\n"))
            }
            ("cargo", "install") if package == "--list" => {
                let list = self.cargo_installed.borrow();
                reply(
                    true,
                    list.iter()
                        .map(|name| format!("{name} v1.0.0:\n    {name}\n"))
                        .collect(),
                )
            }
            _ => panic!("a query that might change something: {cmd}"),
        }
    }

    fn run(&self, cmd: &Cmd) -> io::Result<bool> {
        self.ran.borrow_mut().push(cmd.to_string());
        if self.fails {
            return Ok(false);
        }
        let set = if cmd.program == "cargo" {
            &self.cargo_installed
        } else {
            &self.apt_installed
        };
        let package = cmd.args.last().cloned().unwrap_or_default();
        if cmd.args.iter().any(|arg| arg == "install") {
            set.borrow_mut().insert(package);
        } else {
            set.borrow_mut().remove(&package);
        }
        Ok(!self.fails_late)
    }
}
