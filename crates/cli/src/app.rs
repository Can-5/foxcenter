use crate::{
    args::{self, Args, Command},
    ui::{Style, Ui},
};
use foxcenter_core::{
    Action, Approval, Catalog, CatalogProblem, Distro, Engine, Error, Item, Method, Mode, Outcome, Plan,
    Records, Runner,
};
use std::path::Path;

pub const OK: u8 = 0;
pub const FAILED: u8 = 1;
pub const WRONG_USE: u8 = 2;
pub const DECLINED: u8 = 3;

const HELP: &str = "\
FoxCenter, Linux için uygulama mağazası.

Kullanım: foxcenter [komut] [seçenekler]

Komutlar:
  mağaza [--dil rust,go]            Öğeleri listeler, birincil dile göre süzer
  kur <öğe> [--kaynak apt|cargo]    Öğeyi kurar; önce komutu gösterir ve onay ister
  geri-al [öğe]                     FoxCenter'ın kurduğunu kaldırır; öğe yoksa listeler
  doğrula [klasör]                  Katalog dosyalarını denetler
  (komut yok)                       Menüyü açar

Seçenekler:
  --dry-run                         Ne olacağını gösterir, hiçbir şeyi değiştirmez
  --dagitim debian|ubuntu           --dry-run ile: o dağıtımdaymış gibi dener
  -h, --yardım                      Bu metin
  -V, --sürüm                       Sürüm

Renkleri kapatmak için NO_COLOR ortam değişkenini ayarlayın.
Çıkış kodları: 0 tamam, 1 hata, 2 yanlış kullanım, 3 onay verilmedi.";

pub struct App<'a> {
    pub ui: Ui<'a>,
    pub runner: &'a dyn Runner,
    pub distro: Distro,
    pub records: Records,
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
            Command::Menu if !self.ui.interactive => self.say(HELP),
            command => match Catalog::built_in() {
                Ok(catalog) => self.with_catalog(&catalog, command, &args),
                Err(problems) => self.show_problems(&problems),
            },
        }
    }

    fn with_catalog(&mut self, catalog: &Catalog, command: Command, args: &Args) -> u8 {
        match command {
            Command::Store { languages } => {
                let code = self.store(catalog, &languages);
                if args.dry_run {
                    self.nothing_changed();
                }
                code
            }
            Command::Install { id, method } => {
                self.change(args, |engine| engine.plan_install(catalog.get(&id)?, method))
            }
            Command::Undo { id: None } => self.list_installed(),
            Command::Undo { id: Some(id) } => {
                let id = id.to_lowercase();
                self.change(args, |engine| engine.plan_undo(&id, catalog.get(&id).ok()))
            }
            _ => self.menu(catalog, args),
        }
    }

    fn say(&mut self, text: &str) -> u8 {
        self.ui.line(text);
        OK
    }

    fn nothing_changed(&mut self) {
        let text = self
            .ui
            .paint(Style::Good, "Deneme (--dry-run): hiçbir şey değiştirilmedi.");
        self.ui.line(&text);
    }

    fn store(&mut self, catalog: &Catalog, languages: &[String]) -> u8 {
        let known = catalog.languages();
        let known = known
            .iter()
            .map(|(name, count)| format!("{name} ({count})"))
            .collect::<Vec<_>>()
            .join(", ");
        let items = catalog.in_languages(languages);
        if items.is_empty() {
            let wanted = languages.join(", ");
            self.ui.error(&format!(
                "Birincil dili \"{}\" olan öğe yok.\nKatalogdaki diller: {known}",
                wanted.escape_debug()
            ));
            return FAILED;
        }
        let title = self.ui.paint(Style::Fox, "FoxCenter Mağaza");
        self.ui
            .line(&format!("{title}  Geliştirici araçları, {} öğe", items.len()));
        if languages.is_empty() {
            self.ui.line(&format!("Diller: {known}"));
        } else {
            self.ui
                .line("Süzgeç birincil dile bakar: projede başka diller de olabilir.");
        }
        self.ui.line("");
        let width = items
            .iter()
            .map(|item| item.id.chars().count())
            .max()
            .unwrap_or(0);
        for item in items {
            self.item(item, width);
        }
        self.ui.line("Kurmak için: foxcenter kur <öğe>");
        OK
    }

    fn item(&mut self, item: &Item, width: usize) {
        let name = self.ui.paint(Style::Bold, &format!("{:width$}", item.id));
        self.ui.line(&format!("{name}  {}", item.aciklama));
        let methods = item
            .methods()
            .map(|method| method.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let facts = format!(
            "birincil dil: {}, kaynak: {methods}, lisans: {}",
            item.dil, item.lisans
        );
        let facts = self.ui.paint(Style::Dim, &facts);
        self.ui.line(&format!("{:width$}  {facts}", ""));
    }

    fn list_installed(&mut self) -> u8 {
        match self.records.load() {
            Err(error) => {
                self.ui.error(&error.to_string());
                return FAILED;
            }
            Ok(all) if all.is_empty() => self.ui.line("FoxCenter ile kurulmuş bir şey yok."),
            Ok(all) => {
                self.ui.line("FoxCenter ile kurulanlar:");
                for (id, record) in all {
                    self.ui
                        .line(&format!("  {} ({})", id.escape_debug(), record.yontem));
                }
                self.ui.line("Kaldırmak için: foxcenter geri-al <öğe>");
            }
        }
        OK
    }

    fn check(&mut self, folder: Option<&str>) -> u8 {
        let catalog = folder.map_or_else(Catalog::built_in, |folder| {
            Catalog::from_folder(Path::new(folder))
        });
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
        self.ui
            .error(&format!("Katalogda {} dosya hatalı:\n{list}", problems.len()));
        FAILED
    }

    /// Plan, show, ask, do. Installing and undoing differ only in the plan.
    fn change(&mut self, args: &Args, plan: impl FnOnce(&Engine) -> Result<Plan, Error>) -> u8 {
        let mode = match (args.dry_run, &args.pretend) {
            (true, Some(_)) => Mode::Simulated,
            (true, None) => Mode::DryRun,
            (false, _) => Mode::Real,
        };
        let distro = args.pretend.clone().unwrap_or_else(|| self.distro.clone());
        let engine = Engine::new(self.runner, distro, self.records.clone(), mode);
        let result = plan(&engine).and_then(|plan| {
            self.show(&plan);
            let approval = if mode == Mode::Real {
                self.approval(&plan)
            } else {
                Approval::default()
            };
            engine.apply(&plan, approval).map(|outcome| (plan, outcome))
        });
        match result {
            Ok((_, Outcome::NothingChanged)) => {
                self.nothing_changed();
                OK
            }
            Ok((plan, Outcome::Done)) => {
                let what = if plan.action == Action::Install {
                    "kuruldu"
                } else {
                    "kaldırıldı"
                };
                let text = self.ui.paint(Style::Good, &format!("{} {what}.", plan.id));
                self.ui.line(&text);
                if let Some(program) = plan.program {
                    self.ui.line(&format!("Çalıştırmak için: {program}"));
                    if plan.method == Method::Cargo && !self.runner.has(&program) {
                        self.ui
                            .line("Komut bulunamazsa ~/.cargo/bin klasörünü PATH'e ekleyin.");
                    }
                    self.ui
                        .line(&format!("Geri almak için: foxcenter geri-al {}", plan.id));
                }
                OK
            }
            Err(Error::NotApproved) => {
                self.ui.line(&Error::NotApproved.to_string());
                DECLINED
            }
            Err(error) => {
                self.ui.error(&error.to_string());
                FAILED
            }
        }
    }

    fn show(&mut self, plan: &Plan) {
        let title = if plan.action == Action::Install {
            "Kurulum planı"
        } else {
            "Geri alma planı"
        };
        let title = self.ui.paint(Style::Fox, title);
        self.ui.line(&format!("{title}: {}", plan.id));
        let cmd = self.ui.paint(Style::Bold, &plan.cmd.to_string());
        self.ui.line(&format!("  Komut:   {cmd}"));
        self.ui.line(&format!("  Kaynak:  {}", plan.source));
        for effect in &plan.effects {
            self.ui.line(&format!("  Etki:    {effect}"));
        }
        let rights = if plan.needs_sudo() {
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
        let command = self.ui.confirm("Bu komut çalıştırılsın mı?");
        let sudo = command
            && plan.needs_sudo()
            && self
                .ui
                .confirm("Bu adım yönetici yetkisi ister. sudo kullanılsın mı?");
        Approval { command, sudo }
    }

    fn menu(&mut self, catalog: &Catalog, args: &Args) -> u8 {
        let mut dry_run = args.dry_run;
        loop {
            let title = self.ui.paint(Style::Fox, "FoxCenter");
            let system = args.pretend.as_ref().unwrap_or(&self.distro).name.clone();
            self.ui
                .line(&format!("\n{title} {}  {system}", env!("CARGO_PKG_VERSION")));
            let state = if dry_run { "açık" } else { "kapalı" };
            self.ui
                .line("  1  Mağazayı listele\n  2  Dile göre süz\n  3  Öğe kur\n  4  Geri al");
            self.ui
                .line(&format!("  5  Deneme modu (--dry-run): {state}\n  0  Çıkış"));
            // An empty line, as from a held Enter key, only asks again.
            let choice = loop {
                match self.ui.ask("Seçiminiz:") {
                    None => return OK,
                    Some(choice) if choice.is_empty() => {}
                    Some(choice) => break choice,
                }
            };
            self.ui.line("");
            let command = match choice.as_str() {
                "1" => Command::Store { languages: vec![] },
                "2" => {
                    let names = catalog
                        .languages()
                        .iter()
                        .map(|(name, _)| *name)
                        .collect::<Vec<_>>()
                        .join(", ");
                    let Some(text) = self.ui.ask(&format!("Diller, virgülle ayırın ({names}):")) else {
                        return OK;
                    };
                    Command::Store {
                        languages: args::split_languages(&text),
                    }
                }
                "3" => match self.ui.ask("Kurulacak öğe:") {
                    None => return OK,
                    Some(id) if id.is_empty() => continue,
                    Some(id) => Command::Install { id, method: None },
                },
                "4" => {
                    self.list_installed();
                    match self.ui.ask("Kaldırılacak öğe (vazgeçmek için boş bırakın):") {
                        None => return OK,
                        Some(id) if id.is_empty() => continue,
                        id => Command::Undo { id },
                    }
                }
                "5" => {
                    // A pretended distribution exists only inside a dry run.
                    if args.pretend.is_some() {
                        self.ui.line("--dagitim ile deneme modu kapatılamaz.");
                    } else {
                        dry_run = !dry_run;
                    }
                    continue;
                }
                "0" | "q" => return OK,
                _ => {
                    self.ui.line("0 ile 5 arasında bir sayı yazın.");
                    continue;
                }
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
