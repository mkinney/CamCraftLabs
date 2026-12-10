//! The collaborator list a card checks counted reviews against
//! (CamCraftLabs#179), read from a file: a JSON list of logins, or the output
//! of `gh api repos/<owner>/<repo>/collaborators --paginate` (GitHub REST API,
//! "List repository collaborators": a list of user objects with a `login`).
//! The card itself does not call GitHub.

use serde_json::Value;

/// The logins of the file, lower-cased (GitHub logins are not case
/// sensitive). Accepts a list of strings, a list of objects with a `login`,
/// and several such lists one after another (what `--paginate` prints for
/// more than one page). An empty list is refused: it would make every review
/// uncounted without saying why.
pub fn parse(text: &str) -> Result<Vec<String>, String> {
    let mut logins = Vec::new();
    for page in serde_json::Deserializer::from_str(text).into_iter::<Value>() {
        let page = page.map_err(|e| format!("collaborators json: {e}"))?;
        let list = page
            .as_array()
            .ok_or("collaborators json: each page must be a JSON list")?;
        for item in list {
            let login = match item {
                Value::String(s) => s.as_str(),
                Value::Object(o) => o
                    .get("login")
                    .and_then(Value::as_str)
                    .ok_or("collaborators json: an object in the list has no string `login`")?,
                _ => {
                    return Err(
                        "collaborators json: each item must be a login or an object with a `login`"
                            .to_string(),
                    );
                }
            };
            let login = login.trim();
            if login.is_empty() {
                return Err("collaborators json: an empty login".to_string());
            }
            logins.push(login.to_ascii_lowercase());
        }
    }
    if logins.is_empty() {
        return Err("collaborators json: the list is empty".to_string());
    }
    logins.sort();
    logins.dedup();
    Ok(logins)
}

/// Whether `login` is in a list that [`parse`] returned.
pub fn contains(list: &[String], login: &str) -> bool {
    let l = login.to_ascii_lowercase();
    list.binary_search(&l).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_list_of_logins_is_read() {
        let l = parse(r#"["Rev1", "rev2", "rev1"]"#).unwrap();
        assert_eq!(l, vec!["rev1", "rev2"]);
        assert!(contains(&l, "REV1"));
        assert!(!contains(&l, "rev3"));
    }

    #[test]
    fn the_paginated_gh_api_output_is_read() {
        // Two pages of user objects, one after the other, as `--paginate`
        // prints them.
        let text = r#"[{"login":"owner","id":1,"permissions":{"admin":true}}]
[{"login":"rev1","id":2}]"#;
        let l = parse(text).unwrap();
        assert_eq!(l, vec!["owner", "rev1"]);
    }

    #[test]
    fn bad_files_are_refused() {
        for bad in [
            "",
            "[]",
            "{",
            r#"{"login":"a"}"#,
            "[1]",
            r#"[{"id":1}]"#,
            r#"[" "]"#,
        ] {
            assert!(parse(bad).is_err(), "{bad:?} was accepted");
        }
    }
}
