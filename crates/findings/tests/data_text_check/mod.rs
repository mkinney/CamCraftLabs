//! The checks of one kind of data file (CamCraftLabs#711), shared by the tests of the crates that
//! read data files with texts (`#[path]`, as plugin-panel's code_text): every text field is
//! classified, English reads the file as it is, and each id reaches the place where the code
//! reads its text.
//! Provenance: our own tests.

use findings::catalog::Catalogs;
use findings::data_text::DataTexts;
use serde::de::DeserializeOwned;
use std::fmt::Debug;
use std::path::Path;

/// The files of `dir` (relative to the repository) whose names end with `.json`, as (the name
/// without `.json`, the text), sorted by name.
pub fn files_of(dir: &str) -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(dir);
    let mut out: Vec<(String, String)> = std::fs::read_dir(&dir)
        .expect("data directory")
        .map(|e| e.expect("entry").path())
        .filter_map(|p| {
            let name = p.file_name()?.to_str()?.strip_suffix(".json")?.to_string();
            Some((name, std::fs::read_to_string(&p).expect("data file")))
        })
        .collect();
    out.sort();
    assert!(!out.is_empty(), "no files in {}", dir.display());
    out
}

/// The file `path` (relative to the repository) as ("", the text): a file that is one table.
pub fn file(path: &str) -> Vec<(String, String)> {
    let at = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    vec![(
        String::new(),
        std::fs::read_to_string(at).expect("data file"),
    )]
}

/// Every shown text of `files` of the kind `texts`, as (id, English).
pub fn english_of(texts: &DataTexts, files: &[(String, String)]) -> Vec<(String, String)> {
    files
        .iter()
        .flat_map(|(key, json)| texts.english(key, json).expect("json"))
        .collect()
}

/// What is wrong with `catalogs` when the ids of another language may also be the ids of `data`
/// ([`Catalogs::problems_with`]), and an id that two different data texts share (two items of a
/// list with the same texts share their ids, and one translation serves both).
pub fn catalog_problems(catalogs: &Catalogs, data: &[(String, String)]) -> Vec<String> {
    let mut out = catalogs.problems_with(data);
    let mut ids: Vec<&(String, String)> = data.iter().collect();
    ids.sort_unstable();
    ids.dedup();
    for pair in ids.windows(2).filter(|p| p[0].0 == p[1].0) {
        out.push(format!("two data texts have the id {}", pair[0].0));
    }
    out
}

/// `catalogs` with one more language `tag` that has the one text `id`.
pub fn with_language(catalogs: &Catalogs, tag: &'static str, id: &str, text: &str) -> Catalogs {
    let id: &'static str = Box::leak(id.to_string().into_boxed_str());
    let text: &'static str = Box::leak(text.to_string().into_boxed_str());
    let entries: findings::catalog::Entries = Box::leak(vec![(id, text)].into_boxed_slice());
    let mut others = catalogs.others.to_vec();
    others.push((tag, entries));
    Catalogs {
        english: catalogs.english,
        others: Box::leak(others.into_boxed_slice()),
    }
}

/// The mark that stands for the text `id` in the test language `zz`.
fn mark(id: &str) -> String {
    format!("@@{id}@@")
}

/// What is wrong with the kind `texts` on `files`: a text field in no list, an English reading
/// that differs from the file, an id whose text the code does not read where the file has it, or
/// an English text that stays when every id is translated. Empty when good.
pub fn problems<T: DeserializeOwned + Debug>(
    texts: &DataTexts,
    files: &[(String, String)],
) -> Vec<String> {
    let mut out = Vec::new();
    let mut all = Vec::new();
    for (key, json) in files {
        for field in texts.unclassified(json).expect("json") {
            out.push(format!(
                "{}.{key}: no list has the field {field}",
                texts.prefix
            ));
        }
        all.extend(texts.english(key, json).expect("json"));
    }
    let mut entries: Vec<(&'static str, &'static str)> = all
        .iter()
        .map(|(id, _)| {
            let id: &'static str = Box::leak(id.clone().into_boxed_str());
            (id, &*Box::leak(mark(id).into_boxed_str()))
        })
        .collect();
    entries.sort();
    let entries: &'static [(&'static str, &'static str)] = Box::leak(entries.into_boxed_slice());
    let others: &'static [(&'static str, findings::catalog::Entries)] =
        Box::leak(vec![("zz", entries)].into_boxed_slice());
    let marked = DataTexts {
        catalogs: Catalogs {
            english: texts.catalogs.english,
            others,
        },
        ..*texts
    };
    for (key, json) in files {
        let plain: T = serde_json::from_str(json).expect("the file as it is");
        let english: T = texts.parse("en", key, json).expect("english");
        if format!("{plain:?}") != format!("{english:?}") {
            out.push(format!("{}.{key}: English is not the file", texts.prefix));
        }
        let zz: T = marked.parse("zz", key, json).expect("zz");
        let shown = format!("{zz:?}");
        for (id, text) in texts.english(key, json).expect("json") {
            if !shown.contains(&mark(&id)) {
                out.push(format!("{id}: the code does not read it"));
            }
            if shown.contains(&format!("{text:?}")) {
                out.push(format!("{id}: \"{text}\" stays English"));
            }
        }
    }
    out
}
