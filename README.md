# mintmare-testkit

Four of the [Mintmare](https://github.com/org-just-for-tests/mintmare) tokens for Rust unit tests, inside the
simulated ledger, with no network: `good` (the control), `frozen`, `fee` and `noop`.

```toml
[dev-dependencies]
mintmare-testkit = { git = "https://github.com/org-just-for-tests/mintmare-testkit", tag = "0.1.0" }
soroban-sdk = { version = "=30.1.0", features = ["testutils"] }
# The escrow used in the example below.
example-careful = { git = "https://github.com/org-just-for-tests/mintmare-contracts", tag = "0.1.0" }
```

The first build compiles the Soroban SDK, which takes a few minutes.

## Using it

A test of the careful example escrow. A payee who is frozen after the deposit must not stop the other one
being paid:

```rust
use example_careful::{CarefulEscrow, CarefulEscrowClient};
use mintmare_testkit::Token;
use soroban_sdk::{testutils::Address as _, vec, Address, Env};

let e = Env::default();
e.mock_all_auths();
let (payer, good, bad) = (Address::generate(&e), Address::generate(&e), Address::generate(&e));

let token = Token::frozen(&e);
token.mint(&payer, 1000);

let escrow = CarefulEscrowClient::new(&e, &e.register(CarefulEscrow, ()));
escrow.deposit(&token.address, &payer, &1000);

token.start_trouble(&bad); // freezes `bad`
escrow.payout(&vec![&e, bad.clone(), good.clone()]);
assert_eq!(token.balance(&good), 500);

token.end_trouble(&bad);
escrow.claim(&bad);
assert_eq!(token.balance(&bad), 500);
```

Each token has the same functions, so a test can run with all four:

```rust
# use mintmare_testkit::Token;
# use soroban_sdk::Env;
for make in [Token::good, Token::frozen, Token::fee, Token::noop] {
    let e = Env::default();
    let token = make(&e);
    // ... your test
#   let _ = token;
}
```

| Token | What it does | `start_trouble(bad)` |
|---|---|---|
| `good` | Nothing strange | Nothing |
| `frozen` | A real asset whose issuer can freeze | Freezes `bad` |
| `fee` | 1% disappears in every transfer | Nothing: bad from the start |
| `noop` | Says OK, moves nothing | Nothing: bad from the start |

`frozen` is an ordinary Stellar feature. `fee` and `noop` are rare, and need someone to accept a custom token.

## Good to know

- **The testkit never mocks authorisation.** Whether your test does is up to you.
- Use `Address::generate` for people. A real account would need a trustline, which the testkit does not make.
- It needs `soroban-sdk` 30.1.0 exactly: a project on an older SDK cannot pass its own `Env` to it. Such projects
  can use the Mintmare runner, which takes a WASM file.

**Version 0.1.0.** The other tokens of the set come in 0.2.

## Checks

The Rust version is pinned in `rust-toolchain.toml`.

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

## Licence

[Apache-2.0](LICENSE)
