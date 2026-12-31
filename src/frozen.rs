use crate::{Token, Trouble};
use soroban_sdk::{testutils::IssuerFlags, Env};

impl Token {
    /// The built-in asset contract with an issuer who can freeze. `start_trouble` freezes the one
    /// you name, so that transfers to them fail with error 11.
    pub fn frozen(e: &Env) -> Token {
        Token::asset(e, &[IssuerFlags::RevocableFlag], Trouble::Freeze)
    }
}
