use crate::{Cmd, Distro, Error, Item, Method, Record, Records, Runner, catalog};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Real,
    /// Looks at this computer, changes nothing.
    DryRun,
    /// Pretends to be on another distribution: neither looks at this computer nor changes it.
    Simulated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Install,
    Undo,
}

/// Everything the user has to know before saying yes.
#[derive(Debug, Clone)]
pub struct Plan {
    pub action: Action,
    pub id: String,
    pub method: Method,
    pub package: String,
    /// Where the package comes from.
    pub source: String,
    pub cmd: Cmd,
    pub effects: Vec<String>,
    /// Things that can go wrong or surprise.
    pub warnings: Vec<String>,
    /// What to type afterwards.
    pub program: Option<String>,
}

impl Plan {
    pub fn needs_sudo(&self) -> bool {
        self.cmd.program == "sudo"
    }
}

/// The user's answers. Sudo has an answer of its own.
#[derive(Debug, Clone, Copy, Default)]
pub struct Approval {
    pub command: bool,
    pub sudo: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Done,
    /// Dry run: nothing was started.
    NothingChanged,
}

pub struct Engine<'a> {
    runner: &'a dyn Runner,
    distro: Distro,
    records: Records,
    mode: Mode,
}

impl<'a> Engine<'a> {
    pub fn new(runner: &'a dyn Runner, distro: Distro, records: Records, mode: Mode) -> Self {
        Self {
            runner,
            distro,
            records,
            mode,
        }
    }

    pub fn distro(&self) -> &Distro {
        &self.distro
    }

    pub fn records(&self) -> &Records {
        &self.records
    }

    pub fn plan_install(&self, item: &Item, wanted: Option<Method>) -> Result<Plan, Error> {
        if self.mode != Mode::Simulated
            && let Some(record) = self.records.load()?.get(&item.id)
            && self.is_installed(record.yontem, &record.paket)?
        {
            return Err(Error::AlreadyInstalled {
                name: item.id.clone(),
                ours: true,
            });
        }
        let (method, package, mut warnings) = self.choose(item, wanted)?;
        if self.mode != Mode::Simulated && self.is_installed(method, package)? {
            return Err(Error::AlreadyInstalled {
                name: item.id.clone(),
                ours: false,
            });
        }
        let (source, cmd, effects);
        match method {
            Method::Apt => {
                source = format!("{} paket deposu, imzayı apt denetler", self.distro.name);
                cmd = Cmd::new(
                    "sudo",
                    &["apt-get", "install", "--yes", "--no-remove", "--", package],
                );
                effects = self.apt_effects("install", package)?;
            }
            Method::Cargo => {
                let version = item.dogrulama.surum_sabit.as_deref().ok_or_else(|| {
                    Error::NoMethod(format!("{} için sabit sürüm yok, cargo ile kurulamaz.", item.id))
                })?;
                source = format!("crates.io, sürüm {version} sabit, özeti cargo denetler");
                cmd = Cmd::new(
                    "cargo",
                    &["install", "--locked", "--version", version, "--", package],
                );
                effects = vec!["Kaynak kod indirilir, derlenir ve cargo'nun bin klasörüne konur.".into()];
                warnings.push(
                    "Derleme sırasında paketin ve bağımlılıklarının derleme kodu sizin yetkinizle çalışır."
                        .into(),
                );
            }
        }
        self.preflight(&cmd)?;
        Ok(Plan {
            action: Action::Install,
            id: item.id.clone(),
            method,
            package: package.into(),
            source,
            cmd,
            effects,
            warnings,
            program: Some(item.program(method).into()),
        })
    }

    /// `item` is only needed to pretend; a real undo goes by the record alone, even if the catalog changed.
    pub fn plan_undo(&self, id: &str, item: Option<&Item>) -> Result<Plan, Error> {
        let record = match (self.mode, item) {
            (Mode::Simulated, Some(item)) => {
                let (yontem, package, _) = self.choose(item, None)?;
                Record {
                    yontem,
                    paket: package.into(),
                }
            }
            _ => self
                .records
                .load()?
                .remove(id)
                .ok_or_else(|| Error::NotOurs(catalog::clean(id)))?,
        };
        let package = record.paket.as_str();
        // The record is a file that anyone may have edited.
        if !catalog::is_package(package) {
            return Err(Error::Records(format!(
                "Kurulum kaydında geçersiz paket adı var ({id})."
            )));
        }
        if self.mode != Mode::Simulated && !self.is_installed(record.yontem, package)? {
            if self.mode == Mode::Real {
                self.records.remove(id)?;
            }
            return Err(Error::Manager(format!(
                "{id} zaten kaldırılmış, yapılacak bir şey yok."
            )));
        }
        let (cmd, effects, warnings) = match record.yontem {
            Method::Apt => (
                Cmd::new("sudo", &["apt-get", "remove", "--yes", "--", package]),
                self.apt_effects("remove", package)?,
                vec!["Birlikte gelen bağımlılıklar kalır. Onları silmek için: sudo apt autoremove".into()],
            ),
            Method::Cargo => (
                Cmd::new("cargo", &["uninstall", "--", package]),
                vec!["Program cargo'nun bin klasöründen silinir.".into()],
                vec![],
            ),
        };
        self.preflight(&cmd)?;
        Ok(Plan {
            action: Action::Undo,
            id: id.into(),
            method: record.yontem,
            package: package.into(),
            source: format!("FoxCenter kurulum kaydı ({})", record.yontem),
            cmd,
            effects,
            warnings,
            program: None,
        })
    }

    /// Carries a plan out. Without every needed approval it does nothing.
    pub fn apply(&self, plan: &Plan, approval: Approval) -> Result<Outcome, Error> {
        if self.mode != Mode::Real {
            return Ok(Outcome::NothingChanged);
        }
        if !approval.command || (plan.needs_sudo() && !approval.sudo) {
            return Err(Error::NotApproved);
        }
        self.preflight(&plan.cmd)?;
        if plan.action == Action::Install {
            // Written first: if the terminal closes halfway, undo still knows about the package.
            let record = Record {
                yontem: plan.method,
                paket: plan.package.clone(),
            };
            self.records.insert(&plan.id, record)?;
        }
        let ran = self.runner.run(&plan.cmd);
        let installed = self.is_installed(plan.method, &plan.package)?;
        if !installed {
            self.records.remove(&plan.id)?;
        }
        let ok =
            ran.map_err(|error| Error::Manager(format!("Komut başlatılamadı: {} ({error})", plan.cmd)))?;
        match (plan.action, ok && installed == (plan.action == Action::Install)) {
            (_, true) => Ok(Outcome::Done),
            (Action::Install, _) if installed => Err(Error::Manager(format!(
                "{} kuruldu ama {} hata bildirdi; iletileri yukarıda. Kaldırmak için: foxcenter geri-al {}",
                plan.id, plan.method, plan.id
            ))),
            (Action::Install, _) => Err(Error::Manager(format!(
                "{} kurulamadı. {}",
                plan.id,
                install_hint(plan.method)
            ))),
            (Action::Undo, _) => Err(Error::Manager(format!(
                "{} kaldırılamadı; {} iletileri yukarıda.",
                plan.id, plan.method
            ))),
        }
    }

    /// The wanted method, or the first one that works here, with a word on why others were passed over.
    fn choose<'i>(
        &self,
        item: &'i Item,
        wanted: Option<Method>,
    ) -> Result<(Method, &'i str, Vec<String>), Error> {
        if !item.supports(&self.distro) {
            return Err(Error::NoMethod(format!(
                "{} bu sistemde desteklenmiyor ({}). Desteklenenler: {}",
                item.id,
                self.distro.name,
                item.dagitimlar.join(", ")
            )));
        }
        let mut reasons = Vec::new();
        for method in Method::ALL
            .into_iter()
            .filter(|&method| wanted.is_none_or(|wanted| wanted == method))
        {
            let Some(package) = item.package(method) else {
                reasons.push(format!("{method}: katalogda bu yöntem yok."));
                continue;
            };
            match self.obstacle(method, package)? {
                Some(reason) => reasons.push(reason),
                None => return Ok((method, package, if wanted.is_none() { reasons } else { vec![] })),
            }
        }
        Err(Error::NoMethod(format!(
            "{} kurulamıyor.\n  - {}",
            item.id,
            reasons.join("\n  - ")
        )))
    }

    fn obstacle(&self, method: Method, package: &str) -> Result<Option<String>, Error> {
        if method == Method::Apt && !self.distro.has_apt() {
            return Ok(Some(format!(
                "apt: yalnızca Debian ve Ubuntu'da var, bu sistem {}.",
                self.distro.name
            )));
        }
        if self.mode == Mode::Simulated {
            return Ok(None);
        }
        Ok(match method {
            Method::Apt if !self.runner.has("apt-get") => Some("apt: apt-get bulunamadı.".into()),
            Method::Apt if !self.apt_offers(package)? => Some(format!(
                "apt: \"{package}\" paket listesinde yok. Liste eskiyse yenileyin: sudo apt-get update"
            )),
            Method::Cargo if !self.runner.has("cargo") => {
                Some("cargo: Rust kurulu değil. Kurmak için: https://rustup.rs".into())
            }
            _ => None,
        })
    }

    fn preflight(&self, cmd: &Cmd) -> Result<(), Error> {
        if self.mode != Mode::Real {
            return Ok(());
        }
        if self.runner.is_root() {
            return Err(Error::RunsAsRoot);
        }
        if !self.runner.has(&cmd.program) {
            return Err(Error::MissingProgram(cmd.program.clone()));
        }
        Ok(())
    }

    fn query(&self, program: &str, args: &[&str]) -> Result<crate::Reply, Error> {
        let cmd = Cmd::new(program, args);
        self.runner
            .query(&cmd)
            .map_err(|error| Error::Manager(format!("Sorgu çalışmadı: {cmd} ({error})")))
    }

    fn apt_offers(&self, package: &str) -> Result<bool, Error> {
        let reply = self.query("apt-cache", &["policy", "--", package])?;
        Ok(reply
            .out
            .lines()
            .filter_map(|line| line.trim().strip_prefix("Candidate:"))
            .any(|version| version.trim() != "(none)"))
    }

    fn is_installed(&self, method: Method, package: &str) -> Result<bool, Error> {
        Ok(match method {
            Method::Apt => {
                // dpkg-query fails for a package it has never heard of; that is an answer too.
                let reply = self.query("dpkg-query", &["--show", "--showformat=${Status}", "--", package])?;
                reply.ok && reply.out.trim() == "install ok installed"
            }
            Method::Cargo => {
                let reply = self.query("cargo", &["install", "--list"])?;
                if !reply.ok {
                    return Err(Error::Manager(format!(
                        "cargo yanıt vermedi:\n{}",
                        clean_lines(&reply.err)
                    )));
                }
                reply
                    .out
                    .lines()
                    .any(|line| line.split_once(" v").is_some_and(|(name, _)| name == package))
            }
        })
    }

    /// Asks apt what would happen. That needs no rights and changes nothing.
    fn apt_effects(&self, action: &str, package: &str) -> Result<Vec<String>, Error> {
        if self.mode == Mode::Simulated {
            return Ok(vec![
                "Deneme başka bir dağıtım içindir; gerçek paket listesine bakılmadı.".into(),
            ]);
        }
        let mut args = vec![action, "--simulate"];
        if action == "install" {
            args.push("--no-remove");
        }
        args.extend(["--", package]);
        let reply = self.query("apt-get", &args)?;
        if !reply.ok {
            return Err(Error::Manager(format!(
                "apt bu işlemi yapamıyor:\n{}",
                clean_lines(&reply.err)
            )));
        }
        let names = |start: &str| -> Vec<String> {
            let named = reply
                .out
                .lines()
                .filter_map(|line| line.strip_prefix(start)?.split_whitespace().next());
            named.map(catalog::clean).collect()
        };
        let effect = |names: Vec<String>, what: &str| {
            (!names.is_empty()).then(|| format!("{} paket {what}: {}", names.len(), names.join(", ")))
        };
        Ok([
            effect(names("Inst "), "kurulur veya yükseltilir"),
            effect(names("Remv "), "kaldırılır"),
        ]
        .into_iter()
        .flatten()
        .collect())
    }
}

fn install_hint(method: Method) -> &'static str {
    match method {
        Method::Apt => "apt iletileri yukarıda. Paket listesi eskiyse: sudo apt-get update",
        Method::Cargo => {
            "cargo iletileri yukarıda. Rust eskiyse \"rustup update\", derleyici eksikse \"build-essential\" paketi gerekir."
        }
    }
}

fn clean_lines(text: &str) -> String {
    text.trim()
        .lines()
        .map(|line| format!("  {}", catalog::clean(line)))
        .collect::<Vec<_>>()
        .join("\n")
}
