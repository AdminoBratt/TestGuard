//! `testguard init`: adds the README's three Claude Code hooks to `.claude/settings.json`.

use serde_json::{Map, Value, json};
use std::path::Path;

/// The README's hook config, kept equal to it by a test.
const HOOKS: &str = include_str!("init_hooks.json");

/// Merges the hooks into the settings text (`None`: no file yet). Everything else in the file
/// stays, and a hook that is already there isn't added twice. Errs on text that isn't a JSON
/// object, or whose `hooks` don't have the shape Claude Code expects, so nothing gets written.
pub fn merge(existing: Option<&str>) -> Result<String, String> {
    let mut root: Value = match existing {
        Some(text) => serde_json::from_str(text).map_err(|e| format!("not valid JSON: {e}"))?,
        None => json!({}),
    };
    let root_map = root.as_object_mut().ok_or("not a JSON object")?;
    let hooks = root_map
        .entry("hooks")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or("`hooks` is not an object")?;
    let ours: Map<String, Value> = serde_json::from_str(HOOKS).map_err(|e| e.to_string())?;
    for (event, entries) in ours["hooks"].as_object().ok_or("bad hooks")? {
        let list = hooks
            .entry(event)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or(format!("`hooks.{event}` is not a list"))?;
        for entry in entries.as_array().ok_or("bad hooks")? {
            let command = entry["hooks"][0]["command"].as_str().ok_or("bad hooks")?;
            if !list.iter().any(|e| runs(e, command)) {
                list.push(entry.clone());
            }
        }
    }
    Ok(serde_json::to_string_pretty(&root).map_err(|e| e.to_string())? + "\n")
}

/// Whether a settings entry has exactly this command. A near copy (`... || true`) fails open,
/// so it doesn't count.
fn runs(entry: &Value, command: &str) -> bool {
    let hooks = entry["hooks"].as_array().into_iter().flatten();
    hooks
        .filter_map(|h| h["command"].as_str())
        .any(|c| c == command)
}

/// The repo's root: the nearest folder at or above `dir` with a `.git` (a file in a worktree).
fn repo_root(dir: &Path) -> Option<&Path> {
    dir.ancestors().find(|d| d.join(".git").exists())
}

/// Adds the hooks to `.claude/settings.json` at the root of the repo that holds `dir`; the text
/// to show the user when done.
pub fn run(dir: &Path) -> Result<String, String> {
    let root = repo_root(dir).ok_or("run this in your repo (no .git found here or above)")?;
    let mut file = root.join(".claude").join("settings.json");
    // Write through a symlink, not over it.
    if let Ok(real) = file.canonicalize() {
        file = real;
    }
    let existing = match std::fs::read_to_string(&file) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("can't read {}: {e}", file.display())),
    };
    let merged = merge(existing.as_deref()).map_err(|e| format!("{}: {e}", file.display()))?;
    if existing.as_deref() == Some(merged.as_str()) {
        return Ok(format!("{} already has the hooks.", file.display()));
    }
    // A temp file in the same folder, then a rename, so a failed write can't cut the file off.
    let temp = file.with_extension("json.testguard-tmp");
    let write = std::fs::create_dir_all(file.parent().unwrap_or(root))
        .and_then(|()| std::fs::write(&temp, &merged))
        .and_then(|()| std::fs::rename(&temp, &file));
    if let Err(e) = write {
        let _ = std::fs::remove_file(&temp);
        return Err(format!("can't write {}: {e}", file.display()));
    }
    let off = if merged
        .parse::<Value>()
        .is_ok_and(|v| v["disableAllHooks"] == true)
    {
        "\nWarning: the file has \"disableAllHooks\": true, so Claude Code runs none of them."
    } else {
        ""
    };
    Ok(format!(
        "Added the Stop, PostToolUse and PreToolUse hooks to {}.\n\
         Next: that file is a protected file, so `testguard check` reports this edit as a \
         finding, and the Stop hook stops an agent from finishing while it is one. Commit it \
         yourself: in CI a maintainer approves it, and on your machine run `testguard approve` \
         in a terminal. The agent can't.{off}",
        file.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hooks_are_the_readmes() {
        // A Windows checkout may turn the README's line ends into CRLF.
        let readme = include_str!("../README.md").replace("\r\n", "\n");
        let block = readme.split("## Claude Code hook").nth(1).unwrap();
        let block = block
            .split("```json\n")
            .nth(1)
            .unwrap()
            .split("```")
            .next()
            .unwrap();
        let (a, b): (Value, Value) = (block.parse().unwrap(), HOOKS.parse().unwrap());
        assert_eq!(a, b);
    }

    #[test]
    fn merging_keeps_other_settings_and_is_safe_twice() {
        let old = r#"{"env":{"A":"1"},"hooks":{"Stop":[{"hooks":[{"type":"command","command":"mine"}]}]}}"#;
        let once = merge(Some(old)).unwrap();
        let v: Value = once.parse().unwrap();
        assert_eq!(v["env"]["A"], "1");
        assert_eq!(v["hooks"]["Stop"].as_array().unwrap().len(), 2);
        assert_eq!(v["hooks"]["Stop"][0]["hooks"][0]["command"], "mine");
        assert_eq!(merge(Some(&once)).unwrap(), once);
        assert_eq!(
            merge(None).unwrap().parse::<Value>().unwrap()["hooks"]
                .as_object()
                .unwrap()
                .len(),
            3
        );
    }

    #[test]
    fn a_near_copy_that_fails_open_is_not_the_hook() {
        for fake in ["testguard hook stop || true", "echo testguard hook stop"] {
            let old =
                json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": fake}]}]}});
            let v: Value = merge(Some(&old.to_string())).unwrap().parse().unwrap();
            assert_eq!(v["hooks"]["Stop"].as_array().unwrap().len(), 2, "{fake}");
        }
    }

    #[test]
    fn big_integers_survive() {
        let out = merge(Some(r#"{"n":12345678901234567890123}"#)).unwrap();
        assert!(out.contains("12345678901234567890123"));
    }

    #[test]
    fn it_needs_a_repo_and_uses_its_root() {
        let dir = std::env::temp_dir().join(format!("testguard-init-{}", std::process::id()));
        let sub = dir.join("a").join("b");
        std::fs::create_dir_all(&sub).unwrap();
        assert!(run(&sub).is_err());
        std::fs::create_dir(dir.join(".git")).unwrap();
        run(&sub).unwrap();
        assert!(dir.join(".claude").join("settings.json").exists());
        assert!(!sub.join(".claude").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn bad_files_are_refused() {
        for bad in ["{oops", "[]", r#"{"hooks":[]}"#, r#"{"hooks":{"Stop":{}}}"#] {
            assert!(merge(Some(bad)).is_err(), "{bad}");
        }
    }
}
