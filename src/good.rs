use crate::{Token, Trouble};
use soroban_sdk::Env;

impl Token {
    /// The control: the built-in asset contract with no issuer flags. Your contract must work with
    /// this one before anything else here means something.
    pub fn good(e: &Env) -> Token {
        Token::asset(e, &[], Trouble::None)
    }
}
