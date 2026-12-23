//! The command line that a variable such as `MACHINABILITY_SOLIDCRAFT` holds, as a program and its
//! arguments. Provenance: our own code.

use std::path::Path;
use std::process::Command;

/// The command that the variable `name` holds, or `None` when it is not set or blank.
pub fn from_env(name: &str) -> Option<Command> {
    let line = std::env::var(name).ok()?;
    let mut words = words(&line, |p| Path::new(p).is_file()).into_iter();
    let mut command = Command::new(words.next()?);
    command.args(words);
    Some(command)
}

/// The words of `line`. A line that is the path of a file is one word, so a program in
/// `C:\Program Files` or under a user name with a space needs no quotes (CamCraftLabs#1132). Else
/// the words are split on spaces, and `"..."` keeps its spaces. A `\` is a plain character: it
/// separates the folders of a Windows path.
fn words(line: &str, is_file: impl Fn(&str) -> bool) -> Vec<String> {
    let line = line.trim();
    if is_file(line) {
        return vec![line.to_string()];
    }
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quoted = false;
    for c in line.chars() {
        if c == '"' {
            quoted = !quoted;
            // `""` is an empty argument, not nothing.
            word.get_or_insert_default();
        } else if c.is_whitespace() && !quoted {
            words.extend(word.take());
        } else {
            word.get_or_insert_default().push(c);
        }
    }
    words.extend(word);
    words
}

#[cfg(test)]
#[path = "command_tests.rs"]
mod tests;
