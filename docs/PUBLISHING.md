# Publishing

Nothing is published yet. Publishing is a decision of the owner of the project.

## Before the crate is published

```toml
[dependencies]
appdimens = { git = "https://github.com/bodenberg/appdimens-rust" }
```

Add `rev = "…"` to stay on one commit.

## crates.io

1. Merge into `main` with the CI green. The version is in `Cargo.toml`, and `CHANGELOG.md` says what is in it.
2. Check the name: <https://crates.io/crates/appdimens> must be free or yours. crates.io never gives a version back, so a
   published version cannot be replaced.
3. Run `cargo publish --dry-run`, then `cargo login` and `cargo publish`.
4. Create the tag `v3.3.0`.

The documentation appears at <https://docs.rs/appdimens> by itself some minutes later. After that, change the install
sections of the README, of `docs/INTEGRATIONS.md` and of the skill to `cargo add appdimens`.
