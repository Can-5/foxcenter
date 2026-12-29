//! Changes that are not packages: firewall, DNS and telemetry. Each knows how to tell its state and how to go back.
use crate::{Cmd, Error, Method, Mode, managers::Desk};
use std::path::Path;

pub(crate) const DNS_FILE: &str = "/etc/systemd/resolved.conf.d/90-foxcenter.conf";
const DNS_TEXT: &str = "\
# FoxCenter yazdı. Geri almak için: foxcenter geri-al guvenli-dns
[Resolve]
DNS=9.9.9.9#dns.quad9.net 149.112.112.112#dns.quad9.net 2620:fe::fe#dns.quad9.net
Domains=~.
DNSOverTLS=opportunistic
";
const DNF_OVERRIDE: &str = "/etc/dnf/repos.override.d/99-config_manager.repo";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub id: &'static str,
    pub title: &'static str,
    pub why: &'static str,
}

pub(crate) const STEPS: [Step; 5] = [
    Step {
        id: "guvenlik-duvari",
        title: "Güvenlik duvarını aç",
        why: "Dışarıdan gelen bağlantıları, siz izin vermedikçe reddeder.",
    },
    Step {
        id: "guvenli-dns",
        title: "Güvenli DNS kullan",
        why: "Adres sorgularını Quad9'a, mümkünse şifreli gönderir. Quad9 zararlı adresleri engeller.",
    },
    Step {
        id: "telemetri-paket",
        title: "Paket kullanım sayımını kaldır",
        why: "popularity-contest, kurulu paketlerinizin listesini Debian veya Ubuntu'ya gönderebilir.",
    },
    Step {
        id: "telemetri-dnf",
        title: "dnf sayımını kapat",
        why: "Fedora depoları haftada bir bilgisayarları sayar (countme). Kimlik gönderilmez.",
    },
    Step {
        id: "telemetri-gnome",
        title: "GNOME hata ve kullanım bildirimlerini kapat",
        why: "Hata raporlarının ve kullanım istatistiklerinin gönderilmesini kapatır.",
    },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepState {
    Ready,
    /// Already as wanted, by whoever's hand.
    Done,
    /// Makes no sense here, and why.
    NotHere(String),
}

/// What a step does or undoes.
#[derive(Default)]
pub(crate) struct Work {
    pub cmds: Vec<Cmd>,
    pub effects: Vec<String>,
    pub warnings: Vec<String>,
}

impl Step {
    pub fn find(id: &str) -> Option<Self> {
        STEPS.into_iter().find(|step| step.id == id)
    }

    pub(crate) fn state(&self, desk: &Desk) -> Result<StepState, Error> {
        let not_here = |why: &str| Ok(StepState::NotHere(why.into()));
        let family = desk.distro.family.as_str();
        let fits = match self.id {
            "telemetri-paket" => matches!(family, "debian" | "ubuntu"),
            "telemetri-dnf" => family == "fedora",
            _ => desk.distro.manager().is_some(),
        };
        if !fits {
            return not_here("Bu dağıtımda gerekmez");
        }
        if desk.mode == Mode::Simulated {
            return Ok(StepState::Ready);
        }
        let done = match self.id {
            "guvenlik-duvari" => {
                let ufw = desk
                    .runner
                    .read(Path::new("/etc/ufw/ufw.conf"))
                    .unwrap_or_default();
                ufw.lines().any(|line| line.trim() == "ENABLED=yes") || active(desk, "firewalld")?
            }
            "guvenli-dns" => {
                if desk.runner.read(Path::new(DNS_FILE)).is_some() {
                    return Ok(StepState::Done);
                }
                if !active(desk, "systemd-resolved")? {
                    return not_here("systemd-resolved çalışmıyor; DNS ayarını ağ yöneticiniz yapıyor");
                }
                false
            }
            "telemetri-paket" => !desk.installed(Method::Apt, "popularity-contest")?,
            "telemetri-dnf" => {
                let text = desk.runner.read(Path::new(DNF_OVERRIDE)).unwrap_or_default();
                text.split('[')
                    .any(|part| part.starts_with("fedora]") && part.contains("countme=0"))
            }
            _ => {
                if !desk.runner.has("gsettings") {
                    return not_here("GNOME ayarları bulunamadı");
                }
                let mut on = false;
                for key in GNOME_KEYS {
                    let reply = desk.query("gsettings", &["get", GNOME_SCHEMA, key])?;
                    if !reply.ok {
                        return not_here("GNOME ayarları bulunamadı");
                    }
                    on |= reply.out.trim() == "true";
                }
                !on
            }
        };
        Ok(if done { StepState::Done } else { StepState::Ready })
    }

    pub(crate) fn apply(&self, desk: &Desk) -> Result<Work, Error> {
        let mut work = Work::default();
        match self.id {
            "guvenlik-duvari" => {
                if desk.runner.env("SSH_CONNECTION").is_some() && desk.mode != Mode::Simulated {
                    return Err(Error::NoMethod(
                        "Bu bilgisayara SSH ile bağlısınız. Güvenlik duvarını açmak bağlantınızı kesebilir. \
                         Bilgisayarın başındayken çalıştırın."
                            .into(),
                    ));
                }
                let fedora = desk.distro.family == "fedora";
                let name = if fedora { "firewalld" } else { "ufw" };
                if let Some(manager) = desk.distro.manager()
                    && (desk.mode == Mode::Simulated || !desk.installed(manager, name)?)
                {
                    if let Some(reason) = desk.obstacle(manager, name)? {
                        return Err(Error::NoMethod(reason));
                    }
                    work.cmds.extend(desk.install(manager, name, "")?);
                }
                work.cmds.push(desk.root("systemctl", &["enable", "--now", name]));
                if !fedora {
                    work.cmds.push(desk.root("ufw", &["default", "deny", "incoming"]));
                    work.cmds.push(desk.root("ufw", &["--force", "enable"]));
                }
                work.effects
                    .push("Gelen bağlantılar reddedilir, giden bağlantılar çalışmaya devam eder.".into());
                work.warnings.push(
                    if fedora {
                        "Bu bilgisayarda sunucu çalıştırıyorsanız kapısını sonra firewall-cmd ile açın."
                    } else {
                        "Bu bilgisayarda sunucu çalıştırıyorsanız kapısını sonra açın, örneğin: sudo ufw allow ssh"
                    }
                    .into(),
                );
            }
            "guvenli-dns" => {
                let folder = Path::new(DNS_FILE)
                    .parent()
                    .map(|path| path.to_string_lossy())
                    .unwrap_or_default();
                work.cmds = vec![
                    desk.root("mkdir", &["--parents", "--", &folder]),
                    desk.root("tee", &["--", DNS_FILE]).with_input(DNS_TEXT),
                    desk.root("systemctl", &["restart", "systemd-resolved"]),
                ];
                work.effects.push(format!("{DNS_FILE} dosyasına şunlar yazılır:"));
                work.effects
                    .extend(DNS_TEXT.lines().skip(1).map(|line| format!("  {line}")));
                work.warnings.push(
                    "Sorgularınızı artık internet sağlayıcınız yerine Quad9 görür. \
                     İş yeri veya okul ağındaki yerel adresler açılmayabilir."
                        .into(),
                );
            }
            "telemetri-paket" => {
                work.cmds = desk.remove(Method::Apt, "popularity-contest");
                work.effects = desk.remove_effects(Method::Apt, "popularity-contest")?;
            }
            "telemetri-dnf" => {
                work.cmds = vec![desk.root(
                    "dnf",
                    &[
                        "config-manager",
                        "setopt",
                        "fedora.countme=0",
                        "updates.countme=0",
                    ],
                )];
                work.effects
                    .push("fedora ve updates depolarında countme kapanır.".into());
            }
            _ => {
                work.cmds = GNOME_KEYS
                    .map(|key| Cmd::new("gsettings", &["set", GNOME_SCHEMA, key, "false"]))
                    .into();
                work.effects
                    .push("Yalnızca sizin kullanıcınızın ayarı değişir.".into());
            }
        }
        Ok(work)
    }

    pub(crate) fn undo(&self, desk: &Desk) -> Result<Work, Error> {
        let mut work = Work::default();
        match self.id {
            "guvenlik-duvari" => {
                work.cmds = vec![if desk.distro.family == "fedora" {
                    desk.root("systemctl", &["disable", "--now", "firewalld"])
                } else {
                    desk.root("ufw", &["disable"])
                }];
                work.effects
                    .push("Güvenlik duvarı kapanır. Paketi kurulu kalır.".into());
            }
            "guvenli-dns" => {
                work.cmds = vec![
                    desk.root("rm", &["--force", "--", DNS_FILE]),
                    desk.root("systemctl", &["restart", "systemd-resolved"]),
                ];
                work.effects
                    .push("DNS ayarı ağınızın verdiği sunuculara döner.".into());
            }
            "telemetri-paket" => {
                work.cmds = desk.install(Method::Apt, "popularity-contest", "")?;
                work.effects = desk.install_effects(Method::Apt, "popularity-contest")?;
            }
            "telemetri-dnf" => {
                work.cmds = vec![desk.root(
                    "dnf",
                    &["config-manager", "unsetopt", "fedora.countme", "updates.countme"],
                )];
                work.effects.push("Depolar kendi countme ayarına döner.".into());
            }
            _ => {
                work.cmds = GNOME_KEYS
                    .map(|key| Cmd::new("gsettings", &["reset", GNOME_SCHEMA, key]))
                    .into();
                work.effects.push("Ayarlar GNOME'un varsayılanına döner.".into());
            }
        }
        Ok(work)
    }
}

const GNOME_SCHEMA: &str = "org.gnome.desktop.privacy";
const GNOME_KEYS: [&str; 2] = ["report-technical-problems", "send-software-usage-stats"];

fn active(desk: &Desk, service: &str) -> Result<bool, Error> {
    if !desk.runner.has("systemctl") {
        return Ok(false);
    }
    Ok(desk.query("systemctl", &["is-active", service])?.out.trim() == "active")
}
