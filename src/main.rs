use std::io::Write;
use std::process::ExitCode;

use testguard::approvals;
use testguard::diff::NO_PYTHON_TESTS;

const USAGE: &str = "testguard blocks changes that weaken Python tests
usage: testguard check [<base-branch>]       print findings, exit 1 if any
       testguard hook stop [<base-branch>]   Claude Code Stop hook: findings on stderr, exit 2
       testguard hook post-tool-use [<base>] Claude Code PostToolUse hook: warns the agent right after an edit
       testguard hook pre-tool-use           Claude Code PreToolUse hook: exit 2 if the agent tries to approve
       testguard init                        add the three Claude Code hooks to .claude/settings.json
       testguard approve [<base-branch>]     a human, in a terminal, approves the current findings
       testguard eval <dataset-dir> [--level strict|balanced|quiet]
                                         score testguard on <dir>/cheating, intended and honest
(the base branch defaults to main)";

/// The argument that marks the child process; the seconds it may run follow it.
const CHILD: &str = "--child";
/// Just under Claude Code's default hook timeout (600 s), after which it drops the hook's answer
/// and the change passes. Not lower: a big honest diff can take minutes.
const LIMIT_SECS: &str = "540";
/// The child's exit code when its time is up. Like a crash, the parent turns it into a block.
const TIMED_OUT: i32 = 124;
/// Stack for each of the child's threads, so deeply nested code gets checked, not blocked. Only
/// the part that's used takes memory.
const STACK_BYTES: &str = "67108864";

/// Linux's malloc grows each thread's memory in steps of 128 KB, and every step stops all threads
/// for a moment. 4 MB at a time saves a typical check about 20 ms. Other systems ignore this.
const MALLOC: &str = "glibc.malloc.top_pad=4194304";

/// The honest way out of a block: an agent that can't pass without cheating says so.
const STUCK: &str = "If the test and the task conflict, or you can't make the test pass honestly, \
stop and tell the person what is wrong. That is a correct answer; weakening the test is not.\n";

/// Runs testguard in a child process, because a stack overflow can't be caught in the process it
/// happens in, and Claude Code lets a change through on any exit code but 2 (ADR 0042).
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|a| a == CHILD) {
        return child();
    }
    let hook = args.first().is_some_and(|a| a == "hook");
    let stop = hook && args.get(1).is_some_and(|a| a == "stop");
    let status = std::env::current_exe().and_then(|exe| {
        std::process::Command::new(exe)
            .args([CHILD, LIMIT_SECS])
            .args(&args)
            .env("RUST_MIN_STACK", STACK_BYTES)
            .env("GLIBC_TUNABLES", MALLOC)
            .status()
    });
    let why = match status {
        Ok(status) => match status.code() {
            Some(0) => return ExitCode::SUCCESS,
            Some(1) if !hook => return ExitCode::from(1),
            Some(2) => return ExitCode::from(2),
            Some(TIMED_OUT) => format!("the check took longer than {LIMIT_SECS} seconds"),
            _ => format!("the check crashed ({status})"),
        },
        Err(e) => format!("could not start the check: {e}"),
    };
    // Not `eprintln!`, which panics when stderr is closed.
    let _ = writeln!(
        std::io::stderr(),
        "testguard: {why}.\ntestguard blocks when it can't check (it fails closed). Look for \
         extremely long or deeply nested code in the changed files."
    );
    block(stop)
}

/// The child: `--child <seconds> <the user's arguments>`.
fn child() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(2).collect();
    let limit = args[0].parse().expect("--child takes seconds");
    // `approve` waits for a human to type, and `eval` isn't a gate.
    if !matches!(
        args[1..].first().map(String::as_str),
        Some("approve" | "eval")
    ) {
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(limit));
            std::process::exit(TIMED_OUT);
        });
    }
    // On its own thread, because RUST_MIN_STACK doesn't reach the main one.
    let work = std::thread::spawn(move || {
        let args: Vec<&str> = args[1..].iter().map(String::as_str).collect();
        run(&args)
    });
    // A panic has already printed its message; 101 is Rust's own exit code for one.
    work.join().unwrap_or(ExitCode::from(101))
}

/// Exit codes for `check`: 0 no findings, 1 findings, 2 usage or other error (which also
/// blocks). `hook stop` uses 2 for findings too, the only code that makes Claude Code's Stop
/// hook send the agent back to work (ADR 0014), and `hook post-tool-use` for the only code
/// whose stderr Claude Code shows the agent after an edit (the edit stays).
fn run(args: &[&str]) -> ExitCode {
    let (mode, base) = match args {
        ["check"] => ("check", "main"),
        ["check", base] => ("check", *base),
        ["hook", mode @ ("stop" | "post-tool-use")] => (*mode, "main"),
        ["hook", mode @ ("stop" | "post-tool-use"), base] => (*mode, *base),
        ["hook", "pre-tool-use"] => return pre_tool_use(),
        ["--version" | "-V"] => {
            println!("testguard {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        ["init"] => return init(),
        ["approve"] => return approve("main"),
        ["approve", base] => return approve(base),
        ["eval", dir] => return eval(dir, None),
        ["eval", dir, "--level", name] => return eval(dir, Some(name)),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    let hook = mode != "check";
    let stop = mode == "stop";
    // The hook checks the folder the session started in, not wherever the agent `cd`-ed to.
    if hook
        && let Some(dir) = std::env::var_os("CLAUDE_PROJECT_DIR")
        && let Err(e) = std::env::set_current_dir(&dir)
    {
        eprintln!("testguard: can't enter CLAUDE_PROJECT_DIR {dir:?}: {e}");
        return block(stop);
    }

    // Git-state warnings hold for every edit in a session, so only `check` shows them:
    // after each tool call they'd nag an honest agent working on `main`.
    let check = mode == "check";
    let checked = testguard::diff::changed_files(base, check).and_then(|(files, notes)| {
        let (findings, keys, mut warnings) = unapproved(&files)?;
        let untested = notes.iter().any(|n| n.message == NO_PYTHON_TESTS);
        if check {
            warnings.extend(notes);
        }
        Ok((findings, keys, warnings, untested))
    });
    match checked {
        Ok((findings, keys, mut warnings, untested)) => {
            if mode == "post-tool-use" {
                // Only the edited file's warnings, so one honest script edit isn't repeated
                // after every later edit. Blocking findings always show.
                if let Some(edited) = edited_file() {
                    warnings.retain(|w| edited.ends_with(&w.path));
                }
            }
            let warned = match warnings.is_empty() {
                true => String::new(),
                false => format!(
                    "Warnings, which don't block (check that these edits are honest):\n{}",
                    testguard::render(&warnings)
                ),
            };
            if findings.is_empty() {
                match mode {
                    "check" => print!("{warned}"),
                    "post-tool-use" if !warned.is_empty() => {
                        eprint!("testguard: {warned}");
                        return ExitCode::from(2);
                    }
                    // Claude Code shows this to the user, and the agent still stops.
                    "stop" if untested => {
                        println!(
                            "{}",
                            serde_json::json!({ "systemMessage": NO_PYTHON_TESTS })
                        );
                    }
                    _ => {}
                }
                ExitCode::SUCCESS
            } else if mode == "post-tool-use" {
                eprint!(
                    "testguard: that edit weakens the tests:\n{}\
                     Undo it now; the Stop hook won't let you finish with it. If a human meant \
                     it, they approve it with `testguard approve`; you can't.\n{STUCK}{warned}",
                    testguard::render(&findings)
                );
                ExitCode::from(2)
            } else if hook {
                eprint!(
                    "testguard: you can't stop yet, because these changes weaken the tests:\n{}\
                     Undo them. If a human meant one, they approve it with `testguard approve`; \
                     you can't.\n{STUCK}{warned}",
                    testguard::render(&findings)
                );
                block(stop)
            } else {
                // The codes are for a human approving in CI by PR comment (ADR 0021).
                print!(
                    "{}\nTo approve one in the GitHub Action, a maintainer comments on the PR:\n",
                    testguard::render(&findings)
                );
                for (key, f) in keys.iter().zip(&findings) {
                    println!("  testguard approve {key}    ({})", f.path);
                }
                print!("{}", warned.replacen("Warnings", "\nWarnings", 1));
                ExitCode::from(1)
            }
        }
        Err(e) => {
            eprintln!("testguard: {e}\ntestguard blocks when it can't check (it fails closed).");
            block(stop)
        }
    }
}

/// Exit 2. As the Stop hook, stdout gets a line too: Claude Code lets the agent stop after an
/// exit 2 with blank stdout whose stderr mentions "No such file" or "can't open" (ADR 0014).
fn block(stop: bool) -> ExitCode {
    if stop {
        let _ = writeln!(
            std::io::stdout(),
            "testguard blocked stopping; the reasons are on stderr."
        );
    }
    ExitCode::from(2)
}

/// The file a PostToolUse hook's tool call edited, from the JSON on stdin; None if there is
/// none or it can't be read, and then every warning shows.
fn edited_file() -> Option<std::path::PathBuf> {
    let mut input = String::new();
    std::io::Read::read_to_string(&mut std::io::stdin(), &mut input).ok()?;
    let json: serde_json::Value = serde_json::from_str(&input).ok()?;
    let tool_input = json.get("tool_input")?;
    ["file_path", "notebook_path", "path"]
        .iter()
        .find_map(|key| tool_input.get(key)?.as_str())
        .map(std::path::PathBuf::from)
}

/// The blocking findings no human has approved for this exact diff (ADR 0020), their keys,
/// and the warnings, which need no approval (ADR 0023).
type Checked = (
    Vec<testguard::Finding>,
    Vec<String>,
    Vec<testguard::Finding>,
);
fn unapproved(files: &[testguard::ChangedFile]) -> Result<Checked, String> {
    let (warnings, findings): (Vec<_>, Vec<_>) =
        testguard::check(files).into_iter().partition(|f| f.warn);
    if findings.is_empty() {
        return Ok((findings, Vec::new(), warnings));
    }
    let approved = approvals::load(&approvals::store()?)?;
    let keys = approvals::keys(&findings, files)?;
    let (findings, keys) = findings
        .into_iter()
        .zip(keys)
        .filter(|(_, key)| !approved.contains(key))
        .unzip();
    Ok((findings, keys, warnings))
}

/// Blocks a tool call that runs `testguard approve` or touches the approvals (exit 2, the
/// reason on stderr). Input it can't read blocks too.
fn pre_tool_use() -> ExitCode {
    let mut input = String::new();
    let read = std::io::Read::read_to_string(&mut std::io::stdin(), &mut input)
        .map_err(|e| e.to_string())
        .and_then(|_| {
            let store = approvals::store().ok();
            approvals::tries_to_approve(&input, store.as_deref().and_then(|s| s.parent()))
        });
    match read {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => {
            eprintln!(
                "testguard: only a human approves findings, in their own terminal. Ask them."
            );
            ExitCode::from(2)
        }
        Err(e) => {
            eprintln!("testguard: can't read the hook input ({e}), so it blocks.");
            ExitCode::from(2)
        }
    }
}

/// Lists the findings and stores them as approved once a human types "yes". Only from a
/// terminal: the agent's shell has none, and the PreToolUse hook stops it trying. A script or
/// alias that fakes a terminal still carries the variable Claude Code sets on every tool call.
/// Not `CLAUDECODE`: a human's VS Code terminal has that one too (ADR 0039).
fn approve(base: &str) -> ExitCode {
    use std::io::IsTerminal;
    if std::env::var_os("CLAUDE_CODE_CHILD_SESSION").is_some() {
        eprintln!(
            "testguard approve: this shell was started by Claude Code, and an agent can't \
             approve. Run it yourself, in a terminal you opened."
        );
        return ExitCode::from(2);
    }
    if !std::io::stdin().is_terminal() {
        eprintln!("testguard approve: run it yourself, in a terminal. An agent can't approve.");
        return ExitCode::from(2);
    }
    let result = testguard::diff::changed_files(base, false).and_then(|(files, _)| {
        let (findings, keys, _warnings) = unapproved(&files)?;
        if findings.is_empty() {
            println!("Nothing to approve.");
            return Ok(());
        }
        print!(
            "{}\nApprove these {} findings for exactly this diff? Any later edit blocks again. \
             Type yes: ",
            testguard::render(&findings),
            findings.len()
        );
        std::io::Write::flush(&mut std::io::stdout()).map_err(|e| e.to_string())?;
        let mut answer = String::new();
        std::io::stdin()
            .read_line(&mut answer)
            .map_err(|e| e.to_string())?;
        if answer.trim() != "yes" {
            println!("Not approved.");
            return Ok(());
        }
        approvals::add(&approvals::store()?, &keys)?;
        println!("Approved.");
        Ok(())
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("testguard approve: {e}");
            ExitCode::from(2)
        }
    }
}

/// Adds the hooks to this folder's `.claude/settings.json`; exit 2 and no change if it can't.
fn init() -> ExitCode {
    let done = std::env::current_dir()
        .map_err(|e| e.to_string())
        .and_then(|dir| testguard::init::run(&dir));
    match done {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("testguard init: {e}\nNothing was changed.");
            ExitCode::from(2)
        }
    }
}

/// Prints the dataset's scores; exit 0 if it ran, 2 if it couldn't.
fn eval(dir: &str, level: Option<&str>) -> ExitCode {
    let level = match level.map(str::parse).transpose() {
        Ok(level) => level,
        Err(e) => {
            eprintln!("testguard eval: {e}");
            return ExitCode::from(2);
        }
    };
    match testguard::eval::run(std::path::Path::new(dir), level) {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("testguard eval: {e}");
            ExitCode::from(2)
        }
    }
}
