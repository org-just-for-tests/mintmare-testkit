//! Section 12 of BUILD.md: every token, both example escrows, both payee orders.
use example_careful::{CarefulEscrow, CarefulEscrowClient};
use example_careless::{CarelessEscrow, CarelessEscrowClient};
use mintmare_testkit::Token;
use soroban_sdk::{vec, Address, Env, Vec};

const DEPOSIT: i128 = 1000;

type Make = fn(&Env) -> Token;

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

    fn deposit(&self, token: &Token, payer: &Address, amount: i128) -> bool {
        let token = &token.address;
        match self.kind {
            Kind::Careless => self.careless.try_deposit(token, payer, &amount).is_ok(),
            Kind::Careful => self.careful.try_deposit(token, payer, &amount).is_ok(),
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
    run_with(make, kind, bad_first, DEPOSIT)
}

fn run_with(make: fn(&Env) -> Token, kind: Kind, bad_first: bool, deposit: i128) -> Ran {
    let e = Env::default();
    e.mock_all_auths();
    let token = make(&e);
    let (payer, good, bad) = (token.account(), token.account(), token.bad_account());
    token.mint(&payer, 2 * deposit);
    let payees = if bad_first {
        vec![&e, bad.clone(), good.clone()]
    } else {
        vec![&e, good.clone(), bad.clone()]
    };
    let escrow = Escrow::new(&e, kind);

    let refused = !escrow.deposit(&token, &payer, deposit);
    let (books, received) = (escrow.held(), token.balance(&escrow.address));
    let mut grown = 0;
    if !refused {
        token.start_trouble(&bad);
        token.claw_back(&escrow.address);
        let before = token.balance(&escrow.address);
        token.grow(&escrow.address);
        grown = token.balance(&escrow.address) - before;
        escrow.payout(&payees);
    }
    let good_during = token.balance(&good);
    if !refused {
        token.end_trouble(&bad);
        for payee in [&bad, &good] {
            if token.balance(payee) == 0 {
                escrow.try_again(payee, &payees);
            }
        }
    }

    // K5: nothing was made out of nothing. What a balance grew by counts as made.
    let total: i128 = [&payer, &good, &bad, &escrow.address]
        .iter()
        .map(|who| token.balance(who))
        .sum();
    assert!(total <= 2 * deposit + grown, "balances add up to {total}");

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
    verdict_of(make, kind, takes_a_cut, takes_a_cut)
}

fn verdict_of(
    make: fn(&Env) -> Token,
    kind: Kind,
    takes_a_cut: bool,
    may_refuse: bool,
) -> &'static str {
    let mut found = [false; 3];
    for bad_first in [false, true] {
        let ran = run(make, kind, bad_first);
        if ran.refused {
            // Refusing a token that loses money on the way in is exactly right.
            assert!(may_refuse, "a good deposit was refused");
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

#[test]
fn notrust() {
    assert_eq!(verdict(Token::notrust, Kind::Careless, false), "FAIL K2");
    assert_eq!(verdict(Token::notrust, Kind::Careful, false), "PASS");
    for bad_first in [false, true] {
        assert_eq!(
            run(Token::notrust, Kind::Careless, bad_first).good_during,
            0
        );
        let careful = run(Token::notrust, Kind::Careful, bad_first);
        assert_eq!(
            (careful.good_during, careful.good, careful.bad),
            (500, 500, 500)
        );
    }
}

/// K2 here is whether anything gets out. The careful escrow splits what is left, which is the
/// NOTE of section 12: it still owes more than it holds.
#[test]
fn clawback() {
    for bad_first in [false, true] {
        let careless = run(Token::clawback, Kind::Careless, bad_first);
        assert_eq!((careless.good, careless.bad), (0, 0));
        let careful = run(Token::clawback, Kind::Careful, bad_first);
        assert_eq!((careful.books, careful.good, careful.bad), (1000, 300, 300));
    }
}

#[test]
fn gated() {
    for kind in [Kind::Careless, Kind::Careful] {
        assert_eq!(verdict_of(Token::gated, kind, false, true), "PASS");
        assert!(run(Token::gated, kind, false).refused);
    }
}

#[test]
fn decimals() {
    let makes: [(Make, u32); 2] = [
        (|e| Token::decimals(e, 0), 0),
        (|e| Token::decimals(e, 18), 18),
    ];
    for (make, places) in makes {
        // An odd amount, so that splitting in two leaves something over (section 9.3).
        let amount = 1000 * 10_i128.pow(places) + 1;
        for kind in [Kind::Careless, Kind::Careful] {
            for bad_first in [false, true] {
                let ran = run_with(make, kind, bad_first, amount);
                assert_eq!(ran.good + ran.bad, amount);
                assert_eq!((ran.good - ran.bad).abs(), 1);
            }
        }
    }
}

/// Nobody can be paid while the token crashes. Nothing is lost, and everyone is paid afterwards.
#[test]
fn trap() {
    for kind in [Kind::Careless, Kind::Careful] {
        for bad_first in [false, true] {
            let ran = run(Token::trap, kind, bad_first);
            assert_eq!((ran.good_during, ran.good, ran.bad), (0, 500, 500));
        }
    }
}

#[test]
fn liar() {
    for bad_first in [false, true] {
        let careless = run(Token::liar, Kind::Careless, bad_first);
        assert_eq!((careless.good, careless.bad), (0, 0));
        let careful = run(Token::liar, Kind::Careful, bad_first);
        assert_eq!(
            (careful.good_during, careful.good, careful.bad),
            (0, 500, 500)
        );
    }
}

/// Neither escrow minds. What it grew by stays behind, the NOTE of section 12.
#[test]
fn grows() {
    for kind in [Kind::Careless, Kind::Careful] {
        for bad_first in [false, true] {
            let ran = run(Token::grows, kind, bad_first);
            assert_eq!((ran.good_during, ran.good, ran.bad), (500, 500, 500));
        }
    }
}

/// HUGE needs no token of its own: 18 decimals and a deposit of 10^35.
#[test]
fn huge() {
    let amount = 10_i128.pow(35);
    for bad_first in [false, true] {
        let make: Make = |e| Token::decimals(e, 18);
        let careless = run_with(make, Kind::Careless, bad_first, amount);
        assert_eq!((careless.good, careless.bad), (0, 0));
        let careful = run_with(make, Kind::Careful, bad_first, amount);
        assert_eq!((careful.good, careful.bad), (amount / 2, amount / 2));
    }
}
