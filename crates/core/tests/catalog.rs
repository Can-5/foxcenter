use foxcenter_core::Catalog;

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

#[test]
fn built_in_catalog_is_valid_and_has_20_to_30_items() {
    let catalog = Catalog::built_in().unwrap_or_else(|problems| panic!("{problems:#?}"));
    assert!((20..=30).contains(&catalog.items().len()));
    assert!(
        catalog
            .items()
            .iter()
            .all(|item| item.kategori == "gelistirici-araclari")
    );
}

#[test]
fn language_filter_goes_by_the_primary_language() {
    let catalog = Catalog::built_in().unwrap();
    let count = |names: &[&str]| {
        catalog
            .in_languages(&names.iter().map(|&name| name.to_owned()).collect::<Vec<_>>())
            .len()
    };
    let rust = catalog.in_languages(&["rust".into()]);
    assert!(rust.iter().all(|item| item.dil == "Rust") && rust.len() > 10);
    assert_eq!(count(&["RUST"]), rust.len());
    assert_eq!(count(&["rust", "golang"]), rust.len() + count(&["Go"]));
    assert_eq!(count(&["cobol"]), 0);
    assert_eq!(count(&[]), catalog.items().len());
    assert_eq!(catalog.languages()[0], ("Rust", rust.len()));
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
        "RG",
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
