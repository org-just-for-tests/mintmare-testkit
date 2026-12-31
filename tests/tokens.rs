//! Each token is bad in exactly one way, and the testkit leaves authorisation alone.
use mintmare_testkit::Token;
use soroban_sdk::{testutils::Address as _, token::TokenClient, xdr::ScErrorType, Address, Env};

type Make = fn(&Env) -> Token;

/// Every token, with what arrives when 1,000 are sent before any trouble.
const ALL: [(Make, i128); 12] = [
    (Token::good, 1000),
    (Token::notrust, 1000),
    (Token::frozen, 1000),
    (Token::clawback, 1000),
    (Token::gated, 1000),
    (Token::fee, 990),
    (Token::noop, 0),
    (|e| Token::decimals(e, 0), 1000),
    (|e| Token::decimals(e, 18), 1000),
    (Token::trap, 1000),
    (Token::liar, 1000),
    (Token::grows, 1000),
];

/// The error number a transfer ends with, if it fails.
fn send(e: &Env, token: &Token, from: &Address, to: &Address, amount: i128) -> Option<u32> {
    match TokenClient::new(e, &token.address).try_transfer(from, to, &amount) {
        Ok(_) => None,
        Err(Ok(error)) if error.is_type(ScErrorType::Contract) => Some(error.get_code()),
        Err(other) => panic!("unexpected failure: {other:?}"),
    }
}

/// Making people, minting and every kind of trouble work in a test that mocks no authorisation.
#[test]
fn no_token_needs_authorisation_to_be_set_up() {
    for (make, _) in ALL {
        let e = Env::default();
        let token = make(&e);
        let (alice, bob) = (token.account(), token.bad_account());
        token.mint(&alice, 1000);
        token.start_trouble(&bob);
        token.end_trouble(&bob);
        assert_eq!((token.balance(&alice), token.balance(&bob)), (1000, 0));
        token.claw_back(&alice);
        assert!([600, 1000].contains(&token.balance(&alice)));
    }
}

#[test]
fn a_transfer_still_needs_the_senders_own_authorisation() {
    let e = Env::default();
    let token = Token::good(&e);
    let (alice, bob) = (token.account(), token.account());
    token.mint(&alice, 1000);
    let moved = TokenClient::new(&e, &token.address).try_transfer(&alice, &bob, &1000);
    assert!(moved.is_err());
    assert_eq!(token.balance(&alice), 1000);
}

#[test]
fn each_token_works_between_people_except_for_fee_and_noop() {
    for (make, arrives) in ALL {
        let e = Env::default();
        e.mock_all_auths();
        let token = make(&e);
        let (alice, bob) = (token.account(), token.account());
        token.mint(&alice, 3000);
        assert_eq!(send(&e, &token, &alice, &bob, 1000), None);
        assert_eq!(token.balance(&bob), arrives);
    }
}

#[test]
fn a_frozen_payee_and_one_with_no_trustline_are_blocked_alone() {
    let kinds: [(Make, Option<u32>); 3] = [
        (Token::good, None),
        (Token::frozen, Some(11)),
        (Token::notrust, Some(13)),
    ];
    for (make, blocked) in kinds {
        let e = Env::default();
        e.mock_all_auths();
        let token = make(&e);
        let (alice, bob, carol) = (token.account(), token.bad_account(), token.account());
        token.mint(&alice, 3000);
        token.start_trouble(&bob);
        assert_eq!(send(&e, &token, &alice, &bob, 100), blocked);
        assert_eq!(send(&e, &token, &alice, &carol, 100), None);
        token.end_trouble(&bob);
        assert_eq!(send(&e, &token, &alice, &bob, 100), None);
        // Ending the trouble again must not empty the account.
        let held = token.balance(&bob);
        token.end_trouble(&bob);
        assert_eq!(token.balance(&bob), held);
    }
}

#[test]
#[should_panic(expected = "bad_account")]
fn notrust_refuses_a_payee_who_has_opted_in() {
    let e = Env::default();
    let token = Token::notrust(&e);
    token.start_trouble(&token.account());
}

#[test]
#[should_panic(expected = "bad_account")]
fn notrust_refuses_a_contract_address_as_the_payee() {
    let e = Env::default();
    Token::notrust(&e).start_trouble(&Address::generate(&e));
}

#[test]
fn clawback_takes_40_percent_and_only_that_token_does() {
    for (make, left) in [
        (Token::clawback as Make, 600),
        (Token::frozen, 1000),
        (Token::fee, 1000),
    ] {
        let e = Env::default();
        let token = make(&e);
        let contract = Address::generate(&e);
        token.mint(&contract, 1000);
        token.claw_back(&contract);
        assert_eq!(token.balance(&contract), left);
    }
}

#[test]
fn gated_approves_people_and_not_contracts() {
    let e = Env::default();
    e.mock_all_auths();
    let token = Token::gated(&e);
    let alice = token.account();
    token.mint(&alice, 1000);
    let contract = Address::generate(&e);
    assert_eq!(send(&e, &token, &alice, &contract, 100), Some(11));
    assert_eq!(send(&e, &token, &alice, &token.account(), 100), None);
}

#[test]
fn trap_crashes_every_transfer_until_the_trouble_ends() {
    let e = Env::default();
    e.mock_all_auths();
    let token = Token::trap(&e);
    let (alice, bob, carol) = (token.account(), token.account(), token.account());
    token.mint(&alice, 1000);
    token.start_trouble(&bob);
    assert_eq!(send(&e, &token, &alice, &carol, 100), Some(4));
    token.end_trouble(&bob);
    assert_eq!(send(&e, &token, &alice, &carol, 100), None);
}

#[test]
fn liar_moves_nothing_until_the_trouble_ends() {
    let e = Env::default();
    e.mock_all_auths();
    let token = Token::liar(&e);
    let (alice, bob) = (token.account(), token.account());
    token.mint(&alice, 1000);
    token.start_trouble(&bob);
    assert_eq!(send(&e, &token, &alice, &bob, 100), None);
    assert_eq!((token.balance(&alice), token.balance(&bob)), (1000, 0));
    token.end_trouble(&bob);
    assert_eq!(send(&e, &token, &alice, &bob, 100), None);
    assert_eq!((token.balance(&alice), token.balance(&bob)), (900, 100));
}

#[test]
fn only_grows_grows_and_by_a_tenth() {
    for (make, after) in [(Token::grows as Make, 1100), (Token::good, 1000)] {
        let e = Env::default();
        let token = make(&e);
        let contract = Address::generate(&e);
        token.mint(&contract, 1000);
        token.grow(&contract);
        assert_eq!(token.balance(&contract), after);
    }
}

#[test]
fn decimals_has_the_number_asked_for() {
    let e = Env::default();
    for places in [0, 18] {
        let token = Token::decimals(&e, places);
        assert_eq!(TokenClient::new(&e, &token.address).decimals(), places);
    }
}
