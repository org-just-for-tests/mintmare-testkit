use crate::{Token, Trouble};
use soroban_sdk::{testutils::IssuerFlags, Env};

impl Token {
    /// The built-in asset contract with an issuer who can take tokens back. After the deposit, call
    /// [`Token::claw_back`] with your contract's address.
    pub fn clawback(e: &Env) -> Token {
        let flags = [IssuerFlags::RevocableFlag, IssuerFlags::ClawbackEnabledFlag];
        Token::asset(e, &flags, Trouble::None)
    }
}
