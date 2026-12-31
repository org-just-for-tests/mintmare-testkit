#![doc = include_str!("../README.md")]

use oddcoin::{Behaviour, OddCoin, OddCoinArgs, OddCoinClient};
use soroban_sdk::{
    contract, contractimpl, testutils::IssuerFlags, token::StellarAssetClient, token::TokenClient,
    xdr, Address, Env, String,
};

mod account;
mod clawback;
mod decimals;
mod fee;
mod frozen;
mod gated;
mod good;
mod grows;
mod liar;
mod noop;
mod notrust;
mod trap;

/// Admin of each token. A contract's own calls need no signature, so the testkit never has to mock
/// authorisation, and whatever your test set up stays as it was.
#[contract]
struct Admin;

#[contractimpl]
impl Admin {
    /// OddCoin's `mint` takes the same arguments as the built-in asset contract's.
    pub fn mint(e: Env, token: Address, to: Address, amount: i128) {
        StellarAssetClient::new(&e, &token).mint(&to, &amount);
    }

    pub fn authorize(e: Env, token: Address, who: Address, authorized: bool) {
        StellarAssetClient::new(&e, &token).set_authorized(&who, &authorized);
    }

    pub fn clawback(e: Env, token: Address, from: Address, amount: i128) {
        StellarAssetClient::new(&e, &token).clawback(&from, &amount);
    }

    pub fn behave(e: Env, token: Address, behaviour: Behaviour) {
        OddCoinClient::new(&e, &token).set_behaviour(&behaviour);
    }
}

#[derive(Clone, Copy)]
enum Trouble {
    /// Nothing changes: the token is either good, or bad from the start.
    None,
    Freeze,
    /// `bad` has no trustline until the trouble ends.
    NoTrust,
    /// Every transfer crashes until the trouble ends.
    Trap,
    /// Every transfer says OK and moves nothing until the trouble ends.
    Lie,
    /// Balances grow when [`Token::grow`] is called.
    Grow,
}

/// A built-in asset, as far as accounts that hold it are concerned.
struct Classic {
    line: xdr::TrustLineAsset,
    clawback: bool,
}

/// One token in the simulated ledger. Each is a new asset with its own issuer, with 7 decimals
/// unless it was made with [`Token::decimals`].
pub struct Token {
    /// Pass this to your contract.
    pub address: Address,
    env: Env,
    admin: Address,
    trouble: Trouble,
    /// `None` for a custom token, which needs no trustline.
    classic: Option<Classic>,
}

impl Token {
    /// A new person who can hold this token: a real account, with the trustline a built-in asset
    /// needs. `Address::generate` gives a contract address instead, which needs no trustline.
    pub fn account(&self) -> Address {
        let who = account::create(&self.env);
        self.open_trustline(&who);
        who
    }

    /// The person the trouble is for. For [`Token::notrust`] they have not opted in yet. For every
    /// other token this is the same as [`Token::account`].
    pub fn bad_account(&self) -> Address {
        match self.trouble {
            Trouble::NoTrust => account::create(&self.env),
            _ => self.account(),
        }
    }

    /// Creates `amount` base units for `to`.
    pub fn mint(&self, to: &Address, amount: i128) {
        self.admin().mint(&self.address, to, &amount);
    }

    /// What `who` holds, in base units. 0 for an account with no trustline.
    pub fn balance(&self, who: &Address) -> i128 {
        if let Some((id, classic)) = account::id_of(who).zip(self.classic.as_ref()) {
            if !account::has_trustline(&self.env, id, &classic.line) {
                return 0;
            }
        }
        TokenClient::new(&self.env, &self.address).balance(who)
    }

    /// Starts the trouble for `bad`. Call it after your contract has taken the deposit.
    ///
    /// # Panics
    ///
    /// For [`Token::notrust`], if `bad` could be paid anyway: it was not made with
    /// [`Token::bad_account`], so the test would pass without showing anything.
    pub fn start_trouble(&self, bad: &Address) {
        match self.trouble {
            Trouble::None | Trouble::Grow => {}
            Trouble::Freeze => self.admin().authorize(&self.address, bad, &false),
            Trouble::NoTrust => self.assert_no_trustline(bad),
            Trouble::Trap => self.admin().behave(&self.address, &Behaviour::Trap),
            Trouble::Lie => self.admin().behave(&self.address, &Behaviour::Noop),
        }
    }

    /// Ends the trouble, so that `bad` can be paid again.
    pub fn end_trouble(&self, bad: &Address) {
        match self.trouble {
            Trouble::None | Trouble::Grow => {}
            Trouble::Freeze => self.admin().authorize(&self.address, bad, &true),
            Trouble::NoTrust => self.open_trustline(bad),
            Trouble::Trap | Trouble::Lie => self.admin().behave(&self.address, &Behaviour::Normal),
        }
    }

    /// For [`Token::clawback`], the issuer takes back 40% of what `from` holds, which is usually
    /// your contract after the deposit. It does nothing for the other tokens.
    pub fn claw_back(&self, from: &Address) {
        if self.classic.as_ref().is_some_and(|asset| asset.clawback) {
            let amount = self.balance(from) * 40 / 100;
            if amount > 0 {
                self.admin().clawback(&self.address, from, &amount);
            }
        }
    }

    /// For [`Token::grows`], what `of` holds grows by 10% with no transfer. `of` is usually your
    /// contract after the deposit. It does nothing for the other tokens.
    pub fn grow(&self, of: &Address) {
        if matches!(self.trouble, Trouble::Grow) {
            let amount = self.balance(of) / 10;
            if amount > 0 {
                self.mint(of, amount);
            }
        }
    }

    fn admin(&self) -> AdminClient<'_> {
        AdminClient::new(&self.env, &self.admin)
    }

    /// Does nothing for a custom token, a contract, or an account that has one already.
    fn open_trustline(&self, who: &Address) {
        if let Some((id, classic)) = account::id_of(who).zip(self.classic.as_ref()) {
            if !account::has_trustline(&self.env, id.clone(), &classic.line) {
                account::open_trustline(&self.env, id, classic.line.clone(), classic.clawback);
            }
        }
    }

    fn assert_no_trustline(&self, bad: &Address) {
        let line = self.classic.as_ref().map(|asset| &asset.line);
        let blocked = account::id_of(bad)
            .zip(line)
            .is_some_and(|(id, line)| !account::has_trustline(&self.env, id, line));
        assert!(
            blocked,
            "`bad` could be paid anyway: make it with `token.bad_account()`"
        );
    }

    /// A real asset behind the built-in asset contract.
    fn asset(e: &Env, flags: &[IssuerFlags], trouble: Trouble) -> Token {
        let admin = e.register(Admin, ());
        let asset = e.register_stellar_asset_contract_v2(admin.clone());
        // Before anyone holds it, as on the real network.
        for flag in flags {
            asset.issuer().set_flag(*flag);
        }
        let line = match asset.asset() {
            xdr::Asset::CreditAlphanum4(code) => xdr::TrustLineAsset::CreditAlphanum4(code),
            xdr::Asset::CreditAlphanum12(code) => xdr::TrustLineAsset::CreditAlphanum12(code),
            xdr::Asset::Native => unreachable!("a new asset is never XLM"),
        };
        Token {
            address: asset.address(),
            env: e.clone(),
            admin,
            trouble,
            classic: Some(Classic {
                line,
                clawback: flags.contains(&IssuerFlags::ClawbackEnabledFlag),
            }),
        }
    }

    /// An OddCoin with the behaviour it starts with.
    fn odd_coin(
        e: &Env,
        symbol: &str,
        behaviour: Behaviour,
        decimals: u32,
        trouble: Trouble,
    ) -> Token {
        let admin = e.register(Admin, ());
        let symbol = String::from_str(e, symbol);
        let args = OddCoinArgs::__constructor(&admin, &symbol, &decimals, &behaviour);
        Token {
            address: e.register(OddCoin, args),
            env: e.clone(),
            admin,
            trouble,
            classic: None,
        }
    }
}
