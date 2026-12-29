//! How each package manager is asked and told. Queries need no rights and no network.
use crate::{Cmd, Distro, Error, Method, Mode, Reply, Runner, catalog::clean};
use std::path::Path;

/// What every question to a package manager needs.
pub(crate) struct Desk<'a> {
    pub runner: &'a dyn Runner,
    pub distro: &'a Distro,
    pub mode: Mode,
    pub home: &'a Path,
    /// `sudo` in a terminal, `pkexec` in a window.
    pub elevate: &'static str,
}

const FLATHUB: &str = "https://dl.flathub.org/repo/flathub.flatpakrepo";

impl Desk<'_> {
    pub fn root(&self, program: &str, args: &[&str]) -> Cmd {
        let mut all = vec![program];
        all.extend(args);
        Cmd::new(self.elevate, &all)
    }

    pub fn query(&self, program: &str, args: &[&str]) -> Result<Reply, Error> {
        let cmd = Cmd::new(program, args);
        self.runner
            .query(&cmd)
            .map_err(|error| Error::Manager(format!("Sorgu çalışmadı: {cmd} ({error})")))
    }

    fn npm_folder(&self) -> String {
        self.home.join(".local").to_string_lossy().into_owned()
    }

    /// Why `method` cannot install `package` here, or `None` when it can.
    pub fn obstacle(&self, method: Method, package: &str) -> Result<Option<String>, Error> {
        if matches!(method, Method::Apt | Method::Dnf | Method::Pacman)
            && self.distro.manager() != Some(method)
        {
            return Ok(Some(format!(
                "{method}: bu sistemde kullanılmıyor ({}).",
                self.distro.name
            )));
        }
        if self.mode == Mode::Simulated {
            return Ok(None);
        }
        let program = if method == Method::Apt {
            "apt-get"
        } else {
            method.name()
        };
        if !self.runner.has(program) {
            return Ok(Some(match method {
                Method::Cargo => "cargo: Rust kurulu değil. Kurmak için: foxcenter kur rustup".into(),
                Method::Npm => format!(
                    "npm: kurulu değil. Kurmak için: {}",
                    self.hint("npm", "nodejs-npm", "npm")
                ),
                Method::Pipx => "pipx: kurulu değil. Kurmak için: foxcenter kur pipx".into(),
                Method::Flatpak => {
                    format!(
                        "flatpak: kurulu değil. Kurmak için: {}",
                        self.hint("flatpak", "flatpak", "flatpak")
                    )
                }
                _ => format!("{method}: {program} bulunamadı."),
            }));
        }
        Ok(match method {
            Method::Apt if !self.apt_offers(package)? => Some(format!(
                "apt: \"{package}\" paket listesinde yok. Liste eskiyse yenileyin: sudo apt-get update"
            )),
            Method::Pacman if !self.query("pacman", &["-Si", "--", package])?.ok => Some(format!(
                "pacman: \"{package}\" paket listesinde yok. Liste eskiyse sistemi yenileyin: sudo pacman -Syu"
            )),
            _ => None,
        })
    }

    fn hint(&self, apt: &str, dnf: &str, pacman: &str) -> String {
        match self.distro.manager() {
            Some(Method::Apt) => format!("sudo apt install {apt}"),
            Some(Method::Dnf) => format!("sudo dnf install {dnf}"),
            Some(Method::Pacman) => format!("sudo pacman -S {pacman}"),
            _ => "dağıtımınızın paket yöneticisini kullanın".into(),
        }
    }

    fn apt_offers(&self, package: &str) -> Result<bool, Error> {
        let reply = self.query("apt-cache", &["policy", "--", package])?;
        Ok(reply
            .out
            .lines()
            .filter_map(|line| line.trim().strip_prefix("Candidate:"))
            .any(|version| version.trim() != "(none)"))
    }

    pub fn installed(&self, method: Method, package: &str) -> Result<bool, Error> {
        let first_word_is = |text: &str| {
            text.lines()
                .any(|line| !line.starts_with(' ') && line.split_whitespace().next() == Some(package))
        };
        Ok(match method {
            // These two fail for a package they have never heard of; that is an answer too.
            Method::Apt => {
                let reply = self.query("dpkg-query", &["--show", "--showformat=${Status}", "--", package])?;
                reply.ok && reply.out.trim() == "install ok installed"
            }
            Method::Dnf => self.query("rpm", &["--query", "--", package])?.ok,
            Method::Pacman => self.query("pacman", &["-Q", "--", package])?.ok,
            Method::Flatpak => {
                let list = self.query("flatpak", &["list", "--app", "--columns=application"])?;
                first_word_is(&self.answer(method, list)?)
            }
            Method::Cargo => {
                let list = self.query("cargo", &["install", "--list"])?;
                first_word_is(&self.answer(method, list)?)
            }
            Method::Pipx => {
                let list = self.query("pipx", &["list", "--short"])?;
                first_word_is(&self.answer(method, list)?)
            }
            Method::Npm => {
                let folder = self.npm_folder();
                // npm fails when the folder is still missing, yet always answers with JSON.
                let reply = self.query(
                    "npm",
                    &["ls", "--global", "--prefix", &folder, "--depth=0", "--json"],
                )?;
                let list: serde_json::Value = serde_json::from_str(&reply.out).map_err(|_| {
                    Error::Manager(format!("npm yanıt vermedi:\n{}", clean_lines(&reply.err)))
                })?;
                list["dependencies"].get(package).is_some()
            }
        })
    }

    fn answer(&self, method: Method, reply: Reply) -> Result<String, Error> {
        if reply.ok {
            return Ok(reply.out);
        }
        Err(Error::Manager(format!(
            "{method} yanıt vermedi:\n{}",
            clean_lines(&reply.err)
        )))
    }

    /// `version` is fixed for the managers where [`Method::is_pinned`] holds.
    pub fn install(&self, method: Method, package: &str, version: &str) -> Result<Vec<Cmd>, Error> {
        Ok(vec![match method {
            Method::Apt => self.root("apt-get", &["install", "--yes", "--no-remove", "--", package]),
            Method::Dnf => self.root("dnf", &["install", "--assumeyes", "--", package]),
            Method::Pacman => self.root("pacman", &["-S", "--noconfirm", "--needed", "--", package]),
            Method::Flatpak => {
                let install = Cmd::new(
                    "flatpak",
                    &["install", "--user", "--noninteractive", "--", "flathub", package],
                );
                let known = self.mode != Mode::Simulated
                    && self
                        .query("flatpak", &["remotes", "--user", "--columns=name"])?
                        .out
                        .lines()
                        .any(|name| name.trim() == "flathub");
                if known {
                    install
                } else {
                    let add = [
                        "remote-add",
                        "--user",
                        "--if-not-exists",
                        "--",
                        "flathub",
                        FLATHUB,
                    ];
                    return Ok(vec![Cmd::new("flatpak", &add), install]);
                }
            }
            Method::Cargo => Cmd::new(
                "cargo",
                &["install", "--locked", "--version", version, "--", package],
            ),
            Method::Npm => {
                let (folder, exact) = (self.npm_folder(), format!("{package}@{version}"));
                Cmd::new(
                    "npm",
                    &[
                        "install",
                        "--global",
                        "--prefix",
                        &folder,
                        "--no-fund",
                        "--no-audit",
                        "--",
                        &exact,
                    ],
                )
            }
            Method::Pipx => Cmd::new("pipx", &["install", &format!("{package}=={version}")]),
        }])
    }

    pub fn remove(&self, method: Method, package: &str) -> Vec<Cmd> {
        vec![match method {
            Method::Apt => self.root("apt-get", &["remove", "--yes", "--", package]),
            Method::Dnf => self.root(
                "dnf",
                &["remove", "--assumeyes", "--no-autoremove", "--", package],
            ),
            Method::Pacman => self.root("pacman", &["-R", "--noconfirm", "--", package]),
            Method::Flatpak => Cmd::new(
                "flatpak",
                &["uninstall", "--user", "--noninteractive", "--", package],
            ),
            Method::Cargo => Cmd::new("cargo", &["uninstall", "--", package]),
            Method::Npm => Cmd::new(
                "npm",
                &[
                    "uninstall",
                    "--global",
                    "--prefix",
                    &self.npm_folder(),
                    "--",
                    package,
                ],
            ),
            Method::Pipx => Cmd::new("pipx", &["uninstall", package]),
        }]
    }

    pub fn source(&self, method: Method, version: &str) -> String {
        match method {
            Method::Apt | Method::Dnf | Method::Pacman => {
                format!("{} paket deposu, imzayı {method} denetler", self.distro.name)
            }
            Method::Flatpak => "Flathub, imzayı flatpak denetler".into(),
            Method::Cargo => format!("crates.io, sürüm {version} sabit, özeti cargo denetler"),
            Method::Npm => format!("npmjs.com, sürüm {version} sabit, özeti npm denetler"),
            Method::Pipx => format!("PyPI, sürüm {version} sabit"),
        }
    }

    pub fn warnings(&self, method: Method) -> Vec<String> {
        let text = match method {
            Method::Cargo => {
                "Derleme sırasında paketin ve bağımlılıklarının derleme kodu sizin yetkinizle çalışır."
            }
            Method::Npm => {
                "Kurulum sırasında paketin ve bağımlılıklarının kurulum betikleri sizin yetkinizle çalışabilir. \
                 Bağımlılıkların sürümü sabit değildir."
            }
            Method::Pipx => {
                "Paket ve bağımlılıkları kurulurken derleme kodu çalışabilir. Bağımlılıkların sürümü sabit değildir."
            }
            _ => return vec![],
        };
        vec![text.into()]
    }

    /// Asks the manager what installing would bring.
    pub fn install_effects(&self, method: Method, package: &str) -> Result<Vec<String>, Error> {
        let fixed = |text: &str| Ok(vec![text.to_owned()]);
        match method {
            Method::Flatpak => {
                fixed("Uygulama yalnızca sizin kullanıcınıza kurulur ve ayrı bir kutuda çalışır.")
            }
            Method::Cargo => fixed("Kaynak kod indirilir, derlenir ve cargo'nun bin klasörüne konur."),
            Method::Npm => fixed("Paket ~/.local altına kurulur, sistem klasörlerine dokunulmaz."),
            Method::Pipx => fixed("Paket kendi Python ortamına kurulur, sistem Python'una dokunulmaz."),
            _ if self.mode == Mode::Simulated => {
                fixed("Deneme başka bir dağıtım içindir; gerçek paket listesine bakılmadı.")
            }
            Method::Apt => self.apt_effects(&["install", "--simulate", "--no-remove", "--", package]),
            Method::Dnf => self.dnf_effects(&["--cacheonly", "install", "--assumeno", "--", package]),
            Method::Pacman => self.pacman_effects(
                &["-Sp", "--needed", "--print-format", "%n", "--", package],
                "kurulur veya yükseltilir",
            ),
        }
    }

    /// Asks the manager what would go. A package that others need makes this fail or shows those others.
    pub fn remove_effects(&self, method: Method, package: &str) -> Result<Vec<String>, Error> {
        match method {
            _ if self.mode == Mode::Simulated => Ok(vec![
                "Deneme başka bir dağıtım içindir; bu bilgisayara bakılmadı.".into(),
            ]),
            Method::Apt => self.apt_effects(&["remove", "--simulate", "--", package]),
            Method::Dnf => self.dnf_effects(&[
                "--cacheonly",
                "remove",
                "--assumeno",
                "--no-autoremove",
                "--",
                package,
            ]),
            Method::Pacman => {
                self.pacman_effects(&["-Rp", "--print-format", "%n", "--", package], "kaldırılır")
            }
            _ => Ok(vec![format!(
                "{package} kaldırılır. Uygulamanın ayarları ve verileri kalabilir."
            )]),
        }
    }

    fn apt_effects(&self, args: &[&str]) -> Result<Vec<String>, Error> {
        let reply = self.query("apt-get", args)?;
        if !reply.ok {
            return Err(refused(Method::Apt, &reply.err));
        }
        let names = |start: &str| -> Vec<String> {
            let named = reply
                .out
                .lines()
                .filter_map(|line| line.strip_prefix(start)?.split_whitespace().next());
            named.map(clean).collect()
        };
        let effects = [
            effect(&names("Inst "), "kurulur veya yükseltilir"),
            effect(&names("Remv "), "kaldırılır"),
        ];
        Ok(effects.into_iter().flatten().collect())
    }

    fn pacman_effects(&self, args: &[&str], what: &str) -> Result<Vec<String>, Error> {
        let reply = self.query("pacman", args)?;
        if !reply.ok {
            return Err(refused(Method::Pacman, &reply.err));
        }
        let names: Vec<_> = reply
            .out
            .lines()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(clean)
            .collect();
        Ok(effect(&names, what).into_iter().collect())
    }

    /// dnf prints a table and ends with "aborted by the user", which `--assumeno` asks for.
    fn dnf_effects(&self, args: &[&str]) -> Result<Vec<String>, Error> {
        let reply = self.query("dnf", args)?;
        let all = format!("{}\n{}", reply.out, reply.err);
        if all.contains("no cache for") || all.contains("Cache-only enabled") {
            return Ok(vec![
                "dnf paket listesi henüz yerelde yok; ayrıntıyı dnf kurulum sırasında gösterir.".into(),
            ]);
        }
        if !all.contains("Transaction Summary") {
            return Err(refused(Method::Dnf, &all));
        }
        let (mut coming, mut going, mut section) = (Vec::new(), Vec::new(), 0);
        for line in all
            .lines()
            .take_while(|line| !line.starts_with("Transaction Summary"))
        {
            if !line.starts_with(' ') {
                section = match line {
                    _ if line.starts_with("Removing") => 2,
                    _ if line.ends_with(':') && !line.starts_with("Updating and loading") => 1,
                    _ => 0,
                };
            } else if let Some(name) = line.strip_prefix(' ').filter(|line| !line.starts_with(' ')) {
                let name = clean(name.split_whitespace().next().unwrap_or_default());
                match section {
                    1 => coming.push(name),
                    2 => going.push(name),
                    _ => {}
                }
            }
        }
        Ok([
            effect(&coming, "kurulur veya yükseltilir"),
            effect(&going, "kaldırılır"),
        ]
        .into_iter()
        .flatten()
        .collect())
    }

    pub fn failure_hint(&self, method: Method) -> &'static str {
        match method {
            Method::Apt => "Paket listesi eskiyse: sudo apt-get update",
            Method::Dnf => "Paket listesi eskiyse: sudo dnf makecache --refresh",
            Method::Pacman => "Paket listesi eskiyse sistemi yenileyin: sudo pacman -Syu",
            Method::Flatpak => "İnternet bağlantınızı ve boş disk alanını denetleyin.",
            Method::Cargo => {
                "Rust eskiyse \"rustup update\", derleyici eksikse \"gcc\" veya \"build-essential\" paketi gerekir."
            }
            Method::Npm => "Node.js sürümünüz paket için eski olabilir.",
            Method::Pipx => "Python sürümünüz paket için eski olabilir.",
        }
    }
}

fn effect(names: &[String], what: &str) -> Option<String> {
    (!names.is_empty()).then(|| format!("{} paket {what}: {}", names.len(), names.join(", ")))
}

fn refused(method: Method, text: &str) -> Error {
    if text.contains("remove is disabled") {
        return Error::Manager(
            "Bu kurulum, bilgisayarınızdaki başka paketleri kaldıracaktı; FoxCenter buna izin vermez. \
             Ayrıntı için: apt-get install --simulate <paket>"
                .into(),
        );
    }
    Error::Manager(format!("{method} bu işlemi yapamıyor:\n{}", clean_lines(text)))
}

/// The end of a message says the most; a long one is cut at the front.
pub(crate) fn clean_lines(text: &str) -> String {
    let lines: Vec<_> = text.trim().lines().collect();
    let start = lines.len().saturating_sub(12);
    lines[start..]
        .iter()
        .map(|line| format!("  {}", clean(line)))
        .collect::<Vec<_>>()
        .join("\n")
}
