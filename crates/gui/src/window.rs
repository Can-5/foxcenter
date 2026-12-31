use crate::{
    look::{Look, language_class, theme_folders},
    settings::{ACCENTS, Settings, Theme, gtk_themes},
    sheet::{self, Answer, End, Sheet, for_window},
    work::{Choice, Place, Wish},
};
use adw::prelude::*;
use foxcenter_core::{CATEGORIES, Catalog, Change, Filter, Item, Mode, Module, Record, Source, Step};
use gtk::{gio, glib};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeSet,
    rc::Rc,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    All,
    Category(&'static str),
    Module(Module),
    Done,
}

/// The window's state. Widgets hold it weakly through their signal handlers' `Rc`, for as long as the window lives.
pub struct Window {
    pub window: adw::ApplicationWindow,
    split: adw::NavigationSplitView,
    sidebar: gtk::ListBox,
    pages: Vec<Page>,
    content: adw::NavigationPage,
    search: gtk::SearchEntry,
    languages: gtk::MenuButton,
    body: adw::Bin,
    banner: adw::Banner,
    toasts: adw::ToastOverlay,
    catalog: RefCell<Catalog>,
    chosen: RefCell<BTreeSet<String>>,
    place: RefCell<Place>,
    settings: RefCell<Settings>,
    look: Look,
    /// Counts page changes, so that a slow answer for an old page is dropped.
    turn: Cell<u32>,
}

impl Window {
    pub fn new(app: &adw::Application, mut place: Place, forced_dry_run: bool) -> Rc<Self> {
        let (mut settings, trouble) = Settings::load(&place.settings_file());
        settings.deneme |= forced_dry_run;
        place.mode = if settings.deneme { Mode::DryRun } else { Mode::Real };
        let (catalog, problems) = match place.updates().load() {
            Ok(catalog) => (catalog, None),
            Err(problems) => (
                Catalog::default(),
                Some(format!("Katalog okunamadı: {}", problems[0])),
            ),
        };

        let sidebar = gtk::ListBox::builder()
            .css_classes(["navigation-sidebar"])
            .build();
        let pages = fill_sidebar(&sidebar, &catalog);
        let side_view = adw::ToolbarView::new();
        side_view.add_top_bar(
            &adw::HeaderBar::builder()
                .title_widget(&adw::WindowTitle::new(crate::NAME, &place.distro.name))
                .build(),
        );
        side_view.set_content(Some(&gtk::ScrolledWindow::builder().child(&sidebar).build()));

        let search = gtk::SearchEntry::builder()
            .placeholder_text("Ad, açıklama veya etiket ara")
            .hexpand(true)
            .search_delay(120)
            .build();
        let languages = gtk::MenuButton::builder()
            .label("Dil")
            .tooltip_text("Birincil dile göre süz")
            .always_show_arrow(true)
            .build();
        let header = adw::HeaderBar::builder()
            .title_widget(&adw::Clamp::builder().maximum_size(420).child(&search).build())
            .build();
        header.pack_start(&languages);
        header.pack_end(&main_menu());
        let banner = adw::Banner::builder()
            .title("Deneme modu açık: komutlar gösterilir, hiçbiri çalıştırılmaz")
            .button_label("Denemeyi kapat")
            .revealed(settings.deneme)
            .build();
        let body = adw::Bin::new();
        let toasts = adw::ToastOverlay::new();
        toasts.set_child(Some(&body));
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.add_top_bar(&banner);
        view.set_content(Some(&toasts));
        let content = adw::NavigationPage::new(&view, "Tümü");

        let split = adw::NavigationSplitView::builder()
            .sidebar(&adw::NavigationPage::new(&side_view, crate::NAME))
            .content(&content)
            .min_sidebar_width(220.0)
            .max_sidebar_width(280.0)
            .build();
        let window = adw::ApplicationWindow::builder()
            .application(app)
            .title(crate::NAME)
            .icon_name(crate::ID)
            .default_width(1000)
            .default_height(700)
            .width_request(360)
            .height_request(400)
            .content(&split)
            .build();
        let narrow = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
            adw::BreakpointConditionLengthType::MaxWidth,
            640.0,
            adw::LengthUnit::Sp,
        ));
        narrow.add_setter(&split, "collapsed", Some(&true.to_value()));
        window.add_breakpoint(narrow);

        let look = Look::new(&gtk::prelude::WidgetExt::display(&window));
        look.apply(&settings);
        let this = Rc::new(Self {
            window,
            split,
            sidebar,
            pages,
            content,
            search,
            languages,
            body,
            banner,
            toasts,
            catalog: RefCell::new(catalog),
            chosen: RefCell::default(),
            place: RefCell::new(place),
            settings: RefCell::new(settings),
            look,
            turn: Cell::new(0),
        });
        this.connect();
        this.sidebar.select_row(this.sidebar.row_at_index(0).as_ref());
        for text in trouble.into_iter().chain(problems) {
            this.say(&text);
        }
        this
    }

    fn connect(self: &Rc<Self>) {
        let this = Rc::downgrade(self);
        let with = move |work: fn(&Rc<Self>)| {
            let this = this.clone();
            move || {
                if let Some(this) = this.upgrade() {
                    work(&this);
                }
            }
        };
        let show = with(|this| this.show());
        self.sidebar.connect_row_selected(move |_, _| show());
        let open = with(|this| this.split.set_show_content(true));
        self.sidebar.connect_row_activated(move |_, _| open());
        let searched = with(|this| match this.page() {
            // A search from a module's page means the store.
            Page::Module(_) | Page::Done if !this.search.text().is_empty() => {
                this.sidebar.select_row(this.sidebar.row_at_index(0).as_ref());
            }
            _ => this.show(),
        });
        self.search.connect_search_changed(move |_| searched());
        let clear = with(|this| this.search.set_text(""));
        self.search.connect_stop_search(move |_| clear());
        let real = with(|this| this.set_dry_run(false));
        self.banner.connect_button_clicked(move |_| real());
        let style = with(|this| this.look.apply(&this.settings.borrow()));
        adw::StyleManager::default().connect_dark_notify(move |_| style());
        self.fill_languages();

        let action = |name: &str, keys: &[&str], work: Box<dyn Fn()>| {
            let action = gio::SimpleAction::new(name, None);
            action.connect_activate(move |_, _| work());
            self.window.add_action(&action);
            if let Some(app) = self.window.application() {
                app.set_accels_for_action(&format!("win.{name}"), keys);
            }
        };
        action(
            "ara",
            &["<Ctrl>f"],
            Box::new(with(|this| {
                this.search.grab_focus();
            })),
        );
        action(
            "tercihler",
            &["<Ctrl>comma"],
            Box::new(with(|this| this.preferences())),
        );
        action(
            "guncelle",
            &[],
            Box::new(with(|this| this.spawn(Self::update_catalog))),
        );
        action("hakkinda", &[], Box::new(with(|this| this.about())));
        action(
            "kapat",
            &["<Ctrl>q", "<Ctrl>w"],
            Box::new(with(|this| this.window.close())),
        );
    }

    fn spawn<F: Future<Output = ()> + 'static>(self: &Rc<Self>, work: impl FnOnce(Rc<Self>) -> F + 'static) {
        glib::spawn_future_local(work(self.clone()));
    }

    fn say(&self, text: &str) {
        self.toasts.add_toast(
            adw::Toast::builder()
                .title(glib::markup_escape_text(text))
                .timeout(6)
                .build(),
        );
    }

    fn page(&self) -> Page {
        let index = self
            .sidebar
            .selected_row()
            .and_then(|row| usize::try_from(row.index()).ok());
        index
            .and_then(|index| self.pages.get(index))
            .copied()
            .unwrap_or(Page::All)
    }

    fn show(self: &Rc<Self>) {
        self.turn.set(self.turn.get() + 1);
        let page = self.page();
        let in_store = matches!(page, Page::All | Page::Category(_));
        self.languages.set_sensitive(in_store);
        self.content.set_title(match page {
            Page::All => "Tümü",
            Page::Category(id) => CATEGORIES
                .iter()
                .find(|(category, _)| *category == id)
                .map_or("", |(_, name)| name),
            Page::Module(module) => module.title,
            Page::Done => "Yapılanlar",
        });
        match page {
            Page::All => self.show_store(None),
            Page::Category(id) => self.show_store(Some(id.into())),
            Page::Module(module) if module.id == Module::DOTFILES => self.show_dotfiles(module),
            Page::Module(module) => self.show_module(module),
            Page::Done => self.show_done(),
        }
    }

    fn show_store(self: &Rc<Self>, category: Option<String>) {
        let filter = Filter {
            languages: self.chosen.borrow().iter().cloned().collect(),
            category,
            search: self.search.text().into(),
        };
        let catalog = self.catalog.borrow();
        let items = catalog.find(&filter);
        if items.is_empty() {
            let page = adw::StatusPage::builder()
                .icon_name("system-search-symbolic")
                .title("Uyan öğe yok")
                .description("Daha az sözcükle arayın veya dil süzgecini kaldırın.")
                .build();
            let reset = gtk::Button::builder()
                .label("Süzgeçleri temizle")
                .halign(gtk::Align::Center)
                .build();
            reset.add_css_class("pill");
            let this = Rc::downgrade(self);
            reset.connect_clicked(move |_| {
                if let Some(this) = this.upgrade() {
                    this.chosen.borrow_mut().clear();
                    this.fill_languages();
                    this.search.set_text("");
                    this.show();
                }
            });
            page.set_child(Some(&reset));
            self.body.set_child(Some(&page));
            return;
        }
        let list = boxed_list();
        for item in &items {
            list.append(&self.item_row(item));
        }
        let count = gtk::Label::builder()
            .label(format!("{} öğe", items.len()))
            .xalign(0.0)
            .css_classes(["dim-label"])
            .build();
        self.body
            .set_child(Some(&column(&[count.upcast(), list.upcast()])));
    }

    fn item_row(self: &Rc<Self>, item: &Item) -> adw::ActionRow {
        let distro = self.place.borrow().distro.clone();
        let methods = item
            .methods_on(&distro)
            .map(|method| method.name())
            .collect::<Vec<_>>()
            .join(", ");
        let here = item.supports(&distro);
        let row = adw::ActionRow::builder()
            .title(glib::markup_escape_text(&item.ad))
            .subtitle(glib::markup_escape_text(&format!(
                "{}
{}{}{methods}",
                item.aciklama,
                item.dil,
                if methods.is_empty() { "" } else { ", " }
            )))
            .activatable(here)
            .build();
        let dot = gtk::Box::builder()
            .valign(gtk::Align::Center)
            .tooltip_text(&item.dil)
            .build();
        dot.set_css_classes(&["dil-nokta", &language_class(&item.dil)]);
        row.add_prefix(&dot);
        if here {
            let button = gtk::Button::builder()
                .label("Kur")
                .valign(gtk::Align::Center)
                .build();
            button.update_property(&[gtk::accessible::Property::Label(&format!("{} kur", item.ad))]);
            row.add_suffix(&button);
            row.set_activatable_widget(Some(&button));
            let (this, item) = (Rc::downgrade(self), item.clone());
            button.connect_clicked(move |_| {
                if let Some(this) = this.upgrade() {
                    let wish = Wish::Install {
                        item: Box::new(item.clone()),
                        method: None,
                    };
                    this.spawn(|this| this.carry_out(vec![wish]));
                }
            });
        } else {
            row.add_suffix(&dim("Bu dağıtımda yok"));
        }
        row
    }

    /// One after the other, each with its own approval.
    async fn carry_out(self: Rc<Self>, wishes: Vec<Wish>) {
        let mut changed = false;
        for wish in wishes {
            let place = self.place.borrow().clone();
            changed |= sheet::carry_out(&self.window, &place, wish).await == End::Changed;
        }
        if changed && !matches!(self.page(), Page::All | Page::Category(_)) {
            self.show();
        }
    }

    fn show_module(self: &Rc<Self>, module: Module) {
        self.wait();
        let turn = self.turn.get();
        self.spawn(move |this| async move {
            let (place, catalog) = (this.place.borrow().clone(), this.catalog.borrow().clone());
            let choices = place.choices(module, catalog).await;
            if this.turn.get() != turn {
                return;
            }
            match choices {
                Ok(choices) if choices.is_empty() => this.empty(
                    "object-select-symbolic",
                    "Öneri yok",
                    "Bu bilgisayarın donanımı ve dağıtımı için önerilecek bir şey bulunmadı.",
                ),
                Ok(choices) => this.show_choices(module, choices),
                Err(error) => this.empty("dialog-warning-symbolic", "Bilgi alınamadı", &for_window(&error)),
            }
        });
    }

    fn show_choices(self: &Rc<Self>, module: Module, choices: Vec<Choice>) {
        let list = boxed_list();
        let picked: Rc<RefCell<BTreeSet<usize>>> = Rc::default();
        let go = gtk::Button::builder()
            .label("Seçilenleri incele")
            .halign(gtk::Align::End)
            .sensitive(false)
            .css_classes(["suggested-action", "pill"])
            .build();
        for (index, choice) in choices.iter().enumerate() {
            let row = adw::ActionRow::builder()
                .title(glib::markup_escape_text(choice.wish.title()))
                .subtitle(glib::markup_escape_text(&choice.about))
                .sensitive(choice.closed.is_none())
                .build();
            let check = gtk::CheckButton::builder().valign(gtk::Align::Center).build();
            check.update_property(&[gtk::accessible::Property::Label(choice.wish.title())]);
            row.add_prefix(&check);
            row.set_activatable_widget(Some(&check));
            if let Some(why) = &choice.closed {
                row.add_suffix(&dim(why));
            }
            let (picked, go) = (picked.clone(), go.clone());
            check.connect_toggled(move |check| {
                let mut picked = picked.borrow_mut();
                if check.is_active() {
                    picked.insert(index)
                } else {
                    picked.remove(&index)
                };
                go.set_sensitive(!picked.is_empty());
            });
            list.append(&row);
        }
        let this = Rc::downgrade(self);
        go.connect_clicked(move |_| {
            if let Some(this) = this.upgrade() {
                let wishes = picked
                    .borrow()
                    .iter()
                    .map(|&index| choices[index].wish.clone())
                    .collect();
                this.spawn(|this| this.carry_out(wishes));
            }
        });
        let about = format!(
            "{}. Seçtiklerinizin her biri için komut ayrıca gösterilir ve onay istenir.",
            module.about
        );
        self.body.set_child(Some(&column(&[
            text(&about).upcast(),
            list.upcast(),
            go.upcast(),
        ])));
    }

    fn show_dotfiles(self: &Rc<Self>, module: Module) {
        let list = boxed_list();
        let entry = adw::EntryRow::builder()
            .title("https:// adresi veya klasör")
            .show_apply_button(false)
            .build();
        list.append(&entry);
        let go = gtk::Button::builder()
            .label("Depoyu incele")
            .halign(gtk::Align::End)
            .sensitive(false)
            .css_classes(["suggested-action", "pill"])
            .build();
        entry.connect_changed({
            let go = go.clone();
            move |entry| go.set_sensitive(!entry.text().trim().is_empty())
        });
        entry.connect_entry_activated({
            let go = go.clone();
            move |_| go.emit_clicked()
        });
        let this = Rc::downgrade(self);
        go.connect_clicked(move |_| {
            if let Some(this) = this.upgrade() {
                let repository = entry.text().trim().to_owned();
                this.spawn(|this| this.copy_dotfiles(repository));
            }
        });
        let about = format!(
            "{}. Depodaki dosyalar ev klasöründeki yollarıyla durmalı, örneğin .bashrc veya .config/nvim/init.lua. \
             Değişen dosyaların eskisi saklanır.",
            module.about
        );
        self.body.set_child(Some(&column(&[
            text(&about).upcast(),
            list.upcast(),
            go.upcast(),
        ])));
    }

    async fn copy_dotfiles(self: Rc<Self>, repository: String) {
        let place = self.place.borrow().clone();
        let (store, dry) = (place.dotfiles(), place.mode != Mode::Real);
        let sheet = Sheet::open(&self.window, "Dotfiles", &repository);
        let result = async {
            if store.is_applied()? {
                return Err(foxcenter_core::Error::Dotfiles(
                    "Daha önce aktarılmış dotfiles var. Önce Yapılanlar sayfasından geri alın.".into(),
                ));
            }
            let folder = match store.source(&repository)? {
                Source::Folder(folder) => folder,
                Source::Clone(cmd) => {
                    let page = adw::PreferencesPage::new();
                    page.add(&sheet::lines("Çalışacak komut", [cmd.to_string()], "komut"));
                    page.add(&sheet::lines(
                        "Ne değişir",
                        ["Depo FoxCenter'ın kendi klasörüne iner. Ayarlarınıza henüz dokunulmaz.".into()],
                        "body",
                    ));
                    let yes = if dry { "Denemeyi bitir" } else { "İndir" };
                    if !matches!(sheet.ask(&page, yes, None).await, Answer::Yes) || dry {
                        return Ok(None);
                    }
                    store.clear_checkout()?;
                    place.fetch(vec![cmd], sheet.log()).await?;
                    store.checkout()
                }
            };
            sheet.busy("Dosyalar karşılaştırılıyor");
            let scan = place.scan(folder.clone()).await?;
            if scan.files.iter().all(|file| file.change == Change::Same) {
                return Err(foxcenter_core::Error::Dotfiles(
                    "Aktarılacak dosya yok. Depoda ayarlar, ev klasöründeki yollarıyla durmalı.".into(),
                ));
            }
            let files = scan.files.iter().map(|file| {
                let what = match file.change {
                    Change::New => "yeni",
                    Change::Replaces => "değişir, eskisi saklanır",
                    Change::Same => "aynı",
                };
                format!("{} ({what})", file.path.display())
            });
            let page = adw::PreferencesPage::new();
            page.add(&sheet::lines("Yazılacak dosyalar", files, "body"));
            if !scan.skipped.is_empty() {
                let skipped = scan
                    .skipped
                    .iter()
                    .map(|(path, why)| format!("{}: {why}", path.display()));
                page.add(&sheet::lines("Atlananlar", skipped, "body"));
            }
            page.add(&sheet::lines(
                "Bilmeniz gerekenler",
                [
                    "Kabuk ve editör ayarları kod çalıştırabilir. Yalnızca güvendiğiniz bir depoyu aktarın."
                        .into(),
                ],
                "body",
            ));
            let yes = if dry { "Denemeyi bitir" } else { "Dosyaları yaz" };
            if !matches!(sheet.ask(&page, yes, None).await, Answer::Yes) || dry {
                return Ok(None);
            }
            store.apply(&folder, &repository, &scan.files).map(Some)
        }
        .await;
        match result {
            Ok(Some(count)) => {
                let text = "Yapılanlar sayfasından geri alabilirsiniz.";
                sheet
                    .result(true, &format!("{count} dosya aktarıldı"), text, false)
                    .await;
            }
            Ok(None) => sheet.close(),
            Err(error) => {
                sheet
                    .result(false, "Aktarılmadı", &for_window(&error), true)
                    .await
            }
        }
    }

    fn show_done(self: &Rc<Self>) {
        let place = self.place.borrow().clone();
        let (all, dotfiles) = match (place.records().load(), place.dotfiles().applied_files()) {
            (Ok(all), Ok(dotfiles)) => (all, dotfiles),
            (Err(error), _) | (_, Err(error)) => {
                return self.empty("dialog-warning-symbolic", "Kayıt okunamadı", &for_window(&error));
            }
        };
        if all.is_empty() && dotfiles.is_empty() {
            return self.empty(
                "view-list-symbolic",
                "Henüz bir şey yapılmadı",
                "Bu mağazadan kurduklarınız burada listelenir ve buradan geri alınır.",
            );
        }
        let list = boxed_list();
        for (id, record) in all {
            let (title, how) = match &record {
                Record::Package { yontem, .. } => (id.clone(), format!("{yontem} ile kuruldu")),
                Record::Step { adim } => (
                    Step::find(adim).map_or(id.clone(), |step| step.title.into()),
                    "Sistem ayarı".into(),
                ),
            };
            self.done_row(&list, &title, &how, move |this| {
                this.carry_out(vec![Wish::Undo(id)])
            });
        }
        if !dotfiles.is_empty() {
            let how = format!("{} dosya", dotfiles.len());
            self.done_row(&list, "Dotfiles", &how, Self::undo_dotfiles);
        }
        self.body.set_child(Some(&column(&[
            text("Yalnızca FoxCenter'ın yaptıkları. Başka yolla kurduklarınıza dokunulmaz.").upcast(),
            list.upcast(),
        ])));
    }

    fn done_row<F: Future<Output = ()> + 'static>(
        self: &Rc<Self>,
        list: &gtk::ListBox,
        title: &str,
        how: &str,
        undo: impl FnOnce(Rc<Self>) -> F + Clone + 'static,
    ) {
        let row = adw::ActionRow::builder()
            .title(glib::markup_escape_text(title))
            .subtitle(glib::markup_escape_text(how))
            .build();
        let button = gtk::Button::builder()
            .label("Geri al")
            .valign(gtk::Align::Center)
            .build();
        button.update_property(&[gtk::accessible::Property::Label(&format!("{title} geri al"))]);
        let this = Rc::downgrade(self);
        button.connect_clicked(move |_| {
            if let Some(this) = this.upgrade() {
                this.spawn(undo.clone());
            }
        });
        row.add_suffix(&button);
        row.set_activatable_widget(Some(&button));
        list.append(&row);
    }

    async fn undo_dotfiles(self: Rc<Self>) {
        let place = self.place.borrow().clone();
        let store = place.dotfiles();
        let sheet = Sheet::open(&self.window, "Dotfiles", "Geri alma planı");
        let files = store.applied_files().unwrap_or_default();
        let page = adw::PreferencesPage::new();
        let files = files.iter().map(|file| file.display().to_string());
        page.add(&sheet::lines("Eski haline döner", files, "body"));
        page.add(&sheet::lines(
            "Bilmeniz gerekenler",
            ["Aktarmadan sonra elle değiştirdiğiniz dosyalar olduğu gibi kalır.".into()],
            "body",
        ));
        let dry = place.mode != Mode::Real;
        let yes = if dry { "Denemeyi bitir" } else { "Geri al" };
        if !matches!(sheet.ask(&page, yes, None).await, Answer::Yes) || dry {
            return sheet.close();
        }
        match store.undo() {
            Ok(edited) if edited.is_empty() => sheet.result(true, "Geri alındı", "", false).await,
            Ok(edited) => {
                let names = edited
                    .iter()
                    .map(|file| file.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                let text = format!(
                    "Sizin değiştirdiğiniz dosyalar kaldı: {names}. Eski sürümleri: {}",
                    store.old_files().display()
                );
                sheet.result(true, "Geri alındı", &text, false).await;
            }
            Err(error) => {
                sheet
                    .result(false, "Geri alınamadı", &for_window(&error), false)
                    .await
            }
        }
        self.show();
    }

    async fn update_catalog(self: Rc<Self>) {
        let place = self.place.borrow().clone();
        let updates = place.updates();
        let sheet = Sheet::open(
            &self.window,
            "Kataloğu güncelle",
            &format!("Sürüm {}", updates.current_version()),
        );
        let page = adw::PreferencesPage::new();
        let cmds = updates.commands();
        page.add(&sheet::lines(
            "Çalışacak komutlar, sırayla",
            cmds.iter().map(ToString::to_string),
            "komut",
        ));
        page.add(&sheet::lines(
            "Ne değişir",
            ["İmza geçerliyse mağaza yeni listeyi kullanır. Hiçbir şey kurulmaz.".into()],
            "body",
        ));
        let dry = place.mode != Mode::Real;
        let yes = if dry { "Denemeyi bitir" } else { "İndir" };
        if !matches!(sheet.ask(&page, yes, None).await, Answer::Yes) || dry {
            return sheet.close();
        }
        match place
            .fetch(cmds, sheet.log())
            .await
            .and_then(|()| updates.accept())
        {
            Ok((number, count)) => {
                if let Ok(catalog) = updates.load() {
                    self.catalog.replace(catalog);
                    self.fill_languages();
                    self.show();
                }
                sheet
                    .result(
                        true,
                        "Katalog güncellendi",
                        &format!("Sürüm {number}, {count} öğe"),
                        false,
                    )
                    .await;
            }
            Err(error) => {
                sheet
                    .result(false, "Güncellenmedi", &for_window(&error), true)
                    .await
            }
        }
    }

    fn fill_languages(self: &Rc<Self>) {
        let list = gtk::Box::new(gtk::Orientation::Vertical, 2);
        for (name, count) in self.catalog.borrow().languages() {
            let check = gtk::CheckButton::with_label(&format!("{name} ({count})"));
            check.set_active(self.chosen.borrow().contains(name));
            let (this, name) = (Rc::downgrade(self), name.to_owned());
            check.connect_toggled(move |check| {
                let Some(this) = this.upgrade() else { return };
                if check.is_active() {
                    this.chosen.borrow_mut().insert(name.clone());
                } else {
                    this.chosen.borrow_mut().remove(&name);
                }
                this.name_languages();
                this.show();
            });
            list.append(&check);
        }
        let hint = gtk::Label::builder()
            .label("Süzgeç birincil dile bakar.\nProjede başka diller de olabilir.")
            .xalign(0.0)
            .margin_top(6)
            .css_classes(["dim-label", "caption"])
            .build();
        list.append(&hint);
        let scroller = gtk::ScrolledWindow::builder()
            .child(&list)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .max_content_height(420)
            .build();
        self.languages
            .set_popover(Some(&gtk::Popover::builder().child(&scroller).build()));
        self.name_languages();
    }

    fn name_languages(&self) {
        let chosen = self.chosen.borrow();
        self.languages.set_label(&match chosen.len() {
            0 => "Dil".into(),
            1 | 2 => chosen.iter().cloned().collect::<Vec<_>>().join(", "),
            count => format!("{count} dil"),
        });
    }

    fn change_settings(&self, change: impl FnOnce(&mut Settings)) {
        change(&mut self.settings.borrow_mut());
        let settings = self.settings.borrow();
        self.look.apply(&settings);
        if let Err(error) = settings.save(&self.place.borrow().settings_file()) {
            self.say(&format!("Ayar kaydedilemedi: {error}"));
        }
    }

    fn set_dry_run(&self, on: bool) {
        self.place.borrow_mut().mode = if on { Mode::DryRun } else { Mode::Real };
        self.banner.set_revealed(on);
        self.change_settings(|settings| settings.deneme = on);
    }

    fn preferences(self: &Rc<Self>) {
        let settings = self.settings.borrow().clone();
        let position = |index: Option<usize>| index.and_then(|index| u32::try_from(index).ok()).unwrap_or(0);
        let combo = |title: &str, about: &str, names: &[&str], selected: u32| {
            adw::ComboRow::builder()
                .title(title)
                .subtitle(about)
                .model(&gtk::StringList::new(names))
                .selected(selected)
                .build()
        };
        let theme = combo(
            "Tema",
            "Yalnızca bu pencereyi değiştirir",
            &Theme::ALL.map(|(_, name)| name),
            position(Theme::ALL.iter().position(|(theme, _)| *theme == settings.tema)),
        );
        let installed: Vec<String> = gtk_themes(&theme_folders())
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        let names: Vec<&str> = installed.iter().map(String::as_str).collect();
        let about = if installed.is_empty() {
            "GTK 4 destekleyen kurulu tema bulunamadı"
        } else {
            ""
        };
        let selected = position(installed.iter().position(|name| *name == settings.gtk_temasi));
        let gtk_theme = combo("GTK teması", about, &names, selected);
        gtk_theme.set_sensitive(settings.tema == Theme::Gtk && !installed.is_empty());
        let accent = combo(
            "Vurgu rengi",
            "",
            &ACCENTS.each_ref().map(|accent| accent.name),
            position(ACCENTS.iter().position(|accent| accent.id == settings.vurgu)),
        );
        let dry = adw::SwitchRow::builder()
            .title("Deneme modu")
            .subtitle("Komutları gösterir, hiçbirini çalıştırmaz")
            .active(settings.deneme)
            .build();

        let first = installed.first().cloned().unwrap_or_default();
        theme.connect_selected_notify({
            let (this, gtk_theme) = (self.clone(), gtk_theme.clone());
            move |row| {
                let tema = Theme::ALL
                    .get(row.selected() as usize)
                    .map_or(Theme::Sistem, |(theme, _)| *theme);
                gtk_theme.set_sensitive(tema == Theme::Gtk && !first.is_empty());
                this.change_settings(|settings| {
                    settings.tema = tema;
                    if tema == Theme::Gtk && settings.gtk_temasi.is_empty() {
                        settings.gtk_temasi.clone_from(&first);
                    }
                });
            }
        });
        gtk_theme.connect_selected_notify({
            let this = self.clone();
            move |row| {
                if let Some(name) = installed.get(row.selected() as usize) {
                    this.change_settings(|settings| settings.gtk_temasi.clone_from(name));
                }
            }
        });
        accent.connect_selected_notify({
            let this = self.clone();
            move |row| {
                if let Some(accent) = ACCENTS.get(row.selected() as usize) {
                    this.change_settings(|settings| settings.vurgu = accent.id.into());
                }
            }
        });
        dry.connect_active_notify({
            let this = self.clone();
            move |row| this.set_dry_run(row.is_active())
        });

        let view = adw::PreferencesGroup::builder().title("Görünüm").build();
        view.add(&theme);
        view.add(&gtk_theme);
        view.add(&accent);
        let safety = adw::PreferencesGroup::builder().title("Güvenlik").build();
        safety.add(&dry);
        let page = adw::PreferencesPage::new();
        page.add(&view);
        page.add(&safety);
        let dialog = adw::PreferencesDialog::builder()
            .title("Tercihler")
            .content_height(460)
            .build();
        dialog.add(&page);
        dialog.present(Some(&self.window));
    }

    fn about(&self) {
        adw::AboutDialog::builder()
            .application_name(crate::NAME)
            .application_icon(crate::ID)
            .version(env!("CARGO_PKG_VERSION"))
            .comments("Linux için uygulama mağazası. Her komutu önce gösterir, onayınızı ister ve yaptığını geri alır.")
            .developer_name("Can-5")
            .website("https://can-5.github.io/foxcenter/")
            .issue_url("https://github.com/Can-5/foxcenter/issues")
            .license_type(gtk::License::Gpl30)
            .build()
            .present(Some(&self.window));
    }

    fn wait(&self) {
        let spinner = gtk::Spinner::builder()
            .spinning(true)
            .width_request(32)
            .height_request(32)
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Center)
            .build();
        self.body.set_child(Some(&spinner));
    }

    fn empty(&self, icon: &str, title: &str, text: &str) {
        let page = adw::StatusPage::builder()
            .icon_name(icon)
            .title(title)
            .description(glib::markup_escape_text(text))
            .build();
        self.body.set_child(Some(&page));
    }

    /// For tests: goes to the page at `index` and tells what is on it.
    #[cfg(test)]
    pub fn visit(self: &Rc<Self>, index: i32, search: &str, languages: &[&str]) -> String {
        *self.chosen.borrow_mut() = languages.iter().map(|&name| name.into()).collect();
        self.search.set_text(search);
        self.sidebar.select_row(self.sidebar.row_at_index(index).as_ref());
        self.show();
        fn words(widget: &gtk::Widget, all: &mut String) {
            if let Some(label) = widget.downcast_ref::<gtk::Label>() {
                all.push_str(&label.text());
                all.push('\n');
            }
            let mut child = widget.first_child();
            while let Some(widget) = child {
                words(&widget, all);
                child = widget.next_sibling();
            }
        }
        let mut all = String::new();
        words(self.body.upcast_ref(), &mut all);
        all
    }

    #[cfg(test)]
    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    #[cfg(test)]
    pub fn try_settings(&self, settings: Settings) {
        self.change_settings(|old| *old = settings);
    }
}

fn fill_sidebar(sidebar: &gtk::ListBox, catalog: &Catalog) -> Vec<Page> {
    let mut pages = vec![(
        Page::All,
        "Tümü".to_owned(),
        "view-grid-symbolic",
        catalog.items().len(),
    )];
    for (id, name) in CATEGORIES {
        let icon = match id {
            "gelistirici-araclari" => "utilities-terminal-symbolic",
            "yapay-zeka-araclari" => "starred-symbolic",
            "mcp-sunuculari" => "network-server-symbolic",
            "uygulamalar" => "view-app-grid-symbolic",
            "eklentiler" => "application-x-addon-symbolic",
            _ => "drive-harddisk-symbolic",
        };
        let count = catalog.items().iter().filter(|item| item.kategori == id).count();
        pages.push((Page::Category(id), name.into(), icon, count));
    }
    let store = pages.len();
    // The applications module is the category of the same name.
    for module in Module::ALL
        .into_iter()
        .filter(|module| module.id != "uygulamalar")
    {
        let icon = match module.id {
            "gizlilik" => "security-high-symbolic",
            "gelistirici" => "applications-engineering-symbolic",
            "suruculer" => "computer-symbolic",
            _ => "document-properties-symbolic",
        };
        pages.push((Page::Module(module), module.title.into(), icon, 0));
    }
    pages.push((Page::Done, "Yapılanlar".into(), "edit-undo-symbolic", 0));
    for (_, name, icon, count) in &pages {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        row.append(&gtk::Image::from_icon_name(icon));
        row.append(
            &gtk::Label::builder()
                .label(name)
                .xalign(0.0)
                .hexpand(true)
                .build(),
        );
        if *count > 0 {
            row.append(&dim(&count.to_string()));
        }
        sidebar.append(&row);
    }
    let heading = move |row: &gtk::ListBoxRow| {
        let index = usize::try_from(row.index()).unwrap_or(0);
        [(0, "Mağaza"), (store, "Bu bilgisayar")]
            .into_iter()
            .find(|(at, _)| *at == index)
            .map(|(_, name)| name)
    };
    sidebar.set_header_func(move |row, _| {
        let label = heading(row).map(|name| {
            gtk::Label::builder()
                .label(name)
                .xalign(0.0)
                .margin_top(12)
                .margin_bottom(6)
                .margin_start(12)
                .css_classes(["heading", "dim-label"])
                .build()
        });
        row.set_header(label.as_ref());
    });
    pages.into_iter().map(|(page, ..)| page).collect()
}

fn main_menu() -> gtk::MenuButton {
    let menu = gio::Menu::new();
    menu.append(Some("Kataloğu güncelle"), Some("win.guncelle"));
    menu.append(Some("Tercihler"), Some("win.tercihler"));
    menu.append(Some(&format!("{} hakkında", crate::NAME)), Some("win.hakkinda"));
    gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .tooltip_text("Ana menü")
        .menu_model(&menu)
        .primary(true)
        .build()
}

fn boxed_list() -> gtk::ListBox {
    gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build()
}

fn dim(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .css_classes(["dim-label"])
        .build()
}

fn text(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .wrap(true)
        .xalign(0.0)
        .css_classes(["dim-label"])
        .build()
}

/// A page's content: one readable column that scrolls.
fn column(parts: &[gtk::Widget]) -> gtk::ScrolledWindow {
    let column = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .margin_top(18)
        .margin_bottom(24)
        .margin_start(12)
        .margin_end(12)
        .build();
    for part in parts {
        column.append(part);
    }
    let clamp = adw::Clamp::builder().maximum_size(760).child(&column).build();
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&clamp)
        .build()
}
