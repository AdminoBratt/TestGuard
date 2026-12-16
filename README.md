# testguard

A fast, deterministic Rust CLI that stops AI coding agents from making tests pass by weakening the tests.

> Status: early. `testguard check` catches deleted Go tests, dropped assertions, new skips and
> edits to protected files (CI, test runner config, Claude Code settings, `testguard.toml`);
> the Claude Code hook is next. See the [roadmap](brain/maps/roadmap.md).

AI coding agents are rewarded for "tests pass", and sometimes they get there by deleting
tests, removing assertions, adding skips or editing test config instead of fixing the code.
testguard compares the test code against the base branch with a real parser and fixed rules,
and blocks the agent from finishing if a test was weakened. No LLM inside, so it can't be
argued with. Only a human can approve a legitimate test change.

- What we're building: [brain/maps/product-vision.md](brain/maps/product-vision.md)
- The plan and its status: [brain/maps/roadmap.md](brain/maps/roadmap.md)
- Why it's built this way: [brain/decisions/](brain/decisions/)
- Notes, decisions and logs live in [`brain/`](brain/index.md), an Obsidian vault
  ([setup](docs/SECOND_BRAIN.md))

## Usage

```bash
cargo build --release
testguard check            # compare the working tree with the merge base of main
testguard check develop    # or with another base branch
```

It prints one line per weakened test or edited protected file and exits 1, exits 0 when nothing was weakened, and
exits 2 (which also blocks) when it can't check, for example when a test file doesn't parse.

## Development

```bash
cargo test                                         # the crate and the fixture suite
pip install -r requirements-dev.txt && python -m pytest -q   # brain checks
```

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your option.
