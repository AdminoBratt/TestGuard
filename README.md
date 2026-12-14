# testguard

A fast, deterministic Rust CLI that stops AI coding agents from making tests pass by weakening the tests.

> Status: being built. Nothing runs yet; see the [roadmap](brain/maps/roadmap.md).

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

## Development

```bash
cargo test                                         # from M0 ticket 1
pip install -r requirements-dev.txt && python -m pytest -q   # brain checks
```

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your option.
