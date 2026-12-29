//! Reads `testguard.toml`, the repo's config for testguard. Its keys are `ignore`, paths whose
//! findings are dropped (ADR 0015), and `level`, how much testguard blocks (ADR 0070).

/// The config file, at the repo root only.
pub const PATH: &str = "testguard.toml";

/// How much testguard blocks. `Strict` blocks every deleted test and every lost assertion.
/// `Balanced` (the default) only warns about a few deleted tests; `Quiet` also only warns about
/// a lost assertion in a test that still checks something (ADR 0070).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Strictness {
    Strict,
    #[default]
    Balanced,
    Quiet,
}

impl std::str::FromStr for Strictness {
    type Err = String;
    fn from_str(name: &str) -> Result<Self, String> {
        match name {
            "strict" => Ok(Self::Strict),
            "balanced" => Ok(Self::Balanced),
            "quiet" => Ok(Self::Quiet),
            _ => Err(format!(
                "unknown level \"{name}\" (use \"strict\", \"balanced\" or \"quiet\")"
            )),
        }
    }
}

/// What a `testguard.toml` says.
#[derive(Default)]
pub struct Config {
    /// Paths from the repo root with no slash at either end.
    pub ignore: Vec<String>,
    /// `Balanced` when the file doesn't say.
    pub level: Strictness,
}

/// Reads a `testguard.toml`. Anything unexpected is an error, so a typo like
/// `ignored = [...]` or `level = "quite"` blocks instead of silently loosening anything.
pub fn read(text: &str) -> Result<Config, String> {
    let table: toml::Table = text
        .parse()
        .map_err(|e| format!("it isn't valid TOML: {e}"))?;
    let mut config = Config::default();
    for (key, value) in &table {
        if key == "level" {
            let Some(name) = value.as_str() else {
                return Err("`level` must be a word in quotes".to_string());
            };
            config.level = name.parse()?;
            continue;
        }
        if key != "ignore" {
            return Err(format!(
                "unknown key `{key}` (the keys are `ignore` and `level`)"
            ));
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
            config.ignore.push(trimmed.to_string());
        }
    }
    Ok(config)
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
    use super::{Strictness, is_ignored, read};

    fn ignored(text: &str) -> Result<Vec<String>, String> {
        read(text).map(|c| c.ignore)
    }

    #[test]
    fn reads_the_ignore_list() {
        let list = ignored(
            "# fixtures hold cheats on purpose\nignore = [\"tests/fixtures/\", \"/a.py\"]\n",
        )
        .unwrap();
        assert_eq!(list, ["tests/fixtures", "a.py"]);
        assert!(is_ignored("tests/fixtures/x/test_a.py", &list));
        assert!(is_ignored("a.py", &list));
        assert!(!is_ignored("tests/fixtures2/test_a.py", &list));
        assert!(!is_ignored("b/a.py", &list));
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
            "level = \"quite\"",
            "level = 1",
            "level = [\"quiet\"]",
            "Level = \"quiet\"",
        ] {
            assert!(ignored(text).is_err(), "{text} should be an error");
        }
    }

    #[test]
    fn the_level_defaults_to_balanced() {
        assert_eq!(read("").unwrap().level, Strictness::Balanced);
        assert_eq!(read("ignore = []").unwrap().level, Strictness::Balanced);
        for (word, level) in [
            ("strict", Strictness::Strict),
            ("balanced", Strictness::Balanced),
            ("quiet", Strictness::Quiet),
        ] {
            assert_eq!(read(&format!("level = \"{word}\"")).unwrap().level, level);
        }
    }
}
