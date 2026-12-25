---
title: "ADR 0041: read each Python module once, and only if it can matter"
type: decision
tags: [note, agent-safety, rust]
aliases: [parse cache, Python speed, module memo]
created: 2026-12-22
updated: 2026-12-25
source: "[[2026-12-22-python-parse-cache]]"
status: seed
---

# ADR 0041: read each Python module once, and only if it can matter

Status: accepted.

## Context

On 33 full Python projects one check in ten took over 22 s and three passed 150 s
([[2026-12-22-full-repo-time]]). A Stop hook that slow is unusable, and one that times out lets
the change through. The same module was parsed up to 170 times, because every import path that
led to it read it again. With that fixed, profiling showed three more slow spots hidden behind
it: home-assistant still took over five minutes.

## Decision

- **One parse per text.** `python::module` keeps every module by its text, and one parse
  answers every question about it (imports, classes, skips, hollow assertion functions). The
  walks over imports visit each module once per hop count instead of once per path to it.
- **No parse when the text settles it.** A module with none of the words the skip queries look
  for holds no skip, and one without a `def assert...` or `def fail...` has no hollow
  assertion function. A test checks the word list against the queries.
- **Only follow what is used.** From a test file's imports, the walk goes on only through
  modules it takes a base class from (or that are test files themselves). When a changed helper
  has a common name (`const`, `utils`), the thousands of test files that mention the word are
  first narrowed to those whose `from` imports lead to a changed file, by text alone.
- **Look tests up instead of searching.** The rules paired old and new tests by scanning the
  whole list for each test; they now use a map, once for all rules. A test file whose text and
  imports are the same on both sides isn't compared at all.
- **Pytest configs are parsed once**, not three times per Python file.
- Parsing and reading use every core, through the same helper the Go files use
  ([[0019-hook-speed]]).

Extended the same day, after following helpers ([[0044-checks-in-helpers]]) and run-time cases
([[0045-shrinking-case-sources]]) had cost some of it back ([[2026-12-22-speed-round-2]]):

- **Leave out code whose text lacks the word.** Finding every `def` used to visit every node of
  the tree. Now the places of the word `def` are looked up first, and a branch without one is
  never entered, like using a book's index instead of leafing through it. The same goes for
  `class`, `return` and the skip words.
- **One parse for both questions.** The functions a test calls and the module's imports come out
  of the same parse, and an unchanged test file is read once instead of once per side.
- **A changed module that gives its importers the same skips, classes and assertion functions
  brings in no tests.** pandas' `series.py` mentions `skipna`, so every edit to it used to read
  hundreds of test files (`Module::same_for_importers`).
- **Finding the files that name a word is done inside testguard**, on every core, instead of by
  `git grep`, which tries every word on every line: a new Django release has thousands of words.
- **The helper search runs on every core**, biggest file first, and Python's queries compile in
  the background while git's answers are read.

Extended on 2026-12-23, for `conftest.py` edits ([[2026-12-23-fast-conftest-edits]]):

- **Compare a test file only if it names something that differs.** Before, every test file that
  could reach a changed helper file was compared, call by call. Now testguard first lists the
  names that differ (functions, classes, imports, case lists), adds whatever names one of those,
  through any number of files, and leaves out the test files that hold none of them. It is like
  recalling only the cars with the faulty part, not every car from the factory. The search is
  by word, comments and strings included.
- **Names spread through all test code, not only through what imports the changed file.** A base
  class that calls `self.verify` runs the changed `verify` of a subclass it never imports, and an outer
  conftest.py's fixture gets the `engine` an inner one overrides. The first version followed
  imports only and let both pass; the review of PR 129 found it.
- **Everything is compared as before when a name can't tell:** a file that is new, gone or
  broken, a changed import (its order too) in a file with an `import *`, a fake a conftest.py makes for every test, or a change that
  reaches an autouse fixture or a `setUp`, which run for tests that never name them.
- **The same list decides which importers of a helper file that mentions a skip are read at
  all.** Only the importers that lead to a changed file count, and they are found first: often
  there are none, and then no list is built ([[2026-12-23-search-after-reach]]). Building it can
  mean reading more helper files, so it stops, and all are read, once that takes more than a
  quarter as many files as there are such importers.
- **A test file is parsed once for its tests and its functions**, not twice, and a guessed module path with no
  file is looked for once per run.

Extended on 2026-12-25 ([[2026-12-25-names-by-reach]]):

- **A changed name counts only for the test files that can reach the file it changed in.** Before, one list of
  names held for the whole project, so an edited `__init__` in one helper brought in every test file
  that leads to *any* changed file and says `__init__`. Now the test files are grouped by the changed files they
  lead to, and each group gets its own list, made from every file that group can reach. That still holds the two
  cases that the review of PR 129 found: the test reaches both the base class and the subclass, and both conftest.py files.

Since [[0059-hash-what-testguard-reads]] the trees themselves are kept too, and git no longer compares every file by content.

Rust choices:

- **`static LazyLock<Mutex<HashMap<..>>>`** for the two memos: one shared table, made on first
  use, that only one thread touches at a time. Like a Go package variable with a
  `sync.Mutex` around a map. `check` stays pure ([[0004-pure-core-io-at-the-edges]]): the same
  text always gives the same answer, so remembering it can't change a verdict. The key is the
  whole text and not a hash, so no two files can be mixed up.
- **`Arc<Module>`** ("atomically reference counted"): several threads share one module with no
  copy, and it is freed when the last one lets go. Go and C# do this for every object.
- **`OnceLock`** inside a module: the parse runs the first time someone asks and never again,
  like Go's `sync.Once`. The table's lock isn't held while parsing, so cores don't wait.
- **64 MB stacks** for the worker threads, because walking deeply nested code is recursive and
  a thread gets 2 MB by default. The memory is only reserved, not used.

## Why

- Every part removes work whose answer was already known or never used, so no rule changes and
  no accuracy is traded for speed. A time budget, the other idea in the log, would have.
- The memo lives for one run. A cache on disk would be faster still, but it is a file an agent
  could edit.

## Consequences

- On the same 165 commits of 33 projects: **median 0.4 s, 90th percentile 1.6 s, slowest 4.4 s**,
  from 1.0 s, 22 s and over 150 s. With the files not yet in memory (a first run after a
  restart) it was 0.6 s, 2.3 s and 7.1 s. The old version did not finish the slowest two in 20 minutes.
- Exit code and findings are identical on all 165. For the two the old version never finished,
  the comparison is with a build that parses once but still reads every file the old one read.
- What is left is mostly real work: parsing the test files a changed helper reaches, and git
  comparing every file by content, which guards against edits hidden by a reset timestamp.
  On home-assistant that git step alone is most of the check.
- After the extension, on 403 small edits cut from releases of 31 projects: median 0.19 s to
  0.13 s, 90th percentile 0.64 s to 0.32 s, slowest 3.8 s to 1.2 s, which is faster than before
  the helper rules (0.14 s, 0.41 s, 1.7 s). On 52 whole releases: median 3.1 s to 0.7 s, slowest
  30 s to 8.8 s. Exit code and output are the same on all of them.
- An unchanged test file that is broken on both sides no longer blocks an edit to a source module
  it imports, unless that edit changes what the module gives its importers.
- A module two imports away from a changed test is no longer read unless a base class leads
  there, so a broken test file that far away no longer turns up by luck ([[blind-spots]]).
- After the 2026-12-23 extension an unused fixture added to pydantic-ai's `conftest.py` takes 1.6 s
  instead of 20 s, the same as any other edit there. Changing a helper that most of its tests
  use still takes about 15 s: those tests do have to be compared.
- After the 2026-12-25 extension music-assistant `90e315582` compares 31 test files instead of 1,014
  and takes 5.0 s instead of 11.9 s ([[2026-12-25-names-by-reach]]).

## In short

The slow checks came from asking the same question again for every path that led to it. Each
module is now read once, only if its text says it can matter, a test is compared only if it names
something that changed, and the verdicts are the same.

Related: [[0019-hook-speed]], [[0004-pure-core-io-at-the-edges]].
