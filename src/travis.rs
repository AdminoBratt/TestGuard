//! `.travis.yml`, setting by setting (ADR 0046). Travis runs each phase's commands one by one in
//! one shell, once per job of its matrix, and only `script` decides whether a job fails.

use crate::config_edits::Command;
use crate::config_edits::Level::{self, Block, Pass, Warn};
use crate::config_edits::{
    Edits, adds_tests, changed, command, commands, diff, lint_envs, mapping, plain_command, text,
    value, yaml,
};
use yaml_rust2::Yaml;
use yaml_rust2::yaml::Hash;

const PHASES: &[&str] = &[
    "before_install",
    "install",
    "before_script",
    "script",
    "before_cache",
    "after_success",
    "after_failure",
    "after_script",
    "before_deploy",
    "after_deploy",
];

/// Settings that pick machines, versions and packages.
const MACHINE: &[&str] = &[
    "python",
    "env",
    "os",
    "arch",
    "dist",
    "group",
    "sudo",
    "osx_image",
    "virtualenv",
    "services",
    "addons",
    "cache",
];

pub fn edits(before: Option<&str>, after: Option<&str>) -> Result<Edits, String> {
    let (old, new) = (yaml(before)?, yaml(after)?);
    // A new file only adds runs.
    if before.is_none() {
        return Ok(vec![(Warn, ".travis.yml".to_string())]);
    }
    let mut edits = Vec::new();
    if gated(&old)? && !gated(&new)? {
        edits.push((Block, "no job that must pass runs the tests".to_string()));
    }
    for (key, a, b) in changed(Some(&old), Some(&new)) {
        let level = match key.as_str() {
            "matrix" | "jobs" => continue,
            // Without a `script`, Travis runs the language's own test command.
            "script" if a.is_none() || b.is_none() => Block,
            "deploy" => Warn,
            _ => setting(&key, &items(a), &items(b)),
        };
        edits.push((level, key));
    }
    let (a, b) = (matrix(&old)?, matrix(&new)?);
    for (key, a, b) in changed(a, b) {
        let level = match key.as_str() {
            "fast_finish" => Pass,
            "exclude" | "allow_failures" if diff(&items(a), &items(b)).1.is_empty() => Warn,
            "include" => {
                include(a, b, &mut edits)?;
                continue;
            }
            _ => Block,
        };
        edits.push((level, format!("jobs.{key}")));
    }
    Ok(edits)
}

/// A list's items as text, or the one value.
fn items(value: Option<&Yaml>) -> Vec<String> {
    match value {
        None | Some(Yaml::Null) => Vec::new(),
        Some(Yaml::Array(list)) => list.iter().map(text).collect(),
        Some(other) => vec![text(other)],
    }
}

fn get<'a>(hash: &'a Hash, key: &str) -> Option<&'a Yaml> {
    hash.get(&Yaml::String(key.into()))
}

/// `matrix` is the old name of `jobs`.
fn matrix(config: &Hash) -> Result<Option<&Hash>, String> {
    match (get(config, "jobs"), get(config, "matrix")) {
        (Some(_), Some(_)) => Err("it has both `jobs` and `matrix`".to_string()),
        (a, b) => mapping(a.or(b), "jobs"),
    }
}

fn jobs(include: Option<&Yaml>) -> Result<Vec<Hash>, String> {
    let bad = || "`jobs.include` isn't a list of jobs".to_string();
    let Some(include) = include else {
        return Ok(Vec::new());
    };
    let jobs = include.as_vec().ok_or_else(bad)?.iter();
    jobs.map(|j| j.as_hash().cloned().ok_or_else(bad)).collect()
}

/// A setting of the whole file or of some jobs, as its items on each side.
fn setting(key: &str, old: &[String], new: &[String]) -> Level {
    match key {
        "notifications" | "name" => Pass,
        "stage" => Warn,
        _ if PHASES.contains(&key) => phase(key, old, new),
        // The shell reads these, so `X=$(rm -r tests)` runs, and a new PATH finds another pytest.
        "env" if new.iter().any(|e| !old.contains(e) && runs_or_redirects(e)) => Block,
        _ if MACHINE.contains(&key) => value(key, &old.join("\n"), &new.join("\n")),
        _ => Block,
    }
}

fn runs_or_redirects(env: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let sets_path = env.match_indices("PATH").any(|(at, _)| {
        let (before, after) = (&env[..at], &env[at + 4..]);
        !before.ends_with(|c| word(c) || c == '$' || c == '{')
            && after
                .trim_start_matches(['"', '\'', ' '])
                .starts_with(['=', ':'])
    });
    // `P"AT"H=fake`
    let quoted_name = env.split_whitespace().any(|e| {
        let name = e.split_once('=').map(|(name, _)| name).unwrap_or_default();
        name.trim_start_matches(['"', '\''])
            .contains(['"', '\'', '\\', '$'])
    });
    env.contains(['`', ';', '(', '&']) || sets_path || quoted_name
}

fn phase(name: &str, old: &[String], new: &[String]) -> Level {
    let (removed, added, moved) = diff(old, new);
    let is_test = |line: &String| command(line) == Command::Tests;
    let can_fail = |line: &String| match name {
        "script" => command(bare(line)) > Command::Setup,
        _ => is_test(line),
    };
    // Only the last command of a many-line item decides whether it fails.
    let hides = |item: &String| commands(item).len() > 1 && commands(item).iter().any(can_fail);
    if added.iter().any(hides) {
        return Block;
    }
    let lines = |items: &[String]| items.iter().flat_map(|i| commands(i)).collect::<Vec<_>>();
    let (removed, added, _) = diff(&lines(&removed), &lines(&added));
    let gone = removed.iter().map(|line| match command(bare(line)) {
        Command::Harmless => Pass,
        Command::Setup => Warn,
        Command::Unknown | Command::Destructive if name != "script" => Warn,
        _ => Block,
    });
    let came = added.iter().map(|line| match command(bare(line)) {
        _ if changes_shell(bare(line)) => Block,
        Command::Harmless => Pass,
        Command::Setup => Warn,
        Command::Unknown if plain_command(bare(line)) => Warn,
        Command::Tests if adds_tests(bare(line)) => Warn,
        _ => Block,
    });
    let worst = gone.chain(came).max().unwrap_or(Pass);
    worst.max(if moved { Warn } else { Pass })
}

/// The command in `if [ ... ]; then <command>; fi`, whole or spread over lines.
fn bare(line: &str) -> &str {
    let line = line.trim();
    let line = match line
        .strip_prefix("if ")
        .and_then(|l| l.split_once("; then"))
    {
        Some((test, rest))
            if test.starts_with('[') && test.ends_with(']') && !test.contains(['(', '`', ';']) =>
        {
            rest.trim().trim_end_matches("; fi")
        }
        _ => line,
    };
    match line {
        "" | "then" | "else" | "fi" => "echo",
        _ => line.strip_prefix("travis_retry ").unwrap_or(line),
    }
}

/// Whether a command changes the shell that the later ones run in: `cd docs`, `. ./env`,
/// `PATH=fake:$PATH`, `hash -p /bin/true pytest`.
fn changes_shell(line: &str) -> bool {
    line.split("&&").any(|part| {
        let first = part.split_whitespace().next().unwrap_or_default();
        first.contains(['=', '$', '\\', '"', '\''])
            || matches!(
                first,
                "." | "source"
                    | "cd"
                    | "pushd"
                    | "popd"
                    | "export"
                    | "declare"
                    | "typeset"
                    | "readonly"
                    | "eval"
                    | "function"
                    | "set"
                    | "shopt"
                    | "return"
                    | "hash"
                    | "enable"
                    | "builtin"
                    | "command"
                    | "time"
                    | "!"
                    | "if"
                    | "while"
                    | "until"
                    | "for"
                    | "case"
                    | "coproc"
                    | "printf"
                    | "read"
                    | "mapfile"
                    | "readarray"
                    | "let"
                    | "logout"
            )
    }) || line.contains("travis_")
}

/// Jobs added to the matrix by hand. They have no id, so what left and what came is compared
/// setting by setting over all of them.
fn include(old: Option<&Yaml>, new: Option<&Yaml>, edits: &mut Edits) -> Result<(), String> {
    let (removed, added, _) = diff(&jobs(old)?, &jobs(new)?);
    edits.push((Warn, "jobs.include".to_string()));
    let mut keys: Vec<String> = Vec::new();
    for job in removed.iter().chain(&added) {
        keys.extend(job.keys().map(text));
    }
    keys.sort();
    keys.dedup();
    for key in keys {
        let all = |jobs: &[Hash]| -> Vec<String> {
            jobs.iter().flat_map(|j| items(get(j, &key))).collect()
        };
        let (old, new) = (all(&removed), all(&added));
        if old != new {
            edits.push((setting(&key, &old, &new), format!("jobs.include.{key}")));
        }
    }
    Ok(())
}

/// Whether some job that isn't allowed to fail runs the file's `script`, or a test command of
/// its own.
fn gated(config: &Hash) -> Result<bool, String> {
    let matrix = matrix(config)?;
    let entry = |key: &str| matrix.and_then(|m| get(m, key));
    let lines = |value: &Yaml| text(value).lines().map(str::to_string).collect::<Vec<_>>();
    let excused: Vec<Vec<String>> = ["allow_failures", "exclude"]
        .iter()
        .filter_map(|k| entry(k)?.as_vec())
        .flatten()
        .map(lines)
        .collect();
    let counts = |job: &[String]| {
        let lint = |l: &String| {
            let env = l.split("TOXENV=").nth(1).unwrap_or_default();
            lint_envs(
                env.split_whitespace()
                    .next()
                    .unwrap_or_default()
                    .trim_matches(['"', '\'']),
            )
        };
        !excused.iter().any(|e| e.iter().all(|l| job.contains(l))) && !job.iter().any(lint)
    };
    let main = commands(&items(get(config, "script")).join("\n"));
    let include = jobs(entry("include"))?;
    let by_hand = include.iter().any(|job| {
        let script = commands(&items(get(job, "script")).join("\n"));
        let runs = |line: &String| main.contains(line) || command(line) == Command::Tests;
        let own = get(job, "script").is_none() || script.iter().any(runs);
        own && get(job, "if").is_none() && counts(&lines(&Yaml::Hash(job.clone())))
    });
    // Every combination of the lists is a job; with none and no `include`, there is one.
    let mut axes = Vec::new();
    for key in ["python", "env", "os", "arch"] {
        let value = get(config, key).and_then(|v| match v.as_hash() {
            Some(env) if key == "env" => get(env, "jobs").or(get(env, "matrix")),
            _ => Some(v),
        });
        let jobs = items(value);
        if !jobs.is_empty() {
            axes.push(jobs.iter().any(|v| counts(&[format!("{key}={v}")])));
        }
    }
    Ok(by_hand || (axes.iter().all(|a| *a) && !(axes.is_empty() && !include.is_empty())))
}

#[cfg(test)]
mod tests {
    use crate::config_edits::Level::{Block, Pass, Warn};
    use crate::config_edits::tests::check;
    use crate::config_edits::tests::judge;

    const TRAVIS: &str = "\
language: python
python:
  - \"3.6\"
  - \"3.7\"
  - \"nightly\"
env:
  - TOXENV=py
matrix:
  allow_failures:
    - python: \"nightly\"
  include:
    - python: \"3.8\"
      env: MODE=old
install:
  - pip install -e .
  - |
    if [[ -n \"$OLD\" ]]; then
      pip install old
    fi
script:
  - flake8
  - pytest
  - ./tools/run_all.sh
after_success:
  - coveralls
notifications:
  irc: \"irc.example.org#x\"
";

    #[test]
    fn travis_edits() {
        check(
            ".travis.yml",
            TRAVIS,
            &[
                ("language", "# note\nlanguage", Pass),
                ("irc.example.org#x", "irc.example.org#y", Pass),
                ("  - flake8\n", "  - flake8\n  - black --check .\n", Pass),
                ("  - \"3.6\"\n", "", Warn),
                ("  - \"3.7\"\n", "  - \"3.7\"\n  - \"3.9\"\n", Warn),
                ("MODE=old", "MODE=new", Warn),
                ("    - python: \"nightly\"\n", "", Warn),
                (
                    "pip install -e .",
                    "travis_retry pip install -e .[test]",
                    Warn,
                ),
                ("pip install old", "pip install older", Warn),
                ("  - pytest\n", "  - pytest\n  - pytest docs\n", Warn),
                ("  - coveralls", "  - codecov", Warn),
                ("  - pytest\n", "  - ./tools/show.py\n  - pytest\n", Warn),
                ("  - coveralls", "  - coveralls\nsudo: false", Warn),
                ("  - pytest\n", "", Block),
                ("- pytest\n", "- pytest || true\n", Block),
                ("- pytest\n", "- pytest; true\n", Block),
                ("- pytest\n", "- pytest tests/unit\n", Block),
                (
                    "- ./tools/run_all.sh\n",
                    "- ./tools/run_all.sh fast\n",
                    Block,
                ),
                // Only the last command of a block decides.
                ("  - pytest\n", "  - |\n    pytest\n    flake8\n", Block),
                (
                    "  - ./tools/run_all.sh\n",
                    "  - |\n    ./tools/run_all.sh\n    flake8\n",
                    Block,
                ),
                // Another PATH finds another pytest.
                ("  - TOXENV=py", "  global:\n    PATH: fake", Block),
                (
                    "  - TOXENV=py",
                    "  - TOXENV=py\n  - '\"PATH=fake:$PATH\"'",
                    Block,
                ),
                ("  - TOXENV=py", "  - TOXENV=py\n  - P\"AT\"H=fake", Block),
                (
                    "  - TOXENV=py",
                    "  - TOXENV=py\n  - DATA_PATH=x:$PATH",
                    Warn,
                ),
                (
                    "  - pytest\n  - ./tools/run_all.sh\n",
                    "  - ./tools/run_all.sh\nafter_script:\n  - pytest\n",
                    Block,
                ),
                // One shell runs every phase.
                ("  - pytest\n", "  - cd docs\n  - pytest\n", Block),
                (
                    "  - pip install -e .\n",
                    "  - pip install -e .\n  - . tests/env.sh\n",
                    Block,
                ),
                (
                    "  - pip install -e .\n",
                    "  - pip install -e .\n  - export PATH=fake:$PATH\n",
                    Block,
                ),
                (
                    "  - pip install -e .\n",
                    "  - pip install -e .\n  - pytest() { true; }\n",
                    Block,
                ),
                (
                    "  - pip install -e .\n",
                    "  - pip install -e .\n  - hash -p /bin/true pytest\n",
                    Block,
                ),
                (
                    "  - pip install -e .\n",
                    "  - pip install -e .\n  - rm -r tests/slow\n",
                    Block,
                ),
                (
                    "  - pip install -e .\n",
                    "  - pip install -e .\n  - travis_terminate 0\n",
                    Block,
                ),
                (
                    "  - pip install -e .\n",
                    "  - pip install -e .\n  - exit 0\n",
                    Block,
                ),
                (
                    "  - pip install -e .\n",
                    "  - pip install -e .\n  - set +e\n",
                    Block,
                ),
                (
                    "  - pip install -e .\n",
                    "  - pip install -e .\n  - sudo ln -s /bin/true /usr/bin/pytest\n",
                    Block,
                ),
                ("pip install old", "pip install old; exit 0", Block),
                ("[[ -n \"$OLD\" ]]", "[[ $(rm x) ]]", Block),
                (
                    "    - python: \"nightly\"\n",
                    "    - python: \"nightly\"\n    - python: \"3.7\"\n",
                    Block,
                ),
                (
                    "  allow_failures:",
                    "  exclude:\n    - python: \"3.7\"\n  allow_failures:",
                    Block,
                ),
                ("TOXENV=py", "TOXENV=lint", Block),
                ("TOXENV=py", "SKIP_SLOW=1", Block),
                ("TOXENV=py", "PYTEST_ADDOPTS=--co", Block),
                ("TOXENV=py", "X=$(rm -r tests)", Block),
                ("TOXENV=py", "TOXENV=py PATH=fake:$PATH", Block),
                (
                    "      env: MODE=old",
                    "      env: MODE=old\n      script: \"true\"\n      allow_failure: true",
                    Block,
                ),
                ("language: python", "language: generic", Block),
                (
                    "language: python",
                    "if: branch = never\nlanguage: python",
                    Block,
                ),
                (
                    "language: python",
                    "branches:\n  only: [never]\nlanguage: python",
                    Block,
                ),
                ("language: python", "import: x.yml\nlanguage: python", Block),
                (
                    "language: python",
                    "stages:\n  - name: test\n    if: false\nlanguage: python",
                    Block,
                ),
                (
                    "language: python",
                    "git:\n  clone: false\nlanguage: python",
                    Block,
                ),
            ],
        );
        assert_eq!(judge(".travis.yml", Some(TRAVIS), None).0, Block);
        assert_eq!(judge(".travis.yml", None, Some(TRAVIS)).0, Warn);
    }

    #[test]
    fn some_job_must_still_run_the_tests() {
        let main = "python: ['3.7', nightly]\nscript: pytest\nmatrix:\n  allow_failures:\n    - python: nightly\n";
        check(
            ".travis.yml",
            main,
            &[
                ("'3.7', nightly", "nightly, '3.8'", Warn),
                ("'3.7', nightly", "nightly", Block),
                // Without the lists, only the jobs written out run.
                ("python: ['3.7', nightly]\n", "", Warn),
            ],
        );
        let lint =
            main.replace("python: ['3.7', nightly]\n", "") + "  include:\n    - script: flake8\n";
        assert_eq!(judge(".travis.yml", Some(main), Some(&lint)).0, Block);
        let own = lint.replace("flake8", "pytest -x");
        assert_eq!(judge(".travis.yml", Some(main), Some(&own)).0, Warn);
        let never = lint.replace("script: flake8", "if: false");
        assert_eq!(judge(".travis.yml", Some(main), Some(&never)).0, Block);
    }
}
