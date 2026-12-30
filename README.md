# mintmare-testkit

The [Mintmare](../../../mintmare) tokens for Rust unit tests, with no network.

Needs `soroban-sdk` 30.1.0: a project on an older SDK cannot pass its own `Env` to it. Such projects
can use the Mintmare runner, which takes a WASM file.

**Status: Milestone 0.** There is nothing to use yet. The first behaviours arrive in Milestone 5b.

## Checks

The Rust version is pinned in `rust-toolchain.toml`.

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

## Licence

[Apache-2.0](LICENSE)
