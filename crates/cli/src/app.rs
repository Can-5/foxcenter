use crate::{
    args::{self, Args, Command},
    ui::{Style, Ui},
};
use foxcenter_core::{
    Action, Approval, CATEGORIES, Catalog, CatalogProblem, Change, Distro, Dotfiles, Engine, Error, Filter,
    Hardware, Item, Method, Mode, Module, Offer, Outcome, Plan, Record, Records, Runner, Source, Step,
    StepState, Updates,
};
use std::path::{Path, PathBuf};

pub const OK: u8 = 0;
pub const FAILED: u8 = 1;
pub const WRONG_USE: u8 = 2;
pub const DECLINED: u8 = 3;

const HELP: &str = "\
FoxCenter, Linux için uygulama mağazası.

Kullanım: foxcenter [komut] [seçenekler]

Komutlar:
  mağaza [arama]               Öğeleri listeler
    --dil rust,go              Birincil dile göre süzer
    --kategori mcp             Kategoriye göre süzer
  kur <öğe>                    Öğeyi kurar; önce komutu gösterir ve onay ister
    --kaynak flatpak           Yöntemi siz seçin: apt, dnf, pacman, flatpak, cargo, npm, pipx
  geri-al [öğe]                FoxCenter'ın yaptığını geri alır; öğe yoksa listeler
  modul [ad]                   gizlilik, gelistirici, suruculer, uygulamalar, dotfiles
    --depo <adres|klasör>      dotfiles modülü için git deposu
  katalog güncelle             İmzalı yeni kataloğu indirir
  katalog sıfırla              Programla gelen kataloğa döner
  doğrula [klasör]             Katalog dosyalarını denetler
  (komut yok)                  Menüyü açar

Seçenekler:
  --dry-run                    Ne olacağını gösterir, hiçbir şeyi değiştirmez
  --dagitim <ad>               --dry-run ile: debian, ubuntu, fedora veya arch'taymış gibi dener
  -h, --yardım                 Bu metin
  -V, --sürüm                  Sürüm

Pencereli sürüm: foxcenter-gui
Renkleri kapatmak için NO_COLOR ortam değişkenini ayarlayın.
Çıkış kodları: 0 tamam, 1 hata, 2 yanlış kullanım, 3 onay verilmedi.";

pub struct App<'a> {
    pub ui: Ui<'a>,
    pub runner: &'a dyn Runner,
    pub distro: Distro,
    pub hardware: Hardware,
    pub home: PathBuf,
    /// FoxCenter's own folder, usually `~/.local/state/foxcenter`.
    pub state: PathBuf,
}

impl App<'_> {
    pub fn run(&mut self, args: impl IntoIterator<Item = String>) -> u8 {
        let args = match args::parse(args) {
            Ok(args) => args,
            Err(text) => {
                self.ui.error(&format!("{text}\nYardım için: foxcenter --yardım"));
                return WRONG_USE;
            }
        };
        match args.command.clone() {
            Command::Help => self.say(HELP),
            Command::Version => self.say(&format!("foxcenter {}", env!("CARGO_PKG_VERSION"))),
            Command::Check { folder } => self.check(folder.as_deref()),
            Command::UpdateCatalog => self.update_catalog(&args),
            Command::ForgetCatalog => self.forget_catalog(&args),
            Command::Menu if !self.ui.interactive => self.say(HELP),
            command => match self.updates().load() {
                Ok(catalog) => self.with_catalog(&catalog, command, &args),
                Err(problems) => self.show_problems(&problems),
            },
        }
    }

    fn with_catalog(&mut self, catalog: &Catalog, command: Command, args: &Args) -> u8 {
        match command {
            Command::Store { filter } => {
                let code = self.store(catalog, &filter);
                if args.dry_run && code == OK {
                    self.nothing_changed();
                }
                code
            }
            Command::Install { id, method } => {
                self.change(args, |engine| engine.plan_install(catalog.get(&id)?, method))
            }
            Command::Undo { id: None } => self.list_done(),
            Command::Undo { id: Some(id) } => {
                let id = id.to_lowercase();
                if id == Module::DOTFILES {
                    return self.undo_dotfiles(args);
                }
                self.change(args, |engine| engine.plan_undo(&id, catalog.get(&id).ok()))
            }
            Command::Module { id: None, .. } => self.list_modules(),
            Command::Module {
                id: Some(id),
                repository,
            } => match Module::find(&id) {
                None => {
                    let names = Module::ALL.map(|module| module.id).join(", ");
                    self.fail(&format!(
                        "\"{}\" adında modül yok. Modüller: {names}",
                        id.escape_debug()
                    ))
                }
                Some(module) if module.id == Module::DOTFILES => self.dotfiles(args, repository),
                Some(module) => self.module(catalog, args, module),
            },
            _ => self.menu(catalog, args),
        }
    }

    fn say(&mut self, text: &str) -> u8 {
        self.ui.line(text);
        OK
    }

    fn fail(&mut self, text: &str) -> u8 {
        self.ui.error(text);
        FAILED
    }

    fn nothing_changed(&mut self) {
        let text = self
            .ui
            .paint(Style::Good, "Deneme (--dry-run): hiçbir şey değiştirilmedi.");
        self.ui.line(&text);
    }

    fn records(&self) -> Records {
        Records::at(self.state.join("kurulumlar.json"))
    }

    fn updates(&self) -> Updates {
        Updates::new(self.state.join("katalog"))
    }

    fn system(&self, args: &Args) -> Distro {
        args.pretend.clone().unwrap_or_else(|| self.distro.clone())
    }

    fn store(&mut self, catalog: &Catalog, filter: &Filter) -> u8 {
        let known = catalog.languages();
        let known = known
            .iter()
            .map(|(name, count)| format!("{name} ({count})"))
            .collect::<Vec<_>>()
            .join(", ");
        let items = catalog.find(filter);
        if items.is_empty() {
            let unknown = !filter.languages.is_empty()
                && catalog
                    .find(&Filter {
                        languages: filter.languages.clone(),
                        ..Filter::default()
                    })
                    .is_empty();
            return self.fail(&if unknown {
                let wanted = filter.languages.join(", ");
                let wanted = wanted.escape_debug();
                format!("Birincil dili \"{wanted}\" olan öğe yok.\nKatalogdaki diller: {known}")
            } else {
                "Bu aramaya uyan öğe yok. Daha az sözcükle veya süzgeçsiz deneyin.".into()
            });
        }
        let title = self.ui.paint(Style::Fox, "FoxCenter Mağaza");
        self.ui.line(&format!("{title}  {} öğe", items.len()));
        if filter.languages.is_empty() {
            self.ui.line(&format!("Diller: {known}"));
        } else {
            self.ui
                .line("Süzgeç birincil dile bakar: projede başka diller de olabilir.");
        }
        let width = items
            .iter()
            .map(|item| item.id.chars().count())
            .max()
            .unwrap_or(0);
        for (category, name) in CATEGORIES {
            let mut inside = items.iter().filter(|item| item.kategori == category).peekable();
            if inside.peek().is_some() {
                let name = self.ui.paint(Style::Fox, name);
                self.ui.line(&format!("\n{name}"));
            }
            for item in inside {
                self.item(item, width);
            }
        }
        self.ui.line("\nKurmak için: foxcenter kur <öğe>");
        OK
    }

    fn item(&mut self, item: &Item, width: usize) {
        let name = self.ui.paint(Style::Bold, &format!("{:width$}", item.id));
        self.ui.line(&format!("{name}  {}", item.aciklama));
        let methods = item.methods().map(Method::name).collect::<Vec<_>>().join(", ");
        let facts = format!(
            "birincil dil: {}, kaynak: {methods}, lisans: {}",
            item.dil, item.lisans
        );
        let facts = self.ui.paint(Style::Dim, &facts);
        self.ui.line(&format!("{:width$}  {facts}", ""));
    }

    fn list_done(&mut self) -> u8 {
        let dotfiles = self.dotfiles_store().is_applied();
        let (all, dotfiles) = match (self.records().load(), dotfiles) {
            (Ok(all), Ok(dotfiles)) => (all, dotfiles),
            (Err(error), _) | (_, Err(error)) => return self.fail(&error.to_string()),
        };
        if all.is_empty() && !dotfiles {
            return self.say("FoxCenter'ın yaptığı bir değişiklik yok.");
        }
        self.ui.line("FoxCenter'ın yaptıkları:");
        for (id, record) in all {
            let how = match &record {
                Record::Package { yontem, .. } => yontem.name(),
                Record::Step { adim } => Step::find(adim).map_or("adım", |step| step.title),
            };
            self.ui.line(&format!("  {} ({how})", id.escape_debug()));
        }
        if dotfiles {
            self.ui.line("  dotfiles (ayar dosyaları)");
        }
        self.say("Geri almak için: foxcenter geri-al <öğe>")
    }

    fn check(&mut self, folder: Option<&str>) -> u8 {
        let catalog = match folder {
            Some(folder) => Catalog::from_folder(Path::new(folder)),
            None => self.updates().load(),
        };
        match catalog {
            Ok(catalog) => {
                let text = format!("Katalog geçerli: {} öğe.", catalog.items().len());
                let text = self.ui.paint(Style::Good, &text);
                self.say(&text)
            }
            Err(problems) => self.show_problems(&problems),
        }
    }

    fn show_problems(&mut self, problems: &[CatalogProblem]) -> u8 {
        let list = problems
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        self.fail(&format!("Katalogda {} dosya hatalı:\n{list}", problems.len()))
    }

    fn update_catalog(&mut self, args: &Args) -> u8 {
        let updates = self.updates();
        let title = self.ui.paint(Style::Fox, "Katalog güncelleme planı");
        self.ui.line(&title);
        for cmd in updates.commands() {
            let cmd = self.ui.paint(Style::Bold, &cmd.to_string());
            self.ui.line(&format!("  Komut:   {cmd}"));
        }
        self.ui
            .line("  Kaynak:  projenin sitesi; imza bu programdaki anahtarla denetlenir");
        self.ui
            .line("  Etki:    İmza geçerliyse yeni liste kullanılır. Hiçbir şey kurulmaz.\n");
        if args.dry_run {
            self.nothing_changed();
            return OK;
        }
        if !self.runner.has("curl") {
            return self.fail(&Error::MissingProgram("curl".into()).to_string());
        }
        if !self.ui.confirm("İnternetten indirilsin mi?") {
            return self.declined();
        }
        for cmd in updates.commands() {
            if !self.runner.run(&cmd).unwrap_or(false) {
                return self.fail("Katalog indirilemedi. Eski katalog kullanılmaya devam ediyor.");
            }
        }
        match updates.accept() {
            Ok((number, count)) => {
                let text = format!("İmza geçerli. Katalog sürüm {number} kullanılıyor: {count} öğe.");
                let text = self.ui.paint(Style::Good, &text);
                self.say(&text)
            }
            Err(error) => self.fail(&error.to_string()),
        }
    }

    fn forget_catalog(&mut self, args: &Args) -> u8 {
        if args.dry_run {
            self.ui
                .line("İndirilen katalog silinir, programla gelen katalog kullanılır.");
            self.nothing_changed();
            return OK;
        }
        match self.updates().forget() {
            Ok(()) => self.say("Programla gelen katalog kullanılıyor."),
            Err(error) => self.fail(&error.to_string()),
        }
    }

    fn list_modules(&mut self) -> u8 {
        self.ui.line("Modüller. Hiçbiri siz seçmeden bir şey yapmaz:\n");
        for module in Module::ALL {
            let name = self.ui.paint(Style::Bold, &format!("{:12}", module.id));
            self.ui.line(&format!("{name} {}", module.about));
        }
        self.say("\nAçmak için: foxcenter modul <ad>")
    }

    /// Lists what the module offers and lets the user pick. Every pick is planned and approved by itself.
    fn module(&mut self, catalog: &Catalog, args: &Args, module: Module) -> u8 {
        let system = self.system(args);
        let offers = module.offers(catalog, &system, &self.hardware);
        let title = self.ui.paint(Style::Fox, module.title);
        self.ui.line(&format!("{title}  {}", system.name));
        if offers.is_empty() {
            return self.say("Bu bilgisayar için öneri yok.");
        }
        let mut open = Vec::new();
        for offer in &offers {
            let (id, name, about) = match offer {
                Offer::Item(item) => (item.id.as_str(), item.id.as_str(), item.aciklama.as_str()),
                Offer::Step(step) => (step.id, step.title, step.why),
            };
            let state = self.with_engine(args, |engine| {
                Ok(match offer {
                    Offer::Item(item) => engine.hindrance(item)?.map(Into::into),
                    Offer::Step(step) => match engine.step_state(*step)? {
                        StepState::Ready => None,
                        StepState::Done => Some("Zaten istenen durumda".to_owned()),
                        StepState::NotHere(why) => Some(why.to_string()),
                    },
                })
            });
            let state = match state {
                Ok(state) => state,
                Err(error) => {
                    let error: Error = error;
                    return self.fail(&error.to_string());
                }
            };
            let mark = if state.is_some() {
                "  -".to_owned()
            } else {
                open.push(offer);
                format!("{:3}", open.len())
            };
            let name = self.ui.paint(Style::Bold, name);
            self.ui.line(&format!("{mark}  {name}"));
            self.ui
                .line(&format!("     {}", state.as_deref().unwrap_or(about)));
            if id != name && state.is_none() && matches!(offer, Offer::Step(_)) {
                let id = self.ui.paint(Style::Dim, &format!("     geri alma adı: {id}"));
                self.ui.line(&id);
            }
        }
        self.ui.line("");
        if open.is_empty() {
            return self.say("Yapılacak bir şey yok.");
        }
        let chosen = if args.dry_run && !self.ui.interactive {
            (0..open.len()).collect()
        } else {
            let question =
                "Hangileri? Numaraları virgülle yazın (ör. 1,3), hepsi için \"hepsi\", vazgeçmek için boş:";
            let Some(answer) = self.ui.ask(question) else {
                return DECLINED;
            };
            match choose(&answer, open.len()) {
                Some(chosen) if chosen.is_empty() => return self.declined(),
                Some(chosen) => chosen,
                None => return self.fail(&format!("1 ile {} arasında sayılar yazın, ör. 1,3", open.len())),
            }
        };
        let mut worst = OK;
        for index in chosen {
            self.ui.line("");
            let code = match open[index] {
                Offer::Item(item) => self.change(args, |engine| engine.plan_install(item, None)),
                Offer::Step(step) => self.change(args, |engine| engine.plan_step(*step)),
            };
            // One refusal or failure does not stop the others.
            if code == FAILED || worst == OK {
                worst = code;
            }
        }
        worst
    }

    fn dotfiles_store(&self) -> Dotfiles {
        Dotfiles::new(self.home.clone(), &self.state)
    }

    fn dotfiles(&mut self, args: &Args, repository: Option<String>) -> u8 {
        let repository = match repository {
            Some(repository) => repository,
            None if self.ui.interactive => {
                match self
                    .ui
                    .ask("Dotfiles deposu (https:// adresi veya klasör, vazgeçmek için boş):")
                {
                    Some(text) if !text.is_empty() => text,
                    _ => return self.declined(),
                }
            }
            None => {
                return self
                    .fail("Depoyu yazın: foxcenter modul dotfiles --depo https://github.com/siz/dotfiles");
            }
        };
        match self.copy_dotfiles(args, &repository) {
            Ok(code) => code,
            Err(error) => self.fail(&error.to_string()),
        }
    }

    fn copy_dotfiles(&mut self, args: &Args, repository: &str) -> Result<u8, Error> {
        let store = self.dotfiles_store();
        if store.is_applied()? {
            return Err(Error::Dotfiles(
                "Daha önce aktarılmış dotfiles var. Önce geri alın: foxcenter geri-al dotfiles".into(),
            ));
        }
        let folder = match store.source(repository)? {
            Source::Folder(folder) => folder,
            Source::Clone(cmd) => {
                let shown = self.ui.paint(Style::Bold, &cmd.to_string());
                self.ui.line(&format!("  Komut:   {shown}"));
                self.ui.line("  Etki:    Depo FoxCenter'ın kendi klasörüne indirilir. Ayarlarınıza henüz dokunulmaz.\n");
                if args.dry_run {
                    self.ui
                        .line("Dosya listesi depo indirildikten sonra gösterilir ve ayrıca onay istenir.");
                    self.nothing_changed();
                    return Ok(OK);
                }
                if !self.runner.has("git") {
                    return Err(Error::MissingProgram("git".into()));
                }
                if !self.ui.confirm("İnternetten indirilsin mi?") {
                    return Ok(self.declined());
                }
                store.clear_checkout()?;
                if !self.runner.run(&cmd).unwrap_or(false) {
                    return Err(Error::Dotfiles(
                        "Depo indirilemedi; git iletileri yukarıda.".into(),
                    ));
                }
                store.checkout()
            }
        };
        let scan = store.scan(&folder)?;
        let title = self.ui.paint(Style::Fox, "Aktarma planı");
        self.ui.line(&format!("{title}: {}", self.home.display()));
        for file in &scan.files {
            let what = match file.change {
                Change::New => "yeni",
                Change::Replaces => "değişir, eskisi saklanır",
                Change::Same => "aynı",
            };
            self.ui.line(&format!("  {} ({what})", file.path.display()));
        }
        for (path, why) in &scan.skipped {
            let path = path.display().to_string();
            let line = self
                .ui
                .paint(Style::Dim, &format!("  {} atlanır: {why}", path.escape_debug()));
            self.ui.line(&line);
        }
        if scan.files.iter().all(|file| file.change == Change::Same) {
            self.ui.line(
                "Aktarılacak dosya yok. Depoda ayarlar, ev klasöründeki yollarıyla durmalı (ör. .bashrc).",
            );
            return Ok(OK);
        }
        let label = self.ui.paint(Style::Warn, "Not:");
        self.ui.line(&format!(
            "  {label} Kabuk ve editör ayarları kod çalıştırabilir. Yalnızca güvendiğiniz bir depoyu aktarın.\n"
        ));
        if args.dry_run {
            self.nothing_changed();
            return Ok(OK);
        }
        if !self.ui.confirm("Bu dosyalar ev klasörünüze yazılsın mı?") {
            return Ok(self.declined());
        }
        let count = store.apply(&folder, repository, &scan.files)?;
        let text = self.ui.paint(Style::Good, &format!("{count} dosya aktarıldı."));
        self.ui.line(&text);
        self.ui.line("Geri almak için: foxcenter geri-al dotfiles");
        Ok(OK)
    }

    fn undo_dotfiles(&mut self, args: &Args) -> u8 {
        let store = self.dotfiles_store();
        let files = match store.applied_files() {
            Ok(files) if files.is_empty() => {
                return self.fail(&Error::NotOurs(Module::DOTFILES.into()).to_string());
            }
            Ok(files) => files,
            Err(error) => return self.fail(&error.to_string()),
        };
        self.ui
            .line("Eski haline döner, sonradan değiştirdikleriniz kalır:");
        for file in &files {
            self.ui.line(&format!("  {}", file.display()));
        }
        if args.dry_run {
            self.nothing_changed();
            return OK;
        }
        if !self.ui.confirm("Geri alınsın mı?") {
            return self.declined();
        }
        match store.undo() {
            Ok(edited) => {
                for file in &edited {
                    self.ui.line(&format!(
                        "  {} siz değiştirdiğiniz için bırakıldı",
                        file.display()
                    ));
                }
                if !edited.is_empty() {
                    self.ui
                        .line(&format!("Eski sürümler: {}", store.old_files().display()));
                }
                let text = self.ui.paint(Style::Good, "dotfiles geri alındı.");
                self.say(&text)
            }
            Err(error) => self.fail(&error.to_string()),
        }
    }

    fn mode(args: &Args) -> Mode {
        match (args.dry_run, &args.pretend) {
            (true, Some(_)) => Mode::Simulated,
            (true, None) => Mode::DryRun,
            (false, _) => Mode::Real,
        }
    }

    fn with_engine<T>(&self, args: &Args, work: impl FnOnce(&Engine) -> T) -> T {
        let (distro, home) = (self.system(args), self.home.clone());
        work(&Engine::new(
            self.runner,
            distro,
            self.records(),
            Self::mode(args),
            home,
        ))
    }

    /// Plan, show, ask, do. Installing and undoing differ only in the plan.
    fn change(&mut self, args: &Args, plan: impl FnOnce(&Engine) -> Result<Plan, Error>) -> u8 {
        let result = self.with_engine(args, plan).and_then(|plan| {
            self.show(&plan);
            let approval = if Self::mode(args) == Mode::Real {
                self.approval(&plan)
            } else {
                Approval::default()
            };
            self.with_engine(args, |engine| engine.apply(&plan, approval))
                .map(|outcome| (plan, outcome))
        });
        match result {
            Ok((_, Outcome::NothingChanged)) => {
                self.nothing_changed();
                OK
            }
            Ok((plan, Outcome::Done)) => {
                let what = match (plan.action, plan.method()) {
                    (Action::Install, Some(_)) => "kuruldu",
                    (Action::Install, None) => "yapıldı",
                    (Action::Undo, Some(_)) => "kaldırıldı",
                    (Action::Undo, None) => "geri alındı",
                };
                let text = self.ui.paint(Style::Good, &format!("{} {what}.", plan.id));
                self.ui.line(&text);
                if let Some(program) = &plan.program {
                    self.ui.line(&format!("Çalıştırmak için: {program}"));
                    if plan.method().is_some_and(Method::is_pinned) && !self.runner.has(program) {
                        self.ui.line(
                            "Komut bulunamazsa ~/.cargo/bin veya ~/.local/bin klasörünü PATH'e ekleyin.",
                        );
                    }
                }
                if plan.action == Action::Install {
                    self.ui
                        .line(&format!("Geri almak için: foxcenter geri-al {}", plan.id));
                }
                OK
            }
            Err(Error::NotApproved) => self.declined(),
            Err(error) => self.fail(&error.to_string()),
        }
    }

    fn declined(&mut self) -> u8 {
        self.ui.line(&Error::NotApproved.to_string());
        DECLINED
    }

    fn show(&mut self, plan: &Plan) {
        let title = if plan.action == Action::Install {
            "Kurulum planı"
        } else {
            "Geri alma planı"
        };
        let title = self.ui.paint(Style::Fox, title);
        self.ui.line(&format!("{title}: {}", plan.id));
        for cmd in &plan.cmds {
            let cmd = self.ui.paint(Style::Bold, &cmd.to_string());
            self.ui.line(&format!("  Komut:   {cmd}"));
        }
        self.ui.line(&format!("  Kaynak:  {}", plan.source));
        for effect in &plan.effects {
            self.ui.line(&format!("  Etki:    {effect}"));
        }
        let rights = if plan.needs_root() {
            "yönetici (sudo), ayrıca sorulur"
        } else {
            "normal kullanıcı"
        };
        self.ui.line(&format!("  Yetki:   {rights}"));
        for warning in &plan.warnings {
            let label = self.ui.paint(Style::Warn, "Not:");
            self.ui.line(&format!("  {label}     {warning}"));
        }
        self.ui.line("");
    }

    fn approval(&mut self, plan: &Plan) -> Approval {
        let many = plan.cmds.len() > 1;
        let command = self.ui.confirm(if many {
            "Bu komutlar çalıştırılsın mı?"
        } else {
            "Bu komut çalıştırılsın mı?"
        });
        let root = command
            && plan.needs_root()
            && self
                .ui
                .confirm("Bu adım yönetici yetkisi ister. sudo kullanılsın mı?");
        Approval { command, root }
    }

    fn menu(&mut self, catalog: &Catalog, args: &Args) -> u8 {
        let mut dry_run = args.dry_run;
        loop {
            let title = self.ui.paint(Style::Fox, "FoxCenter");
            let system = self.system(args).name;
            self.ui
                .line(&format!("\n{title} {}  {system}", env!("CARGO_PKG_VERSION")));
            let state = if dry_run { "açık" } else { "kapalı" };
            self.ui
                .line("  1  Mağazayı listele\n  2  Ara\n  3  Dile göre süz\n  4  Öğe kur\n  5  Geri al");
            self.ui.line(&format!(
                "  6  Modüller\n  7  Deneme modu (--dry-run): {state}\n  0  Çıkış"
            ));
            // An empty line, as from a held Enter key, only asks again.
            let choice = loop {
                match self.ui.ask("Seçiminiz:") {
                    None => return OK,
                    Some(choice) if choice.is_empty() => {}
                    Some(choice) => break choice,
                }
            };
            self.ui.line("");
            let question = match choice.as_str() {
                "0" | "q" => return OK,
                "1" => None,
                "2" => Some("Aranacak sözcükler:".to_owned()),
                "3" => {
                    let names = catalog
                        .languages()
                        .iter()
                        .map(|(name, _)| *name)
                        .collect::<Vec<_>>()
                        .join(", ");
                    Some(format!("Diller, virgülle ayırın ({names}):"))
                }
                "4" => Some("Kurulacak öğe:".to_owned()),
                "5" => {
                    self.list_done();
                    Some("Geri alınacak öğe (vazgeçmek için boş bırakın):".to_owned())
                }
                "6" => {
                    self.list_modules();
                    Some("Modül (vazgeçmek için boş bırakın):".to_owned())
                }
                "7" => {
                    // A pretended distribution exists only inside a dry run.
                    if args.pretend.is_some() {
                        self.ui.line("--dagitim ile deneme modu kapatılamaz.");
                    } else {
                        dry_run = !dry_run;
                    }
                    continue;
                }
                _ => {
                    self.ui.line("0 ile 7 arasında bir sayı yazın.");
                    continue;
                }
            };
            let answer = match question {
                None => String::new(),
                Some(question) => match self.ui.ask(&question) {
                    None => return OK,
                    Some(answer) if answer.is_empty() => continue,
                    Some(answer) => answer,
                },
            };
            let command = match choice.as_str() {
                "1" => Command::Store {
                    filter: Filter::default(),
                },
                "2" => Command::Store {
                    filter: Filter {
                        search: answer,
                        ..Filter::default()
                    },
                },
                "3" => Command::Store {
                    filter: Filter {
                        languages: args::split_languages(&answer),
                        ..Filter::default()
                    },
                },
                "4" => Command::Install {
                    id: answer,
                    method: None,
                },
                "5" => Command::Undo { id: Some(answer) },
                _ => Command::Module {
                    id: Some(answer),
                    repository: None,
                },
            };
            self.with_catalog(
                catalog,
                command,
                &Args {
                    dry_run,
                    ..args.clone()
                },
            );
        }
    }
}

/// `1,3` or `hepsi`, as places in the list. `None` for anything that is not in it.
fn choose(answer: &str, count: usize) -> Option<Vec<usize>> {
    if answer.eq_ignore_ascii_case("hepsi") {
        return Some((0..count).collect());
    }
    let mut chosen = Vec::new();
    for word in answer.split([',', ' ']).filter(|word| !word.is_empty()) {
        let index = word
            .parse::<usize>()
            .ok()?
            .checked_sub(1)
            .filter(|index| *index < count)?;
        if !chosen.contains(&index) {
            chosen.push(index);
        }
    }
    Some(chosen)
}
