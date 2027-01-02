//! `machinability make <file>` (CamCraftLabs#1295): the Make it page as text, JSON or HTML.
//! Provenance: our own CLI.

use super::options::{Coolants, setting};
use super::{needs_value, unknown_argument, unknown_format};
use machinability::text::{t, tf};
use machinability::worksheet::{self, Answers, page, words};
use machinability::{Settings, reader};

fn answer(option: &str, value: &str) -> Result<Option<bool>, String> {
    match value {
        "yes" => Ok(Some(true)),
        "no" => Ok(Some(false)),
        _ => Err(tf("worksheet.answer", &[("option", &option)])),
    }
}

pub fn run(args: &[String]) -> Result<(), String> {
    let mut s = Settings::default();
    let mut coolants = Coolants::default();
    let (mut file, mut format, mut why) = (None, None, false);
    let mut answers = Answers::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or_else(|| needs_value(name));
        if setting(a, &mut val, &mut s, &mut coolants)? {
            continue;
        }
        match a.as_str() {
            "--load" => answers.load = answer(a, &val(a)?)?,
            "--wet" => answers.wet = answer(a, &val(a)?)?,
            "--slide" => answers.slide = answer(a, &val(a)?)?,
            "--why" => why = true,
            "--format" => format = Some(val(a)?),
            f if !f.starts_with("--") && file.is_none() => file = Some(f.to_string()),
            other => return Err(unknown_argument(other)),
        }
    }
    let is_material = |a: &String| a == "--material" || a.starts_with("--material=");
    if answers.any() && args.iter().any(is_material) {
        return Err(t("worksheet.answer_and_material").into());
    }
    coolants.apply(&mut s);
    let file = file.ok_or(t("worksheet.usage"))?;
    let name = std::path::Path::new(&file).file_name();
    let name = name.map_or(file.clone(), |n| n.to_string_lossy().into_owned());
    // The heading names the part and not the kind of its file.
    let name = name.split('.').next().unwrap_or(&name).to_string();
    let sheet = worksheet::make(&name, &reader::load(&file)?, &s, &answers)?;
    match format.as_deref().unwrap_or("text") {
        "json" => {
            let json = serde_json::to_string_pretty(&sheet).map_err(|e| e.to_string())?;
            println!("{json}");
        }
        // The CLI writes English only, so the page carries no machine-translation notice.
        "html" => print!("{}", page::html(&sheet, None)),
        "text" => print!("{}", words::text(&sheet, why)),
        other => return Err(unknown_format(other)),
    }
    Ok(())
}
