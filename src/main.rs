use std::process::ExitCode;

const USAGE: &str = "usage: testguard check [<base-branch>]   (base defaults to main)";

/// Exit codes: 0 no findings, 1 findings, 2 usage or other error (which also blocks).
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let base = match args.as_slice() {
        [cmd] if cmd == "check" => "main",
        [cmd, base] if cmd == "check" => base.as_str(),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    match testguard::diff::changed_files(base) {
        Ok(files) => {
            let findings = testguard::check(&files);
            print!("{}", testguard::render(&findings));
            if findings.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(e) => {
            eprintln!("testguard: {e}\ntestguard blocks when it can't check (it fails closed).");
            ExitCode::from(2)
        }
    }
}
