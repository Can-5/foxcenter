use foxcenter_core::{CATEGORIES, Catalog, Distro, Filter, Method};

fn ripgrep() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../catalog/ripgrep.json")).unwrap()
}

/// Loads one changed copy of ripgrep.json and returns the complaint.
fn complaint(from: &str, to: &str) -> String {
    let text = ripgrep();
    assert!(text.contains(from), "the test is out of date: {from}");
    let files = [("ripgrep.json".to_owned(), text.replacen(from, to, 1))];
    Catalog::from_files(files).expect_err("the broken entry was accepted")[0].to_string()
}

fn languages(names: &[&str]) -> Filter {
    Filter {
        languages: names.iter().map(|&name| name.into()).collect(),
        ..Filter::default()
    }
}

#[test]
fn built_in_catalog_is_valid_and_fills_every_category() {
    let catalog = Catalog::built_in().unwrap_or_else(|problems| panic!("{problems:#?}"));
    for (id, name) in CATEGORIES {
        let filter = Filter {
            category: Some(id.into()),
            ..Filter::default()
        };
        assert!(catalog.find(&filter).len() >= 5, "{name}");
    }
    for family in Distro::FAMILIES {
        let distro = Distro::named(family).unwrap();
        for item in catalog.items().iter().filter(|item| item.supports(&distro)) {
            let own = distro.manager().unwrap();
            let usable =
                |method| method == own || !matches!(method, Method::Apt | Method::Dnf | Method::Pacman);
            assert!(
                item.methods().any(usable),
                "{} claims {family} without a way to install",
                item.id
            );
        }
    }
}

#[test]
fn drivers_name_their_hardware() {
    let catalog = Catalog::built_in().unwrap();
    assert!(
        catalog
            .items()
            .iter()
            .all(|item| (item.kategori == "suruculer") != item.donanim.is_empty())
    );
}

#[test]
fn language_filter_goes_by_the_primary_language() {
    let catalog = Catalog::built_in().unwrap();
    let count = |names: &[&str]| catalog.find(&languages(names)).len();
    let rust = catalog.find(&languages(&["rust"]));
    assert!(rust.iter().all(|item| item.dil == "Rust") && rust.len() > 10);
    assert_eq!(count(&["RUST"]), rust.len());
    assert_eq!(count(&["rust", "golang"]), rust.len() + count(&["Go"]));
    assert_eq!(count(&["cobol"]), 0);
    assert_eq!(count(&[]), catalog.items().len());
    assert_eq!(catalog.languages()[0], ("Rust", rust.len()));
}

#[test]
fn search_ignores_turkish_letters_and_joins_with_the_other_filters() {
    let catalog = Catalog::built_in().unwrap();
    let ids = |filter: Filter| {
        catalog
            .find(&filter)
            .iter()
            .map(|item| item.id.clone())
            .collect::<Vec<_>>()
    };
    let search = |text: &str| Filter {
        search: text.into(),
        ..Filter::default()
    };
    assert!(ids(search("goruntuleme")).contains(&"bat".to_owned()));
    assert_eq!(ids(search("GÖRÜNTÜLEME")), ids(search("goruntuleme")));
    assert_eq!(ids(search("metin arama klasör")), ["ripgrep"]);
    let both = Filter {
        category: Some("yapay-zeka-araclari".into()),
        ..languages(&["rust"])
    };
    assert!(ids(both.clone()).contains(&"codex".to_owned()) && !ids(both).contains(&"ripgrep".to_owned()));
    assert!(ids(search("yokböyleşey")).is_empty());
}

#[test]
fn broken_entries_are_explained_in_turkish() {
    let cases = [
        ("\"dil\": \"Rust\",", "", "zorunlu alan eksik: dil"),
        (
            "\"dil\": \"Rust\",",
            "\"dil\": \"Rust\", \"renk\": 1,",
            "bilinmeyen alan: renk",
        ),
        (
            "\"dil\": \"Rust\",",
            "\"dil\": \"Rust\", \"dil\": \"Go\",",
            "iki kez yazılmış: dil",
        ),
        (
            "\"dil\": \"Rust\"",
            "\"dil\": 5",
            "sayı verildi, metin bekleniyor",
        ),
        ("\"dil\": \"Rust\",", "\"dil\": \"Rust\"", "JSON yazımı bozuk"),
        ("\"dil\": \"Rust\"", "\"dil\": \" \"", "dil: boş olamaz"),
        (
            "\"dil\": \"Rust\"",
            "\"dil\": \"\\u001b[31mRust\"",
            "görünmez karakter",
        ),
        (
            "\"dil\": \"Rust\"",
            "\"dil\": \"\\u202eRust\"",
            "görünmez karakter",
        ),
        (
            "gelistirici-araclari",
            "oyunlar",
            "kategori: \"oyunlar\" bilinmiyor",
        ),
        ("\"16.0.0\"", "null", "sürüm sabitlemek zorunlu"),
        ("\"16.0.0\"", "\"^16\"", "tam sürüm olmalı"),
        ("\"2026-12-29\"", "\"2026-13-01\"", "YYYY-AA-GG"),
        ("\"debian\"", "\"windows\"", "\"windows\" bilinmiyor"),
        ("BurntSushi/ripgrep", "https://kotu.example/x", "sahip/depo"),
        ("\"tur\": \"github\"", "\"tur\": \"web\"", "yalnızca adres"),
        ("\"dnf\"", "\"snap\"", "bilinmeyen değer: snap"),
        (
            "\"id\": \"ripgrep\"",
            "\"id\": \"rg\"",
            "dosya adıyla aynı olmalı",
        ),
    ];
    for (from, to, wanted) in cases {
        let text = complaint(from, to);
        assert!(text.contains(wanted), "{text}\ndoes not say: {wanted}");
    }
    assert!(complaint("\"dil\": \"Rust\"", "\"dil\": 5").contains("satır 10"));
}

#[test]
fn each_manager_has_its_own_kind_of_name() {
    let answer = |method: &str, name: &str| {
        let old = format!("\"{method}\": \"ripgrep\"");
        let new = format!("\"{method}\": \"{name}\"");
        let mut text = ripgrep().replacen(&old, &new, 1);
        if !text.contains(&new) {
            text = text.replacen("\"kurulum\": {", &format!("\"kurulum\": {{ {new},"), 1);
        }
        Catalog::from_files([("ripgrep.json".to_owned(), text)]).is_ok()
    };
    assert!(answer("npm", "@scope/name") && answer("npm", "plain") && answer("flatpak", "org.gimp.GIMP"));
    for (method, name) in [
        ("npm", "@scope"),
        ("npm", "@a/b/c"),
        ("npm", "git+https://x.y/z"),
        ("npm", "../x"),
        ("pipx", "a @ https://x.y"),
        ("pipx", "a[b]"),
        ("flatpak", "gimp"),
        ("flatpak", "org..x"),
        ("dnf", "/usr/bin/x"),
        ("dnf", "@group"),
        ("cargo", "a.b"),
    ] {
        assert!(!answer(method, name), "{method} {name}");
    }
}

#[test]
fn package_names_cannot_smuggle_options_or_commands() {
    for name in [
        "-oAPT::x=y",
        "--root",
        "a b",
        "a;b",
        "$(a)",
        "a|b",
        "ripgrep-",
        "g++",
        "rip.*",
        "../x",
        "",
        "a+",
    ] {
        let text = complaint("\"apt\": \"ripgrep\"", &format!("\"apt\": \"{name}\""));
        assert!(text.contains("geçerli bir paket adı değil"), "{name}: {text}");
    }
}

#[test]
fn every_problem_of_an_entry_is_listed_at_once() {
    let text = ripgrep().replace("\"Rust\"", "\"\"").replace("16.0.0", "x");
    let problems = Catalog::from_files([("ripgrep.json".into(), text)]).unwrap_err();
    assert_eq!(problems[0].reasons.len(), 2);
}

#[test]
fn a_folder_without_entries_is_a_problem() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    assert!(
        Catalog::from_folder(&folder).unwrap_err()[0]
            .to_string()
            .contains(".json dosyası yok")
    );
    assert!(
        Catalog::from_folder(&folder.join("yok")).unwrap_err()[0]
            .to_string()
            .contains("okunamadı")
    );
}
