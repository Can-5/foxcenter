//! Everything slow happens here, on another thread, so that the window never freezes.
use foxcenter_core::{
    Approval, Cmd, Distro, Dotfiles, Engine, Error, Hardware, Mode, Module, Offer, Outcome, Plan, Records,
    Runner, Scan, Step, StepState, SystemRunner, Updates,
};
use gtk::gio;
use std::path::PathBuf;

/// What a thread needs to know about this computer.
#[derive(Debug, Clone)]
pub struct Place {
    pub distro: Distro,
    pub hardware: Hardware,
    pub home: PathBuf,
    pub state: PathBuf,
    /// Usually `~/.config/foxcenter`.
    pub config: PathBuf,
    pub mode: Mode,
}

/// What to plan.
#[derive(Debug, Clone)]
pub enum Wish {
    Install {
        item: Box<foxcenter_core::Item>,
        method: Option<foxcenter_core::Method>,
    },
    Step(Step),
    Undo(String),
}

impl Wish {
    pub fn title(&self) -> &str {
        match self {
            Self::Install { item, .. } => &item.ad,
            Self::Step(step) => step.title,
            Self::Undo(id) => Step::find(id).map_or(id, |step| step.title),
        }
    }
}

/// A row of a module's page.
#[derive(Debug, Clone)]
pub struct Choice {
    pub wish: Wish,
    pub about: String,
    /// Why there is nothing to do, if so.
    pub closed: Option<String>,
}

impl Place {
    pub fn detect() -> Self {
        let runner = SystemRunner::new();
        let home = gtk::glib::home_dir();
        // The variables are not used inside a Flatpak: there they point into the sandbox, but the record is shared
        // with the terminal program.
        let folder = |name, usual| {
            std::env::var_os(name)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute() && !SystemRunner::is_sandboxed())
                .unwrap_or_else(|| home.join(usual))
                .join("foxcenter")
        };
        Self {
            distro: Distro::detect(&runner),
            hardware: Hardware::detect(),
            state: folder("XDG_STATE_HOME", ".local/state"),
            config: folder("XDG_CONFIG_HOME", ".config"),
            home,
            mode: Mode::Real,
        }
    }

    pub fn settings_file(&self) -> PathBuf {
        self.config.join("ayarlar.json")
    }

    pub fn records(&self) -> Records {
        Records::at(self.state.join("kurulumlar.json"))
    }

    pub fn updates(&self) -> Updates {
        Updates::new(self.state.join("katalog"))
    }

    pub fn dotfiles(&self) -> Dotfiles {
        Dotfiles::new(self.home.clone(), &self.state)
    }

    fn engine<'a>(&self, runner: &'a dyn Runner) -> Engine<'a> {
        Engine::new(
            runner,
            self.distro.clone(),
            self.records(),
            self.mode,
            self.home.clone(),
        )
        .with_pkexec()
    }

    pub async fn plan(&self, wish: Wish) -> Result<Plan, Error> {
        let place = self.clone();
        away(move || {
            let runner = SystemRunner::new();
            let engine = place.engine(&runner);
            match wish {
                Wish::Install { item, method } => engine.plan_install(&item, method),
                Wish::Step(step) => engine.plan_step(step),
                Wish::Undo(id) => engine.plan_undo(&id, None),
            }
        })
        .await
    }

    /// `log` gets the output line by line.
    pub async fn apply(
        &self,
        plan: Plan,
        approval: Approval,
        log: async_channel::Sender<String>,
    ) -> Result<Outcome, Error> {
        let place = self.clone();
        away(move || place.engine(&heard(log)).apply(&plan, approval)).await
    }

    pub async fn choices(
        &self,
        module: Module,
        catalog: foxcenter_core::Catalog,
    ) -> Result<Vec<Choice>, Error> {
        let place = self.clone();
        away(move || {
            let runner = SystemRunner::new();
            let engine = place.engine(&runner);
            let choice = |offer: Offer| {
                Ok(match offer {
                    Offer::Item(item) => Choice {
                        about: item.aciklama.clone(),
                        closed: engine.hindrance(item)?.map(Into::into),
                        wish: Wish::Install {
                            item: Box::new(item.clone()),
                            method: None,
                        },
                    },
                    Offer::Step(step) => Choice {
                        about: step.why.into(),
                        closed: match engine.step_state(step)? {
                            StepState::Ready => None,
                            StepState::Done => Some("Zaten istenen durumda".into()),
                            StepState::NotHere(why) => Some(why),
                        },
                        wish: Wish::Step(step),
                    },
                })
            };
            module
                .offers(&catalog, &place.distro, &place.hardware)
                .into_iter()
                .map(choice)
                .collect()
        })
        .await
    }

    /// Runs commands that fetch something. The first failure stops.
    pub async fn fetch(&self, cmds: Vec<Cmd>, log: async_channel::Sender<String>) -> Result<(), Error> {
        away(move || {
            let runner = heard(log);
            for cmd in &cmds {
                if !runner.has(&cmd.program) {
                    return Err(Error::MissingProgram(cmd.program.clone()));
                }
                if !runner.run(cmd).unwrap_or(false) {
                    return Err(Error::Update("İndirilemedi; iletiler yukarıda.".into()));
                }
            }
            Ok(())
        })
        .await
    }

    pub async fn scan(&self, folder: PathBuf) -> Result<Scan, Error> {
        let dotfiles = self.dotfiles();
        away(move || dotfiles.scan(&folder)).await
    }
}

fn heard(log: async_channel::Sender<String>) -> SystemRunner {
    // The window may be gone; the work still has to end properly.
    SystemRunner::with_listener(move |line| drop(log.send_blocking(line.to_owned())))
}

async fn away<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    match gio::spawn_blocking(work).await {
        Ok(result) => result,
        Err(panic) => std::panic::resume_unwind(panic),
    }
}
