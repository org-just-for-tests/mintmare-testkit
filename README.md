# mintmare-testkit

The [Mintmare](https://github.com/org-just-for-tests/mintmare) tokens for Rust unit tests, inside the simulated
ledger, with no network.

```toml
[dev-dependencies]
mintmare-testkit = { git = "https://github.com/org-just-for-tests/mintmare-testkit", tag = "0.4.0" }
soroban-sdk = { version = "=30.1.0", features = ["testutils"] }
# The escrow used in the example below.
example-careful = { git = "https://github.com/org-just-for-tests/mintmare-contracts", tag = "0.4.0" }
```

The first build compiles the Soroban SDK, which takes a few minutes.

## Using it

A test of the careful example escrow. A payee who is frozen after the deposit must not stop the other one
being paid:

```rust
use example_careful::{CarefulEscrow, CarefulEscrowClient};
use mintmare_testkit::Token;
use soroban_sdk::{vec, Env};

let e = Env::default();
e.mock_all_auths();
let token = Token::frozen(&e);
let (payer, good, bad) = (token.account(), token.account(), token.bad_account());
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

Write `Token::notrust` in place of `Token::frozen` and the same test covers a payee who never opted in.

Each token has the same functions, so one test can run with all of them:

```rust
# use mintmare_testkit::Token;
# use soroban_sdk::Env;
for make in [
    Token::good,
    Token::notrust,
    Token::frozen,
    Token::clawback,
    Token::gated,
    Token::fee,
    Token::noop,
    Token::trap,
    Token::liar,
    Token::grows,
] {
    let e = Env::default();
    let token = make(&e);
    let bad = token.bad_account();
    // deposit into your contract here
    token.start_trouble(&bad);
    token.claw_back(&token.account()); // pass your contract's address
    token.grow(&token.account()); // and here
    // pay out here
    token.end_trouble(&bad);
}
let e = Env::default();
let cents_free = Token::decimals(&e, 0); // and 18
# let _ = cents_free;
```

| Token | What it does | The trouble |
|---|---|---|
| `good` | Nothing strange | None |
| `notrust` | A payee has not opted in | `bad_account` has no trustline until `end_trouble` |
| `frozen` | The issuer can freeze | `start_trouble(bad)` freezes `bad` |
| `clawback` | The issuer can take tokens back | `claw_back(contract)` takes 40% |
| `gated` | The issuer must approve holders | Your contract is not approved, so a deposit fails |
| `fee` | 1% disappears in every transfer | Bad from the start |
| `noop` | Says OK, moves nothing | Bad from the start |
| `decimals(places)` | A normal token with 0 or 18 decimals | Only the number of decimals |
| `trap` | Works, then crashes | Every transfer fails between `start_trouble` and `end_trouble` |
| `liar` | Works, then lies | Transfers move nothing between `start_trouble` and `end_trouble` |
| `grows` | Balances grow on their own | `grow(contract)` adds 10% |

`notrust`, `frozen`, `clawback` and `gated` are ordinary Stellar features. `fee`, `noop`, `trap`, `liar` and `grows` are rare, and
need someone to accept a custom token.

For a very large deposit, use `Token::decimals(&e, 18)` and mint `10_i128.pow(35)`: that no longer fits in an `i128`
once multiplied by basis points.

## Good to know

- **Make people with `token.account()`**, and the one in trouble with `token.bad_account()`. `Address::generate`
  gives a contract address, which needs no trustline, so it cannot show `notrust`, and `gated` will not mint to it.
- **The testkit never mocks authorisation.** Whether your test does is up to you.
- It needs `soroban-sdk` 30.1.0 exactly: a project on an older SDK cannot pass its own `Env` to it. Such projects
  can use the Mintmare runner, which takes a WASM file.

**Version 0.4.0.**

## Checks

The Rust version is pinned in `rust-toolchain.toml`.

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

## Licence

[Apache-2.0](LICENSE)
