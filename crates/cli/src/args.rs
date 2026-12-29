use foxcenter_core::{CATEGORIES, Distro, Filter, Method};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// No command: the menu, or the help where nobody can answer.
    Menu,
    Store {
        filter: Filter,
    },
    Install {
        id: String,
        method: Option<Method>,
    },
    /// Without a name: what can be undone.
    Undo {
        id: Option<String>,
    },
    /// Without a name: the modules there are.
    Module {
        id: Option<String>,
        repository: Option<String>,
    },
    UpdateCatalog,
    ForgetCatalog,
    Check {
        folder: Option<String>,
    },
    Help,
    Version,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub command: Command,
    pub dry_run: bool,
    pub pretend: Option<Distro>,
}

/// Reads the arguments. Options may stand anywhere, as `--ad değer` or `--ad=değer`.
pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let (mut words, mut languages, mut method, mut pretend) = (Vec::new(), Vec::new(), None, None);
    let (mut category, mut repository) = (None, None);
    let (mut dry_run, mut help, mut version) = (false, false, false);
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let (name, inline) = match arg.split_once('=') {
            Some((name, value)) if name.starts_with("--") => (name.to_owned(), Some(value.to_owned())),
            _ => (arg, None),
        };
        let is_switch = matches!(
            name.as_str(),
            "--dry-run"
                | "-h"
                | "--help"
                | "--yardım"
                | "--yardim"
                | "-V"
                | "--version"
                | "--sürüm"
                | "--surum"
        );
        if is_switch && inline.is_some() {
            return Err(format!("{name} değer almaz."));
        }
        let mut value = || {
            inline
                .clone()
                .or_else(|| args.next())
                .filter(|value| !value.is_empty() && !value.starts_with("--"))
                .ok_or_else(|| format!("{name} bir değer bekliyor."))
        };
        match name.as_str() {
            "--dry-run" => dry_run = true,
            "-h" | "--help" | "--yardım" | "--yardim" => help = true,
            "-V" | "--version" | "--sürüm" | "--surum" => version = true,
            "--dil" => languages.extend(split_languages(&value()?)),
            "--kategori" => category = Some(find_category(&value()?)?),
            "--depo" => repository = Some(value()?),
            "--kaynak" => {
                let text = value()?;
                method = Some(Method::parse(&text.to_lowercase()).ok_or_else(|| {
                    format!(
                        "Bilinmeyen kaynak: \"{}\". Seçenekler: {}",
                        text.escape_debug(),
                        Method::ALL.map(Method::name).join(", ")
                    )
                })?);
            }
            "--dagitim" | "--dağıtım" => {
                let text = value()?;
                pretend = Some(Distro::named(&text.to_lowercase()).ok_or_else(|| {
                    format!(
                        "Bilinmeyen dağıtım: \"{}\". Seçenekler: {}",
                        text.escape_debug(),
                        Distro::FAMILIES.join(", ")
                    )
                })?);
            }
            option if option.starts_with('-') => {
                return Err(format!("Bilinmeyen seçenek: {}", option.escape_debug()));
            }
            _ => words.push(name),
        }
    }
    if help || version {
        let command = if help { Command::Help } else { Command::Version };
        return Ok(Args {
            command,
            dry_run,
            pretend: None,
        });
    }
    let mut words = words.into_iter();
    let word = words.next();
    let command = match word.as_deref() {
        None => Command::Menu,
        Some("mağaza" | "magaza") => Command::Store {
            filter: Filter {
                languages: std::mem::take(&mut languages),
                category: category.take(),
                search: words.by_ref().collect::<Vec<_>>().join(" "),
            },
        },
        Some("kur") => {
            let id = words.next().ok_or("Ne kurulsun? Örnek: foxcenter kur ripgrep")?;
            Command::Install {
                id,
                method: method.take(),
            }
        }
        Some("geri-al") => Command::Undo { id: words.next() },
        Some("modul" | "modül") => Command::Module {
            id: words.next().map(|id| id.to_lowercase()),
            repository: repository.take(),
        },
        Some("katalog") => match words.next().as_deref() {
            Some("güncelle" | "guncelle") => Command::UpdateCatalog,
            Some("sıfırla" | "sifirla") => Command::ForgetCatalog,
            _ => return Err("Ne yapılsın? foxcenter katalog güncelle veya foxcenter katalog sıfırla".into()),
        },
        Some("doğrula" | "dogrula") => Command::Check { folder: words.next() },
        Some("yardım" | "yardim") => Command::Help,
        Some(other) => return Err(format!("Bilinmeyen komut: \"{}\"", other.escape_debug())),
    };
    if let Some(extra) = words.next() {
        return Err(format!("Fazladan değer: \"{}\"", extra.escape_debug()));
    }
    if !languages.is_empty() {
        return Err("--dil yalnızca mağaza komutuyla kullanılır.".into());
    }
    if category.is_some() {
        return Err("--kategori yalnızca mağaza komutuyla kullanılır.".into());
    }
    let wrong_place =
        matches!(&command, Command::Module { id, repository: Some(_) } if id.as_deref() != Some("dotfiles"));
    if repository.is_some() || wrong_place {
        return Err("--depo yalnızca modul dotfiles ile kullanılır.".into());
    }
    if method.is_some() {
        return Err("--kaynak yalnızca kur komutuyla kullanılır.".into());
    }
    if pretend.is_some() && !dry_run {
        return Err("--dagitim yalnızca --dry-run ile kullanılır.".into());
    }
    Ok(Args {
        command,
        dry_run,
        pretend,
    })
}

/// Accepts the start of a category's name, so `--kategori mcp` is enough.
fn find_category(text: &str) -> Result<String, String> {
    let wanted = text.to_lowercase();
    let mut found = CATEGORIES.iter().filter(|(id, _)| id.starts_with(&wanted));
    match (found.next(), found.next()) {
        (Some((id, _)), None) => Ok((*id).into()),
        _ => Err(format!(
            "Bilinmeyen kategori: \"{}\". Seçenekler: {}",
            text.escape_debug(),
            CATEGORIES.map(|(id, _)| id).join(", ")
        )),
    }
}

pub fn split_languages(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(Into::into)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Result<Args, String> {
        parse(line.split_whitespace().map(Into::into))
    }

    #[test]
    fn reads_every_command() {
        let command = |line| read(line).unwrap().command;
        let store = |names: &[&str]| Command::Store {
            filter: Filter {
                languages: names.iter().map(|&name| name.into()).collect(),
                ..Filter::default()
            },
        };
        let rust = store(&["rust"]);
        assert_eq!(command("mağaza --dil rust"), rust);
        assert_eq!(command("--dil=rust magaza"), rust);
        assert_eq!(
            command("mağaza --dil rust,go --dil c"),
            store(&["rust", "go", "c"])
        );
        assert_eq!(
            command("kur fd --kaynak cargo"),
            Command::Install {
                id: "fd".into(),
                method: Some(Method::Cargo)
            }
        );
        assert_eq!(
            command("geri-al fd"),
            Command::Undo {
                id: Some("fd".into())
            }
        );
        assert_eq!(
            command("doğrula katalog"),
            Command::Check {
                folder: Some("katalog".into())
            }
        );
        assert_eq!(
            command("mağaza --kategori mcp dosya erişimi"),
            Command::Store {
                filter: Filter {
                    category: Some("mcp-sunuculari".into()),
                    search: "dosya erişimi".into(),
                    ..Filter::default()
                }
            }
        );
        assert_eq!(
            command("modul dotfiles --depo ~/ayar"),
            Command::Module {
                id: Some("dotfiles".into()),
                repository: Some("~/ayar".into())
            }
        );
        assert_eq!(
            command("modül"),
            Command::Module {
                id: None,
                repository: None
            }
        );
        assert_eq!(command("katalog guncelle"), Command::UpdateCatalog);
        assert_eq!(command("katalog sıfırla"), Command::ForgetCatalog);
        assert_eq!(command(""), Command::Menu);
        assert_eq!(command("kur fd --help"), Command::Help);
    }

    #[test]
    fn dry_run_is_read_anywhere() {
        for line in ["--dry-run kur fd", "kur --dry-run fd", "kur fd --dry-run"] {
            assert!(read(line).unwrap().dry_run, "{line}");
        }
    }

    #[test]
    fn mistakes_are_named() {
        for (line, wanted) in [
            ("kr fd", "Bilinmeyen komut"),
            ("kur", "Ne kurulsun?"),
            ("kur a b", "Fazladan değer"),
            ("kur fd --hepsi", "Bilinmeyen seçenek"),
            ("mağaza --dil", "bir değer bekliyor"),
            ("mağaza --dil --dry-run", "bir değer bekliyor"),
            ("kur fd --dil rust", "yalnızca mağaza"),
            ("mağaza --kaynak apt", "yalnızca kur"),
            ("kur fd --kaynak snap", "Seçenekler: apt, dnf"),
            ("mağaza --kategori oyun", "Bilinmeyen kategori"),
            ("kur fd --kategori mcp", "yalnızca mağaza"),
            ("modul gizlilik --depo x", "yalnızca modul dotfiles"),
            ("katalog", "Ne yapılsın?"),
            ("kur fd --dagitim ubuntu", "yalnızca --dry-run"),
            ("kur fd --dry-run=hayır", "değer almaz"),
        ] {
            let error = read(line).unwrap_err();
            assert!(error.contains(wanted), "{line}: {error}");
        }
    }
}
