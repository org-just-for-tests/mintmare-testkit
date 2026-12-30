use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn the_simulated_ledger_starts() {
    let e = Env::default();
    assert_ne!(Address::generate(&e), Address::generate(&e));
}
