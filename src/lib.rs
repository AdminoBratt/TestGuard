//! testguard: blocks changes that make tests pass by weakening the tests.
//!
//! `check` and the modules it calls are pure (ADR 0004); `diff` and `main.rs` do the I/O.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

mod answers;
pub mod approvals;
mod config;
mod config_edits;
pub mod diff;
pub mod eval;
mod expected;
mod fakes;
mod letters;
mod makefile;
mod noxfile;
mod parse;
pub mod python;
mod rules;
mod source;
mod stricter;
mod switched_off;
mod travis;

/// One file the checks read: its path from the repo root and its text before and after.
/// `None` means the file did not exist on that side. Besides changed test files and changed
/// protected files (`rules::protected`) this holds context, changed or not: the other Go files
/// of their packages, the packages they import from the same module, and the `go.mod` files
/// that say where those packages are, the root `testguard.toml` if there is one, and the
/// pytest configs above each changed Python file, which say which files hold tests.
pub struct ChangedFile {
    pub path: String,
    pub before: Option<String>,
    pub after: Option<String>,
}

/// Something that weakened the tests, and what to do about it. A warning (`warn`) is the
/// stricter side of a trade-off: it's shown but stops nothing (ADR 0023).
pub struct Finding {
    pub warn: bool,
    pub path: String,
    pub message: String,
}

/// Compiles the tree-sitter queries for Go, which takes about 20 ms, so `diff` can do it on
/// another thread while git runs (ADR 0019). `check` does it anyway if this wasn't called.
pub fn prepare() {
    parse::prepare();
}

/// A Go test file. Python's are `python_names(..).is_test_file`.
pub fn is_test_file(path: &str) -> bool {
    path.ends_with("_test.go")
}

/// Any Go source file, test or not: where helpers can live.
pub fn is_go_file(path: &str) -> bool {
    path.ends_with(".go")
}

/// A Go module file, which maps import paths to folders.
pub fn is_go_mod(path: &str) -> bool {
    path == "go.mod" || path.ends_with("/go.mod")
}

/// Runs every rule over a set of files (see `ChangedFile`), then drops the findings in paths
/// the base's `testguard.toml` ignores. Findings come in input order.
pub fn check(files: &[ChangedFile]) -> Vec<Finding> {
    let mut findings = rules::changed_protected_files(files);
    findings.extend(rules::changed_watched_files(files));
    findings.extend(rules::changed_python_config(files));
    // The base version, so an agent's edit to the list can't silence anything before a human
    // has merged it (ADR 0015). A list that can't be read ignores nothing and blocks.
    let base_config = files
        .iter()
        .find(|f| f.path == config::PATH)
        .and_then(|f| f.before.as_deref());
    let ignored = match base_config.map(config::ignored) {
        Some(Err(e)) => {
            findings.push(Finding {
                warn: false,
                path: config::PATH.to_string(),
                message: format!(
                    "the base version can't be read ({e}), so testguard ignores nothing and \
                     blocks. A human must fix it on the base branch."
                ),
            });
            Vec::new()
        }
        Some(Ok(list)) => list,
        None => Vec::new(),
    };
    let mut before = Vec::new();
    let mut after = Vec::new();
    let go_files: Vec<&ChangedFile> = files.iter().filter(|f| is_go_file(&f.path)).collect();
    for (old, new) in parse_all(&go_files) {
        // If either side won't parse, that file is already blocked; comparing half of it
        // would only add noise like "every test was deleted".
        match (old, new) {
            (Ok(old), Ok(new)) => {
                before.extend(old);
                after.extend(new);
            }
            (old, new) => findings.extend(old.err().into_iter().chain(new.err())),
        }
    }
    let modules = |side: fn(&ChangedFile) -> Option<&String>| -> Vec<(String, String)> {
        files
            .iter()
            .filter(|f| is_go_mod(&f.path))
            .filter_map(|f| {
                Some((
                    rules::package(&f.path).to_string(),
                    parse::module_path(side(f)?)?,
                ))
            })
            .collect()
    };
    let mut before = tests_in(&before, &modules(|f| f.before.as_ref()));
    let mut after = tests_in(&after, &modules(|f| f.after.as_ref()));
    let old_modules = python_modules(files, |f| f.before.as_deref());
    let new_modules = python_modules(files, |f| f.after.as_deref());
    let mut touched = touched(files, &old_modules, &new_modules);
    let (inherited, test_classes) = inherited(files, &old_modules, &new_modules);
    let runners = Runners::new(files, &old_modules, &new_modules, &test_classes);
    let replaced = runners.replaced.iter().flatten();
    let replaced: HashSet<&str> = replaced.map(|(path, _)| path.as_str()).collect();
    let paths = files.iter().map(|f| f.path.as_str());
    touched.extend(paths.filter(|p| replaced.contains(p)));
    let python_files: Vec<&ChangedFile> =
        files.iter().filter(|f| f.path.ends_with(".py")).collect();
    let is_test = |f: &ChangedFile| {
        python_names(&f.path, files)
            .ok()
            .map(|n| n.is_test_file(&f.path))
    };
    let changed = python_files.iter().filter(|f| f.before != f.after).copied();
    let sources: Vec<&ChangedFile> = changed
        .clone()
        .filter(|f| is_test(f) == Some(false))
        .collect();
    let test_code: Vec<&ChangedFile> = changed
        .filter(|f| python::test_code(&f.path) || is_test(f) == Some(true))
        .collect();
    // Biggest first, so no core is left with a big one at the end; then back in input order.
    let size = |f: &ChangedFile| {
        f.after
            .as_ref()
            .or(f.before.as_ref())
            .map_or(0, String::len)
    };
    let mut jobs: Vec<(usize, &ChangedFile)> = python_files.iter().copied().enumerate().collect();
    jobs.sort_by_key(|(_, f)| std::cmp::Reverse(size(f)));
    let given: [GivenSkips; 2] = Default::default();
    let mut python = on_every_core(&jobs, |(i, f)| {
        let touched = touched.contains(f.path.as_str());
        let bases = inherited.get(f.path.as_str()).cloned().unwrap_or_default();
        let versions =
            python_versions(f, files, &old_modules, &new_modules, bases, &given, touched);
        (*i, versions)
    });
    python.sort_by_key(|(i, _)| *i);
    for (_, (old, new)) in python {
        match (old, new) {
            (Ok(old), Ok(new)) => {
                before.extend(old);
                after.extend(new);
            }
            (old, new) => findings.extend(old.err().into_iter().chain(new.err())),
        }
    }
    findings.extend(rules::deleted_tests(&before, &after));
    let survivors = rules::survivors(&before, &after);
    findings.extend(rules::dropped_assertions(&survivors));
    findings.extend(rules::changed_checks(&survivors));
    findings.extend(rules::changed_expected_values(&survivors));
    findings.extend(rules::lost_calls(&survivors));
    findings.extend(rules::faked_code(&survivors));
    findings.extend(rules::swapped_helpers(&survivors));
    findings.extend(rules::added_skips(&survivors));
    let mut shared = survivors.clone();
    shared.extend(runners.context.iter().map(|(old, new)| (old, new)));
    findings.extend(rules::skips_in_shared_code(&shared));
    let find = |tests: &'_ [rules::Test], (path, id): &Found| {
        let id = format!("{}::{id}", path.rsplit('/').next().unwrap_or(path));
        tests.iter().position(|t| t.path == *path && t.name == id)
    };
    let kept: HashSet<(&str, &str)> = survivors
        .iter()
        .filter(|(old, new)| new.runs != python::Runs::Unsure || old.runs == new.runs)
        .map(|(old, _)| (old.path.as_str(), old.name.as_str()))
        .collect();
    let reported = |from: &Found| {
        let old = find(&before, from).map(|i| &before[i]);
        old.is_some_and(|t| !kept.contains(&(t.path.as_str(), t.name.as_str())))
    };
    findings.extend(rules::lost_inherited(&runners.lost, reported));
    let replaced = runners
        .replaced
        .iter()
        .filter_map(|[old, new]| Some((&before[find(&before, old)?], &after[find(&after, new)?])));
    findings.extend(rules::weaker_overrides(&replaced.collect::<Vec<_>>()));
    findings.extend(rules::added_quiet_returns(&survivors));
    findings.extend(rules::fewer_cases(&survivors));
    findings.extend(rules::shrunk_sources(&survivors));
    findings.extend(rules::test_main_never_runs(&before, &after));
    findings.extend(source::cheats(&sources));
    let letters = letters::changed(&test_code, &findings);
    findings.extend(letters);
    // The rules above saw every file, so a helper in an ignored folder still counts for the
    // tests outside it. The config itself is never ignored.
    findings.retain(|f| f.path == config::PATH || !config::is_ignored(&f.path, &ignored));
    // These name the helper's file, so what counts is whether the tests are in an ignored folder.
    let mut kept = survivors;
    kept.retain(|(_, new)| !config::is_ignored(&new.path, &ignored));
    findings.extend(rules::changed_answers(&kept));
    findings.extend(rules::fewer_rounds(&kept));
    let folders = shared_fixtures(files, &old_modules, &new_modules, &touched);
    kept.extend(folders.iter().map(|(old, new)| (old, new)));
    findings.extend(rules::lost_surroundings(&kept, &before, &after));
    findings
}

/// What pytest collects in `path`'s folder: its defaults plus the settings in the base
/// version of every pytest config there or above (`python::CONFIGS`), so an agent's edit to
/// one can't hide a test. A config that can't be read blocks.
pub fn python_names(path: &str, files: &[ChangedFile]) -> Result<python::Names, Finding> {
    let mut names = python::Names::default();
    for config in python_config_paths(path) {
        let Some(text) = files
            .iter()
            .find(|f| f.path == config)
            .and_then(|f| f.before.as_deref())
        else {
            continue;
        };
        names.add_config(&config, text).map_err(|e| Finding {
            warn: false,
            path: config.clone(),
            message: format!(
                "the base version can't be read ({e}), so testguard can't tell which Python \
                 files hold tests and blocks. A human must fix it on the base branch."
            ),
        })?;
    }
    let file = files.iter().find(|f| f.path == path);
    Ok(names.for_path(path, file.and_then(|f| f.before.as_deref())))
}

/// Every place a pytest config for `path` can be: `python::CONFIGS` in its folder and each
/// one above it, up to the repo root.
pub fn python_config_paths(path: &str) -> Vec<String> {
    let mut dirs = vec![String::new()];
    let mut dir = String::new();
    for part in path
        .split('/')
        .rev()
        .skip(1)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        dir = format!("{dir}{part}/");
        dirs.push(dir.clone());
    }
    dirs.iter()
        .flat_map(|d| python::CONFIGS.iter().map(move |c| format!("{d}{c}")))
        .collect()
}

/// Where the module of a `from <module> import ...` in `path` can be: a relative module from
/// `path`'s folder; an absolute one from the repo root, `src/`, or any folder above `path`
/// (pytest puts test folders on `sys.path`). Each as a `.py` file and as a package.
pub fn python_module_paths(path: &str, module: &str) -> Vec<String> {
    let dots = module.len() - module.trim_start_matches('.').len();
    let rest = module[dots..].replace('.', "/");
    if module.is_empty() {
        return Vec::new();
    }
    let dirs: Vec<&str> = path.split('/').collect();
    let dirs = &dirs[..dirs.len() - 1];
    let bases: Vec<String> = if dots > 0 {
        dirs.len()
            .checked_sub(dots - 1)
            .map(|keep| vec![dirs[..keep].iter().map(|d| format!("{d}/")).collect()])
            .unwrap_or_default()
    } else {
        let mut bases = vec![String::new(), "src/".to_string()];
        for i in 1..=dirs.len() {
            bases.push(dirs[..i].iter().map(|d| format!("{d}/")).collect());
        }
        bases
    };
    // `from . import check`: the package itself.
    if rest.is_empty() {
        return bases.iter().map(|b| format!("{b}__init__.py")).collect();
    }
    bases
        .iter()
        .flat_map(|b| [format!("{b}{rest}.py"), format!("{b}{rest}/__init__.py")])
        .collect()
}

/// How many modules away an imported base class is followed: Django's
/// `RadioSelectTest(ChoiceWidgetTest)` -> `ChoiceWidgetTest(WidgetTest)` -> `WidgetTest(SimpleTestCase)`
/// is two. It also ends an import cycle.
pub const BASE_HOPS: usize = 5;

/// One side's Python files by path, read (`python::module`).
struct Modules<'a> {
    by_path: HashMap<&'a str, Arc<python::Module>>,
    /// Those that the other side doesn't have.
    only_here: HashSet<&'a str>,
    /// `Helpers::skippers` of each file asked for so far.
    skippers: Mutex<HashMap<String, Skippers>>,
}

/// The names in a file that can skip a test without being called by it, each with where its skips
/// are.
type Skippers = Arc<BTreeMap<String, Skips>>;

impl<'a> std::ops::Deref for Modules<'a> {
    type Target = HashMap<&'a str, Arc<python::Module>>;

    fn deref(&self) -> &Self::Target {
        &self.by_path
    }
}

impl Modules<'_> {
    /// `python_module_paths`, with the files only this side has first. Which of two files with the
    /// same module name Python takes depends on `sys.path`, but one that comes or goes in a change
    /// is taken to be the one the tests got: a new `tests/a/h.py` hides `tests/h.py` (ADR 0062).
    /// Not one above a file that stays: a new `tests/h.py` leaves `tests/a/h.py` in place.
    fn paths(&self, path: &str, module: &str) -> Vec<String> {
        let mut paths = python_module_paths(path, module);
        let one_sided = |p: &String| self.only_here.contains(p.as_str());
        // They go from the root down, each folder's `h.py` before its `h/`, which Python prefers.
        // The root and `src/` come in no order.
        let place = |p: &String| {
            let at = paths.iter().rposition(|q| q == p).unwrap_or_default();
            if at < 4 && paths.len() > 2 {
                at % 2
            } else {
                at
            }
        };
        let stays = paths
            .iter()
            .filter(|p| self.by_path.contains_key(p.as_str()) && !one_sided(p))
            .map(place)
            .max();
        let hidden: Vec<String> = paths
            .iter()
            .filter(|p| one_sided(p) && stays.is_some_and(|s| s > place(p)))
            .cloned()
            .collect();
        paths.retain(|p| !hidden.contains(p));
        paths.sort_by_key(|p| !self.only_here.contains(p.as_str()));
        paths
    }
}

fn python_modules(files: &[ChangedFile], side: fn(&ChangedFile) -> Option<&str>) -> Modules<'_> {
    let modules = unread_modules(files, side);
    python::parse_weakening(modules.values());
    modules
}

/// The same, each parsed only when it is asked something.
fn unread_modules(files: &[ChangedFile], side: fn(&ChangedFile) -> Option<&str>) -> Modules<'_> {
    let python = files.iter().filter(|f| f.path.ends_with(".py"));
    let mut modules = Modules {
        by_path: HashMap::new(),
        only_here: HashSet::new(),
        skippers: Mutex::default(),
    };
    for f in python {
        let Some(text) = side(f) else { continue };
        modules.by_path.insert(&f.path, python::module(text));
        if f.before.is_none() || f.after.is_none() {
            modules.only_here.insert(&f.path);
        }
    }
    modules
}

/// The names `path` imports that are test classes in their module, through a chain of such
/// imports up to `hops` modules long (`Module::base_imports`). `seen` keeps the test classes
/// found in each module, with the hops left there, since many chains meet in the same modules.
fn imported_test_classes(
    path: &str,
    pytest: &python::Names,
    modules: &Modules,
    seen: &mut HashMap<(String, usize), HashMap<String, bool>>,
    hops: usize,
) -> HashMap<String, bool> {
    let mut out: HashMap<String, bool> = HashMap::new();
    if hops == 0 {
        return out;
    }
    // `*` only from the test file itself: a package's `__init__.py` star-imports half the
    // package, and reading all of it on every hop made a check on Django 4.5 times slower.
    let star = hops == BASE_HOPS;
    // A base from an installed package (`webtest.WebCase`) may well be a `TestCase`, so in test
    // code a class with one counts as a test class, though not surely (`python::test_classes`).
    let test_code = python::shared_test_code(path) || pytest.is_test_file(path);
    for import in modules[path].base_imports(star) {
        let mut paths = python_module_paths(path, &import.module);
        let within = paths.len();
        // `helper.Base`, after `import helper` or `from tests import helper`.
        if import.name != "*" {
            paths.extend(python_module_paths(path, &import.as_module()));
        }
        if test_code
            && !import.module.starts_with('.')
            && !paths.iter().any(|p| modules.contains_key(p.as_str()))
        {
            let known = python::in_standard_library(&import.module);
            // `from unittest import TestCase as Case`
            let test_case = known && import.name.ends_with("TestCase");
            if !known || test_case {
                let bases = modules[path].classes().iter().flat_map(|c| &c.bases);
                let from_it = bases.filter(|b| python::in_import(b, &import.local));
                out.extend(from_it.map(|b| (b.clone(), test_case)));
            }
        }
        for (i, module) in paths.into_iter().enumerate() {
            let Some(found) = modules.get(module.as_str()) else {
                continue;
            };
            let key = (module, hops - 1);
            if !seen.contains_key(&key) {
                let bases = imported_test_classes(&key.0, pytest, modules, seen, hops - 1);
                seen.insert(key.clone(), found.test_class_names(pytest, &bases));
            }
            let names = &seen[&key];
            if import.name == "*" {
                out.extend(names.iter().map(|(n, sure)| (n.clone(), *sure)));
            } else if i >= within || import.name.is_empty() {
                let dotted = |(n, sure): (&String, &bool)| (format!("{}.{n}", import.local), *sure);
                out.extend(names.iter().map(dotted));
            } else if let Some(sure) = names.get(&import.name) {
                out.insert(import.local.clone(), *sure);
            } else if let Some(sure) =
                given_test_class(&key.0, &import.name, pytest, modules, seen, hops - 1)
            {
                out.insert(import.local.clone(), sure);
            }
        }
    }
    out
}

/// Whether `name` is a test class that the module at `path` only passes on, as a package's
/// `__init__.py` does (`from .cases import PayCase`), and whether surely.
fn given_test_class(
    path: &str,
    name: &str,
    pytest: &python::Names,
    modules: &Modules,
    seen: &mut HashMap<(String, usize), HashMap<String, bool>>,
    hops: usize,
) -> Option<bool> {
    let module = modules.get(path).filter(|_| hops > 0)?;
    if module.defines_class(name) {
        return None;
    }
    let from = passed_on(module.imports().iter().rev(), name);
    from.flat_map(|(from, name)| {
        let paths = python_module_paths(path, from).into_iter();
        paths.map(move |p| (p, name))
    })
    .find_map(|(path, name)| {
        let found = modules.get(path.as_str())?;
        let key = (path, hops - 1);
        if !seen.contains_key(&key) {
            let bases = imported_test_classes(&key.0, pytest, modules, seen, hops - 1);
            seen.insert(key.clone(), found.test_class_names(pytest, &bases));
        }
        let own = seen[&key].get(name).copied();
        own.or_else(|| given_test_class(&key.0, name, pytest, modules, seen, hops - 1))
    })
}

/// The classes of each file that a test class inherits, in one version: their tests run in every
/// class that does.
type Shared = HashMap<String, HashMap<String, python::Users>>;

/// `tests` are the test files with the names of the test classes in each, its own and imported.
fn shared_classes(tests: &[(&str, HashMap<String, bool>)], modules: &Modules) -> Shared {
    let mut shared = Shared::new();
    let test_files: HashSet<&str> = tests.iter().map(|(path, _)| *path).collect();
    let mut roots: HashMap<Found, bool> = HashMap::new();
    for (path, names) in tests {
        let own = modules.get(path).map_or(&[][..], |m| m.classes());
        for class in own.iter().filter(|c| !c.off) {
            if let Some(sure) = names.get(&class.name) {
                let root = roots.entry((path.to_string(), class.name.clone()));
                *root.or_default() |= *sure && class.plain;
            }
        }
    }
    for ((path, name), &sure) in &roots {
        let by = python::Users {
            elsewhere: false,
            sure,
            dropped: HashSet::new(),
        };
        let mut own = modules[path.as_str()].classes().iter();
        let on = own.any(|c| c.name == *name && c.on);
        let mut todo = vec![(path.clone(), name.clone(), by)];
        while let Some((at, name, by)) = todo.pop() {
            let same_name = modules[at.as_str()].classes().iter();
            for class in same_name.filter(|c| c.name == name) {
                let mut found = Vec::new();
                for base in &class.bases {
                    find_class(&at, base, modules, &mut HashSet::new(), &mut found);
                }
                for (file, base) in found {
                    if !python::shared_test_code(&file) && !test_files.contains(file.as_str()) {
                        continue;
                    }
                    let mut by = by.clone();
                    by.elsewhere |= file != at;
                    // `__test__ = False` goes down to its subclasses, until one says `True`.
                    by.sure &= class.plain && (!class.off || on);
                    by.dropped.extend(class.dropped.iter().cloned());
                    // A test class itself runs what others drop.
                    if roots.get(&(file.clone(), base.clone())) == Some(&true) {
                        by.sure = true;
                        by.dropped.clear();
                    }
                    let classes = shared.entry(file.clone()).or_default();
                    let before = classes.get(&base).cloned();
                    let users = classes.entry(base.clone()).or_insert_with(|| by.clone());
                    users.elsewhere |= by.elsewhere;
                    // One that may not run says nothing about what the others drop.
                    if by.sure && !users.sure {
                        users.dropped = by.dropped.clone();
                    } else if by.sure == users.sure {
                        users.dropped.retain(|test| by.dropped.contains(test));
                    }
                    users.sure |= by.sure;
                    // Only what adds something goes on, so a cycle ends.
                    if before.as_ref() != Some(users) {
                        todo.push((file, base, by));
                    }
                }
            }
        }
    }
    shared
}

/// The class that `name` is in the file at `path`, its own or an imported one, as file and
/// name; with the class around it for `Shared.Cases`.
fn find_class(
    path: &str,
    name: &str,
    modules: &Modules,
    seen: &mut HashSet<Found>,
    out: &mut Vec<Found>,
) {
    let Some(module) = modules.get(path) else {
        return;
    };
    if !seen.insert((path.to_string(), name.to_string())) {
        return;
    }
    let outer = name.split('.').next().unwrap_or(name);
    if module.defines_class(outer) {
        out.push((path.to_string(), outer.to_string()));
        if outer != name {
            out.push((path.to_string(), python::last(name).to_string()));
        }
        return;
    }
    let from: Vec<(String, &str)> = match name.rsplit_once('.') {
        Some((object, name)) => module
            .imports()
            .iter()
            .filter(|i| i.local == object)
            .map(|i| (i.as_module(), name))
            .collect(),
        None => passed_on(module.imports().iter().rev(), name)
            .map(|(from, name)| (from.to_string(), name))
            .collect(),
    };
    for (from, name) in from {
        for path in modules.paths(path, &from) {
            let before = out.len();
            find_class(&path, name, modules, seen, out);
            if out.len() > before && modules.only_here.contains(path.as_str()) {
                break;
            }
        }
    }
}

type PythonTests = Result<Vec<rules::Test>, Finding>;

/// Both versions of a Python file's tests; none if it isn't a test file.
fn python_versions(
    f: &ChangedFile,
    files: &[ChangedFile],
    old_modules: &Modules,
    new_modules: &Modules,
    [old, new]: [Inherited; 2],
    given: &[GivenSkips; 2],
    touched: bool,
) -> (PythonTests, PythonTests) {
    let shared = !old.shared.is_empty() || !new.shared.is_empty();
    let pytest = match python_names(&f.path, files) {
        Ok(pytest) if pytest.is_test_file(&f.path) => pytest,
        Ok(pytest) if shared => pytest.only_shared(),
        Ok(_) => return (Ok(Vec::new()), Ok(Vec::new())),
        Err(finding) => return (Err(finding), Ok(Vec::new())),
    };
    let old = Imported::new(&f.path, old, old_modules, &given[0]);
    let new = Imported::new(&f.path, new, new_modules, &given[1]);
    // Same text, same imports, same helpers: the same tests on both sides, so nothing to
    // compare. Most test files read are like this, there only because a changed one imports
    // from them.
    let parsed = |m: &Modules| m.get(f.path.as_str()).is_some_and(|m| m.parses());
    let same = f.before == f.after && old == new;
    if same && !touched && parsed(new_modules) {
        return (Ok(Vec::new()), Ok(Vec::new()));
    }
    let read = |source: &Option<String>, from: &Imported| match source {
        Some(text) => python::tests(
            text,
            &pytest,
            &from.skips,
            &from.inherited.base_classes,
            &from.hollow,
            &from.inherited.shared,
        ),
        None => Ok(Vec::new()),
    };
    if same {
        // Only what the helpers check can differ, and `python_tests` asks that.
        let tests = read(&f.before, &old);
        return (
            python_tests(f, &tests, "base", old_modules, &old.skips),
            python_tests(f, &tests, "changed", new_modules, &new.skips),
        );
    }
    // Side by side, as one big test file is often most of a check.
    std::thread::scope(|s| {
        let stack = std::thread::Builder::new().stack_size(64 << 20);
        let before = stack
            .spawn_scoped(s, || {
                python_tests(f, &read(&f.before, &old), "base", old_modules, &old.skips)
            })
            .expect("could not start a parser thread");
        let after = python_tests(f, &read(&f.after, &new), "changed", new_modules, &new.skips);
        (before.join().expect("a parser thread panicked"), after)
    })
}

/// Which classes of one version of a file hold tests because of a base class.
#[derive(Clone, Default, PartialEq)]
struct Inherited {
    /// The names it uses as a base that are test classes in their module, and whether surely.
    base_classes: HashMap<String, bool>,
    /// Its own classes that a test class inherits (`Shared`).
    shared: HashMap<String, python::Users>,
}

/// The test files, each with the names of the test classes in it, its own and imported, and whether
/// each surely is one.
type TestClasses<'a> = Vec<(&'a str, HashMap<String, bool>)>;

/// What the test classes that inherit tests ran before the change and don't any more (ADR 0063).
#[derive(Default)]
struct Runners {
    lost: Vec<rules::Lost>,
    /// The inherited tests that a class now gets another version of: the old and the new one.
    replaced: BTreeSet<[Found; 2]>,
    /// Each test that a class inherits, with the skips of that class around it.
    context: Vec<(rules::Test, rules::Test)>,
}

/// One test class with the classes it extends, the nearest first.
type Line<'a> = Vec<(String, &'a python::Class)>;

fn line<'a>(path: &str, name: &str, modules: &'a Modules) -> Line<'a> {
    let mut out: Line = Vec::new();
    let mut seen = HashSet::new();
    let mut todo = vec![(path.to_string(), name.to_string())];
    while let Some((path, name)) = todo.pop() {
        if !seen.insert((path.clone(), name.clone())) {
            continue;
        }
        let Some(module) = modules.get(path.as_str()) else {
            continue;
        };
        // The last one of a name is the one that counts.
        let Some(class) = module.classes().iter().rfind(|c| c.name == name) else {
            continue;
        };
        for base in class.bases.iter().rev() {
            let mut found = Vec::new();
            find_class(&path, base, modules, &mut HashSet::new(), &mut found);
            todo.extend(found.pop());
        }
        out.push((path, class));
    }
    out
}

/// The tests that pytest runs for a class, each with the class it is written in; none if it isn't
/// collected.
fn runs(line: &Line, pytest: &python::Names) -> BTreeMap<String, Found> {
    let flag = line.iter().find(|(_, c)| c.on || c.off);
    if flag.is_some_and(|(_, c)| c.off) {
        return BTreeMap::new();
    }
    let mut out: BTreeMap<&String, Option<Found>> = BTreeMap::new();
    for (path, class) in line {
        for name in class.methods.iter().filter(|n| pytest.function(n)) {
            out.entry(name)
                .or_insert_with(|| Some((path.clone(), class.name.clone())));
        }
        for name in &class.dropped {
            out.entry(name).or_insert(None);
        }
    }
    let out = out.into_iter();
    out.filter_map(|(name, from)| Some((name.clone(), from?)))
        .collect()
}

impl Runners {
    fn new(
        files: &[ChangedFile],
        old: &Modules,
        new: &Modules,
        [old_classes, new_classes]: &[TestClasses; 2],
    ) -> Runners {
        let changed = files.iter().filter(|f| f.before != f.after);
        let changed: HashSet<&str> = changed.map(|f| f.path.as_str()).collect();
        // A class decorator that takes tests away, in a file the class only imports it from.
        let strips = changed.iter().filter(|p| python::test_code(p)).any(|p| {
            let sides = [old.get(p), new.get(p)].into_iter().flatten();
            let mut code = sides.filter(|m| m.may_skip()).filter_map(|m| m.code());
            code.any(|c| c.functions.values().any(|f| f.strips > 0))
        });
        let of = |classes: &TestClasses, modules: &Modules| {
            let mut out: BTreeMap<Found, BTreeMap<String, Found>> = BTreeMap::new();
            for (path, names) in classes {
                let Some(module) = modules.get(path) else {
                    continue;
                };
                let Ok(pytest) = python_names(path, files) else {
                    continue;
                };
                for class in module.classes().iter().filter(|c| !c.bases.is_empty()) {
                    if names.contains_key(&class.name) {
                        let line = line(path, &class.name, modules);
                        let tests = runs(&line, &pytest);
                        let key = (path.to_string(), class.name.clone());
                        out.insert(key, tests);
                    }
                }
            }
            out
        };
        let mut out = Runners::default();
        if changed.is_empty() {
            return out;
        }
        let (was, now) = (of(old_classes, old), of(new_classes, new));
        let written = |modules: &Modules, (path, class): &Found, test: &String| {
            let module = modules.get(path.as_str());
            module.is_some_and(|m| {
                let mut classes = m.classes().iter().filter(|c| c.name == *class);
                classes.any(|c| c.methods.contains(test))
            })
        };
        // The classes that run a test they didn't run before: one that was renamed or split.
        let mut taken: HashMap<(&Found, &String), usize> = HashMap::new();
        for (key, tests) in &now {
            for (test, from) in tests {
                if was.get(key).and_then(|t| t.get(test)) != Some(from) {
                    *taken.entry((from, test)).or_default() += 1;
                }
            }
        }
        for (key, tests) in &was {
            let after = now.get(key);
            let mut lost = Vec::new();
            for (test, from) in tests.iter().filter(|(_, from)| *from != key) {
                match after.and_then(|a| a.get(test)) {
                    Some(to) if to == from => {}
                    Some(to) => {
                        let id = |(path, class): &Found| (path.clone(), format!("{class}::{test}"));
                        out.replaced.insert([id(from), id(to)]);
                    }
                    // Gone where it was written: `deleted_tests` has it.
                    None if !written(new, from, test) => {}
                    None => match taken.get_mut(&(from, test)).filter(|n| **n > 0) {
                        Some(n) => *n -= 1,
                        None => {
                            let id = format!("{}::{test}", from.1);
                            lost.push((test.clone(), (from.0.clone(), id)));
                        }
                    },
                }
            }
            if !lost.is_empty() {
                let module = new.get(key.0.as_str());
                out.lost.push(rules::Lost {
                    path: key.0.clone(),
                    class: key.1.clone(),
                    tests: lost,
                    gone: !module.is_some_and(|m| m.defines_class(&key.1)),
                });
            }
        }
        // The skips around the inherited tests.
        let sides = [old, new].map(|modules| Helpers {
            modules,
            test_file: "",
            defines: |code, name| code.functions.contains_key(name),
        });
        for (key, tests) in &was {
            let Some(after) = now.get(key) else { continue };
            let still = tests
                .iter()
                .filter(|(test, from)| *from != key && after.get(*test) == Some(from));
            let still: Vec<&String> = still.map(|(test, _)| test).collect();
            let files = [old, new].map(|m| line(&key.0, &key.1, m));
            let mut files = files.iter().flatten();
            let touched = strips || files.any(|(path, _)| changed.contains(path.as_str()));
            if still.is_empty() || !touched {
                continue;
            }
            let skips: [BTreeMap<Found, rules::Skips>; 2] = [&sides[0], &sides[1]].map(|side| {
                Helpers {
                    test_file: &key.0,
                    ..*side
                }
                .skips_around(&key.0, &key.1)
                .into_iter()
                .map(|(place, (skips, conditions))| {
                    (
                        place,
                        rules::Skips {
                            skips,
                            conditions,
                            counted: false,
                        },
                    )
                })
                .collect()
            });
            if skips[0] == skips[1] {
                continue;
            }
            let file = key.0.rsplit('/').next().unwrap_or_default();
            for test in still {
                let [old, new] = skips.clone().map(|shared_skips| rules::Test {
                    path: key.0.clone(),
                    name: format!("{file}::{}::{test}", key.1),
                    shared_skips,
                    ..Default::default()
                });
                out.context.push((old, new));
            }
        }
        out
    }
}

/// `Inherited` before and after the change for every file that has any, and the test classes of
/// each test file on both sides.
fn inherited<'a>(
    files: &'a [ChangedFile],
    old: &Modules,
    new: &Modules,
) -> (HashMap<&'a str, [Inherited; 2]>, [TestClasses<'a>; 2]) {
    let mut tests = Vec::new();
    for f in files.iter().filter(|f| f.path.ends_with(".py")) {
        // A config that can't be read blocks in `python_versions`.
        if let Ok(names) = python_names(&f.path, files)
            && names.is_test_file(&f.path)
        {
            tests.push((f.path.as_str(), names));
        }
    }
    let side = |modules: &Modules| {
        let bases = on_every_core(&tests, |(path, pytest)| {
            let mut found = [HashMap::new(), HashMap::new()];
            if let Some(module) = modules.get(path) {
                let seen = &mut HashMap::new();
                found[0] = imported_test_classes(path, pytest, modules, seen, BASE_HOPS);
                found[1] = module.test_class_names(pytest, &found[0]);
            }
            found
        });
        let mut base_classes = Vec::new();
        let mut names = Vec::new();
        for ((path, _), [bases, all]) in tests.iter().zip(bases) {
            base_classes.push((*path, bases));
            names.push((*path, all));
        }
        let shared = shared_classes(&names, modules);
        (base_classes, shared, names)
    };
    let (old, new) = (side(old), side(new));
    let mut out: HashMap<&str, [Inherited; 2]> = HashMap::new();
    for (i, (base_classes, ..)) in [&old, &new].into_iter().enumerate() {
        for (path, bases) in base_classes {
            out.entry(path).or_default()[i].base_classes = bases.clone();
        }
    }
    for f in files {
        // A class only another file inherits counts on both sides if it does on one: whether
        // some file that wasn't read still inherits it can't be told.
        for (i, (own, other)) in [(&old.1, &new.1), (&new.1, &old.1)].into_iter().enumerate() {
            let mut shared = own.get(&f.path).cloned().unwrap_or_default();
            for (name, users) in other.get(&f.path).into_iter().flatten() {
                if users.elsewhere && !shared.contains_key(name) {
                    shared.insert(name.clone(), users.clone());
                }
            }
            if !shared.is_empty() {
                out.entry(&f.path).or_default()[i].shared = shared;
            }
        }
    }
    (out, [old.2, new.2])
}

/// The shared classes, by file, with a test that fewer of the test classes read so far run than
/// before the change.
pub fn less_used(files: &[ChangedFile]) -> BTreeMap<String, BTreeSet<String>> {
    let modules: [Modules; 2] = [
        unread_modules(files, |f| f.before.as_deref()),
        unread_modules(files, |f| f.after.as_deref()),
    ];
    // Most changes leave every class running what it ran, and then there's nothing to compare.
    let fewer = |f: &&ChangedFile| {
        let [old, new] = modules.each_ref().map(|m| m.get(f.path.as_str()));
        let (Some(old), Some(new)) = (old, new) else {
            return false;
        };
        let stops = |old: &python::Class| {
            let same = new.classes().iter().filter(|c| c.name == old.name);
            let less = |new: &python::Class| {
                (old.plain && !new.plain)
                    || (!old.off && new.off)
                    || (old.on && !new.on)
                    || new.dropped.iter().any(|name| !old.dropped.contains(name))
            };
            !old.bases.is_empty() && same.into_iter().any(less)
        };
        old.classes().iter().any(stops)
    };
    let mut less = BTreeMap::new();
    if !files
        .iter()
        .filter(|f| f.before != f.after)
        .any(|f| fewer(&f))
    {
        return less;
    }
    for (path, [old, new]) in inherited(files, &modules[0], &modules[1]).0 {
        for (class, new) in new.shared {
            let Some(old) = old.shared.get(&class) else {
                continue;
            };
            let own = modules[0].get(path).map_or(&[][..], |m| m.classes());
            let mut tests = own
                .iter()
                .filter(|c| c.name == class)
                .flat_map(|c| &c.methods);
            let less_now = old.sure && !new.sure
                || tests.any(|t| new.dropped.contains(t) && !old.dropped.contains(t));
            if less_now {
                let classes: &mut BTreeSet<String> = less.entry(path.to_string()).or_default();
                classes.insert(class);
            }
        }
    }
    less
}

/// What one version of a test file gets from the modules it imports.
#[derive(Default, PartialEq)]
struct Imported {
    /// The skips each imported name holds in the same version of its module.
    skips: HashMap<String, usize>,
    /// The imported names that are hollow assertion functions there.
    hollow: HashSet<String>,
    inherited: Inherited,
}

impl Imported {
    fn new(path: &str, inherited: Inherited, modules: &Modules, given: &GivenSkips) -> Imported {
        let mut found = Imported {
            inherited,
            ..Default::default()
        };
        // The file isn't there in this version.
        let Some(file) = modules.get(path) else {
            return found;
        };
        let mut get = |path: &str| modules.get(path).cloned();
        // A module that skips as it loads: one this file imports, or a package it is in.
        let loaded = file.imports().iter().flat_map(|i| {
            [i.module.clone(), i.as_module()]
                .into_iter()
                .flat_map(|m| python_module_paths(path, &m))
        });
        let packages = path
            .match_indices('/')
            .map(|(i, _)| format!("{}/__init__.py", &path[..i]));
        let whole: HashSet<String> = loaded.chain(packages).collect();
        let stops: usize = whole
            .iter()
            .filter_map(|p| modules.get(p.as_str()))
            .flat_map(|m| m.skips())
            .filter(|(name, _)| *name == python::WHOLE_MODULE)
            .map(|(_, skips)| skips)
            .sum();
        if stops > 0 {
            found.skips.insert(python::WHOLE_MODULE.to_string(), stops);
        }
        for import in file.imports().iter().filter(|i| !i.name.is_empty()) {
            let local = |name: &String| match import.name.as_str() {
                "*" => Some(name.clone()),
                _ => (import.name == *name).then(|| import.local.clone()),
            };
            for path in python_module_paths(path, &import.module) {
                let Some(module) = modules.get(path.as_str()) else {
                    continue;
                };
                for (name, skips) in given_skips(&path, &import.name, &mut get, given).iter() {
                    if let Some(local) = local(name) {
                        let entry = found.skips.entry(local).or_insert(0);
                        *entry = (*skips).max(*entry);
                    }
                }
                found.hollow.extend(module.hollow().filter_map(local));
            }
        }
        found
    }
}

/// The Python test code (`python::test_code`, or a test file by the project's own names) that
/// changed, or that leads to a change by an import or a conftest.py and names something that is
/// different now (`different`): only its tests can call such a helper.
fn touched<'a>(files: &'a [ChangedFile], old: &Modules<'a>, new: &Modules<'a>) -> HashSet<&'a str> {
    let is_code = |p: &str| {
        python::test_code(p) || python_names(p, files).is_ok_and(|names| names.is_test_file(p))
    };
    let differ = files.iter().filter(|f| f.before != f.after);
    let changed: HashSet<&str> = differ
        .map(|f| f.path.as_str())
        .filter(|p| p.ends_with(".py") && is_code(p))
        .collect();
    if changed.is_empty() {
        return changed;
    }
    let code: HashSet<&str> = files
        .iter()
        .map(|f| f.path.as_str())
        .filter(|p| p.ends_with(".py") && is_code(p))
        .collect();
    let sides = || {
        code.iter()
            .flat_map(|p| [(*p, old.get(p)), (*p, new.get(p))])
    };
    python::parse_all(sides().filter_map(|(_, module)| module));
    let mut importers: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut imported: HashMap<&str, Vec<&str>> = HashMap::new();
    for (path, module) in sides() {
        let imports = module.map_or(&[][..], |m| m.imports()).iter();
        let used = imports
            .flat_map(|i| [i.module.clone(), i.as_module()])
            .flat_map(|m| python_module_paths(path, &m))
            .chain(conftests(path));
        for module in used {
            if let Some(module) = code.get(module.as_str()) {
                importers.entry(module).or_default().push(path);
                imported.entry(path).or_default().push(module);
            }
        }
    }
    // The files by the changed ones they lead to: what changed in a file they don't lead to can't
    // reach them, and one common name (`__init__`) there would drag in every test.
    let mut leads: HashMap<&str, BTreeSet<&str>> = HashMap::new();
    for path in &changed {
        for importer in reach(&importers, importers.get(path).into_iter().flatten()) {
            leads.entry(importer).or_default().insert(path);
        }
    }
    let mut groups: BTreeMap<BTreeSet<&str>, Vec<&str>> = BTreeMap::new();
    for (path, changes) in leads {
        if !changed.contains(path) {
            groups.entry(changes).or_default().push(path);
        }
    }
    let mut out = changed;
    for group in groups.into_values() {
        // Not only what leads to a change: a base class or a conftest.py the test also uses can call
        // the changed method or fixture.
        let used = group.iter().filter_map(|p| imported.get(p)).flatten();
        let between = reach(&imported, used).into_iter();
        let between = between.map(|p| (p, [old.get(p).cloned(), new.get(p).cloned()]));
        let Some(names) = different(&between.collect()) else {
            out.extend(group);
            continue;
        };
        let kept = on_every_core(&group, |p| {
            new.get(p).is_some_and(|m| names_one(&m.source, &names))
        });
        let kept = group.into_iter().zip(kept).filter(|(_, kept)| *kept);
        out.extend(kept.map(|(path, _)| path));
    }
    out
}

/// `start` and every file they lead to in `next`.
fn reach<'a: 'b, 'b>(
    next: &HashMap<&'a str, Vec<&'a str>>,
    start: impl Iterator<Item = &'b &'a str>,
) -> HashSet<&'a str> {
    let mut todo: Vec<&str> = start.copied().collect();
    let mut out = HashSet::new();
    while let Some(path) = todo.pop() {
        if out.insert(path) {
            todo.extend(next.get(path).into_iter().flatten());
        }
    }
    out
}

/// Whether one of `names` stands in `text` as a whole word, in code, strings and comments alike.
fn names_one(text: &str, names: &HashSet<String>) -> bool {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .any(|word| names.contains(word))
}

/// The old and the new version of some Python files, by path.
pub(crate) type Versions<'a> = BTreeMap<&'a str, [Option<Arc<python::Module>>; 2]>;

/// The names in `files` that can mean something else to a test now: what is written differently,
/// and whatever names one of those, however deep. By name alone, which finds too many rather than
/// too few. None if a test can be affected without naming one.
pub(crate) fn different(files: &Versions) -> Option<HashSet<String>> {
    let last = |id: &str| id.rsplit("::").next().unwrap_or(id).to_string();
    let mut names: HashSet<String> = HashSet::new();
    let mut implicit: HashSet<&str> = SETUPS.iter().chain(TEARDOWNS).copied().collect();
    implicit.insert("__init_subclass__");
    let mut versions = Vec::new();
    for (path, [old, new]) in files {
        // A file that is new, gone or broken changes what an import finds.
        let (old, new) = (old.as_ref()?, new.as_ref()?);
        versions.push(old);
        let same = Arc::ptr_eq(old, new);
        let conftest = path.ends_with("conftest.py");
        // A base class can have an autouse fixture too.
        let autouse = [old, new].iter().any(|m| m.source.contains("autouse"));
        if same && !conftest && !autouse {
            continue;
        }
        let (a, b) = (old.code()?, new.code()?);
        let around = [a, b].into_iter().flat_map(|code| code.around.values());
        implicit.extend(around.flat_map(|a| a.fixtures.iter().map(String::as_str)));
        if same {
            continue;
        }
        versions.push(new);
        // What a conftest.py fakes for every test below it.
        if conftest && a.around.get("") != b.around.get("") {
            return None;
        }
        let text = |c: &python::Code, id: &String| c.functions.get(id).map(|f| f.text.clone());
        let ids = a.functions.keys().chain(b.functions.keys());
        let ids = ids.filter(|id| text(a, id) != text(b, id));
        // A test can reach a method that skips, or calls what does, by the name of its class alone
        // (`skippers`).
        let ids: Vec<&String> = ids.collect();
        let skips = |c: &python::Code, id| c.functions.get(id).map_or(0, |f| f.skips);
        let skipping = ids.iter().filter(|id| skips(a, **id) != skips(b, **id));
        let skipping: HashSet<String> = skipping.map(|id| last(id)).collect();
        for id in ids {
            names.insert(last(id));
            let text = [a, b].map(|c| c.functions.get(id).map_or("", |f| &f.text));
            if let Some((class, name)) = id.rsplit_once("::")
                && (skipping.contains(name) || text.iter().any(|t| names_one(t, &skipping)))
            {
                names.insert(last(class));
            }
        }
        let ids = a.classes.keys().chain(b.classes.keys());
        let ids = ids.filter(|id| a.classes.get(*id) != b.classes.get(*id));
        names.extend(ids.map(|id| last(id)));
        let ids = a.class_skips.keys().chain(b.class_skips.keys());
        let ids = ids.filter(|id| a.class_skips.get(*id) != b.class_skips.get(*id));
        names.extend(ids.map(|id| last(id)));
        let ids = a.sources.keys().chain(b.sources.keys());
        let ids = ids.filter(|id| a.sources.get(*id) != b.sources.get(*id));
        names.extend(ids.map(|id| last(id)));
        let hollow = |m: &python::Module| -> HashSet<String> { m.hollow().cloned().collect() };
        let differ = &hollow(old) ^ &hollow(new);
        names.extend(differ.iter().map(|n| n.trim_start_matches('.').to_string()));
        // The same one again changes nothing: only its last place counts.
        let imports = |m: &python::Module| {
            let mut all: Vec<[String; 3]> = Vec::new();
            for i in m.imports() {
                let import = [i.local.clone(), i.module.clone(), i.name.clone()];
                all.retain(|i| *i != import);
                all.push(import);
            }
            all
        };
        let (a, b) = (imports(old), imports(new));
        // Of `import *` and another import, the last one that has a name gives it.
        if a != b && a.iter().chain(&b).any(|[_, _, name]| name == "*") {
            return None;
        }
        // By the first part of the name, since `import a` and `import a.b` both give `a`.
        let by_local = |all: Vec<[String; 3]>| {
            let mut out: BTreeMap<String, Vec<[String; 3]>> = BTreeMap::new();
            for import in all {
                let first = import[0].split('.').next().unwrap_or_default();
                out.entry(first.to_string()).or_default().push(import);
            }
            out
        };
        let (a, b) = (by_local(a), by_local(b));
        let locals = a.keys().chain(b.keys());
        names.extend(locals.filter(|l| a.get(*l) != b.get(*l)).cloned());
    }
    let mut using = Vec::new();
    loop {
        let before = names.len();
        // Reading one is slow, and most name nothing that changed.
        versions.retain(|m| {
            let named = names_one(&m.source, &names);
            if named {
                using.push(*m);
            }
            !named
        });
        python::read_code(using.iter().copied());
        for module in &using {
            let code = module.code()?;
            let functions = code.functions.iter();
            let functions = functions.filter(|(_, f)| names_one(&f.text, &names));
            let functions = functions.map(|(id, _)| last(id));
            let classes = code.classes.iter();
            let classes = classes.filter(|(_, bases)| bases.iter().any(|b| names_one(b, &names)));
            let classes = classes.map(|(id, _)| last(id));
            let sources = code.sources.iter();
            let sources = sources.filter(|(_, s)| s.names().iter().any(|u| names_one(u, &names)));
            let sources = sources.map(|(id, _)| last(id));
            let imports = module.imports().iter();
            let imports = imports
                .filter(|i| names.contains(&i.name))
                .map(|i| i.local.clone());
            let renamed = code.renamed.iter();
            let renamed = renamed.filter(|(_, id)| names.contains(&last(id)));
            let renamed = renamed.map(|(name, _)| last(name));
            let more = functions
                .chain(classes)
                .chain(sources)
                .chain(imports)
                .chain(renamed);
            let more: Vec<String> = more.collect();
            names.extend(more);
        }
        if names.len() == before {
            break;
        }
    }
    // A name `names_one` cuts in two: Python allows a middle dot or a combining accent in one.
    let cut = |c: char| !c.is_ascii() && !c.is_alphanumeric();
    if names.iter().any(|name| name.contains(cut)) {
        return None;
    }
    // pytest and unittest run these for a test that doesn't name them.
    (!implicit.iter().any(|name| names.contains(*name))).then_some(names)
}

/// A function's file and its id there (`python::Code::functions`).
type Found = (String, String);

/// How many skips each function or class can make, under how many conditions.
type Skips = BTreeMap<Found, (usize, usize)>;

/// What a test checks, counting the functions it calls.
#[derive(Default)]
struct HelperChecks {
    checks: Vec<String>,
    /// How many of them are in functions called for a value (`data = load(x)`).
    guards: usize,
    /// How many are written in the test itself.
    direct: usize,
    /// How many are a `raise`.
    raises: usize,
    /// The calls named like an assertion whose function only raises.
    handed: Vec<String>,
    /// The functions it calls, as called, with how many each holds.
    helpers: Vec<(String, usize)>,
    /// The last part of the name of each, with its file and text.
    helper_code: Vec<(String, String, Arc<str>)>,
    /// Each check that is in a loop.
    rounds: Vec<rules::Rounds>,
    /// Each check that may not run.
    unsure: Vec<String>,
    /// The skips in those functions.
    skips: Skips,
    /// The id of the function that is followed now, and the size of the loops around the call to it.
    within: (String, rules::CaseSize),
}

/// The functions Python tests call for their checks, in one version of the files.
struct Helpers<'a> {
    modules: &'a Modules<'a>,
    /// The test file, whose own functions count whatever it is called. Others count only as
    /// test code (`python::test_code`), so not a library's `testing.py`.
    test_file: &'a str,
    /// Whether a module defines the name looked for.
    defines: fn(&python::Code, &str) -> bool,
}

impl<'a> Helpers<'a> {
    fn module(&self, path: &str) -> Option<(&'a python::Module, &'a python::Code)> {
        let module = self
            .modules
            .get(path)
            .filter(|_| path == self.test_file || python::test_code(path))?;
        // One that won't parse fails the test run on import.
        Some((module, module.code()?))
    }

    /// What a test checks, itself and in each function it calls that testguard can follow, with
    /// the names of those functions. Each function counts once however often it's called, and
    /// its assertions replace the call where the call is an assertion itself (`assert_ok(x)`),
    /// so moving assertions into a helper or back out keeps the count.
    fn checks(&self, path: &str, test: &python::PyTest) -> HelperChecks {
        let class = test.name.rsplit_once("::").map_or("", |(class, _)| class);
        let mut out = HelperChecks::default();
        let mut seen = HashMap::from([((path.to_string(), test.name.clone()), false)]);
        out.checks = self.expand(path, &test.func, (path, class), true, &mut seen, &mut out);
        out
    }

    fn expand(
        &self,
        path: &str,
        func: &python::Func,
        class: (&str, &str),
        checking: bool,
        seen: &mut HashMap<(String, String), bool>,
        out: &mut HelperChecks,
    ) -> Vec<String> {
        let sources = Helpers {
            defines: |code, name| code.sources.contains_key(name),
            ..*self
        };
        for (name, places) in self.skippers(path).iter() {
            if python::names(&func.text, name) {
                let places = places.iter().map(|(place, skips)| (place.clone(), *skips));
                out.skips.extend(places);
            }
        }
        let (of, within) = std::mem::take(&mut out.within);
        let rounds = |check: String, source: Option<&python::Source>| {
            let own = source.map(|s| sources.size(path, s, class));
            let own = own.unwrap_or_default();
            let mut all = within.clone();
            all.add(&own);
            // It is compared where the check moved, so nothing in it is written in one place.
            all.here = 0;
            rules::Rounds {
                path: path.to_string(),
                of: of.clone(),
                check,
                own,
                all,
            }
        };
        for (i, check) in func.checks.iter().enumerate() {
            if func.unsure.contains(&i) {
                out.unsure.push(check.clone());
            }
            let source = func.rounds.get(&i);
            if source.is_some() || within != rules::CaseSize::default() {
                out.rounds.push(rounds(check.clone(), source));
            }
        }
        let mut own: Vec<Option<&String>> = func.checks.iter().map(Some).collect();
        let mut more = Vec::new();
        // The calls made for their checks first, so a function called both ways counts as those.
        let (first, rest): (Vec<_>, Vec<_>) = func.calls.iter().partition(|c| c.checking);
        let mut parents = HashMap::new();
        for call in first.into_iter().chain(rest) {
            let found = match call.callee.rsplit_once('.') {
                Some(("super()", name)) => parents
                    .entry(name)
                    .or_insert_with(|| self.parent(path, &of, name, &func.text))
                    .clone(),
                _ => self.resolve(path, &call.callee, class),
            };
            let Some(found) = found else {
                continue;
            };
            let Some((module, helper)) = self
                .module(&found.0)
                .and_then(|(m, code)| Some((m, code.functions.get(&found.1)?)))
            else {
                continue;
            };
            let name = match found.1.rsplit_once("::") {
                Some((_, method)) => format!(".{method}"),
                None => found.1.clone(),
            };
            if call.rounds.is_some() && !helper.checks.is_empty() {
                let name = format!("{}()", python::last(&call.callee));
                out.rounds.push(rounds(name, call.rounds.as_ref()));
            }
            if let Some(&checks_nothing) = seen.get(&found) {
                if let Some(i) = call.check.filter(|_| checks_nothing) {
                    own[i] = None;
                }
                continue;
            }
            seen.insert(found.clone(), false);
            if helper.skips > 0 {
                out.skips
                    .insert(found.clone(), (helper.skips, helper.conditions));
            }
            let checking = checking && call.checking;
            let around = rounds(String::new(), call.rounds.as_ref()).all;
            let raised = out.raises;
            out.within = (found.1.clone(), around);
            let mut checks = self.expand(&found.0, helper, class, checking, seen, out);
            if call.inverted {
                checks = checks.iter().map(|c| format!("fails: {c}")).collect();
            }
            if call.unsure {
                out.unsure.extend(checks.iter().cloned());
            }
            out.helpers.push((call.callee.clone(), helper.checks.len()));
            let last = python::last(&call.callee).to_string();
            out.helper_code
                .push((last, found.0.clone(), helper.text.clone()));
            // `def assert_ok(x): pass`, with no override that checks anything either.
            let hollow = helper.noop || module.hollow().any(|h| *h == name);
            let checks_nothing = checks.is_empty() && hollow;
            if let Some(i) = call.check.filter(|_| checks_nothing || !checks.is_empty()) {
                let call = own[i].take();
                if !checks_nothing && out.raises - raised == checks.len() {
                    out.handed.extend(call.cloned());
                }
            }
            seen.insert(found, checks_nothing);
            more.extend(checks);
        }
        let own = own.into_iter().flatten().cloned();
        out.raises += func.raises;
        // The test's own come last, after those of everything it calls.
        out.direct = own.clone().count();
        if !checking {
            out.guards += out.direct;
        }
        own.chain(more).collect()
    }

    /// The calls whose crash fails the test, as written: its own and those of each function it
    /// calls that testguard can follow, which stand in for the first call to it.
    fn crashes(
        &self,
        path: &str,
        func: &python::Func,
        class: (&str, &str),
        seen: &mut HashSet<Found>,
        out: &mut Vec<String>,
    ) {
        for call in func.calls.iter().filter(|c| !c.caught) {
            let found = self.resolve(path, &call.callee, class);
            let helper = found.and_then(|found| {
                let (_, code) = self.module(&found.0)?;
                Some((code.functions.get(&found.1)?, found))
            });
            match helper {
                Some((helper, found)) if seen.insert(found.clone()) => {
                    self.crashes(&found.0, helper, class, seen, out);
                }
                _ if call.check.is_none() => out.push(call.callee.clone()),
                _ => {}
            }
        }
    }

    /// What runs around a test of `class` in `path` that asks for the fixtures `named`: those, the
    /// autouse ones, the setup and teardown methods, and the fixtures any of them asks for. With
    /// the names it can't follow (ADR 0055).
    fn around(
        &self,
        path: &str,
        class: &str,
        named: &[String],
        seen: &mut Surroundings,
    ) -> (Vec<Arc<rules::Around>>, HashSet<String>) {
        let (unread, given) = &*seen
            .file
            .get_or_insert_with(|| self.imported_fixtures(path));
        let classes = seen.classes.entry(class.to_string());
        let classes = &*classes.or_insert_with(|| self.ancestors(path, class));
        let mut unread: HashSet<String> = unread.iter().chain(&classes.1).cloned().collect();
        let implicit = seen.implicit.entry(class.to_string());
        let implicit = implicit.or_insert_with(|| {
            let mut names = self.implicit(path, class, &classes.0);
            names.extend(given.iter().cloned());
            names
        });
        let mut todo: Vec<String> = implicit.iter().chain(named).cloned().collect();
        let mut done: HashSet<String> = todo.iter().cloned().collect();
        let (mut out, mut places) = (Vec::new(), HashSet::new());
        while let Some(name) = todo.pop() {
            let key = (class.to_string(), name);
            if !seen.found.contains_key(&key) {
                let found = self.providers(path, class, &classes.0, &key.1);
                seen.found.insert(key.clone(), found);
            }
            let found = &seen.found[&key];
            if found.is_empty() && !SETUPS.contains(&&*key.1) && !TEARDOWNS.contains(&&*key.1) {
                unread.insert(key.1);
            }
            for around in found {
                if places.insert(Arc::as_ptr(around)) {
                    out.push(around.clone());
                }
                for name in &around.asks {
                    if done.insert(name.clone()) {
                        todo.push(name.clone());
                    }
                }
            }
        }
        (out, unread)
    }

    /// The functions that run for the fixture or setup method `name`, each with the fixtures it
    /// asks for: the nearest one, and the one it replaces if it asks for that or calls `super()`.
    fn providers(
        &self,
        path: &str,
        class: &str,
        classes: &[Found],
        name: &str,
    ) -> Vec<Arc<rules::Around>> {
        let method = METHODS.contains(&name);
        let ends = TEARDOWNS.contains(&name);
        let mut found: Vec<Found> = Vec::new();
        for (file, class) in classes {
            let Some((_, code)) = self.module(file) else {
                continue;
            };
            let id = format!("{class}::{name}");
            let id = code.renamed.get(&id).unwrap_or(&id);
            if code.functions.contains_key(id) {
                found.push((file.clone(), id.clone()));
            }
        }
        if !method {
            let mut files = vec![path.to_string()];
            if !SETUPS.contains(&name) && !ends {
                files.extend(conftests(path).into_iter().rev().filter(|c| c != path));
            }
            for file in files {
                let renamed = self.module(&file).and_then(|(_, c)| c.renamed.get(name));
                let renamed = renamed.map(|id| (file.clone(), id.clone()));
                found.extend(renamed.or_else(|| self.named(&file, name, &mut HashSet::new())));
            }
        }
        let mut out = Vec::new();
        for (file, id) in found {
            let Some(func) = self.module(&file).and_then(|(_, c)| c.functions.get(&id)) else {
                continue;
            };
            let runs = method || ends || SETUPS.contains(&name) || func.text.contains("fixture");
            if !runs {
                break;
            }
            let mut skips = Skips::new();
            if func.skips > 0 {
                skips.insert((file.clone(), id.clone()), (func.skips, func.conditions));
            }
            let mut checks = |func: &python::Func| {
                let seen = &mut HashMap::from([((file.clone(), id.clone()), false)]);
                let out = &mut HelperChecks::default();
                let checks = self.expand(&file, func, (path, class), true, seen, out);
                skips.append(&mut out.skips);
                checks
            };
            let mut before = checks(func);
            let after = match ends {
                true => std::mem::take(&mut before),
                false => func.late.as_deref().map_or(Vec::new(), checks),
            };
            // The checks after the test are among all of them too.
            let mut late: HashMap<&String, usize> = HashMap::new();
            after.iter().for_each(|c| *late.entry(c).or_default() += 1);
            before.retain(|c| match late.get_mut(c).filter(|n| **n > 0) {
                Some(n) => {
                    *n -= 1;
                    false
                }
                None => true,
            });
            let asks = func.fakes.fixtures.clone();
            let replaces = match method {
                true => {
                    func.text.contains("super(") || func.text.contains(&format!(".{name}(self"))
                }
                false => asks.iter().any(|a| a == name),
            };
            let owner = match method {
                true => id.rsplit("::").nth(1).unwrap_or(name),
                false => name,
            };
            let around = rules::Around {
                path: file.clone(),
                name: id.clone(),
                owner: owner.to_string(),
                before,
                after,
                wraps: self.wraps(&file, &id, (path, class)),
                asks,
                skips,
            };
            out.push(Arc::new(around));
            if !replaces {
                break;
            }
        }
        out
    }

    /// What the decorators of the function or class `id` in `path` check, and the context managers
    /// around its `yield`: before the test or after it, so a check there only softens a loss.
    fn wraps(&self, path: &str, id: &str, class: (&str, &str)) -> Vec<String> {
        let names = self.module(path).and_then(|(_, code)| code.wraps.get(id));
        let mut out = Vec::new();
        for name in names.into_iter().flatten() {
            // A function, or a class with `__exit__`.
            let exits = ["__exit__", "__aexit__"].into_iter();
            let exits = exits.filter_map(|m| self.method(path, name, m, &mut HashSet::new()));
            let found = self.resolve(path, name, class).into_iter().chain(exits);
            for (file, id) in found {
                let func = self.module(&file).and_then(|(_, c)| c.functions.get(&id));
                let seen = &mut HashMap::from([((file.clone(), id), false)]);
                out.extend(func.into_iter().flat_map(|func| {
                    self.expand(&file, func, class, true, seen, &mut Default::default())
                }));
            }
        }
        out
    }

    /// What `path` and the conftest.py files above it import: the names from code that isn't followed
    /// (`from paytesting import no_leaks`), and the autouse fixtures, which come along.
    fn imported_fixtures(&self, path: &str) -> (Vec<String>, Vec<String>) {
        let (mut unread, mut given) = (Vec::new(), Vec::new());
        for file in conftests(path).into_iter().chain([path.to_string()]) {
            let imports = self.module(&file).map_or(&[][..], |(m, _)| m.imports());
            for import in imports.iter().filter(|i| !i.name.is_empty()) {
                let mut paths = python_module_paths(&file, &import.module);
                paths.retain(|p| self.modules.contains_key(p.as_str()) && python::test_code(p));
                if paths.is_empty() && !python::in_standard_library(&import.module) {
                    unread.push(import.local.clone());
                }
                paths.retain(|p| self.modules[p.as_str()].source.contains("autouse"));
                for from in paths {
                    let around = self.module(&from).and_then(|(_, c)| c.around.get(""));
                    for fixture in around.into_iter().flat_map(|a| &a.fixtures) {
                        match import.name.as_str() {
                            "*" => given.push(fixture.clone()),
                            name if name == fixture => given.push(import.local.clone()),
                            _ => {}
                        }
                    }
                }
            }
        }
        (unread, given)
    }

    /// The names of what runs for every test of `class` in `path`, unasked.
    fn implicit(&self, path: &str, class: &str, classes: &[Found]) -> Vec<String> {
        let mut out: Vec<String> = SETUPS
            .iter()
            .chain(TEARDOWNS)
            .map(|n| n.to_string())
            .collect();
        let outer = class.match_indices("::").map(|(i, _)| &class[..i]);
        let mut scopes: Vec<Found> = outer
            .map(|c| (path.to_string(), format!("{c}::")))
            .collect();
        scopes.extend(classes.iter().map(|(p, c)| (p.clone(), format!("{c}::"))));
        let files = conftests(path).into_iter().chain([path.to_string()]);
        for file in files {
            scopes.push((file, String::new()));
        }
        for (file, scope) in scopes {
            let around = self.module(&file).and_then(|(_, c)| c.around.get(&scope));
            out.extend(around.into_iter().flat_map(|a| a.fixtures.iter().cloned()));
        }
        out
    }

    /// `class` of `path` and every class it extends, the nearest first, each with its file. With the
    /// names of the bases that testguard can't follow.
    fn ancestors(&self, path: &str, class: &str) -> (Vec<Found>, Vec<String>) {
        let (mut out, mut unread) = (Vec::new(), Vec::new());
        let mut seen = HashSet::new();
        let mut todo = vec![(path.to_string(), class.to_string())];
        while let Some((path, class)) = todo.pop() {
            if class.is_empty() || !seen.insert((path.clone(), class.clone())) {
                continue;
            }
            let Some((module, code)) = self.module(&path) else {
                continue;
            };
            if let Some(bases) = code.classes.get(&class) {
                todo.extend(bases.iter().rev().map(|b| (path.clone(), b.clone())));
                out.push((path, class));
                continue;
            }
            // Imported: `Base`, or `helpers.Base`.
            let mut from: Vec<(String, &str)> = passed_on(module.imports().iter().rev(), &class)
                .map(|(from, name)| (from.to_string(), name))
                .collect();
            if let Some((object, name)) = class.rsplit_once('.') {
                let imports = module.imports().iter().filter(|i| i.local == object);
                from.extend(imports.map(|i| (i.as_module(), name)));
            }
            let paths = from.iter().flat_map(|(from, name)| {
                let paths = self.modules.paths(&path, from).into_iter();
                paths.map(|p| (p, name.to_string()))
            });
            let paths: Vec<Found> = paths.filter(|(p, _)| self.module(p).is_some()).collect();
            let library = |(from, _): &(String, &str)| python::in_standard_library(from);
            if paths.is_empty() && !from.iter().any(library) {
                unread.push(python::last(&class).to_string());
            }
            todo.extend(paths);
        }
        (out, unread)
    }

    /// The skips around every test of `class` in `path`: of its module, its marks and what it runs
    /// before each test.
    fn skips_around(&self, path: &str, class: &str) -> Skips {
        let mut seen = Surroundings::default();
        let (around, _) = self.around(path, class, &[], &mut seen);
        let classes = &seen.classes[class].0;
        let mut out = self.class_skips(classes);
        let own = self
            .module(path)
            .and_then(|(_, code)| code.class_skips.get(class));
        let own = own.map_or(0, |(marks, collects)| {
            marks + usize::from(*collects == Some(false))
        });
        let module = self.modules.get(path).into_iter().flat_map(|m| m.skips());
        let module =
            module.filter(|(name, _)| matches!(name.as_str(), python::WHOLE_MODULE | "pytestmark"));
        let module: usize = module.map(|(_, skips)| skips).sum();
        if own + module > 0 {
            out.insert((path.to_string(), class.to_string()), (own + module, 0));
        }
        for around in around {
            out.extend(around.skips.iter().map(|(found, n)| (found.clone(), *n)));
        }
        out
    }

    /// The names in `path` that can skip a test which only mentions them: a class with a method that
    /// skips (a fake the code under test calls), an exception that is a `SkipTest`, a function that
    /// is handed on (`side_effect=refuse`), and what is made of one of these. Not a class with
    /// tests: what its tests call is followed (`expand`).
    ///
    /// Files can import each other in a circle, so each is read again until none of them changes.
    /// Stopping a circle where it was entered would let the answer depend on which file came first.
    fn skippers(&self, path: &str) -> Skippers {
        let cache = || self.modules.skippers.lock().expect("a lookup panicked");
        if let Some(found) = cache().get(path) {
            return found.clone();
        }
        let mut order = Vec::new();
        self.reach(path, &mut HashSet::new(), &mut order);
        let mut now: HashMap<String, Skippers> = HashMap::new();
        let mut stale: HashSet<&str> = order.iter().map(|(path, _)| path.as_str()).collect();
        while !stale.is_empty() {
            for (path, _) in &order {
                if !stale.remove(path.as_str()) {
                    continue;
                }
                let next = self.skippers_in(path, &now);
                if now.get(path).map_or(!next.is_empty(), |was| *was != next) {
                    let users = order.iter().filter(|(_, from)| from.contains(path));
                    stale.extend(users.map(|(user, _)| user.as_str()));
                }
                now.insert(path.clone(), next);
            }
        }
        let found = now.get(path).cloned().unwrap_or_default();
        cache().extend(now);
        found
    }

    /// The test code each import in `path` can come from.
    fn imported_code(&self, path: &str) -> Vec<(&'a python::Import, Vec<String>)> {
        let module: Option<&'a Arc<python::Module>> = self.modules.get(path);
        let imports = module.into_iter().flat_map(|m| m.imports());
        let from = imports.map(|import| {
            let from = match import.name.is_empty() {
                true => import.as_module(),
                false => import.module.clone(),
            };
            let mut paths = self.modules.paths(path, &from);
            paths.retain(|p| python::test_code(p));
            (import, paths)
        });
        from.collect()
    }

    /// `path` and the test code it leads to that isn't in the cache, each after what it imports, with
    /// the files it imports from.
    fn reach(
        &self,
        path: &str,
        seen: &mut HashSet<String>,
        order: &mut Vec<(String, HashSet<String>)>,
    ) {
        let known = |path: &str| {
            let cache = self.modules.skippers.lock().expect("a lookup panicked");
            cache.contains_key(path)
        };
        if !self.modules.contains_key(path) || known(path) || !seen.insert(path.to_string()) {
            return;
        }
        let from = self.imported_code(path).into_iter().flat_map(|(_, p)| p);
        let from: HashSet<String> = from.collect();
        for path in &from {
            self.reach(path, seen, order);
        }
        order.push((path.to_string(), from));
    }

    /// `skippers` of `path` alone, with those of what it imports in `now` or in the cache.
    fn skippers_in(&self, path: &str, now: &HashMap<String, Skippers>) -> Skippers {
        let names = python::names;
        let Some(module) = self.modules.get(path) else {
            return Skippers::default();
        };
        let mut out: BTreeMap<String, Skips> = BTreeMap::new();
        for (import, paths) in self.imported_code(path) {
            if python::skip_exception(&import.name) && import.local != import.name {
                let place = (path.to_string(), import.local.clone());
                out.insert(import.local.clone(), Skips::from([(place, (1, 0))]));
            }
            for from in &paths {
                let theirs = now.get(from).cloned().or_else(|| {
                    let cache = self.modules.skippers.lock().expect("a lookup panicked");
                    cache.get(from).cloned()
                });
                let theirs = theirs.unwrap_or_default();
                for (name, skips) in theirs.iter() {
                    let local = match import.name.as_str() {
                        "*" | "" => name,
                        theirs if theirs == name => &import.local,
                        _ => continue,
                    };
                    out.entry(local.clone()).or_default().extend(skips.clone());
                }
            }
        }
        if (module.may_skip() || !out.is_empty())
            && let Some((_, code)) = self.module(path)
        {
            let ids = code.functions.keys().filter_map(|id| id.rsplit_once("::"));
            let with_tests: HashSet<&str> = ids
                .filter(|(_, name)| name.trim_start_matches('_').starts_with("test"))
                .map(|(class, _)| class)
                .collect();
            for (id, f) in code.functions.iter().filter(|(_, f)| f.skips > 0) {
                let (class, name) = id.rsplit_once("::").unwrap_or(("", id));
                if !name.starts_with("test") && !with_tests.contains(class) {
                    let skips = out.entry(if class.is_empty() { name } else { class }.to_string());
                    let place = (path.to_string(), id.clone());
                    skips.or_default().insert(place, (f.skips, f.conditions));
                }
            }
            // Until nothing is added: the maps come in another order each run.
            let size = |out: &BTreeMap<String, Skips>| out.values().map(|s| s.len()).sum::<usize>();
            loop {
                let before = size(&out);
                for (class, bases) in &code.classes {
                    if bases.iter().any(|b| python::skip_exception(b)) {
                        let place = (path.to_string(), class.clone());
                        out.entry(class.clone()).or_default().insert(place, (1, 0));
                    }
                    let of_bases = bases.iter().filter_map(|b| out.get(python::last(b)));
                    let of_bases: Skips =
                        of_bases.flatten().map(|(p, s)| (p.clone(), *s)).collect();
                    if !of_bases.is_empty() {
                        out.entry(class.clone()).or_default().extend(of_bases);
                    }
                }
                // One that calls or hands on another: `def __init__(self): need_rates()`.
                for (id, f) in &code.functions {
                    let (class, name) = id.rsplit_once("::").unwrap_or(("", id));
                    let own = if class.is_empty() { name } else { class };
                    if name.starts_with("test") || with_tests.contains(class) {
                        continue;
                    }
                    let used = out.iter().filter(|(name, _)| names(&f.text, name));
                    let used: Skips = used.flat_map(|(_, s)| s.clone()).collect();
                    if !used.is_empty() {
                        out.entry(own.to_string()).or_default().extend(used);
                    }
                }
                // `gateway = FakeGateway()`, `MissingRow = SkipTest`, and for a class too.
                let functions = &code.functions;
                let given = code
                    .sources
                    .iter()
                    .filter(|(id, _)| !functions.contains_key(*id));
                for (id, source) in given {
                    let id = id.split_once("::").map_or(id.as_str(), |(class, _)| class);
                    let mut found = Skips::new();
                    for used in source.names() {
                        if python::skip_exception(used) {
                            found.insert((path.to_string(), id.to_string()), (1, 0));
                        }
                        let skips = out.get(python::last(used)).into_iter().flatten();
                        found.extend(skips.map(|(p, s)| (p.clone(), *s)));
                    }
                    if !found.is_empty() {
                        out.entry(id.to_string()).or_default().extend(found);
                    }
                }
                if size(&out) == before {
                    break;
                }
            }
        }
        Arc::new(out)
    }

    /// The skips a test gets from the classes its own extends, the nearest first in `classes`: their
    /// marks, a `__test__` that isn't `True`, an `__init_subclass__`, and a `run` that leaves tests
    /// out. And those of a decorator on any of them, its own class too.
    fn class_skips(&self, classes: &[Found]) -> Skips {
        let mut out = Skips::new();
        let mut collected = false;
        for (i, found) in classes.iter().enumerate() {
            let Some((_, code)) = self.module(&found.0) else {
                continue;
            };
            let (marks, collects) = code.class_skips.get(&found.1).copied().unwrap_or_default();
            let off = !collected && collects == Some(false);
            collected |= collects.is_some();
            if let Some(above) = code.above.get(&found.1) {
                let skippers = self.skippers(&found.0);
                for (name, skips) in skippers.iter() {
                    if python::names(above, name) {
                        out.extend(skips.clone());
                    }
                }
            }
            // A metaclass that takes a test out of what it makes.
            let bases = code.classes.get(&found.1).into_iter().flatten();
            for meta in bases.filter_map(|b| b.strip_prefix("metaclass=")) {
                for hook in ["__new__", "__init__", "__prepare__"] {
                    let by = self.method(&found.0, meta, hook, &mut HashSet::new());
                    let Some(by) = by else { continue };
                    let of = self.module(&by.0);
                    let f = of.and_then(|(_, code)| code.functions.get(&by.1));
                    if let Some(f) = f.filter(|f| f.strips > 0) {
                        out.insert(by, (f.strips, 0));
                    }
                }
            }
            for name in code.wraps.get(&found.1).into_iter().flatten() {
                let Some(by) = self.resolve(&found.0, name, ("", "")) else {
                    continue;
                };
                let of = self.module(&by.0);
                let f = of.and_then(|(_, code)| code.functions.get(&by.1));
                if let Some(f) = f.filter(|f| f.skips + f.strips > 0) {
                    out.insert(by, (f.skips + f.strips, f.conditions));
                }
            }
            // The class's own are in the count of its tests.
            if i == 0 {
                continue;
            }
            for name in python::RUNNERS {
                let id = format!("{}::{name}", found.1);
                if let Some(f) = code.functions.get(&id).filter(|f| f.skips > 0) {
                    out.insert((found.0.clone(), id), (f.skips, f.conditions));
                }
            }
            let id = format!("{}::__init_subclass__", found.1);
            let hook = code.functions.get(&id).map_or(0, |f| f.skips);
            let skips = marks + usize::from(off) + hook;
            if skips > 0 {
                out.insert(found.clone(), (skips, 0));
            }
        }
        out
    }

    /// The names in the calls of a test and of the functions it calls, and those that lead to a
    /// fake, each with how the fake is written (ADR 0052). `total` is a name anywhere in a call,
    /// `total.` one that a call starts with, and `import total` one that is imported too.
    fn fakes(
        &self,
        path: &str,
        test: &python::PyTest,
    ) -> (HashSet<String>, BTreeMap<String, String>) {
        let class = test.name.rsplit_once("::").map_or("", |(class, _)| class);
        let mut out = BTreeMap::new();
        // What is around it: its classes, the module and every conftest.py.
        let mut made: Vec<(&str, &str)> = Vec::new();
        // Those of the module only by its own names: looking in every module it imports from would
        // parse them all.
        let own = self.module(path).map(|(_, code)| &code.functions);
        let of_module = SETUPS[..3].iter().copied();
        let mut fixtures: Vec<&str> = of_module
            .filter(|name| own.is_some_and(|own| own.contains_key(*name)))
            .collect();
        if !class.is_empty() {
            fixtures.extend(&SETUPS[3..]);
        }
        let scopes = test.name.match_indices("::");
        let scopes = scopes.map(|(i, _)| (path.to_string(), &test.name[..i + 2]));
        let files = conftests(path).into_iter().chain([path.to_string()]);
        for (file, scope) in scopes.chain(files.map(|file| (file, ""))) {
            let around = self
                .module(&file)
                .and_then(|(_, code)| code.around.get(scope));
            if let Some(around) = around {
                // A test doesn't see the names of a conftest.py.
                add_fakes(around, file == path, &mut made, &mut out);
                if !scope.is_empty() {
                    // `cart = Mock()` in a class is `self.cart` in its tests.
                    let names = around.made.iter().filter_map(|fake| match fake {
                        fakes::Fake::Name(name) => Some((name.clone(), name.clone())),
                        fakes::Fake::Attribute(..) => None,
                    });
                    out.extend(names);
                }
                fixtures.extend(around.fixtures.iter().map(String::as_str));
            }
        }
        // The functions that run, and whether the test calls them itself.
        let mut todo = vec![(path.to_string(), &test.func, true)];
        let mut seen = HashSet::from([(path.to_string(), test.name.clone())]);
        let mut calls: BTreeSet<(String, &str)> = BTreeSet::new();
        let mut classes: HashSet<&str> = HashSet::new();
        let is_class = |name: &str| name.starts_with(char::is_uppercase);
        loop {
            if let Some((file, func, called)) = todo.pop() {
                add_fakes(
                    &func.fakes,
                    std::ptr::eq(func, &test.func),
                    &mut made,
                    &mut out,
                );
                fixtures.extend(func.fakes.fixtures.iter().map(String::as_str));
                for call in &func.calls {
                    classes.extend(call.callee.split('.').filter(|part| is_class(part)));
                    if called {
                        calls.insert((file.clone(), &call.callee));
                    }
                    // shortcut: a fixture's calls are followed in its own file, so nothing more is parsed, see brain/maps/blind-spots.md
                    let name = python::last(&call.callee);
                    let near = |(_, code): (_, &python::Code)| {
                        code.functions.contains_key(name)
                            || code.functions.contains_key(&format!("{class}::{name}"))
                    };
                    if (called || self.module(&file).is_some_and(near))
                        && let Some(found) = self.resolve(&file, &call.callee, (path, class))
                        && let Some((_, code)) = self.module(&found.0)
                        && let Some(helper) = code.functions.get(&found.1)
                        && seen.insert(found.clone())
                    {
                        todo.push((found.0, helper, called));
                    }
                }
            } else if let Some(name) = fixtures.pop() {
                let mut found = self.method(path, class, name, &mut HashSet::new());
                if !SETUPS[3..].contains(&name) {
                    found = found.or_else(|| self.resolve(path, name, (path, class)));
                }
                if let Some(found) = found
                    && let Some((_, code)) = self.module(&found.0)
                    && let Some(fixture) = code.functions.get(&found.1)
                    && seen.insert(found.clone())
                {
                    // `cart.total` of the fixture's own variable is that of the fixture's name.
                    for fake in &fixture.fakes.made {
                        if let fakes::Fake::Attribute(owner, attribute) = fake
                            && fixture.fakes.given.contains(owner)
                        {
                            made.push((name, attribute));
                        }
                    }
                    if fixture.fakes.gives {
                        out.insert(format!("{name}."), name.to_string());
                    }
                    todo.push((found.0, fixture, false));
                }
            } else {
                break;
            }
        }
        // A patch of `Session.get` says nothing about `client.get()` if no `Session` is made here.
        made.retain(|(owner, _)| {
            let owner = python::last(owner);
            !is_class(owner) || classes.contains(owner)
        });
        let mut names = HashSet::new();
        for (file, callee) in &calls {
            let real = self.imported_as(file, callee);
            for written in real.iter().map(String::as_str).chain([*callee]) {
                names.extend(written.split('.').map(str::to_string));
            }
            let head = callee.split('.').next().unwrap_or(callee);
            names.insert(format!("{head}."));
            if real.is_some() {
                names.insert(format!("import {head}"));
            }
            // `from tests import simple as pay`
            if callee.contains('.')
                && let Some(module) = self.imported_as(file, head)
                && python_module_paths(file, &module)
                    .iter()
                    .any(|p| python::test_code(p) && self.modules.get(p.as_str()).is_some())
            {
                out.insert(format!("import {head}"), head.to_string());
            }
            for (owner, name) in &made {
                if self.leads_to(file, callee, real.as_deref(), owner, name) {
                    out.insert(name.to_string(), format!("{owner}.{name}"));
                }
            }
        }
        // `total` or `Cart` defined in the tests, or a `FakeCart(Cart)` in the place of `Cart`.
        let doubles = Helpers {
            defines: |code, name| {
                code.functions.contains_key(name) || code.classes.contains_key(name)
            },
            ..*self
        };
        for (file, callee) in &calls {
            // Not the class in `Cart.load()`: following it can parse one more file.
            let fixture = test.func.fakes.fixtures.iter().any(|f| f == callee);
            if callee.contains('.') || fixture {
                continue;
            }
            let local = test.func.fakes.classes.iter().filter(|(c, _)| c == callee);
            let mut bases: Vec<(&str, &String)> = local.map(|(_, base)| (path, base)).collect();
            let found = doubles.named(file, callee, &mut HashSet::new());
            if let Some((file, name)) = &found {
                // Only in the place of an imported one: a variable can have the same name.
                out.insert(format!("import {callee}"), callee.to_string());
                let code = self.module(file).map(|(_, code)| code);
                let of_class = code.and_then(|c| c.classes.get(name)).into_iter().flatten();
                bases.extend(of_class.map(|base| (file.as_str(), base)));
            }
            for (file, base) in bases {
                let name = python::last(base);
                // A class of the tests that extends another one of theirs replaces no real code.
                if !names.contains(name) && doubles.named(file, base, &mut HashSet::new()).is_none()
                {
                    out.insert(name.to_string(), base.clone());
                }
            }
        }
        (names, out)
    }

    /// `name`, dotted or not, with the module it is imported from in `path`: `pay.total` for
    /// `total`. None if it isn't imported there.
    fn imported_as(&self, path: &str, name: &str) -> Option<String> {
        let (module, _) = self.module(path)?;
        let mut imports = module.imports().iter();
        let import = imports.rfind(|i| python::in_import(name, &i.local))?;
        Some(format!(
            "{}{}",
            import.as_module(),
            &name[import.local.len()..]
        ))
    }

    /// Whether `callee`, called in `path` and imported as `real`, runs a fake put in the place of
    /// `name` in `owner`. Not in another module that has the same name: a patch of
    /// `pay.requests.get` says nothing about `client.get()`.
    fn leads_to(
        &self,
        path: &str,
        callee: &str,
        real: Option<&str>,
        owner: &str,
        name: &str,
    ) -> bool {
        let written = real.unwrap_or(callee);
        if !written.contains(name) || real.is_some_and(python::in_standard_library) {
            return false;
        }
        let file = path.rsplit('/').next().and_then(|f| f.strip_suffix(".py"));
        let here = file == Some(python::last(owner));
        let mut start = 0;
        written.split('.').any(|part| {
            let before = written[..start].trim_end_matches('.');
            start += part.len() + 1;
            if part != name {
                return false;
            }
            if real.is_none() {
                let a_class = python::last(owner).starts_with(char::is_uppercase);
                return before == owner
                    || before.is_empty() && here
                    || a_class && callee != name && !matches!(before, "self" | "cls");
            }
            let full = self.imported_as(path, owner);
            let owner = full.as_deref().unwrap_or(owner);
            let top = |dotted: &str| dotted.split('.').next().map(str::to_string);
            // `from pay import total` can come from `pay.core`.
            python::last(before) == python::last(owner)
                || !callee.contains('.') && (here || top(before) == top(owner))
        })
    }

    /// The size of `source`, used in `path`, with that of everything it uses.
    fn size(&self, path: &str, source: &python::Source, class: (&str, &str)) -> rules::CaseSize {
        let mut out = rules::CaseSize {
            here: source.written().1,
            ..Default::default()
        };
        self.cases(
            path,
            source,
            class,
            false,
            &mut Default::default(),
            &mut out,
        );
        out
    }

    /// Adds that size to `out`. What makes cases and what only picks them (`picking`) are each
    /// followed once, apart, so the size doesn't depend on which of them comes first.
    fn cases(
        &self,
        path: &str,
        source: &python::Source,
        class: (&str, &str),
        picking: bool,
        seen: &mut [HashSet<Found>; 2],
        out: &mut rules::CaseSize,
    ) {
        out.entries = out.entries.saturating_add(source.entries);
        out.gates = out.gates.saturating_add(source.gates);
        out.other |= source.other;
        for name in &source.uses {
            let found = self.resolve(path, name, class);
            let Some(found) = found else {
                if !SAME_ROUNDS.contains(&name.as_str()) {
                    out.unknown.insert(name.clone());
                }
                continue;
            };
            if seen[usize::from(picking)].insert(found.clone())
                && let Some((_, code)) = self.module(&found.0)
                && let Some(source) = code.sources.get(&found.1)
            {
                self.cases(&found.0, source, class, picking, seen, out);
            }
        }
        for name in &source.picks {
            let mut size = rules::CaseSize::default();
            if let Some(found) = self.resolve(path, name, class)
                && seen[1].insert(found.clone())
                && let Some((_, code)) = self.module(&found.0)
                && let Some(source) = code.sources.get(&found.1)
            {
                self.cases(&found.0, source, class, true, seen, &mut size);
            }
            out.picked = out.picked.saturating_add(size.entries + size.picked);
            out.gates = out.gates.saturating_add(size.gates);
        }
        for args in &source.zips {
            let sizes = args.iter().map(|arg| {
                let mut size = rules::CaseSize::default();
                self.cases(path, arg, class, picking, seen, &mut size);
                size
            });
            let sizes: Vec<_> = sizes.collect();
            for size in &sizes {
                out.gates = out.gates.saturating_add(size.gates);
            }
            // The shortest one testguard can follow. No entries can also mean a string, or a
            // list counted before, but not for a name that comes first.
            let known = sizes.iter().enumerate().filter(|(i, s)| {
                s.unknown.is_empty() && (s.entries > 0 || *i == 0 && !args[0].uses.is_empty())
            });
            let shortest = known.map(|(_, s)| s).min_by_key(|s| s.entries);
            if let Some(size) = shortest.or(sizes.first()) {
                out.entries = out.entries.saturating_add(size.entries);
                out.other |= size.other;
                out.picked = out.picked.saturating_add(size.picked);
                out.unknown.extend(size.unknown.iter().cloned());
            }
        }
    }

    /// The file and id of the function `callee` names in `path`: a method of the test's own
    /// class or one it extends (`self.check`), a function of the module, an imported one, or a
    /// fixture in a conftest.py. By import and scope, never by name alone.
    fn resolve(&self, path: &str, callee: &str, class: (&str, &str)) -> Option<Found> {
        // Each lookup asks a module for a name once, so an import cycle ends.
        let seen = &mut HashSet::new();
        match callee.rsplit_once('.') {
            Some(("self" | "cls", name)) => self.method(class.0, class.1, name, seen),
            Some((object, name)) => {
                let (module, _) = self.module(path)?;
                let imported = module.imports().iter().rfind(|i| i.local == object)?;
                self.function(path, &imported.as_module(), name, seen)
            }
            None => self.named(path, callee, seen).or_else(|| {
                let mut conftests = conftests(path).into_iter().rev();
                conftests.find_map(|p| self.named(&p, callee, seen))
            }),
        }
    }

    /// The function `name` of the module `path` imports as `module`.
    fn function(
        &self,
        path: &str,
        module: &str,
        name: &str,
        seen: &mut HashSet<Found>,
    ) -> Option<Found> {
        for p in self.modules.paths(path, module) {
            if let Some(found) = self.named(&p, name, seen) {
                return Some(found);
            }
            // It gives the name in a way testguard can't follow (`check = partial(print)`).
            let module = self.modules.get(p.as_str());
            if self.modules.only_here.contains(p.as_str())
                && module.is_some_and(|m| !python::mentions(&m.source, name).is_empty())
            {
                return None;
            }
        }
        None
    }

    /// The function `name` is in `path`: its own, or one it imports, through any modules that
    /// only pass it on (a package's `__init__.py`).
    fn named(&self, path: &str, name: &str, seen: &mut HashSet<Found>) -> Option<Found> {
        let (module, code) = self.module(path)?;
        let found = (path.to_string(), name.to_string());
        if (self.defines)(code, name) {
            return Some(found);
        }
        if !seen.insert(found) {
            return None;
        }
        passed_on(module.imports().iter().rev(), name)
            .find_map(|(from, name)| self.function(path, from, name, seen))
    }

    /// The method that `super().name()` runs in the method `id` of `path`, whose text is `own`, if
    /// it gets the same values. Not of a setup or teardown, which `providers` follows.
    fn parent(&self, path: &str, id: &str, name: &str, own: &str) -> Option<Found> {
        if METHODS.contains(&name) {
            return None;
        }
        let (class, _) = id.rsplit_once("::")?;
        let (_, code) = self.module(path)?;
        let mut bases = code.classes.get(class)?.iter();
        let found = bases.find_map(|base| self.method(path, base, name, &mut HashSet::new()))?;
        let method = self.module(&found.0)?.1.functions.get(&found.1)?;
        python::hands_on(own, &method.text, name).then_some(found)
    }

    /// The method `name` of `class` in `path`, or of the first base class that has it.
    fn method(
        &self,
        path: &str,
        class: &str,
        name: &str,
        seen: &mut HashSet<Found>,
    ) -> Option<Found> {
        let (module, code) = self.module(path)?;
        let id = format!("{class}::{name}");
        if (self.defines)(code, &id) {
            return Some((path.to_string(), id));
        }
        if !seen.insert((path.to_string(), id)) {
            return None;
        }
        // Its bases, or the class itself where this module only passes it on.
        let itself = [class.to_string()];
        let bases = code.classes.get(class).map_or(&itself[..], |b| b);
        bases.iter().find_map(|base| {
            if code.classes.contains_key(base) {
                return self.method(path, base, name, seen);
            }
            // Python takes the first base that has it, so `class T(TestCase, Mixin)` gets
            // unittest's own, not a stub in `Mixin`. No file is read for that one.
            let mut from = passed_on(module.imports().iter().rev(), base);
            if (base == "unittest.TestCase" || from.next() == Some(("unittest", "TestCase")))
                && python::UNITTEST_ASSERTIONS.contains(&name)
            {
                return Some(Found::default());
            }
            // `helpers.Base`, or an imported `Base`.
            let from: Vec<(String, &str)> = match base.rsplit_once('.') {
                Some((object, base)) => {
                    let imports = module.imports().iter().filter(|i| i.local == object);
                    imports.map(|i| (i.as_module(), base)).collect()
                }
                None => passed_on(module.imports().iter().rev(), base)
                    .map(|(from, base)| (from.to_string(), base))
                    .collect(),
            };
            from.into_iter().find_map(|(from, base)| {
                let paths = self.modules.paths(path, &from);
                paths.iter().find_map(|p| self.method(p, base, name, seen))
            })
        })
    }
}

/// Builtins that make no cases of their own, only pass on those they are given.
const SAME_ROUNDS: &[&str] = &[
    "dict",
    "enumerate",
    "len",
    "list",
    "map",
    "reversed",
    "set",
    "sorted",
    "tuple",
];

/// What pytest and unittest run before a test: the first three belong to the module.
const SETUPS: &[&str] = &[
    "setUpModule",
    "setup_function",
    "setup_module",
    "setUp",
    "setUpClass",
    "asyncSetUp",
    "setup_class",
    "setup_method",
];

/// Those of `SETUPS` and `TEARDOWNS` that are methods of a test class.
const METHODS: &[&str] = &[
    "setUp",
    "setUpClass",
    "asyncSetUp",
    "setup_class",
    "setup_method",
    "tearDown",
    "tearDownClass",
    "asyncTearDown",
    "teardown_class",
    "teardown_method",
];

/// What they run after one: the first three belong to the module.
const TEARDOWNS: &[&str] = &[
    "tearDownModule",
    "teardown_function",
    "teardown_module",
    "tearDown",
    "tearDownClass",
    "asyncTearDown",
    "teardown_class",
    "teardown_method",
];

/// What runs around the tests of one file, found so far: many tests share it.
#[derive(Default)]
struct Surroundings {
    /// `Helpers::imported_fixtures` of the file.
    file: Option<(Vec<String>, Vec<String>)>,
    /// `Helpers::ancestors` of each class.
    classes: HashMap<String, (Vec<Found>, Vec<String>)>,
    /// `Helpers::implicit` of each class.
    implicit: HashMap<String, Vec<String>>,
    /// `Helpers::providers` of each class and name.
    found: HashMap<(String, String), Vec<Arc<rules::Around>>>,
}

/// What each conftest.py runs around every test below it, before and after: no test names an
/// autouse fixture, so none is read for one. One that is new or gone counts too: a check can move there.
fn shared_fixtures(
    files: &[ChangedFile],
    old: &Modules,
    new: &Modules,
    touched: &HashSet<&str>,
) -> Vec<(rules::Test, rules::Test)> {
    let conftests = files.iter().filter(|f| f.path.ends_with("conftest.py"));
    conftests
        .filter(|f| touched.contains(f.path.as_str()))
        .map(|f| {
            let [old, new] = [old, new].map(|modules| {
                let helpers = Helpers {
                    modules,
                    test_file: &f.path,
                    defines: |code, name| code.functions.contains_key(name),
                };
                let (around, unread) = helpers.around(&f.path, "", &[], &mut Default::default());
                rules::Test {
                    path: f.path.clone(),
                    around,
                    unread,
                    ..Default::default()
                }
            });
            (old, new)
        })
        .collect()
}

/// Sorts what `from` fakes: attributes into `made`, and names into `out` if the test sees them.
fn add_fakes<'f>(
    from: &'f fakes::Fakes,
    seen: bool,
    made: &mut Vec<(&'f str, &'f str)>,
    out: &mut BTreeMap<String, String>,
) {
    for fake in &from.made {
        match fake {
            fakes::Fake::Attribute(owner, name) => made.push((owner, name)),
            fakes::Fake::Name(name) if seen => {
                out.insert(format!("{name}."), name.clone());
            }
            fakes::Fake::Name(_) => {}
        }
    }
}

/// The modules `name` can come from by one of `imports`, with its name there.
fn passed_on<'a>(
    imports: impl Iterator<Item = &'a python::Import>,
    name: &'a str,
) -> impl Iterator<Item = (&'a str, &'a str)> {
    imports.filter_map(move |i| match i.name.as_str() {
        "" => None,
        "*" => Some((i.module.as_str(), name)),
        theirs => (i.local == name).then_some((i.module.as_str(), theirs)),
    })
}

/// One version of a module by its path.
type Get<'a> = &'a mut dyn FnMut(&str) -> Option<Arc<python::Module>>;

/// The answers of `given_skips` so far on one side, by module and name: many tests import the
/// same ones.
pub type GivenSkips = Mutex<HashMap<(String, String), Arc<HashMap<String, usize>>>>;

/// The skips that `from <the module at path> import <name>` brings in, by name: `name`'s own, or
/// for `*` every one it gives. A module that only passes a name on (`from app.a import need`) is
/// followed to the one it comes from, however far.
pub fn given_skips(
    path: &str,
    name: &str,
    get: Get,
    known: &GivenSkips,
) -> Arc<HashMap<String, usize>> {
    let key = (path.to_string(), name.to_string());
    if let Some(found) = known.lock().expect("a lookup panicked").get(&key) {
        return found.clone();
    }
    let mut found = HashMap::new();
    if name == "*" {
        let mut add = |name: &String, skips: usize| {
            let most = found.entry(name.clone()).or_insert(0);
            *most = skips.max(*most);
        };
        // Every module reached by `import *` alone, then the names each of them has.
        let mut todo = vec![path.to_string()];
        let mut seen = HashSet::new();
        while let Some(path) = todo.pop() {
            if !seen.insert(path.clone()) {
                continue;
            }
            let Some(module) = get(&path) else { continue };
            // A module that stops as it loads gives no name for it: `Imported` counts those.
            let named = module.skips().filter(|(n, _)| *n != python::WHOLE_MODULE);
            named.for_each(|(name, skips)| add(name, *skips));
            for import in module.imports().iter().filter(|i| !i.name.is_empty()) {
                let from = python_module_paths(&path, &import.module);
                if import.name == "*" {
                    todo.extend(from);
                } else if module
                    .imports_left(&import.local)
                    .any(|i| i.at == import.at)
                {
                    for from in from {
                        let given = given_skips(&from, &import.name, get, known);
                        given.values().for_each(|skips| add(&import.local, *skips));
                    }
                }
            }
        }
    } else {
        let skips = skips_of(path, name, get);
        if skips > 0 {
            found.insert(name.to_string(), skips);
        }
    }
    let found = Arc::new(found);
    let mut known = known.lock().expect("a lookup panicked");
    known.insert(key, found.clone());
    found
}

/// The skips `name` holds in the module at `path` or, if it only passes it on, where it comes from.
fn skips_of(path: &str, name: &str, get: Get) -> usize {
    // First by text alone: most names lead to no module that holds a skip, and parsing every
    // module on the way made a check up to twice as slow.
    let mut by_text = true;
    let start = (path.to_string(), name.to_string());
    let mut todo = vec![start.clone()];
    let mut seen = HashSet::new();
    let mut most = 0;
    while let Some((path, name)) = todo.pop() {
        if !seen.insert((path.clone(), name.clone())) {
            continue;
        }
        let Some(module) = get(&path) else { continue };
        let own = module.skips().find(|(n, _)| **n == name);
        let from: Vec<(&str, &str)> = match own {
            Some(_) if by_text => {
                by_text = false;
                seen.clear();
                todo = vec![start.clone()];
                continue;
            }
            Some((_, skips)) => {
                most = most.max(*skips);
                continue;
            }
            None if by_text => module.may_come_from(&name).collect(),
            None => passed_on(module.imports_left(&name), &name).collect(),
        };
        for (from, theirs) in from {
            let paths = python_module_paths(&path, from).into_iter();
            todo.extend(paths.map(|p| (p, theirs.to_string())));
        }
    }
    most
}

/// The conftest.py files whose fixtures `path` can use, the nearest last.
pub fn conftests(path: &str) -> Vec<String> {
    let mut out: Vec<String> = path
        .match_indices('/')
        .map(|(i, _)| format!("{}/conftest.py", &path[..i]))
        .collect();
    out.insert(0, "conftest.py".to_string());
    out
}

/// One version of a Python test file's tests. Each is named by its pytest node id with the
/// file (`test_pay.py::TestPay::test_refund`): Python tests are unique per file, while the
/// rules match tests by folder, as Go's packages are.
fn python_tests(
    f: &ChangedFile,
    tests: &Result<Vec<python::PyTest>, String>,
    version: &str,
    modules: &Modules,
    imported: &HashMap<String, usize>,
) -> PythonTests {
    let helpers = Helpers {
        modules,
        test_file: &f.path,
        defines: |code, name| code.functions.contains_key(name),
    };
    let sources = Helpers {
        defines: |code, name| code.sources.contains_key(name),
        ..helpers
    };
    let file = f.path.rsplit('/').next().unwrap_or(&f.path);
    let tests = tests.as_ref().map_err(|e| Finding {
        warn: false,
        path: f.path.clone(),
        message: format!(
            "the {version} version can't be parsed ({e}), so testguard can't tell \
             which tests changed and blocks. Fix the syntax so the file parses."
        ),
    })?;
    let mut seen = Surroundings::default();
    let mut around = |t: &python::PyTest| {
        let class = t.name.rsplit_once("::").map_or("", |(class, _)| class);
        let (around, unread) = helpers.around(&f.path, class, &t.func.fakes.fixtures, &mut seen);
        let mut skips = helpers.class_skips(&seen.classes[class].0);
        for around in &around {
            skips.extend(around.skips.iter().map(|(found, n)| (found.clone(), *n)));
        }
        let mut wraps = helpers.wraps(&f.path, &t.name, (&f.path, class));
        wraps.extend(helpers.wraps(&f.path, class, (&f.path, class)));
        (around, unread, wraps, skips)
    };
    // The test's own count has the skips of its class and module, whether it reaches them or not, and
    // of the names it imports. One it could reach before the change counts the same on both sides
    // there, so whether it does is asked here.
    let base = f.before.as_deref().map(python::module);
    let base = base.as_ref().and_then(|m| m.code());
    let skipped =
        |id: &String| base.is_some_and(|c| c.functions.get(id).is_some_and(|f| f.skips > 0));
    let counted = |test: &python::PyTest, (path, id): &Found| match id.rsplit_once("::") {
        _ if *path == f.path && skipped(id) => false,
        Some((class, _)) => *path == f.path && test.name.starts_with(&format!("{class}::")),
        None => *path == f.path || imported.contains_key(id),
    };
    Ok(tests
        .iter()
        .map(|t| {
            (
                helpers.checks(&f.path, t),
                helpers.fakes(&f.path, t),
                around(t),
                t,
            )
        })
        .map(|(found, (called, fakes), around, t)| rules::Test {
            called,
            fakes,
            path: f.path.clone(),
            build: String::new(),
            build_key: String::new(),
            name: format!("{file}::{}", t.name),
            body: t.body.clone(),
            assertions: found.checks.len(),
            checks: found.checks,
            guards: found.guards,
            direct: found.direct,
            raises: t.func.raises,
            handed: found.handed,
            helpers: found.helpers,
            helper_code: found.helper_code,
            rounds: found.rounds,
            unsure: found.unsure,
            code: t.func.text.clone(),
            around: around.0,
            unread: around.1,
            wraps: around.2,
            calls_itself: {
                let calls = t.func.calls.iter();
                calls.map(|c| python::last(&c.callee).to_string()).collect()
            },
            calls: {
                let class = t.name.rsplit_once("::").map_or("", |(class, _)| class);
                let mut calls = t.decorators.clone();
                let mut seen = HashSet::from([(f.path.clone(), t.name.clone())]);
                helpers.crashes(&f.path, &t.func, (&f.path, class), &mut seen, &mut calls);
                calls
            },
            skips: t.skips,
            own_skips: t.own_skips,
            module_skips: t.module_skips,
            runs: t.runs,
            shared_skips: {
                let mut skips = around.3;
                skips.extend(found.skips);
                let own = helpers.module(&f.path);
                let own = own.and_then(|(_, code)| code.functions.get(&t.name));
                if let Some(own) = own.filter(|own| own.skips > 0) {
                    let place = (f.path.clone(), t.name.clone());
                    skips.insert(place, (own.skips, own.conditions));
                }
                let skips = skips.into_iter().map(|(place, (skips, conditions))| {
                    let counted = counted(t, &place) || place.1 == t.name && place.0 == f.path;
                    let skips = rules::Skips {
                        skips,
                        conditions,
                        counted,
                    };
                    (place, skips)
                });
                skips.collect()
            },
            // Only helpers this change adds: an old one is in the base's count too.
            idle_skips: t
                .idle
                .iter()
                .filter(|(name, _)| {
                    let base = f.before.as_deref().unwrap_or_default();
                    python::mentions(base, name).is_empty()
                })
                .map(|(_, skips)| skips)
                .sum(),
            quiet_returns: 0,
            cases: t.cases,
            sources: t
                .sources
                .iter()
                .map(|s| {
                    let size = sources.size(&f.path, &s.source, ("", ""));
                    (s.names.clone(), s.literal, size)
                })
                .collect(),
            expected: t.expected.clone(),
            hard_skips: 0,
            reaches_run: true,
        })
        .collect())
}

/// `work` done on every job, in order. Each job goes to whichever core is free, so the longest
/// ones are best put first.
fn on_every_core<T: Sync, R: Send>(jobs: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut done: Vec<(usize, R)> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..cores.min(jobs.len()))
            .map(|_| {
                // Deeply nested code is walked recursively, and a thread's default 2 MB stack
                // is a quarter of what Linux gives the main thread.
                std::thread::Builder::new()
                    .stack_size(64 << 20)
                    .spawn_scoped(s, || {
                        let mut out = Vec::new();
                        loop {
                            let i = next.fetch_add(1, Ordering::Relaxed);
                            let Some(job) = jobs.get(i) else { return out };
                            out.push((i, work(job)));
                        }
                    })
                    .expect("could not start a parser thread")
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().expect("a parser thread panicked"))
            .collect()
    });
    done.sort_by_key(|&(i, _)| i);
    done.into_iter().map(|(_, result)| result).collect()
}

/// Both versions of every file, parsed, in input order. Parsing is most of a run and files
/// don't depend on each other, so each version is a job for whichever core is free, biggest
/// first, and a file that didn't change is parsed once (most context files, ADR 0019).
fn parse_all(files: &[&ChangedFile]) -> Vec<(ParseResult, ParseResult)> {
    let version = |i: usize, after: bool| {
        let f = files[i];
        match after {
            false => (f.before.as_deref(), "base"),
            true => (f.after.as_deref(), "changed"),
        }
    };
    let mut jobs: Vec<(usize, bool)> = Vec::new();
    for (i, f) in files.iter().enumerate() {
        jobs.push((i, false));
        if f.before != f.after {
            jobs.push((i, true));
        }
    }
    jobs.sort_by_key(|&(i, after)| std::cmp::Reverse(version(i, after).0.map_or(0, str::len)));

    let parsed = on_every_core(&jobs, |&(i, after)| {
        let (text, name) = version(i, after);
        parse_version(&files[i].path, text, name)
    });
    let mut done: Vec<((usize, bool), ParseResult)> = jobs.into_iter().zip(parsed).collect();

    // Back in input order, base before changed; an unchanged file's base stands for both.
    done.sort_by_key(|&(job, _)| job);
    let mut done = done.into_iter().map(|(_, parsed)| parsed);
    let mut pairs = Vec::new();
    for (i, f) in files.iter().enumerate() {
        let old = done.next().expect("a base job per file");
        let new = match (&old, f.before == f.after) {
            (_, false) => done.next().expect("a changed job per changed file"),
            (Ok(old), true) => Ok(old.clone()),
            (Err(_), true) => {
                let (text, name) = version(i, true);
                parse_version(&f.path, text, name)
            }
        };
        pairs.push((old, new));
    }
    pairs
}

/// One version of a file: `None` if it doesn't exist on that side, `Err` with a blocking
/// finding if it won't parse.
type ParseResult = Result<Option<Parsed>, Finding>;

/// One version of a test file, parsed.
#[derive(Clone)]
struct Parsed {
    path: String,
    build: String,
    build_key: String,
    file: parse::GoFile,
}

fn parse_version(path: &str, source: Option<&str>, version: &str) -> ParseResult {
    let Some(source) = source else {
        return Ok(None);
    };
    match parse::go_file(source, is_test_file(path)) {
        Ok(file) => Ok(Some(Parsed {
            path: path.to_string(),
            build: parse::build_constraints(path, source),
            build_key: parse::build_key(path, source),
            file,
        })),
        Err(e) => Err(Finding {
            warn: false,
            path: path.to_string(),
            message: format!(
                "the {version} version can't be parsed ({e}), so testguard can't tell \
                 which tests changed and blocks. Fix the syntax so the file parses."
            ),
        }),
    }
}

/// The tests in one side's parsed files. Whether a helper skips and whether a type is a
/// testify suite depend on other files and packages, so that is settled here.
fn tests_in(files: &[Parsed], modules: &[(String, String)]) -> Vec<rules::Test> {
    let helpers = skip_helpers(files, modules);
    let names = helper_names(&helpers);
    let mut tests = Vec::new();
    for file in files.iter().filter(|f| is_test_file(&f.path)) {
        let dir = rules::package(&file.path);
        let suites: Vec<&String> = files
            .iter()
            .filter(|f| rules::package(&f.path) == dir)
            .flat_map(|f| &f.file.suites)
            .collect();
        for t in &file.file.tests {
            if t.suite.as_ref().is_some_and(|s| !suites.contains(&s)) {
                continue;
            }
            // Calls to funcs that skip, each marked whether it skips for sure: the call
            // always runs and so does the helper's skip. A helper named like a skip that
            // testguard can't read is taken at its name.
            let helper_skips: Vec<bool> = t
                .helper_calls
                .iter()
                .filter_map(|(callee, hard, named)| {
                    let helper = if names.contains(callee.name.as_str()) {
                        resolve(file, callee, files, modules)
                    } else {
                        None
                    };
                    match (helper.and_then(|h| helpers.get(&h).copied()), named) {
                        (Some(helper_hard), _) => Some(*hard && helper_hard),
                        (None, true) => Some(*hard),
                        (None, false) => None,
                    }
                })
                .collect();
            tests.push(rules::Test {
                path: file.path.clone(),
                build: file.build.clone(),
                build_key: file.build_key.clone(),
                name: t.name.clone(),
                body: t.body.clone(),
                assertions: t.assertions,
                checks: Vec::new(),
                guards: 0,
                helper_code: Vec::new(),
                code: "".into(),
                calls_itself: HashSet::new(),
                direct: 0,
                raises: 0,
                handed: Vec::new(),
                helpers: Vec::new(),
                skips: t.skips + helper_skips.len(),
                module_skips: 0,
                runs: python::Runs::Surely,
                shared_skips: BTreeMap::new(),
                own_skips: 0,
                idle_skips: 0,
                quiet_returns: t.quiet_returns,
                cases: 0,
                sources: Vec::new(),
                rounds: Vec::new(),
                unsure: Vec::new(),
                calls: Vec::new(),
                called: HashSet::new(),
                fakes: BTreeMap::new(),
                around: Vec::new(),
                unread: HashSet::new(),
                wraps: Vec::new(),
                expected: Vec::new(),
                hard_skips: t.hard_skips + helper_skips.iter().filter(|hard| **hard).count(),
                reaches_run: t.reaches_run,
            });
        }
    }
    tests
}

/// Every func that skips whoever calls it, as `folder::name`: it makes a skip call, or calls
/// another such func, in any package (followed until nothing new turns up). The value says
/// whether it skips every time it runs: a skip, or a call to such a helper, outside any `if`,
/// loop or switch in it.
fn skip_helpers(files: &[Parsed], modules: &[(String, String)]) -> HashMap<String, bool> {
    let mut helpers: HashMap<String, bool> = HashMap::new();
    for f in files {
        for (name, hard) in &f.file.skippers {
            *helpers
                .entry(key(rules::package(&f.path), name))
                .or_default() |= hard;
        }
    }
    loop {
        let mut changed = false;
        let names = helper_names(&helpers);
        for file in files {
            for (caller, callee, call_hard) in &file.file.calls {
                if !names.contains(callee.name.as_str()) {
                    continue;
                }
                let Some(&callee_hard) = resolve(file, callee, files, modules)
                    .as_ref()
                    .and_then(|h| helpers.get(h))
                else {
                    continue;
                };
                let hard = *call_hard && callee_hard;
                let caller = key(rules::package(&file.path), caller);
                // New, or found to skip every time after all; `true` never goes back.
                let old = helpers.get(&caller).copied();
                if old != Some(true) && old != Some(hard) {
                    helpers.insert(caller, hard);
                    changed = true;
                }
            }
        }
        if !changed {
            return helpers;
        }
    }
}

/// The bare names of known helpers: a call to any other name can't reach one, so it isn't
/// resolved, which is most calls (`fmt.Sprintf`) and was a tenth of a run (ADR 0019).
fn helper_names(helpers: &HashMap<String, bool>) -> std::collections::HashSet<String> {
    helpers
        .keys()
        .filter_map(|k| k.rsplit_once("::").map(|(_, name)| name.to_string()))
        .collect()
}

/// A func's name with its folder, so two packages' `setup` funcs stay apart.
fn key(dir: &str, name: &str) -> String {
    format!("{dir}::{name}")
}

/// The `folder::name` a call in `file` reaches: its own folder for a plain call, the imported
/// package's folder (found through go.mod) for `pkg.Name(...)`. None if it leaves the repo.
fn resolve(
    file: &Parsed,
    callee: &parse::Callee,
    files: &[Parsed],
    modules: &[(String, String)],
) -> Option<String> {
    let Some(qualifier) = &callee.package else {
        return Some(key(rules::package(&file.path), &callee.name));
    };
    file.file.imports.iter().find_map(|(alias, path)| {
        let dir = parse::import_dir(path, modules)?;
        // Without an alias, an import is known by its package clause, not its folder name.
        let named = match alias {
            Some(alias) => alias == qualifier,
            None => files
                .iter()
                .any(|f| rules::package(&f.path) == dir && &f.file.package == qualifier),
        };
        named.then(|| key(&dir, &callee.name))
    })
}

/// The findings as plain text, one per line, warnings marked. Empty when there are none.
pub fn render(findings: &[Finding]) -> String {
    findings
        .iter()
        .map(|f| match f.warn {
            true => format!("{}: warning: {}\n", f.path, f.message),
            false => format!("{}: {}\n", f.path, f.message),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{ChangedFile, Versions, different, python, python_modules, touched};

    #[test]
    fn names_that_differ_and_what_names_them() {
        let base = "import pytest\nfrom a import load\nCASES = [1, 2]\n\
                    def make(): return 1\n\
                    def user(): return make()\n\
                    def other(): return load()\n\
                    class Base:\n    def check(self): assert self.x\n\
                    @pytest.fixture(autouse=True)\ndef always(): clean()\n\
                    def clean(): pass\n";
        let helpers = "from .conftest import user as given\nclass Pay(Base): pass\n\
                       def deep(): return given()\ndef idle(): return 1\n";
        let names = |old: &str, new: &str| {
            assert!(base.contains(old));
            let side = |text: &str| Some(python::module(text));
            let conftest = [side(base), side(&base.replace(old, new))];
            let files = [
                ("t/conftest.py", conftest),
                ("t/helpers.py", [side(helpers), side(helpers)]),
            ];
            let mut names: Vec<_> = different(&Versions::from(files))?.into_iter().collect();
            names.sort();
            Some(names.join(" "))
        };
        let is = |old, new, want: &str| assert_eq!(names(old, new).as_deref(), Some(want));
        is("def make", "def fresh(): return 2\ndef make", "fresh");
        is("import pytest", "import pytest\nimport pytest", "");
        // Through another function, an import under another name and another file.
        is("return 1", "return 2", "deep given make user");
        is("from a", "from b", "load other");
        is("[1, 2]", "[1]", "CASES");
        is("assert self.x", "pass", "check");
        is("class Base:", "class Base(Real):", "Base Pay");
        // Every test gets these without naming them.
        assert_eq!(names("def clean(): pass", "def clean(): run()"), None);
        assert_eq!(names("CASES", "pay = Mock()\nCASES"), None);
        assert_eq!(names("from a import load", "from a import *"), None);
        // `import *` and a named import that change places: the last one wins.
        let order = |text: &str| Some(python::module(text));
        let (a, b) = ("from a import *\n", "from b import x\n");
        let files = [(
            "t/h.py",
            [order(&format!("{a}{b}")), order(&format!("{b}{a}"))],
        )];
        assert_eq!(different(&Versions::from(files)), None);
        // It can't be read, or its name can't be found as a word: a middle dot, a combining accent.
        assert_eq!(names("return 1", "return ("), None);
        assert_eq!(names("def make", "def m\u{b7}x(): pass\ndef make"), None);
        assert_eq!(names("def make", "def e\u{301}x(): pass\ndef make"), None);
        is("def make", "def \u{e9}x(): pass\ndef make", "\u{e9}x");
    }

    /// `test_a` and `test_c` don't name what changed: `outer` asks for the inner `engine`, and `run`
    /// calls the `verify` of `Mid`. `test_d` names what changed only in the rig, which it can't reach.
    #[test]
    fn only_tests_that_lead_to_a_changed_name_are_touched() {
        let same = |path: &str, text: &str| (path.to_string(), text.to_string(), text.to_string());
        let edit = |path: &str, old: &str, new: &str| (path.to_string(), old.into(), new.into());
        let fixture = |name: &str, rest: &str| format!("@pytest.fixture\ndef {name}{rest}\n");
        let engine = fixture("engine", "(): assert 1 == one()");
        let mid =
            "from tests.base import Base\nclass Mid(Base):\n def verify(self): assert self.x\n";
        let rig = "class Rig:\n def __init__(self): self.x = 1\n";
        let files = [
            same(
                "tests/conftest.py",
                &fixture("outer", "(engine): return engine"),
            ),
            edit(
                "tests/a/conftest.py",
                &engine,
                &engine.replace("assert 1 == ", ""),
            ),
            same("tests/a/test_a.py", "def test_a(outer): assert outer\n"),
            same(
                "tests/a/test_idle.py",
                "def test_idle(): assert 1 + 1 == 2\n",
            ),
            same(
                "tests/base.py",
                "class Base:\n def run(self): self.verify()\n",
            ),
            edit("tests/mid.py", mid, &mid.replace("assert self.x", "pass")),
            same(
                "tests/test_c.py",
                "from tests.mid import Mid\ndef test_c(): Mid().run()\n",
            ),
            edit("tests/rig.py", rig, &rig.replace("= 1", "= 2")),
            same(
                "tests/test_rig.py",
                "from tests.rig import Rig\ndef test_r(): Rig.__init__(1)\n",
            ),
            same(
                "tests/test_d.py",
                "from tests.mid import Mid\ndef test_d(): Mid.__init__(1)\n",
            ),
        ]
        .map(|(path, before, after)| ChangedFile {
            path,
            before: Some(before),
            after: Some(after),
        });
        let old = python_modules(&files, |f| f.before.as_deref());
        let new = python_modules(&files, |f| f.after.as_deref());
        let mut found: Vec<_> = touched(&files, &old, &new).into_iter().collect();
        found.sort();
        let want = "tests/a/conftest.py tests/a/test_a.py tests/mid.py \
                    tests/rig.py tests/test_c.py tests/test_rig.py";
        assert_eq!(found.join(" "), want);
    }
}
