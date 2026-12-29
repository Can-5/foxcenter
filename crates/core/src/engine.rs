use crate::{
    Cmd, Distro, Error, Item, Method, Record, Records, Runner, Step, StepState, catalog, managers::Desk,
};
use std::path::PathBuf;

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
    /// What undo will need, and how to tell whether it worked.
    pub record: Record,
    /// Where the package comes from, or why the step is offered.
    pub source: String,
    /// Run one after the other; the first failure stops.
    pub cmds: Vec<Cmd>,
    pub effects: Vec<String>,
    /// Things that can go wrong or surprise.
    pub warnings: Vec<String>,
    /// What to type afterwards.
    pub program: Option<String>,
}

impl Plan {
    pub fn needs_root(&self) -> bool {
        self.cmds
            .iter()
            .any(|cmd| matches!(cmd.program.as_str(), "sudo" | "pkexec"))
    }

    pub fn method(&self) -> Option<Method> {
        match self.record {
            Record::Package { yontem, .. } => Some(yontem),
            Record::Step { .. } => None,
        }
    }
}

/// The user's answers. Administrator rights have an answer of their own.
#[derive(Debug, Clone, Copy, Default)]
pub struct Approval {
    pub command: bool,
    pub root: bool,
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
    home: PathBuf,
    elevate: &'static str,
}

impl<'a> Engine<'a> {
    pub fn new(runner: &'a dyn Runner, distro: Distro, records: Records, mode: Mode, home: PathBuf) -> Self {
        Self {
            runner,
            distro,
            records,
            mode,
            home,
            elevate: "sudo",
        }
    }

    /// Asks for administrator rights in a window instead of the terminal.
    pub fn with_pkexec(mut self) -> Self {
        self.elevate = "pkexec";
        self
    }

    pub fn records(&self) -> &Records {
        &self.records
    }

    fn desk(&self) -> Desk<'_> {
        Desk {
            runner: self.runner,
            distro: &self.distro,
            mode: self.mode,
            home: &self.home,
            elevate: self.elevate,
        }
    }

    pub fn plan_install(&self, item: &Item, wanted: Option<Method>) -> Result<Plan, Error> {
        let desk = self.desk();
        if self.mode != Mode::Simulated
            && let Some(Record::Package { yontem, paket }) = self.records.load()?.get(&item.id)
            && desk.installed(*yontem, paket)?
        {
            return Err(Error::AlreadyInstalled {
                name: item.id.clone(),
                ours: true,
            });
        }
        let (method, package, mut warnings) = self.choose(item, wanted)?;
        if self.mode != Mode::Simulated && desk.installed(method, package)? {
            return Err(Error::AlreadyInstalled {
                name: item.id.clone(),
                ours: false,
            });
        }
        let version = item.dogrulama.surum_sabit.as_deref().unwrap_or_default();
        if method.is_pinned() && version.is_empty() {
            return Err(Error::NoMethod(format!(
                "{} için sabit sürüm yok, {method} ile kurulamaz.",
                item.id
            )));
        }
        warnings.extend(desk.warnings(method));
        self.checked(Plan {
            action: Action::Install,
            id: item.id.clone(),
            record: Record::Package {
                yontem: method,
                paket: package.into(),
            },
            source: desk.source(method, version),
            cmds: desk.install(method, package, version)?,
            effects: desk.install_effects(method, package)?,
            warnings,
            program: item.program(method).map(Into::into),
        })
    }

    /// `item` is only needed to pretend; a real undo goes by the record alone, even if the catalog changed.
    pub fn plan_undo(&self, id: &str, item: Option<&Item>) -> Result<Plan, Error> {
        let record = match (self.mode, item, Step::find(id)) {
            (Mode::Simulated, _, Some(step)) => Record::Step { adim: step.id.into() },
            (Mode::Simulated, Some(item), _) => {
                let (yontem, package, _) = self.choose(item, None)?;
                Record::Package {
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
        // The record is a file that anyone may have edited.
        let edited = || {
            Error::Records(format!(
                "Kurulum kaydında geçersiz bir ad var ({}).",
                catalog::clean(id)
            ))
        };
        let desk = self.desk();
        let (source, cmds, effects, warnings);
        match &record {
            Record::Package { yontem, paket } => {
                if !yontem.accepts(paket) {
                    return Err(edited());
                }
                if self.mode != Mode::Simulated && !desk.installed(*yontem, paket)? {
                    return Err(self.already_gone(id)?);
                }
                source = format!("FoxCenter kurulum kaydı ({yontem})");
                cmds = desk.remove(*yontem, paket);
                effects = desk.remove_effects(*yontem, paket)?;
                warnings = match yontem {
                    Method::Apt => {
                        vec![
                            "Birlikte gelen bağımlılıklar kalır. Onları silmek için: sudo apt autoremove"
                                .into(),
                        ]
                    }
                    Method::Dnf => {
                        vec![
                            "Birlikte gelen bağımlılıklar kalır. Onları silmek için: sudo dnf autoremove"
                                .into(),
                        ]
                    }
                    Method::Pacman => vec!["Birlikte gelen bağımlılıklar kalır.".into()],
                    Method::Flatpak => vec![
                        "Paylaşılan çalışma ortamları kalır. Kullanılmayanları silmek için: flatpak uninstall --user --unused"
                            .into(),
                    ],
                    _ => vec![],
                };
            }
            Record::Step { adim } => {
                let step = Step::find(adim).filter(|step| step.id == id).ok_or_else(edited)?;
                if self.mode != Mode::Simulated && step.state(&desk)? != StepState::Done {
                    return Err(self.already_gone(id)?);
                }
                let work = step.undo(&desk)?;
                source = format!("{} (geri alma)", step.title);
                (cmds, effects, warnings) = (work.cmds, work.effects, work.warnings);
            }
        }
        self.checked(Plan {
            action: Action::Undo,
            id: id.into(),
            record,
            source,
            cmds,
            effects,
            warnings,
            program: None,
        })
    }

    /// Whether the package is on this computer, however it came. A pretended computer has nothing.
    pub fn is_installed(&self, item: &Item) -> Result<bool, Error> {
        let desk = self.desk();
        for method in item
            .methods_on(&self.distro)
            .filter(|_| self.mode != Mode::Simulated)
        {
            if desk.installed(method, item.package(method).unwrap_or_default())? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Why the item cannot be offered for installing here, if so.
    pub fn hindrance(&self, item: &Item) -> Result<Option<&'static str>, Error> {
        if self.is_installed(item)? {
            return Ok(Some("Zaten kurulu"));
        }
        match self.choose(item, None) {
            Ok(_) => Ok(None),
            Err(Error::NoMethod(_)) => Ok(Some("Bu bilgisayarda kurulamıyor")),
            Err(error) => Err(error),
        }
    }

    pub fn step_state(&self, step: Step) -> Result<StepState, Error> {
        step.state(&self.desk())
    }

    pub fn plan_step(&self, step: Step) -> Result<Plan, Error> {
        match self.step_state(step)? {
            StepState::Ready => {}
            StepState::Done => {
                let ours = self.records.load()?.contains_key(step.id);
                return Err(Error::AlreadyDone {
                    name: step.id.into(),
                    ours,
                });
            }
            StepState::NotHere(why) => return Err(Error::NoMethod(format!("{}: {why}.", step.title))),
        }
        let work = step.apply(&self.desk())?;
        self.checked(Plan {
            action: Action::Install,
            id: step.id.into(),
            record: Record::Step { adim: step.id.into() },
            source: step.why.into(),
            cmds: work.cmds,
            effects: work.effects,
            warnings: work.warnings,
            program: None,
        })
    }

    /// Carries a plan out. Without every needed approval it does nothing.
    pub fn apply(&self, plan: &Plan, approval: Approval) -> Result<Outcome, Error> {
        if self.mode != Mode::Real {
            return Ok(Outcome::NothingChanged);
        }
        if !approval.command || (plan.needs_root() && !approval.root) {
            return Err(Error::NotApproved);
        }
        self.preflight(&plan.cmds)?;
        if plan.action == Action::Install {
            // Written first: if the terminal closes halfway, undo still knows about it.
            self.records.insert(&plan.id, plan.record.clone())?;
        }
        let mut ran = Ok(true);
        for cmd in &plan.cmds {
            ran = self
                .runner
                .run(cmd)
                .map_err(|error| Error::Manager(format!("Komut başlatılamadı: {} ({error})", cmd.program)));
            if !matches!(ran, Ok(true)) {
                break;
            }
        }
        let there = match &plan.record {
            Record::Package { yontem, paket } => self.desk().installed(*yontem, paket)?,
            Record::Step { adim } => {
                Step::find(adim).map_or(Ok(false), |step| Ok(step.state(&self.desk())? == StepState::Done))?
            }
        };
        if !there {
            self.records.remove(&plan.id)?;
        }
        let ok = ran?;
        let id = &plan.id;
        let hint = plan
            .method()
            .map_or("", |method| self.desk().failure_hint(method));
        match plan.action {
            Action::Install if ok && there => Ok(Outcome::Done),
            Action::Undo if ok && !there => Ok(Outcome::Done),
            Action::Install if there => Err(Error::Manager(format!(
                "{id} yapıldı ama bir komut hata bildirdi; iletileri yukarıda. Geri almak için: foxcenter geri-al {id}"
            ))),
            Action::Install => Err(Error::Manager(format!(
                "{id} yapılamadı; iletiler yukarıda. {hint}"
            ))),
            Action::Undo => Err(Error::Manager(format!("{id} geri alınamadı; iletiler yukarıda."))),
        }
    }

    fn already_gone(&self, id: &str) -> Result<Error, Error> {
        if self.mode == Mode::Real {
            self.records.remove(id)?;
        }
        Ok(Error::Manager(format!(
            "{id} zaten kaldırılmış, yapılacak bir şey yok."
        )))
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
                if wanted.is_some() {
                    reasons.push(format!("{method}: katalogda bu yöntem yok."));
                }
                continue;
            };
            match self.desk().obstacle(method, package)? {
                Some(reason) => reasons.push(reason),
                None => {
                    // Another distribution's manager is no news; a missing package is.
                    reasons.retain(|reason| !reason.contains("bu sistemde kullanılmıyor"));
                    return Ok((method, package, reasons));
                }
            }
        }
        Err(Error::NoMethod(format!(
            "{} kurulamıyor.\n  - {}",
            item.id,
            reasons.join("\n  - ")
        )))
    }

    fn checked(&self, plan: Plan) -> Result<Plan, Error> {
        self.preflight(&plan.cmds)?;
        Ok(plan)
    }

    fn preflight(&self, cmds: &[Cmd]) -> Result<(), Error> {
        if self.mode != Mode::Real {
            return Ok(());
        }
        if self.runner.is_root() {
            return Err(Error::RunsAsRoot);
        }
        match cmds.iter().find(|cmd| !self.runner.has(&cmd.program)) {
            Some(cmd) => Err(Error::MissingProgram(cmd.program.clone())),
            None => Ok(()),
        }
    }
}
