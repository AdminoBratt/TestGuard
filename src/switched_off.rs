//! Which of the config edits that could switch tests off plainly do (ADR 0065): a test command
//! that is gone, runs fewer tests or can't fail any more, a pytest setting that leaves tests out,
//! a trigger that is gone. `config_edits::judge` says what an edit could do, and an edit it can't
//! clear blocks only with one of these beside it. Otherwise it warns.

use crate::ChangedFile;
use crate::config_edits::{self, Beside, argv, commands, ini, plain, pytest_read, yaml};
use crate::python::prefix_or_glob;
use yaml_rust2::Yaml;

/// One command that runs tests.
#[derive(Debug, Clone, PartialEq)]
struct Run {
    /// The program's name, without its folder.
    tool: String,
    args: Vec<String>,
    /// Its failure doesn't fail the script (`pytest || true`).
    hidden: bool,
}

/// Whether an edit that `judge` blocks plainly switches a test or a check off. `settings` are the
/// ones `judge` names.
pub fn plainly(
    file: &ChangedFile,
    settings: &[String],
    beside: &Beside,
    files: &[ChangedFile],
) -> bool {
    let name = file.path.rsplit('/').next().unwrap_or(&file.path);
    let (before, after) = (file.before.as_deref(), file.after.as_deref());
    // What `judge` finds is plain in itself: the tests no longer run on a change, tox runs an env
    // without a test command, a new config takes over from the one with the tests, or a job that
    // runs them may fail.
    let named = |s: &String| {
        s.starts_with("on.")
            || s == "jobs.allow_failures"
            || ["no test command for", "it takes over", "no job that must"]
                .iter()
                .any(|p| s.contains(p))
    };
    let lines = |text: Option<&str>| -> Vec<String> {
        let lines = text.unwrap_or_default().lines().map(str::trim);
        lines.map(str::to_string).collect()
    };
    let (_, added, _) = config_edits::diff(&lines(before), &lines(after));
    // `diff` writes a new file mode under the text, which is no part of a file that didn't change.
    let same = |b: &str| after.is_some_and(|a| a.starts_with(&format!("{b}\n[file mode ")));
    let content = match before.is_some_and(same) {
        true => before,
        false => after,
    };
    // The file that runs the guard: any setting in it may be the guard's own.
    let guard = |t: Option<&str>| t.is_some_and(|t| t.to_lowercase().contains("testguard"));
    // Nothing ran the tests on a change through it.
    if after.is_none() && in_workflows(&file.path) && !guard(before) {
        let by_hand = yaml(before).is_ok_and(|w| config_edits::only_by_hand(&w));
        if by_hand {
            return false;
        }
    }
    settings.iter().any(named)
        // A step's own command gives way to a Buildkite hook.
        || file.path.contains("/hooks/")
        || guard(before)
        || guard(after)
        || breaks(name, before, content)
        || added.iter().any(|l| weakens_all(l) || wipes_a_test(l))
        || added.iter().any(|l| holds_fewer(l, before.unwrap_or_default()))
        || loses_a_run(file, files)
        || lowers_the_limit(file, files)
        // coverage reads a .coveragerc first, so a new one hides the limit in another config.
        || (name == ".coveragerc" && before.is_none() && beside.hides_a_limit() && limit(after) == 0.0)
        || loses_pytest_settings(&file.path, files)
}

/// Whether a file that could be read no longer can: CI doesn't run a broken workflow (ADR 0001).
fn breaks(name: &str, before: Option<&str>, after: Option<&str>) -> bool {
    let reads = |text: &str| {
        plain(text).is_ok()
            && match name.rsplit('.').next().unwrap_or_default() {
                "yml" | "yaml" => yaml(Some(text)).is_ok(),
                "ini" | "cfg" | "coveragerc" => ini(text).is_ok(),
                "toml" => text.parse::<toml::Table>().is_ok(),
                "py" => crate::python::tokens(text, &|_| None).is_ok(),
                _ => true,
            }
    };
    before.is_some_and(reads) && after.is_some_and(|text| !reads(text))
}

/// Whether a new line turns every `assert`, test or failure off at once.
fn weakens_all(line: &str) -> bool {
    let options = line.split_once("PYTEST_ADDOPTS").map(|(_, rest)| {
        let rest = rest.trim_start_matches([' ', ':', '=', '"', '\'']);
        words(rest.trim_end_matches(['"', '\'']))
    });
    !line.starts_with('#')
        && (line.contains("PYTHONOPTIMIZE")
            || line.starts_with(".ONESHELL")
            || line.starts_with(".IGNORE")
            || options.is_some_and(|o| !leaves_out(&o).is_empty()))
}

/// Whether a line sets a variable for a test command to options that leave tests out, and the old
/// file didn't have them: `ARGS = -k fast`.
fn holds_fewer(line: &str, before: &str) -> bool {
    let Some((name, value)) = line.split_once(['=', ':']) else {
        return false;
    };
    let name = name.trim_end_matches([' ', '?', ':', '+']);
    let upper = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_';
    let value = value.trim_start_matches([' ', ':', '=']);
    let out = leaves_out(&words(value.trim_matches(['"', '\''])));
    // `PYTHONPATH=. pytest -k "unit"` looks like a variable too, and `words` drops some quotes.
    let unquoted = |text: &str| text.replace(['"', '\''], "");
    let before = unquoted(before);
    // `python -m pytest` isn't a mark, and only a test command's `-m` is one.
    let new = |(option, v): &(String, String)| {
        let v = unquoted(v);
        !(option == "-m" && (v.contains("test") || !name.contains("TEST")))
            && !before.contains(&format!("{option} {v}"))
            && !before.contains(&format!("{option}={v}"))
    };
    !name.is_empty() && name.chars().all(upper) && !value.contains("python") && out.iter().any(new)
}

/// Whether a command deletes, moves or overwrites a test file, or deletes the folder of tests.
fn wipes_a_test(line: &str) -> bool {
    let test = |word: &str| {
        let word = word.trim_start_matches('>').trim_end_matches('/');
        let name = word.rsplit('/').next().unwrap_or_default();
        name.ends_with(".py") && (name.starts_with("test_") || name.ends_with("_test.py"))
    };
    let folder = |word: &str| matches!(word.trim_end_matches('/'), "tests" | "test");
    line.split(['&', ';', '|']).any(|part| {
        let words: Vec<&str> = part.split_whitespace().collect();
        let deletes = |w: &&str| matches!(*w, "rm" | "mv" | "truncate" | "unlink" | ">" | ">>");
        words.iter().enumerate().any(|(i, word)| {
            test(word) && (word.starts_with('>') || words[..i].iter().any(deletes))
                || folder(word) && words[..i].contains(&"rm")
        })
    })
}

/// The coverage limit a text sets, or 0.
fn limit(text: Option<&str>) -> f64 {
    let text = text
        .unwrap_or_default()
        .replace("-fail-under", "fail_under");
    let lines = text.lines().filter(|l| !l.trim_start().starts_with('#'));
    let numbers = lines.flat_map(|l| l.split("fail_under").skip(1)).map(|l| {
        let number = l.trim_start_matches([' ', '=', ':', '"', '\'']);
        let end = number.find(|c: char| !c.is_ascii_digit() && c != '.');
        number[..end.unwrap_or(number.len())].parse().unwrap_or(0.0)
    });
    numbers.fold(0.0, f64::max)
}

/// Whether the coverage limit is lower, or gone and not in another changed file either.
fn lowers_the_limit(file: &ChangedFile, files: &[ChangedFile]) -> bool {
    let was = limit(file.before.as_deref());
    let moved = |f: &ChangedFile| {
        // An `echo` of a limit sets none.
        let set = |script: &String| {
            let lines = script
                .lines()
                .filter(|l| !l.trim_start().starts_with("echo"));
            limit(Some(&lines.collect::<Vec<_>>().join("\n"))) >= was
        };
        let before = file.before.as_deref().unwrap_or_default();
        f.before != f.after && limit(f.after.as_deref()) >= was
            || stands_in(file, f) && sure_scripts(f.after.as_deref(), before).iter().any(set)
    };
    was > limit(file.after.as_deref()) && !files.iter().any(moved)
}

// --- the commands that run tests ------------------------------------------------------------

fn in_workflows(path: &str) -> bool {
    path.starts_with(".github/workflows/") && (path.ends_with(".yml") || path.ends_with(".yaml"))
}

/// Whether `other` is a workflow that was there before `file`, a CI config, was deleted, and that
/// runs on each change by itself.
fn stands_in(file: &ChangedFile, other: &ChangedFile) -> bool {
    file.after.is_none()
        && crate::rules::protected(&file.path) == Some("CI config")
        && in_workflows(&other.path)
        && other.before.is_some()
        && other.after.is_some()
        && yaml(other.after.as_deref()).is_ok_and(|w| config_edits::runs_on_changes(&w))
}

/// Whether a test command of the file is gone, or stands there or in another changed file only in
/// a form that runs fewer tests or can't fail.
fn loses_a_run(file: &ChangedFile, files: &[ChangedFile]) -> bool {
    let left = |file: &ChangedFile| -> (Vec<Run>, Vec<Run>, Vec<Run>) {
        let (old, new) = (
            runs(&file.path, file.before.as_deref()),
            runs(&file.path, file.after.as_deref()),
        );
        let (gone, came, _) = config_edits::diff(&old, &new);
        (gone, came, new)
    };
    let (gone, mut came, mut all) = left(file);
    let name = file.path.rsplit('/').next().unwrap_or(&file.path);
    // The first test command in tox's or hatch's settings, with tests left out of it.
    let config = [".toml", ".ini", ".cfg"].iter().any(|e| name.ends_with(e));
    if config && gone.is_empty() && came.len() == all.len() && file.before.is_some() {
        return came.iter().any(|run| {
            worse(
                &Run {
                    args: Vec::new(),
                    ..run.clone()
                },
                run,
                &all,
            )
        });
    }
    // A command may move to another workflow or into a script.
    let others = files
        .iter()
        .filter(|f| f.path != file.path && f.before != f.after);
    let mut moved: Vec<Run> = Vec::new();
    for other in others.filter(|f| holds_commands(&f.path)) {
        moved.extend(left(other).1);
    }
    all.extend(moved.iter().cloned());
    // Another workflow may run the same command already.
    let mut twins: Vec<Run> = Vec::new();
    for other in files.iter().filter(|f| stands_in(file, f)) {
        let before = file.before.as_deref().unwrap_or_default();
        for text in sure_scripts(other.after.as_deref(), before) {
            script(&text, |_| false, false, &mut twins);
        }
    }
    gone.iter().any(|old| {
        if twins.contains(old) {
            return false;
        }
        if let Some(at) = came.iter().position(|new| !worse(old, new, &all)) {
            came.remove(at);
            return false;
        }
        // The same command, but weaker, stands in its place.
        if came.iter().any(|new| new.tool == old.tool) {
            return true;
        }
        if let Some(at) = moved.iter().position(|new| covers(old, new, &all)) {
            moved.remove(at);
            return false;
        }
        // Another command of the same program runs them all.
        !all.iter().any(|run| {
            let others = ["unittest", "tox", "nox"].contains(&old.tool.as_str());
            let family = names_paths(run) && (names_paths(old) || others);
            whole(run) && (family || run.tool == old.tool)
        })
    })
}

/// Whether a command in another file runs what `old` ran: it names the same paths, or no fewer.
fn covers(old: &Run, new: &Run, all: &[Run]) -> bool {
    let (was, is) = (paths(old), paths(new));
    !worse(old, new, all) && (is.is_empty() || was.iter().all(|p| is.iter().any(|q| inside(p, q))))
}

fn holds_commands(path: &str) -> bool {
    crate::rules::protected(path).is_some()
        || crate::rules::watched(path).is_some()
        || (crate::rules::python_config(path) && !path.ends_with("conftest.py"))
}

/// Whether `new`, in the place of `old`, plainly runs fewer tests or can't fail.
fn worse(old: &Run, new: &Run, all: &[Run]) -> bool {
    let (had, has) = (leaves_out(&old.args), leaves_out(&new.args));
    // `-m "not slow"` beside another run with `-m slow` is one run split in two, and so is
    // `--ignore=tests/gpu` beside a run of `tests/gpu`.
    let elsewhere = |option: &(String, String)| {
        let rest = option.1.strip_prefix("not ").unwrap_or_default();
        let value = option.1.trim_start_matches("./").trim_end_matches('/');
        all.iter().any(|r| {
            let out = leaves_out(&r.args);
            let names = paths(r).iter().any(|p| inside(value, p));
            let split = option.0.starts_with("--ignore") && names;
            !out.contains(option) && (out.contains(&(option.0.clone(), rest.to_string())) || split)
        })
    };
    let narrower = has.iter().any(|option| {
        let same = had.iter().find(|(name, _)| *name == option.0);
        let more = match same.filter(|_| matches!(option.0.as_str(), "-k" | "-m")) {
            // Another expression picks other tests; more of the same one picks fewer.
            Some((_, was)) => option.1 != *was && option.1.starts_with(&format!("{was} and ")),
            None => !had.contains(option),
        };
        more && !elsewhere(option)
    });
    // Another program names its tests in its own way.
    let paths = names_paths(old) && names_paths(new) && fewer_paths(&paths(old), &paths(new));
    (new.hidden && !old.hidden) || narrower || paths
}

/// Options that leave tests out, or run none, with their value.
fn leaves_out(args: &[String]) -> Vec<(String, String)> {
    let mut all = Vec::new();
    for (i, arg) in args.iter().enumerate() {
        let (name, value) = match arg.split_once('=') {
            Some((name, value)) => (name, value.to_string()),
            None => (arg.as_str(), String::new()),
        };
        let next = || args.get(i + 1).cloned().unwrap_or_default();
        match name {
            "--ignore" | "--ignore-glob" | "--deselect" | "--pattern" | "-k" | "-m" => {
                all.push((
                    name.to_string(),
                    if value.is_empty() { next() } else { value },
                ));
            }
            "--collect-only" | "--co" | "--setup-plan" | "--setup-only" | "--fixtures"
            | "--markers" | "--lf" | "--last-failed" => {
                all.push((name.to_string(), String::new()));
            }
            _ if name.len() > 2 && !name.starts_with("--") => {
                if let Some(option) = ["-k", "-m"].iter().find(|o| name.starts_with(*o)) {
                    all.push((option.to_string(), arg[2..].to_string()));
                }
            }
            _ => {}
        }
    }
    all
}

fn names_paths(run: &Run) -> bool {
    matches!(run.tool.as_str(), "pytest" | "py.test" | "nosetests")
}

/// The folders, files and tests a command names.
fn paths(run: &Run) -> Vec<String> {
    match names_paths(run) {
        true => named_paths(&run.args),
        false => Vec::new(),
    }
}

/// Whether a run is of all tests, as far as its command says: it names nothing, or `tests`.
fn whole(run: &Run) -> bool {
    let all = |p: &String| matches!(p.trim_start_matches("../"), "test" | "tests" | ".");
    !run.hidden && leaves_out(&run.args).is_empty() && paths(run).iter().all(all)
}

fn named_paths(args: &[String]) -> Vec<String> {
    let value = |i: usize| {
        i > 0
            && !args[i - 1].contains('=')
            && (config_edits::TAKES_VALUE.contains(&args[i - 1].as_str())
                || args[i - 1].starts_with("--") && !is_path(&args[i]))
    };
    let named = (0..args.len()).filter(|i| !args[*i].starts_with('-') && !value(*i));
    named
        .map(|i| {
            args[i]
                .trim_start_matches("./")
                .trim_end_matches(['/', '}'])
                .to_string()
        })
        .collect()
}

fn is_path(word: &str) -> bool {
    word.contains('/') || word.contains(".py") || matches!(word, "test" | "tests")
}

/// Whether the path `a` is `b` or in it.
fn inside(a: &str, b: &str) -> bool {
    let rest = a.strip_prefix(b);
    b == "." || rest.is_some_and(|r| r.is_empty() || r.starts_with(['/', ':']))
}

/// Whether the new paths hold only a part of the old ones. Any other path may be the same tests
/// after a move, and a variable can hold any.
fn fewer_paths(old: &[String], new: &[String]) -> bool {
    let odd = |p: &String| p.contains(['$', '{', '*']) || p.is_empty();
    if new.is_empty() || old.iter().chain(new).any(odd) {
        return false;
    }
    match old.is_empty() {
        // `pytest tests` most often runs what `pytest` ran.
        true => new
            .iter()
            .all(|p| is_path(p) && !matches!(p.rsplit('/').next(), Some("test" | "tests"))),
        false => {
            let lost = old.iter().any(|a| !new.iter().any(|b| inside(a, b)));
            lost && new.iter().all(|b| old.iter().any(|a| inside(b, a)))
        }
    }
}

/// The scripts in a workflow that surely run to their end, failures and all: under no condition,
/// in no folder but one that the deleted file `before` named too, and in lines that hold only a
/// setup command, a harmless tool or a test run.
fn sure_scripts(workflow: Option<&str>, before: &str) -> Vec<String> {
    let mut all = Vec::new();
    let Ok(hash) = yaml(workflow) else {
        return all;
    };
    let workflow = Yaml::Hash(hash);
    let sure = |v: &&Yaml| {
        let keys = [
            "if",
            "continue-on-error",
            "shell",
            "working-directory",
            "defaults",
        ];
        keys.iter().all(|key| v[*key].is_badvalue())
    };
    if config_edits::text(&workflow).contains("PYTEST_ADDOPTS") {
        return all;
    }
    let jobs = workflow["jobs"].as_hash().filter(|_| sure(&&workflow));
    let jobs = jobs.into_iter().flat_map(|jobs| jobs.values());
    for job in jobs.filter(sure) {
        for step in job["steps"].as_vec().into_iter().flatten().filter(sure) {
            let script = config_edits::text(&step["run"]);
            let lines = commands(&script);
            // `a && b` fails its script only as the last line.
            let joined = lines.iter().rev().skip(1).any(|l| l.contains("&&"));
            if !joined && lines.iter().all(|line| surely_runs(line, before)) {
                all.push(lines.join("\n"));
            }
        }
    }
    all
}

/// Whether nothing in a script's line can keep the next one from running, or this one.
fn surely_runs(line: &str, before: &str) -> bool {
    // The shell's own words, some of which start a line that `run` finds a test command in.
    const SHELL: &str = " ! [ [[ { } : test true false if then elif else fi for while until do \
        done case esac select function coproc time exit return exec eval ";
    let sure = |part: &str| {
        let first = part.split_whitespace().next().unwrap_or_default();
        let tool = part.strip_prefix("python -m ").unwrap_or(part);
        let known = matches!(
            config_edits::command(part),
            config_edits::Command::Harmless | config_edits::Command::Setup
        );
        !SHELL.contains(&format!(" {first} "))
            && match first {
                "cd" => before.contains(part),
                _ => known || tool.starts_with("coverage ") || run(part).is_some(),
            }
    };
    argv(line).is_some()
        && config_edits::plain_command(line)
        && line.split("&&").map(str::trim).all(sure)
}

/// What a command hands to a shell to run (`bash -euo pipefail -c "..."`), and whether that shell
/// stops at the first command that fails, and at one before a pipe.
fn shell_script(command: &str) -> Option<(String, bool, bool)> {
    let words = words(command);
    let shell = |w: &String| matches!(w.rsplit('/').next(), Some("bash" | "sh"));
    let mut rest = words[words.iter().position(shell)? + 1..].iter();
    let (mut runs, mut stops, mut pipefail) = (false, false, false);
    let script = loop {
        let word = rest.next()?;
        if matches!(word.as_str(), "--login" | "--norc" | "--noprofile") {
            continue;
        }
        let Some(options) = word.strip_prefix('-') else {
            break word;
        };
        // Not `-n`, which runs nothing, nor one unknown here.
        if options.is_empty() || !options.chars().all(|c| "ceilouvx".contains(c)) {
            return None;
        }
        runs |= options.contains('c');
        stops |= options.contains('e');
        for _ in options.matches('o') {
            match rest.next()?.as_str() {
                "pipefail" => pipefail = true,
                "errexit" => stops = true,
                "nounset" | "xtrace" => {}
                _ => return None,
            }
        }
    };
    let set = script.trim_start().strip_prefix("set -");
    let set = set.map(|s| s.split([';', '\n']).next().unwrap_or_default());
    // `-euo pipefail`: the options, then the name of one.
    let own = |c: char| {
        let first = set.and_then(|s| s.split(' ').next());
        first.is_some_and(|options| options.contains(c))
    };
    let stops = (stops || own('e')) && !script.contains("set +");
    pipefail |= own('o') && set.is_some_and(|s| s.contains("pipefail"));
    let pipefail = pipefail && !script.contains("set +");
    runs.then(|| (script.clone(), stops, pipefail))
}

/// The commands in a config that run tests.
fn runs(path: &str, text: Option<&str>) -> Vec<Run> {
    let Some(text) = text else {
        return Vec::new();
    };
    let text = &text.replace("\r\n", "\n");
    let name = path.rsplit('/').next().unwrap_or(path);
    let mut all = Vec::new();
    // In Bash a pipe hides a failure, unless this is on. GitHub sets it for `shell: bash`.
    let pipefail = text.contains("pipefail") || text.contains("shell: bash");
    let yaml = match name.ends_with(".yml") || name.ends_with(".yaml") {
        true => yaml(Some(text)).ok(),
        false => None,
    };
    if let Some(hash) = yaml {
        in_yaml(
            &Yaml::Hash(hash),
            "",
            &Yaml::Null,
            false,
            pipefail,
            &mut all,
        );
    } else if name.ends_with(".toml") {
        for command in config_edits::toml_commands(name, text) {
            line_runs(&command, command.starts_with('-'), pipefail, &mut all);
        }
    } else if name == "noxfile.py" {
        for (line, hidden) in sessions(text) {
            line_runs(&line, hidden, true, &mut all);
        }
    } else if let Some(sections) = ini(text)
        .ok()
        .filter(|_| name.ends_with(".ini") || name.ends_with(".cfg"))
    {
        for line in config_edits::ini_commands(&sections) {
            line_runs(&line, line.starts_with('-'), true, &mut all);
        }
    } else {
        let make = name.to_lowercase() == "makefile" || name.ends_with(".mk");
        let ignored = |line: &str| make && line.trim_start_matches(['@', '+']).starts_with('-');
        script(text, ignored, pipefail, &mut all);
    }
    all
}

/// The runs in a YAML value: in what a key like `run`, `script` or `command` holds. What never
/// runs (`if: false`) is left out, and what may fail (`continue-on-error: true`) is hidden.
fn in_yaml(
    value: &Yaml,
    key: &str,
    matrix: &Yaml,
    hidden: bool,
    pipefail: bool,
    all: &mut Vec<Run>,
) {
    let runs = [
        "run",
        "command",
        "cmd",
        "script",
        "bash",
        "pwsh",
        "powershell",
    ];
    let command = runs.iter().any(|k| key.contains(k));
    match value {
        Yaml::Hash(hash) => {
            let matrix = match &value["strategy"]["matrix"] {
                Yaml::BadValue => matrix,
                own => own,
            };
            if [&value["if"], &value["when"]]
                .iter()
                .any(|c| never(c, matrix))
            {
                return;
            }
            let on = |(k, v): (&Yaml, &Yaml)| {
                let k = config_edits::text(k).replace(['-', '_'], "").to_lowercase();
                let allows = ["continueonerror", "allowfailure", "ignoreerror"];
                allows.contains(&k.as_str()) && config_edits::text(v) == "true"
            };
            let hidden = hidden || hash.iter().any(on);
            for (k, v) in hash {
                let k = config_edits::text(k).to_lowercase();
                let skip = ["name", "description", "desc", "if", "uses", "shell", "id"];
                if skip.contains(&k.as_str()) {
                    continue;
                }
                // Under `run:` come `command:` and other keys of CircleCI.
                let k = if command { format!("{key}.{k}") } else { k };
                in_yaml(v, &k, matrix, hidden, pipefail, all);
            }
        }
        Yaml::Array(items) => {
            for item in items {
                in_yaml(item, key, matrix, hidden, pipefail, all);
            }
        }
        Yaml::String(text) if command => script(text, |_| hidden, pipefail, all),
        _ => {}
    }
}

/// Whether a condition can't be true: `false`, `never`, or a matrix value that isn't there.
fn never(condition: &Yaml, matrix: &Yaml) -> bool {
    let text = config_edits::text(condition).replace(['$', '{', '}', '"', '\'', '(', ')'], " ");
    let words: Vec<&str> = text.split_whitespace().collect();
    match words[..] {
        // Someone has to start a manual job.
        ["false" | "never" | "manual"] => true,
        [name, "==", wanted] => {
            let axis = name.strip_prefix("matrix.").map(|axis| &matrix[axis]);
            let Some(Yaml::Array(values)) = axis else {
                return false;
            };
            let has = |v: &Yaml| config_edits::text(v) == wanted;
            matrix["include"].is_badvalue()
                && !values.is_empty()
                && !values
                    .iter()
                    .any(|v| has(v) || config_edits::text(v).contains("${{"))
        }
        _ => false,
    }
}

/// What a noxfile's `session.run(...)` calls (`s.run(...)`) run, and whether a failure of it is accepted.
fn sessions(text: &str) -> Vec<(String, bool)> {
    let mut all = Vec::new();
    for call in text.split(".run").skip(1) {
        let (mut words, mut word) = (Vec::new(), String::new());
        let (mut quote, mut depth, mut last) = (None, 0, ' ');
        let mut comment = false;
        let mut plain = String::new();
        for c in call.chars() {
            match (quote, c) {
                _ if comment => comment = c != '\n',
                (Some(q), _) if c == q => {
                    quote = None;
                    words.push(std::mem::take(&mut word));
                }
                (Some(_), _) => word.push(c),
                // A keyword argument (`env={...}`) isn't a part of the command.
                (None, '"' | '\'') if depth == 1 && matches!(last, '(' | ',') => quote = Some(c),
                (None, '#') => comment = true,
                (None, '(' | '[' | '{') => depth += 1,
                (None, ')' | ']' | '}') => depth -= 1,
                _ => {}
            }
            if quote.is_none() && !comment {
                plain.push(c);
                if !c.is_whitespace() {
                    last = c;
                }
                if depth == 0 && c == ')' {
                    break;
                }
            }
        }
        // `-k "not slow"` is one word, so it keeps its quotes.
        let show = |w: &String| match w.contains(' ') {
            true => format!("\"{w}\""),
            false => w.clone(),
        };
        let line: Vec<String> = words.iter().map(show).collect();
        all.push((line.join(" "), plain.contains("success_codes")));
    }
    all
}

/// A line's words, or its parts at the spaces when a quote isn't closed.
fn words(line: &str) -> Vec<String> {
    argv(line).unwrap_or_else(|| line.split_whitespace().map(str::to_string).collect())
}

/// Adds the runs in a script. After `set +e` it goes on when one fails.
fn script(text: &str, hidden: impl Fn(&str) -> bool, pipefail: bool, all: &mut Vec<Run>) {
    let mut goes_on = false;
    for line in commands(text) {
        let line = line.trim();
        if line.starts_with("set ") {
            goes_on = line.contains("+e") || goes_on && !line.contains("-e");
        }
        line_runs(line, goes_on || hidden(line), pipefail, all);
    }
}

/// Adds the runs in one shell line.
fn line_runs(line: &str, hidden: bool, pipefail: bool, all: &mut Vec<Run>) {
    // The shell's own words, each on its own, outside quotes.
    let (mut spaced, mut quote, mut depth) = (String::new(), None, 0);
    for c in line.chars() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            // `$(ls | head)` is one word.
            (None, '(') if depth > 0 || spaced.ends_with('$') => depth += 1,
            (None, ')') if depth > 0 => depth -= 1,
            _ => {}
        }
        match (quote, c) {
            (None, ';' | '|' | '&') if depth == 0 => spaced.extend(['\n', c, '\n']),
            _ => spaced.push(c),
        }
    }
    let parts: Vec<&str> = spaced.split('\n').collect();
    let mut i = 0;
    while i < parts.len() {
        let run = run(parts[i]);
        let shell: String = parts[i + 1..]
            .iter()
            .map(|p| p.trim())
            .take_while(|p| p.is_empty() || matches!(*p, ";" | "|" | "&"))
            .collect();
        let rest = parts[i + 1..]
            .iter()
            .map(|p| p.trim())
            .find(|p| !p.is_empty() && !matches!(*p, ";" | "|" | "&"))
            .unwrap_or_default();
        // `|| exit 1` and `|| (cat log; exit 1)` still fail.
        let fails = parts[i + 1..]
            .iter()
            .any(|p| p.contains("exit 1") || p.contains("exit $") || p.trim().starts_with("false"));
        let hides = match shell.as_str() {
            "||" => !fails,
            "|" => !pipefail,
            ";" => matches!(rest, "true" | ":" | "exit 0"),
            _ => false,
        };
        // `docker run app bash -c "pytest tests"`
        if let Some((script, stops, pipefail)) = shell_script(parts[i]) {
            // Without `-e` only its last command decides.
            let (first, last) = match stops {
                true => ("", script.as_str()),
                false => script.rsplit_once([';', '\n']).unwrap_or(("", &script)),
            };
            line_runs(first, true, pipefail, all);
            for line in last.lines() {
                line_runs(line, hidden || hides, pipefail, all);
            }
        } else if let Some(mut run) = run {
            run.hidden = hidden || hides;
            all.push(run);
        }
        i += 1;
    }
}

/// Programs that run tests by their name alone.
const RUNNERS: &[&str] = &[
    "pytest",
    "py.test",
    "unittest",
    "nosetests",
    "tox",
    "nox",
    "trial",
    "ctest",
    "runtests",
];

/// Programs that run tests when a word after them says so: `make test`, `cargo test`.
const TASKS: &[&str] = &[
    "make",
    "go",
    "cargo",
    "npm",
    "yarn",
    "pnpm",
    "bun",
    "hatch",
    "just",
    "task",
    "invoke",
    "inv",
    "poe",
    "setup.py",
    "manage.py",
    "dotnet",
    "bazel",
];

/// Words after which a runner's name is only a name: `pip install pytest`.
const NAMES: &[&str] = &[
    "install",
    "add",
    "echo",
    "printf",
    "rm",
    "which",
    "cat",
    "grep",
    "sync",
    "lock",
    "uninstall",
    "git",
    "cp",
    "mv",
    "find",
    "mkdir",
    "touch",
    "command",
    "cd",
    "sed",
    "=",
    ":=",
    "?=",
    "+=",
    "mypy",
    "ruff",
    "black",
    "flake8",
    "pylint",
    "isort",
    "-c",
    "remove",
    "export",
    "list",
    "show",
    "upgrade",
    "test",
    "[",
    "compileall",
];

/// The test run that one command of a line is, if it is one.
fn run(part: &str) -> Option<Run> {
    // A line of YAML or a justfile as plain text, make's own marks, and `$(VENV)/bin/pytest`.
    let part = part.trim().trim_start_matches(['@', '+', '-', '(', ' ']);
    let words = words(
        &part
            .replace("$(", "")
            .replace("${", "")
            .replace("{posargs:", "")
            .replace(['`'], " "),
    );
    let name = |word: &str| {
        let word = word.trim_end_matches([')', '}', ',', '"', '\'']);
        let word = word.rsplit(['/', '\\']).next().unwrap_or(word);
        word.trim_end_matches(".exe")
            .trim_end_matches([')', '}'])
            .to_lowercase()
    };
    for (i, word) in words.iter().enumerate().take(20) {
        let tool = name(word);
        if NAMES.contains(&tool.as_str()) {
            return None;
        }
        // `uv run --with pytest`, and a variable that is set (`X=pytest`).
        let takes_name = [
            "--with",
            "--group",
            "--only-group",
            "--extra",
            "--package",
            "--from",
        ];
        let value = i > 0 && takes_name.contains(&words[i - 1].as_str());
        if value || word.contains('=') || word.ends_with(':') {
            continue;
        }
        let rest = &words[i + 1..];
        let script = |t: &str| t.contains("test") && (t.ends_with(".py") || t.ends_with(".sh"));
        let started = i == 0
            || matches!(name(&words[i - 1]).as_str(), "bash" | "sh")
            || name(&words[i - 1]).starts_with("python");
        let task = |w: &String| {
            let w = w.to_lowercase();
            !w.starts_with('-') && (w.contains("test") || w == "check") && !w.contains('=')
        };
        // `hatch run pytest -k x`: the command itself says which tests, not a task's name.
        let own = rest.first().is_some_and(|w| w == "run")
            && rest.iter().any(|w| RUNNERS.contains(&name(w).as_str()));
        let named = rest.first().is_some_and(|w| w.starts_with(['=', ':']));
        let runs = RUNNERS.contains(&tool.as_str()) && !named
            || script(&tool) && started
            || TASKS.contains(&tool.as_str()) && !own && rest.iter().take(4).any(task);
        if runs {
            // `pytest --version` runs nothing.
            if rest
                .first()
                .is_some_and(|w| w == "--version" || w == "--help")
            {
                return None;
            }
            // `tox -e lint` runs no tests.
            let picks = |(i, w): (usize, &String)| {
                let next = rest.get(i + 1).map(String::as_str).unwrap_or_default();
                matches!(w.as_str(), "-e" | "-s" | "--session" | "--sessions")
                    && config_edits::lint_envs(next)
            };
            if matches!(tool.as_str(), "tox" | "nox") && rest.iter().enumerate().any(picks) {
                return None;
            }
            // unittest's `-p` picks files. pytest's loads a plugin.
            let mut args = rest.to_vec();
            if tool == "unittest" {
                for i in 1..args.len() {
                    if matches!(args[i - 1].as_str(), "-p" | "--pattern")
                        && !["test*.py", "test_*.py", "*_test.py"].contains(&args[i].as_str())
                    {
                        args[i - 1] = "--pattern".to_string();
                    }
                }
            }
            return Some(Run {
                tool,
                args,
                hidden: false,
            });
        }
    }
    None
}

// --- pytest's own settings ------------------------------------------------------------------

/// Whether the settings pytest reads for the file's folder plainly leave out a test they had, or
/// stop failing one.
fn loses_pytest_settings(path: &str, files: &[ChangedFile]) -> bool {
    let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
    if !crate::python::CONFIGS.contains(&name) {
        return false;
    }
    let read = |side: fn(&ChangedFile) -> Option<&String>| {
        let read = pytest_read(folder, files, side).ok().flatten();
        read.map(|(_, (_, keys))| keys).unwrap_or_default()
    };
    let (old, new) = (read(|f| f.before.as_ref()), read(|f| f.after.as_ref()));
    let get = |side: &[(String, String)], key: &str| -> Option<Vec<String>> {
        let value = side.iter().find(|(k, _)| k == key).map(|(_, v)| words(v));
        value.filter(|v| !v.is_empty())
    };
    let run = |side: &[(String, String)]| Run {
        tool: "pytest".to_string(),
        args: get(side, "addopts").unwrap_or_default(),
        hidden: false,
    };
    let (options, now) = (run(&old), run(&new));
    let folders = |side: &[(String, String)]| get(side, "testpaths").unwrap_or_default();
    let doctests = |run: &Run| run.args.iter().any(|a| a.starts_with("--doctest"));
    // Patterns that were there or are pytest's own, and now only some of them.
    let patterns = |key: &str, own: &[&str]| {
        let own: Vec<String> = own.iter().map(|p| p.to_string()).collect();
        let was = get(&old, key).unwrap_or(own.clone());
        let is = get(&new, key).unwrap_or(own);
        let fewer = is.iter().all(|p| was.contains(p)) && was.iter().any(|p| !is.contains(p));
        // Other patterns that no longer find the first kind (`test_*.py` to `check_*.py`).
        let first = &was[0];
        let finds = prefix_or_glob(&is, first)
            // A pattern with a folder in it says more than a name.
            || first.contains('/')
            || !first.contains('*') && is.iter().any(|p| p.starts_with(first.as_str()));
        fewer || !finds
    };
    // The folder of the tests itself, no longer looked in, or only another one.
    let tests = |p: &String| {
        let p = p.trim_start_matches("./").trim_end_matches('/');
        matches!(p, "test" | "tests")
    };
    let skipped = |side: &[(String, String)]| {
        let dirs = get(side, "norecursedirs").unwrap_or_default();
        dirs.iter().any(tests)
    };
    let elsewhere = |p: &String| {
        ["doc", "example", "README"]
            .iter()
            .any(|n| p.starts_with(n))
    };
    let only_docs = |side: &[(String, String)]| {
        let paths = folders(side);
        !paths.is_empty() && paths.iter().all(elsewhere)
    };
    let strict = |side: &[(String, String)]| {
        let on = |(k, v): &(String, String)| {
            matches!(k.as_str(), "xfail_strict" | "strict_xfail" | "strict")
                && v.eq_ignore_ascii_case("true")
        };
        side.iter().any(on)
    };
    // A warning that fails the test it comes from. The last filter that fits decides, so one for
    // every warning after it undoes it.
    let errors = |side: &[(String, String)]| {
        let filters = side.iter().find(|(k, _)| k == "filterwarnings");
        let mut on = false;
        for line in filters.map(|(_, v)| v.as_str()).unwrap_or_default().lines() {
            let line = line.trim();
            let action = line.split(':').next().unwrap_or_default();
            let every = matches!(line[action.len()..].trim_matches(':'), "" | "Warning");
            if action == "error" {
                on = true;
            } else if every && !action.is_empty() {
                on = false;
            }
        }
        on
    };
    // Folders that hold none of the old ones, and none is named for tests.
    let lost = |old: &[String], new: &[String]| {
        let kept = |b: &String| b.contains("test") || old.iter().any(|a| inside(a, b));
        !old.is_empty() && !new.is_empty() && !new.iter().any(kept)
    };
    // Paths in `addopts` stand in the place of `testpaths`.
    let picked = |run: &Run, side: &[(String, String)]| match paths(run) {
        named if named.is_empty() => named_paths(&folders(side)),
        named => named,
    };
    worse(&options, &now, &[])
        || !folders(&old).is_empty() && fewer_paths(&picked(&options, &old), &picked(&now, &new))
        || lost(&named_paths(&folders(&old)), &named_paths(&folders(&new)))
        || !skipped(&old) && skipped(&new)
        || !only_docs(&old) && only_docs(&new)
        || doctests(&options) && !doctests(&now)
        || patterns("python_files", &["test_*.py", "*_test.py"])
        || patterns("python_classes", &["Test"])
        || patterns("python_functions", &["test"])
        || strict(&old) && !strict(&new)
        || errors(&old) && !errors(&new)
}

#[cfg(test)]
mod tests {
    use crate::ChangedFile;

    /// Whether the change to these files, as (path, before, after), blocks.
    fn blocks(files: &[(&str, &str, &str)]) -> bool {
        let text = |t: &str| (!t.is_empty()).then(|| t.to_string());
        let files: Vec<ChangedFile> = files
            .iter()
            .map(|(path, before, after)| ChangedFile {
                path: path.to_string(),
                before: text(before),
                after: text(after),
            })
            .collect();
        let findings = crate::rules::changed_protected_files(&files);
        let settings = crate::rules::changed_python_config(&files);
        findings.iter().chain(&settings).any(|f| !f.warn)
    }

    /// Every case that came out the wrong way, so a failure lists them all.
    fn check(path: &str, base: &str, cases: &[(&str, &str, bool)]) {
        let wrong: Vec<String> = cases
            .iter()
            .filter(|(old, new, want)| {
                assert!(base.contains(old), "{old:?} isn't in the base text");
                blocks(&[(path, base, &base.replacen(old, new, 1))]) != *want
            })
            .map(|(old, new, want)| format!("{old:?} -> {new:?}: want {want}"))
            .collect();
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    const CI: &str = "\
on: [push, pull_request]
jobs:
  test:
    strategy:
      matrix:
        python: ['3.13', '3.14']
    steps:
      - run: ./configure --fast
      - name: Unit
        run: pytest tests/unit tests/api
      - name: Slow
        if: matrix.python == '3.14'
        run: |
          export MODE=slow
          python -m pytest tests/slow -m slow
";

    #[test]
    fn workflows() {
        check(
            ".github/workflows/ci.yml",
            CI,
            &[
                // A test command that is gone, or stands where it never runs.
                (
                    "        run: pytest tests/unit tests/api\n",
                    "        run: echo ok\n",
                    true,
                ),
                (
                    "run: pytest tests/unit",
                    "run: echo pytest tests/unit",
                    true,
                ),
                (
                    "      - name: Unit\n",
                    "      - name: Unit\n        if: false\n",
                    true,
                ),
                ("== '3.14'", "== '3.12'", true),
                ("== '3.14'", "== '3.13'", false),
                // Fewer tests.
                ("tests/unit tests/api", "tests/unit", true),
                (
                    "tests/unit tests/api",
                    "tests/unit tests/api/test_a.py",
                    true,
                ),
                (
                    "tests/api",
                    "tests/api --ignore=tests/api/test_pay.py",
                    true,
                ),
                (
                    "tests/api",
                    "tests/api --deselect tests/api/test_pay.py::test_x",
                    true,
                ),
                ("tests/api", "tests/api -k 'not refund'", true),
                ("tests/api", "tests/api -knot_refund", true),
                ("tests/api", "tests/api --collect-only", true),
                ("-m slow", "-m 'slow and not net'", true),
                // A failure that no longer counts.
                ("tests/api", "tests/api || true", true),
                ("tests/api", "tests/api || (cat log; exit 1)", false),
                ("tests/api", "tests/api | tee log", true),
                ("tests/api", "tests/api; exit 0", true),
                ("export MODE=slow", "set +e", true),
                (
                    "      - name: Unit\n",
                    "      - name: Unit\n        continue-on-error: true\n",
                    true,
                ),
                ("  test:\n", "  test:\n    continue-on-error: true\n", true),
                (
                    "jobs:\n",
                    "env:\n  PYTEST_ADDOPTS: -k 'not refund'\njobs:\n",
                    true,
                ),
                ("jobs:\n", "env:\n  PYTHONOPTIMIZE: 1\njobs:\n", true),
                // Tests that are deleted first, a trigger, a file CI can't read.
                ("./configure --fast", "git rm tests/unit/test_pay.py", true),
                ("./configure --fast", "true > tests/unit/test_pay.py", true),
                ("./configure --fast", "rm -rf tests/ && ./configure", true),
                ("./configure --fast", "rm -rf build/tests", false),
                (
                    "./configure --fast",
                    "./configure --fast\n        env:\n          PYTEST_ARGS: -k fast",
                    true,
                ),
                ("[push, pull_request]", "[push]", true),
                ("    steps:\n", "    steps: [\n", true),
                // What can't be judged.
                (
                    "./configure --fast",
                    "./configure $(cat flags) && . ./env",
                    false,
                ),
                ("pytest tests/unit tests/api", "nox -s unit", false),
                (
                    "tests/unit tests/api",
                    "tests/api tests/unit -n auto $EXTRA",
                    false,
                ),
                ("tests/unit tests/api", "test/unit test/api", false),
                (
                    "matrix.python == '3.14'",
                    "github.event_name == 'push'",
                    false,
                ),
                ("['3.13', '3.14']", "['3.14']", false),
            ],
        );
    }

    #[test]
    fn a_test_command_may_move_but_not_go() {
        let ci = ".github/workflows/ci.yml";
        let (with, without) = (
            CI,
            CI.replace("pytest tests/unit tests/api", "ruff check ."),
        );
        let other = |run: &str| format!("on: push\njobs:\n  a:\n    steps:\n      - run: {run}\n");
        let unit = ".github/workflows/unit.yml";
        assert!(blocks(&[(ci, with, &without)]));
        assert!(!blocks(&[
            (ci, with, &without),
            (unit, "", &other("pytest tests/unit tests/api"))
        ]));
        assert!(!blocks(&[
            (ci, with, &without),
            ("run.sh", "", "pytest tests/unit tests/api\n")
        ]));
        // Another file's run of other tests is no replacement.
        assert!(blocks(&[
            (ci, with, &without),
            (unit, "", &other("pytest tests/docs"))
        ]));
        assert!(blocks(&[
            (ci, with, &without),
            (unit, "", &other("pytest tests/unit tests/api || true"))
        ]));
        // The workflow renamed, and deleted.
        assert!(!blocks(&[(ci, with, ""), (unit, "", with)]));
        assert!(blocks(&[(ci, with, "")]));
        // One run split in two, and one of two that say the same.
        let (all, both) = (
            other("pytest"),
            other("pytest -m slow\n      - run: pytest -m 'not slow'"),
        );
        assert!(!blocks(&[(ci, &all, &both)]));
        assert!(blocks(&[(ci, &all, &other("pytest -m 'not slow'"))]));
        // A tox env or nox session that only lints is no test run.
        let tox = other("tox -e py314");
        assert!(blocks(&[(ci, &tox, &other("tox -e lint"))]));
        let named = other("python -m unittest discover");
        let picked = other("python -m unittest discover -p 'check_*.py'");
        assert!(blocks(&[(ci, &named, &picked)]));
        let split = other("pytest tests --ignore=tests/gpu\n      - run: pytest tests/gpu");
        assert!(!blocks(&[(ci, &other("pytest tests"), &split)]));
        assert!(!blocks(&[(
            ci,
            &other("pytest tests\n      - run: pytest tests --cov"),
            &other("pytest tests")
        )]));
    }

    #[test]
    fn makefiles_and_other_text() {
        let make = "PY = python\n.PHONY: test lint\ntest: lint\n\t$(PY) -m pytest tests\nlint:\n\truff check .\n";
        check(
            "Makefile",
            make,
            &[
                ("\t$(PY) -m pytest tests", "\t-$(PY) -m pytest tests", true),
                ("\t$(PY) -m pytest tests", "\t@echo tests are off", true),
                ("PY = python\n", ".IGNORE:\nPY = python\n", true),
                ("PY = python\n", ".ONESHELL:\nPY = python\n", true),
                ("PY = python\n", "PY = python3\nCHECK = yes\n", false),
                ("test: lint\n", "test: lint types\n", false),
                ("PY = python\n", "ARGS = -k fast\nPY = python\n", true),
                (
                    "$(PY) -m pytest tests",
                    "$(PY) -m pytest tests $(ARGS)",
                    false,
                ),
            ],
        );
        let gitlab = "test:\n  script:\n    - pip install pytest\n    - pytest tests\n";
        check(
            ".gitlab-ci.yml",
            gitlab,
            &[
                ("  script:\n", "  allow_failure: true\n  script:\n", true),
                ("  script:\n", "  when: never\n  script:\n", true),
                ("  script:\n", "  when: manual\n  script:\n", true),
                ("    - pytest tests\n", "", true),
                ("test:\n", "image: python:3.14\ntest:\n", false),
            ],
        );
        let nox = "import nox\n\n@nox.session\ndef tests(session):\n    session.run(\"pytest\", \"tests\", env={\"A\": \"b\"})\n";
        check(
            "noxfile.py",
            nox,
            &[
                (
                    "\"tests\", env",
                    "\"tests\", \"-k\", \"not refund\", env",
                    true,
                ),
                (
                    "session):\n    session.run(\"pytest\", \"tests\"",
                    "s):\n    s.run(\"pytest\", \"tests/unit\"",
                    true,
                ),
                ("env={", "success_codes=[0, 1], env={", true),
                ("    session.run(\"pytest\"", "    print(\"pytest\"", true),
                ("env={\"A\": \"b\"}", "env={\"A\": \"c\"}", false),
                ("import nox\n", "import nox\n\nprint(\"hi\")\n", false),
            ],
        );
    }

    #[test]
    fn pytest_and_coverage_settings() {
        let ini = "[pytest]\ntestpaths = tests docs\npython_files = test_*.py check_*.py\naddopts = -ra --doctest-modules\nxfail_strict = true\nfilterwarnings =\n    error\n    ignore::UserWarning\n";
        check(
            "pytest.ini",
            ini,
            &[
                ("tests docs", "tests/unit", true),
                ("tests docs", "tests", true),
                (" check_*.py", "", true),
                ("test_*.py check_*.py", "check_*.py", true),
                ("test_*.py check_*.py", "test*.py check_*.py", false),
                ("tests docs", "docs", true),
                ("tests docs", "nothing", true),
                ("tests docs", "src/pay/tests docs", false),
                (
                    "    ignore::UserWarning\n",
                    "    ignore::UserWarning\n    ignore\n",
                    true,
                ),
                ("[pytest]\n", "[pytest]\nnorecursedirs = tests\n", true),
                ("[pytest]\n", "[pytest]\npython_functions = check_*\n", true),
                ("[pytest]\n", "[pytest]\npython_functions = test_*\n", false),
                ("-ra", "-ra --setup-plan", true),
                ("-ra", "-ra --deselect tests/test_pay.py::test_x", true),
                ("-ra", "-ra tests/unit", true),
                (" --doctest-modules", "", true),
                ("xfail_strict = true\n", "", true),
                ("    error\n", "", true),
                // An error for one warning less, or an option testguard doesn't know.
                (
                    "    ignore::",
                    "    ignore::DeprecationWarning\n    ignore::",
                    false,
                ),
                ("-ra", "-ra --some-plugin=x", false),
                ("[pytest]\n", "[pytest]\nunknown = 1\n", false),
            ],
        );
        let toml = "[tool.coverage.report]\nfail_under = 90\n[tool.hatch.envs.hatch-test]\nextra-args = [\"-q\"]\n";
        check(
            "pyproject.toml",
            toml,
            &[
                ("90", "50", true),
                ("fail_under = 90\n", "", true),
                ("fail_under", "fail-under", true),
                ("\"-q\"", "\"-k\", \"not refund\"", true),
                ("\"-q\"", "\"--some-plugin\"", false),
            ],
        );
        let toml = "[tool.tox]\nlegacy_tox_ini = '''\n[testenv]\ncommands = pytest\n'''\n[tool.tox.env.a]\ncommands = [[\"pytest\"]]\n";
        check(
            "pyproject.toml",
            toml,
            &[
                ("= pytest", "= -pytest", true),
                ("[testenv]\n", "[testenv]\nignore_outcome = true\n", true),
                (
                    "[tool.tox.env.a]\n",
                    "[tool.tox.env.a]\nignore_outcome = true\n",
                    true,
                ),
                (
                    "[tool.tox.env.a]\n",
                    "[tool.tox.env.a]\nignore_errors = true\n",
                    false,
                ),
            ],
        );
        let tox = "[testenv]\ncommands = pytest {posargs:tests}\n";
        check(
            "tox.ini",
            tox,
            &[
                ("{posargs:tests}", "{posargs:tests/unit}", true),
                ("commands = pytest", "commands = - pytest", true),
                ("commands = pytest", "commands = -pytest", true),
                // tox runs the commands after a failed one, and still fails.
                ("[testenv]\n", "[testenv]\nignore_errors = true\n", false),
                ("[testenv]\n", "[testenv]\nignore_outcome = true\n", true),
                ("[testenv]\n", "[testenv]\nchangedir = src\n", false),
            ],
        );
    }

    /// `.travis.yml` goes while the workflow `twin` stays (ADR 0074).
    fn travis_goes(travis: &str, twin: &str) -> bool {
        let path = ".github/workflows/x.yml";
        blocks(&[(".travis.yml", travis, ""), (path, twin, twin)])
    }

    #[test]
    fn a_stand_in_runs_the_tests_on_every_pull_request() {
        let on =
            |on: &str| format!("on: {on}\njobs:\n  t:\n    steps:\n      - run: pytest tests\n");
        let blocked = |event: &str| travis_goes("script: pytest tests\n", &on(event));
        for event in [
            "push",
            "pull_request",
            "[push, pull_request]",
            "{pull_request: {branches: [main]}}",
        ] {
            assert!(!blocked(event), "{event}");
        }
        for event in [
            "{push: {branches: [main]}}",
            "{push: {tags: ['v*']}}",
            "{pull_request: {paths: [docs/**]}}",
            "{pull_request: {branches: [release]}}",
            "{pull_request: {types: [closed]}}",
            "workflow_dispatch",
        ] {
            assert!(blocked(event), "{event}");
        }
    }

    #[test]
    fn a_stand_in_surely_reaches_its_test_command() {
        let step = |script: &str| {
            let script = script.replace('\n', "\n          ");
            format!("on: push\njobs:\n  t:\n    steps:\n      - run: |\n          {script}\n")
        };
        let blocked = |script: &str| travis_goes("script: cd out && pytest tests\n", &step(script));
        for script in [
            "pytest tests",
            "pip install -e .\nmkdir out\ncd out\npytest tests",
            "cd out && pytest tests",
            "ruff check .\npytest tests\ncoverage xml",
        ] {
            assert!(!blocked(script), "{script}");
        }
        for script in [
            "if [ \"$NIGHTLY\" = 1 ]; then pytest tests; fi",
            "if [ \"$NIGHTLY\" = 1 ]\nthen\n  pytest tests\nfi",
            "[ -z \"$NIGHTLY\" ] || pytest tests",
            "[ -n \"$NIGHTLY\" ] && pytest tests",
            "[ -z \"$X\" ] && exit 0\npytest tests",
            "exit 0\npytest tests",
            "t() {\n  pytest tests\n}",
            "cat <<EOF\npytest tests\nEOF",
            "echo \"\npytest tests\n\"",
            "case $X in\n  1) pytest tests ;;\nesac",
            "for i in $X; do\n  pytest tests\ndone",
            "pushd docs\npytest tests",
            "cd docs\npytest tests",
            "pytest tests &",
            "! pytest tests",
            "false && pytest tests\necho ok",
            "set +e\npytest tests\necho ok",
        ] {
            assert!(blocked(script), "{script}");
        }
    }

    #[test]
    fn a_coverage_limit_stays_only_where_it_surely_counts() {
        let twin = |more: &str| {
            format!(
                "on: push\njobs:\n  t:\n    steps:\n      - run: pytest tests\n      - run: coverage report --fail-under=90\n{more}"
            )
        };
        let travis = "script:\n  - pytest tests\n  - coverage report --fail-under=90\n";
        assert!(!travis_goes(travis, &twin("")));
        for more in ["        if: false\n", "        continue-on-error: true\n"] {
            assert!(travis_goes(travis, &twin(more)), "{more}");
        }
        let said = twin("").replace("coverage report", "echo coverage report");
        assert!(travis_goes(travis, &said));
    }

    #[test]
    fn a_test_command_handed_to_a_shell() {
        let base = "on: push\njobs:\n  t:\n    steps:\n      - run: bash -c \"pytest tests\"\n";
        let old = "bash -c \"pytest tests\"";
        let same = [
            "bash -euo pipefail -c \"pytest tests\"",
            "bash -o pipefail -c \"pytest tests\"",
            "bash -exc \"pytest tests\"",
            "bash -lec \"pytest tests\"",
            "bash -ce \"pytest tests\"",
            "bash --login -c \"pytest tests\"",
            "bash -c \"set -e; pytest tests; coverage xml\"",
            "bash -c \"set -euo pipefail; pytest tests | tee log\"",
            "bash -c \"ls; pytest tests\"",
        ];
        let weaker = [
            "bash -nc \"pytest tests\"",
            "bash -o noexec -c \"pytest tests\"",
            "bash -c \"pytest tests; echo ok\"",
            "bash -c \"set -e; set +e; pytest tests; echo ok\"",
            "bash -c \"pytest tests || true\"",
            "bash -ec \"pytest tests | tee log\"",
            "bash -c \"pytest tests/unit\"",
            "bash -c \"ls\"",
        ];
        let cases = same.map(|new| (old, new, false));
        let weaker = weaker.map(|new| (old, new, true));
        check(
            ".github/workflows/ci.yml",
            base,
            &[&cases[..], &weaker[..]].concat(),
        );
    }

    #[test]
    fn what_guards_the_guard_always_blocks() {
        let ci = "on: push\njobs:\n  a:\n    steps:\n      - uses: AdminoBratt/TestGuard@v1\n        with: {base: main}\n";
        assert!(blocks(&[(
            ".github/workflows/g.yml",
            ci,
            &ci.replace("main", "dev")
        )]));
        assert!(blocks(&[("testguard.toml", "a = 1\n", "a = 2\n")]));
        assert!(blocks(&[(".claude/settings.json", "{}", "{ }")]));
        assert!(blocks(&[(".buildkite/hooks/command", "", "make lint\n")]));
        assert!(blocks(&[("pytest.py", "", "main = print\n")]));
    }
}
