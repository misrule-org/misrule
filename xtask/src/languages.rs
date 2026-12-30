//! Imports the subtags we validate locales against from the IANA registry.

use std::collections::BTreeSet;
use std::{fs, path::Path, process::Command};

const REGISTRY: &str =
    "https://www.iana.org/assignments/language-subtag-registry/language-subtag-registry";
const OUTPUT: &str = "../crates/misrule-i18n/data/language-subtags.txt";

pub fn update() -> Result<(), String> {
    let download = Command::new("curl")
        .args(["--fail", "--silent", "--show-error", "--location", REGISTRY])
        .output()
        .map_err(|e| format!("could not start curl: {e}"))?;
    if !download.status.success() {
        return Err(String::from_utf8_lossy(&download.stderr).into_owned());
    }
    let registry = String::from_utf8(download.stdout).map_err(|e| e.to_string())?;

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(OUTPUT);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    fs::write(&path, import(&registry)?).map_err(|e| format!("{}: {e}", path.display()))
}

/// Turns the registry into sorted list with one subtag per line.
fn import(registry: &str) -> Result<String, String> {
    let mut records = registry.split("%%");
    let date = records
        .next()
        .and_then(|header| field(header, "File-Date"))
        .ok_or("this is not the IANA registry: it has no File-Date")?;

    let mut lines = BTreeSet::new();
    for record in records {
        let (Some(kind), Some(subtag)) = (field(record, "Type"), field(record, "Subtag")) else {
            continue; // Whole tags such as `i-klingon` have no subtag.
        };
        if matches!(kind, "language" | "script" | "region") {
            lines.extend(expand(subtag));
        }
    }

    let mut output = format!("# IANA Language Subtag Registry {date}\n");
    for line in lines {
        output.push_str(&line);
        output.push('\n');
    }
    Ok(output)
}

fn field<'a>(record: &'a str, name: &str) -> Option<&'a str> {
    record
        .lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(": "))
}

/// Expands private use ranges like `XA..XZ`, so the test locale `en-XA` is allowed.
fn expand(subtag: &str) -> Vec<String> {
    let Some((first, last)) = subtag.split_once("..") else {
        return vec![subtag.to_owned()];
    };
    let (prefix, from) = first.split_at(first.len() - 1);
    let (last_prefix, to) = last.split_at(last.len() - 1);
    if prefix != last_prefix {
        return Vec::new(); // `qaa..qtz` and `Qaaa..Qabx` are not worth supporting.
    }
    (from.as_bytes()[0]..=to.as_bytes()[0])
        .map(|letter| format!("{prefix}{}", char::from(letter)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_keeps_subtags_and_expands_ranges() {
        let registry = "File-Date: 2026-12-29\n%%\nType: region\nSubtag: XA..XC\n%%\n\
            Type: language\nSubtag: fr\nDescription: French\n%%\n\
            Type: variant\nSubtag: 1996\n%%\nType: grandfathered\nTag: i-klingon\n";

        assert_eq!(
            import(registry).unwrap(),
            "# IANA Language Subtag Registry 2026-12-29\nXA\nXB\nXC\nfr\n"
        );
    }

    #[test]
    fn import_rejects_other_files() {
        assert!(import("<html>Not found</html>").is_err());
    }
}
