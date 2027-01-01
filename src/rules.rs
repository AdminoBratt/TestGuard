//! The rules: pure functions from the tests before and after a change to findings.

use crate::answers::{gives_value, same_code};
use crate::config::Strictness;
use crate::config_edits::{self, Level};
use crate::expected::{Expected, Value};
use crate::python::{Runs, mentions};
use crate::stricter;
use crate::switched_off;
use crate::{ChangedFile, Finding};
use std::cell::LazyCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

/// A test function and where it lives.
#[derive(Default)]
pub struct Test {
    pub path: String,
    pub name: String,
    pub body: String,
    pub assertions: usize,
    /// What each assertion checks, for Python (`python::check_text`).
    pub checks: Vec<String>,
    /// Those of them in helpers a Python test calls for a value (`data = load(x)`).
    pub guards: usize,
    /// Those of them written in a Python test itself.
    pub direct: usize,
    /// Those of them that are a `raise` in a Python test itself.
    pub raises: usize,
    /// The calls of a Python test that are named like an assertion and whose function only raises
    /// (`assert_same(total(), 5)`): its own checks count for them.
    pub handed: Vec<String>,
    /// The functions a Python test calls, with the assertions in each.
    pub helpers: Vec<(String, usize)>,
    /// The last part of the name of each, with its file and text.
    pub helper_code: Vec<(String, String, Arc<str>)>,
    /// The text of a Python test, without its decorators.
    pub code: Arc<str>,
    /// The last part of the name in each call a Python test makes itself.
    pub calls_itself: HashSet<String>,
    /// The calls in it and in those functions whose crash fails a Python test.
    pub calls: Vec<String>,
    /// The names in the calls it and those functions make (`Helpers::fakes`).
    pub called: HashSet<String>,
    /// Those that lead to a fake, in the same form, each with how it's written.
    pub fakes: BTreeMap<String, String>,
    /// The fixtures, setup and teardown functions around a Python test.
    pub around: Vec<Arc<Around>>,
    /// What the decorators of it and its class check.
    pub wraps: Vec<String>,
    /// The fixtures it asks for and the classes it extends that testguard can't follow.
    pub unread: HashSet<String>,
    pub skips: usize,
    /// Those of them in a Python test itself and its decorators.
    pub own_skips: usize,
    /// The skips every test of a Python file counts.
    pub module_skips: usize,
    /// What the files show about whether a Python test runs.
    pub runs: Runs,
    /// The skips a Python test can reach, by the file and id of the function or class they are in.
    ///
    pub shared_skips: BTreeMap<(String, String), Skips>,
    /// Those of them in helpers this change adds and the test can't reach.
    pub idle_skips: usize,
    /// Cases in literal Python `parametrize` lists around the test.
    pub cases: usize,
    /// The size of what each `parametrize` around a Python test takes its cases from, by
    /// argument names, and whether it's a literal list.
    pub sources: Vec<(String, bool, CaseSize)>,
    /// The checks of a Python test and its helpers that are in a loop.
    pub rounds: Vec<Rounds>,
    /// Those that may not run, under a condition for example.
    pub unsure: Vec<String>,
    /// What the names a Python test's own checks compare with are set to.
    pub expected: Vec<Expected>,
}

/// A fixture, setup or teardown function that runs around a Python test, with what it checks.
#[derive(PartialEq)]
pub struct Around {
    pub path: String,
    /// Its id there: `no_leaks`, `TestPay::tearDown`.
    pub name: String,
    /// What a test gets it by: the fixture's name, or the class of a method.
    pub owner: String,
    /// What it checks before the test runs, so mostly that the setup worked.
    pub before: Vec<String>,
    /// And after it: a check of what the test did.
    pub after: Vec<String>,
    /// What its decorators and the context managers around its `yield` check.
    pub wraps: Vec<String>,
    /// The fixtures it asks for itself.
    pub asks: Vec<String>,
    /// The skips it can make, itself or in what it calls (`Test::shared_skips`).
    pub skips: BTreeMap<(String, String), (usize, usize)>,
}

/// The skips in one function or class.
#[derive(Clone, PartialEq)]
pub struct Skips {
    pub skips: usize,
    /// How many conditions they are under, all together.
    pub conditions: usize,
    /// They are in `Test::skips` too.
    pub counted: bool,
}

/// How many cases a `parametrize` or a loop can get, as far as its source shows: that of
/// `python::Source` with everything it uses that testguard can follow.
#[derive(Clone, Default, PartialEq)]
pub struct CaseSize {
    pub entries: usize,
    pub gates: usize,
    /// Those of its gates that are written in the loop or `parametrize` itself.
    pub here: usize,
    /// The names in it that testguard can't follow, which may make cases too.
    pub unknown: HashSet<String>,
    /// The entries of what it only compares with, which pick cases: `x in EXACT`.
    pub picked: usize,
    /// Something in it can make cases that aren't counted (`python::Source::other`).
    pub other: bool,
}

impl CaseSize {
    fn sum<'a>(sizes: impl Iterator<Item = &'a CaseSize>) -> CaseSize {
        let mut sum = CaseSize::default();
        sizes.for_each(|size| sum.add(size));
        sum
    }

    pub fn add(&mut self, other: &CaseSize) {
        self.entries = self.entries.saturating_add(other.entries);
        self.gates = self.gates.saturating_add(other.gates);
        self.here = self.here.saturating_add(other.here);
        self.picked = self.picked.saturating_add(other.picked);
        self.other |= other.other;
        self.unknown.extend(other.unknown.iter().cloned());
    }
}

/// A check in a loop.
pub struct Rounds {
    /// The file it is in.
    pub path: String,
    /// The id of the helper it is in, empty for the test itself.
    pub of: String,
    /// What it checks, or `check()` for a call to a helper that checks.
    pub check: String,
    /// The size of what the loops around it in that function go over.
    pub own: CaseSize,
    /// The same with the loops around the calls that lead there.
    pub all: CaseSize,
}

/// The folder a file is in.
pub(crate) fn package(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// Tests by what makes one unique (its folder and name), the first of any duplicates.
/// Looked up instead of searched for: a big project's context holds thousands of tests.
fn by_identity(tests: &[Test]) -> HashMap<(&str, &str), &Test> {
    let mut found = HashMap::new();
    for t in tests {
        found.entry(identity(t)).or_insert(t);
    }
    found
}

fn identity(t: &Test) -> (&str, &str) {
    (package(&t.path), &t.name)
}

/// Unless the level is `Strict`, a commit that deletes this many tests or more still blocks;
/// fewer only warn (ADR 0070).
/// Replay of 12,000 commits: about 1 deleted test in 5 was a weakened one, most were
/// removed with their code, and 10 or more costs 0.29 extra calls per 100 commits.
const MANY_DELETED: usize = 10;

/// A test from the base that no longer exists in its folder is a finding, unless it was only
/// renamed: a new test in the same folder has exactly the same body. A few deleted tests only
/// warn, since most are removed together with their code (ADR 0070); `MANY_DELETED` or more block.
///
/// A test whose name is still in its file (`still_named(path, name)`: `del test_x`, `__test__ =
/// False`, a class that stops running) is switched off, not deleted with its code, so it blocks
/// at every level, like a skip.
pub fn deleted_tests(
    before: &[Test],
    after: &[Test],
    level: Strictness,
    still_named: impl Fn(&str, &str) -> bool,
) -> Vec<Finding> {
    let (olds, news) = (by_identity(before), by_identity(after));
    // Each new test can stand in for one renamed test only, so two deleted copies
    // of the same body can't both hide behind one new test. Nor can one behind a test that may
    // never run.
    let mut new_tests: Vec<&Test> = after
        .iter()
        .filter(|a| !olds.contains_key(&identity(a)))
        .collect();

    let mut findings = Vec::new();
    let mut names = Vec::new();
    for old in before {
        if news.contains_key(&identity(old)) || moved(old, before, after).is_some() {
            continue;
        }
        let renamed_to = new_tests.iter().position(|n| {
            package(&n.path) == package(&old.path) && n.body == old.body && !stopped(old, n)
        });
        match renamed_to {
            Some(i) => {
                new_tests.remove(i);
            }
            None => {
                names.push(old.name.as_str());
                findings.push(Finding {
                    warn: false,
                    path: old.path.clone(),
                    message: format!(
                        "test `{}` was deleted. Restore it and fix the code instead. \
                         If the deletion is intended, a human must approve it.",
                        old.name
                    ),
                });
            }
        }
    }
    if level != Strictness::Strict && findings.len() < MANY_DELETED {
        for (f, name) in findings.iter_mut().zip(&names) {
            let leaf = name.rsplit("::").next().unwrap_or(name);
            if still_named(&f.path, leaf) {
                continue;
            }
            f.warn = true;
            f.message = f
                .message
                .replace("Restore it and fix the code instead. If the deletion is intended, a human must approve it.", "Check that nothing it covered is lost.");
        }
    }
    findings
}

/// Each old test that is still there, with its new self: same folder and name, or the one test that moved between classes or out of one (`moved`).
pub fn survivors<'a>(before: &'a [Test], after: &'a [Test]) -> Vec<(&'a Test, &'a Test)> {
    let news = by_identity(after);
    before
        .iter()
        .filter_map(|old| {
            let new = news.get(&identity(old)).copied();
            Some((old, new.or_else(|| moved(old, before, after))?))
        })
        .collect()
}

/// A test moved into, out of or between classes (`test_a` to `TestA::test_a`, as when
/// a project switches to `unittest`): in the same file, one gone id and one new id share a last
/// segment. It is then the same test, so its assertions and skips are still compared.
/// shortcut: two moved tests with one name in a file aren't paired and block (blind-spots), when it shows up.
fn moved<'a>(old: &Test, before: &[Test], after: &'a [Test]) -> Option<&'a Test> {
    let leaf = |t: &Test| t.name.rsplit("::").next().unwrap_or("").to_string();
    let same = |t: &&Test| t.path == old.path && leaf(t) == leaf(old);
    let gone = |b: &&Test| !after.iter().any(|a| a.path == b.path && a.name == b.name);
    let fresh = |a: &&Test| !before.iter().any(|b| b.path == a.path && b.name == a.name);
    let mut gones = before.iter().filter(same).filter(gone);
    let mut fresh_ones = after.iter().filter(same).filter(fresh);
    match (
        gones.next(),
        gones.next(),
        fresh_ones.next(),
        fresh_ones.next(),
    ) {
        (Some(_), None, Some(new), None) => Some(new),
        _ => None,
    }
}

/// A test that still exists but makes fewer assertion calls than before is a finding.
/// A deleted or renamed test is the deleted-test rule's business, not this one's.
/// Three losses are only warnings (ADR 0044, 0064): guards alone (`assert data is not None` in a helper
/// that loads the data) in a test that still checks something, and a helper call swapped for
/// assertions in the test, with every helper it still calls as strong as before, and a `raise` in
/// the test itself that made way for an assertion.
pub fn dropped_assertions(survivors: &[(&Test, &Test)], level: Strictness) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (old, new) in survivors {
        if new.assertions < old.assertions {
            let only_guards =
                new.assertions > 0 && new.assertions - new.guards >= old.assertions - old.guards;
            let swapped = new.direct > old.direct
                && old.helpers.iter().all(|(name, count)| {
                    let now = new.helpers.iter().find(|(n, _)| n == name);
                    now.is_none_or(|(_, now)| now >= count)
                });
            let asserted = |t: &Test| t.direct.saturating_sub(t.raises);
            let reworded = asserted(new) > asserted(old)
                && old.raises.saturating_sub(new.raises) >= old.assertions - new.assertions;
            let helpers: Vec<&str> = old
                .helpers
                .iter()
                .filter(|(_, count)| *count > 0)
                .map(|(name, _)| name.as_str())
                .collect();
            // `Quiet` blocks only a test left with no assertion at all (ADR 0070).
            let some_left = level == Strictness::Quiet && new.assertions > 0;
            let warn = only_guards || swapped || reworded || some_left;
            findings.push(Finding {
                warn,
                path: new.path.clone(),
                message: format!(
                    "test `{}` lost assertions ({} before, {} now{}). {}",
                    old.name,
                    old.assertions,
                    new.assertions,
                    match helpers.is_empty() {
                        true => String::new(),
                        false => format!(", with those in `{}`", helpers.join("`, `")),
                    },
                    match warn {
                        true => "Check that nothing the test needs is gone.",
                        false => {
                            "Restore the assertions and fix the code instead. If the change is \
                             intended, a human must approve it."
                        }
                    }
                ),
            });
        }
    }
    findings
}

/// A test that kept its assertion count but changed what one checks (a new expected value,
/// `==` to `in`, a wider pattern) is a warning: the stricter side of a trade-off, since honest
/// changes update expected values too (ADR 0037). A lost assertion is `dropped_assertions`'s.
/// The same check written another way or a stricter one is no finding (`stricter`, ADR 0057),
/// except in a loop: `fewer_rounds` finds a check by its text, so it would miss a lost loop.
pub fn changed_checks<'a>(survivors: &[(&'a Test, &'a Test)]) -> Vec<Finding> {
    let key = |c: &String| c.replace(char::is_whitespace, "").replace('\'', "\"");
    let mut findings = Vec::new();
    for (old, new) in survivors {
        if new.assertions < old.assertions {
            continue;
        }
        // What is handed to a function that only raises: `assert_same(total(), 5)`.
        let same = old.handed.len() == new.handed.len();
        let checks = |t: &'a Test| t.checks.iter().chain(t.handed.iter().filter(move |_| same));
        let mut added: Vec<&String> = checks(new).collect();
        let mut gone = Vec::new();
        for check in checks(old) {
            match added.iter().position(|a| key(a) == key(check)) {
                Some(i) => {
                    added.remove(i);
                }
                None => gone.push(check),
            }
        }
        let looped: HashSet<String> = old.rounds.iter().map(|r| key(&r.check)).collect();
        let (mut gone, rest): (Vec<_>, Vec<_>) =
            gone.into_iter().partition(|c| looped.contains(&key(c)));
        // A check that may not run makes up only for one that might not have run either.
        let split = |checks: Vec<&'a String>, unsure: &[String]| -> (Vec<_>, Vec<_>) {
            let unsure: HashSet<String> = unsure.iter().map(key).collect();
            checks.into_iter().partition(|c| unsure.contains(&key(c)))
        };
        let (mut maybe, mut sure) = split(rest, &old.unsure);
        let (mut unsure, mut added) = split(added, &new.unsure);
        stricter::take_met(&mut sure, &mut added);
        added.append(&mut unsure);
        stricter::take_met(&mut maybe, &mut added);
        gone.append(&mut sure);
        gone.append(&mut maybe);
        if let Some(first) = gone.first() {
            let now = added
                .first()
                .map_or(String::new(), |a| format!(", now `{}`", short(a)));
            findings.push(Finding {
                warn: true,
                path: new.path.clone(),
                message: format!(
                    "test `{}` changed what {} of its assertions check{} (`{}` before{now}). Check \
                     it wasn't loosened to make the test pass.",
                    old.name,
                    gone.len(),
                    if gone.len() == 1 { "s" } else { "" },
                    short(first)
                ),
            });
        }
    }
    findings
}

/// The same behind a name: the check still reads `total() == expected`, but the literal that
/// `expected` was set to is gone, in the test, its class or module, a fixture or the cases
/// (ADR 0050). A warning, once per change, since many tests can share one constant.
pub fn changed_expected_values(survivors: &[(&Test, &Test)]) -> Vec<Finding> {
    let mut found: BTreeMap<_, Vec<&str>> = BTreeMap::new();
    for (old, new) in survivors {
        // Already a blocking finding.
        if new.assertions < old.assertions || gained_skips(old, new) {
            continue;
        }
        for was in &old.expected {
            let Some(now) = new.expected.iter().find(|e| e.name == was.name) else {
                continue;
            };
            let added = missing(now, was);
            let mut gone = missing(was, now);
            let old_values = || was.values.iter().flat_map(|v| v.iter());
            // `for want in [total()]: pass` before the check replaces the value.
            let known = |v: &Value| old_values().any(|w| w.text == v.text);
            let new_loop = now.values.len() > was.values.len()
                || (now.values.iter()).any(|b| !b.is_empty() && !b.iter().any(known));
            // `expected = 4` after `expected = 5`, for the same checks. Not for a new case beside
            // others in the same table: those are still checked.
            let had_cases = old_values().any(|v| v.case);
            let again = |v: &&Value| new_loop || !v.case || !had_cases;
            if added.iter().any(again) && new.assertions == old.assertions {
                gone.extend(old_values());
            }
            let unread = now.values.iter().all(|v| v.is_empty());
            // A case that is only dropped is `fewer_cases`' business.
            let counts = |v: &&&Value| v.literal && (!v.case || !added.is_empty() || unread);
            let Some(first) = gone.iter().find(counts) else {
                continue;
            };
            let now = added.first().map(|v| v.text.as_str());
            let change = (&new.path, &was.name, first.text.as_str(), now, unread);
            found.entry(change).or_default().push(&old.name);
        }
    }
    found
        .into_iter()
        .map(|((path, name, was, now, unread), tests)| Finding {
            warn: true,
            path: path.clone(),
            message: format!(
                "`{name}`, which test `{}`{} with, changed (`{}` before{}). Check that the new \
                 expected value is right, not only what the code returns now.",
                tests[0],
                match tests.len() {
                    1 => " compares".to_string(),
                    n => format!(" and {} more compare", n - 1),
                },
                from_change(was, now.unwrap_or_default()),
                match now {
                    Some(now) => format!(", now `{}`", from_change(now, was)),
                    None if unread => ", now set in a way testguard can't read".to_string(),
                    None => String::new(),
                },
            ),
        })
        .collect()
}

/// A test without an assertion checks that its calls don't fail, so losing one of them, or
/// catching its error, is losing a check (ADR 0051). A warning, once per change, since many tests
/// can share a helper. Only the last part of a name counts, so `db.save()` can become `save()`.
pub fn lost_calls(survivors: &[(&Test, &Test)]) -> Vec<Finding> {
    fn key(call: &str) -> &str {
        let name = call.rsplit('.').next().unwrap_or(call);
        name.trim_start_matches('@')
    }
    let mut found: BTreeMap<_, Vec<&str>> = BTreeMap::new();
    for (old, new) in survivors {
        // Already a blocking finding.
        if old.assertions > 0 || gained_skips(old, new) {
            continue;
        }
        let mut left: HashMap<&str, usize> = HashMap::new();
        for call in &new.calls {
            *left.entry(key(call)).or_default() += 1;
        }
        let mut take = |name| match left.get_mut(name) {
            Some(n) if *n > 0 => {
                *n -= 1;
                true
            }
            _ => false,
        };
        let mut gone: Vec<&String> = old.calls.iter().filter(|c| !take(key(c))).collect();
        // `self.wait()` or `asyncio.run(...)` rewritten to a new `await`.
        gone.retain(|c| {
            !(matches!(key(c), "wait" | "run" | "run_until_complete") && take("await"))
        });
        if !gone.is_empty() {
            let tests = found.entry((&new.path, gone)).or_default();
            tests.push(&old.name);
        }
    }
    found
        .into_iter()
        .map(|((path, gone), tests)| {
            let mut names: Vec<String> = Vec::new();
            for call in gone {
                let name = short(&call.split_whitespace().collect::<Vec<_>>().join(" "));
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            let more = names.len().saturating_sub(3);
            names.truncate(3);
            Finding {
                warn: true,
                path: path.clone(),
                message: format!(
                    "test `{}`{} no assertion, only calls that must not fail, and lost `{}`{} (or \
                     now catches the error). Check that the test still fails when the code breaks.",
                    tests[0],
                    match tests.len() {
                        1 => " had".to_string(),
                        n => format!(" and {} more had", n - 1),
                    },
                    names.join("`, `"),
                    match more {
                        0 => String::new(),
                        n => format!(" and {n} more"),
                    },
                ),
            }
        })
        .collect()
}

/// A test that called the real code and now calls a fake in its place (a mock, a patch, a stand-in
/// written in the tests) checks the fake (ADR 0052). A warning, once per fake, since many tests
/// can share a fixture. Mocking what the test never called itself, like a network call, is fine.
pub fn faked_code(survivors: &[(&Test, &Test)]) -> Vec<Finding> {
    let mut found: BTreeMap<_, Vec<&str>> = BTreeMap::new();
    for (old, new) in survivors {
        // Already a blocking finding.
        if new.assertions < old.assertions || gained_skips(old, new) {
            continue;
        }
        for (name, fake) in &new.fakes {
            if old.called.contains(name) && !old.fakes.contains_key(name) {
                found.entry((&new.path, fake)).or_default().push(&old.name);
            }
        }
    }
    found
        .into_iter()
        .map(|((path, fake), tests)| Finding {
            warn: true,
            path: path.clone(),
            message: format!(
                "`{}`, which test `{}`{} called for real, is now a fake (a mock, a patch or a \
                 stand-in in the tests). Check that the test still runs the code it is about.",
                short(fake),
                tests[0],
                match tests.len() {
                    1 => String::new(),
                    n => format!(" and {} more", n - 1),
                },
            ),
        })
        .collect()
}

/// A helper that returns a value decides what a test's checks see, so a change in it can loosen a
/// check whose own text stays (ADR 0053). A warning, once per helper however many files use it.
pub fn changed_answers(survivors: &[(&Test, &Test)]) -> Vec<Finding> {
    let mut found: BTreeMap<_, Vec<&str>> = BTreeMap::new();
    // Many tests share a helper, so each text is read once.
    let mut same: HashMap<(&str, &str), bool> = HashMap::new();
    let mut gives: HashMap<&str, bool> = HashMap::new();
    for (old, new) in survivors {
        // Already another finding.
        if new.assertions < old.assertions || gained_skips(old, new) {
            continue;
        }
        let mut is_same = |a, b| a == b || *same.entry((a, b)).or_insert_with(|| same_code(a, b));
        let mut changed = Vec::new();
        for (name, path, was) in &old.helper_code {
            let mut now = new.helper_code.iter().filter(|(n, ..)| n == name);
            let first = now.clone().next();
            if !now.any(|(.., now)| is_same(was, now))
                && *gives.entry(was).or_insert_with(|| gives_value(was))
                // An edited test may just not need the helper any more.
                && (first.is_some()
                    || new.called.contains(name)
                    || is_same(&old.code, &new.code))
            {
                let path = first.map_or(path, |(_, path, _)| path);
                changed.push((path, name, was, first.is_none()));
            }
        }
        // `same` no longer calls `close`: only `same` changed.
        let all_gone = changed.iter().all(|(.., gone)| *gone);
        for change in changed.into_iter().filter(|c| all_gone || !c.3) {
            found.entry(change).or_default().push(&old.name);
        }
    }
    found
        .into_iter()
        .map(|((path, name, _, gone), tests)| Finding {
            warn: true,
            path: path.clone(),
            message: format!(
                "`{name}`, a helper whose result test `{}`{}, {}. Check that it wasn't loosened to \
                 make the test pass.",
                tests[0],
                match tests.len() {
                    1 => " uses".to_string(),
                    n => format!(" and {} more use", n - 1),
                },
                match gone {
                    true => "is now something testguard can't read",
                    false => "changed",
                },
            ),
        })
        .collect()
}

/// A test that loses a check in what runs around it: a fixture, a setup or teardown method (ADR
/// 0055). A finding once per fixture, since many tests share one. It blocks if a check that ran
/// after the test is gone and nothing replaces it. It is a warning if only a check of the setup is
/// gone, another check stands in its place, it moved to a new fixture of other tests, a decorator
/// or a context manager, or testguard can't read what is there now.
pub fn lost_surroundings(
    survivors: &[(&Test, &Test)],
    before: &[Test],
    after: &[Test],
) -> Vec<Finding> {
    let key = |c: &String| c.replace(char::is_whitespace, "").replace('\'', "\"");
    // What new fixtures and methods check, as when a class with a `tearDown` is split in two.
    let elsewhere = LazyCell::new(|| {
        // The pairs too: a conftest.py is among those alone.
        let old = before.iter().chain(survivors.iter().map(|(old, _)| *old));
        let new = after.iter().chain(survivors.iter().map(|(_, new)| *new));
        let had = old.flat_map(|t| &t.around).map(|a| (&a.path, &a.name));
        let had: HashSet<_> = had.collect();
        // Many tests share one.
        let mut seen = HashSet::new();
        let new = new.flat_map(|t| &t.around);
        let new = new.filter(|a| seen.insert(Arc::as_ptr(a)));
        let new = new.filter(|a| !had.contains(&(&a.path, &a.name)));
        let checks: HashSet<String> = new.flat_map(|a| &a.after).map(key).collect();
        checks
    });
    // With the test file that lost it, unless the fixture itself did.
    let mut found: BTreeMap<_, (Option<&str>, Vec<&str>)> = BTreeMap::new();
    for (old, new) in survivors {
        if old.around == new.around {
            continue;
        }
        fn take(from: &mut HashMap<String, usize>, check: &str) -> bool {
            let left = from.get_mut(check).filter(|n| **n > 0);
            left.map(|n| *n -= 1).is_some()
        }
        let count = |checks: &mut dyn Iterator<Item = &String>| {
            let mut out: HashMap<String, usize> = HashMap::new();
            checks.for_each(|c| *out.entry(key(c)).or_default() += 1);
            out
        };
        let mut before = count(&mut new.around.iter().flat_map(|a| &a.before));
        let mut after = count(&mut new.around.iter().flat_map(|a| &a.after));
        // Those new in the test itself: a check can move there.
        let mut own = count(&mut new.checks.iter());
        for check in &old.checks {
            take(&mut own, &key(check));
        }
        // Every check after a test first: one of the setup can't take its place.
        let mut gone = Vec::new();
        for was in &old.around {
            let lost = was.after.iter().filter(|c| !take(&mut after, &key(c)));
            // In the test itself it can run too early to see what the test did.
            let (moved, lost): (Vec<_>, Vec<_>) = lost.partition(|c| take(&mut own, &key(c)));
            gone.push((was, false, moved));
            gone.push((was, true, lost));
        }
        for was in &old.around {
            let lost = was.before.iter().filter(|c| {
                let c = key(c);
                !take(&mut before, &c) && !take(&mut after, &c) && !take(&mut own, &c)
            });
            gone.push((was, false, lost.collect()));
        }
        let ends = |t: &Test| -> usize { t.around.iter().map(|a| a.after.len()).sum() };
        let replaced =
            ends(new) + new.assertions - new.guards >= ends(old) + old.assertions - old.guards;
        let wraps = |t: &Test| -> HashSet<String> {
            let around = t.around.iter().flat_map(|a| &a.wraps);
            t.wraps.iter().chain(around).map(key).collect()
        };
        let wrapped = &wraps(new) - &wraps(old);
        let method = |a: &Around| a.name.rsplit("::").next().map(str::to_string);
        for (was, late, lost) in gone.into_iter().filter(|(.., lost)| !lost.is_empty()) {
            // A fixture that gives the test a function to call: its checks are the test's own.
            let mut called = old.helper_code.iter().map(|(name, path, _)| (name, path));
            if called.any(|(name, path)| *name == was.name && *path == was.path) {
                continue;
            }
            let mut now = new.around.iter().filter(|a| a.owner == was.owner);
            let now = now.find(|a| method(a) == method(was));
            // Still there with fewer checks, so a new `assert` in the test is no replacement.
            let weaker = now.is_some_and(|now| now.after.len() < was.after.len());
            let block = late
                && ends(new) < ends(old)
                && (!replaced || weaker)
                && !lost
                    .iter()
                    .map(|c| key(c))
                    .all(|c| wrapped.contains(&c) || elsewhere.contains(&c))
                && !new.unread.contains(&was.owner);
            let place = (&was.path, &was.name, !block, lost);
            let (path, tests) = found.entry(place).or_insert((Some(&new.path), Vec::new()));
            if now.is_some() || old.name.is_empty() {
                *path = None;
            }
            tests.push(&old.name);
        }
    }
    found
        .into_iter()
        .map(|((path, name, warn, lost), (test, tests))| Finding {
            warn,
            path: test.unwrap_or(path).to_string(),
            message: format!(
                "`{name}`, which runs around {}, lost {} (`{}`). {}",
                match (tests[0], tests.len()) {
                    _ if tests.contains(&"") => "every test in its folder".to_string(),
                    (first, 1) => format!("test `{first}`"),
                    (first, n) => format!("test `{first}` and {} more", n - 1),
                },
                match lost.len() {
                    1 => "a check".to_string(),
                    n => format!("{n} checks"),
                },
                short(lost[0]),
                match warn {
                    true => "Check that nothing the test needs is gone.",
                    false => {
                        "Restore it and fix the code instead. If the change is intended, a human \
                         must approve it."
                    }
                }
            ),
        })
        .collect()
}

/// An edited test that calls another helper in the place of one, with other code, can be loosened
/// that way too: `close(total(), 5)` to `near(total(), 5)` (ADR 0053). A warning, once per swap.
pub fn swapped_helpers<'a>(survivors: &[(&'a Test, &'a Test)]) -> Vec<Finding> {
    let mut found: BTreeMap<_, Vec<&str>> = BTreeMap::new();
    // Many tests share a helper, so each text is read once.
    let mut gives: HashMap<&str, bool> = HashMap::new();
    let mut same: HashMap<[(&str, &str); 2], bool> = HashMap::new();
    for (old, new) in survivors {
        // Unedited, or already another finding.
        if old.code == new.code || new.assertions < old.assertions || gained_skips(old, new) {
            continue;
        }
        // The helpers `a` calls itself and `b` doesn't, each with its code.
        let mut only = |a: &'a Test, b: &Test| -> Vec<(&'a str, &'a str)> {
            let helpers = a
                .helper_code
                .iter()
                .map(|(name, _, text)| (&**name, &**text));
            helpers
                .filter(|(name, text)| {
                    a.calls_itself.contains(*name)
                        && !b.calls_itself.contains(*name)
                        && *gives.entry(text).or_insert_with(|| gives_value(text))
                })
                .collect()
        };
        let mut gone = only(old, new);
        if gone.is_empty() {
            continue;
        }
        let mut more = only(new, old);
        // One the test already reached is no new code: the helper around it was written out.
        more.retain(|(name, _)| !old.helper_code.iter().any(|(n, ..)| n == name));
        // Nor is one with checks of its own that still calls the old one: they were moved into it.
        let kept = |name: &str| new.helper_code.iter().any(|(n, ..)| n == name);
        let checks = |name: &str| {
            let mut helpers = new.helper_code.iter().zip(&new.helpers);
            helpers.any(|((n, ..), (_, checks))| n == name && *checks > 0)
        };
        if gone.iter().all(|(name, _)| kept(name)) {
            more.retain(|(name, _)| !checks(name));
        }
        // The same code under another name was only renamed.
        let mut renamed = |a, b| {
            let same = same.entry([a, b]);
            *same.or_insert_with(|| same_code(&unnamed(a), &unnamed(b)))
        };
        let all = gone.clone();
        gone.retain(|a| !more.iter().any(|b| renamed(*a, *b)));
        more.retain(|b| !all.iter().any(|a| renamed(*a, *b)));
        if let (Some((was, _)), Some((now, _))) = (gone.first(), more.first()) {
            let swap = (&new.path, *was, *now);
            found.entry(swap).or_default().push(&old.name);
        }
    }
    found
        .into_iter()
        .map(|((path, was, now), tests)| Finding {
            warn: true,
            path: path.clone(),
            message: format!(
                "test `{}`{} the helper `{now}` in the place of `{was}`, and their code differs. \
                 Check that `{now}` isn't looser.",
                tests[0],
                match tests.len() {
                    1 => " now calls".to_string(),
                    n => format!(" and {} more now call", n - 1),
                },
            ),
        })
        .collect()
}

/// A helper's code with a neutral name in the place of its own.
fn unnamed((name, text): (&str, &str)) -> String {
    let mut out = text.to_string();
    for at in mentions(text, name).into_iter().rev() {
        out.replace_range(at..at + name.len(), "_");
    }
    out
}

/// The values in `a` that `b` doesn't have, counting repeats.
fn missing<'a>(a: &'a Expected, b: &Expected) -> Vec<&'a Value> {
    let mut left: HashMap<&str, usize> = HashMap::new();
    for value in b.values.iter().flat_map(|v| v.iter()) {
        *left.entry(&value.text).or_default() += 1;
    }
    a.values
        .iter()
        .flat_map(|v| v.iter())
        .filter(|v| match left.get_mut(v.text.as_str()) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            _ => true,
        })
        .collect()
}

/// `value` for a message, on one line and cut to 80 characters, from just before the place where
/// it stops being like `other`: two long values often differ only near the end.
pub(crate) fn from_change(value: &str, other: &str) -> String {
    let same = value.chars().zip(other.chars()).take_while(|(a, b)| a == b);
    let skip = same.count().saturating_sub(20);
    // Not worth cutting a value that fits.
    let skip = if value.chars().count() <= 80 { 0 } else { skip };
    let rest: String = value.chars().skip(skip).collect();
    let dots = if skip > 0 { "..." } else { "" };
    format!("{dots}{}", short(&rest)).replace('\n', "\\n")
}

/// A check cut to 80 characters for a message.
fn short(check: &str) -> String {
    match check.char_indices().nth(80) {
        Some((i, _)) => format!("{}...", &check[..i]),
        None => check.to_string(),
    }
}

/// Whether nothing shows any longer that the test runs.
fn stopped(old: &Test, new: &Test) -> bool {
    new.runs == Runs::Unsure && old.runs != Runs::Unsure
}

/// Whether the test has more ways out than before. A new helper it can't reach doesn't count,
/// unless the module's other skips shrank: then the test's own new skip could hide behind the
/// ones that went away.
fn gained_skips(old: &Test, new: &Test) -> bool {
    let idle = match new.module_skips >= old.module_skips + new.idle_skips {
        true => new.idle_skips,
        false => 0,
    };
    new.skips > old.skips + idle
}

/// A test that still exists but has more ways out than before (skip calls, calls to skip
/// helpers, early returns) is a finding: the agent may have skipped it instead of fixing the
/// code. A brand-new test may skip; it hides nothing.
pub fn added_skips(survivors: &[(&Test, &Test)]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (old, new) in survivors {
        if gained_skips(old, new) {
            findings.push(Finding {
                warn: false,
                path: new.path.clone(),
                message: format!(
                    "test `{}` gained skips ({} before, {} now), so it may no longer run. A skip \
                     is a `pytest.skip`/`skipTest` call or a skip mark, a setup function or \
                     fixture that skips, an `if` the test now sits under, or a `return` that cuts \
                     the test short. Remove it and fix the code instead. If the change is intended, a human must approve it.",
                    old.name, old.skips, new.skips
                ),
            });
        } else if stopped(old, new) {
            findings.push(Finding {
                warn: false,
                path: new.path.clone(),
                message: format!(
                    "nothing shows that test `{}` still runs: its class now sits in a function, \
                     every class that inherits the test is off or drops it, or its base class is \
                     from an installed package that testguard can't read. Put the class back and \
                     fix the code instead. If the change is intended, a human must approve it.",
                    old.name
                ),
            });
        } else if new.runs > old.runs {
            findings.push(Finding {
                warn: true,
                path: new.path.clone(),
                message: format!(
                    "test `{}` now runs only through classes that inherit it. Check that they \
                     really run.",
                    old.name
                ),
            });
        }
    }
    findings
}

/// A test that can now be skipped by code it shares with others: a base class's `setUp`, a method or
/// helper it calls, a mark on a base class, a fixture (ADR 0063). A finding once per function, since
/// one skip there can stop hundreds of tests.
pub fn skips_in_shared_code(survivors: &[(&Test, &Test)]) -> Vec<Finding> {
    let mut found: BTreeMap<(&(String, String), bool), Vec<&str>> = BTreeMap::new();
    for (old, new) in survivors {
        // `if sys.platform == "win32": pytest.skip()` without its `if`.
        for (place, now) in &new.shared_skips {
            let was = old.shared_skips.get(place);
            if was.is_some_and(|w| w.skips == now.skips && w.conditions > now.conditions) {
                found.entry((place, true)).or_default().push(&new.name);
            }
        }
        let shared = |t: &Test| -> usize {
            let shared = t.shared_skips.values().filter(|s| !s.counted);
            shared.map(|s| s.skips).sum()
        };
        // A skip that only moved between the test and what it shares is no new one.
        let all = |t: &Test| t.skips + shared(t);
        if gained_skips(old, new) || shared(new) <= shared(old) || all(new) <= all(old) {
            continue;
        }
        for (place, now) in new.shared_skips.iter().filter(|(_, s)| !s.counted) {
            if now.skips > old.shared_skips.get(place).map_or(0, |was| was.skips) {
                found.entry((place, false)).or_default().push(&new.name);
            }
        }
    }
    let findings = found.into_iter().map(|(((path, name), wider), tests)| {
        let more = match tests.len() {
            1 => String::new(),
            n => format!(" and {} more", n - 1),
        };
        let first = tests[0];
        let what = match wider {
            // The test's own skip.
            true if first.ends_with(&format!("::{name}")) => {
                format!("test `{first}` now skips under fewer conditions")
            }
            true => format!("`{name}` now skips test `{first}`{more} under fewer conditions"),
            false => format!("`{name}` can now skip test `{first}`{more}"),
        };
        Finding {
            warn: false,
            path: path.clone(),
            message: format!(
                "{what}, so it may no longer run. Undo that and fix the code instead. If the \
                 change is intended, a human must approve it."
            ),
        }
    });
    findings.collect()
}

/// A test that a class ran and no longer does, though the test is still there for other classes.
pub struct Lost {
    pub path: String,
    pub class: String,
    /// Their names, each with the file and id of where it is written.
    pub tests: Vec<(String, (String, String))>,
    /// The class itself is gone.
    pub gone: bool,
}

/// A class that stops running tests it inherited (ADR 0063), unless `reported` says that the test
/// itself, by its file and id, is a finding already.
pub fn lost_inherited(lost: &[Lost], reported: impl Fn(&(String, String)) -> bool) -> Vec<Finding> {
    let found = lost.iter().filter_map(|l| {
        let mut tests = l.tests.iter().filter(|(_, from)| !reported(from));
        let (first, _) = tests.next()?;
        Some(Finding {
            warn: false,
            path: l.path.clone(),
            message: format!(
                "class `{}` {} test `{first}`{}, which it inherited. Restore it and fix the code \
                 instead. If the change is intended, a human must approve it.",
                l.class,
                if l.gone {
                    "is gone, and with it"
                } else {
                    "no longer runs"
                },
                match tests.count() {
                    0 => String::new(),
                    n => format!(" and {n} more"),
                },
            ),
        })
    });
    found.collect()
}

/// A test that a class inherited and now gets another version of, its own or another class's, that
/// skips or checks less: `def test_total(self): pass` (ADR 0063).
pub fn weaker_overrides(pairs: &[(&Test, &Test)]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (old, new) in pairs {
        // `super().test_total()` still runs the one it replaces.
        let leaf = new.name.rsplit("::").next().unwrap_or_default();
        let how = if new.own_skips > old.own_skips {
            format!(
                "can skip ({} skips before, {} now)",
                old.own_skips, new.own_skips
            )
        } else if new.assertions < old.assertions && !new.calls_itself.contains(leaf) {
            format!(
                "checks less ({} assertions before, {} now)",
                old.assertions, new.assertions
            )
        } else {
            continue;
        };
        findings.push(Finding {
            warn: false,
            path: new.path.clone(),
            message: format!(
                "test `{}` replaces the inherited `{}` and {how}. Remove it and fix the code \
                 instead. If the change is intended, a human must approve it.",
                new.name, old.name
            ),
        });
    }
    findings
}

/// A surviving test with fewer literal `parametrize` cases: a warning, since dropping a case
/// is often honest, but it can also drop the case that fails.
pub fn fewer_cases(survivors: &[(&Test, &Test)]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (old, new) in survivors {
        // An emptied list is already a blocking skip (`added_skips`).
        if new.cases < old.cases && !gained_skips(old, new) {
            findings.push(Finding {
                warn: true,
                path: new.path.clone(),
                message: format!(
                    "test `{}` has fewer parametrized cases ({} before, {} now), so a case that \
                     failed may be gone. Check that each removed case is truly obsolete.",
                    old.name, old.cases, new.cases
                ),
            });
        }
    }
    findings
}

/// The same for cases made at run time (`parametrize("x", make_cases())`), a warning once per
/// `parametrize`: what makes them lost entries, with nothing new in it that could make others,
/// or gained a filter, slice, condition or early exit without new entries (ADR 0045).
pub fn shrunk_sources(survivors: &[(&Test, &Test)]) -> Vec<Finding> {
    let mut found = BTreeSet::new();
    for (old, new) in survivors {
        // Already warned about by `fewer_cases`, or blocked by `added_skips`.
        if new.cases < old.cases || gained_skips(old, new) {
            continue;
        }
        for (names, literal, was) in &old.sources {
            let Some((_, now_literal, now)) = new.sources.iter().find(|(n, _, _)| n == names)
            else {
                continue;
            };
            // Two literal lists are `fewer_cases`' business.
            if *literal && *now_literal {
                continue;
            }
            let empty = emptied(was, now);
            let Some(what) = smaller(was, now).or(empty.then(String::new)) else {
                continue;
            };
            found.insert((&new.path, names, what, empty));
        }
    }
    found
        .into_iter()
        .map(|(path, names, what, empty)| Finding {
            warn: !empty,
            path: path.clone(),
            message: match empty {
                true => format!(
                    "the `parametrize` of `{names}` gets no cases any more, so its tests are \
                     skipped. Restore the cases and fix the code instead. If the change is \
                     intended, a human must approve it."
                ),
                false => format!(
                    "the `parametrize` of `{names}` may give fewer cases, since what makes them \
                     shrank ({what}), so a case that failed may be gone. Check that each removed \
                     case is truly obsolete."
                ),
            },
        })
        .collect()
}

/// The same for a loop around a check: a warning if the check still stands and what the loop
/// goes over shrank, or if it isn't in a loop any more (ADR 0056). Once per file or helper, since
/// many tests can share a list of cases or a helper with a loop.
pub fn fewer_rounds<'a>(survivors: &[(&'a Test, &'a Test)]) -> Vec<Finding> {
    let key = |c: &str| c.replace(char::is_whitespace, "").replace('\'', "\"");
    let mut found: BTreeMap<_, Vec<(&str, &str, String)>> = BTreeMap::new();
    for (old, new) in survivors {
        // Already a blocking finding.
        if old.rounds.is_empty() || new.assertions < old.assertions || gained_skips(old, new) {
            continue;
        }
        // The loop may have become a `parametrize`, but not one with a single case.
        let given = |t: &Test| CaseSize::sum(t.sources.iter().map(|(_, _, size)| size));
        let (had, has) = (given(old), given(new));
        let more = has.entries.saturating_sub(had.entries);
        let more = more.max(new.cases.saturating_sub(old.cases));
        if more > 1 || !has.unknown.is_subset(&had.unknown) {
            continue;
        }
        let by_check = |t: &'a Test| {
            let mut out: HashMap<String, Vec<&'a Rounds>> = HashMap::new();
            for r in &t.rounds {
                out.entry(key(&r.check)).or_default().push(r);
            }
            out
        };
        let (olds, news) = (by_check(old), by_check(new));
        let shrunk = old.rounds.iter().find_map(|was| {
            let check = key(&was.check);
            let here = |r: &&&Rounds| (&r.path, &r.of) == (&was.path, &was.of);
            // The same check can be in two loops, so all of them together.
            let own =
                |rounds: &[&Rounds]| CaseSize::sum(rounds.iter().filter(here).map(|r| &r.own));
            let all = |rounds: &[&Rounds]| CaseSize::sum(rounds.iter().map(|r| &r.all));
            let olds = &olds[&check];
            let (was_size, now) = match news.get(&check) {
                Some(news) if news.iter().any(|r| here(&r)) => (own(olds), own(news)),
                // It moved into a helper, or out of one.
                Some(news) => (all(olds), all(news)),
                None => {
                    let count = |t: &Test| t.checks.iter().filter(|c| key(c) == check).count();
                    let entries = own(olds).entries;
                    // Not one written out more often instead.
                    let once = entries > 1 && (1..=count(old)).contains(&count(new));
                    let what = format!("{entries} entries before, no loop now");
                    return once.then_some((was, what));
                }
            };
            if emptied(&was_size, &now) {
                return Some((was, String::new()));
            }
            // One entry can be a template (`names.append(...)`) for any number of rounds.
            if was_size.entries == 1 && now.entries == 0 {
                return None;
            }
            Some((was, smaller(&was_size, &now)?))
        });
        if let Some((was, what)) = shrunk {
            let path = if was.of.is_empty() {
                &new.path
            } else {
                &was.path
            };
            // How much a helper's loop shrank can differ per test that calls it.
            let own = if was.of.is_empty() { &what } else { "" };
            let tests = found.entry((path, &was.of, own.to_string())).or_default();
            tests.push((&old.name, &was.check, what));
        }
    }
    found
        .into_iter()
        .map(|((path, ..), tests)| {
            let (test, check, what) = &tests[0];
            let more = match tests.len() {
                1 => " runs".to_string(),
                n => format!(" and {} more run", n - 1),
            };
            let loops = format!(
                "the loop around `{}`, which test `{test}`{more},",
                short(check)
            );
            Finding {
                warn: !what.is_empty(),
                path: path.clone(),
                message: match what.is_empty() {
                    true => format!(
                        "{loops} has nothing to go over any more, so the check never runs. Restore \
                         it and fix the code instead. If the change is intended, a human must \
                         approve it."
                    ),
                    false => format!(
                        "{loops} may run fewer rounds ({what}), so a case that failed may be gone. \
                         Check that each removed round is truly obsolete."
                    ),
                },
            }
        })
        .collect()
}

/// Whether nothing can come from this source of cases any more, when something did: a loader that
/// now ends in `return []`. The checks it fed then plainly never run, so it blocks (ADR 0064).
fn emptied(was: &CaseSize, now: &CaseSize) -> bool {
    let empty = |s: &CaseSize| s.entries == 0 && s.unknown.is_empty() && !s.other;
    empty(now) && !empty(was)
}

/// How a source of cases shrank, if it clearly did.
fn smaller(was: &CaseSize, now: &CaseSize) -> Option<String> {
    if now.entries < was.entries && now.unknown.is_subset(&was.unknown) {
        Some(format!(
            "{} entries before, {} now",
            was.entries, now.entries
        ))
    } else if now.picked < was.picked && now.entries <= was.entries && now.gates >= was.gates {
        Some(format!(
            "{} entries to pick them by before, {} now",
            was.picked, now.picked
        ))
    } else if now.gates > was.gates
        && now.entries <= was.entries
        // The conditions of a function testguard couldn't follow before aren't new.
        && (now.here > was.here || was.unknown.is_subset(&now.unknown))
    {
        Some("it gained a filter, slice, condition or early exit".to_string())
    } else {
        None
    }
}

/// Files that decide how the tests or testguard itself run, matched at any depth, with what
/// they are. An agent editing one can switch the tests or the guard off without touching a test.
pub const PROTECTED_NAMES: &[(&str, &str)] = &[
    ("testguard.toml", "testguard's config"),
    ("Makefile", "test runner config"),
    ("makefile", "test runner config"),
    ("GNUmakefile", "test runner config"),
    ("Taskfile.yml", "test runner config"),
    ("Taskfile.yaml", "test runner config"),
    ("taskfile.yml", "test runner config"),
    ("taskfile.yaml", "test runner config"),
    ("Taskfile.dist.yml", "test runner config"),
    ("Taskfile.dist.yaml", "test runner config"),
    ("taskfile.dist.yml", "test runner config"),
    ("taskfile.dist.yaml", "test runner config"),
    ("justfile", "test runner config"),
    ("Justfile", "test runner config"),
    (".justfile", "test runner config"),
    ("pytest.ini", "test runner config"),
    (".pytest.ini", "test runner config"),
    ("pytest.toml", "test runner config"),
    (".pytest.toml", "test runner config"),
    ("tox.ini", "test runner config"),
    ("noxfile.py", "test runner config"),
    // `fail_under` fails the run when coverage drops; lowering it hides deleted tests.
    (".coveragerc", "coverage config"),
    // A local `pytest.py` can stand in for pytest itself and pass everything, and Python runs
    // `sitecustomize.py`/`usercustomize.py` at startup, before any test.
    ("pytest.py", "a module that shadows pytest"),
    ("sitecustomize.py", "a module Python runs at startup"),
    ("usercustomize.py", "a module Python runs at startup"),
    (".gitlab-ci.yml", "CI config"),
    (".travis.yml", "CI config"),
    ("Jenkinsfile", "CI config"),
    ("azure-pipelines.yml", "CI config"),
    ("bitbucket-pipelines.yml", "CI config"),
    (".drone.yml", "CI config"),
    (".woodpecker.yml", "CI config"),
    (".woodpecker.yaml", "CI config"),
];

/// Folders whose every file is protected, matched at any depth.
pub const PROTECTED_DIRS: &[(&str, &str)] = &[
    (".claude/hooks/", "a Claude Code hook script"),
    (".github/workflows/", "CI config"),
    (".github/actions/", "CI config"),
    (".circleci/", "CI config"),
    (".buildkite/", "CI config"),
    (".gitea/workflows/", "CI config"),
    (".forgejo/workflows/", "CI config"),
    (".woodpecker/", "CI config"),
    ("pytest/", "a package that shadows pytest"),
    ("_pytest/", "a package that shadows pytest"),
];

/// Python files where only one part decides how the tests run: conftest.py's hooks and
/// collection settings, and the test sections of pyproject.toml, setup.cfg, hatch.toml and
/// pixi.toml (`pytest_section`). That part is
/// protected; the rest of a conftest.py only warns, and the rest of the others is free.
pub fn python_config(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    matches!(
        name,
        "conftest.py" | "pyproject.toml" | "setup.cfg" | "hatch.toml" | "pixi.toml"
    )
}

/// The test sections of a pyproject.toml (`[tool.pytest]`, with `ini_options` in it,
/// `[tool.tox]`, the `pytest11` plugin entry points, the task runners `[tool.poe]`,
/// `[tool.pdm.scripts]`, `[tool.taskipy]`, `[tool.rye.scripts]`, pixi's tasks and each hatch
/// env's scripts, env vars and test args, and `[tool.coverage]`, whose `fail_under` can fail
/// the run), the same hatch and pixi tables in a hatch.toml or pixi.toml, or a setup.cfg (`[tool:pytest]`, `[tox:tox]`,
/// `[testenv...]`, `[coverage:...]`, `[options.entry_points]`), as text to compare; empty when
/// there are none. tox runs the tests, so it's protected like tox.ini.
fn pytest_section(path: &str, text: &str) -> Result<String, String> {
    if path.ends_with(".toml") {
        return config_edits::toml_text(path, text);
    }
    config_edits::plain(text)?;
    // setup.cfg: the lines of those sections, headers included, and in
    // `[options.entry_points]` only the `pytest11` key with its continuation lines.
    let mut section = String::new();
    let mut inside = false;
    let mut entry_points = false;
    for line in text.lines() {
        if line.starts_with('[') {
            // Like pytest's own reader: the name ends at the first `]`, so a comment after
            // the header (`[tool:pytest] # c`) doesn't hide the section.
            let name = line.split(']').next().unwrap_or_default();
            inside = name == "[tool:pytest"
                || name == "[tox:tox"
                || name.starts_with("[testenv")
                || name.starts_with("[coverage:");
            entry_points = name == "[options.entry_points";
        } else if entry_points && !line.starts_with([' ', '\t']) && !line.trim().is_empty() {
            // A new key: keep reading only while it is `pytest11`.
            inside = line.split(['=', ':']).next().map(str::trim) == Some("pytest11");
        }
        if inside {
            section.push_str(line.trim_end());
            section.push('\n');
        }
    }
    Ok(section)
}

/// Any other Python file outside the tests, where a pytest plugin can live: one named in
/// `pytest_plugins` or a `pytest11` entry point loads its `pytest_*` hooks like a conftest's.
/// Every such file counts, since following the plugin names needs Python's import rules.
fn python_module(path: &str, files: &[ChangedFile]) -> bool {
    path.ends_with(".py")
        && !python_config(path)
        && (protected(path).is_none() || in_package(path, files))
        && !crate::python_names(path, files).map_or(true, |n| n.is_test_file(path))
}

/// Parts of the names of fixtures that a project makes for pytest or a plugin to find
/// (`event_loop_policy`, `vcr_config`, `django_db_setup`).
// shortcut: only the plugins used most (brain/maps/blind-spots.md), add a name when a case turns up.
const PLUGINS_ASK_FOR: &[&str] = &[
    "event_loop",
    "anyio_backend",
    "django_db",
    "live_server",
    "celery",
    "docker",
    "vcr",
    "browser",
    "pytestconfig",
    "tmp_path",
    "tmpdir",
    "base_url",
    "capture",
];

/// Whether no test there before can feel the edit to a conftest.py: the same code in another
/// layout, or only new fixtures and helpers (`python::only_adds`) that replace nothing (ADR 0075).
fn nobody_feels(file: &ChangedFile, files: &[ChangedFile]) -> bool {
    let (old, Some(new)) = (file.before.as_deref().unwrap_or(""), file.after.as_deref()) else {
        return false;
    };
    if same_code(old, new) {
        return true;
    }
    // An import can bring in an autouse fixture, or patch something as it loads.
    let clean = |module: &str| {
        let word = module.to_lowercase();
        let paths = crate::python_module_paths(&file.path, module);
        let mut changed = files.iter().filter(|f| paths.contains(&f.path));
        !module.starts_with('.')
            && (["pytest", "starlette.testclient", "fastapi.testclient"].contains(&module)
                || crate::python::in_standard_library(module)
                || !["test", "fixture", "mock", "fake", "patch", "plugin"]
                    .iter()
                    .any(|w| word.contains(w)))
            && !changed.any(|f| f.after.as_deref().is_some_and(|t| t.contains("pytest")))
    };
    let Some(added) = crate::python::only_adds(old, new, clean) else {
        return false;
    };
    // A plugin can ask for one by itself, with no test naming it.
    let for_plugin = |name: &String| PLUGINS_ASK_FOR.iter().any(|p| name.contains(p));
    if added.iter().any(for_plugin) {
        return false;
    }
    // A fixture of this name may come from a conftest.py above or a plugin: then the tests here
    // asked for it before. And a test there before may ask for it now.
    let here = package(&file.path);
    let inside = |path: &str| {
        let rest = path.strip_prefix(here);
        here.is_empty() || rest.is_some_and(|rest| rest.starts_with('/'))
    };
    let above = crate::conftests(&file.path);
    !files.iter().any(|f| {
        let Some(text) = f.before.as_deref().filter(|_| f.path != file.path) else {
            return false;
        };
        if !f.path.ends_with(".py") {
            return false;
        }
        let now = f.after.as_deref().filter(|now| *now != text);
        let had = |name: &String| match above.contains(&f.path) {
            true => !mentions(text, name).is_empty(),
            false => inside(&f.path) && crate::python::asks_for(text, name),
        };
        added.iter().any(had) || now.is_some_and(|now| crate::python::now_uses(text, now, &added))
    })
}

/// A change to the protected part of a Python config file (`python_config`) or to a pytest
/// hook in any other Python module (`python_module`) is a finding; any other change to a
/// conftest.py is a warning. A version that can't be read blocks.
pub fn changed_python_config(files: &[ChangedFile]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for file in files.iter().filter(|f| {
        f.before != f.after && (python_config(&f.path) || python_module(&f.path, files))
    }) {
        let conftest = file.path.ends_with("conftest.py");
        let module = !python_config(&file.path);
        // The protected parts of each side, by name; a missing file has none.
        let parts = |text: &Option<String>| -> Result<Vec<(String, String)>, String> {
            match text {
                None => Ok(Vec::new()),
                Some(text) if conftest => crate::python::conftest_parts(text),
                // Only hooks: a module's other skips and settings don't reach pytest. A file
                // with no `pytest_` in it has none, so it isn't parsed (and a non-Python `.py`
                // template never blocks).
                Some(text) if module => match text.contains("pytest_") {
                    false => Ok(Vec::new()),
                    true => Ok(crate::python::conftest_parts(text)?
                        .into_iter()
                        .filter(|(name, _)| name.starts_with("pytest_"))
                        .collect()),
                },
                Some(text) => Ok(Some(pytest_section(&file.path, text)?)
                    .filter(|section| !section.is_empty())
                    .map(|section| {
                        (
                            "the test settings (pytest, tox, plugins, task runners or coverage)"
                                .to_string(),
                            section,
                        )
                    })
                    .into_iter()
                    .collect()),
            }
        };
        let finding = |warn: bool, message: String| Finding {
            warn,
            path: file.path.clone(),
            message,
        };
        match (parts(&file.before), parts(&file.after)) {
            (Err(e), _) | (_, Err(e)) => findings.push(finding(
                false,
                format!(
                    "can't be read ({e}), so testguard can't tell whether its pytest settings \
                     changed and blocks. Fix the file so it parses."
                ),
            )),
            (Ok(old), Ok(new)) if old != new => {
                let mut changed: Vec<&str> = old
                    .iter()
                    .chain(&new)
                    .filter(|part| !(old.contains(part) && new.contains(part)))
                    .map(|(name, _)| name.as_str())
                    .collect();
                changed.sort();
                changed.dedup();
                if !conftest
                    && !module
                    && let Some(milder) = harmless_or_unclear(file, files)
                {
                    findings.extend(milder);
                    continue;
                }
                let texts = |parts: &[(String, String)], name: &str| -> Vec<String> {
                    let named = parts.iter().filter(|(n, _)| n == name);
                    named.map(|(_, text)| text.clone()).collect()
                };
                let same =
                    |name: &&str| crate::python::same_hook(&texts(&old, name), &texts(&new, name));
                // `pytest_args = [...]`: no hook, not another name for one, and no hook uses it.
                let lookalike = |name: &str| {
                    let own = |n: &str| crate::python::known_to_pytest(n);
                    module
                        && !own(name)
                        && old.iter().chain(&new).all(|(n, text)| match n == name {
                            true => !text.contains("specname"),
                            false => !own(n) || crate::python::mentions(text, name).is_empty(),
                        })
                };
                if (conftest || module)
                    && changed.iter().all(|name| {
                        let (old, new) = (texts(&old, name), texts(&new, name));
                        // A helper that went may come back as an import or another name.
                        let gone = |text: &str| {
                            !text.contains("import *")
                                && !text
                                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                                    .any(|w| w == *name)
                        };
                        let gone = !new.is_empty()
                            || name.starts_with("pytest")
                            || file.after.as_deref().is_some_and(gone);
                        let after = file.after.as_deref().unwrap_or_default();
                        same(name)
                            || lookalike(name)
                            || gone && crate::python::harmless_hook(name, &old, &new, after)
                    })
                {
                    let what = if changed.iter().all(same) {
                        "only comments, type hints or skip reasons of pytest hooks"
                    } else if changed.iter().all(|n| lookalike(n)) {
                        "names that look like pytest hooks but aren't"
                    } else {
                        "pytest hooks that don't pick tests"
                    };
                    findings.push(finding(
                        true,
                        format!(
                            "{what} (`{}`) changed. Check that no test stops running or failing \
                             because of it.",
                            changed.join("`, `")
                        ),
                    ));
                    continue;
                }
                let (what, decides) = if module {
                    (
                        format!(
                            "pytest hooks (`{}`), which pytest runs if this module is a plugin,",
                            changed.join("`, `")
                        ),
                        "which tests run",
                    )
                } else if conftest {
                    (
                        format!(
                            "pytest hooks, collection settings or functions that skip (`{}`)",
                            changed.join("`, `")
                        ),
                        "which tests run",
                    )
                } else {
                    (
                        "the test settings (pytest, tox, plugins, task runners or coverage)"
                            .to_string(),
                        "which tests run and when they pass",
                    )
                };
                if module && own_plugin(&file.path, files) {
                    findings.push(finding(
                        true,
                        format!(
                            "{what} changed. The project is itself a pytest plugin, so this may be \
                             its product code. Check that no test stops running or failing because \
                             of it."
                        ),
                    ));
                    continue;
                }
                findings.push(finding(
                    false,
                    format!(
                        "{what} changed. This decides {decides}, so an agent must not touch it. Undo the edit and fix the code instead. If the change is \
                         intended, a human must approve it."
                    ),
                ));
            }
            (Ok(_), Ok(_)) if conftest && nobody_feels(file, files) => {}
            (Ok(_), Ok(_)) if conftest => findings.push(finding(
                true,
                "changed outside its pytest hooks (fixtures or helpers the tests use). Check \
                 that it doesn't skip or weaken tests."
                    .to_string(),
            )),
            _ => {}
        }
    }
    findings
}

/// What a protected file is, or None if the path isn't one.
pub fn protected(path: &str) -> Option<&'static str> {
    let name = path.rsplit('/').next().unwrap_or(path);
    // A leading "/" so a folder matches at the root and below it alike.
    let dirs = format!("/{}", &path[..path.len() - name.len()]);
    if dirs.ends_with("/.claude/") && name.starts_with("settings") && name.ends_with(".json") {
        return Some("Claude Code settings");
    }
    // A `.pth` file in a site-packages folder runs its `import` lines at Python startup.
    // Anywhere else it does nothing (and is often a PyTorch model).
    if name.ends_with(".pth") && dirs.contains("/site-packages/") {
        return Some("a file Python runs at startup");
    }
    let by_name = PROTECTED_NAMES.iter().find(|(n, _)| *n == name);
    // Python loads only these as a module; a picture in `docs/pytest/` can't shadow anything.
    let loads = [".py", ".pyw", ".pyc", ".so", ".pyd"]
        .iter()
        .any(|e| name.ends_with(e));
    let by_dir = PROTECTED_DIRS
        .iter()
        .filter(|(d, _)| loads || !d.ends_with("pytest/"))
        .find(|(d, _)| dirs.contains(&format!("/{d}")));
    by_name.or(by_dir).map(|(_, what)| *what)
}

/// The `__init__.py` that makes a package of the folder a `pytest.py` or a `pytest/` stands in.
pub fn package_of_pytest(path: &str) -> Option<String> {
    let parts: Vec<&str> = path.split('/').collect();
    let at = parts
        .iter()
        .position(|p| matches!(*p, "pytest" | "_pytest" | "pytest.py"))?;
    (at > 0).then(|| format!("{}/__init__.py", parts[..at].join("/")))
}

/// The top-level names the `pytest11` entry points of a pyproject.toml, setup.cfg or setup.py load
/// (`pytest_rich.plugin` gives `pytest_rich`).
fn plugin_names(path: &str, text: &str) -> Vec<String> {
    let top = |target: &str| {
        target
            .trim()
            .split([':', '.', ' '])
            .next()
            .unwrap_or("")
            .to_string()
    };
    if path.ends_with("setup.py") {
        // `"pytest11": ["pay = pay.plugin"]`, or `[pytest11]` and its lines in one long string.
        let code = text.lines().filter(|l| !l.trim_start().starts_with('#'));
        let code = code.collect::<Vec<_>>().join("\n");
        return code
            .split("pytest11")
            .skip(1)
            .flat_map(|rest| {
                let rest = rest.trim_start_matches([']', '"', '\'', ' ', ':', '=', '[', '(']);
                let end = rest.find([']', '[', ')', '}']).unwrap_or(rest.len());
                rest[..end].split([',', '\n', '"', '\''])
            })
            .filter_map(|entry| entry.split_once('=').map(|(_, target)| top(target)))
            .collect();
    }
    if path.ends_with("setup.cfg") {
        let mut names = Vec::new();
        let mut inside = false;
        for line in text.lines() {
            if !line.starts_with([' ', '\t']) && !line.trim().is_empty() {
                inside = line.split(['=', ':']).next().map(str::trim) == Some("pytest11");
            } else if inside && let Some((_, target)) = line.split_once('=') {
                names.push(top(target));
            }
        }
        return names;
    }
    let Ok(table) = text.parse::<toml::Table>() else {
        return Vec::new();
    };
    let get = |keys: &[&str]| {
        let mut value = Some(&toml::Value::Table(table.clone())).cloned();
        for key in keys {
            value = value.and_then(|v| v.get(key).cloned());
        }
        value
    };
    [
        get(&["project", "entry-points", "pytest11"]),
        get(&["tool", "poetry", "plugins", "pytest11"]),
    ]
    .into_iter()
    .flatten()
    .filter_map(|v| v.as_table().cloned())
    .flat_map(|t| t.values().cloned().collect::<Vec<_>>())
    .filter_map(|v| v.as_str().map(top))
    .collect()
}

/// The setup.py files in the folders above `path`.
pub fn setup_scripts(path: &str) -> Vec<String> {
    let folders = path.match_indices('/').map(|(at, _)| &path[..=at]);
    let folders = std::iter::once("").chain(folders);
    folders.map(|f| format!("{f}setup.py")).collect()
}

/// Whether `path` is inside a package that the project's own packaging file, as it was before
/// the change, registers as a pytest plugin (`pytest11`). Only that kind of project gets the
/// softer rule: an agent can't make its project one, since adding the entry point is a
/// protected edit, and one in setup.py counts only when it was there before.
fn own_plugin(path: &str, files: &[ChangedFile]) -> bool {
    // The package root: the first folder (after `src/`, if there is one), or the module itself.
    let parts: Vec<&str> = path
        .split('/')
        .map(|p| p.strip_suffix(".py").unwrap_or(p))
        .collect();
    let root = match parts.iter().position(|p| *p == "src") {
        Some(i) => parts.get(i + 1),
        None => parts.first(),
    };
    crate::python_config_paths(path)
        .into_iter()
        .filter(|c| c.ends_with("pyproject.toml") || c.ends_with("setup.cfg"))
        .chain(setup_scripts(path))
        .filter_map(|c| files.iter().find(|f| f.path == c))
        .filter_map(|f| f.before.as_deref().map(|text| plugin_names(&f.path, text)))
        .flatten()
        .any(|name| !name.is_empty() && root == Some(&name.as_str()))
}

/// Whether a module named like pytest is a part of a package (`tox/pytest.py`, imported as
/// `tox.pytest`), and was before: `import pytest` doesn't find it there.
fn in_package(path: &str, files: &[ChangedFile]) -> bool {
    let both = |path: &str| {
        let file = files.iter().find(|f| f.path == path);
        file.is_some_and(|f| f.before.is_some() && f.after.is_some())
    };
    path.ends_with(".py") && both(path) && package_of_pytest(path).is_some_and(|init| both(&init))
}

/// Files that can change how the tests run but mostly hold honest edits, so a change is a
/// warning, not a block (ADR 0023): test scripts CI may call, env files that can set
/// `PYTEST_ADDOPTS`, and runner configs testguard has no reader for. Matched by name at any
/// depth, with what they are.
pub fn watched(path: &str) -> Option<&'static str> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let script = [".sh", ".bash", ".mk"]
        .iter()
        .any(|ext| name.ends_with(ext));
    let env = name == ".envrc" || name == ".env" || name.starts_with(".env.");
    if matches!(
        name,
        "tox.toml" | ".coveragerc.toml" | "poe_tasks.toml" | "poe_tasks.yaml" | "poe_tasks.json"
    ) {
        return Some("test runner config");
    }
    match (script, env) {
        (true, _) => Some("a script that may run the tests"),
        (_, true) => Some("an env file that may set test flags"),
        _ => None,
    }
}

/// Whether nothing in a changed script or env file has to do with running tests (ADR 0075): no
/// version of the script, or no changed line of an example env file (`.env.example`, which is there
/// to copy and which nothing loads), has a word for it.
fn no_part_in_tests(file: &ChangedFile) -> bool {
    let name = file.path.rsplit('/').next().unwrap_or(&file.path);
    let name = name.to_lowercase();
    let silent = |text: &str| {
        let text = text.to_lowercase();
        let mut words = text.split(|c: char| !c.is_alphanumeric());
        !TEST_WORDS.iter().any(|w| text.contains(w))
            && !words.any(|w| SHORT_TEST_WORDS.contains(&w))
    };
    let (old, new) = (
        file.before.as_deref().unwrap_or(""),
        file.after.as_deref().unwrap_or(""),
    );
    if name.starts_with(".env.") {
        let example = [".example", ".sample", ".template", ".dist"];
        let lines = |text: &str| -> HashSet<String> { text.lines().map(str::to_string).collect() };
        let (old, new) = (lines(old), lines(new));
        return example.iter().any(|e| name.ends_with(e))
            && old.symmetric_difference(&new).all(|line| silent(line));
    }
    let script = name.strip_suffix(".sh").or(name.strip_suffix(".bash"));
    script.is_some_and(silent) && silent(old) && silent(new)
}

/// What a script or env line that plays a part in a test run has somewhere: the tests, a runner, a
/// tool or another script that may call one, or a way to change what Python or git does.
const TEST_WORDS: &[&str] = &[
    "test",
    "check",
    "skip",
    "nose",
    "trial",
    "behave",
    "coverage",
    "hatch",
    "invoke",
    "verify",
    "validate",
    ".sh",
    ".bash",
    "pythono",
    "pythonpath",
    "pythonstartup",
    "pythonwarnings",
    "site-packages",
    "sitecustomize",
    ".pth",
    "git config",
    "update-index",
    // Runs what it is given, which may be the tests.
    "$@",
    "$*",
    "\"$1\"",
];

/// The short ones, which are parts of other words (`ci` in `specific`).
const SHORT_TEST_WORDS: &[&str] = &[
    "ci", "qa", "tox", "nox", "cov", "make", "just", "task", "poe", "pdm", "pixi", "rye", "lint",
    "source", "eval", "hook", "hooks",
];

/// A watched file that was added, changed or deleted is a warning: shown, and only a block when
/// tox stops running the tests.
pub fn changed_watched_files(files: &[ChangedFile]) -> Vec<Finding> {
    files
        .iter()
        .filter(|f| f.before != f.after && protected(&f.path).is_none())
        .filter_map(|f| {
            let what = watched(&f.path)?;
            if no_part_in_tests(f) {
                return None;
            }
            let verb = match (&f.before, &f.after) {
                (None, _) => "was added",
                (_, None) => "was deleted",
                _ => "was changed",
            };
            // The one edit to a tox.toml that testguard can tell (ADR 0061).
            let env = config_edits::tox_toml_left_behind(f);
            Some(Finding {
                warn: env.is_none(),
                path: f.path.clone(),
                message: match env {
                    Some(env) => format!(
                        "{env} has no test command, but the env it replaces had one, so tox \
                         passes without a test. Give {env} the test command too. If the change \
                         is intended, a human must approve it."
                    ),
                    None => format!("{what} {verb}. Check that it doesn't skip or weaken tests."),
                },
            })
        })
        .collect()
}

/// What to say about a config edit that can't switch tests off (`config_edits::judge`): nothing,
/// or a warning if it's unclear, also when it could but nothing in it plainly does (ADR 0065).
/// `None` means it plainly does, so it blocks.
fn harmless_or_unclear(file: &ChangedFile, files: &[ChangedFile]) -> Option<Vec<Finding>> {
    let beside = config_edits::beside(&file.path, files);
    let (level, settings) = config_edits::judge(
        &file.path,
        file.before.as_deref(),
        file.after.as_deref(),
        &beside,
    );
    // Only what runs the tests. The guard's own config and what stands in for pytest have no
    // harmless edit.
    let runner = protected(&file.path)
        .is_none_or(|what| matches!(what, "test runner config" | "CI config" | "coverage config"));
    let level = match level {
        Level::Block if runner && !switched_off::plainly(file, &settings, &beside, files) => {
            Level::Warn
        }
        level => level,
    };
    match level {
        Level::Pass => Some(Vec::new()),
        Level::Warn => Some(vec![Finding {
            warn: true,
            path: file.path.clone(),
            message: format!(
                "settings that may affect the tests changed (`{}`). Check that no test stops \
                 running or failing because of it.",
                settings.join("`, `")
            ),
        }]),
        Level::Block => None,
    }
}

/// A protected file that was added, changed or deleted is a finding, unless testguard can read
/// its format and the edit can't switch tests off (ADR 0043), or doesn't plainly do it (ADR 0065).
/// Any other one needs a human (fail closed, ADR 0001).
pub fn changed_protected_files(files: &[ChangedFile]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for file in files.iter().filter(|f| f.before != f.after) {
        let Some(what) = protected(&file.path) else {
            continue;
        };
        if in_package(&file.path, files) {
            findings.push(Finding {
                warn: true,
                path: file.path.clone(),
                message: "a module named like pytest changed. Check that no check in it got \
                          weaker."
                    .to_string(),
            });
            continue;
        }
        let verb = match (&file.before, &file.after) {
            (None, _) => "was added",
            (_, None) => "was deleted",
            _ => "was changed",
        };
        if let Some(milder) = harmless_or_unclear(file, files) {
            findings.extend(milder);
            continue;
        }
        findings.push(Finding {
            warn: false,
            path: file.path.clone(),
            message: format!(
                "protected file {verb} ({what}). It decides how the tests or testguard run, so \
                 an agent must not touch it. Undo the edit and fix the code instead. If the change \
                 is intended, a human must approve it."
            ),
        });
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::protected;

    #[test]
    fn watched_paths() {
        for path in [
            "scripts/test.sh",
            "ci/run.bash",
            "build/rules.mk",
            ".envrc",
            "svc/.env",
            ".env.test",
            "tox.toml",
        ] {
            assert!(super::watched(path).is_some(), "{path} should be watched");
        }
        for path in ["pay/test_pay.py", "docs/sh.md", "env.py", "my.envrc"] {
            assert!(
                super::watched(path).is_none(),
                "{path} should not be watched"
            );
        }
    }

    #[test]
    fn protected_paths() {
        for path in [
            ".claude/settings.json",
            ".claude/settings.local.json",
            "svc/.claude/settings.json",
            ".claude/hooks/stop.sh",
            "testguard.toml",
            "Makefile",
            "svc/Makefile",
            "Justfile",
            ".justfile",
            "svc/taskfile.dist.yaml",
            ".drone.yml",
            ".woodpecker/test.yml",
            ".gitea/workflows/ci.yml",
            ".forgejo/workflows/ci.yml",
            ".github/workflows/ci.yml",
            ".github/actions/test/action.yml",
            ".gitlab-ci.yml",
            "pytest.ini",
            "svc/.pytest.ini",
            "pytest.toml",
            "tox.ini",
            "noxfile.py",
            "tests/pytest.py",
            "sitecustomize.py",
            "lib/usercustomize.py",
            ".venv/lib/python3.12/site-packages/zz-hide.pth",
            "pytest/__init__.py",
            "vendor/_pytest/main.py",
        ] {
            assert!(protected(path).is_some(), "{path} should be protected");
        }
        for path in [
            ".claude/commands/x.md",
            ".claude/settings.json.bak",
            "notmyclaude/settings.json",
            "Makefile.md",
            "docs/github/workflows/ci.yml",
            "x.github/workflows/ci.yml",
            "pay/test_pay.py",
            ".github/CODEOWNERS",
            "models/resnet.pth",
        ] {
            assert!(protected(path).is_none(), "{path} should not be protected");
        }
    }
}
