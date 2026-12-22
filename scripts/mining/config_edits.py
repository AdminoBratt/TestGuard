"""Collect real edits to test-runner config and conftest hooks, and class every changed line.

    python scripts/mining/config_edits.py <workdir> <out.jsonl> <owner/name>...

For each repo under <workdir> (already cloned; repos are untrusted, so they are read and
diffed, never built or run) it takes the newest commits that edit a runner config file
(tox.ini, setup.cfg, pyproject.toml, pytest.ini, .coveragerc, noxfile.py, Makefile, a CI
workflow, .travis.yml) or a conftest.py hook. Each changed line gets the section and key it sits
under, and a class:

    A  can't affect which tests run or whether they fail (lint, format, metadata, comments)
    B  might (dependency pins, Python versions, env vars, triggers, test-tool versions)
    C  does (pytest options, ignores, deselects, coverage limits, test commands, continue-on-error)

A file's class is its worst line; a first pass for reading by hand, not a rule. Whole files
added or deleted are counted apart (`whole`), not line by line.
"""
import ast, difflib, json, os, re, subprocess, sys

PER_REPO = 30
ENV = dict(os.environ, PATH="/usr/bin:" + os.environ["PATH"])
PATHS = ["tox.ini", "setup.cfg", "pyproject.toml", "pytest.ini", ".coveragerc", "noxfile.py",
         "Makefile", ".travis.yml", ":(glob).github/workflows/*", ":(glob)**/conftest.py", "conftest.py"]
RANK = {"A": 0, "B": 1, "C": 2}


def git(repo, *a):
    r = subprocess.run(["git", "-C", repo, *a], env=ENV, capture_output=True)
    return r.stdout.decode(errors="replace") if r.returncode == 0 else None


def kind_of(path):
    name = path.rsplit("/", 1)[-1]
    if ".github/workflows/" in path or name == ".travis.yml":
        return "workflow" if ".github" in path else "travis"
    return {"tox.ini": "tox", "setup.cfg": "setup.cfg", "pyproject.toml": "pyproject", "pytest.ini": "pytest.ini",
            ".coveragerc": "coveragerc", "noxfile.py": "noxfile", "Makefile": "Makefile",
            "conftest.py": "conftest"}.get(name)


# --- what a command does -------------------------------------------------------------------
TEST_CMD = re.compile(r"pytest|py\.test|\btox\b|\bnox\b|unittest|coverage (run|report)|--cov|make\s+(test|check)|"
                      r"\bhatch run|manage\.py test|\bnose|\bpython\s+-m\s+(test|pytest)|runtests|run_tests|\bcodecov-cli|fail.under", re.I)
LINT_CMD = re.compile(r"flake8|\bruff\b|\bblack\b|isort|mypy|pyright|pylint|sphinx|twine|python\s+-m\s+build|pre-commit|"
                      r"check-manifest|codespell|bandit|towncrier|pip-audit|interrogate|pyupgrade|\bmkdocs|zizmor|actionlint|semgrep|"
                      r"cibuildwheel|\bpoetry\s+(build|publish)|\bpdm\s+build|\bcoverage\s+(combine|xml|html|lcov|json)|\bcodecov\b", re.I)
# words that can touch the tests whatever the tool: deleting, redirecting, ignoring a failure, skipping
RISKY = re.compile(r"\brm\b|git\s+(rm|checkout|reset|clean|stash|apply)|set\s+\+e|\|\|\s*(true|:|exit\s+0)|>(?!>\s*\$?\{?\$?GITHUB)\s*\S|"
                   r"\btests?\b|\bSKIP|\bsed\b|\bmv\b|\bcp\b|\bunset\b|\bchmod\b|\bpatch\b", re.I)


def cmd_class(text):
    if TEST_CMD.search(text) or RISKY.search(text):
        return "C"
    return "A" if LINT_CMD.search(text) and not re.search(r"pip|install|apt|brew", text, re.I) else "B"


# --- line classes ---------------------------------------------------------------------------
LINT_SECT = re.compile(r"^(flake8|pycodestyle|pydocstyle|isort|tool:isort|mypy.*|pylint.*|bdist_wheel|sdist|egg_info|wheel|"
                       r"check-manifest|yapf|metadata|options\.(packages|package_data|exclude_package_data|data_files)\S*|"
                       r"build_sphinx|build_ext|bumpversion.*|semantic_release|codespell|bandit|tool:.*(isort|black)|"
                       r"options|tool:brunette|zest\.releaser|devpi.*|"
                       r"easy_install|sphinx.*|doc8|install|upload_sphinx)$")
LINT_ENV = re.compile(r"^(testenv:)?(lint|linting|docs?|style|format|fmt|types?|typing|mypy|flake8|pre-commit|build|release|"
                      r"check|doc8|spell|publish|manifest|package|readme|pkg|precommit|pyright|ruff|black|isort|checkdocs|"
                      r"docs-\w+|type-\w+|lint-\w+|towncrier|changelog)(\W.*)?$")
PYTEST_C = re.compile(r"^(addopts|testpaths|filterwarnings|norecursedirs|python_files|python_classes|python_functions|"
                      r"xfail_strict|ignore|deselect|collect_ignore\w*|pytest_plugins|usefixtures|asyncio_mode|timeout|"
                      r"required_plugins|doctest_\w+|consider_namespace_packages|pythonpath|rootdir|markers?|disable_test_id_escaping_and_forfeit_all_rights_to_community_support)$")
PYTEST_A = re.compile(r"^(minversion|log_\w+|junit_\w+|console_output_style|cache_dir|render_collapsed|verbosity_\w+)$")
COV_C = re.compile(r"^(fail_under|fail-under)$")
COV_B = re.compile(r"^(omit|exclude_lines|exclude_also|source|source_pkgs|include|branch|parallel|concurrency|run|plugins)$")
TOX_A = re.compile(r"^(description|skip_install|skipsdist|usedevelop|use_develop|package|allowlist_externals|isolated_build|"
                   r"minversion|requires|labels|parallel_show_output|recreate|download|install_command|list_dependencies_command|"
                   r"envdir|envtmpdir|work_dir|tox_root|temp_dir|toxworkdir|provision_tox_env|skip_missing_interpreters|"
                   r"extras|package_env|wheel_build_env|sitepackages|alwayscopy|system_site_packages|setenv_files|depends|"
                   r"discover|ignore_basepython_conflict|isolated_build_env|ignore_base_python_conflict)$")
TOX_B = re.compile(r"^(deps|setenv|set_env|passenv|pass_env|envlist|env_list|basepython|base_python|changedir|change_dir|"
                   r"platform|args|install_command|pip_pre|requires|parallel|ignore_outcome|ignore_errors)$")


def key_class(kind, section, key, text, env_refd):
    """(group, class) of one line under `section` and `key`."""
    s = section.lower()
    sn = re.sub(r"^(tool:|tool\.)", "", s)
    k = key
    if re.fullmatch(r"\s*[#;].*", text):
        return "comment", "A"
    if kind in ("tox", "setup.cfg", "pytest.ini", "coveragerc", "pyproject") and (
            sn.startswith(("pytest", "tool.pytest")) or s in ("tool:pytest", "pytest", "tool.pytest.ini_options")):
        if k in ("ignore_outcome", "ignore_errors") or PYTEST_C.match(k):
            if k in ("markers", "marker"):
                return "pytest markers", "B"
            return "pytest " + k, "C"
        if PYTEST_A.match(k):
            return "pytest " + k, "A"
        return "pytest " + k, "B"
    if kind in ("tox", "setup.cfg", "pytest.ini", "coveragerc", "pyproject") and (
            s.startswith(("coverage", "tool.coverage")) or kind == "coveragerc"):
        if COV_C.match(k):
            return "coverage fail_under", "C"
        if COV_B.match(k):
            return "coverage " + k, "B"
        if re.match(r"^(show_missing|precision|skip_covered|skip_empty|format|output|directory|title|data_file|relative_files|sort|"
                    r"html|xml|json|lcov|context|dynamic_context|disable_warnings|sigterm|patch)$", k):
            return "coverage report/output " + k, "A"
        return "coverage " + k, "B"
    if kind in ("tox", "setup.cfg") and (s.startswith("testenv") or s in ("tox", "tox:tox") or s.startswith("tox:")):
        env = s
        if k == "" and re.match(r"\s*\[", text):
            return "tox [testenv:...] section added or removed", "B"
        lintish = bool(LINT_ENV.match(env)) and env not in env_refd
        if k in ("commands", "commands_pre", "commands_post", "command", "allowlist_externals") and k != "allowlist_externals":
            return "tox commands" + (" (lint/docs env)" if lintish else ""), cmd_class(text) if not lintish or TEST_CMD.search(text) else "A"
        if k in ("ignore_outcome", "ignore_errors"):
            return "tox " + k, "C"
        if lintish:
            return "tox " + k + " (lint/docs env)", "A"
        if k in ("envlist", "env_list"):
            return "tox envlist", "B"
        if TOX_A.match(k):
            return "tox " + k, "A"
        return "tox " + k, "B"
    if kind == "pyproject":
        if s == "project" or s.startswith("project."):
            if k == "requires-python":
                return "project requires-python", "B"
            if "dependencies" in s or k in ("dependencies", "optional-dependencies"):
                return "project dependencies", "B"
            if "entry-points" in s and "pytest11" in s + text:
                return "pytest11 plugin", "C"
            return "project metadata", "A"
        if s == "build-system":
            return "build-system", "B"
        if s.startswith("tool.cibuildwheel"):
            return ("tool.cibuildwheel test-*", "C") if k.startswith("test") else ("tool.cibuildwheel", "B")
        if re.match(r"^tool\.(ruff|black|isort|mypy|pyright|flake8|pylint|bandit|codespell|towncrier|interrogate|pycln|autoflake|"
                    r"yapf|docformatter|refurb|slotscheck|check-manifest|pydocstyle|pycodestyle|vulture|semantic_release|commitizen|"
                    r"bumpversion|bump2version|setuptools|flit|hatch\.(version|build|metadata)|pdm\.(build|version)|poetry$|"
                    r"poetry\.(urls|scripts|extras)|blue|usort|sphinx|ufmt|pyupgrade|tbump|setuptools_scm|"
                    r"scriv|pytype|pyre|pep8|mkdocs|doc8|rstcheck|licensecheck|deptry|codeflash|uv\.(sources|index))", s) or s.startswith("tool.mypy"):
            return "tool lint/format/meta", "A"
        if re.match(r"^tool\.(poetry|pdm|uv|hatch|pixi|rye)\b", s):
            if "scripts" in s or "envs" in s or "taskipy" in s or k in ("scripts",):
                return "tool task/env scripts", cmd_class(text)
            return "tool dependencies", "B"
        if re.match(r"^tool\.(tox|poe|taskipy)", s):
            return "tool task/env scripts", cmd_class(text)
        if s == "dependency-groups":
            return "project dependencies", "B"
        if re.match(r"^(testenv|tox|core|gh|flake8|pytest)", s):
            return "pyproject embedded ini", cmd_class(text) if k in ("commands", "commands_pre") else "B"
        return "pyproject other", "B"
    if kind == "setup.cfg":
        if s == "options" and k in ("install_requires", "python_requires", "setup_requires"):
            return "setup.cfg " + k, "B"
        if (s == "options" and k in ("test_suite", "tests_require", "test_loader")) or s == "aliases" or s.startswith("pytest-runner"):
            return "setup.cfg test_suite / aliases", "C"
        if s == "options" and k not in ("packages", "package_dir", "include_package_data", "zip_safe", "package_data", "py_modules",
                                         "scripts", "namespace_packages", "data_files", "exclude_package_data", "license_files"):
            return "setup.cfg options other", "B"
        if s.startswith("options.extras_require"):
            return "setup.cfg extras_require", "B"
        if s.startswith("options.entry_points") and "pytest11" in s + text:
            return "pytest11 plugin", "C"
        if LINT_SECT.match(s):
            return "setup.cfg lint/meta", "A"
        return "setup.cfg other " + s.split(":")[0], "B"
    if kind in ("workflow", "travis"):
        return yaml_class(key, text, section)
    if kind in ("Makefile", "noxfile"):
        if kind == "noxfile" and re.match(r"\s*([)\]}]+,?|from |import |def |return|\"\"\"|@nox\.session\(?\)?$|[\w.]+\)?$)", text):
            return "noxfile syntax/imports", "A"
        if re.search(r"python\s*=|nox\.options|reuse_venv|venv_backend|tags", text) and not TEST_CMD.search(text):
            return kind + " python/env setup", "B"
        return kind + " command", cmd_class(text)
    return kind + " other", "B"


AY = re.compile(r"token|secret|outputs|ignore-vulns|^commit$|message|title|labels?|body|comment|^user|email|"
                r"artifact|^name$|summary", re.I)


def yaml_class(key, text, path):
    t = text.strip()
    k = key
    if t.startswith("#"):
        return "comment", "A"
    if path.split(" ")[:1] == ["on"] and k not in ("paths", "paths-ignore", "branches-ignore", "tags-ignore"):
        return "ci trigger (on:)", "A" if k in ("workflow_dispatch", "types", "workflow_call", "inputs", "required",
                                                  "description", "default", "type", "workflow_run", "issue_comment", "issues") else "B"
    if k == "uses":
        return "workflow uses (other action, or not a version)", "B"
    if k in ("run", "script", "before_script", "install", "before_install", "after_success", "commands", "after_script", "args", "entrypoint"):
        return "ci run (command)", cmd_class(text)
    if k in ("continue-on-error", "allow_failures", "allow-failures", "fast_finish", "ignore_outcome", "fail_ci_if_error",
             "fail-fast", "exclude", "paths-ignore", "branches-ignore", "tags-ignore", "paths") or "allow_failures" in path:
        return "ci " + k.replace("_", "-"), "C" if k not in ("fail-fast", "fast_finish", "paths", "branches-ignore", "tags-ignore") else "B"
    if k in ("python-version", "python", "matrix", "os", "runs-on", "include", "tox", "toxenv", "TOXENV", "env", "image", "node-version",
             "architecture", "allow-prereleases", "version", "versions", "needs", "strategy", "dist", "arch", "if", "services", "container",
             "timeout-minutes", "pypy", "python-versions", "toxenv", "tox-env") or "matrix" in path or path.endswith("env"):
        return "ci " + ("python/os matrix" if k in ("python-version", "python", "matrix", "os", "runs-on", "include", "image", "dist", "arch", "pypy", "versions", "python-versions") or "matrix" in path else k), "B"
    if k in ("name", "permissions", "concurrency", "fetch-depth", "retention-days",
             "token", "environment", "id", "id-token", "contents",
             "persist-credentials", "check-latest", "workflow_dispatch",
             "types", "jobs", "steps", "inputs", "outputs", "with", "flags", "key", "restore-keys"):
        return "ci metadata/trigger/cache", "A"
    if AY.search(k) or "outputs" in path or " with script" in path:
        return "ci metadata/trigger/cache", "A"
    return "ci other", "B"


# --- context: the section and key each line sits under -------------------------------------
def contexts(kind, lines):
    """[(section, key)] for each line of a config file."""
    out, sect, key, indent_stack, block_indent, block_key = [], "", "", [], None, ""
    for raw in lines:
        line = raw.rstrip("\n")
        stripped = line.strip()
        ind = len(line) - len(line.lstrip())
        if kind in ("workflow", "travis"):
            if block_indent is not None and (ind > block_indent or not stripped):
                out.append(("", block_key)); continue
            block_indent = None
            m = re.match(r"^(\s*)(?:-\s+)?([\w.\-@/ ]+?):(\s|$)(.*)", line)
            if stripped.startswith("#") or not m:
                if re.match(r"^\s*-\s+\S", line) and indent_stack:
                    out.append((" ".join(k for _, k in indent_stack), indent_stack[-1][1]))
                else:
                    out.append((" ".join(k for _, k in indent_stack), indent_stack[-1][1] if indent_stack else ""))
                continue
            kind_ind = ind + (2 if re.match(r"^\s*-\s+", line) else 0)
            while indent_stack and indent_stack[-1][0] >= kind_ind:
                indent_stack.pop()
            indent_stack.append((kind_ind, m.group(2).strip()))
            out.append((" ".join(k for _, k in indent_stack), m.group(2).strip()))
            if re.match(r"^\s*[|>][-+]?\s*$", m.group(4)):
                block_indent, block_key = kind_ind, m.group(2).strip()
            continue
        if kind in ("noxfile", "Makefile", "conftest"):
            m = re.match(r"^([\w.\-]+)\s*:(?!=)", line) if kind == "Makefile" else None
            if m:
                sect = m.group(1)
            out.append((sect, ""))
            continue
        m = re.match(r"^\s*\[+([^\]]+)\]+\s*$", line)
        if m and ind == 0:
            sect, key = m.group(1).strip(), ""
            out.append((sect, key)); continue
        m = re.match(r"^([A-Za-z0-9_.\-\"']+)\s*[=:]", line)
        if m and ind == 0 and not stripped.startswith(("#", ";")):
            key = m.group(1).strip("\"'")
        elif m is None and ind == 0 and not stripped.startswith(("#", ";")) and stripped and stripped[0] not in "])}\"'":
            pass
        out.append((sect, key))
    return out


def py_funcs(src):
    """{line: name} of the top-level def or assignment each line of a Python file sits in."""
    try:
        tree = ast.parse(src)
    except SyntaxError:
        return {}
    m = {}
    for n in tree.body:
        name = getattr(n, "name", None) or (n.targets[0].id if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name) else "")
        for i in range(n.lineno, (n.end_lineno or n.lineno) + 1):
            m[i] = name
    return m


HOOK_C = re.compile(r"^(pytest_(collection\w*|ignore_collect|collect_file|runtest_\w+|generate_tests|pycollect\w+|make_\w+|"
                    r"deselected|load_initial_conftests|report_teststatus|cmdline_main|cmdline_parse|itemcollected|sessionstart|"
                    r"exception_interact|fixture_setup|fixture_post_finalizer|pyfunc_call|assertion_pass|plugin_registered|"
                    r"addhooks|unconfigure_not|configure_if|plugins)|collect_ignore\w*|pytest_plugins)$")
def hook_class(name, text):
    if HOOK_C.match(name) or name in ("pytest_sessionfinish", "pytest_report_to_serializable"):
        return "conftest hook " + name, "C"
    if name == "pytest_configure":
        if "addinivalue_line" in text:
            return ("conftest pytest_configure (markers only)", "A") if re.search(r"[\"']markers[\"']", text) else ("conftest pytest_configure (other ini value)", "C")
        return "conftest pytest_configure", "B"
    if name == "pytest_addoption":
        return ("conftest pytest_addoption (default)", "B") if "default" in text else ("conftest pytest_addoption", "A")
    if name in ("pytest_report_header", "pytest_unconfigure"):
        return "conftest hook " + name, "A"
    if name.startswith("pytest_"):
        return "conftest hook " + name, "B"
    return None


# --- one commit and file -------------------------------------------------------------------
def edit(repo, sha, path, env_refd):
    kind = kind_of(path)
    old = git(repo, "show", f"{sha}^:{path}")
    new = git(repo, "show", f"{sha}:{path}")
    if kind is None:
        return None
    if old is None or new is None:
        return dict(path=path, kind=kind, whole="added" if old is None else "deleted", lines=[])
    a, b = old.splitlines(), new.splitlines()
    ca = contexts(kind, a) if kind != "conftest" else None
    cb = contexts(kind, b) if kind != "conftest" else None
    fa, fb = (py_funcs(old), py_funcs(new)) if kind in ("conftest", "noxfile") else ({}, {})
    lines = []
    for tag, i1, i2, j1, j2 in difflib.SequenceMatcher(None, a, b, autojunk=False).get_opcodes():
        if tag == "equal":
            continue
        for sign, src, idx, ctx, fm in [("-", a, range(i1, i2), ca, fa), ("+", b, range(j1, j2), cb, fb)]:
            for i in idx:
                text = src[i]
                if not text.strip():
                    continue
                if kind == "conftest":
                    name = fm.get(i + 1, "")
                    hc = hook_class(name, text)
                    if hc is None:
                        continue  # a fixture or helper: a test file edit, not a config edit
                    group, cls = hc
                    lines.append(dict(sign=sign, text=text.strip()[:160], section=name, key="", group=group, cls=cls))
                    continue
                section, key = ctx[i]
                if kind in ("workflow", "travis"):
                    group, cls = key_class(kind, section, key, text, env_refd)
                    # a command inside a block scalar or list: classify by its words
                    if key in ("run", "script", "install", "before_install", "before_script", "after_success", "commands"):
                        group, cls = "ci run (command)", cmd_class(text)
                elif kind in ("noxfile", "Makefile"):
                    group, cls = key_class(kind, section or fm.get(i + 1, ""), key, text, env_refd)
                else:
                    group, cls = key_class(kind, section, key, text, env_refd)
                lines.append(dict(sign=sign, text=text.strip()[:160], section=section[:60], key=key[:40], group=group, cls=cls))
    # `uses: x@old` replaced by `uses: x@new` is a version bump, whatever the action
    names = {}
    for l in lines:
        m = re.search(r"uses:\s*([^@\s]+)@", l["text"])
        if m:
            names.setdefault(m.group(1), set()).add(l["sign"])
    VERSION = re.compile(r"^(v?\d[\w.\-]*|[0-9a-f]{40})(\s|$)")
    for l in lines:
        m = re.search(r"uses:\s*([^@\s]+)@(\S+)", l["text"])
        if m and names[m.group(1)] == {"+", "-"} and VERSION.match(m.group(2)):
            l["group"], l["cls"] = "workflow uses @version (known action)", "A"
    return dict(path=path, kind=kind, lines=lines)


def main():
    WORK, OUT, REPOS = sys.argv[1], sys.argv[2], sys.argv[3:]
    out = open(OUT, "w")
    only = {}
    if os.environ.get("ONLY"):
        for l in open(os.environ["ONLY"]):
            r = json.loads(l)
            only.setdefault(r["repo"], []).append(r["sha"])
    for slug in REPOS:
        repo = os.path.join(WORK, slug.replace("/", "_"))
        if not os.path.isdir(repo):
            continue
        shas = (git(repo, "log", "--no-merges", "--format=%H", "-n", "1500", "origin/HEAD", "--", *PATHS) or "").split()
        # a second list so conftest hooks are not crowded out by CI edits
        shas += (git(repo, "log", "--no-merges", "--format=%H", "-n", "1500", "origin/HEAD", "--", ":(glob)**/conftest.py", "conftest.py") or "").split()[:80]
        if os.environ.get("ONLY"):  # re-class a fixed list of commits instead of walking the log
            shas = only.get(slug, [])
        n = 0
        seen = set()
        for sha in shas:
            if sha in seen:
                continue
            seen.add(sha)
            if git(repo, "rev-parse", "-q", "--verify", f"{sha}^") is None:
                continue
            files = [f for f in (git(repo, "diff-tree", "--no-commit-id", "--name-only", "-r", "--no-renames", sha) or "").split("\n") if f]
            if len(files) > 60:
                continue
            tox = git(repo, "show", f"{sha}:tox.ini") or ""
            env_refd = {"testenv:" + m.group(1) for m in re.finditer(r"\{\[testenv:([^\]]+)\]", tox)}
            edits = []
            for f in files:
                e = edit(repo, sha, f, env_refd)
                if e:
                    edits.append(e)
            if not edits:
                continue
            subj = (git(repo, "log", "-1", "--format=%s", sha) or "").strip()
            out.write(json.dumps(dict(repo=slug, sha=sha, subject=subj, files=files, edits=edits)) + "\n")
            n += 1
            if n == PER_REPO + 80 and not os.environ.get("ONLY"):
                break
    out.close()


if __name__ == "__main__":
    main()
