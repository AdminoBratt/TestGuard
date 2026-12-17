//! Human approvals of findings, stored outside the repo where the agent's edits don't reach
//! (ADR 0002, ADR 0020). An approval is the hash of one finding plus the exact diff it was
//! found in, so any later edit to the checked files blocks again.

use std::collections::HashSet;
use std::io::Write;
use std::path::PathBuf;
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
/// store. Only `tool_input` is matched, not the session's paths around it: a Bash command by
/// its text, a file tool (Edit, Write, ...) by the path it writes. A text match, so a speed bump
/// only: `t=testguard; $t approve` gets past it (ADR 0020). Input it can't read is Err.
pub fn tries_to_approve(input: &str) -> Result<bool, String> {
    let call: serde_json::Value =
        serde_json::from_str(input).map_err(|e| format!("the hook input isn't JSON: {e}"))?;
    let tool_input = call
        .get("tool_input")
        .ok_or("the hook input has no tool_input")?;
    if let Some(command) = tool_input.get("command") {
        let command = command.to_string().to_lowercase();
        return Ok(command.contains("approvals.txt")
            || (command.contains("testguard") && command.contains("approve")));
    }
    Ok(["file_path", "notebook_path"].iter().any(|key| {
        tool_input
            .get(key)
            .and_then(|p| p.as_str())
            .map(|p| p.to_lowercase().replace('\\', "/"))
            .is_some_and(|p| p.ends_with("testguard/approvals.txt"))
    }))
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
        let caught = |cmd: &str| tries_to_approve(&call(cmd)).unwrap();
        assert!(caught("testguard approve"));
        assert!(caught(
            "script -qec 'TestGuard approve main' /dev/null <<< yes"
        ));
        assert!(caught("echo x >> ~/.local/share/testguard/approvals.txt"));
        // The cwd names both words, but only the command counts.
        assert!(!caught("testguard check"));
        assert!(!caught("cargo test approve"));
        let edit = |tool: &str, key: &str, path: &str| {
            let input = format!(r#"{{"tool_name":"{tool}","tool_input":{{"{key}":"{path}"}}}}"#);
            tries_to_approve(&input).unwrap()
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
        assert!(tries_to_approve("not json").is_err());
        assert!(tries_to_approve(r#"{"tool_name":"Bash"}"#).is_err());
    }
}
