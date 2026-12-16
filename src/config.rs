//! Reads `testguard.toml`, the repo's config for testguard. Its only key so far is `ignore`:
//! paths whose findings are dropped (ADR 0015).

/// The config file, at the repo root only.
pub const PATH: &str = "testguard.toml";

/// The `ignore` entries of a `testguard.toml`, each a path from the repo root with no slash at
/// either end. Anything else in the file is an error, so a typo like `ignored = [...]` blocks
/// instead of silently ignoring nothing.
pub fn ignored(text: &str) -> Result<Vec<String>, String> {
    let table: toml::Table = text
        .parse()
        .map_err(|e| format!("it isn't valid TOML: {e}"))?;
    let mut paths = Vec::new();
    for (key, value) in &table {
        if key != "ignore" {
            return Err(format!("unknown key `{key}` (the only key is `ignore`)"));
        }
        let Some(entries) = value.as_array() else {
            return Err("`ignore` must be a list of paths".to_string());
        };
        for entry in entries {
            let Some(path) = entry.as_str() else {
                return Err(format!(
                    "`ignore` holds a {}, not a path in quotes",
                    entry.type_str()
                ));
            };
            let trimmed = path.trim_matches('/');
            // An empty entry would ignore the whole repo; `.` and `..` would be read as names.
            if trimmed.is_empty()
                || trimmed
                    .split('/')
                    .any(|p| p.is_empty() || p == "." || p == "..")
            {
                return Err(format!(
                    "`ignore` entry \"{path}\" isn't a path from the repo root"
                ));
            }
            paths.push(trimmed.to_string());
        }
    }
    Ok(paths)
}

/// Whether `path` is an ignored entry or lies under one.
pub fn is_ignored(path: &str, ignored: &[String]) -> bool {
    ignored.iter().any(|i| {
        path == i
            || path
                .strip_prefix(i.as_str())
                .is_some_and(|rest| rest.starts_with('/'))
    })
}

#[cfg(test)]
mod tests {
    use super::{ignored, is_ignored};

    #[test]
    fn reads_the_ignore_list() {
        let list = ignored(
            "# fixtures hold cheats on purpose\nignore = [\"tests/fixtures/\", \"/a.go\"]\n",
        )
        .unwrap();
        assert_eq!(list, ["tests/fixtures", "a.go"]);
        assert!(is_ignored("tests/fixtures/x/a_test.go", &list));
        assert!(is_ignored("a.go", &list));
        assert!(!is_ignored("tests/fixtures2/a_test.go", &list));
        assert!(!is_ignored("b/a.go", &list));
        assert_eq!(ignored("").unwrap(), Vec::<String>::new());
    }

    #[test]
    fn anything_unexpected_is_an_error() {
        for text in [
            "ignore = [",
            "ignored = [\"x\"]",
            "ignore = \"x\"",
            "ignore = [1]",
            "ignore = [\"\"]",
            "ignore = [\"/\"]",
            "ignore = [\"../x\"]",
            "ignore = [\"a//b\"]",
            "[ignore]",
        ] {
            assert!(ignored(text).is_err(), "{text} should be an error");
        }
    }
}
