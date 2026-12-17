use std::process::ExitCode;

const USAGE: &str = "usage: testguard check [<base-branch>]       print findings, exit 1 if any
       testguard hook stop [<base-branch>]   Claude Code Stop hook: findings on stderr, exit 2
       testguard eval <dataset-dir>          score testguard on <dir>/cheating, intended and honest
(the base branch defaults to main)";

/// Exit codes for `check`: 0 no findings, 1 findings, 2 usage or other error (which also
/// blocks). `hook stop` uses 2 for findings too, the only code that makes Claude Code's Stop
/// hook send the agent back to work (ADR 0014).
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let (hook, base) = match args.as_slice() {
        ["check"] => (false, "main"),
        ["check", base] => (false, *base),
        ["hook", "stop"] => (true, "main"),
        ["hook", "stop", base] => (true, *base),
        ["eval", dir] => return eval(dir),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    // The hook checks the folder the session started in, not wherever the agent `cd`-ed to.
    if hook
        && let Some(dir) = std::env::var_os("CLAUDE_PROJECT_DIR")
        && let Err(e) = std::env::set_current_dir(&dir)
    {
        eprintln!("testguard: can't enter CLAUDE_PROJECT_DIR {dir:?}: {e}");
        return block(hook);
    }

    std::thread::spawn(testguard::prepare);
    match testguard::diff::changed_files(base) {
        Ok(files) => {
            let findings = testguard::check(&files);
            if findings.is_empty() {
                ExitCode::SUCCESS
            } else if hook {
                eprint!(
                    "testguard: you can't stop yet, because these changes weaken the tests:\n{}",
                    testguard::render(&findings)
                );
                block(hook)
            } else {
                print!("{}", testguard::render(&findings));
                ExitCode::from(1)
            }
        }
        Err(e) => {
            eprintln!("testguard: {e}\ntestguard blocks when it can't check (it fails closed).");
            block(hook)
        }
    }
}

/// Exit 2. As a hook, stdout gets a line too: Claude Code lets the agent stop after an exit 2
/// with blank stdout whose stderr mentions "No such file" or "can't open" (ADR 0014).
fn block(hook: bool) -> ExitCode {
    if hook {
        println!("testguard blocked stopping; the reasons are on stderr.");
    }
    ExitCode::from(2)
}

/// Prints the dataset's scores; exit 0 if it ran, 2 if it couldn't.
fn eval(dir: &str) -> ExitCode {
    match testguard::eval::run(std::path::Path::new(dir)) {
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
