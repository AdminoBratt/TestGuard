//! Parses Go test files with tree-sitter. Pure: text in, tests out.

use tree_sitter::{Parser, Query, QueryCursor, StreamingIterator};

/// What a Go test looks like, as tree-sitter patterns (ADR 0003). Baked into the binary.
const GO_TESTS: &str = include_str!("../queries/go/tests.scm");
/// What counts as an assertion inside a Go test.
const GO_ASSERTIONS: &str = include_str!("../queries/go/assertions.scm");
/// What counts as skipping a Go test.
const GO_SKIPS: &str = include_str!("../queries/go/skips.scm");

/// One test function found in a file.
pub struct TestFn {
    pub name: String,
    /// The source text of the body, `{ ... }`, used to spot a pure rename.
    pub body: String,
    /// How many assertion calls the body makes, subtests included.
    pub assertions: usize,
    /// How many skip calls the body makes, subtests included.
    pub skips: usize,
}

/// Lists the test functions in one Go file.
/// Any syntax error is an `Err`: testguard does not guess about code it can't read (ADR 0001).
pub fn go_tests(source: &str) -> Result<Vec<TestFn>, String> {
    let language = tree_sitter_go::LANGUAGE.into();
    let mut parser = Parser::new();
    parser.set_language(&language).map_err(|e| e.to_string())?;
    let tree = parser.parse(source, None).ok_or("the parser gave up")?;
    if tree.root_node().has_error() {
        return Err("it has a syntax error".to_string());
    }

    let query = Query::new(&language, GO_TESTS).map_err(|e| e.to_string())?;
    let assertions = Query::new(&language, GO_ASSERTIONS).map_err(|e| e.to_string())?;
    let skips = Query::new(&language, GO_SKIPS).map_err(|e| e.to_string())?;
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&query, tree.root_node(), source.as_bytes());
    let mut tests = Vec::new();
    while let Some(m) = matches.next() {
        // Captures come in source order, and a func's name always comes before its body.
        let text = |i: usize| source[m.captures()[i].node.byte_range()].to_string();
        let body = m.captures()[1].node;
        // How many times a query matches inside the body.
        let count = |q: &Query| {
            let mut inner = QueryCursor::new();
            let mut calls = inner.matches(q, body, source.as_bytes());
            let mut n = 0;
            while calls.next().is_some() {
                n += 1;
            }
            n
        };
        tests.push(TestFn {
            name: text(0),
            body: text(1),
            assertions: count(&assertions),
            skips: count(&skips),
        });
    }
    Ok(tests)
}

/// Every GOOS and GOARCH a file name suffix can select (from Go's `go/build/syslist.go`).
const GOOS: &[&str] = &[
    "aix",
    "android",
    "darwin",
    "dragonfly",
    "freebsd",
    "hurd",
    "illumos",
    "ios",
    "js",
    "linux",
    "nacl",
    "netbsd",
    "openbsd",
    "plan9",
    "solaris",
    "wasip1",
    "windows",
    "zos",
];
const GOARCH: &[&str] = &[
    "386",
    "amd64",
    "amd64p32",
    "arm",
    "armbe",
    "arm64",
    "arm64be",
    "loong64",
    "mips",
    "mipsle",
    "mips64",
    "mips64le",
    "mips64p32",
    "mips64p32le",
    "ppc",
    "ppc64",
    "ppc64le",
    "riscv",
    "riscv64",
    "s390",
    "s390x",
    "sparc",
    "sparc64",
    "wasm",
];

/// The build constraints a Go file is compiled under, as one string: the `_GOOS`/`_GOARCH`
/// file name suffix plus any `//go:build` or `// +build` lines above `package`.
/// Empty means "every build". Two files with different strings can each define the same test.
/// shortcut: compares the text, so `//go:build linux` and a `_linux` suffix count as different builds and a move between them blocks, normalize the expressions if that shows up in the dataset
pub fn build_constraints(path: &str, source: &str) -> String {
    // Go's rule: ignore the name up to the first `_`, drop a trailing `_test`, then look at
    // the last one or two parts (`_linux`, `_amd64`, `_linux_amd64`).
    let file = path.rsplit('/').next().unwrap_or(path);
    let stem = file.strip_suffix(".go").unwrap_or(file);
    let mut parts: Vec<&str> = stem.split('_').skip(1).collect();
    if parts.last() == Some(&"test") {
        parts.pop();
    }
    let n = parts.len();
    let suffix = if n >= 2 && GOOS.contains(&parts[n - 2]) && GOARCH.contains(&parts[n - 1]) {
        format!("_{}_{}", parts[n - 2], parts[n - 1])
    } else if n >= 1 && (GOOS.contains(&parts[n - 1]) || GOARCH.contains(&parts[n - 1])) {
        format!("_{}", parts[n - 1])
    } else {
        String::new()
    };

    let mut constraints = vec![suffix];
    for line in source.lines().map(str::trim) {
        if line.starts_with("package ") {
            break;
        }
        if line.starts_with("//go:build") || line.starts_with("// +build") {
            constraints.push(line.to_string());
        }
    }
    constraints.retain(|c| !c.is_empty());
    constraints.join(" ")
}

#[cfg(test)]
mod tests {
    use super::build_constraints;

    #[test]
    fn build_constraints_follow_gos_file_name_rule() {
        assert_eq!(build_constraints("a/refund_test.go", ""), "");
        assert_eq!(build_constraints("a/linux_test.go", ""), ""); // the part before `_` is ignored
        assert_eq!(build_constraints("a/refund_linux_test.go", ""), "_linux");
        assert_eq!(
            build_constraints("a/refund_linux_arm64_test.go", ""),
            "_linux_arm64"
        );
        assert_eq!(build_constraints("a/refund_amd64_test.go", ""), "_amd64");
        let tagged = "// Copyright\n//go:build integration\n\npackage a\n//go:build x\n";
        assert_eq!(
            build_constraints("a/refund_windows_test.go", tagged),
            "_windows //go:build integration"
        );
    }
}
