//! Turns the locale catalogs (`locales/<lang>.json`) into static Rust tables at compile time
//! (CamCraftLabs#1107). The plugin runs in SolidCraft on a counted budget: the `design.changed`
//! listener on half of a fixed fuel (CamCraftLabs#566) and `describe` on a fixed fuel
//! (CamCraftLabs#384), so no JSON is parsed while the plugin runs. The JSON files stay the one
//! source of the texts; `src/text.rs` includes the tables this writes to `$OUT_DIR`.
//! Provenance: our own code.

use std::fmt::Write as _;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut langs: Vec<(String, String)> = Vec::new();
    for entry in std::fs::read_dir(&dir)? {
        let path = entry?.path();
        if path.extension().and_then(|s| s.to_str()) == Some("json") {
            let lang = path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or_else(|| format!("{}: no language name", path.display()))?
                .to_string();
            langs.push((lang, std::fs::read_to_string(&path)?));
        }
    }
    if langs.is_empty() {
        return Err(format!("{}: no catalog", dir.display()).into());
    }
    langs.sort();

    let mut out = String::new();
    out.push_str("// Generated from locales/*.json by build.rs. Do not edit.\n\n");
    for (lang, text) in &langs {
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| format!("locales/{lang}.json: {e}"))?;
        let object = value
            .as_object()
            .ok_or_else(|| format!("locales/{lang}.json: not an object"))?;
        let mut entries: Vec<(&str, &str)> = Vec::with_capacity(object.len());
        for (id, text) in object {
            let text = text
                .as_str()
                .ok_or_else(|| format!("locales/{lang}.json: {id} is not a text"))?;
            entries.push((id.as_str(), text));
        }
        entries.sort_unstable_by_key(|(id, _)| *id);
        writeln!(
            out,
            "pub(crate) const {}: &[(&str, &str)] = &[",
            const_name(lang)
        )?;
        for (id, text) in &entries {
            writeln!(out, "    ({id:?}, {text:?}),")?;
        }
        out.push_str("];\n\n");
    }
    // Public so the API documents the languages the tables cover (src/text.rs tests check it).
    write!(
        out,
        "/// The languages with a table, in file order (the tables are sorted by id).\npub const GENERATED_LANGS: &[&str] = &["
    )?;
    for (i, (lang, _)) in langs.iter().enumerate() {
        write!(out, "{}{lang:?}", if i == 0 { "" } else { ", " })?;
    }
    out.push_str("];\n");
    std::fs::write(
        std::path::Path::new(&std::env::var("OUT_DIR")?).join("locales_generated.rs"),
        out,
    )?;
    Ok(())
}

/// The name of the generated table of one language: `zh-CN` gives `GENERATED_ZH_CN`.
fn const_name(lang: &str) -> String {
    format!(
        "GENERATED_{}",
        lang.chars()
            .map(|c| if c == '-' { '_' } else { c })
            .flat_map(char::to_uppercase)
            .collect::<String>()
    )
}
