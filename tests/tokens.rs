//! Each token is bad in exactly one way, and the testkit leaves authorisation alone.
use mintmare_testkit::Token;
use soroban_sdk::{testutils::Address as _, token::TokenClient, xdr::ScErrorType, Address, Env};

fn two(e: &Env) -> (Address, Address) {
    (Address::generate(e), Address::generate(e))
}

/// The error number a transfer ends with, if it fails.
fn send(e: &Env, token: &Token, from: &Address, to: &Address, amount: i128) -> Option<u32> {
    match TokenClient::new(e, &token.address).try_transfer(from, to, &amount) {
        Ok(_) => None,
        Err(Ok(error)) if error.is_type(ScErrorType::Contract) => Some(error.get_code()),
        Err(other) => panic!("unexpected failure: {other:?}"),
    }
}

/// Minting, freezing and unfreezing all work in a test that mocks no authorisation.
#[test]
fn no_token_needs_authorisation_to_be_set_up() {
    for make in [Token::good, Token::frozen, Token::fee, Token::noop] {
        let e = Env::default();
        let token = make(&e);
        let (alice, bob) = two(&e);
        token.mint(&alice, 1000);
        token.start_trouble(&bob);
        token.end_trouble(&bob);
        assert_eq!((token.balance(&alice), token.balance(&bob)), (1000, 0));
    }
}

#[test]
fn a_transfer_still_needs_the_senders_own_authorisation() {
    let e = Env::default();
    let token = Token::good(&e);
    let (alice, bob) = two(&e);
    token.mint(&alice, 1000);
    let moved = TokenClient::new(&e, &token.address).try_transfer(&alice, &bob, &1000);
    assert!(moved.is_err());
    assert_eq!(token.balance(&alice), 1000);
}

/// What arrives of 1,000 sent to `bob`, and what the trouble changes.
#[test]
fn each_token_is_bad_in_one_way_only() {
    let e = Env::default();
    e.mock_all_auths();

    let good = Token::good(&e);
    let frozen = Token::frozen(&e);
    let fee = Token::fee(&e);
    let noop = Token::noop(&e);
    for (token, arrives) in [(&good, 1000), (&frozen, 1000), (&fee, 990), (&noop, 0)] {
        let (alice, bob) = two(&e);
        token.mint(&alice, 3000);
        assert_eq!(send(&e, token, &alice, &bob, 1000), None);
        assert_eq!(token.balance(&bob), arrives);
    }
}

#[test]
fn only_the_frozen_one_blocks_the_payee_named() {
    let e = Env::default();
    e.mock_all_auths();
    for (token, blocked) in [(Token::good(&e), None), (Token::frozen(&e), Some(11))] {
        let (alice, bob) = two(&e);
        let carol = Address::generate(&e);
        token.mint(&alice, 3000);
        token.start_trouble(&bob);
        assert_eq!(send(&e, &token, &alice, &bob, 100), blocked);
        assert_eq!(send(&e, &token, &alice, &carol, 100), None);
        token.end_trouble(&bob);
        assert_eq!(send(&e, &token, &alice, &bob, 100), None);
    }
}
