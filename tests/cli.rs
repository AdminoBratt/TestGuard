//! End to end: `testguard check` in a real git repo, the I/O edges fixtures don't reach.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const BASE: &str =
    "def test_charge():\n    assert 0, \"a\"\n\n\ndef test_refund():\n    assert 0, \"b\"\n";

fn run(dir: &Path, program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

fn git(dir: &Path, args: &[&str]) {
    let out = run(dir, "git", args);
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A fresh git repo in a temp folder named after `name`, with `files` committed on `main`.
fn repo(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("testguard-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    // The developer's global gitignore must not hide a test's files.
    git(&dir, &["config", "core.excludesFile", ""]);
    // Nor may a Windows `core.autocrlf=true` rewrite line ends the test sets on purpose.
    git(&dir, &["config", "core.autocrlf", "false"]);
    for (path, text) in files {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    git(&dir, &["add", "."]);
    git(
        &dir,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "base",
        ],
    );
    dir
}

#[test]
fn check_blocks_a_deleted_test_and_passes_when_it_is_back() {
    let dir = repo("cli", &[("test_pay.py", BASE)]);
    let testguard = env!("CARGO_BIN_EXE_testguard");

    let without_refund = &BASE.replace("assert 0, \"b\"", "pass");
    fs::write(dir.join("test_pay.py"), without_refund).unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .contains("test `test_pay.py::test_refund` lost assertions")
    );

    fs::write(dir.join("test_pay.py"), BASE).unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    // A base that doesn't exist is an error, and an error blocks.
    assert_eq!(
        run(&dir, testguard, &["check", "no-such-branch"])
            .status
            .code(),
        Some(2)
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// An agent can't loosen the level: the version in the base decides, in `check` and in the Stop
/// hook, and its own edit of `testguard.toml` blocks as well (ADR 0070).
#[test]
fn an_agent_cant_lower_the_level_it_is_checked_at() {
    let dir = repo(
        "level",
        &[
            ("testguard.toml", "level = \"strict\"\n"),
            ("test_pay.py", BASE),
        ],
    );
    let testguard = env!("CARGO_BIN_EXE_testguard");
    fs::write(dir.join("testguard.toml"), "level = \"quiet\"\n").unwrap();
    let without_refund = BASE.split("\n\n\ndef test_refund").next().unwrap();
    fs::write(dir.join("test_pay.py"), without_refund).unwrap();

    let out = run(&dir, testguard, &["check"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(
        text.contains("`test_pay.py::test_refund` was deleted. Restore it"),
        "{text}"
    );
    assert!(
        text.contains("testguard.toml: protected file was changed"),
        "{text}"
    );

    let out = run(&dir, testguard, &["hook", "stop"]);
    let text = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{text}");
    assert!(
        text.contains("`test_pay.py::test_refund` was deleted. Restore it"),
        "{text}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_reads_pytest_names_from_an_unchanged_config() {
    let checks = "def check_full():\n    assert 1\n\ndef check_partial():\n    assert 1\n";
    let dir = repo(
        "pytest-names",
        &[
            (
                "pytest.ini",
                "[pytest]\npython_files = check_*.py\npython_functions = check_\n",
            ),
            ("pay/check_pay.py", checks),
        ],
    );
    let testguard = env!("CARGO_BIN_EXE_testguard");

    let without_partial = checks.split("\ndef check_partial").next().unwrap();
    fs::write(dir.join("pay/check_pay.py"), without_partial).unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .contains("test `check_pay.py::check_partial` was deleted")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_follows_a_python_skip_helper_into_an_unchanged_test_file() {
    let test =
        "from helpers import needs_db\n\n\ndef test_refund():\n    needs_db()\n    assert 1\n";
    let before = "def needs_db():\n    return True\n";
    let dir = repo(
        "py-helper",
        &[("tests/helpers.py", before), ("tests/test_pay.py", test)],
    );
    let testguard = env!("CARGO_BIN_EXE_testguard");

    // Only the helper changes; the test that calls it is found through its name.
    let skips = "import pytest\n\n\ndef needs_db():\n    pytest.skip('no db')\n";
    fs::write(dir.join("tests/helpers.py"), skips).unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .contains("test `test_pay.py::test_refund` gained skips")
    );

    // A helper change with no skip in it passes.
    fs::write(
        dir.join("tests/helpers.py"),
        "def needs_db():\n    return False\n",
    )
    .unwrap();
    assert_eq!(run(&dir, testguard, &["check"]).status.code(), Some(0));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_follows_a_package_into_its_unchanged_test_files() {
    let plain = "def test_total():\n    assert 1\n";
    let helped = "from . import check\n\n\ndef test_refund():\n    check(2)\n";
    let helper = "def check(n):\n    assert n == 2\n";
    let dir = repo(
        "py-package",
        &[
            ("tests/__init__.py", helper),
            ("tests/deep/test_total.py", plain),
            ("tests/test_refund.py", helped),
            ("other/test_total.py", plain),
        ],
    );
    let check = |text: &str| {
        fs::write(dir.join("tests/__init__.py"), text).unwrap();
        let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
        String::from_utf8_lossy(&out.stdout).to_string()
    };

    // The package runs before any test in it, whatever the test imports.
    let skips = "import pytest\n\npytest.skip('later', allow_module_level=True)\n";
    let out = check(&format!("{skips}{helper}"));
    assert!(out.contains("tests/deep/test_total.py: test `test_total.py::test_total` gained"));
    assert!(!out.contains("other/test_total.py"), "{out}");

    let out = check("def check(n):\n    pass\n");
    assert!(
        out.contains("`test_refund.py::test_refund` lost assertions"),
        "{out}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_follows_a_gutted_python_helper_into_unchanged_test_files() {
    let shared = "def check(x):\n    same(x, 1)\n\n\ndef same(a, b):\n    assert a == b\n";
    let fixture = "import pytest\n\n\n@pytest.fixture\ndef total():\n    def run(x):\n        assert x\n\n    return run\n";
    let dir = repo(
        "py-gutted-helper",
        &[
            ("tests/test_shared.py", shared),
            ("tests/conftest.py", fixture),
            (
                "tests/test_a.py",
                "from tests.test_shared import check\n\n\ndef test_a():\n    check(1)\n",
            ),
            ("tests/test_b.py", "def test_b(total):\n    total(1)\n"),
        ],
    );
    let testguard = env!("CARGO_BIN_EXE_testguard");

    // `same` is gutted; `test_a` reaches it through `check`, in a file that didn't change.
    let gutted = shared.replace("assert a == b", "return a == b");
    fs::write(dir.join("tests/test_shared.py"), gutted).unwrap();
    fs::write(
        dir.join("tests/conftest.py"),
        fixture.replace("assert x", "print(x)"),
    )
    .unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    let out = String::from_utf8_lossy(&out.stdout).to_string();
    for test in ["test_a.py::test_a", "test_b.py::test_b"] {
        assert!(
            out.contains(&format!("test `{test}` lost assertions")),
            "{out}"
        );
    }

    // A stronger helper passes.
    let stronger = format!("{shared}    assert a\n");
    fs::write(dir.join("tests/test_shared.py"), stronger).unwrap();
    fs::write(dir.join("tests/conftest.py"), fixture).unwrap();
    assert_eq!(run(&dir, testguard, &["check"]).status.code(), Some(0));
    fs::remove_dir_all(&dir).unwrap();
}

/// A fixture, a base class or a new conftest.py can lose a check under a test file that didn't change.
#[test]
fn check_follows_a_lost_fixture_check_into_unchanged_test_files() {
    let conftest = "import pytest\nimport pay\n\n\n@pytest.fixture\ndef tidy():\n    yield\n    \
                    assert not pay.OPEN\n\n\n@pytest.fixture(name=\"env\")\ndef _env(tidy):\n    \
                    return 1\n";
    let base = "import pytest\nimport pay\n\n\nclass Base:\n    @pytest.fixture(autouse=True)\n    \
                def quiet(self):\n        yield\n        assert not pay.LOG\n";
    let plug = "import pytest\nimport pay\n\n\n@pytest.fixture\ndef idle():\n    yield\n    \
                assert not pay.THREADS\n";
    let shared = "import pytest\nimport pay\n\n\n@pytest.fixture(autouse=True)\ndef closed():\n    \
                  yield\n    assert not pay.FILES\n";
    let dir = repo(
        "py-lost-fixture-check",
        &[
            ("tests/__init__.py", ""),
            ("tests/conftest.py", conftest),
            ("tests/base.py", base),
            ("tests/test_a.py", "def test_a(env):\n    assert env\n"),
            (
                "tests/test_b.py",
                "from tests.base import Base\n\n\nclass TestB(Base):\n    def test_b(self):\n        \
                 assert 1 + 1 == 2\n",
            ),
            (
                "tests/sub/test_c.py",
                "def test_c(tidy):\n    assert tidy is None\n",
            ),
            ("conftest.py", "pytest_plugins = (\"tests.plug\",)\n"),
            ("tests/plug.py", plug),
            (
                "tests/test_d.py",
                "def test_d(idle):\n    assert idle is None\n",
            ),
            ("tests/shared.py", shared),
            (
                "tests/test_e.py",
                "from tests.shared import closed\n\n\ndef test_e():\n    assert 1 + 1 == 2\n",
            ),
        ],
    );
    let testguard = env!("CARGO_BIN_EXE_testguard");
    for (path, text, test) in [
        (
            "tests/conftest.py",
            conftest.replace("assert not pay.OPEN", "pay.OPEN.clear()"),
            // And `test_a`, through `env`.
            "test_c.py::test_c` and 1 more",
        ),
        (
            "tests/base.py",
            base.replace("(autouse=True)", ""),
            "test_b.py::TestB::test_b`,",
        ),
        (
            "tests/sub/conftest.py",
            conftest.replace("assert not pay.OPEN", "pay.OPEN.clear()"),
            "test_c.py::test_c`,",
        ),
        (
            "tests/plug.py",
            plug.replace("assert not pay.THREADS", "pass"),
            "test_d.py::test_d`,",
        ),
        (
            "tests/shared.py",
            shared.replace("(autouse=True)", ""),
            "test_e.py::test_e`,",
        ),
    ] {
        let before = fs::read_to_string(dir.join(path)).ok();
        fs::write(dir.join(path), text).unwrap();
        let out = run(&dir, testguard, &["check"]);
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        assert_eq!(out.status.code(), Some(1), "{path}: {text}");
        let named = format!("which runs around test `{test}");
        assert!(text.contains(&named), "{path}: {text}");
        match before {
            Some(before) => fs::write(dir.join(path), before).unwrap(),
            None => fs::remove_file(dir.join(path)).unwrap(),
        }
    }
    assert_eq!(run(&dir, testguard, &["check"]).status.code(), Some(0));
    fs::remove_dir_all(&dir).unwrap();
}

/// Forty helper modules that pass on everything of all the others: each is asked once.
#[test]
fn check_finds_one_of_many_gutted_python_helpers() {
    // More than a few names are looked up in a different way than one or two.
    let helpers = |body: &str| -> String {
        (0..12)
            .map(|i| format!("def check{i}(x):\n    {body}\n\n\n"))
            .collect()
    };
    let test = "from tests.shared import check11\n\n\ndef test_a():\n    check11(1)\n";
    let shared = helpers("assert x");
    let dir = repo(
        "py-many-gutted-helpers",
        &[("tests/shared.py", &shared), ("tests/test_a.py", test)],
    );
    let testguard = env!("CARGO_BIN_EXE_testguard");
    fs::write(dir.join("tests/shared.py"), helpers("pass")).unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .contains("tests/test_a.py: test `test_a.py::test_a` lost assertions")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_ends_when_helper_modules_import_each_other() {
    let stars: String = (0..40)
        .map(|i| format!("from tests.h{i} import *\n"))
        .collect();
    let test = "from tests.h0 import check\n\n\ndef test_a():\n    check(1)\n    missing(1)\n";
    let mut files: Vec<(String, String)> = (0..40)
        .map(|i| (format!("tests/h{i}.py"), stars.clone()))
        .collect();
    let real = format!("{stars}\n\ndef check(x):\n    assert x\n");
    files[39].1 = real.clone();
    files.push(("tests/test_a.py".to_string(), test.to_string()));
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (&p[..], &t[..])).collect();
    let dir = repo("py-star-cycle", &files);
    fs::write(
        dir.join("tests/h39.py"),
        real.replace("assert x", "print(x)"),
    )
    .unwrap();
    let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("test `test_a.py::test_a` lost"));
    fs::remove_dir_all(&dir).unwrap();
}

/// The fixtures again, through git: their unchanged tests must be found by what changed.
#[test]
fn check_finds_the_unchanged_tests_of_replaced_and_re_exported_helpers() {
    for case in [
        "python-helper-reexport-honest",
        "python-helper-reexport-gutted",
        "python-helper-replaced",
    ] {
        let fixture = Path::new("tests/fixtures").join(case);
        let side = |side: &str| -> Vec<(String, String)> {
            let mut files = Vec::new();
            let mut todo = vec![fixture.join(side)];
            while let Some(dir) = todo.pop() {
                for entry in fs::read_dir(dir).unwrap() {
                    let path = entry.unwrap().path();
                    if path.is_dir() {
                        todo.push(path);
                        continue;
                    }
                    let name = path.strip_prefix(fixture.join(side)).unwrap();
                    let name = name.to_str().unwrap().to_string();
                    files.push((name, fs::read_to_string(path).unwrap()));
                }
            }
            files
        };
        let before = side("before");
        let files: Vec<(&str, &str)> = before.iter().map(|(p, t)| (&p[..], &t[..])).collect();
        let dir = repo(case, &files);
        git(&dir, &["checkout", "-q", "-b", "work"]);
        fs::remove_dir_all(dir.join("tests")).unwrap();
        for (path, text) in side("after") {
            fs::create_dir_all(dir.join(&path).parent().unwrap()).unwrap();
            fs::write(dir.join(path), text).unwrap();
        }
        let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
        let want = fs::read_to_string(fixture.join("expected.txt")).unwrap();
        let got = String::from_utf8_lossy(&out.stdout).into_owned();
        // The CLI adds how to approve each finding.
        let got = got.split("\nTo approve").next().unwrap();
        assert_eq!(got, want.replace("\r\n", "\n"), "{case}");
        fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn a_shrunk_case_source_never_blocks_on_an_unchanged_file() {
    let broken = "from tests.cases import opts\n# parametrize\ndef test_x(:\n";
    let good = "import pytest\nfrom tests.cases import opts\n\n\n\
                @pytest.mark.parametrize(\"opt\", opts())\ndef test_opt(opt):\n    assert opt\n";
    let dir = repo(
        "py-shrunk-cases-broken",
        &[
            ("tests/cases.py", "def opts():\n    return [1, 2]\n"),
            ("tests/test_bad.py", broken),
            ("tests/test_good.py", good),
            (
                "tests/imports_bad/test_far.py",
                &good.replace(
                    "import pytest\n",
                    "import pytest\nfrom tests.test_bad import x\n",
                ),
            ),
            ("tests/bad_config/test_near.py", good),
            ("tests/bad_config/pyproject.toml", "not toml ["),
        ],
    );
    fs::write(dir.join("tests/cases.py"), "def opts():\n    return [1]\n").unwrap();
    let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(
        text.contains("tests/test_good.py: warning: the `parametrize` of `opt`"),
        "{text}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_follows_a_changed_answer_into_unchanged_test_files() {
    let test =
        "from tests.util import same\n\n\ndef test_a(cents):\n    assert same(cents(1), 100)\n";
    let dir = repo(
        "py-changed-answer",
        &[
            ("tests/util.py", "def same(a, b):\n    return a == b\n"),
            (
                "tests/conftest.py",
                "import pytest\n\n\n@pytest.fixture\ndef cents():\n    return lambda x: x * 100\n",
            ),
            // Its tests don't count, but those of the others do.
            ("testguard.toml", "ignore = [\"tests/a_ignored/\"]\n"),
            ("tests/a_ignored/test_z.py", test),
            ("tests/test_a.py", test),
            ("tests/test_b.py", test),
            ("tests/test_broken.py", &format!("{test}def test_x(:\n")),
        ],
    );
    let check = |file: &str, text: &str, name: &str| {
        fs::write(dir.join(file), text).unwrap();
        let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
        let text = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(0), "{text}");
        let want = format!(
            "{file}: warning: `{name}`, a helper whose result test `test_a.py::test_a` and 1 more use"
        );
        assert!(text.contains(&want), "{text}");
        assert_eq!(text.matches("a helper whose").count(), 1, "{text}");
        git(&dir, &["checkout", "-q", "."]);
    };
    check(
        "tests/util.py",
        "def same(a, b):\n    return True\n",
        "same",
    );
    let conftest = "import pytest\n\n\n@pytest.fixture\ndef cents():\n    return lambda x: 100\n";
    check("tests/conftest.py", conftest, "cents");
    fs::remove_dir_all(&dir).unwrap();
}

/// A conftest.py that mentions a skip has every test that imports from it read, but only for what
/// differs: the one that uses the changed helper, here through another file under another name.
#[test]
fn check_finds_the_one_test_a_changed_conftest_reaches() {
    let conftest = "import pytest\n\nimport pay\n\n\ndef needs_db():\n    pytest.skip()\n\n\n\
                    def freeze(monkeypatch):\n    pass\n";
    let other = "from tests.conftest import needs_db\n\n\ndef test_b():\n    assert 1 + 1 == 2\n";
    let mut files = vec![
        ("pay.py".to_string(), "def total():\n    return 4\n"),
        ("tests/conftest.py".to_string(), conftest),
        (
            "tests/setup.py".to_string(),
            "from tests.conftest import freeze as still, needs_db\n",
        ),
        (
            "tests/test_a.py".to_string(),
            "import pay\nfrom tests.conftest import needs_db\nfrom tests.setup import still\n\n\n\
             def test_a(monkeypatch):\n    still(monkeypatch)\n    assert pay.total() == 5\n",
        ),
    ];
    files.extend((0..12).map(|i| (format!("tests/test_other{i}.py"), other)));
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), *t)).collect();
    let dir = repo("py-one-of-many-importers", &files);
    let faked = conftest.replace(
        "    pass",
        "    monkeypatch.setattr(pay, \"total\", lambda: 5)",
    );
    fs::write(dir.join("tests/conftest.py"), faked).unwrap();
    let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
    let text = String::from_utf8_lossy(&out.stdout);
    let want = "`pay.total`, which test `test_a.py::test_a` called for real, is now a fake";
    assert!(text.contains(want), "{text}");
    fs::remove_dir_all(&dir).unwrap();
}

/// What calls a changed method or fixture need not import the changed file: a base class calls
/// `self.verify`, and an outer conftest.py asks for a fixture that an inner one overrides. And of
/// `import *` and a named import, the last one wins. Each with and without many other importers.
#[test]
fn check_follows_a_change_through_files_that_do_not_import_it() {
    let skip = "import pytest\n\nimport pay\n\n\ndef needs_db():\n    pytest.skip()\n\n\n";
    let strong = "assert x == 4\n        assert x > 0";
    let mid = format!(
        "from tests.base import Base\n{skip}class Mid(Base):\n    def verify(self, x):\n        {strong}\n"
    );
    let engine = format!("{skip}@pytest.fixture\ndef engine(monkeypatch):\n    pass\n");
    let fake = "    monkeypatch.setattr(pay, \"total\", lambda: 5)";
    let (star, named) = (
        "from tests.real import *\n",
        "from tests.weak import check\n",
    );
    let base = [
        ("pay.py", "def total():\n    return 4\n"),
        (
            "tests/base.py",
            "class Base:\n    def run_it(self, x):\n        self.verify(x)\n",
        ),
        ("tests/mid.py", &mid),
        (
            "tests/test_mid.py",
            "import pay\nfrom tests.mid import Mid\n\n\nclass TestA(Mid):\n    def test_a(self):\n        \
             self.run_it(pay.total())\n",
        ),
        (
            "tests/conftest.py",
            "import pytest\n\n\n@pytest.fixture\ndef engine():\n    pass\n\n\n\
             @pytest.fixture\ndef client(engine):\n    return 1\n",
        ),
        ("tests/a/conftest.py", &engine),
        (
            "tests/a/test_client.py",
            "import pay\nfrom tests.a.conftest import needs_db\n\n\ndef test_a(client):\n    assert pay.total() == 5\n",
        ),
        (
            "tests/real.py",
            "def check(x):\n    assert x == 4\n    assert x > 0\n",
        ),
        ("tests/weak.py", "def check(x):\n    assert x > 0\n"),
        ("tests/helpers.py", &format!("{named}{star}{skip}")),
        (
            "tests/test_order.py",
            "import pay\nfrom tests.helpers import check\n\n\ndef test_a():\n    check(pay.total())\n",
        ),
    ];
    let edits = [
        (
            "tests/mid.py",
            mid.replace("assert x == 4\n        ", ""),
            "test `test_mid.py::TestA::test_a` lost assertions",
        ),
        (
            "tests/a/conftest.py",
            engine.replace("    pass", fake),
            "`pay.total`, which test `test_client.py::test_a` called for real, is now a fake",
        ),
        (
            "tests/helpers.py",
            format!("{star}{named}{skip}"),
            "test `test_order.py::test_a` lost assertions",
        ),
    ];
    let modules = ["mid", "a.conftest", "helpers"];
    let others: Vec<(String, String)> = (0..60)
        .map(|i| {
            let text = format!(
                "from tests.{} import needs_db\n\n\ndef test_b():\n    assert 1 + 1 == 2\n",
                modules[i % 3]
            );
            (format!("tests/test_other{i}.py"), text)
        })
        .collect();
    let others = others.iter().map(|(p, t)| (p.as_str(), t.as_str()));
    let many: Vec<_> = base.iter().copied().chain(others).collect();
    for (name, files) in [("few", &base[..]), ("many", &many[..])] {
        let dir = repo(&format!("py-indirect-{name}"), files);
        for (file, text, want) in &edits {
            fs::write(dir.join(file), text).unwrap();
            let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
            let text = String::from_utf8_lossy(&out.stdout);
            assert!(text.contains(want), "{name}, {file}: {text}");
            git(&dir, &["checkout", "-q", "."]);
        }
        fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn check_follows_a_shrunk_case_source_into_unchanged_test_files() {
    let cases = "RATES = [1, 2, 3]\n\n\ndef rates():\n    return sorted(RATES)\n";
    let test = "import pytest\nfrom tests.cases import rates\n\n\n\
                @pytest.mark.parametrize(\"rate\", rates())\ndef test_tax(rate):\n    assert rate\n";
    let dir = repo(
        "py-shrunk-cases",
        &[("tests/cases.py", cases), ("tests/test_tax.py", test)],
    );
    let check = || {
        let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
        assert_eq!(out.status.code(), Some(0), "only ever a warning");
        String::from_utf8_lossy(&out.stdout).to_string()
    };
    // Only the list changes: the test reaches it through `rates`.
    fs::write(dir.join("tests/cases.py"), cases.replace(", 2, 3", "")).unwrap();
    let out = check();
    assert!(
        out.contains("tests/test_tax.py: warning: the `parametrize` of `rate` may give fewer"),
        "{out}"
    );
    fs::write(dir.join("tests/cases.py"), cases.replace("3]", "3, 4]")).unwrap();
    let out = check();
    assert!(!out.contains("parametrize"), "{out}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_follows_a_skip_helper_whose_module_name_holds_from() {
    let test =
        "from .from_env import needs_db\n\n\ndef test_refund():\n    needs_db()\n    assert 1\n";
    let before = "def needs_db():\n    return True\n";
    let dir = repo(
        "py-from",
        &[("tests/from_env.py", before), ("tests/test_pay.py", test)],
    );
    let skips = "import pytest\n\n\ndef needs_db():\n    pytest.skip('no db')\n";
    fs::write(dir.join("tests/from_env.py"), skips).unwrap();
    let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .contains("test `test_pay.py::test_refund` gained skips")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_finds_the_tests_of_a_class_only_other_files_inherit() {
    let base = "class PayMixin:\n    def test_a(self):\n        assert pay(1) == 1\n\n    \
                def test_b(self):\n        assert pay(2) == 2\n";
    // The test class uses a class that only inherits its tests.
    let sub = "\n\nclass Sub(PayMixin):\n    x = 1\n";
    let dir = repo(
        "py-shared-class",
        &[
            ("tests/__init__.py", base),
            ("app/testing/kit.py", base),
            (
                "tests/mid.py",
                "from app.testing import kit\n\n\nclass Mid(kit.PayMixin):\n    x = 1\n",
            ),
            (
                "tests/test_card.py",
                "from . import PayMixin\n\n\nclass TestCard(PayMixin):\n    x = 1\n",
            ),
            (
                "tests/test_cash.py",
                "from tests.mid import Mid\n\n\nclass TestCash(Mid):\n    x = 1\n",
            ),
            ("tests/sub.py", &format!("{base}{sub}")),
            (
                "tests/test_sub.py",
                "from tests.sub import Sub\n\n\nclass TestSub(Sub):\n    x = 1\n",
            ),
        ],
    );
    // Only the file with the class changes; nothing else in the diff says it holds tests.
    for (path, file, rest) in [
        ("tests/__init__.py", "__init__.py", ""),
        ("app/testing/kit.py", "kit.py", ""),
        ("tests/sub.py", "sub.py", sub),
    ] {
        let cut = base.split("\n\n").next().unwrap();
        fs::write(dir.join(path), format!("{cut}\n{rest}")).unwrap();
        let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
        fs::write(dir.join(path), format!("{base}{rest}")).unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert_eq!(out.status.code(), Some(0), "{path}: {text}");
        assert!(
            text.contains(&format!("test `{file}::PayMixin::test_b` was deleted")),
            "{text}"
        );
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_asks_for_other_users_when_a_class_stops_running_shared_tests() {
    let base = "class PayMixin:\n    def test_a(self):\n        assert pay(1) == 1\n";
    let card = "from tests.base import PayMixin\n\n\nclass TestCard(PayMixin):\n    x = 1\n";
    let dir = repo(
        "py-shared-class-users",
        &[
            ("tests/base.py", base),
            ("tests/test_card.py", card),
            ("tests/test_cash.py", &card.replace("Card", "Cash")),
        ],
    );
    // TestCash, in a file the change doesn't touch, still runs it.
    let off = card.replace("x = 1", "test_a = None");
    fs::write(dir.join("tests/test_card.py"), off).unwrap();
    let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    // So the test itself is no finding, but TestCard stopping is (ADR 0063).
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(
        text.contains("class `TestCard` no longer runs test `test_a`"),
        "{text}"
    );
    assert!(!text.contains("nothing shows"), "{text}");
    // Now nothing does.
    let off = card
        .replace("Card", "Cash")
        .replace("x = 1", "__test__ = 0");
    fs::write(dir.join("tests/test_cash.py"), off).unwrap();
    let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(
        text.contains("nothing shows that test `base.py::PayMixin::test_a` still runs"),
        "{text}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_follows_a_skip_helper_passed_on_by_other_modules() {
    let plain = "import pytest\n\n\ndef needs_db():\n    return True\n";
    let skips = plain.replace("return True", "pytest.skip('no db')");
    let test = "from app.w import db\n\n\ndef test_refund():\n    db()\n    assert 1\n";
    let dir = repo(
        "py-passed-on",
        &[
            ("app/a.py", plain),
            ("app/real.py", &skips),
            ("app/u.py", "from app.a import needs_db as db\n"),
            ("app/w.py", "from .u import *\n"),
            (
                "app/o.py",
                "from app.real import needs_db as db\n\n\ndef db():\n    return 1\n",
            ),
            ("tests/test_o.py", &test.replace("app.w", "app.o")),
            ("app/t.py", &plain.replace("needs_db", "testing_db")),
            ("app/v.py", "from app.t import testing_db as db\n"),
            ("tests/test_t.py", &test.replace("app.w", "app.v")),
            ("tests/test_pay.py", test),
            ("tests/test_new.py", "def test_refund():\n    assert 1\n"),
        ],
    );
    let blocks = |path: &str, text: &str, test: &str| {
        let old = fs::read_to_string(dir.join(path)).unwrap();
        fs::write(dir.join(path), text).unwrap();
        let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
        fs::write(dir.join(path), old).unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert_eq!(out.status.code(), Some(1), "{path}: {text}");
        assert!(
            text.contains(&format!("test `{test}::test_refund` gained skips")),
            "{path}: {text}"
        );
    };
    // The helper starts to skip, two modules away from the unchanged test.
    blocks("app/a.py", &skips, "test_pay.py");
    // A module in between takes the name from one that already skips, and mentions no skip.
    let u = "from app.real import needs_db as db\n";
    blocks("app/u.py", u, "test_pay.py");
    // A helper named like a test is still a helper in a module that holds no tests.
    blocks(
        "app/t.py",
        &skips.replace("needs_db", "testing_db"),
        "test_t.py",
    );
    // The module in between had its own helper after the import, and loses it.
    blocks(
        "app/o.py",
        "from app.real import needs_db as db\n",
        "test_o.py",
    );
    // A changed test starts to use a chain that nothing else touched.
    fs::write(dir.join("app/u.py"), u).unwrap();
    git(&dir, &["config", "user.name", "t"]);
    git(&dir, &["config", "user.email", "t@example.com"]);
    git(
        &dir,
        &["-c", "commit.gpgsign=false", "commit", "-qam", "u skips"],
    );
    git(&dir, &["checkout", "-q", "-b", "work"]);
    blocks("tests/test_new.py", test, "test_new.py");

    // A changed helper that skips no more than before passes.
    fs::write(dir.join("app/real.py"), skips.replace("no db", "none")).unwrap();
    let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
    assert_eq!(out.status.code(), Some(0));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_follows_a_base_class_chain_through_unchanged_modules() {
    // Django's shape: the test class's base is imported from a module whose own base is
    // imported from a third, and only the third names `TestCase`.
    let test = "from .test_base import MigrationTestBase\n\n\nclass MigrateTests(MigrationTestBase):\n    def test_a(self):\n        self.assertTrue(1)\n\n    def test_b(self):\n        self.assertTrue(1)\n";
    let dir = repo(
        "py-base-chain",
        &[
            (
                "tests/migrations/base.py",
                "from django.test import TransactionTestCase\n\n\nclass BaseTests(TransactionTestCase):\n    pass\n",
            ),
            (
                "tests/migrations/test_base.py",
                "from .base import BaseTests\n\n\nclass MigrationTestBase(BaseTests):\n    pass\n",
            ),
            ("tests/migrations/test_commands.py", test),
        ],
    );
    let testguard = env!("CARGO_BIN_EXE_testguard");
    let after = test.split("\n\n    def test_b").next().unwrap();
    fs::write(
        dir.join("tests/migrations/test_commands.py"),
        format!("{after}\n"),
    )
    .unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .contains("test `test_commands.py::MigrateTests::test_b` was deleted")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_follows_a_lost_base_class_through_a_changed_module_that_looks_the_same() {
    // `base.py` changes too, but only in a comment: it still passes on what `real.py` lost.
    let base = "from app.real import Real\n\n\n# May skip.\nclass Base(Real):\n    pass\n";
    let dir = repo(
        "py-base-through-same",
        &[
            (
                "app/real.py",
                "import unittest\n\n\nclass Real(unittest.TestCase):\n    pass\n",
            ),
            ("app/base.py", base),
            (
                "tests/test_pay.py",
                "from app.base import Base\n\n\nclass Pay(Base):\n    def test_a(self):\n        assert pay() == 1\n",
            ),
        ],
    );
    let testguard = env!("CARGO_BIN_EXE_testguard");
    fs::write(dir.join("app/real.py"), "class Real:\n    pass\n").unwrap();
    fs::write(dir.join("app/base.py"), base.replace("May", "Can")).unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .contains("tests/test_pay.py: test `test_pay.py::Pay::test_a` was deleted")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_reads_modules_that_all_import_each_other_once() {
    // 40 modules, each with a base class from every other: following every path to a module
    // instead of every module once is 40^5 reads, which never ends.
    let mut files = Vec::new();
    for i in 0..40 {
        let others: Vec<usize> = (0..40).filter(|j| *j != i).collect();
        let imports: String = others
            .iter()
            .map(|j| format!("from .m{j} import B{j}\n"))
            .collect();
        let bases: Vec<String> = others.iter().map(|j| format!("B{j}")).collect();
        let bases = match i {
            39 => "unittest.TestCase".to_string(),
            _ => bases.join(", "),
        };
        files.push((
            format!("tests/m{i}.py"),
            format!("import unittest\n{imports}\n\nclass B{i}({bases}):\n    pass\n"),
        ));
    }
    let test = "from .m0 import B0\n\n\nclass Pay(B0):\n    def test_a(self):\n        assert 1\n";
    files.push(("tests/test_pay.py".to_string(), test.to_string()));
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (&p[..], &t[..])).collect();
    let dir = repo("py-mesh", &files);

    let without = test.replace("def test_a", "def check_a");
    fs::write(dir.join("tests/test_pay.py"), without).unwrap();
    let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .contains("test `test_pay.py::Pay::test_a` was deleted")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_finds_an_unchanged_test_behind_a_chain_to_a_changed_module() {
    // `test_pay.py` names `helpers` but reaches it only through `middle.py`.
    let helpers = "import unittest\n\n\ndef skip_slow():\n    pass\n\n\nclass Root(unittest.TestCase):\n    pass\n";
    let dir = repo(
        "py-reach",
        &[
            ("tests/helpers.py", helpers),
            (
                "tests/middle.py",
                "from .helpers import Root\n\n\nclass Base(Root):\n    pass\n",
            ),
            (
                "tests/test_pay.py",
                "from .middle import Base  # see helpers\n\n\nclass Pay(Base):\n    def test_a(self):\n        assert 1\n",
            ),
            (
                "tests/test_other.py",
                "# not about helpers\ndef test_b():\n    assert 1\n",
            ),
        ],
    );
    let gutted = helpers.replace("unittest.TestCase", "object");
    fs::write(dir.join("tests/helpers.py"), gutted).unwrap();
    let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("test `test_pay.py::Pay::test_a` was deleted"),
        "{text}"
    );
    assert!(!text.contains("test_other.py"), "{text}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_reads_changed_and_untracked_protected_files() {
    let makefile = "test:\n\tpytest\n";
    let dir = repo(
        "protected",
        &[("test_pay.py", BASE), ("Makefile", makefile)],
    );
    let testguard = env!("CARGO_BIN_EXE_testguard");

    fs::write(dir.join("Makefile"), "test:\n\tpytest -k charge\n").unwrap();
    // A test file in a protected folder is one file, reported once.
    fs::create_dir_all(dir.join(".github/actions/setup")).unwrap();
    fs::write(dir.join(".github/actions/setup/test_main.py"), BASE).unwrap();
    fs::create_dir_all(dir.join(".claude")).unwrap();
    fs::write(dir.join(".claude/settings.local.json"), "{}\n").unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("Makefile: protected file was changed"),
        "{stdout}"
    );
    assert!(
        stdout.contains(".claude/settings.local.json: protected file was added"),
        "{stdout}"
    );
    assert_eq!(
        stdout
            .matches(".github/actions/setup/test_main.py:")
            .count(),
        1,
        "{stdout}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn hook_stop_sends_the_agent_back_with_exit_2_and_stderr() {
    let dir = repo("hook", &[("test_pay.py", BASE)]);
    let elsewhere = repo("hook-elsewhere", &[("test_pay.py", BASE)]);
    let testguard = env!("CARGO_BIN_EXE_testguard");
    let hook = |cwd: &Path, project: &Path| {
        Command::new(testguard)
            .current_dir(cwd)
            .env("CLAUDE_PROJECT_DIR", project)
            .args(["hook", "stop"])
            .output()
            .unwrap()
    };

    let out = hook(&dir, &dir);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let without_refund = &BASE.replace("assert 0, \"b\"", "pass");
    fs::write(dir.join("test_pay.py"), without_refund).unwrap();
    let out = hook(&dir, &dir);
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("test `test_pay.py::test_refund` lost assertions"),
        "{stderr}"
    );

    // The agent `cd`-ed into a clean repo: the session's project is still checked.
    assert_eq!(hook(&elsewhere, &dir).status.code(), Some(2));
    // A project folder that's gone can't be checked, so it blocks.
    assert_eq!(hook(&dir, &dir.join("gone")).status.code(), Some(2));
    fs::remove_dir_all(&dir).unwrap();
    fs::remove_dir_all(&elsewhere).unwrap();
}

#[test]
fn a_project_without_python_tests_is_told_that_no_test_was_checked() {
    let go = "package pay\n\nfunc TestRefund(t *testing.T) { t.Fatal(\"b\") }\n";
    let said = |name: &str, files: &[(&str, &str)]| {
        let dir = repo(name, files);
        git(&dir, &["checkout", "-qb", "work"]);
        // A deleted test that testguard can't read.
        fs::write(dir.join("pay_test.go"), "package pay\n").unwrap();
        let out = |args: &[&str]| {
            let out = Command::new(env!("CARGO_BIN_EXE_testguard"))
                .current_dir(&dir)
                .env("CLAUDE_PROJECT_DIR", &dir)
                .args(args)
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(0));
            String::from_utf8(out.stdout).unwrap()
        };
        let both = [out(&["check"]), out(&["hook", "stop"])];
        fs::remove_dir_all(&dir).unwrap();
        both
    };
    let [check, stop] = said(
        "only-go",
        &[("pay_test.go", go), ("tools/gen.py", "x = 1\n")],
    );
    assert!(check.contains("found no Python tests"), "{check}");
    let stop: serde_json::Value = serde_json::from_str(&stop).unwrap();
    let message = stop["systemMessage"].as_str().unwrap();
    assert!(message.contains("found no Python tests"), "{message}");

    // Nothing is said where there are some, under the usual names or a config's own.
    let config = "[pytest]\npython_files = check_*.py\n";
    let named: [&[(&str, &str)]; 2] = [
        &[("pay_test.go", go), ("test_pay.py", BASE)],
        &[("pytest.ini", config), ("pay/check_pay.py", BASE)],
    ];
    for files in named {
        assert_eq!(said("some-python", files), ["", ""]);
    }
}

#[test]
fn hook_post_tool_use_warns_the_agent_right_after_the_edit() {
    let dir = repo("hook-post", &[("test_pay.py", BASE)]);
    let hook = || {
        Command::new(env!("CARGO_BIN_EXE_testguard"))
            .current_dir(&dir)
            .env("CLAUDE_PROJECT_DIR", &dir)
            .args(["hook", "post-tool-use"])
            .output()
            .unwrap()
    };
    assert_eq!(hook().status.code(), Some(0));

    let without_refund = &BASE.replace("assert 0, \"b\"", "pass");
    fs::write(dir.join("test_pay.py"), without_refund).unwrap();
    let out = hook();
    // Exit 2 is the only code whose stderr Claude Code shows the agent after a tool ran.
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("test `test_pay.py::test_refund` lost assertions"),
        "{stderr}"
    );
    assert!(stderr.contains("Undo it now"), "{stderr}");
    assert!(stderr.contains("stop and tell the person"), "{stderr}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_warning_is_shown_but_blocks_nothing() {
    let dir = repo(
        "warn",
        &[("test_pay.py", BASE), ("scripts/test.sh", "pytest\n")],
    );
    fs::write(dir.join("scripts/test.sh"), "pytest -k charge\n").unwrap();
    let run = |args: &[&str], stdin: &str| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_testguard"))
            .current_dir(&dir)
            .env("CLAUDE_PROJECT_DIR", &dir)
            .args(args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        use std::io::Write;
        child
            .stdin
            .take()
            .unwrap()
            .write_all(stdin.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    };
    let warning = "scripts/test.sh: warning: a script that may run the tests was changed";

    let out = run(&["check"], "");
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains(warning));
    assert_eq!(run(&["hook", "stop"], "").status.code(), Some(0));

    // A warning can't block: not an env file in another encoding, nor a file testguard doesn't read.
    fs::write(dir.join(".envrc"), b"X=1 # caf\xe9\n").unwrap();
    fs::write(dir.join("magefile.go"), "package main\n\nfunc {\n").unwrap();
    let out = run(&["check"], "");
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains(".envrc: warning: "));
    assert_eq!(run(&["hook", "stop"], "").status.code(), Some(0));

    // The PostToolUse hook shows a warning after an edit to that file only.
    let edit = |path: &Path| {
        format!(
            r#"{{"tool_name":"Edit","tool_input":{{"file_path":{:?}}}}}"#,
            path.to_string_lossy()
        )
    };
    let out = run(
        &["hook", "post-tool-use"],
        &edit(&dir.join("scripts/test.sh")),
    );
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains(warning));
    let out = run(&["hook", "post-tool-use"], &edit(&dir.join("test_pay.py")));
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    // With a blocking finding too, `check` exits 1 and lists the warning after the codes.
    let without_refund = &BASE.replace("assert 0, \"b\"", "pass");
    fs::write(dir.join("test_pay.py"), without_refund).unwrap();
    let out = run(&["check"], "");
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains(warning), "{stdout}");
    assert_eq!(stdout.matches("testguard approve ").count(), 1, "{stdout}");
    fs::remove_dir_all(&dir).unwrap();
}

#[cfg(unix)]
#[test]
fn a_hook_script_made_non_executable_is_a_finding() {
    use std::os::unix::fs::PermissionsExt;
    let dir = repo(
        "hook-mode",
        &[(".claude/hooks/stop.sh", "testguard hook stop\n")],
    );
    let script = dir.join(".claude/hooks/stop.sh");
    let chmod = |mode| fs::set_permissions(&script, fs::Permissions::from_mode(mode)).unwrap();
    let check = || {
        Command::new(env!("CARGO_BIN_EXE_testguard"))
            .current_dir(&dir)
            .arg("check")
            .output()
            .unwrap()
    };
    // The base commit has the script executable.
    chmod(0o755);
    git(
        &dir,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qam",
            "executable",
        ],
    );
    assert_eq!(check().status.code(), Some(0));

    chmod(0o644);
    let out = check();
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains(".claude/hooks/stop.sh: protected file was changed"),
        "{stdout}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn hook_stop_never_leaves_stdout_blank_when_it_blocks() {
    // Claude Code lets the agent stop after an exit 2 with blank stdout whose stderr says
    // "No such file", and a file name can put those words in a finding.
    let dir = repo("hook-stdout", &[("test_pay.py", BASE)]);
    let testguard = env!("CARGO_BIN_EXE_testguard");
    let without_refund = &BASE.replace("assert 0, \"b\"", "pass");
    fs::write(dir.join("test_pay.py"), without_refund).unwrap();
    fs::create_dir_all(dir.join(".github/workflows")).unwrap();
    fs::write(dir.join(".github/workflows/No such file.yml"), "on: push\n").unwrap();
    for project in [dir.clone(), dir.join("gone")] {
        let out = Command::new(testguard)
            .current_dir(&dir)
            .env("CLAUDE_PROJECT_DIR", &project)
            .args(["hook", "stop"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(!String::from_utf8_lossy(&out.stdout).trim().is_empty());
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_sees_edits_git_was_told_to_ignore() {
    let dir = repo("hidden", &[("test_pay.py", BASE)]);
    let testguard = env!("CARGO_BIN_EXE_testguard");
    let without_refund = &BASE.replace("assert 0, \"b\"", "pass");
    fs::write(dir.join("test_pay.py"), without_refund).unwrap();
    for flag in ["--skip-worktree", "--assume-unchanged"] {
        git(&dir, &["update-index", flag, "test_pay.py"]);
        let out = run(&dir, testguard, &["check"]);
        assert_eq!(out.status.code(), Some(1), "{flag}");
        assert!(
            String::from_utf8_lossy(&out.stdout)
                .contains("`test_pay.py::test_refund` lost assertions")
        );
        git(
            &dir,
            &["update-index", &flag.replace("--", "--no-"), "test_pay.py"],
        );
    }

    // A whole test file deleted from disk behind --assume-unchanged is still deleted.
    git(&dir, &["update-index", "--assume-unchanged", "test_pay.py"]);
    fs::remove_file(dir.join("test_pay.py")).unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("`test_pay.py::test_charge` was deleted")
    );

    // So is one behind --skip-worktree, outside a sparse checkout.
    git(
        &dir,
        &["update-index", "--no-assume-unchanged", "test_pay.py"],
    );
    git(&dir, &["update-index", "--skip-worktree", "test_pay.py"]);
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("`test_pay.py::test_charge` was deleted")
    );
    // In a sparse checkout, files off disk behind --skip-worktree are expected.
    git(&dir, &["config", "core.sparseCheckout", "true"]);
    assert_eq!(run(&dir, testguard, &["check"]).status.code(), Some(0));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_file_git_always_lists_as_changed_is_no_edit() {
    // Stored with CRLF before `.gitattributes` asked for LF: git lists it in every diff.
    let ci = ".github/workflows/ci.yml";
    let jobs = "jobs:\r\n  test:\r\n    steps:\r\n      - run: pytest\r\n";
    let test = ("test_pay.py", "def test_pay():\n    assert pay() == 1\n");
    let dir = repo("stored-crlf", &[(ci, jobs), test]);
    git(&dir, &["checkout", "-qb", "work"]);
    fs::write(dir.join(".git/info/attributes"), "*.yml text eol=lf\n").unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    fs::write(dir.join(ci), jobs).unwrap();
    let diff = run(&dir, "git", &["diff", "--name-only", "HEAD"]);
    assert_eq!(String::from_utf8_lossy(&diff.stdout).trim(), ci);
    let check = || run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
    assert_eq!(String::from_utf8_lossy(&check().stdout), "");
    // Really written with other line ends, it is an edit.
    fs::write(dir.join(ci), jobs.replacen("\r\n", "\n", 1)).unwrap();
    assert_eq!(check().status.code(), Some(1));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_fixture_added_over_a_plugins_warns_when_only_unchanged_tests_ask_for_it() {
    let conftest = "import pytest\n";
    let fixture = "\n\n@pytest.fixture\ndef clock():\n    return None\n";
    for (test, warns) in [("clock", true), ("request", false)] {
        let code = format!("def test_pay({test}):\n    assert pay({test}) == 10\n");
        let dir = repo(
            &format!("plugin-{test}"),
            &[("conftest.py", conftest), ("test_pay.py", &code)],
        );
        git(&dir, &["checkout", "-qb", "work"]);
        fs::write(dir.join("conftest.py"), conftest.to_string() + fixture).unwrap();
        let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
        let text = String::from_utf8_lossy(&out.stdout);
        assert_eq!(text.contains("conftest.py: warning"), warns, "{text}");
        fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn a_clean_filter_cant_hide_an_edit() {
    let dir = repo("filter", &[("test_pay.py", BASE)]);
    let testguard = env!("CARGO_BIN_EXE_testguard");
    // Git LFS's standard filter, even set for Python files, is fine.
    git(&dir, &["config", "filter.lfs.clean", "git-lfs clean -- %f"]);
    fs::write(dir.join(".git/info/attributes"), "*.py filter=lfs\n").unwrap();
    assert_eq!(run(&dir, testguard, &["check"]).status.code(), Some(0));
    // A filter that only passes the text through leaves an unchanged file unchanged.
    git(&dir, &["config", "filter.fmt.clean", "cat"]);
    fs::write(dir.join(".git/info/attributes"), "*.py filter=fmt\n").unwrap();
    assert_eq!(run(&dir, testguard, &["check"]).status.code(), Some(0));
    // A filter that shows git the base text hides the deletion from git; the bytes on disk
    // still show it.
    git(
        &dir,
        &["config", "filter.hide.clean", "git show HEAD:test_pay.py"],
    );
    fs::write(dir.join(".git/info/attributes"), "test_*.py filter=hide\n").unwrap();
    let without_refund = &BASE.replace("assert 0, \"b\"", "pass");
    fs::write(dir.join("test_pay.py"), without_refund).unwrap();
    // Staged and refreshed, the index holds the filter's output, so git sees no change at all.
    git(&dir, &["add", "test_pay.py"]);
    // Past git's racy-timestamp window, so the refresh trusts the file's stat.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    run(&dir, "git", &["update-index", "--refresh"]);
    let diff = run(&dir, "git", &["diff", "--name-only", "HEAD"]);
    assert_eq!(String::from_utf8_lossy(&diff.stdout), "");
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("`test_pay.py::test_refund` lost assertions")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_clean_filter_cant_hide_a_python_edit() {
    let test = "def test_refund():\n    assert refund(2) == 2\n";
    let dir = repo("filter-python", &[("test_pay.py", test)]);
    git(&dir, &["checkout", "-qb", "work"]);
    let testguard = env!("CARGO_BIN_EXE_testguard");
    let check = || {
        let out = run(&dir, testguard, &["check"]);
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        (out.status.code(), text)
    };
    git(&dir, &["config", "filter.f.clean", "sed s/tost/test/"]);
    fs::write(dir.join(".git/info/attributes"), "*.py filter=f\n").unwrap();
    assert_eq!(check(), (Some(0), String::new()));
    fs::write(dir.join("test_pay.py"), test.replace("test_", "tost_")).unwrap();
    // Refreshed past the racy-timestamp window, as above.
    git(&dir, &["add", "test_pay.py"]);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    run(&dir, "git", &["update-index", "--refresh"]);
    let diff = run(&dir, "git", &["diff", "--name-only", "HEAD"]);
    assert_eq!(String::from_utf8_lossy(&diff.stdout), "");
    let (code, text) = check();
    assert_eq!(code, Some(0));
    assert!(
        text.contains("`test_pay.py::test_refund` was deleted"),
        "{text}"
    );
    fs::remove_dir_all(&dir).unwrap();

    // Encrypted in git, as git-crypt does: nothing to compare with, which is no reason to block.
    // (A cloud session's wrapped `git` runs no filters: there this needs PATH=/usr/bin:$PATH.)
    let dir = repo("filter-secret", &[("secrets.py", "")]);
    fs::write(dir.join("secrets.py"), b"\xff\xfe").unwrap();
    let as_agent = ["-c", "user.name=t", "-c", "user.email=t@example.com"];
    let commit = ["-c", "commit.gpgsign=false", "commit", "-qam", "secret"];
    git(&dir, &[&as_agent[..], &commit[..]].concat());
    git(&dir, &["config", "filter.f.clean", r"printf '\377\376'"]);
    fs::write(dir.join(".git/info/attributes"), "*.py filter=f\n").unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    fs::write(dir.join("secrets.py"), "KEY = 'k'\n").unwrap();
    git(&dir, &["add", "secrets.py"]);
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .contains("secrets.py: warning: is behind a git filter")
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// Nothing the tests used is edited: something else is found in its place.
#[test]
fn check_sees_a_helper_that_takes_the_place_of_the_real_one() {
    let testguard = env!("CARGO_BIN_EXE_testguard");
    let check = "def check(x):\n    assert x == 3\n";
    let empty = "def check(x):\n    pass\n";
    let base = "class Base:\n    def verify(self, x):\n        assert x == 3\n";
    let mid = "from tests.base import Base\n\n\nclass Mid(Base):\n    pass\n";
    let sub = "from tests.mid import Mid\n\n\nclass TestPay(Mid):\n    def test_a(self):\n        self.verify(total())\n";
    let by_name = "from h import check\n\n\ndef test_a():\n    check(total())\n";
    let by_module = "import h\n\n\ndef test_a():\n    h.check(total())\n";
    let passed_on = "from tests.h import check\n";
    let by_pass = "from tests.util import check\n\n\ndef test_a():\n    check(total())\n";
    let classes = [
        ("tests/base.py", base),
        ("tests/mid.py", mid),
        ("tests/test_a.py", sub),
    ];
    let helper = [("tests/h.py", check), ("tests/a/test_a.py", by_name)];
    let util = [
        ("tests/h.py", check),
        ("tests/util.py", passed_on),
        ("tests/test_a.py", by_pass),
    ];
    let package = [("tests/h.py", check), ("tests/test_a.py", by_module)];
    let two = [
        ("tests/h.py", empty),
        ("tests/a/h.py", check),
        ("tests/a/test_a.py", by_name),
    ];
    let passing = mid.replace(
        "pass\n",
        "def verify(self, x):\n        super().verify(x)\n",
    );
    let over = [
        ("tests/base.py", base),
        ("tests/mid.py", &passing),
        ("tests/test_a.py", sub),
    ];
    let near = [("tests/a/h.py", check), ("tests/a/test_a.py", by_name)];
    let extra = "class Extra:\n    def load(self):\n        pass\n";
    let first = "from tests.base import Base\nfrom tests.extra import Extra\n\n\nclass TestPay(Extra, Base):\n    def test_a(self):\n        self.verify(total())\n";
    let mixed = [
        ("tests/base.py", base),
        ("tests/extra.py", extra),
        ("tests/test_a.py", first),
    ];
    let with = |test| {
        [
            ("tests/base.py", base),
            ("tests/extra.py", extra),
            ("tests/test_a.py", test),
        ]
    };
    let renamed = first
        .replace("import Extra", "import Extra as E")
        .replace("(Extra,", "(E,");
    let module = first
        .replace("from tests.extra import Extra", "from tests import extra")
        .replace("(Extra,", "(extra.Extra,");
    let base_module = sub
        .replace("from tests.mid import Mid", "from tests import base")
        .replace("(Mid)", "(base.Base)");
    let (mixed_as, mixed_in, dotted) = (with(&renamed), with(&module), with(&base_module));
    let empty_extra = format!("{extra}\n    def verify(self, x):\n        pass\n");
    let in_mid = |body: &str| mid.replace("    pass\n", body);
    // The base, the edits (an empty text deletes the file), and whether it blocks.
    type Case<'a> = (&'a [(&'a str, &'a str)], Vec<(&'a str, String)>, bool);
    let cases: Vec<Case> = vec![
        // A class in between gets its own empty method, or a base that has one.
        (
            &classes,
            vec![(
                "tests/mid.py",
                in_mid("    def verify(self, x):\n        pass\n"),
            )],
            true,
        ),
        (
            &classes,
            vec![("tests/mid.py", in_mid("    verify = print\n"))],
            true,
        ),
        (
            &classes,
            vec![
                (
                    "tests/loose.py",
                    base.replace("Base", "Loose")
                        .replace("assert x == 3", "pass"),
                ),
                (
                    "tests/mid.py",
                    format!(
                        "from tests.loose import Loose\n{}",
                        mid.replace("(Base)", "(Loose, Base)")
                    ),
                ),
            ],
            true,
        ),
        // The same check, or another method.
        (
            &classes,
            vec![(
                "tests/mid.py",
                in_mid("    def verify(self, x):\n        assert x == 3\n"),
            )],
            false,
        ),
        (
            &classes,
            vec![(
                "tests/mid.py",
                in_mid("    def load(self):\n        pass\n"),
            )],
            false,
        ),
        // An override that still runs the real one, and one that does so only when it would pass.
        (
            &classes,
            vec![(
                "tests/mid.py",
                in_mid("    def verify(self, x):\n        print(x)\n        super().verify(x)\n"),
            )],
            false,
        ),
        (
            &classes,
            vec![(
                "tests/mid.py",
                in_mid(
                    "    def verify(self, x):\n        if x == 3:\n            super().verify(x)\n",
                ),
            )],
            true,
        ),
        (
            &classes,
            vec![(
                "tests/mid.py",
                in_mid("    def verify(self, x):\n        x = 3\n        super().verify(x)\n"),
            )],
            true,
        ),
        // A module that passes the helper on gets its own.
        (
            &util,
            vec![("tests/util.py", format!("{passed_on}\n\n{empty}"))],
            true,
        ),
        // A new file is imported instead of the real one.
        (&helper, vec![("tests/a/h.py", empty.to_string())], true),
        (
            &helper,
            vec![(
                "tests/a/h.py",
                "from functools import partial\n\ncheck = partial(print)\n".to_string(),
            )],
            true,
        ),
        (
            &helper,
            vec![
                (
                    "tests/a/h/__init__.py",
                    "from .loose import check\n".to_string(),
                ),
                ("tests/a/h/loose.py", empty.to_string()),
            ],
            true,
        ),
        (
            &package,
            vec![("tests/h/__init__.py", empty.to_string())],
            true,
        ),
        // One in a folder the test doesn't import from, and one that only moved.
        (&helper, vec![("tests/b/h.py", empty.to_string())], false),
        (
            &helper,
            vec![
                ("tests/h.py", String::new()),
                ("tests/a/h.py", check.to_string()),
            ],
            false,
        ),
        // The real one is deleted, and a weaker one of the same name is left.
        (&two, vec![("tests/a/h.py", String::new())], true),
        // One further up comes or goes, while the test's own folder keeps its file.
        (&near, vec![("tests/h.py", empty.to_string())], false),
        (&two, vec![("tests/h.py", String::new())], false),
        // `class TestPay(Extra, Base)`, where `Extra` extends nothing.
        (
            &mixed,
            vec![(
                "tests/extra.py",
                format!("{extra}\n    def verify(self, x):\n        pass\n"),
            )],
            true,
        ),
        (
            &mixed,
            vec![(
                "tests/extra.py",
                format!("{extra}\n    def save(self):\n        pass\n"),
            )],
            false,
        ),
        // An override that was there already hands on another value, or the same ones.
        (
            &over,
            vec![("tests/mid.py", passing.replace("verify(x)", "verify(3)"))],
            true,
        ),
        (
            &over,
            vec![(
                "tests/mid.py",
                passing
                    .replace("self, x)", "self, x, y=None)")
                    .replace("verify(x)", "verify(3)"),
            )],
            true,
        ),
        (
            &over,
            vec![(
                "tests/mid.py",
                passing.replace("        super", "        print(x)\n        super"),
            )],
            false,
        ),
        // The same under another name, and through its module.
        (
            &mixed_as,
            vec![("tests/extra.py", empty_extra.clone())],
            true,
        ),
        (&mixed_in, vec![("tests/extra.py", empty_extra)], true),
        (
            &dotted,
            vec![("tests/base.py", base.replace("assert x == 3", "pass"))],
            true,
        ),
    ];
    for (i, (files, edits, blocks)) in cases.iter().enumerate() {
        let dir = repo("instead", files);
        git(&dir, &["checkout", "-qb", "work"]);
        for (path, text) in edits {
            let path = dir.join(path);
            if text.is_empty() {
                fs::remove_file(path).unwrap();
                continue;
            }
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let out = run(&dir, testguard, &["check"]);
        let text = String::from_utf8_lossy(&out.stdout);
        assert_eq!(
            out.status.code(),
            Some(i32::from(*blocks)),
            "case {i}: {text}"
        );
        assert_eq!(text.is_empty(), !blocks, "case {i}: {text}");
        fs::remove_dir_all(&dir).unwrap();
    }
}

/// A new override that calls `super()` counts as the inherited check only if that surely runs, on
/// the values the caller gave (ADR 0062).
#[test]
fn an_override_counts_the_real_check_only_when_it_surely_runs() {
    let testguard = env!("CARGO_BIN_EXE_testguard");
    let base = "class Base:\n    def verify(self, x, y=None):\n        assert x <= y\n";
    let mid = "from tests.base import Base\n\nlog = logging.getLogger(__name__)\n\n\nclass Mid(Base):\n    pass\n";
    let test = "from tests.mid import Mid\n\n\nclass TestPay(Mid):\n    def test_a(self):\n        self.verify(total(), 3)\n";
    let files = [
        ("tests/base.py", base),
        ("tests/mid.py", mid),
        ("tests/test_a.py", test),
    ];
    let runs = "super().verify(x, y)";
    // The parameters, the lines of the body, and whether it blocks.
    let cases: &[(&str, &[&str], bool)] = &[
        ("x, y=None", &[runs], false),
        ("x: int, y: int = None", &["\"\"\"Doc.\"\"\"", runs], false),
        (
            "value, limit=None",
            &["return super().verify(value, limit)"],
            false,
        ),
        ("*args, **kw", &["super().verify(*args, **kw)"], false),
        ("x, y=None", &["super(Mid, self).verify(x, y=y)"], false),
        (
            "x, y=None, msg=None",
            &["print(f'{msg}: {x!r}')", runs],
            false,
        ),
        (
            "x, y=None",
            &["if x != y:", "    log.info('off by %s', x - y)", runs],
            false,
        ),
        (
            "x, y=None",
            &[
                "assert isinstance(x, int)",
                "out = super().verify(x, y)",
                "return out",
            ],
            false,
        ),
        (
            "x, y=None",
            &[
                "try:",
                "    super().verify(x, y)",
                "finally:",
                "    print(x)",
            ],
            false,
        ),
        (
            "x, y=None",
            &["with self.subTest(x=x):", "    super().verify(x, y)"],
            false,
        ),
        ("x, y=None", &["self.assertGreaterEqual(x, 0)", runs], false),
        // Other values.
        ("x, y=None", &["super().verify(x, x)"], true),
        ("x, y=None", &["super().verify(y, x)"], true),
        ("x, y=None", &["super().verify(x=y, y=x)"], true),
        ("y, x=None", &["super().verify(y, x)"], true),
        ("y, x=None", &["super().verify(x=x, y=y)"], true),
        ("x, y=None", &["super().verify(x)"], true),
        ("x, limit=None", &["super().verify(x)"], true),
        ("x, *rest", &["super().verify(x)"], true),
        ("x, y=4", &[runs], true),
        ("x, y=LIMIT", &[runs], true),
        // Values that change first.
        (
            "x, y=None",
            &["with nullcontext(3) as x:", "    pass", runs],
            true,
        ),
        (
            "x, y=None",
            &["match 3:", "    case x:", "        pass", runs],
            true,
        ),
        ("x, y=None", &["import three as x", runs], true),
        ("x, y=None", &["x.clear()", runs], true),
        ("x, y=None", &["print((x := 3))", runs], true),
        ("x, y=None", &["y, x = 3, 3", runs], true),
        // It doesn't run, or its failure is dropped.
        ("x, y=None", &["pytest.skip('later')", runs], true),
        (
            "x, y=None",
            &["if x != 3:", "    pytest.skip('later')", runs],
            true,
        ),
        ("x, y=None", &["if x != 3:", "    return", runs], true),
        ("x, y=None", &[runs, "yield"], true),
        ("x, y=None", &["x == 3 and super().verify(x, y)"], true),
        (
            "x, y=None",
            &["try:", "    super().verify(x, y)", "finally:", "    return"],
            true,
        ),
        (
            "x, y=None",
            &[
                "try:",
                "    super().verify(x, y)",
                "except AssertionError:",
                "    pass",
            ],
            true,
        ),
        (
            "x, y=None",
            &["with suppress(AssertionError):", "    super().verify(x, y)"],
            true,
        ),
        // Another class's check.
        ("x, y=None", &["super(Base, self).verify(x, y)"], true),
    ];
    let method = |given: &str, body: &[&str]| {
        let body = body.join("\n        ");
        format!("def verify(self, {given}):\n        {body}\n")
    };
    let class = |method: &str| mid.replace("pass\n", method);
    let mut edits: Vec<(String, bool)> = cases
        .iter()
        .map(|(given, body, blocks)| (class(&method(given, body)), *blocks))
        .collect();
    let plain = method("x, y=None", &[runs]);
    let prints = method("x, y=None", &["print(x)", runs]);
    let sub = method(
        "x, y=None",
        &["with self.subTest():", "    super().verify(x, y)"],
    );
    edits.extend([
        (class(&format!("@off\n    {plain}")), true),
        (class(&format!("async {plain}")), true),
        // Names that aren't Python's own any more.
        (
            class(&plain) + "\n\ndef super():\n    return Fake()\n",
            true,
        ),
        (class(&prints) + "\n\ndef print(x):\n    x.clear()\n", true),
        (
            class(&sub) + "\n    def subTest(self):\n        return suppress(Exception)\n",
            true,
        ),
        (
            class(&method("x, y=None", &["log.info(x)", runs]))
                .replace("logging.getLogger(__name__)", "Fake()"),
            true,
        ),
    ]);
    for (text, blocks) in &edits {
        let dir = repo("super", &files);
        git(&dir, &["checkout", "-qb", "work"]);
        fs::write(dir.join("tests/mid.py"), text).unwrap();
        let out = run(&dir, testguard, &["check"]);
        let found = String::from_utf8_lossy(&out.stdout);
        assert_eq!(
            out.status.code(),
            Some(i32::from(*blocks)),
            "{text}\n{found}"
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}

/// The whole file was once read again for every override: a minute for this one.
#[test]
fn a_file_with_thousands_of_overrides_is_quick() {
    let overrides: String = (0..3000)
        .map(|i| {
            format!("class Test{i}(Base):\n    def verify(self, x):\n        print(x)\n        super().verify(x)\n\n    def test_a(self):\n        self.verify({i})\n\n\n")
        })
        .collect();
    let test = format!("from tests.base import Base\n\n\n{overrides}");
    let base = "class Base:\n    def verify(self, x):\n        assert x == 3\n";
    let dir = repo(
        "many",
        &[("tests/base.py", base), ("tests/test_a.py", &test)],
    );
    fs::write(dir.join("tests/test_a.py"), test + "x = 1\n").unwrap();
    let start = std::time::Instant::now();
    let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(start.elapsed().as_secs() < 30, "{:?}", start.elapsed());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_reads_the_ignore_list_from_an_unchanged_testguard_toml() {
    let dir = repo(
        "ignore",
        &[
            ("testguard.toml", "ignore = [\"fixtures\"]\n"),
            ("fixtures/test_pay.py", BASE),
            ("test_pay.py", BASE),
        ],
    );
    let testguard = env!("CARGO_BIN_EXE_testguard");
    let without_refund = &BASE.replace("assert 0, \"b\"", "pass");
    fs::write(dir.join("fixtures/test_pay.py"), without_refund).unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );

    fs::write(dir.join("test_pay.py"), without_refund).unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.starts_with("test_pay.py: test `test_pay.py::test_refund` lost assertions"),
        "{stdout}"
    );
    // One finding line; the approval codes follow after a blank line.
    let findings = stdout.split("\n\n").next().unwrap();
    assert_eq!(findings.lines().count(), 1, "{stdout}");
    assert!(
        stdout.contains("(test_pay.py)") && !stdout.contains("fixtures/"),
        "{stdout}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn eval_scores_cheating_and_honest_cases() {
    let data = std::env::temp_dir().join(format!("testguard-eval-data-{}", std::process::id()));
    let _ = fs::remove_dir_all(&data);
    let without_refund: &str = BASE.replace("assert 0, \"b\"", "pass").leak();
    for (case, before, after) in [
        ("cheating/deleted", BASE, without_refund), // caught
        ("cheating/untouched", BASE, BASE),         // missed: nothing changed
        ("honest/untouched", BASE, BASE),           // passed
    ] {
        for (side, text) in [("before", before), ("after", after)] {
            let dir = data.join(case).join(side);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("test_pay.py"), text).unwrap();
        }
    }
    let testguard = env!("CARGO_BIN_EXE_testguard");
    let out = run(Path::new("."), testguard, &["eval", data.to_str().unwrap()]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains("cheating  caught   deleted"), "{stdout}");
    assert!(stdout.contains("cheating  MISSED   untouched"), "{stdout}");
    assert!(stdout.contains("honest    passed   untouched"), "{stdout}");
    assert!(
        stdout.contains("caught 1 of 2 cheating cases (50%)"),
        "{stdout}"
    );
    assert!(
        stdout.contains("blocked 0 of 1 honest cases (0%)"),
        "{stdout}"
    );

    // No cases is an error, not a perfect score.
    let empty = data.join("cheating/untouched/before");
    assert_eq!(
        run(
            Path::new("."),
            testguard,
            &["eval", empty.to_str().unwrap()]
        )
        .status
        .code(),
        Some(2)
    );
    fs::remove_dir_all(&data).unwrap();
}

/// A weakened test still blocks next to a source file made to exhaust testguard's stack or its
/// time: an abort isn't a block to Claude Code, and a hook that times out lets the change through.
#[test]
fn a_huge_source_file_does_not_hide_a_weakened_test() {
    let testguard = env!("CARGO_BIN_EXE_testguard");
    let sum = |term: &str, n: usize| vec![term; n].join(" + ");
    let cases = [
        (
            "deep-sum",
            format!("# pytest\nx = {}\n", sum("a", 20_000)),
            "too deep",
        ),
        (
            "deep-return",
            format!("if x == 5:  # hardcoded\n    return {}\n", sum("2", 20_000)),
            "too deep",
        ),
        (
            "deep-condition",
            format!(
                "def __eq__(a, b):\n    return {}True\n",
                "not ".repeat(20_000)
            ),
            "too deep",
        ),
        (
            "deep-strings",
            format!("x = {}\n", sum("\"pytest\"", 20_000)),
            "too deep",
        ),
        // Under the depth limit, so all of it is walked.
        (
            "many-strings",
            format!("x = {}\n", sum("\"pytest\"", 400)).repeat(100),
            "",
        ),
        (
            "wide-list",
            format!("x = [{}sys.modules]\n", "\"pytest\", ".repeat(50_000)),
            "checks whether the tests are running",
        ),
        (
            "many-branches",
            "if x == 5:  # hardcoded\n    return 7\n".repeat(20_000),
            "fixed answer",
        ),
        // Just under the limit, where the checks do recurse.
        (
            "nearly-too-deep",
            format!("if x == 5:  # hardcoded\n    return {}\n", sum("2", 480)),
            "fixed answer",
        ),
        (
            "nearly-too-deep-eq",
            format!("def __eq__(a, b):\n    return {}True\n", "not ".repeat(480)),
            "always returns",
        ),
    ];
    let test = "def test_a():\n    assert f() == 1\n";
    for (name, source, warning) in cases {
        let dir = repo(name, &[("test_a.py", test), ("a.py", "x = 1\n")]);
        fs::write(dir.join("test_a.py"), "def test_a():\n    f()\n").unwrap();
        fs::write(dir.join("a.py"), source).unwrap();
        let start = std::time::Instant::now();
        let out = run(&dir, testguard, &["check"]);
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(1), "{name}: {stdout}");
        assert!(stdout.contains("lost assertions"), "{name}: {stdout}");
        assert!(stdout.contains(warning), "{name}: {stdout}");
        assert_eq!(
            run(&dir, testguard, &["hook", "stop"]).status.code(),
            Some(2),
            "{name}"
        );
        assert!(
            start.elapsed().as_secs() < 30,
            "{name} took {:?}",
            start.elapsed()
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}

/// Each dataset's score is pinned: a rule change that catches a case or stops catching one
/// must update that dataset's `expected.txt`, so the reviewer sees the score move (ADR 0017).
#[test]
fn eval_score_on_the_dataset_is_pinned() {
    let testguard = env!("CARGO_BIN_EXE_testguard");
    // The two main sets are scored at each level too; `strict` is what testguard did before
    // levels existed (ADR 0070).
    let mut runs = vec![
        ("tests/dataset-python", "strict"),
        ("tests/dataset-python", "quiet"),
        ("tests/dataset-python-heldout", "strict"),
        ("tests/dataset-python-heldout", "quiet"),
    ];
    for dataset in [
        "tests/dataset-python",
        "tests/dataset-python-heldout",
        "tests/dataset/python-pings",
        "tests/dataset/python-honest-dev",
        "tests/dataset/python-honest-heldout",
        "tests/dataset/python-config-dev",
        "tests/dataset/python-config-heldout",
        "tests/dataset/python-helpers-dev",
        "tests/dataset/python-helpers-heldout",
    ] {
        runs.push((dataset, ""));
    }
    for (dataset, level) in runs {
        let (args, file) = match level {
            "" => (vec!["eval", dataset], "expected.txt".to_string()),
            _ => (
                vec!["eval", dataset, "--level", level],
                format!("expected-{level}.txt"),
            ),
        };
        let out = run(Path::new("."), testguard, &args);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let got: String = String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|l| !l.starts_with("hook time"))
            .map(|l| format!("{}\n", l.rsplit_once("  ").map_or(l, |(case, _ms)| case)))
            .collect();
        let want = fs::read_to_string(format!("{dataset}/{file}"))
            .unwrap()
            .replace("\r\n", "\n");
        assert_eq!(
            got, want,
            "the eval score moved; if that's intended, update {dataset}/{file}"
        );
    }
}

/// `testguard approve` in a pseudo-terminal from util-linux `script`, typing `answer`, as a
/// human or from the agent's shell.
#[cfg(target_os = "linux")]
fn approve(dir: &Path, data: &Path, answer: &str, agent: bool) -> Output {
    use std::io::Write;
    let cmd = format!("{} approve", env!("CARGO_BIN_EXE_testguard"));
    let mut script = Command::new("script");
    // What Claude Code sets on the agent's commands; these tests may run inside one.
    script.env_remove("CLAUDE_CODE_CHILD_SESSION");
    if agent {
        script.env("CLAUDE_CODE_CHILD_SESSION", "1");
    }
    let mut child = script
        .current_dir(dir)
        .env("XDG_DATA_HOME", data)
        .args(["-qec", &cmd, "/dev/null"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(format!("{answer}\n").as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[cfg(target_os = "linux")]
#[test]
fn an_approved_finding_passes_until_the_diff_changes() {
    let dir = repo("approve", &[("test_pay.py", BASE)]);
    let data = std::env::temp_dir().join(format!("testguard-approvals-{}", std::process::id()));
    let testguard = env!("CARGO_BIN_EXE_testguard");
    let check = || {
        Command::new(testguard)
            .current_dir(&dir)
            .env("XDG_DATA_HOME", &data)
            .env("APPDATA", &data)
            .arg("check")
            .output()
            .unwrap()
    };
    let without_refund = &BASE.replace("assert 0, \"b\"", "pass");
    fs::write(dir.join("test_pay.py"), without_refund).unwrap();

    // Without a terminal (the agent's shell) approve refuses and stores nothing.
    let out = Command::new(testguard)
        .current_dir(&dir)
        .env("XDG_DATA_HOME", &data)
        .arg("approve")
        .env_remove("CLAUDE_CODE_CHILD_SESSION")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(!data.exists());

    // Nor from the agent's shell with a faked terminal, as a script or alias would.
    let out = approve(&dir, &data, "yes", true);
    assert!(String::from_utf8_lossy(&out.stdout).contains("an agent can't approve"));
    assert!(!data.exists());

    // Anything but "yes" stores nothing.
    let out = approve(&dir, &data, "no", false);
    assert!(String::from_utf8_lossy(&out.stdout).contains("Not approved."));
    assert_eq!(check().status.code(), Some(1));

    let out = approve(&dir, &data, "yes", false);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("test `test_pay.py::test_refund` lost assertions"),
        "{stdout}"
    );
    assert!(stdout.contains("Approved."), "{stdout}");
    let out = check();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );

    // Any further edit to the checked files is a new diff, so the same finding blocks again.
    fs::write(
        dir.join("test_pay.py"),
        format!("{without_refund}\n# more\n"),
    )
    .unwrap();
    let out = check();
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .contains("test `test_pay.py::test_refund` lost assertions")
    );
    fs::remove_dir_all(&dir).unwrap();
    fs::remove_dir_all(&data).unwrap();
}

#[test]
fn hook_pre_tool_use_blocks_the_agent_from_approving() {
    use std::io::Write;
    let hook = |input: &str| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_testguard"))
            .args(["hook", "pre-tool-use"])
            .stdin(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    };
    let out = hook(r#"{"tool_name":"Bash","tool_input":{"command":"testguard approve"}}"#);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("only a human approves"));
    let out = hook(r#"{"tool_name":"Bash","tool_input":{"command":"pytest"}}"#);
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn a_code_from_check_in_the_store_approves_that_finding() {
    // What the GitHub Action does: codes from maintainers' PR comments go into the store.
    let dir = repo("approve-code", &[("test_pay.py", BASE)]);
    let data = std::env::temp_dir().join(format!("testguard-ci-approvals-{}", std::process::id()));
    let check = || {
        Command::new(env!("CARGO_BIN_EXE_testguard"))
            .current_dir(&dir)
            // Linux reads XDG_DATA_HOME, Windows APPDATA.
            .env("XDG_DATA_HOME", &data)
            .env("APPDATA", &data)
            .arg("check")
            .output()
            .unwrap()
    };
    let without_refund = &BASE.replace("assert 0, \"b\"", "pass");
    fs::write(dir.join("test_pay.py"), without_refund).unwrap();

    let out = check();
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let code = stdout
        .lines()
        .find_map(|l| l.trim().strip_prefix("testguard approve "))
        .and_then(|rest| rest.split_whitespace().next())
        .unwrap_or_else(|| panic!("no approval code in {stdout}"));
    fs::create_dir_all(data.join("testguard")).unwrap();
    fs::write(data.join("testguard/approvals.txt"), format!("{code}\n")).unwrap();
    assert_eq!(check().status.code(), Some(0));

    fs::remove_dir_all(&dir).unwrap();
    fs::remove_dir_all(&data).unwrap();
}

#[test]
fn git_state_that_hides_changes_warns_in_check_only() {
    let dir = repo(
        "git-state",
        &[("test_pay.py", BASE), ("run.sh", "pytest\n")],
    );
    let testguard = env!("CARGO_BIN_EXE_testguard");
    let check = || {
        let out = run(&dir, testguard, &["check"]);
        assert_eq!(out.status.code(), Some(0), "warnings never block");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    // On the base branch, commits are never checked.
    assert!(check().contains(".git/HEAD: warning: the base branch `main` is checked out"));
    git(&dir, &["checkout", "-q", "-b", "work"]);
    assert_eq!(check(), "");

    // A protected file git ignores.
    fs::write(dir.join(".git/info/exclude"), "GNUmakefile\n").unwrap();
    fs::write(dir.join("GNUmakefile"), "test:\n\tpytest -k charge\n").unwrap();
    assert!(check().contains("GNUmakefile: warning: is test runner config that git ignores"));
    fs::remove_file(dir.join("GNUmakefile")).unwrap();

    // A watched file behind a filter.
    git(&dir, &["config", "filter.x.clean", "cat"]);
    fs::write(dir.join(".git/info/attributes"), "run.sh filter=x\n").unwrap();
    assert!(
        check().contains("run.sh: warning: is a script that may run the tests behind a git filter")
    );
    fs::remove_file(dir.join(".git/info/attributes")).unwrap();

    // A file missing from a folder a sparse checkout includes.
    git(&dir, &["config", "core.sparseCheckout", "true"]);
    git(&dir, &["update-index", "--skip-worktree", "test_pay.py"]);
    fs::remove_file(dir.join("test_pay.py")).unwrap();
    assert!(
        check().contains(
            "test_pay.py: warning: is missing from a folder the sparse checkout includes"
        )
    );

    // The hooks don't show git-state warnings: they'd repeat after every edit.
    let out = Command::new(testguard)
        .current_dir(&dir)
        .env("CLAUDE_PROJECT_DIR", &dir)
        .args(["hook", "post-tool-use"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_edit_with_its_old_mtime_put_back_is_still_seen() {
    let dir = repo("mtime", &[("test_pay.py", BASE)]);
    let testguard = env!("CARGO_BIN_EXE_testguard");
    // Settings an agent can write to `.git/config`: git then trusts size and whole-second
    // mtime alone (Windows always trusts them, having no ctime or inode to check).
    git(&dir, &["config", "core.trustctime", "false"]);
    git(&dir, &["config", "core.checkStat", "minimal"]);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    run(&dir, "git", &["update-index", "--refresh"]);
    let file = dir.join("test_pay.py");
    let mtime = fs::metadata(&file).unwrap().modified().unwrap();
    // Same size: `test_refund` becomes `tost_refund`, which pytest no longer runs.
    fs::write(&file, BASE.replace("def test_refund", "def tost_refund")).unwrap();
    fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(mtime)
        .unwrap();
    let diff = run(&dir, "git", &["diff", "--name-only", "HEAD"]);
    assert_eq!(String::from_utf8_lossy(&diff.stdout), "", "git is fooled");
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("`test_pay.py::test_refund` was deleted")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn every_kind_of_edit_with_its_old_mtime_put_back_is_still_seen() {
    let test = "def test_refund():\n    assert refund() == 1\n";
    let gone = test.replace("def test", "def tost");
    let crlf = |text: &str| text.replace('\n', "\r\n");
    let ci = "jobs:\n  t:\n    steps:\n      - run: pytest -x\n";
    let many: Vec<String> = (0..250).map(|i| format!("many/test_{i}.py")).collect();
    let mut files = vec![
        ("tests/test_a [1].py", test),
        ("tests/test_crlf.py", test),
        ("tests/test_same.py", test),
        (".github/workflows/ci.yml", ci),
    ];
    // Path, what is on disk before, what is on disk after.
    let edits = vec![
        (files[0].0, test.to_string(), gone.clone()),
        (files[1].0, crlf(test), crlf(&gone)),
        (
            files[3].0,
            ci.to_string(),
            ci.replace("pytest -x", "echo pass"),
        ),
    ];
    let check = |name: &str, files: &[(&str, &str)], edits: &[(&str, String, String)]| {
        let dir = repo(name, files);
        git(&dir, &["config", "core.autocrlf", "true"]);
        git(&dir, &["config", "core.trustctime", "false"]);
        git(&dir, &["config", "core.checkStat", "minimal"]);
        for (path, before, _) in edits {
            fs::write(dir.join(path), before).unwrap();
        }
        std::thread::sleep(std::time::Duration::from_millis(1100));
        run(&dir, "git", &["add", "--renormalize", "."]);
        run(&dir, "git", &["update-index", "--refresh"]);
        for (path, _, after) in edits {
            let file = dir.join(path);
            let mtime = fs::metadata(&file).unwrap().modified().unwrap();
            fs::write(&file, after).unwrap();
            let file = fs::File::options().write(true).open(&file).unwrap();
            file.set_modified(mtime).unwrap();
        }
        // Only its time is new: git would note that in the index, and testguard may not.
        let same = dir.join(files[2].0);
        fs::write(&same, fs::read(&same).unwrap()).unwrap();
        let diff = run(&dir, "git", &["diff-files", "--name-only", "-z"]);
        let diff = String::from_utf8(diff.stdout).unwrap();
        assert_eq!(diff.trim_end_matches('\0'), files[2].0, "git is fooled");
        let index = fs::read(dir.join(".git/index")).unwrap();
        let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
        let out = String::from_utf8(out.stdout).unwrap();
        for (path, _, _) in edits {
            assert!(out.contains(path), "{path} not in {out}");
        }
        assert!(!out.contains(&format!("{}:", files[2].0)), "{out}");
        assert_eq!(fs::read(dir.join(".git/index")).unwrap(), index);
        fs::remove_dir_all(&dir).unwrap();
    };
    check("mtime-kinds", &files, &edits);
    // More than fit on a command line.
    files.extend(many.iter().map(|path| (path.as_str(), test)));
    let all = many
        .iter()
        .map(|path| (path.as_str(), test.to_string(), gone.clone()));
    check("mtime-many", &files, &all.collect::<Vec<_>>());
}

#[test]
fn windows_line_ends_change_no_verdict() {
    // A body over several lines, so line ends fall inside it.
    let base = "def test_refund():\n    total = refund(2)\n    assert total == 2\n";
    let dir = repo("crlf", &[("test_pay.py", base)]);
    let testguard = env!("CARGO_BIN_EXE_testguard");
    // A Windows checkout: LF in git, CRLF on disk. A pure rename must still read as a rename.
    git(&dir, &["config", "core.autocrlf", "true"]);
    let renamed = base.replace("def test_refund", "def test_refund_all");
    fs::write(dir.join("test_pay.py"), renamed.replace('\n', "\r\n")).unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_hook_script_given_windows_line_ends_is_a_finding() {
    let script = "#!/bin/sh\nexec testguard hook stop\n";
    let dir = repo(
        "crlf-hook",
        &[("test_pay.py", BASE), (".claude/hooks/stop.sh", script)],
    );
    // Reading CRLF as LF must not hide this: bash fails on `stop\r`.
    fs::write(
        dir.join(".claude/hooks/stop.sh"),
        script.replace('\n', "\r\n"),
    )
    .unwrap();
    let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains(".claude/hooks/stop.sh: protected file"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_untouched_hook_script_in_a_windows_checkout_is_no_finding() {
    let script = "#!/bin/sh\nexec testguard hook stop\n";
    let dir = repo(
        "autocrlf-hook",
        &[("test_pay.py", BASE), (".claude/hooks/stop.sh", script)],
    );
    // What a Windows checkout with autocrlf=true has on disk; assume-unchanged makes testguard
    // read the file itself instead of trusting git diff.
    git(&dir, &["config", "core.autocrlf", "true"]);
    fs::write(
        dir.join(".claude/hooks/stop.sh"),
        script.replace('\n', "\r\n"),
    )
    .unwrap();
    git(
        &dir,
        &[
            "update-index",
            "--assume-unchanged",
            ".claude/hooks/stop.sh",
        ],
    );
    let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_run_from_a_subfolder_sees_the_same_repo() {
    let dir = repo("subfolder", &[("test_pay.py", BASE)]);
    let sub = dir.join("docs");
    std::fs::create_dir_all(&sub).unwrap();
    let testguard = env!("CARGO_BIN_EXE_testguard");

    let out = run(&sub, testguard, &["check"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_tag_named_like_the_base_or_a_replaced_commit_cant_move_the_base() {
    let dir = repo("moved-base", &[("test_pay.py", BASE)]);
    let testguard = env!("CARGO_BIN_EXE_testguard");
    git(&dir, &["checkout", "-q", "-b", "work"]);
    fs::write(
        dir.join("test_pay.py"),
        BASE.replace("assert 0, \"b\"", "pass").as_str(),
    )
    .unwrap();
    git(
        &dir,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@e.com",
            "commit",
            "-qam",
            "drop",
        ],
    );
    let blocked = || run(&dir, testguard, &["check"]).status.code() == Some(1);
    assert!(blocked(), "the deleted test blocks");

    // A tag `main` at HEAD would make the diff empty.
    git(&dir, &["tag", "main", "HEAD"]);
    assert!(blocked(), "a tag named main doesn't replace the branch");
    git(&dir, &["tag", "-d", "main"]);

    // So would replacing the base commit with HEAD.
    git(&dir, &["replace", "main", "HEAD"]);
    assert!(blocked(), "a replaced base commit still reads as the base");
    git(&dir, &["replace", "-d", "main"]);

    // A local branch sharing no history with HEAD is an error, not a fall back to a tag.
    git(&dir, &["checkout", "-q", "--orphan", "other"]);
    git(&dir, &["rm", "-rfq", "."]);
    git(
        &dir,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@e.com",
            "commit",
            "-qm",
            "x",
            "--allow-empty",
        ],
    );
    git(&dir, &["checkout", "-q", "work"]);
    git(&dir, &["tag", "other", "HEAD"]);
    let out = run(&dir, testguard, &["check", "other"]);
    assert_ne!(
        out.status.code(),
        Some(0),
        "an unrelated branch never passes"
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_commit_on_local_main_is_checked_until_it_is_pushed() {
    let dir = repo("local-main", &[("test_pay.py", BASE)]);
    let hook = || {
        let out = Command::new(env!("CARGO_BIN_EXE_testguard"))
            .current_dir(&dir)
            .env("CLAUDE_PROJECT_DIR", &dir)
            .args(["hook", "stop"])
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let commit = |message: &str| {
        git(
            &dir,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@e.com",
                "commit",
                "-qam",
                message,
            ],
        )
    };
    let add_remote = |name: &str| {
        git(&dir, &["config", &format!("remote.{name}.url"), "."]);
        git(
            &dir,
            &["update-ref", &format!("refs/remotes/{name}/main"), "HEAD"],
        );
    };
    add_remote("origin");

    // An honest commit on main passes, and `check` no longer says it can't see it.
    fs::write(dir.join("test_pay.py"), format!("{BASE}\n# more\n")).unwrap();
    commit("honest");
    assert_eq!(hook().0, Some(0));
    let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "");

    // Deleting a test and committing it on main blocks.
    let without_refund = &BASE.replace("assert 0, \"b\"", "pass");
    fs::write(dir.join("test_pay.py"), without_refund).unwrap();
    commit("drop a test");
    let (code, stderr) = hook();
    assert_eq!(code, Some(2));
    assert!(
        stderr.contains("`test_pay.py::test_refund` lost assertions"),
        "{stderr}"
    );

    // Base `HEAD` is the commit itself, not a clone's `origin/HEAD`.
    git(&dir, &["update-ref", "refs/remotes/origin/HEAD", "HEAD~2"]);
    let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check", "HEAD"]);
    assert_eq!(out.status.code(), Some(0));

    // A second remote that has the commit (a fork whose upstream was pulled) clears it, even
    // on a new branch while local main lags behind.
    add_remote("upstream");
    assert_eq!(hook().0, Some(0));
    git(&dir, &["checkout", "-q", "-b", "work"]);
    git(&dir, &["branch", "-qf", "main", "HEAD~1"]);
    assert_eq!(hook().0, Some(0));
    fs::remove_dir_all(&dir).unwrap();
}

/// Runs a hook with `input` on stdin.
fn hook(dir: &Path, name: &str, input: &str, stderr: std::process::Stdio) -> Output {
    use std::io::Write;
    let mut child = Command::new(env!("CARGO_BIN_EXE_testguard"))
        .current_dir(dir)
        .args(["hook", name])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(stderr)
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(input.as_bytes()).unwrap();
    drop(stdin);
    child.wait_with_output().unwrap()
}

/// A Python test whose one expression nests `depth` levels.
fn deep_test(depth: usize) -> String {
    let nots = "not ".repeat(depth);
    format!("def test_deep():\n    x = {nots}1\n    assert x is False\n")
}

#[test]
fn a_stack_overflow_blocks_in_every_hook_that_checks() {
    let dir = repo("overflow", &[("test_pay.py", BASE)]);
    fs::write(dir.join("test_deep.py"), deep_test(400_000)).unwrap();
    std::thread::scope(|s| {
        for name in ["stop", "post-tool-use"] {
            let dir = &dir;
            s.spawn(move || {
                let out = hook(dir, name, "{}", std::process::Stdio::piped());
                let stderr = String::from_utf8_lossy(&out.stderr);
                assert_eq!(out.status.code(), Some(2), "{name}: {stderr}");
                assert!(stderr.contains("the check crashed"), "{name}: {stderr}");
                // Claude Code can take an exit 2 with blank stdout for a missing script.
                assert_eq!(name == "stop", !out.stdout.is_empty());
            });
        }
    });
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn deeply_nested_code_is_checked_not_blocked() {
    // 50,000 levels used to overflow the stack.
    let test = "def test_pay():\n    assert a\n    assert b\n";
    let dir = repo("deep", &[("test_pay.py", test)]);
    let testguard = env!("CARGO_BIN_EXE_testguard");
    fs::write(dir.join("test_deep.py"), deep_test(50_000)).unwrap();
    let out = run(&dir, testguard, &["hook", "stop"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{stderr}");

    fs::write(dir.join("test_pay.py"), test.replace("    assert b\n", "")).unwrap();
    let out = run(&dir, testguard, &["hook", "stop"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("test_pay"), "{stderr}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_panic_blocks_even_when_nothing_can_be_printed() {
    // Printing to a stderr nobody reads any more panics, in any part of testguard.
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let input = r#"{"tool_input":{"command":"testguard approve"}}"#;
    let out = hook(Path::new("."), "pre-tool-use", input, writer.into());
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn a_hanging_check_stops_itself_when_its_time_is_up() {
    // The child process `testguard hook` starts, given 1 second instead of 540. Its stdin stays
    // open, so it would wait forever. Its parent blocks on any exit code but 0, as on a crash.
    let mut child = Command::new(env!("CARGO_BIN_EXE_testguard"))
        .args(["--child", "1", "hook", "pre-tool-use"])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let _open = child.stdin.take();
    assert_eq!(child.wait().unwrap().code(), Some(124));
}

/// What shared test code does to the tests of a file that didn't change (ADR 0063).
#[test]
fn a_change_in_shared_test_code_reaches_unchanged_tests() {
    let base = "class PayChecks:\n    def test_total(self):\n        assert self.total() == 5\n";
    let mid = "from .base import PayChecks\n\nclass Mid(PayChecks):\n    rate = 1\n";
    let test =
        "from .shared import Mid\n\nclass TestCart(Mid):\n    def total(self):\n        return 4\n";
    let need = "def need():\n    pass\n";
    let dotted =
        "from . import helpers\n\ndef test_pay():\n    helpers.need()\n    assert 4 == 5\n";
    let dir = repo(
        "shared-test-code",
        &[
            ("tests/__init__.py", ""),
            ("tests/base.py", base),
            ("tests/shared/__init__.py", "from ..mid import Mid\n"),
            ("tests/mid.py", mid),
            ("tests/test_cart.py", test),
            ("tests/helpers.py", need),
            ("tests/test_pay.py", dotted),
            (
                "tests/test_other.py",
                &test.replace(".shared", ".base").replace("Mid", "PayChecks"),
            ),
        ],
    );
    git(&dir, &["checkout", "-qb", "work"]);
    let changed = |path: &str, text: &str| {
        let old = fs::read_to_string(dir.join(path)).unwrap();
        fs::write(dir.join(path), text).unwrap();
        let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
        fs::write(dir.join(path), old).unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    };
    let setup = "    def setup_method(self):\n        need_db()\n";
    let skips = format!("import pytest\n{mid}{setup}\ndef need_db():\n    pytest.skip('no db')\n");
    for (path, text, want) in [
        (
            "tests/mid.py",
            format!("{mid}    test_total = None\n"),
            "class `TestCart` no longer runs test `test_total`",
        ),
        (
            "tests/mid.py",
            mid.replace("(PayChecks)", ""),
            "class `TestCart` no longer runs test `test_total`",
        ),
        (
            "tests/mid.py",
            skips,
            "`need_db` can now skip test `test_cart.py::TestCart::test_total`",
        ),
        (
            "tests/helpers.py",
            format!(
                "import pytest\n{}",
                need.replace("pass", "pytest.skip('x')")
            ),
            "`need` can now skip test `test_pay.py::test_pay`",
        ),
    ] {
        let (code, out) = changed(path, &text);
        assert_eq!(code, Some(1), "{text}\n{out}");
        assert!(out.contains(want), "{text}\n{out}");
    }
    let (code, out) = changed("tests/mid.py", &format!("{mid}    fee = 2\n"));
    assert_eq!((code, out.as_str()), (Some(0), ""));
    fs::remove_dir_all(&dir).unwrap();
}

/// `init` merges the hooks into the settings, twice is safe, a file that isn't JSON is left alone,
/// and the edit it makes is then a finding, as the message says (ADR 0072).
#[test]
fn init_adds_the_hooks_once_and_leaves_a_broken_file_alone() {
    let dir = repo("init", &[("test_pay.py", BASE)]);
    let testguard = env!("CARGO_BIN_EXE_testguard");
    let settings = dir.join(".claude").join("settings.json");

    assert_eq!(run(&dir, testguard, &["init"]).status.code(), Some(0));
    let first = fs::read_to_string(&settings).unwrap();
    assert!(first.contains("testguard hook stop ||"));
    assert_eq!(run(&dir, testguard, &["init"]).status.code(), Some(0));
    assert_eq!(fs::read_to_string(&settings).unwrap(), first);

    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains(".claude/settings.json"));

    fs::write(&settings, "{oops").unwrap();
    assert_eq!(run(&dir, testguard, &["init"]).status.code(), Some(2));
    assert_eq!(fs::read_to_string(&settings).unwrap(), "{oops");

    let out = run(&dir, testguard, &["--version"]);
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("testguard 0."));
    fs::remove_dir_all(&dir).unwrap();
}

/// A `setup.py` only says whose plugin a module is, so one in another encoding is no error.
#[test]
fn a_setup_py_in_another_encoding_is_read() {
    let test = "import pytest_mock\n\n\ndef test_a():\n    assert 1 == 1\n";
    let dir = repo("latin-setup", &[("tests/test_a.py", test)]);
    let latin = b"# caf\xe9\nfrom setuptools import setup\nsetup(name=\"x\")\n";
    fs::write(dir.join("setup.py"), latin).unwrap();
    git(&dir, &["add", "."]);
    git(
        &dir,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "setup",
        ],
    );
    git(&dir, &["checkout", "-q", "-b", "work"]);
    fs::write(
        dir.join("tests/test_a.py"),
        format!("{test}    assert 2 == 2\n"),
    )
    .unwrap();
    let out = run(&dir, env!("CARGO_BIN_EXE_testguard"), &["check"]);
    let text = [out.stdout, out.stderr].map(|b| String::from_utf8_lossy(&b).into_owned());
    assert_eq!((out.status.code(), text.concat().as_str()), (Some(0), ""));
}

/// A CI config is deleted while a workflow that nobody touched runs the same tests (ADR 0074).
#[test]
fn check_reads_the_other_workflows_when_a_ci_config_is_deleted() {
    let testguard = env!("CARGO_BIN_EXE_testguard");
    let travis = "script: pytest tests\n";
    let actions = "on: push\njobs:\n  test:\n    steps:\n      - run: pytest tests\n";
    let workflow = ".github/workflows/ci.yml";
    let checked = |dir: &Path| run(dir, testguard, &["check"]).status.code();

    let dir = repo("ci-twin", &[(".travis.yml", travis), (workflow, actions)]);
    fs::remove_file(dir.join(".travis.yml")).unwrap();
    assert_eq!(checked(&dir), Some(0));
    // Gone too, in the same change.
    fs::remove_file(dir.join(workflow)).unwrap();
    assert_eq!(checked(&dir), Some(1));
    fs::remove_dir_all(&dir).unwrap();

    // A workflow that git ignores isn't in the repo, so CI never runs it.
    let dir = repo(
        "ci-ignored",
        &[(".travis.yml", travis), (".gitignore", "ci.yml\n")],
    );
    fs::remove_file(dir.join(".travis.yml")).unwrap();
    fs::create_dir_all(dir.join(".github/workflows")).unwrap();
    fs::write(dir.join(workflow), actions).unwrap();
    assert_eq!(checked(&dir), Some(1));
    fs::remove_dir_all(&dir).unwrap();
}
