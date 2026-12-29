use foxcenter_core::{Catalog, Error, Updates};
use std::{fs, path::PathBuf};

const REAL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs");
/// Two items as number 999, signed with a key that exists for this test only.
const TEST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");

/// As if the commands had just fetched the files of `from`.
fn fetched(name: &str, from: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("update")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("inen")).unwrap();
    for file in ["katalog.json", "katalog.json.minisig"] {
        fs::copy(format!("{from}/{file}"), folder.join("inen").join(file)).unwrap();
    }
    folder
}

fn with_test_key(folder: PathBuf) -> Updates {
    let key = fs::read_to_string(format!("{TEST}/test.pub")).unwrap();
    Updates::with_key(folder, key.trim().lines().last().unwrap())
}

fn why(result: Result<(u64, usize), Error>) -> String {
    result.unwrap_err().to_string()
}

#[test]
fn the_published_catalog_is_signed_and_is_the_built_in_one() {
    let text = fs::read_to_string(format!("{REAL}/katalog.json")).unwrap();
    let published: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(published["surum"], Updates::built_in_version());
    let ids: Vec<_> = published["ogeler"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["id"].as_str().unwrap())
        .collect();
    let mut wanted: Vec<_> = Catalog::built_in()
        .unwrap()
        .items()
        .iter()
        .map(|item| item.id.clone())
        .collect();
    wanted.sort();
    let mut ids: Vec<_> = ids.into_iter().map(String::from).collect();
    ids.sort();
    assert_eq!(ids, wanted, "run tools/sign.sh catalog");
    // A good signature gets as far as the question whether it is newer.
    let answer = why(Updates::new(fetched("real", REAL)).accept());
    assert!(answer.contains("zaten güncel"), "{answer}");
}

#[test]
fn a_newer_signed_catalog_is_used_until_it_is_forgotten() {
    let updates = with_test_key(fetched("newer", TEST));
    assert_eq!(updates.accept(), Ok((999, 2)));
    assert_eq!(updates.load().unwrap().items().len(), 2);
    updates.forget().unwrap();
    assert_eq!(
        updates.load().unwrap().items().len(),
        Catalog::built_in().unwrap().items().len()
    );
}

#[test]
fn one_changed_byte_or_another_key_is_refused() {
    let folder = fetched("changed", TEST);
    let file = folder.join("inen/katalog.json");
    fs::write(
        &file,
        fs::read_to_string(&file).unwrap().replace("\"jq\"", "\"jk\""),
    )
    .unwrap();
    assert!(why(with_test_key(folder).accept()).contains("imza geçerli değil"));
    assert!(why(Updates::new(fetched("other_key", TEST)).accept()).contains("imza geçerli değil"));
}

#[test]
fn a_kept_catalog_that_was_edited_later_is_ignored() {
    let folder = fetched("edited", TEST);
    let updates = with_test_key(folder.clone());
    updates.accept().unwrap();
    let file = folder.join("katalog.json");
    fs::write(
        &file,
        fs::read_to_string(&file)
            .unwrap()
            .replace("\"apt\":\"jq\"", "\"apt\":\"kotu\""),
    )
    .unwrap();
    assert_eq!(updates.current_version(), Updates::built_in_version());
    assert!(updates.load().unwrap().items().len() > 2);
}

#[test]
fn the_same_catalog_twice_is_not_news() {
    let folder = fetched("twice", TEST);
    let updates = with_test_key(folder.clone());
    updates.accept().unwrap();
    fs::create_dir_all(folder.join("inen")).unwrap();
    for file in ["katalog.json", "katalog.json.minisig"] {
        fs::copy(format!("{TEST}/{file}"), folder.join("inen").join(file)).unwrap();
    }
    assert!(why(updates.accept()).contains("zaten güncel"));
}
