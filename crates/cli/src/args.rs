use foxcenter_core::{Distro, Method};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// No command: the menu, or the help where nobody can answer.
    Menu,
    Store {
        languages: Vec<String>,
    },
    Install {
        id: String,
        method: Option<Method>,
    },
    /// Without a name: what can be undone.
    Undo {
        id: Option<String>,
    },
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
            "--kaynak" => {
                let text = value()?;
                method = Some(Method::parse(&text.to_lowercase()).ok_or_else(|| {
                    format!(
                        "Bilinmeyen kaynak: \"{}\". Seçenekler: apt, cargo",
                        text.escape_debug()
                    )
                })?);
            }
            "--dagitim" | "--dağıtım" => {
                let text = value()?;
                pretend = Some(Distro::named(&text.to_lowercase()).ok_or_else(|| {
                    format!(
                        "Bilinmeyen dağıtım: \"{}\". Seçenekler: debian, ubuntu",
                        text.escape_debug()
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
            languages: std::mem::take(&mut languages),
        },
        Some("kur") => {
            let id = words.next().ok_or("Ne kurulsun? Örnek: foxcenter kur ripgrep")?;
            Command::Install {
                id,
                method: method.take(),
            }
        }
        Some("geri-al") => Command::Undo { id: words.next() },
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
        let rust = Command::Store {
            languages: vec!["rust".into()],
        };
        assert_eq!(command("mağaza --dil rust"), rust);
        assert_eq!(command("--dil=rust magaza"), rust);
        assert_eq!(
            command("mağaza --dil rust,go --dil c"),
            Command::Store {
                languages: vec!["rust".into(), "go".into(), "c".into()]
            }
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
            ("kur fd --kaynak snap", "Seçenekler: apt, cargo"),
            ("kur fd --dagitim ubuntu", "yalnızca --dry-run"),
            ("kur fd --dry-run=hayır", "değer almaz"),
        ] {
            let error = read(line).unwrap_err();
            assert!(error.contains(wanted), "{line}: {error}");
        }
    }
}
