# Publishing

Nothing is published yet. Publishing is a decision of the owner of the project.

## Before the crate is published

```toml
[dependencies]
appdimens = { git = "https://github.com/bodenberg/appdimens-rust" }
```

Add `rev = "…"` to stay on one commit.

## crates.io

The workflow [`release.yml`](../.github/workflows/release.yml) runs the whole CI and then publishes. It starts with the tag
`v<version>`, or by hand on [its page](https://github.com/bodenberg/appdimens-rust/actions/workflows/release.yml). By hand
it only checks, unless it runs on the tag with "Publish" on.

The same run then publishes the companion crates of `toolkits/`, each with the version in its own `Cargo.toml`. A version
that is already on crates.io is skipped, so raise it only when that crate changes.

**The first version needs a key**, because crates.io cannot trust a workflow for a crate that does not exist yet:

1. Sign in to [crates.io](https://crates.io) with GitHub and confirm the e-mail in the settings of the account.
2. Create a [token](https://crates.io/settings/tokens) with the scope `publish-new` only, the crates `appdimens*` and an
   expiration of a few days.
3. Paste it as `CARGO_REGISTRY_TOKEN` in the [secrets of this repository](https://github.com/bodenberg/appdimens-rust/settings/secrets/actions).
   Never put it in a file, a chat or a log.

**The next versions need no key.** After the first one, open the settings of each crate on crates.io, "Trusted
Publishing", and add owner `bodenberg`, repository `appdimens-rust`, workflow `release.yml`, no environment. Then delete the secret and
revoke the token: the workflow uses the secret while it exists.

## Each release

1. In a pull request, raise the version in `Cargo.toml`, run `cargo check` to update `Cargo.lock`, and give the version
   its date in `CHANGELOG.md`. In the first one, also change the install sections of the README, of
   `docs/INTEGRATIONS.md`, of `LLMS.txt` and of the skill to `cargo add appdimens`.
2. Merge it with the CI green, and create the tag `v<version>` on `main`.

A published version cannot be replaced. The documentation appears at <https://docs.rs/appdimens> by itself some minutes
later.
