use crate::{Token, Trouble};
use soroban_sdk::Env;

impl Token {
    /// The built-in asset contract, and a payee who has not opted in. Make them with
    /// [`Token::bad_account`]: paying them fails with error 13 until `end_trouble`.
    pub fn notrust(e: &Env) -> Token {
        Token::asset(e, &[], Trouble::NoTrust)
    }
}
