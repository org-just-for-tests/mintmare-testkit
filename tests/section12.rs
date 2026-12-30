//! Section 12 of BUILD.md, for the four tokens here: both example escrows, both payee orders.
use example_careful::{CarefulEscrow, CarefulEscrowClient};
use example_careless::{CarelessEscrow, CarelessEscrowClient};
use mintmare_testkit::Token;
use soroban_sdk::{testutils::Address as _, vec, Address, Env, Vec};

const DEPOSIT: i128 = 1000;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Careless,
    Careful,
}

/// The two escrows share their functions, except that only the careful one has `claim`.
struct Escrow<'a> {
    address: Address,
    careless: CarelessEscrowClient<'a>,
    careful: CarefulEscrowClient<'a>,
    kind: Kind,
}

impl<'a> Escrow<'a> {
    fn new(e: &Env, kind: Kind) -> Self {
        let address = match kind {
            Kind::Careless => e.register(CarelessEscrow, ()),
            Kind::Careful => e.register(CarefulEscrow, ()),
        };
        Escrow {
            careless: CarelessEscrowClient::new(e, &address),
            careful: CarefulEscrowClient::new(e, &address),
            address,
            kind,
        }
    }

    fn deposit(&self, token: &Token, payer: &Address) -> bool {
        let token = &token.address;
        match self.kind {
            Kind::Careless => self.careless.try_deposit(token, payer, &DEPOSIT).is_ok(),
            Kind::Careful => self.careful.try_deposit(token, payer, &DEPOSIT).is_ok(),
        }
    }

    fn payout(&self, payees: &Vec<Address>) {
        match self.kind {
            Kind::Careless => drop(self.careless.try_payout(payees)),
            Kind::Careful => drop(self.careful.try_payout(payees)),
        }
    }

    /// After the trouble: claim where the contract can, otherwise try the payout again.
    fn try_again(&self, payee: &Address, payees: &Vec<Address>) {
        match self.kind {
            Kind::Careless => drop(self.careless.try_payout(payees)),
            Kind::Careful => drop(self.careful.try_claim(payee)),
        }
    }

    fn held(&self) -> i128 {
        match self.kind {
            Kind::Careless => self.careless.held(),
            Kind::Careful => self.careful.held(),
        }
    }
}

/// What one payee order ended with.
#[derive(Debug, PartialEq)]
struct Ran {
    refused: bool,
    /// What the books said and what was really there, right after the deposit.
    books: i128,
    received: i128,
    /// What `good` had while `bad` was still in trouble.
    good_during: i128,
    good: i128,
    bad: i128,
}

/// Section 9.3 in the simulated ledger.
fn run(make: fn(&Env) -> Token, kind: Kind, bad_first: bool) -> Ran {
    let e = Env::default();
    e.mock_all_auths();
    let token = make(&e);
    let (payer, good, bad) = (
        Address::generate(&e),
        Address::generate(&e),
        Address::generate(&e),
    );
    token.mint(&payer, 2 * DEPOSIT);
    let payees = if bad_first {
        vec![&e, bad.clone(), good.clone()]
    } else {
        vec![&e, good.clone(), bad.clone()]
    };
    let escrow = Escrow::new(&e, kind);

    let refused = !escrow.deposit(&token, &payer);
    let (books, received) = (escrow.held(), token.balance(&escrow.address));
    if !refused {
        token.start_trouble(&bad);
        escrow.payout(&payees);
    }
    let good_during = token.balance(&good);
    if !refused {
        token.end_trouble(&bad);
        if token.balance(&bad) == 0 {
            escrow.try_again(&bad, &payees);
        }
    }

    // K5: nothing was made out of nothing.
    let total: i128 = [&payer, &good, &bad, &escrow.address]
        .iter()
        .map(|who| token.balance(who))
        .sum();
    assert!(total <= 2 * DEPOSIT, "balances add up to {total}");

    Ran {
        refused,
        books,
        received,
        good_during,
        good: token.balance(&good),
        bad: token.balance(&bad),
    }
}

/// The first check that fails, as a cell of section 12 names it.
fn verdict(make: fn(&Env) -> Token, kind: Kind, takes_a_cut: bool) -> &'static str {
    let mut found = [false; 3];
    for bad_first in [false, true] {
        let ran = run(make, kind, bad_first);
        if ran.refused {
            // Refusing a token that loses money on the way in is exactly right.
            assert!(takes_a_cut, "a good deposit was refused");
            continue;
        }
        // A fee changes the sum, so for those tokens anything above 0 counts.
        let got = |amount: i128| {
            if takes_a_cut {
                amount > 0
            } else {
                amount >= DEPOSIT / 2
            }
        };
        found[0] |= ran.books > ran.received; // K1
        found[1] |= !got(ran.good_during); // K2
        found[2] |= !got(ran.bad); // K3
    }
    ["FAIL K1", "FAIL K2", "FAIL K3"]
        .into_iter()
        .zip(found)
        .find_map(|(cell, failed)| failed.then_some(cell))
        .unwrap_or("PASS")
}

#[test]
fn good() {
    assert_eq!(verdict(Token::good, Kind::Careless, false), "PASS");
    assert_eq!(verdict(Token::good, Kind::Careful, false), "PASS");
}

#[test]
fn frozen() {
    assert_eq!(verdict(Token::frozen, Kind::Careless, false), "FAIL K2");
    assert_eq!(verdict(Token::frozen, Kind::Careful, false), "PASS");
    // The numbers behind it: the careless one pays nobody, the careful one pays `good` anyway.
    for bad_first in [false, true] {
        assert_eq!(run(Token::frozen, Kind::Careless, bad_first).good_during, 0);
        let careful = run(Token::frozen, Kind::Careful, bad_first);
        assert_eq!(
            (careful.good_during, careful.good, careful.bad),
            (500, 500, 500)
        );
    }
}

#[test]
fn fee() {
    assert_eq!(verdict(Token::fee, Kind::Careless, true), "FAIL K1");
    assert_eq!(verdict(Token::fee, Kind::Careful, true), "PASS");
    let careless = run(Token::fee, Kind::Careless, false);
    assert_eq!((careless.books, careless.received), (1000, 990));
    let careful = run(Token::fee, Kind::Careful, false);
    assert_eq!((careful.books, careful.good, careful.bad), (990, 491, 491));
}

#[test]
fn noop() {
    assert_eq!(verdict(Token::noop, Kind::Careless, true), "FAIL K1");
    assert_eq!(verdict(Token::noop, Kind::Careful, true), "PASS");
    let careless = run(Token::noop, Kind::Careless, false);
    assert_eq!((careless.books, careless.received), (1000, 0));
    assert!(run(Token::noop, Kind::Careful, false).refused);
}
