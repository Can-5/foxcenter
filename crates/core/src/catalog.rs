use crate::{Distro, Error, Method};
use serde::Deserialize;
use std::{collections::BTreeMap, collections::BTreeSet, fmt, fs, path::Path};

mod built_in {
    include!(concat!(env!("OUT_DIR"), "/catalog.rs"));
}

const CATEGORIES: [&str; 5] = [
    "suruculer",
    "gelistirici-araclari",
    "yapay-zeka-araclari",
    "mcp-sunuculari",
    "eklentiler",
];
const DISTROS: [&str; 4] = ["debian", "ubuntu", "fedora", "arch"];

/// One entry of the store. Field names are those of the JSON files.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: String,
    pub ad: String,
    pub aciklama: String,
    pub kategori: String,
    pub etiketler: Vec<String>,
    /// The primary language, as GitHub reports it.
    pub dil: String,
    pub kaynak: Source,
    pub kurulum: Packages,
    /// The program's name when it is installed: Debian calls `fd` `fdfind`.
    #[serde(default)]
    pub komutlar: Programs,
    pub dagitimlar: Vec<String>,
    pub lisans: String,
    pub guncelleme_tarihi: String,
    pub dogrulama: Verification,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub tur: String,
    pub repo: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Packages {
    pub apt: Option<String>,
    pub cargo: Option<String>,
    /// Accepted in files, not used before version 0.2.
    pub flatpak: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Programs {
    pub apt: Option<String>,
    pub cargo: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Verification {
    pub imza: Option<String>,
    pub surum_sabit: Option<String>,
}

impl Item {
    pub fn package(&self, method: Method) -> Option<&str> {
        match method {
            Method::Apt => self.kurulum.apt.as_deref(),
            Method::Cargo => self.kurulum.cargo.as_deref(),
        }
    }

    /// What to type after installing with `method`.
    pub fn program(&self, method: Method) -> &str {
        let program = match method {
            Method::Apt => &self.komutlar.apt,
            Method::Cargo => &self.komutlar.cargo,
        };
        program.as_deref().unwrap_or(&self.id)
    }

    pub fn methods(&self) -> impl Iterator<Item = Method> + '_ {
        Method::ALL
            .into_iter()
            .filter(|&method| self.package(method).is_some())
    }

    pub fn supports(&self, distro: &Distro) -> bool {
        self.dagitimlar.contains(&distro.family)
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
            CATEGORIES.contains(&self.kategori.as_str()),
            format!(
                "kategori: \"{}\" bilinmiyor. Seçenekler: {}",
                clean(&self.kategori),
                CATEGORIES.join(", ")
            ),
        );
        check(
            self.kaynak.tur == "github",
            "kaynak.tur: yalnızca \"github\" destekleniyor".into(),
        );
        check(
            is_repo(&self.kaynak.repo),
            "kaynak.repo: \"sahip/depo\" biçiminde olmalı".into(),
        );
        let kurulum = &self.kurulum;
        check(
            kurulum.apt.is_some() || kurulum.cargo.is_some(),
            "kurulum: apt veya cargo paketlerinden en az biri gerekli".into(),
        );
        for (field, name) in [("apt", &kurulum.apt), ("cargo", &kurulum.cargo)]
            .into_iter()
            .filter_map(|(f, n)| Some((f, n.as_ref()?)))
        {
            check(
                is_package(name),
                format!("kurulum.{field}: \"{}\" geçerli bir paket adı değil", clean(name)),
            );
        }
        for name in [&self.komutlar.apt, &self.komutlar.cargo].into_iter().flatten() {
            check(
                is_package(name),
                format!("komutlar: \"{}\" geçerli bir komut adı değil", clean(name)),
            );
        }
        check(
            !self.dagitimlar.is_empty(),
            "dagitimlar: en az bir dağıtım gerekli".into(),
        );
        for name in &self.dagitimlar {
            check(
                DISTROS.contains(&name.as_str()),
                format!(
                    "dagitimlar: \"{}\" bilinmiyor. Seçenekler: {}",
                    clean(name),
                    DISTROS.join(", ")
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
                kurulum.cargo.is_none(),
                "dogrulama.surum_sabit: cargo ile kurulan öğede sürüm sabitlemek zorunlu".into(),
            ),
        }
        found
    }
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

    /// Items whose primary language is one of `languages`. No language means every item.
    pub fn in_languages(&self, languages: &[String]) -> Vec<&Item> {
        let wanted: BTreeSet<String> = languages.iter().map(|name| language_key(name)).collect();
        self.items
            .iter()
            .filter(|item| wanted.is_empty() || wanted.contains(&language_key(&item.dil)))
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

/// Lowercase letters, digits and inner hyphens. No leading hyphen, so it can never be read as an option; no
/// trailing one, which apt reads as "remove"; no dot, which apt may read as a pattern.
fn is_name(text: &str) -> bool {
    let inner = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    !text.is_empty()
        && text.len() <= 64
        && text.chars().all(inner)
        && !text.starts_with('-')
        && !text.ends_with('-')
}

/// A package name may also hold an underscore, as crates do.
pub(crate) fn is_package(text: &str) -> bool {
    is_name(&text.replace('_', "a"))
}

fn is_version(text: &str) -> bool {
    let parts: Vec<_> = text.split('.').collect();
    parts.len() == 3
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
