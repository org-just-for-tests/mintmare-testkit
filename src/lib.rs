#![doc = include_str!("../README.md")]

use oddcoin::{Behaviour, OddCoin, OddCoinArgs};
use soroban_sdk::{
    contract, contractimpl, testutils::IssuerFlags, token::StellarAssetClient, token::TokenClient,
    Address, Env, String,
};

mod fee;
mod frozen;
mod good;
mod noop;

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
}

#[derive(Clone, Copy)]
enum Trouble {
    /// Nothing changes: the token is either good, or bad from the start.
    None,
    Freeze,
}

/// One token in the simulated ledger. Each is a new asset with its own issuer and 7 decimals.
pub struct Token {
    /// Pass this to your contract.
    pub address: Address,
    env: Env,
    admin: Address,
    trouble: Trouble,
}

impl Token {
    /// Creates `amount` base units for `to`.
    pub fn mint(&self, to: &Address, amount: i128) {
        AdminClient::new(&self.env, &self.admin).mint(&self.address, to, &amount);
    }

    /// What `who` holds, in base units.
    pub fn balance(&self, who: &Address) -> i128 {
        TokenClient::new(&self.env, &self.address).balance(who)
    }

    /// Starts the trouble for `bad`. Call it after your contract has taken the deposit.
    pub fn start_trouble(&self, bad: &Address) {
        self.authorize(bad, false);
    }

    /// Ends the trouble, so that `bad` can be paid again.
    pub fn end_trouble(&self, bad: &Address) {
        self.authorize(bad, true);
    }

    fn authorize(&self, who: &Address, authorized: bool) {
        if let Trouble::Freeze = self.trouble {
            AdminClient::new(&self.env, &self.admin).authorize(&self.address, who, &authorized);
        }
    }

    fn admin_contract(e: &Env) -> Address {
        e.register(Admin, ())
    }

    /// A real asset behind the built-in asset contract.
    fn asset(e: &Env, trouble: Trouble) -> Token {
        let admin = Self::admin_contract(e);
        let asset = e.register_stellar_asset_contract_v2(admin.clone());
        if let Trouble::Freeze = trouble {
            // Before anyone holds it, as on the real network.
            asset.issuer().set_flag(IssuerFlags::RevocableFlag);
        }
        Token {
            address: asset.address(),
            env: e.clone(),
            admin,
            trouble,
        }
    }

    /// An OddCoin with one behaviour, from the start.
    fn odd_coin(e: &Env, symbol: &str, behaviour: Behaviour) -> Token {
        let admin = Self::admin_contract(e);
        let symbol = String::from_str(e, symbol);
        let args = OddCoinArgs::__constructor(&admin, &symbol, &7, &behaviour);
        Token {
            address: e.register(OddCoin, args),
            env: e.clone(),
            admin,
            trouble: Trouble::None,
        }
    }
}
