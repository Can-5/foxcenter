use crate::{Distro, Error, Hardware, Method};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, collections::BTreeSet, fmt, fs, path::Path};

mod built_in {
    include!(concat!(env!("OUT_DIR"), "/catalog.rs"));
}

/// A category's name in the files and on the screen, in the order they are shown.
pub const CATEGORIES: [(&str, &str); 6] = [
    ("gelistirici-araclari", "Geliştirici araçları"),
    ("yapay-zeka-araclari", "Yapay zeka araçları"),
    ("mcp-sunuculari", "MCP sunucuları"),
    ("uygulamalar", "Uygulamalar"),
    ("eklentiler", "Eklentiler"),
    ("suruculer", "Sürücüler"),
];

pub type PerMethod = BTreeMap<Method, Option<String>>;

/// One entry of the store. Field names are those of the JSON files.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: String,
    pub ad: String,
    pub aciklama: String,
    pub kategori: String,
    pub etiketler: Vec<String>,
    /// The primary language, as GitHub reports it, or corrected by hand.
    pub dil: String,
    pub kaynak: Source,
    /// The package's name for each manager.
    pub kurulum: PerMethod,
    /// The program's name when it is installed: Debian calls `fd` `fdfind`.
    #[serde(default)]
    pub komutlar: PerMethod,
    pub dagitimlar: Vec<String>,
    /// The devices a driver is for; see [`Hardware::has`].
    #[serde(default)]
    pub donanim: Vec<String>,
    pub lisans: String,
    pub guncelleme_tarihi: String,
    pub dogrulama: Verification,
}

/// Where the project lives: `github` with `repo`, or `web` with `adres`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub tur: String,
    pub repo: Option<String>,
    pub adres: Option<String>,
}

impl Source {
    pub fn url(&self) -> String {
        match (&self.repo, &self.adres) {
            (Some(repo), _) => format!("https://github.com/{repo}"),
            (None, address) => address.clone().unwrap_or_default(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields, default)]
pub struct Verification {
    pub imza: Option<String>,
    pub surum_sabit: Option<String>,
}

impl Item {
    pub fn package(&self, method: Method) -> Option<&str> {
        self.kurulum.get(&method)?.as_deref()
    }

    /// What to type after installing with `method`. Windowed programs, drivers and extensions have nothing to type.
    pub fn program(&self, method: Method) -> Option<&str> {
        self.komutlar.get(&method)?.as_deref()
    }

    pub fn methods(&self) -> impl Iterator<Item = Method> + '_ {
        Method::ALL
            .into_iter()
            .filter(|&method| self.package(method).is_some())
    }

    /// The methods that can work on `distro`: another distribution's package manager is left out.
    pub fn methods_on(&self, distro: &Distro) -> impl Iterator<Item = Method> + '_ {
        let own = distro.manager();
        let foreign =
            move |method| matches!(method, Method::Apt | Method::Dnf | Method::Pacman) && own != Some(method);
        self.methods().filter(move |&method| !foreign(method))
    }

    pub fn supports(&self, distro: &Distro) -> bool {
        self.dagitimlar.contains(&distro.family)
    }

    pub fn category_name(&self) -> &'static str {
        CATEGORIES
            .iter()
            .find(|(id, _)| *id == self.kategori)
            .map_or("", |(_, name)| name)
    }

    /// Whether this driver is for a device that this computer has.
    pub fn fits(&self, hardware: &Hardware) -> bool {
        self.donanim.iter().any(|pattern| hardware.has(pattern))
    }

    /// Everything wrong with the values, so that a contributor can fix it in one go.
    fn problems(&self, file: &str) -> Vec<String> {
        let mut found = Vec::new();
        let mut check = |ok: bool, text: String| {
            if !ok {
                found.push(text);
            }
        };
        check(
            is_name(&self.id),
            format!("id: \"{}\" yalnızca a-z, 0-9 ve - içerebilir", clean(&self.id)),
        );
        check(
            file.strip_suffix(".json") == Some(&self.id),
            format!("id: \"{}\" dosya adıyla aynı olmalı ({file})", clean(&self.id)),
        );
        let texts = [
            ("ad", &self.ad),
            ("aciklama", &self.aciklama),
            ("dil", &self.dil),
            ("lisans", &self.lisans),
        ];
        for (field, text) in texts
            .into_iter()
            .chain(self.etiketler.iter().map(|tag| ("etiketler", tag)))
        {
            check(!text.trim().is_empty(), format!("{field}: boş olamaz"));
            check(
                is_plain(text),
                format!("{field}: denetim veya görünmez karakter içeriyor"),
            );
        }
        check(
            !self.category_name().is_empty(),
            format!(
                "kategori: \"{}\" bilinmiyor. Seçenekler: {}",
                clean(&self.kategori),
                CATEGORIES.map(|(id, _)| id).join(", ")
            ),
        );
        match (self.kaynak.tur.as_str(), &self.kaynak.repo, &self.kaynak.adres) {
            ("github", Some(repo), None) => check(
                is_repo(repo),
                "kaynak.repo: \"sahip/depo\" biçiminde olmalı".into(),
            ),
            ("web", None, Some(address)) => check(
                is_address(address),
                "kaynak.adres: https:// ile başlayan düz bir adres olmalı".into(),
            ),
            _ => check(
                false,
                "kaynak: tur \"github\" ise yalnızca repo, \"web\" ise yalnızca adres yazılır".into(),
            ),
        }
        check(
            self.methods().next().is_some(),
            "kurulum: en az bir paket yöneticisi gerekli".into(),
        );
        for method in self.methods() {
            let package = self.package(method).unwrap_or_default();
            check(
                method.accepts(package),
                format!(
                    "kurulum.{method}: \"{}\" geçerli bir paket adı değil",
                    clean(package)
                ),
            );
        }
        for (method, program) in &self.komutlar {
            let Some(program) = program else { continue };
            check(
                Method::Apt.accepts(program),
                format!(
                    "komutlar.{method}: \"{}\" geçerli bir komut adı değil",
                    clean(program)
                ),
            );
            check(
                self.package(*method).is_some(),
                format!("komutlar.{method}: kurulumda bu yöntem yok"),
            );
        }
        for pattern in &self.donanim {
            check(
                Hardware::is_pattern(pattern),
                format!(
                    "donanim: \"{}\" pci:SATICI:SINIF veya cpu:SATICI biçiminde olmalı",
                    clean(pattern)
                ),
            );
        }
        check(
            !self.dagitimlar.is_empty(),
            "dagitimlar: en az bir dağıtım gerekli".into(),
        );
        for name in &self.dagitimlar {
            check(
                Distro::FAMILIES.contains(&name.as_str()),
                format!(
                    "dagitimlar: \"{}\" bilinmiyor. Seçenekler: {}",
                    clean(name),
                    Distro::FAMILIES.join(", ")
                ),
            );
        }
        check(
            is_date(&self.guncelleme_tarihi),
            "guncelleme_tarihi: YYYY-AA-GG biçiminde olmalı".into(),
        );
        match &self.dogrulama.surum_sabit {
            Some(version) => check(
                is_version(version),
                "dogrulama.surum_sabit: 1.2.3 biçiminde tam sürüm olmalı".into(),
            ),
            None => check(
                !self.methods().any(Method::is_pinned),
                "dogrulama.surum_sabit: cargo, npm ve pipx ile kurulan öğede sürüm sabitlemek zorunlu".into(),
            ),
        }
        found
    }
}

/// What to show. Empty fields let everything through.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filter {
    /// Primary languages; any of them is enough.
    pub languages: Vec<String>,
    /// A category's name in the files.
    pub category: Option<String>,
    /// Words that all have to appear in the name, description or tags.
    pub search: String,
}

/// A file that cannot be used, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogProblem {
    pub file: String,
    pub reasons: Vec<String>,
}

impl fmt::Display for CatalogProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", clean(&self.file))?;
        self.reasons
            .iter()
            .try_for_each(|reason| write!(f, "\n  - {reason}"))
    }
}

#[derive(Debug, Clone, Default)]
pub struct Catalog {
    items: Vec<Item>,
}

impl Catalog {
    /// Items as the signed update carries them.
    pub(crate) fn from_items(items: Vec<serde_json::Value>) -> Result<Self, Vec<CatalogProblem>> {
        Self::from_files(items.into_iter().map(|item| {
            let id = item["id"].as_str().unwrap_or("?").to_owned();
            (format!("{id}.json"), item.to_string())
        }))
    }

    /// The catalog this program was built with. A test keeps it free of problems.
    pub fn built_in() -> Result<Self, Vec<CatalogProblem>> {
        Self::from_files(
            built_in::FILES
                .iter()
                .map(|&(name, text)| (name.to_owned(), text.to_owned())),
        )
    }

    pub fn from_folder(folder: &Path) -> Result<Self, Vec<CatalogProblem>> {
        let problem = |file: &Path, error: &std::io::Error| CatalogProblem {
            file: file.display().to_string(),
            reasons: vec![format!("okunamadı: {error}")],
        };
        let mut files = Vec::new();
        let entries = fs::read_dir(folder).map_err(|error| vec![problem(folder, &error)])?;
        for entry in entries {
            let path = entry.map_err(|error| vec![problem(folder, &error)])?.path();
            if path.extension().is_some_and(|extension| extension == "json") {
                let text = fs::read_to_string(&path).map_err(|error| vec![problem(&path, &error)])?;
                files.push((
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                    text,
                ));
            }
        }
        if files.is_empty() {
            let reasons = vec!["klasörde .json dosyası yok".into()];
            return Err(vec![CatalogProblem {
                file: folder.display().to_string(),
                reasons,
            }]);
        }
        Self::from_files(files)
    }

    pub fn from_files(
        files: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Self, Vec<CatalogProblem>> {
        let (mut items, mut problems) = (Vec::new(), Vec::new());
        for (file, text) in files {
            let reasons = match serde_json::from_str::<Item>(&text) {
                Ok(item) => {
                    let reasons = item.problems(&file);
                    if reasons.is_empty() {
                        items.push(item);
                    }
                    reasons
                }
                Err(error) => vec![explain(&error)],
            };
            if !reasons.is_empty() {
                problems.push(CatalogProblem { file, reasons });
            }
        }
        items.sort_by(|a: &Item, b| a.id.cmp(&b.id));
        if let Some(twice) = items.windows(2).find(|pair| pair[0].id == pair[1].id) {
            let reasons = vec!["aynı id iki kez var".into()];
            problems.push(CatalogProblem {
                file: format!("{}.json", twice[0].id),
                reasons,
            });
        }
        problems.sort_by(|a, b| a.file.cmp(&b.file));
        if problems.is_empty() {
            Ok(Self { items })
        } else {
            Err(problems)
        }
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }

    pub fn get(&self, id: &str) -> Result<&Item, Error> {
        let id = id.to_lowercase();
        self.items
            .iter()
            .find(|item| item.id == id)
            .ok_or_else(|| Error::UnknownItem(clean(&id)))
    }

    pub fn find(&self, filter: &Filter) -> Vec<&Item> {
        let languages: BTreeSet<String> = filter.languages.iter().map(|name| language_key(name)).collect();
        let words: Vec<String> = filter.search.split_whitespace().map(fold).collect();
        self.items
            .iter()
            .filter(|item| languages.is_empty() || languages.contains(&language_key(&item.dil)))
            .filter(|item| {
                filter
                    .category
                    .as_ref()
                    .is_none_or(|category| *category == item.kategori)
            })
            .filter(|item| {
                let text = fold(&format!(
                    "{} {} {}",
                    item.id,
                    item.aciklama,
                    item.etiketler.join(" ")
                ));
                words.iter().all(|word| text.contains(word))
            })
            .collect()
    }

    /// Every primary language with its number of items, the most common first.
    pub fn languages(&self) -> Vec<(&str, usize)> {
        let mut counts = BTreeMap::new();
        for item in &self.items {
            *counts.entry(item.dil.as_str()).or_insert(0) += 1;
        }
        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
        counts
    }
}

fn language_key(name: &str) -> String {
    match name.trim().to_lowercase().as_str() {
        "golang" => "go".into(),
        "py" => "python".into(),
        "rs" => "rust".into(),
        other => other.into(),
    }
}

/// Lowercase without Turkish dots, so that "gorsel" finds "Görsel" and "ISTATISTIK" finds "istatistik".
pub fn fold(text: &str) -> String {
    let plain = |c: char| match c {
        'ı' | 'İ' | 'I' => 'i',
        'ğ' | 'Ğ' => 'g',
        'ü' | 'Ü' => 'u',
        'ş' | 'Ş' => 's',
        'ö' | 'Ö' => 'o',
        'ç' | 'Ç' => 'c',
        other => other,
    };
    text.chars().map(plain).flat_map(char::to_lowercase).collect()
}

/// An item's name: lowercase letters, digits and inner hyphens.
fn is_name(text: &str) -> bool {
    let good = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    let edge = |c: Option<char>| c.is_some_and(|c| c != '-');
    text.len() <= 64 && text.chars().all(good) && edge(text.chars().next()) && edge(text.chars().last())
}

fn is_address(text: &str) -> bool {
    text.strip_prefix("https://").is_some_and(|rest| {
        rest.len() < 200
            && rest.starts_with(|c: char| c.is_ascii_alphanumeric())
            && rest
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c))
    })
}

fn is_version(text: &str) -> bool {
    let parts: Vec<_> = text.split('.').collect();
    (2..=4).contains(&parts.len())
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
}

fn is_date(text: &str) -> bool {
    let part = |range| text.get(range).and_then(|part: &str| part.parse::<u32>().ok());
    text.len() == 10
        && text.chars().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                c == '-'
            } else {
                c.is_ascii_digit()
            }
        })
        && part(5..7).is_some_and(|month| (1..=12).contains(&month))
        && part(8..10).is_some_and(|day| (1..=31).contains(&day))
}

fn is_repo(text: &str) -> bool {
    let good = |part: &str| {
        !part.is_empty()
            && !part.starts_with('.')
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    };
    text.split_once('/')
        .is_some_and(|(owner, name)| good(owner) && good(name))
}

/// Control characters could steer the terminal, invisible ones could turn text around.
fn is_plain(text: &str) -> bool {
    !text.chars().any(|c| {
        c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
    })
}

/// Text from outside, made safe to show.
pub(crate) fn clean(text: &str) -> String {
    text.chars()
        .map(|c| {
            if is_plain(c.encode_utf8(&mut [0; 4])) {
                c
            } else {
                '\u{fffd}'
            }
        })
        .collect()
}

/// serde speaks English; contributors read Turkish.
fn explain(error: &serde_json::Error) -> String {
    let full = error.to_string();
    let text = full.split(" at line ").next().unwrap_or(&full);
    let quoted = text.split('`').nth(1).unwrap_or_default();
    let what = if !error.is_data() {
        "JSON yazımı bozuk (eksik virgül, tırnak veya parantez olabilir)".to_owned()
    } else if text.starts_with("missing field") {
        format!("zorunlu alan eksik: {quoted}")
    } else if text.starts_with("unknown field") {
        format!("bilinmeyen alan: {quoted}")
    } else if text.starts_with("unknown variant") {
        format!(
            "bilinmeyen değer: {quoted}. Seçenekler: {}",
            Method::ALL.map(Method::name).join(", ")
        )
    } else if text.starts_with("duplicate field") {
        format!("alan iki kez yazılmış: {quoted}")
    } else if let Some((got, wanted)) = text
        .strip_prefix("invalid type: ")
        .and_then(|t| t.split_once(", expected "))
    {
        format!(
            "yanlış türde değer: {} verildi, {} bekleniyor",
            type_name(got),
            type_name(wanted)
        )
    } else {
        text.to_owned()
    };
    clean(&format!(
        "satır {}, sütun {}: {what}",
        error.line(),
        error.column()
    ))
}

fn type_name(serde_name: &str) -> &str {
    let kind = |word| serde_name.contains(word);
    match () {
        () if kind("null") => "boş değer (null)",
        () if kind("integer") || kind("floating") => "sayı",
        () if kind("boolean") => "true/false",
        () if kind("sequence") => "liste [ ]",
        () if kind("string") => "metin",
        () if kind("map") || kind("struct") => "nesne { }",
        () => serde_name,
    }
}
