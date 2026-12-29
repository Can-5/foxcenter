//! The dialog that every change goes through: plan, approval, output, result.
use crate::work::{Place, Wish};
use adw::prelude::*;
use foxcenter_core::{Action, Approval, Error, Item, Method, Mode, Outcome, Plan};
use gtk::glib;
use std::{cell::RefCell, rc::Rc};

pub enum Answer {
    Yes,
    No,
    Method(Method),
}

pub struct Sheet {
    dialog: adw::Dialog,
    /// What the commands wrote.
    output: Rc<RefCell<String>>,
    body: adw::Bin,
    bar: gtk::Box,
    title: adw::WindowTitle,
}

/// How a flow ended, as the list behind it needs to know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Changed,
    Unchanged,
}

impl Sheet {
    pub fn open(parent: &impl IsA<gtk::Widget>, title: &str, subtitle: &str) -> Self {
        let title = adw::WindowTitle::new(title, subtitle);
        let body = adw::Bin::new();
        let bar = gtk::Box::builder()
            .spacing(6)
            .visible(false)
            .css_classes(["toolbar"])
            .build();
        let view = adw::ToolbarView::new();
        view.add_top_bar(&adw::HeaderBar::builder().title_widget(&title).build());
        view.set_content(Some(&body));
        view.add_bottom_bar(&bar);
        let dialog = adw::Dialog::builder()
            .title(title.title())
            .child(&view)
            .content_width(620)
            .content_height(560)
            .build();
        dialog.present(Some(parent));
        Self {
            dialog,
            output: Rc::default(),
            body,
            bar,
            title,
        }
    }

    pub fn close(&self) {
        self.dialog.force_close();
    }

    pub fn busy(&self, text: &str) {
        self.bar.set_visible(false);
        let spinner = gtk::Spinner::builder()
            .spinning(true)
            .width_request(32)
            .height_request(32)
            .build();
        let page = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(12)
            .valign(gtk::Align::Center)
            .build();
        page.append(&spinner);
        page.append(&gtk::Label::new(Some(text)));
        self.body.set_child(Some(&page));
    }

    /// Empties the bar and puts these in it, the last one at the far end.
    fn fill_bar(&self, buttons: &[&gtk::Button]) {
        while let Some(old) = self.bar.first_child() {
            self.bar.remove(&old);
        }
        let (last, others) = buttons.split_last().expect("a bar without a button");
        others.iter().for_each(|button| self.bar.append(*button));
        last.set_hexpand(true);
        last.set_halign(gtk::Align::End);
        self.bar.append(*last);
        self.bar.set_visible(true);
    }

    /// Shows a page with one button and waits. Closing the dialog is a no.
    pub async fn ask(
        &self,
        page: &impl IsA<gtk::Widget>,
        yes: &str,
        methods: Option<async_channel::Receiver<Method>>,
    ) -> Answer {
        self.body.set_child(Some(page));
        let (sender, answer) = async_channel::bounded(4);
        let cancel = gtk::Button::with_label("Vazgeç");
        let accept = gtk::Button::builder()
            .label(yes)
            .css_classes(["suggested-action"])
            .build();
        for (button, value) in [(&cancel, false), (&accept, true)] {
            let sender = sender.clone();
            button.connect_clicked(move |_| {
                drop(sender.try_send(if value { Answer::Yes } else { Answer::No }))
            });
        }
        self.fill_bar(&[&cancel, &accept]);
        self.dialog.set_focus(Some(&cancel));
        let closed = self.dialog.connect_closed({
            let sender = sender.clone();
            move |_| drop(sender.try_send(Answer::No))
        });
        if let Some(methods) = methods {
            glib::spawn_future_local(async move {
                if let Ok(method) = methods.recv().await {
                    let _ = sender.try_send(Answer::Method(method));
                }
            });
        }
        let answer = answer.recv().await.unwrap_or(Answer::No);
        self.dialog.disconnect(closed);
        answer
    }

    /// Administrator rights have a question of their own.
    pub async fn ask_root(&self, many: bool) -> bool {
        let text = if many {
            "Sistem, parolanızı her komut için ayrı ayrı sorabilir."
        } else {
            "Parolanızı sistemin kendi penceresi sorar; FoxCenter görmez."
        };
        let question = adw::AlertDialog::new(Some("Yönetici yetkisi kullanılsın mı?"), Some(text));
        question.add_responses(&[("hayir", "Vazgeç"), ("evet", "Yetki ver")]);
        question.set_response_appearance("evet", adw::ResponseAppearance::Suggested);
        question.set_default_response(Some("hayir"));
        question.set_close_response("hayir");
        question.choose_future(Some(&self.dialog)).await == "evet"
    }

    /// Shows the output while something runs. The dialog cannot be closed until [`Sheet::result`].
    pub fn log(&self) -> async_channel::Sender<String> {
        self.dialog.set_can_close(false);
        self.title.set_subtitle("Çalışıyor");
        self.bar.set_visible(false);
        let view = gtk::TextView::builder()
            .editable(false)
            .cursor_visible(false)
            .wrap_mode(gtk::WrapMode::WordChar)
            .css_classes(["gunluk"])
            .build();
        view.update_property(&[gtk::accessible::Property::Label("Komutun çıktısı")]);
        let scroller = gtk::ScrolledWindow::builder().child(&view).vexpand(true).build();
        let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
        page.append(&gtk::ProgressBar::builder().css_classes(["osd"]).build());
        page.append(&scroller);
        self.body.set_child(Some(&page));
        let (sender, lines) = async_channel::unbounded::<String>();
        self.output.borrow_mut().clear();
        let output = self.output.clone();
        glib::spawn_future_local(async move {
            let buffer = view.buffer();
            while let Ok(line) = lines.recv().await {
                output.borrow_mut().push_str(&format!("{line}\n"));
                buffer.insert(&mut buffer.end_iter(), &format!("{line}\n"));
                if let Some(bar) = page.first_child().and_downcast::<gtk::ProgressBar>() {
                    bar.pulse();
                }
                let end = scroller.vadjustment();
                glib::idle_add_local_once(move || end.set_value(end.upper()));
            }
            page.first_child().inspect(|bar| bar.set_visible(false));
        });
        sender
    }

    /// The last page. `log` keeps the output in sight, so that an error can be read in full.
    pub async fn result(&self, ok: bool, title: &str, text: &str, keep_log: bool) {
        self.dialog.set_can_close(true);
        let refused = !ok && keep_log && was_refused(&self.output.borrow());
        let text = if refused {
            "Yönetici yetkisi verilmedi; bu yüzden komut çalışmadı."
        } else {
            text
        };
        self.title.set_subtitle(if ok { "Tamam" } else { "Olmadı" });
        let page = adw::StatusPage::builder()
            .icon_name(if ok {
                "object-select-symbolic"
            } else {
                "dialog-warning-symbolic"
            })
            .title(title)
            .description(glib::markup_escape_text(text))
            .css_classes(["compact"])
            .build();
        match self.body.child().filter(|_| keep_log).and_downcast::<gtk::Box>() {
            Some(log) => {
                self.body.set_child(None::<&gtk::Widget>);
                let both = gtk::Box::new(gtk::Orientation::Vertical, 0);
                both.append(&page);
                both.append(&log);
                self.body.set_child(Some(&both));
            }
            None => self.body.set_child(Some(&page)),
        }
        let (sender, closed) = async_channel::bounded(1);
        let button = gtk::Button::builder()
            .label("Kapat")
            .css_classes(["suggested-action"])
            .build();
        button.connect_clicked({
            let dialog = self.dialog.clone();
            move |_| {
                dialog.close();
            }
        });
        self.fill_bar(&[&button]);
        self.dialog.set_focus(Some(&button));
        self.dialog.connect_closed(move |_| {
            let _ = sender.try_send(());
        });
        let _ = closed.recv().await;
    }
}

/// Plan, show, ask, do; the same steps as in the terminal.
pub async fn carry_out(parent: &impl IsA<gtk::Widget>, place: &Place, mut wish: Wish) -> End {
    let dry = place.mode != Mode::Real;
    let sheet = Sheet::open(parent, wish.title(), "Plan");
    let (plan, approval) = loop {
        sheet.busy("Plan hazırlanıyor");
        let plan = match place.plan(wish.clone()).await {
            Ok(plan) => plan,
            Err(error) => {
                let nothing_to_do =
                    matches!(error, Error::AlreadyInstalled { .. } | Error::AlreadyDone { .. });
                let title = if nothing_to_do {
                    "Yapılacak bir şey yok"
                } else {
                    "Bu bilgisayarda yapılamıyor"
                };
                sheet
                    .result(nothing_to_do, title, &for_window(&error), false)
                    .await;
                return End::Unchanged;
            }
        };
        let (sender, chosen) = async_channel::bounded(1);
        let item = match &wish {
            Wish::Install { item, .. } => Some(&**item),
            _ => None,
        };
        let methods = item
            .map(|item| item.methods_on(&place.distro).collect())
            .unwrap_or_default();
        let page = plan_page(&plan, item, methods, sender);
        let yes = match (dry, plan.action) {
            (true, _) => "Denemeyi bitir",
            (false, Action::Install) => "Komutu çalıştır",
            (false, Action::Undo) => "Geri al",
        };
        match sheet.ask(&page, yes, Some(chosen)).await {
            Answer::Method(method) => {
                if let Wish::Install { method: wanted, .. } = &mut wish {
                    *wanted = Some(method);
                }
            }
            Answer::No => {
                sheet.close();
                return End::Unchanged;
            }
            Answer::Yes if dry => {
                sheet
                    .result(
                        true,
                        "Hiçbir şey değiştirilmedi",
                        "Deneme modu açık. Kapatmak için: Tercihler.",
                        false,
                    )
                    .await;
                return End::Unchanged;
            }
            Answer::Yes => {
                let root = plan.needs_root() && sheet.ask_root(plan.cmds.len() > 1).await;
                if plan.needs_root() && !root {
                    continue;
                }
                break (plan, Approval { command: true, root });
            }
        }
    };
    let log = sheet.log();
    match place.apply(plan.clone(), approval, log).await {
        Ok(Outcome::Done) => {
            let (title, text) = match (plan.action, plan.method(), &plan.program) {
                (Action::Install, Some(_), Some(program)) => {
                    ("Kuruldu", format!("Çalıştırmak için terminale yazın: {program}"))
                }
                (Action::Install, Some(_), None) => {
                    ("Kuruldu", "Yapılanlar sayfasından geri alabilirsiniz.".into())
                }
                (Action::Install, None, _) => {
                    ("Yapıldı", "Yapılanlar sayfasından geri alabilirsiniz.".into())
                }
                (Action::Undo, ..) => ("Geri alındı", String::new()),
            };
            sheet.result(true, title, &text, true).await;
        }
        Ok(Outcome::NothingChanged) => sheet.result(true, "Hiçbir şey değiştirilmedi", "", true).await,
        Err(error) => {
            sheet
                .result(false, "Tamamlanamadı", &for_window(&error), true)
                .await
        }
    }
    End::Changed
}

/// The core speaks to a terminal; a window has a page where it names a command.
pub fn for_window(error: &Error) -> String {
    match error {
        Error::AlreadyInstalled { ours: true, .. } | Error::AlreadyDone { ours: true, .. } => {
            "Zaten yapılmış. Geri almak için Yapılanlar sayfasını açın.".into()
        }
        // The window shows the output under the message, the terminal above it.
        other => other
            .to_string()
            .replace("iletiler yukarıda", "iletiler aşağıda")
            .replace("iletileri yukarıda", "iletileri aşağıda"),
    }
}

/// What pkexec writes when the password window was closed or the password was wrong.
pub fn was_refused(output: &str) -> bool {
    output
        .lines()
        .any(|line| line.ends_with("Request dismissed") || line.ends_with("Not authorized"))
}

fn plan_page(
    plan: &Plan,
    item: Option<&Item>,
    methods: Vec<Method>,
    chosen: async_channel::Sender<Method>,
) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    if let Some(item) = item {
        page.add(&facts(plan, item, methods, chosen));
    }
    let title = if plan.cmds.len() > 1 {
        "Çalışacak komutlar, sırayla"
    } else {
        "Çalışacak komut"
    };
    page.add(&lines(title, plan.cmds.iter().map(ToString::to_string), "komut"));
    page.add(&lines("Ne değişir", joined(&plan.effects), "body"));
    let rights = if plan.needs_root() {
        "Yönetici yetkisi ister, ayrıca sorulur."
    } else {
        "Normal kullanıcı yetkisi yeterli."
    };
    let notes = [plan.source.clone(), rights.into()]
        .into_iter()
        .chain(plan.warnings.iter().cloned());
    page.add(&lines("Bilmeniz gerekenler", notes, "body"));
    page
}

fn facts(
    plan: &Plan,
    item: &Item,
    methods: Vec<Method>,
    chosen: async_channel::Sender<Method>,
) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .description(glib::markup_escape_text(&item.aciklama))
        .build();
    let names: Vec<&str> = methods.iter().map(|method| method.name()).collect();
    let current = methods
        .iter()
        .position(|&method| Some(method) == plan.method())
        .unwrap_or(0);
    let row = adw::ComboRow::builder()
        .title("Kurulum yöntemi")
        .model(&gtk::StringList::new(&names))
        .selected(u32::try_from(current).unwrap_or(0))
        .build();
    row.connect_selected_notify(move |row| {
        if let Some(&method) = methods.get(row.selected() as usize) {
            let _ = chosen.try_send(method);
        }
    });
    group.add(&row);
    let facts = format!("Birincil dil: {}, lisans: {}", item.dil, item.lisans);
    let source = adw::ActionRow::builder()
        .title(glib::markup_escape_text(&item.kaynak.url()))
        .subtitle(glib::markup_escape_text(&facts))
        .build();
    let copy = gtk::Button::builder()
        .icon_name("edit-copy-symbolic")
        .tooltip_text("Proje adresini kopyala")
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .build();
    let address = item.kaynak.url();
    copy.connect_clicked(move |button| button.clipboard().set_text(&address));
    source.add_suffix(&copy);
    group.add(&source);
    group
}

/// Puts indented lines, such as a file's content, in one text with the line above them.
fn joined(effects: &[String]) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    for effect in effects {
        match texts.last_mut().filter(|_| effect.starts_with(' ')) {
            Some(last) => *last = format!("{last}\n{}", effect.trim()),
            None => texts.push(effect.clone()),
        }
    }
    texts
}

/// A titled box with one selectable line per text.
pub fn lines(title: &str, texts: impl IntoIterator<Item = String>, class: &str) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title(title).build();
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    for text in texts {
        let label = gtk::Label::builder()
            .label(text.trim())
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .xalign(0.0)
            .selectable(true)
            .margin_top(10)
            .margin_bottom(10)
            .margin_start(12)
            .margin_end(12)
            .css_classes([class])
            .build();
        list.append(
            &gtk::ListBoxRow::builder()
                .child(&label)
                .activatable(false)
                .focusable(false)
                .build(),
        );
    }
    group.add(&list);
    group
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closed_password_window_is_told_apart_from_a_failed_command() {
        assert!(was_refused(
            "a\nError executing command as another user: Request dismissed\n"
        ));
        assert!(was_refused(
            "Error executing command as another user: Not authorized\n\nThis incident has been reported.\n"
        ));
        assert!(!was_refused("Error: Unable to find a match: black\n"));
        assert!(for_window(&Error::Manager("x yapılamadı; iletiler yukarıda.".into())).contains("aşağıda"));
    }
}
