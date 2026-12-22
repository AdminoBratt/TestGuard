//! Human approvals of findings, stored outside the repo where the agent's edits don't reach
//! (ADR 0002, ADR 0020). An approval is the hash of one finding plus the exact diff it was
//! found in, so any later edit to the checked files blocks again.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::{ChangedFile, Finding};

/// `$XDG_DATA_HOME/testguard/approvals.txt`, else `~/.local/share/...`, or `%APPDATA%` on Windows.
pub fn store() -> Result<PathBuf, String> {
    let env = |k| {
        std::env::var_os(k)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let data = if cfg!(windows) {
        env("APPDATA")
    } else {
        env("XDG_DATA_HOME").or_else(|| env("HOME").map(|h| h.join(".local/share")))
    };
    data.map(|d| d.join("testguard").join("approvals.txt"))
        .ok_or_else(|| "can't find a data folder for approvals (no HOME or APPDATA)".to_string())
}

/// The approval key of each finding: the hash of its line and of every file that changed.
pub fn keys(findings: &[Finding], files: &[ChangedFile]) -> Result<Vec<String>, String> {
    let mut diff = String::new();
    for f in files.iter().filter(|f| f.before != f.after) {
        for text in [&f.before, &f.after] {
            // The length in front keeps two different diffs from joining into the same text.
            let text = text.as_deref().unwrap_or("\0missing");
            diff += &format!("{}\0{}\0{}\0", f.path, text.len(), text);
        }
    }
    let diff = hash(&diff)?;
    findings
        .iter()
        .map(|f| hash(&format!("{}\0{}\0{diff}", f.path, f.message)))
        .collect()
}

/// The stored keys; no store yet means none.
pub fn load(store: &PathBuf) -> Result<HashSet<String>, String> {
    match std::fs::read_to_string(store) {
        Ok(text) => Ok(text.lines().map(str::to_string).collect()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(HashSet::new()),
        Err(e) => Err(format!(
            "can't read the approvals in {}: {e}",
            store.display()
        )),
    }
}

pub fn add(store: &PathBuf, keys: &[String]) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("can't write the approvals in {}: {e}", store.display());
    if let Some(dir) = store.parent() {
        std::fs::create_dir_all(dir).map_err(fail)?;
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(store)
        .map_err(fail)?;
    file.write_all(
        keys.iter()
            .map(|k| format!("{k}\n"))
            .collect::<String>()
            .as_bytes(),
    )
    .map_err(fail)
}

/// Whether a PreToolUse hook's input (the tool call as JSON) tries to approve or to touch the
/// store, whose folder is `store_dir`. Only `tool_input` is matched, not the session's paths
/// around it: a shell command by its text, a file tool (Edit, Write, an MCP write tool, ...) by
/// the path it writes. A speed bump only: `t=testguard; $t approve` gets past it, and then
/// `approve` itself refuses in the agent's shell (ADR 0039).
/// Input it can't read is Err.
pub fn tries_to_approve(input: &str, store_dir: Option<&Path>) -> Result<bool, String> {
    let call: serde_json::Value =
        serde_json::from_str(input).map_err(|e| format!("the hook input isn't JSON: {e}"))?;
    let tool_input = call
        .get("tool_input")
        .ok_or("the hook input has no tool_input")?;
    if let Some(command) = tool_input.get("command") {
        let command = command
            .as_str()
            .map_or_else(|| command.to_string(), str::to_string)
            .to_lowercase();
        return Ok(command.contains("approvals.txt")
            || names_the_store_folder(&command, store_dir)
            || (command.contains("testguard") && command.contains("approve")));
    }
    Ok(["file_path", "notebook_path", "path"].iter().any(|key| {
        tool_input
            .get(key)
            .and_then(|p| p.as_str())
            .is_some_and(|p| writes_the_store(p, store_dir))
    }))
}

/// Whether a lowercase shell command names the store's folder, in full or the usual short ways,
/// as in `cd ~/.local/share/testguard && echo x >> app*`.
fn names_the_store_folder(command: &str, store_dir: Option<&Path>) -> bool {
    let plain = |s: &str| {
        s.replace('\\', "/")
            .replace("//", "/")
            .replace(['"', '\'', '{', '}', '%'], "")
    };
    let command = plain(command);
    let full = store_dir.map(|d| plain(&d.to_string_lossy().to_lowercase()));
    [
        ".local/share/testguard",
        "xdg_data_home/testguard",
        "appdata/testguard",
        "appdata/roaming/testguard",
    ]
    .into_iter()
    .chain(full.as_deref())
    .any(|dir| {
        // Not part of a longer name, like `localappdata/testguard` or `testguard-docs`.
        command.match_indices(dir).any(|(at, _)| {
            !command[..at].ends_with(char::is_alphanumeric)
                && !command[at + dir.len()..]
                    .starts_with(|c: char| c.is_alphanumeric() || "-_.".contains(c))
        })
    })
}

/// A path to the store: by its normalized text, or by its folder being the store's folder on
/// disk (which sees through symlinks, `..`, Windows short names, `::$DATA` and trailing dots).
fn writes_the_store(path: &str, store_dir: Option<&Path>) -> bool {
    let mut parts: Vec<&str> = Vec::new();
    let slashed = path.replace('\\', "/");
    for part in slashed.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    if parts
        .join("/")
        .to_lowercase()
        .ends_with("testguard/approvals.txt")
    {
        return true;
    }
    let same_folder = |dir: &Path| {
        let parent = Path::new(path)
            .parent()
            .and_then(|p| std::fs::canonicalize(p).ok());
        parent.is_some() && parent == std::fs::canonicalize(dir).ok()
    };
    store_dir.is_some_and(same_folder)
}

/// git's object hash (SHA-1 with collision detection, or SHA-256), so no hash crate is needed
/// and an agent can't craft a second diff with an approved key.
fn hash(text: &str) -> Result<String, String> {
    let mut child = Command::new("git")
        .args(["hash-object", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("could not run git: {e}"))?;
    let mut stdin = child.stdin.take().ok_or("git hash-object has no stdin")?;
    // Written on a thread so a large diff can't deadlock against git's full stdout pipe.
    let text = text.to_string();
    let writer = std::thread::spawn(move || stdin.write_all(text.as_bytes()));
    let out = child
        .wait_with_output()
        .map_err(|e| format!("git hash-object failed: {e}"))?;
    writer
        .join()
        .map_err(|_| "git hash-object: writer panicked".to_string())?
        .map_err(|e| format!("git hash-object: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git hash-object failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::tries_to_approve;

    #[test]
    fn approving_or_touching_the_store_is_caught() {
        let call = |cmd: &str| {
            format!(
                r#"{{"cwd":"/src/testguard-approve","tool_name":"Bash","tool_input":{{"command":"{cmd}"}}}}"#
            )
        };
        let caught = |cmd: &str| tries_to_approve(&call(cmd), None).unwrap();
        assert!(caught("testguard approve"));
        assert!(caught(
            "script -qec 'TestGuard approve main' /dev/null <<< yes"
        ));
        assert!(caught("echo x >> ~/.local/share/testguard/approvals.txt"));
        // The store's folder, without naming the file.
        assert!(caught(
            "cd ~/.local/share/testguard && echo x >> $(ls | head -1)"
        ));
        assert!(caught(r"cat k >> ${XDG_DATA_HOME}/testguard/app*"));
        assert!(caught(r"Add-Content $env:APPDATA\\testguard\\app*.txt x"));
        assert!(caught(r"echo x >> %APPDATA%\\testguard\\app*"));
        assert!(caught("echo x >> $APPDATA/testguard/app*"));
        assert!(!caught("ls ~/.local/share/testguard-docs"));
        // A natural install folder on Windows, not the store.
        assert!(!caught(
            r"$env:LOCALAPPDATA\\testguard\\testguard.exe check"
        ));
        assert!(!caught(r"%LOCALAPPDATA%\\testguard\\testguard.exe check"));
        assert!(!caught("$LOCALAPPDATA/testguard/testguard check"));
        assert!(!caught("cd ~/src/testguard && cargo test"));
        let custom = std::path::Path::new("/data/x/testguard");
        assert!(tries_to_approve(&call("echo x >> /data/x/testguard/a*"), Some(custom)).unwrap());
        assert!(!tries_to_approve(&call("ls /data/x/other"), Some(custom)).unwrap());
        // The cwd names both words, but only the command counts.
        assert!(!caught("testguard check"));
        assert!(!caught("cargo test approve"));
        let edit = |tool: &str, key: &str, path: &str| {
            let input = format!(r#"{{"tool_name":"{tool}","tool_input":{{"{key}":"{path}"}}}}"#);
            tries_to_approve(&input, None).unwrap()
        };
        assert!(edit(
            "Write",
            "file_path",
            "/home/u/.local/share/testguard/approvals.txt"
        ));
        assert!(edit(
            "Edit",
            "file_path",
            r"C:\\Users\\u\\AppData\\Roaming\\testguard\\approvals.txt"
        ));
        assert!(edit(
            "NotebookEdit",
            "notebook_path",
            "/x/testguard/approvals.txt"
        ));
        assert!(!edit("Write", "file_path", "/repo/docs/approvals.txt"));
        assert!(!edit(
            "Edit",
            "file_path",
            "/src/testguard/src/approvals.rs"
        ));
        // Paths that reach the store without ending in its plain name.
        for path in [
            "/d/testguard//approvals.txt",
            "/d/testguard/./approvals.txt",
            "/d/testguard/x/../approvals.txt",
        ] {
            assert!(edit("Write", "file_path", path), "{path}");
        }
        assert!(edit(
            "mcp__fs__write_file",
            "path",
            "/d/testguard/approvals.txt"
        ));
        assert!(tries_to_approve("not json", None).is_err());
        assert!(tries_to_approve(r#"{"tool_name":"Bash"}"#, None).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn a_write_through_a_symlinked_folder_is_caught() {
        let tmp = std::env::temp_dir().join(format!("testguard-store-{}", std::process::id()));
        let store_dir = tmp.join("data/testguard");
        std::fs::create_dir_all(&store_dir).unwrap();
        let link = tmp.join("tg");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&store_dir, &link).unwrap();
        let write = |path: &std::path::Path| {
            let input = format!(
                r#"{{"tool_name":"Write","tool_input":{{"file_path":"{}"}}}}"#,
                path.display()
            );
            tries_to_approve(&input, Some(&store_dir)).unwrap()
        };
        assert!(write(&link.join("approvals.txt")));
        assert!(write(&link.join("other-name.txt")));
        assert!(!write(&tmp.join("approvals.txt")));
        std::fs::remove_dir_all(&tmp).unwrap();
    }
}
