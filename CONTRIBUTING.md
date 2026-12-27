# Contributing

```bash
cargo test                                    # unit tests and the code of the docs
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo bench                                   # speed
cargo run --example tour                      # everything, in the terminal
```

Conformance, with a clone of the [hub](https://github.com/bodenberg/appdimens) next to this one:

```bash
cargo build --release -p appdimens-conformance
python3 ../appdimens/conformance/run.py -- target/release/appdimens-conformance
```

The crates in `toolkits/*` and the examples in `examples/gallery` and `examples/integrations/*` are separate projects, so
that their dependencies stay out of the crate. Run `cargo test` inside each one. On Linux they need
`pkg-config libwayland-dev libxkbcommon-dev libudev-dev libasound2-dev libfontconfig-dev`.

- The crate has no mandatory dependencies and no `unsafe` code. Both must stay so.
- The oldest supported compiler is in `rust-version` in `Cargo.toml`. The CI tests it.
- The math follows the [specification](https://github.com/bodenberg/appdimens/blob/main/conformance/SPEC.md). Propose a
  change to it in the hub first.
